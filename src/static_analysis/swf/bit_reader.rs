//! Big-endian bit reader used to decode the SWF FrameSize RECT.

use super::error::SwfError;

/// Decoded SWF frame rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FrameRect {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl FrameRect {
    pub fn to_json(self) -> serde_json::Value {
        serde_json::json!({
            "xmin": self.xmin,
            "xmax": self.xmax,
            "ymin": self.ymin,
            "ymax": self.ymax,
        })
    }
}

/// Reads bits MSB-first from a byte slice.
pub struct BitReader<'a> {
    data: &'a [u8],
    bit_pos: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, bit_pos: 0 }
    }

    #[allow(dead_code)] // diagnostic helper
    pub fn bit_position(&self) -> usize {
        self.bit_pos
    }

    pub fn byte_position(&self) -> usize {
        self.bit_pos / 8
    }

    fn bits_remaining(&self) -> usize {
        self.data.len() * 8 - self.bit_pos
    }

    /// Read `n` unsigned bits (1..=32) big-endian.
    pub fn read_bits(&mut self, n: u8) -> Result<u32, SwfError> {
        if n == 0 || n > 32 {
            return Err(SwfError::InvalidRect {
                offset: self.byte_position(),
                reason: format!("invalid bit count {n}"),
            });
        }
        let n = n as usize;
        if self.bits_remaining() < n {
            return Err(SwfError::UnexpectedEof {
                offset: self.byte_position(),
                context: "rect bits",
                needed: n,
                remaining: self.bits_remaining(),
            });
        }
        let mut value: u32 = 0;
        for _ in 0..n {
            let byte = self.data[self.bit_pos / 8];
            let bit = (byte >> (7 - (self.bit_pos % 8))) & 1;
            value = (value << 1) | bit as u32;
            self.bit_pos += 1;
        }
        Ok(value)
    }

    /// Read `n` signed bits (two's complement) big-endian.
    pub fn read_signed(&mut self, n: u8) -> Result<i32, SwfError> {
        let raw = self.read_bits(n)? as i32;
        if n < 32 && (raw & (1 << (n - 1))) != 0 {
            // sign-extend
            Ok(raw | (!0i32) << n)
        } else {
            Ok(raw)
        }
    }

    /// Align to the next byte boundary.
    pub fn byte_align(&mut self) {
        self.bit_pos = (self.bit_pos + 7) & !7;
    }

    /// Decode a SWF RECT from the current position.
    pub fn read_rect(&mut self) -> Result<FrameRect, SwfError> {
        let start = self.byte_position();
        let nbits = self.read_bits(5)? as u8;
        if nbits == 0 {
            return Err(SwfError::InvalidRect {
                offset: start,
                reason: "nbits is zero".to_string(),
            });
        }
        let xmin = self.read_signed(nbits)?;
        let xmax = self.read_signed(nbits)?;
        let ymin = self.read_signed(nbits)?;
        let ymax = self.read_signed(nbits)?;
        self.byte_align();
        Ok(FrameRect {
            xmin,
            xmax,
            ymin,
            ymax,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect_bytes(nbits: u8, xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Vec<u8> {
        // Pack bits one at a time: nbits=15 needs 65 bits, which overflows a
        // u64 when packed at once, so build the bit list explicitly.
        let mut bits: Vec<u8> = Vec::new();
        let mut push = |v: u32, n: u8| {
            for i in (0..n).rev() {
                bits.push(((v >> i) & 1) as u8);
            }
        };
        push(nbits as u32, 5);
        let mask: u32 = if nbits == 32 {
            u32::MAX
        } else {
            (1u32 << nbits) - 1
        };
        push((xmin as u32) & mask, nbits);
        push((xmax as u32) & mask, nbits);
        push((ymin as u32) & mask, nbits);
        push((ymax as u32) & mask, nbits);
        let mut out = vec![0u8; bits.len().div_ceil(8)];
        for (i, b) in bits.iter().enumerate() {
            if *b == 1 {
                out[i / 8] |= 1 << (7 - (i % 8));
            }
        }
        out
    }

    #[test]
    fn rect_decodes_standard_frame() {
        // nbits 15: xmin 0, xmax 550, ymin 0, ymax 400 -> 9 bytes, aligned
        let bytes = rect_bytes(15, 0, 550, 0, 400);
        assert_eq!(bytes.len(), 9);
        let mut br = BitReader::new(&bytes);
        let r = br.read_rect().unwrap();
        assert_eq!(r.xmin, 0);
        assert_eq!(r.xmax, 550);
        assert_eq!(r.ymin, 0);
        assert_eq!(r.ymax, 400);
        assert_eq!(br.byte_position(), 9);
    }

    #[test]
    fn rect_handles_negative_coordinates() {
        let bytes = rect_bytes(16, -10, 10, -20, 20);
        let mut br = BitReader::new(&bytes);
        let r = br.read_rect().unwrap();
        assert_eq!(r.xmin, -10);
        assert_eq!(r.xmax, 10);
        assert_eq!(r.ymin, -20);
        assert_eq!(r.ymax, 20);
    }

    #[test]
    fn rect_rejects_zero_nbits() {
        // First 5 bits zero -> nbits 0
        let bytes = [0u8; 2];
        let mut br = BitReader::new(&bytes);
        let err = br.read_rect().unwrap_err();
        assert!(matches!(err, SwfError::InvalidRect { .. }));
    }

    #[test]
    fn rect_truncation_is_structured_error() {
        // nbits 31 requires 124 more bits but only 3 bytes exist
        let bytes = [0xF8u8, 0x00, 0x00];
        let mut br = BitReader::new(&bytes);
        let err = br.read_rect().unwrap_err();
        assert!(matches!(err, SwfError::UnexpectedEof { .. }));
    }

    #[test]
    fn read_bits_is_big_endian() {
        let mut br = BitReader::new(&[0b1010_0000]);
        assert_eq!(br.read_bits(4).unwrap(), 0b1010);
        assert_eq!(br.read_bits(4).unwrap(), 0);
    }
}
