//! SWF container analysis: header, decompression, movie header, tags, and
//! DoABC (tag 72 / tag 82) extraction.
//!
//! This layer never executes SWF content; it only parses bytes.

pub mod bit_reader;
pub mod container;
pub mod error;
pub mod tags;

pub use error::SwfError;

use std::path::Path;

/// Maximum number of ABC blocks accepted from one SWF.
pub const MAX_ABC_BLOCKS: usize = 1024;

/// A fully parsed SWF container (offsets only; payloads borrow `body`).
pub struct SwfFile {
    pub header: container::SwfHeader,
    pub frame_size: bit_reader::FrameRect,
    pub frame_rate: tags::Fixed8,
    pub frame_count: u16,
    pub tag_stream_offset: usize,
    pub tags: Vec<StoredTag>,
    body: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct StoredTag {
    pub index: usize,
    pub code: u16,
    pub header_offset: usize,
    pub payload_offset: usize,
    pub payload_length: usize,
}

#[allow(dead_code)] // public API helpers
impl SwfFile {
    /// Borrow the uncompressed SWF body.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Borrow a tag's payload.
    pub fn payload(&self, tag: &StoredTag) -> &[u8] {
        &self.body[tag.payload_offset..tag.payload_offset + tag.payload_length]
    }

    /// Parse the SWF from raw bytes.
    pub fn parse(raw: &[u8]) -> Result<SwfFile, SwfError> {
        let header = container::parse_header(raw)?;
        let body = container::decompress_body(&header, raw)?;
        let (frame_size, frame_rate, frame_count, tag_stream_offset) =
            tags::parse_movie_header(&body)?;
        let parsed_tags = tags::iter_tags(&body, tag_stream_offset)?;
        let stored: Vec<StoredTag> = parsed_tags
            .iter()
            .map(|t| StoredTag {
                index: t.index,
                code: t.code,
                header_offset: t.header_offset,
                payload_offset: t.payload_offset,
                payload_length: t.payload_length,
            })
            .collect();
        Ok(SwfFile {
            header,
            frame_size,
            frame_rate,
            frame_count,
            tag_stream_offset,
            tags: stored,
            body,
        })
    }
}

/// Metadata about one extracted ABC block.
#[derive(Debug, Clone)]
pub struct AbcBlock {
    pub block_index: usize,
    pub tag_code: u16,
    pub tag_index: usize,
    pub tag_header_offset: usize,
    pub tag_payload_offset: usize,
    pub flags: u32,
    pub name: String,
    pub data: Vec<u8>,
}

impl AbcBlock {
    pub fn sha256(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(&self.data);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Extract every supported ABC-bearing tag.
///
/// - Tag 82 (DoABC2): u32 flags + null-terminated name + ABC data.
/// - Tag 72 (DoABC legacy): ABC data directly (no flags/name framing).
pub fn extract_abc_blocks(swf: &SwfFile) -> Result<Vec<AbcBlock>, SwfError> {
    let mut blocks = Vec::new();
    for tag in &swf.tags {
        let payload = swf.payload(tag);
        match tag.code {
            82 => {
                if payload.len() < 5 {
                    return Err(SwfError::UnexpectedEof {
                        offset: tag.payload_offset,
                        context: "doabc2 flags+name",
                        needed: 5,
                        remaining: payload.len(),
                    });
                }
                let flags = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
                let mut name_end = 4;
                while name_end < payload.len() && payload[name_end] != 0 {
                    name_end += 1;
                }
                if name_end >= payload.len() {
                    return Err(SwfError::UnexpectedEof {
                        offset: tag.payload_offset + name_end,
                        context: "doabc2 name terminator",
                        needed: 1,
                        remaining: payload.len() - name_end,
                    });
                }
                let name = String::from_utf8_lossy(&payload[4..name_end]).into_owned();
                let abc = &payload[name_end + 1..];
                if abc.is_empty() {
                    return Err(SwfError::UnexpectedEof {
                        offset: tag.payload_offset + name_end + 1,
                        context: "doabc2 abc data",
                        needed: 1,
                        remaining: 0,
                    });
                }
                blocks.push(AbcBlock {
                    block_index: blocks.len(),
                    tag_code: 82,
                    tag_index: tag.index,
                    tag_header_offset: tag.header_offset,
                    tag_payload_offset: tag.payload_offset,
                    flags,
                    name,
                    data: abc.to_vec(),
                });
            }
            72 => {
                if payload.is_empty() {
                    return Err(SwfError::UnexpectedEof {
                        offset: tag.payload_offset,
                        context: "doabc abc data",
                        needed: 1,
                        remaining: 0,
                    });
                }
                blocks.push(AbcBlock {
                    block_index: blocks.len(),
                    tag_code: 72,
                    tag_index: tag.index,
                    tag_header_offset: tag.header_offset,
                    tag_payload_offset: tag.payload_offset,
                    flags: 0,
                    name: String::new(),
                    data: payload.to_vec(),
                });
            }
            _ => {}
        }
        if blocks.len() > MAX_ABC_BLOCKS {
            return Err(SwfError::ResourceLimit {
                what: "abc block count",
                limit: MAX_ABC_BLOCKS,
            });
        }
    }
    Ok(blocks)
}

/// Read a SWF from disk and extract its ABC blocks.
#[allow(dead_code)]
pub fn read_abc_blocks(path: &Path) -> Result<(SwfFile, Vec<AbcBlock>), SwfError> {
    let raw = std::fs::read(path).map_err(|e| SwfError::Zlib(e.to_string()))?;
    let swf = SwfFile::parse(&raw)?;
    let blocks = extract_abc_blocks(&swf)?;
    Ok((swf, blocks))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_fixture_parses_with_single_abc_block() {
        let raw = std::fs::read("tests/fixtures/synthetic_entity.swf").unwrap();
        let swf = SwfFile::parse(&raw).unwrap();
        assert_eq!(swf.frame_size.xmax, 550);
        assert_eq!(swf.frame_rate.raw, 0x3C00); // FIXED8: 60.0 * 256
        assert_eq!(swf.frame_rate.as_f64(), 60.0);
        assert_eq!(swf.frame_count, 1);
        let blocks = extract_abc_blocks(&swf).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tag_code, 82);
        assert_eq!(blocks[0].name, "");
        assert_eq!(blocks[0].flags, 0);
        assert!(!blocks[0].data.is_empty());
    }

    #[test]
    fn cws_fixture_decompresses_and_parses() {
        let raw = std::fs::read("tests/fixtures/synthetic_entity_cws.swf").unwrap();
        let swf = SwfFile::parse(&raw).unwrap();
        assert_eq!(swf.header.compression, container::Compression::Zlib);
        let blocks = extract_abc_blocks(&swf).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tag_code, 82);
    }

    #[test]
    fn tag72_fixture_parses() {
        let raw = std::fs::read("tests/fixtures/synthetic_entity_tag72.swf").unwrap();
        let swf = SwfFile::parse(&raw).unwrap();
        let blocks = extract_abc_blocks(&swf).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].tag_code, 72);
        assert_eq!(blocks[0].name, "");
        assert_eq!(blocks[0].flags, 0);
    }

    #[test]
    fn two_block_fixture_parses_both_abc_blocks() {
        let raw = std::fs::read("tests/fixtures/synthetic_entity_two_blocks.swf").unwrap();
        let swf = SwfFile::parse(&raw).unwrap();
        let blocks = extract_abc_blocks(&swf).unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].block_index, 0);
        assert_eq!(blocks[1].block_index, 1);
    }

    #[test]
    fn malformed_corpus_never_panics() {
        use std::panic;
        let dir = std::fs::read_dir("tests/fixtures/malformed").unwrap();
        let mut paths = Vec::new();
        for entry in dir {
            let entry = entry.unwrap();
            if entry.path().extension().and_then(|e| e.to_str()) == Some("bin") {
                paths.push(entry.path());
            }
        }
        assert!(!paths.is_empty(), "malformed corpus must not be empty");
        for path in paths {
            let raw = std::fs::read(&path).unwrap();
            let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
                // Feed the raw bytes through the full static pipeline; every
                // layer must return a structured result, never panic.
                if let Ok(swf) = SwfFile::parse(&raw) {
                    if let Ok(blocks) = extract_abc_blocks(&swf) {
                        for b in &blocks {
                            let _ = crate::static_analysis::abc::parser::parse_abc(
                                &b.data,
                                b.block_index,
                            );
                        }
                    }
                }
            }));
            assert!(
                outcome.is_ok(),
                "malformed fixture {} caused a panic",
                path.display()
            );
        }
    }
}
