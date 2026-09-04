//! SWF tag header parsing.
//!
//! Short tags carry their length in the low 6 bits of the header word; long
//! tags use `0x3F` there plus a following u32 length. The stream terminates
//! at the End tag (code 0).

use super::error::SwfError;

/// Maximum number of tags accepted from a single SWF.
pub const MAX_TAGS: usize = 65_536;

/// A parsed tag header. `payload` borrows the uncompressed SWF body.
#[allow(dead_code)] // payload slice used by tests; production uses offsets
#[derive(Debug, Clone)]
pub struct SwfTag<'a> {
    pub index: usize,
    pub code: u16,
    pub header_offset: usize,
    pub payload_offset: usize,
    pub payload_length: usize,
    pub payload: &'a [u8],
}

/// Iterate the tag stream of an uncompressed SWF body (starting after the
/// movie header). Stops at the End tag (code 0).
pub fn iter_tags(body: &[u8], start: usize) -> Result<Vec<SwfTag<'_>>, SwfError> {
    let mut tags = Vec::new();
    let mut pos = start;
    let mut index = 0usize;
    while pos < body.len() {
        if index >= MAX_TAGS {
            return Err(SwfError::ResourceLimit {
                what: "tag count",
                limit: MAX_TAGS,
            });
        }
        let header_offset = pos;
        if pos + 2 > body.len() {
            return Err(SwfError::UnexpectedEof {
                offset: pos,
                context: "tag header",
                needed: 2,
                remaining: body.len() - pos,
            });
        }
        let word = u16::from_le_bytes([body[pos], body[pos + 1]]);
        let code = word >> 6;
        let mut length = (word & 0x3F) as usize;
        pos += 2;
        if length == 0x3F {
            if pos + 4 > body.len() {
                return Err(SwfError::UnexpectedEof {
                    offset: pos,
                    context: "long tag length",
                    needed: 4,
                    remaining: body.len() - pos,
                });
            }
            length = u32::from_le_bytes([body[pos], body[pos + 1], body[pos + 2], body[pos + 3]])
                as usize;
            pos += 4;
            if length > body.len() - pos {
                return Err(SwfError::TagOutOfBounds {
                    code,
                    offset: header_offset,
                    length,
                    remaining: body.len() - pos,
                });
            }
        } else if pos + length > body.len() {
            return Err(SwfError::TagOutOfBounds {
                code,
                offset: header_offset,
                length,
                remaining: body.len() - pos,
            });
        }
        let payload_offset = pos;
        let payload = &body[payload_offset..payload_offset + length];
        if code == 0 {
            // End tag
            return Ok(tags);
        }
        tags.push(SwfTag {
            index,
            code,
            header_offset,
            payload_offset,
            payload_length: length,
            payload,
        });
        index += 1;
        pos += length;
    }
    Ok(tags)
}

/// SWF movie header FrameRate is a FIXED8.8 value: the raw u16 is an
/// integer scaled by 256 (60.0 fps encodes as 60 * 256 = 0x3C00).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixed8 {
    pub raw: u16,
}

impl Fixed8 {
    /// Frames per second: `raw / 256` (exact binary division).
    pub fn as_f64(self) -> f64 {
        f64::from(self.raw) / 256.0
    }
}

/// Parse the movie header (RECT + FIXED8 frame rate + frame count) that
/// precedes the tag stream, returning
/// `(frame_size, frame_rate, frame_count, tag_offset)`.
pub fn parse_movie_header(
    body: &[u8],
) -> Result<(super::bit_reader::FrameRect, Fixed8, u16, usize), SwfError> {
    let mut br = super::bit_reader::BitReader::new(body);
    let frame_size = br.read_rect()?;
    let rect_end = br.byte_position();
    if rect_end + 4 > body.len() {
        return Err(SwfError::UnexpectedEof {
            offset: rect_end,
            context: "movie header rate/count",
            needed: 4,
            remaining: body.len() - rect_end,
        });
    }
    let frame_rate = Fixed8 {
        raw: u16::from_le_bytes([body[rect_end], body[rect_end + 1]]),
    };
    let frame_count = u16::from_le_bytes([body[rect_end + 2], body[rect_end + 3]]);
    let tag_offset = rect_end + 4;
    Ok((frame_size, frame_rate, frame_count, tag_offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short_tag(code: u16, payload: &[u8]) -> Vec<u8> {
        let mut out = ((code << 6) | payload.len() as u16).to_le_bytes().to_vec();
        out.extend_from_slice(payload);
        out
    }

    fn long_tag(code: u16, payload: &[u8]) -> Vec<u8> {
        let mut out = ((code << 6) | 0x3F).to_le_bytes().to_vec();
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn parses_short_and_long_tags_and_stops_at_end() {
        let mut body = Vec::new();
        body.extend_from_slice(&short_tag(1, &[0xAA]));
        body.extend_from_slice(&long_tag(82, &[0u8; 100]));
        body.extend_from_slice(&short_tag(0, &[])); // End
        body.extend_from_slice(&short_tag(99, &[0xFF])); // must be ignored
        let tags = iter_tags(&body, 0).unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].code, 1);
        assert_eq!(tags[0].payload, &[0xAA]);
        assert_eq!(tags[1].code, 82);
        assert_eq!(tags[1].payload.len(), 100);
    }

    #[test]
    fn long_tag_out_of_bounds_is_structured_error() {
        let mut body = Vec::new();
        body.extend_from_slice(&long_tag(82, &[0u8; 10]));
        // Truncate the payload so the declared long length exceeds remaining
        let truncated = &body[..body.len() - 5];
        let err = iter_tags(truncated, 0).unwrap_err();
        assert!(matches!(err, SwfError::TagOutOfBounds { .. }));
    }

    #[test]
    fn short_tag_out_of_bounds_is_structured_error() {
        let body = vec![0x0A, 0x00, 0x01, 0x02]; // short tag len 10 but only 2 payload bytes
        let err = iter_tags(&body, 0).unwrap_err();
        assert!(matches!(err, SwfError::TagOutOfBounds { .. }));
    }

    #[test]
    fn movie_header_parses() {
        // RECT nbits=8 covering x 0..100, y 0..50: 5 + 4*8 = 37 bits -> 5 bytes.
        // Pack bit-by-bit so the payload occupies the top of the byte stream
        // (packing into the bottom of a u64 makes the leading bits read as 0).
        let mut bits: Vec<u8> = Vec::new();
        let mut push = |v: u32, n: u8| {
            for i in (0..n).rev() {
                bits.push(((v >> i) & 1) as u8);
            }
        };
        push(8, 5); // nbits
        push(0, 8); // xmin
        push(100, 8); // xmax
        push(0, 8); // ymin
        push(50, 8); // ymax
        let mut bytes = vec![0u8; bits.len().div_ceil(8)];
        for (i, b) in bits.iter().enumerate() {
            if *b == 1 {
                bytes[i / 8] |= 1 << (7 - (i % 8));
            }
        }
        let mut body = bytes.clone();
        body.extend_from_slice(&((30.0 * 256.0) as u16).to_le_bytes()); // FIXED8 30 fps
        body.extend_from_slice(&1u16.to_le_bytes());
        let (rect, rate, count, tag_offset) = parse_movie_header(&body).unwrap();
        assert_eq!(rect.xmax, 100);
        assert_eq!(rect.ymax, 50);
        assert_eq!(rate.raw, 30 * 256);
        assert_eq!(rate.as_f64(), 30.0);
        assert_eq!(count, 1);
        assert_eq!(tag_offset, 5 + 4);
    }

    #[test]
    fn fixed8_encodes_canonical_rates() {
        // 0 fps, 1 fps, a 29.97-ish representable value, and 60 fps.
        assert_eq!(Fixed8 { raw: 0 }.as_f64(), 0.0);
        assert_eq!(Fixed8 { raw: 256 }.as_f64(), 1.0);
        // nearest representable FIXED8 to 29.97 fps is 7672/256 = 29.96875
        assert_eq!(Fixed8 { raw: 7672 }.as_f64(), 29.96875);
        assert_eq!(Fixed8 { raw: 0x3C00 }.as_f64(), 60.0);
        // raw round-trip (division/multiplication by 256 are exact in binary)
        for raw in [0u16, 1, 255, 256, 0x3C00, u16::MAX] {
            let f = Fixed8 { raw };
            assert_eq!(f.raw, raw);
            assert_eq!((f.as_f64() * 256.0).round() as u16, raw);
        }
    }
}
