//! Bounded binary reader for ABC structures.
//!
//! Every operation returns `Result`; errors carry an absolute byte offset,
//! a parsing context, and the requested/remaining byte counts.

use super::error::AbcError;

/// Resource limit for a single string length (bytes).
pub const MAX_STRING_BYTES: usize = 1 << 24;

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    context: &'static str,
    allow_overlong_u30: bool,
}

// Some primitives are exercised by tests and higher layers only.
#[allow(dead_code)]
impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8], context: &'static str) -> Self {
        Self {
            data,
            pos: 0,
            context,
            allow_overlong_u30: false,
        }
    }

    /// Permit non-canonical/overlong U30 encodings accepted by the AIR runtime.
    /// Bounds and the 30-bit value ceiling remain enforced.
    pub fn set_allow_overlong_u30(&mut self, allow: bool) {
        self.allow_overlong_u30 = allow;
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    pub fn context(&self) -> &'static str {
        self.context
    }

    pub fn set_context(&mut self, context: &'static str) {
        self.context = context;
    }

    fn eof(&self, needed: usize) -> AbcError {
        AbcError::UnexpectedEof {
            offset: self.pos,
            context: self.context,
            needed,
            remaining: self.remaining(),
        }
    }

    pub fn read_u8(&mut self) -> Result<u8, AbcError> {
        if self.remaining() < 1 {
            return Err(self.eof(1));
        }
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    pub fn read_u16_le(&mut self) -> Result<u16, AbcError> {
        if self.remaining() < 2 {
            return Err(self.eof(2));
        }
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    pub fn read_u32_le(&mut self) -> Result<u32, AbcError> {
        if self.remaining() < 4 {
            return Err(self.eof(4));
        }
        let v = u32::from_le_bytes([
            self.data[self.pos],
            self.data[self.pos + 1],
            self.data[self.pos + 2],
            self.data[self.pos + 3],
        ]);
        self.pos += 4;
        Ok(v)
    }

    pub fn read_f64_le(&mut self) -> Result<f64, AbcError> {
        let bytes = self.read_bytes(8)?;
        Ok(f64::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], AbcError> {
        if n > self.remaining() {
            return Err(self.eof(n));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn skip(&mut self, n: usize) -> Result<(), AbcError> {
        self.read_bytes(n).map(|_| ())
    }

    /// Read a null-terminated string (used by tag 82 names).
    pub fn read_c_string(&mut self) -> Result<String, AbcError> {
        let start = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != 0 {
            self.pos += 1;
        }
        if self.pos >= self.data.len() {
            return Err(self.eof(1));
        }
        let bytes = &self.data[start..self.pos];
        self.pos += 1; // terminator
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Strict U30: one to five bytes, at most 30 bits, no overlong encodings.
    pub fn read_u30(&mut self) -> Result<u32, AbcError> {
        let start = self.pos;
        let mut result: u32 = 0;
        for i in 0..5 {
            if self.remaining() < 1 {
                return Err(AbcError::UnexpectedEof {
                    offset: start,
                    context: self.context,
                    needed: 1,
                    remaining: 0,
                });
            }
            let b = self.data[self.pos];
            self.pos += 1;
            if i == 4 {
                // Fifth byte: only the low 2 bits may carry data (30 bits total).
                if b & 0xF0 != 0 {
                    return Err(AbcError::InvalidU30 {
                        offset: start,
                        context: self.context,
                        reason: "value exceeds 30 bits".to_string(),
                    });
                }
            }
            result |= ((b & 0x7F) as u32) << (i * 7);
            if b & 0x80 == 0 {
                let used = self.pos - start;
                // Reject overlong encodings: a zero terminator after
                // unnecessary continuation bytes.
                if !self.allow_overlong_u30 && used > 1 && b == 0x00 {
                    return Err(AbcError::InvalidU30 {
                        offset: start,
                        context: self.context,
                        reason: "overlong encoding".to_string(),
                    });
                }
                return Ok(result);
            }
            if i == 4 {
                return Err(AbcError::InvalidU30 {
                    offset: start,
                    context: self.context,
                    reason: "missing terminator within 5 bytes".to_string(),
                });
            }
        }
        unreachable!()
    }

    /// Read an AVM2 variable-length U32. Unlike U30 indices/counts, encoded
    /// integer constants may use the full 32-bit value domain.
    pub fn read_u32_encoded(&mut self) -> Result<u32, AbcError> {
        let start = self.pos;
        let mut result = 0u32;
        for i in 0..5 {
            if self.remaining() < 1 {
                return Err(AbcError::UnexpectedEof {
                    offset: start,
                    context: self.context,
                    needed: 1,
                    remaining: 0,
                });
            }
            let b = self.data[self.pos];
            self.pos += 1;
            if i == 4 {
                // 28 bits have already been consumed; only four data bits fit.
                // AIR-compatible mode mirrors the runtime's 32-bit truncation
                // for obfuscated encodings whose fifth byte carries junk high bits.
                if !self.allow_overlong_u30 && b & 0xF0 != 0 {
                    return Err(AbcError::InvalidU30 {
                        offset: start,
                        context: self.context,
                        reason: "encoded u32 exceeds 32 bits".to_string(),
                    });
                }
                result |= ((b & 0x0F) as u32) << 28;
                return Ok(result);
            }
            result |= ((b & 0x7F) as u32) << (i * 7);
            if b & 0x80 == 0 {
                return Ok(result);
            }
        }
        unreachable!()
    }

    /// Read an AVM2 variable-length S32. The encoded bit pattern uses the same
    /// five-byte envelope as U32 and is interpreted as two's-complement i32.
    pub fn read_s32_encoded(&mut self) -> Result<i32, AbcError> {
        Ok(self.read_u32_encoded()? as i32)
    }

    /// Read a u30 length followed by that many bytes (used by strings).
    pub fn read_length_prefixed_bytes(&mut self) -> Result<&'a [u8], AbcError> {
        let len = self.read_u30()? as usize;
        if len > MAX_STRING_BYTES {
            return Err(AbcError::ResourceLimit {
                what: "string length",
                limit: MAX_STRING_BYTES,
            });
        }
        self.read_bytes(len)
    }

    /// Consume any remaining bytes; used to verify a fully parsed block.
    pub fn require_consumed(&self) -> Result<(), AbcError> {
        if self.remaining() > 0 {
            return Err(AbcError::TrailingBytes {
                offset: self.pos,
                remaining: self.remaining(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u30_bytes(v: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut v = v;
        loop {
            let b = (v & 0x7F) as u8;
            v >>= 7;
            if v != 0 {
                out.push(b | 0x80);
            } else {
                out.push(b);
                break;
            }
        }
        out
    }

    #[test]
    fn u30_boundary_values() {
        for v in [0u32, 0x7F, 0x80, 0x3FFF, 0x4000, 0x1FFF_FFFF, 0x3FFF_FFFF] {
            let bytes = u30_bytes(v);
            let mut r = Reader::new(&bytes, "test");
            assert_eq!(r.read_u30().unwrap(), v, "value {v:#x}");
        }
    }

    #[test]
    fn u30_truncated_is_error() {
        let bytes = vec![0x80u8, 0x80]; // continuation without terminator
        let mut r = Reader::new(&bytes, "test");
        let err = r.read_u30().unwrap_err();
        assert!(matches!(err, AbcError::UnexpectedEof { .. }));
    }

    #[test]
    fn u30_overlong_is_error() {
        let bytes = vec![0x80u8, 0x00]; // value 0 encoded in two bytes
        let mut r = Reader::new(&bytes, "test");
        let err = r.read_u30().unwrap_err();
        assert!(matches!(err, AbcError::InvalidU30 { .. }));
    }

    #[test]
    fn u30_overlong_runtime_compatible_mode_is_accepted() {
        let bytes = vec![0x80u8, 0x00];
        let mut r = Reader::new(&bytes, "test");
        r.set_allow_overlong_u30(true);
        assert_eq!(r.read_u30().unwrap(), 0);
    }

    #[test]
    fn encoded_u32_accepts_full_32_bit_domain() {
        let bytes = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x0F];
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(r.read_u32_encoded().unwrap(), u32::MAX);
    }

    #[test]
    fn encoded_s32_preserves_twos_complement() {
        let bytes = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x0F];
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(r.read_s32_encoded().unwrap(), -1);
    }

    #[test]
    fn encoded_u32_runtime_mode_masks_fifth_byte_junk_high_bits() {
        let bytes = vec![0xE2, 0xFF, 0xFF, 0xFF, 0xFF];
        let mut strict = Reader::new(&bytes, "test");
        assert!(matches!(
            strict.read_u32_encoded(),
            Err(AbcError::InvalidU30 { .. })
        ));
        let mut compatible = Reader::new(&bytes, "test");
        compatible.set_allow_overlong_u30(true);
        assert_eq!(compatible.read_u32_encoded().unwrap(), 0xFFFF_FFE2);
    }

    #[test]
    fn u30_exceeding_30_bits_is_error() {
        // 5-byte encoding with high bits set in the 5th byte
        let bytes = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x7F];
        let mut r = Reader::new(&bytes, "test");
        let err = r.read_u30().unwrap_err();
        assert!(matches!(err, AbcError::InvalidU30 { .. }));
    }

    #[test]
    fn u30_missing_terminator_is_error() {
        let bytes = vec![0x80, 0x80, 0x80, 0x80, 0x80, 0x01];
        let mut r = Reader::new(&bytes, "test");
        let err = r.read_u30().unwrap_err();
        assert!(matches!(err, AbcError::InvalidU30 { .. }));
    }

    #[test]
    fn reads_scalars_bounded() {
        let bytes = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(r.read_u8().unwrap(), 1);
        assert_eq!(r.read_u16_le().unwrap(), 0x0302);
        assert_eq!(r.read_u32_le().unwrap(), 0x0706_0504);

        // The f64 read needs its own 8-byte buffer; the buffer above is
        // consumed by the three preceding reads.
        let fbytes = vec![0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C];
        let mut rf = Reader::new(&fbytes, "test");
        assert_eq!(
            rf.read_f64_le().unwrap(),
            f64::from_le_bytes([0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C])
        );
    }

    #[test]
    fn read_beyond_end_is_eof() {
        let bytes = vec![0x01];
        let mut r = Reader::new(&bytes, "test");
        let _ = r.read_u8().unwrap();
        let err = r.read_u32_le().unwrap_err();
        assert!(matches!(err, AbcError::UnexpectedEof { .. }));
    }

    #[test]
    fn c_string_reads_and_terminates() {
        let bytes = b"hello\x00world".to_vec();
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(r.read_c_string().unwrap(), "hello");
        assert_eq!(r.position(), 6);
    }

    #[test]
    fn require_consumed_detects_trailing_bytes() {
        let bytes = vec![0x01, 0x02];
        let mut r = Reader::new(&bytes, "test");
        let _ = r.read_u8().unwrap();
        let err = r.require_consumed().unwrap_err();
        assert!(matches!(err, AbcError::TrailingBytes { .. }));
    }
}
