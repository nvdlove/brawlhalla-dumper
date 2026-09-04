//! Minimal PE-header parsing and file fingerprinting.
//!
//! Parsing is pure over a byte slice so it is unit-testable without a
//! Windows target; hashing helpers only touch the filesystem.

use sha2::{Digest, Sha256};

/// Minimal PE identity extracted from a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeHeader {
    /// Whether an `MZ` DOS stub is present at offset 0.
    pub mz_ok: bool,
    /// Whether the `PE\0\0` signature is present.
    pub pe_ok: bool,
    /// `IMAGE_FILE_HEADER.Machine` (16-bit).
    pub machine: u16,
    /// `IMAGE_FILE_HEADER.NumberOfSections` (16-bit).
    pub number_of_sections: u16,
    /// `IMAGE_FILE_HEADER.TimeDateStamp`.
    pub timestamp: u32,
    /// `OptionalHeader.SizeOfImage`.
    pub size_of_image: u32,
}

impl PeHeader {
    /// True when the buffer looks like a loadable PE image.
    #[allow(dead_code)]
    pub fn is_pe(&self) -> bool {
        self.mz_ok && self.pe_ok
    }
}

/// Parse a PE header from the first bytes of a file or a loaded image.
pub fn parse_pe(data: &[u8]) -> Option<PeHeader> {
    let mz_ok = data.len() >= 0x40 && data[0] == b'M' && data[1] == b'Z';
    if !mz_ok {
        return None;
    }
    let e_lfanew = u32::from_le_bytes(data[0x3C..0x40].try_into().ok()?) as usize;
    // Signature + COFF header + first bytes of optional header.
    let sig = e_lfanew.checked_add(0x18)?;
    if sig + 4 > data.len() {
        return None;
    }
    let pe_ok = data[e_lfanew..e_lfanew + 4] == [b'P', b'E', 0, 0];
    if !pe_ok {
        return Some(PeHeader {
            mz_ok: true,
            pe_ok: false,
            machine: 0,
            number_of_sections: 0,
            timestamp: 0,
            size_of_image: 0,
        });
    }
    // IMAGE_FILE_HEADER layout (all offsets relative to the PE signature):
    //   +0x00 Signature(4) +0x04 Machine(2) +0x06 NumberOfSections(2)
    //   +0x08 TimeDateStamp(4) +0x0C PointerToSymbolTable(4)
    //   +0x10 NumberOfSymbols(4) +0x14 SizeOfOptionalHeader(2)
    //   +0x16 Characteristics(2)
    // Machine is a 16-bit field; the next 16 bits are NumberOfSections.
    let machine = u16::from_le_bytes(data[e_lfanew + 4..e_lfanew + 6].try_into().ok()?);
    let number_of_sections = u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?);
    let timestamp = u32::from_le_bytes(data[e_lfanew + 8..e_lfanew + 12].try_into().ok()?);
    // SizeOfImage: optional-header offset 0x38 (same position in PE32 and
    // PE32+); optional header starts at e_lfanew + 0x18.
    let soi_off = e_lfanew + 0x50;
    let size_of_image = if soi_off + 4 <= data.len() {
        u32::from_le_bytes(data[soi_off..soi_off + 4].try_into().ok()?)
    } else {
        0
    };
    Some(PeHeader {
        mz_ok: true,
        pe_ok: true,
        machine,
        number_of_sections,
        timestamp,
        size_of_image,
    })
}

/// Lowercase hex SHA-256 of a file.
pub fn sha256_file(path: &std::path::Path) -> Result<String, std::io::Error> {
    let data = std::fs::read(path)?;
    Ok(sha256_bytes(&data))
}

/// Lowercase hex SHA-256 of a byte slice.
pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let out = hasher.finalize();
    let mut s = String::with_capacity(64);
    for b in out {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// File size in bytes.
pub fn file_size(path: &std::path::Path) -> Result<u64, std::io::Error> {
    Ok(std::fs::metadata(path)?.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_pe(
        machine: u16,
        number_of_sections: u16,
        timestamp: u32,
        size_of_image: u32,
    ) -> Vec<u8> {
        let mut data = vec![0u8; 0x1000];
        data[0] = b'M';
        data[1] = b'Z';
        data[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        data[0x80..0x84].copy_from_slice(b"PE\0\0");
        data[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
        data[0x86..0x88].copy_from_slice(&number_of_sections.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&timestamp.to_le_bytes());
        // OptionalHeader.SizeOfImage: optional header at 0x80+0x18=0x98,
        // SizeOfImage at +0x38 => 0xD0.
        data[0xD0..0xD4].copy_from_slice(&size_of_image.to_le_bytes());
        data
    }

    #[test]
    fn parses_valid_pe() {
        let data = make_pe(0x8664, 5, 0x5A1B2C3D, 0x400000);
        let h = parse_pe(&data).unwrap();
        assert!(h.is_pe());
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 5);
        assert_eq!(h.timestamp, 0x5A1B2C3D);
        assert_eq!(h.size_of_image, 0x400000);
    }

    #[test]
    fn rejects_non_pe() {
        assert!(parse_pe(&[0u8; 64]).is_none());
        let mut data = make_pe(0x8664, 0, 0, 0);
        data[0] = b'X';
        assert!(parse_pe(&data).is_none());
    }

    #[test]
    fn rejects_truncated_buffer() {
        let data = make_pe(0x8664, 0, 0, 0);
        assert!(parse_pe(&data[..0x40]).is_none());
        // MZ present but no PE signature slot.
        let mut t = vec![0u8; 0x50];
        t[0] = b'M';
        t[1] = b'Z';
        let h = parse_pe(&t).unwrap();
        assert!(h.mz_ok && !h.pe_ok);
        assert!(!h.is_pe());
    }

    #[test]
    fn machine_is_read_as_16_bits_with_nonzero_sections() {
        // NumberOfSections = 0x0005 sits in the high 16 bits that the old
        // 4-byte u32 read would have folded into `machine` (0x00058664).
        let data = make_pe(0x8664, 0x0005, 0x5A1B2C3D, 0x400000);
        let h = parse_pe(&data).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 5);
        // The combined 32-bit word at e_lfanew+4 must NOT equal the machine.
        let combined = u32::from_le_bytes(data[0x84..0x88].try_into().unwrap());
        assert_ne!(combined, h.machine as u32);
        assert_eq!(h.machine, 0x8664);
    }

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
