//! Bounded Tamarin runtime String reader.
//!
//! Current AIR / avmplus `String` data layout (x64):
//! - `+0x10` `m_buffer`: direct char pointer for dynamic/static strings, byte offset
//!   into the master buffer for dependent strings.
//! - `+0x18` `m_extra`: master `String*` for dependent strings.
//! - `+0x20` `m_length`: character count (`int32_t`).
//! - `+0x24` `m_bitsAndFlags`: width/type/flags.
//!
//! Relevant `m_bitsAndFlags` bits from `audit/avmplus-src/core/StringObject.h`:
//! - bit 0: width (`0 = k8`, `1 = k16`)
//! - bits 1..2: type (`0 = kDynamic`, `1 = kStatic`, `2 = kDependent`)
//! - bit 3: 7-bit flag (informational here)
//!
//! For a dependent string Tamarin resolves characters as:
//! `master->m_buffer.p8 + self->m_buffer.offset_bytes`.
//! The master is required to be non-dependent. This reader mirrors that behavior
//! without allocating in the target process and bounds every target read.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::runtime::address::RuntimeStringAddress;

/// Maximum characters accepted for the requested runtime string.
pub const MAX_STRING_CHARS: u64 = 512;
/// Maximum bytes read for one requested string.
pub const MAX_STRING_BYTES: u64 = MAX_STRING_CHARS * 2;

pub const STR_BUFFER_OFFSET: u64 = 0x10;
pub const STR_EXTRA_OFFSET: u64 = 0x18;
pub const STR_LENGTH_OFFSET: u64 = 0x20;
pub const STR_FLAGS_OFFSET: u64 = 0x24;

pub const STR_WIDTH_MASK: u32 = 0x0000_0001;
pub const STR_TYPE_MASK: u32 = 0x0000_0006;
pub const STR_TYPE_SHIFT: u32 = 1;
pub const STR_TYPE_DYNAMIC: u32 = 0;
pub const STR_TYPE_STATIC: u32 = 1;
pub const STR_TYPE_DEPENDENT: u32 = 2;

#[derive(Debug, Clone)]
pub struct ReadStringResult {
    pub string: String,
    pub utf16: bool,
    pub dependent: bool,
}

fn canonical_pointer(address: u64) -> bool {
    address != 0 && address <= 0x7FFF_FFFF_FFFF
}

fn read_u32(mem: &mut dyn LiveMemory, address: u64) -> Result<u32, LiveError> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn string_type(flags: u32) -> Result<u32, LiveError> {
    let kind = (flags & STR_TYPE_MASK) >> STR_TYPE_SHIFT;
    match kind {
        STR_TYPE_DYNAMIC | STR_TYPE_STATIC | STR_TYPE_DEPENDENT => Ok(kind),
        _ => Err(LiveError::Other(format!(
            "reserved Tamarin string type {kind}"
        ))),
    }
}

/// Read a Tamarin `String` object at `stringp` using the current avmplus layout.
pub fn read_runtime_string(
    mem: &mut dyn LiveMemory,
    stringp: RuntimeStringAddress,
) -> Result<ReadStringResult, LiveError> {
    let stringp = stringp.get();
    if !canonical_pointer(stringp) || !stringp.is_multiple_of(8) {
        return Err(LiveError::Other(format!(
            "invalid string pointer 0x{stringp:x}"
        )));
    }
    if !mem.is_readable_span(stringp, 0x28) {
        return Err(LiveError::Other(format!(
            "string header 0x{stringp:x}+0x28 not readable"
        )));
    }

    let len = u64::from(read_u32(mem, stringp + STR_LENGTH_OFFSET)?);
    if len > MAX_STRING_CHARS {
        return Err(LiveError::Other(format!(
            "string length {len} exceeds cap {MAX_STRING_CHARS}"
        )));
    }
    let flags = read_u32(mem, stringp + STR_FLAGS_OFFSET)?;
    let utf16 = flags & STR_WIDTH_MASK != 0;
    let kind = string_type(flags)?;
    let dependent = kind == STR_TYPE_DEPENDENT;
    let bytes_per_char = if utf16 { 2u64 } else { 1u64 };
    let byte_len = len
        .checked_mul(bytes_per_char)
        .ok_or_else(|| LiveError::Other("string byte length overflow".into()))?;
    if byte_len > MAX_STRING_BYTES {
        return Err(LiveError::Other("string exceeds byte cap".into()));
    }
    if byte_len == 0 {
        return Ok(ReadStringResult {
            string: String::new(),
            utf16,
            dependent,
        });
    }

    let buffer_or_offset = mem.read_u64(stringp + STR_BUFFER_OFFSET)?;
    let data_base = if dependent {
        let master = mem.read_u64(stringp + STR_EXTRA_OFFSET)?;
        if !canonical_pointer(master) || !master.is_multiple_of(8) {
            return Err(LiveError::Other(format!(
                "dependent string master 0x{master:x} is not a sane String pointer"
            )));
        }
        if !mem.is_readable_span(master, 0x28) {
            return Err(LiveError::Other(format!(
                "dependent string master 0x{master:x}+0x28 unreadable"
            )));
        }
        let master_flags = read_u32(mem, master + STR_FLAGS_OFFSET)?;
        let master_kind = string_type(master_flags)?;
        if master_kind == STR_TYPE_DEPENDENT {
            return Err(LiveError::Other(
                "dependent string master is itself dependent".into(),
            ));
        }
        let master_utf16 = master_flags & STR_WIDTH_MASK != 0;
        if master_utf16 != utf16 {
            return Err(LiveError::Other(
                "dependent string width disagrees with master".into(),
            ));
        }

        let master_buffer = mem.read_u64(master + STR_BUFFER_OFFSET)?;
        if !canonical_pointer(master_buffer) {
            return Err(LiveError::Other(format!(
                "dependent string master buffer 0x{master_buffer:x} is invalid"
            )));
        }
        let master_len = u64::from(read_u32(mem, master + STR_LENGTH_OFFSET)?);
        let master_byte_len = master_len
            .checked_mul(bytes_per_char)
            .ok_or_else(|| LiveError::Other("master string byte length overflow".into()))?;
        let range_end = buffer_or_offset
            .checked_add(byte_len)
            .ok_or_else(|| LiveError::Other("dependent string byte range overflow".into()))?;
        if range_end > master_byte_len {
            return Err(LiveError::Other(format!(
                "dependent string range offset={} len={} exceeds master bytes={master_byte_len}",
                buffer_or_offset, byte_len
            )));
        }
        master_buffer
            .checked_add(buffer_or_offset)
            .ok_or_else(|| LiveError::Other("dependent string data pointer overflow".into()))?
    } else {
        if !canonical_pointer(buffer_or_offset) {
            return Err(LiveError::Other(format!(
                "string data pointer 0x{buffer_or_offset:x} is invalid"
            )));
        }
        buffer_or_offset
    };

    if !mem.is_readable_span(data_base, byte_len as usize) {
        return Err(LiveError::Other(format!(
            "string data 0x{data_base:x}+{byte_len} not readable"
        )));
    }
    let mut buf = vec![0u8; byte_len as usize];
    mem.read_exact(data_base, &mut buf)?;
    let string = if utf16 {
        let units: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16(&units)
            .map_err(|e| LiveError::Other(format!("string is not valid UTF-16: {e}")))?
    } else {
        String::from_utf8(buf)
            .map_err(|e| LiveError::Other(format!("string is not valid UTF-8: {e}")))?
    };

    Ok(ReadStringResult {
        string,
        utf16,
        dependent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    fn encode(s: &str, utf16: bool) -> Vec<u8> {
        if utf16 {
            s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
        } else {
            s.as_bytes().to_vec()
        }
    }

    fn write_direct(
        mem: &mut FakeLiveMemory,
        base: u64,
        data: u64,
        s: &str,
        utf16: bool,
        kind: u32,
    ) {
        assert!(kind == STR_TYPE_DYNAMIC || kind == STR_TYPE_STATIC);
        mem.write_u64(base + STR_BUFFER_OFFSET, data);
        mem.write_u32(base + STR_LENGTH_OFFSET, s.chars().count() as u32);
        let flags = (if utf16 { STR_WIDTH_MASK } else { 0 }) | (kind << STR_TYPE_SHIFT);
        mem.write_u32(base + STR_FLAGS_OFFSET, flags);
        mem.write(data, &encode(s, utf16));
    }

    fn write_dependent(
        mem: &mut FakeLiveMemory,
        base: u64,
        master: u64,
        master_data: u64,
        master_text: &str,
        range: std::ops::Range<usize>,
        utf16: bool,
    ) {
        write_direct(
            mem,
            master,
            master_data,
            master_text,
            utf16,
            STR_TYPE_DYNAMIC,
        );
        let bytes_per_char = if utf16 { 2 } else { 1 };
        mem.write_u64(
            base + STR_BUFFER_OFFSET,
            (range.start * bytes_per_char) as u64,
        );
        mem.write_u64(base + STR_EXTRA_OFFSET, master);
        mem.write_u32(
            base + STR_LENGTH_OFFSET,
            range.end.saturating_sub(range.start) as u32,
        );
        let flags = (if utf16 { STR_WIDTH_MASK } else { 0 })
            | (STR_TYPE_DEPENDENT << STR_TYPE_SHIFT)
            | 0x08;
        mem.write_u32(base + STR_FLAGS_OFFSET, flags);
    }

    #[test]
    fn reads_utf8_dynamic() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x1000, 0x2000);
        write_direct(&mut m, 0x1000, 0x1800, "Entity", false, STR_TYPE_DYNAMIC);
        let r = read_runtime_string(&mut m, RuntimeStringAddress::new(0x1000)).unwrap();
        assert_eq!(r.string, "Entity");
        assert!(!r.utf16);
        assert!(!r.dependent);
    }

    #[test]
    fn reads_utf16_static() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x2000, 0x3000);
        write_direct(&mut m, 0x2000, 0x2800, "GameType", true, STR_TYPE_STATIC);
        let r = read_runtime_string(&mut m, RuntimeStringAddress::new(0x2000)).unwrap();
        assert_eq!(r.string, "GameType");
        assert!(r.utf16);
        assert!(!r.dependent);
    }

    #[test]
    fn reads_dependent_utf8_from_master_plus_byte_offset() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x3000, 0x5000);
        write_dependent(&mut m, 0x3000, 0x3400, 0x4000, "xxTRAININGyy", 2..10, false);
        let r = read_runtime_string(&mut m, RuntimeStringAddress::new(0x3000)).unwrap();
        assert_eq!(r.string, "TRAINING");
        assert!(!r.utf16);
        assert!(r.dependent);
    }

    #[test]
    fn reads_dependent_utf16_with_byte_offset_not_character_offset() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x8000, 0x5000);
        write_dependent(&mut m, 0x8000, 0x8400, 0x9000, "xxGameTypeyy", 2..10, true);
        let r = read_runtime_string(&mut m, RuntimeStringAddress::new(0x8000)).unwrap();
        assert_eq!(r.string, "GameType");
        assert!(r.utf16);
        assert!(r.dependent);
    }

    #[test]
    fn rejects_dependent_master_that_is_dependent() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0xD000, 0x5000);
        write_dependent(&mut m, 0xD000, 0xD400, 0xE000, "abcdef", 1..3, false);
        m.write_u32(
            0xD400 + STR_FLAGS_OFFSET,
            STR_TYPE_DEPENDENT << STR_TYPE_SHIFT,
        );
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0xD000)).is_err());
    }

    #[test]
    fn rejects_dependent_range_past_master() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x12000, 0x5000);
        write_dependent(&mut m, 0x12000, 0x12400, 0x13000, "abcdef", 5..9, false);
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0x12000)).is_err());
    }

    #[test]
    fn rejects_reserved_string_type() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x17000, 0x1000);
        m.write_u32(0x17000 + STR_LENGTH_OFFSET, 1);
        m.write_u32(0x17000 + STR_FLAGS_OFFSET, 3 << STR_TYPE_SHIFT);
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0x17000)).is_err());
    }

    #[test]
    fn rejects_oversized_length() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x18000, 0x1000);
        m.write_u32(0x18000 + STR_LENGTH_OFFSET, 10_000);
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0x18000)).is_err());
    }

    #[test]
    fn rejects_invalid_utf16() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x19000, 0x2000);
        m.write_u32(0x19000 + STR_LENGTH_OFFSET, 1);
        m.write_u32(0x19000 + STR_FLAGS_OFFSET, STR_WIDTH_MASK);
        m.write_u64(0x19000 + STR_BUFFER_OFFSET, 0x19800);
        m.write(0x19800, &[0x00, 0xD8]);
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0x19000)).is_err());
    }

    #[test]
    fn rejects_null_direct_data_pointer() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x1B000, 0x1000);
        m.write_u32(0x1B000 + STR_LENGTH_OFFSET, 4);
        m.write_u32(0x1B000 + STR_FLAGS_OFFSET, 0);
        m.write_u64(0x1B000 + STR_BUFFER_OFFSET, 0);
        assert!(read_runtime_string(&mut m, RuntimeStringAddress::new(0x1B000)).is_err());
    }
}
