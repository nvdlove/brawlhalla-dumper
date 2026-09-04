//! SWF header parsing and decompression.
//!
//! Supported signatures: `FWS` (uncompressed), `CWS` (zlib), `ZWS`
//! (LZMA — returned as a structured `UnsupportedCompression` error).

use super::error::SwfError;
use std::io::Read;

/// Documented resource limits for the container layer.
pub const MAX_INPUT_LENGTH: usize = 512 * 1024 * 1024;
pub const MAX_DECOMPRESSED_LENGTH: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Zlib,
}

#[derive(Debug, Clone)]
pub struct SwfHeader {
    pub signature: [u8; 3],
    pub version: u8,
    pub declared_length: u32,
    pub compression: Compression,
    pub actual_input_length: usize,
    pub decompressed_body_length: usize,
}

impl SwfHeader {
    pub fn signature_str(&self) -> String {
        String::from_utf8_lossy(&self.signature).into_owned()
    }
}

/// Parse the 8-byte SWF header.
pub fn parse_header(raw: &[u8]) -> Result<SwfHeader, SwfError> {
    if raw.len() < 8 {
        return Err(SwfError::UnexpectedEof {
            offset: raw.len(),
            context: "swf header",
            needed: 8,
            remaining: raw.len(),
        });
    }
    if raw.len() > MAX_INPUT_LENGTH {
        return Err(SwfError::ResourceLimit {
            what: "input length",
            limit: MAX_INPUT_LENGTH,
        });
    }
    let signature: [u8; 3] = [raw[0], raw[1], raw[2]];
    let compression = match &signature {
        b"FWS" => Compression::None,
        b"CWS" => Compression::Zlib,
        b"ZWS" => {
            return Err(SwfError::UnsupportedCompression {
                kind: "ZWS (LZMA)".into(),
            });
        }
        _ => {
            return Err(SwfError::InvalidSignature {
                offset: 0,
                found: signature,
            });
        }
    };
    let version = raw[3];
    let declared_length = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
    if declared_length > MAX_DECOMPRESSED_LENGTH {
        return Err(SwfError::ResourceLimit {
            what: "declared length",
            limit: MAX_DECOMPRESSED_LENGTH,
        });
    }
    let actual_input_length = raw.len();
    let decompressed_body_length = declared_length.saturating_sub(8);
    Ok(SwfHeader {
        signature,
        version,
        declared_length: declared_length as u32,
        compression,
        actual_input_length,
        decompressed_body_length,
    })
}

/// Decompress a zlib SWF body with a hard cap of `allowed + 1` output bytes.
/// Exposed for tests so the bound can be asserted directly.
pub fn decompress_zlib_bounded(compressed: &[u8], allowed: usize) -> Result<Vec<u8>, SwfError> {
    let mut decoder = flate2::read::ZlibDecoder::new(compressed).take(allowed as u64 + 1);
    let mut body = Vec::with_capacity(allowed.min(1 << 20));
    let io_result = decoder.read_to_end(&mut body);
    // Check the produced-length bound first: a decoder error that only happens
    // because the Take cap cut the stream is the bound working, not corruption.
    if body.len() > allowed {
        return Err(SwfError::DeclaredLengthMismatch {
            declared: (8 + allowed) as u64,
            actual: (8 + body.len()) as u64,
        });
    }
    io_result.map_err(|e| SwfError::Zlib(e.to_string()))?;
    Ok(body)
}

/// Return the uncompressed SWF body (everything after the 8-byte header).
pub fn decompress_body(header: &SwfHeader, raw: &[u8]) -> Result<Vec<u8>, SwfError> {
    let declared = header.declared_length as usize;
    match header.compression {
        Compression::None => {
            // Policy: declared length must equal actual file length (fatal on mismatch).
            if raw.len() != declared {
                return Err(SwfError::DeclaredLengthMismatch {
                    declared: declared as u64,
                    actual: raw.len() as u64,
                });
            }
            Ok(raw[8..].to_vec())
        }
        Compression::Zlib => {
            let compressed = &raw[8..];
            if compressed.is_empty() {
                return Err(SwfError::UnexpectedEof {
                    offset: 8,
                    context: "zlib payload",
                    needed: 1,
                    remaining: 0,
                });
            }
            // Bound the decompressor itself: at most `allowed + 1` output bytes
            // are ever produced before the stream is cut. A corrupt archive can
            // never expand beyond the declared/allowed bound, no matter how
            // large its compressed input claims to be.
            let body = decompress_zlib_bounded(compressed, header.decompressed_body_length)?;
            // Policy: decompressed length must equal declared body length (fatal on mismatch).
            if 8 + body.len() != declared {
                return Err(SwfError::DeclaredLengthMismatch {
                    declared: declared as u64,
                    actual: (8 + body.len()) as u64,
                });
            }
            if body.len() > MAX_DECOMPRESSED_LENGTH {
                return Err(SwfError::ResourceLimit {
                    what: "decompressed length",
                    limit: MAX_DECOMPRESSED_LENGTH,
                });
            }
            Ok(body)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fws_header(declared: u32) -> Vec<u8> {
        let mut h = b"FWS".to_vec();
        h.push(14);
        h.extend_from_slice(&declared.to_le_bytes());
        h
    }

    #[test]
    fn fws_header_parses() {
        let h = parse_header(&fws_header(100)).unwrap();
        assert_eq!(h.compression, Compression::None);
        assert_eq!(h.declared_length, 100);
        assert_eq!(h.signature_str(), "FWS");
    }

    #[test]
    fn fws_length_mismatch_is_structured_error() {
        let raw = fws_header(100);
        let h = parse_header(&raw).unwrap();
        let err = decompress_body(&h, &raw).unwrap_err();
        assert!(matches!(err, SwfError::DeclaredLengthMismatch { .. }));
    }

    #[test]
    fn cws_roundtrips_via_zlib() {
        let body = vec![0xAAu8; 64];
        let mut raw = b"CWS".to_vec();
        raw.push(14);
        raw.extend_from_slice(&(8 + body.len() as u32).to_le_bytes());
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut enc, &body).unwrap();
        raw.extend_from_slice(&enc.finish().unwrap());
        let h = parse_header(&raw).unwrap();
        assert_eq!(h.compression, Compression::Zlib);
        let out = decompress_body(&h, &raw).unwrap();
        assert_eq!(out, body);
    }

    #[test]
    fn zws_is_structured_unsupported() {
        let mut raw = b"ZWS".to_vec();
        raw.push(14);
        raw.extend_from_slice(&100u32.to_le_bytes());
        let err = parse_header(&raw).unwrap_err();
        assert!(matches!(err, SwfError::UnsupportedCompression { .. }));
    }

    #[test]
    fn invalid_signature_is_structured_error() {
        let err = parse_header(b"XXX\x0e\x00\x00\x00\x00").unwrap_err();
        assert!(matches!(err, SwfError::InvalidSignature { .. }));
    }

    #[test]
    fn truncated_header_is_structured_error() {
        let err = parse_header(b"FWS\x0e\x00").unwrap_err();
        assert!(matches!(err, SwfError::UnexpectedEof { .. }));
    }

    #[test]
    fn cws_expansion_cannot_exceed_allowed_bound() {
        // Declared body length 16, but the compressed stream expands to 8 MiB.
        // The take(allowed + 1) cap must cut the stream so no unbounded buffer
        // is ever produced and the mismatch is reported structurally.
        let big_body = vec![0x00u8; 8 * 1024 * 1024];
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut enc, &big_body).unwrap();
        let compressed = enc.finish().unwrap();

        // Direct bound proof: any allowed bound below the true 8 MiB expansion
        // is cut — the decoder never emits more than allowed + 1 bytes and the
        // result is a structured DeclaredLengthMismatch, never an allocation
        // sized by the compressed input.
        for allowed in [16usize, 17, 1024] {
            let err = decompress_zlib_bounded(&compressed, allowed).unwrap_err();
            assert!(
                matches!(err, SwfError::DeclaredLengthMismatch { .. }),
                "allowed={allowed} must be rejected structurally"
            );
        }

        // Full-pipeline proof: declared 16 vs produced 17 is a mismatch error.
        let mut raw = b"CWS".to_vec();
        raw.push(14);
        raw.extend_from_slice(&(8 + 16u32).to_le_bytes());
        raw.extend_from_slice(&compressed);
        let h = parse_header(&raw).unwrap();
        let err = decompress_body(&h, &raw).unwrap_err();
        assert!(matches!(err, SwfError::DeclaredLengthMismatch { .. }));
    }
}
