//! Standards-correct AVM2 ABC analysis.
//!
//! Pipeline: SWF bytes -> container parse -> ABC block extraction -> ABC
//! syntax parse -> name resolution -> layout computation -> canonical dump.

pub mod build_scoped;
pub mod constant_pool;
pub mod error;
pub mod layout;
pub mod model;
pub mod multiname;
pub mod parser;
pub mod reader;
pub mod resolver;
pub mod traits;

pub use error::AbcError;

use crate::static_analysis::swf::{self, AbcBlock, SwfFile};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Aggregate error type for the ABC pipeline.
#[allow(dead_code)] // `Abc` variant retained for API completeness
#[derive(Debug)]
pub enum AbcPipelineError {
    Io(std::io::Error),
    Swf(swf::SwfError),
    Abc(AbcError),
    NoAbcBlocks,
}

impl std::fmt::Display for AbcPipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbcPipelineError::Io(e) => write!(f, "io error: {e}"),
            AbcPipelineError::Swf(e) => write!(f, "swf parse: {e}"),
            AbcPipelineError::Abc(e) => write!(f, "abc parse: {e}"),
            AbcPipelineError::NoAbcBlocks => write!(f, "no DoABC (tag 72/82) block found"),
        }
    }
}
impl std::error::Error for AbcPipelineError {}

/// Canonical `abc_dump.json` report. Run metadata is intentionally absent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbcDumpReport {
    pub schema_version: String,
    pub source_kind: String,
    pub swf: SwfSummary,
    pub abc_blocks: Vec<AbcBlockSummary>,
    pub classes: Vec<layout::AbcClassLayout>,
    pub interfaces: Vec<String>,
    pub warnings: Vec<String>,
}

/// Canonical report for an already-extracted raw AVM2 ABC buffer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawAbcDumpReport {
    pub schema_version: String,
    pub source_kind: String,
    pub input_sha256: String,
    pub byte_length: usize,
    pub minor_version: u16,
    pub major_version: u16,
    pub confirmed_mappings: Vec<build_scoped::ConfirmedClassMapping>,
    pub classes: Vec<layout::AbcClassLayout>,
    pub interfaces: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwfSummary {
    pub signature: String,
    pub version: u8,
    pub compression: String,
    pub declared_length: u32,
    pub actual_input_length: usize,
    pub decompressed_body_length: usize,
    pub frame_rate_raw: u16,
    pub frame_rate: f64,
    pub frame_count: u16,
    pub frame_size: serde_json::Value,
    pub tag_count: usize,
    pub tag_stream_offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbcBlockSummary {
    pub block_index: usize,
    pub tag_code: u16,
    pub tag_index: usize,
    pub tag_header_offset: usize,
    pub tag_payload_offset: usize,
    pub flags: u32,
    pub name: String,
    pub abc_byte_length: usize,
    pub abc_sha256: String,
    pub minor_version: u16,
    pub major_version: u16,
}

impl AbcBlockSummary {
    pub fn new(block: &AbcBlock, minor: u16, major: u16) -> Self {
        AbcBlockSummary {
            block_index: block.block_index,
            tag_code: block.tag_code,
            tag_index: block.tag_index,
            tag_header_offset: block.tag_header_offset,
            tag_payload_offset: block.tag_payload_offset,
            flags: block.flags,
            name: block.name.clone(),
            abc_byte_length: block.data.len(),
            abc_sha256: block.sha256(),
            minor_version: minor,
            major_version: major,
        }
    }
}

/// Analyze an already-extracted raw AVM2 ABC file on disk.
pub fn analyze_abc_file(path: &Path) -> Result<RawAbcDumpReport, AbcPipelineError> {
    let raw = std::fs::read(path).map_err(AbcPipelineError::Io)?;
    let abc = parser::parse_abc_runtime_compatible(&raw, 0).map_err(AbcPipelineError::Abc)?;
    let (classes, mut warnings) = layout::compute_layouts(&abc, 0, std::slice::from_ref(&abc));
    let mut interfaces = classes
        .iter()
        .filter(|c| c.instance_flags & model::InstanceInfo::CLASS_INTERFACE != 0)
        .map(|c| c.qname.clone())
        .collect::<Vec<_>>();
    interfaces.sort();
    interfaces.dedup();
    for class in &classes {
        warnings.extend(class.warnings.iter().cloned());
    }
    warnings.sort();
    warnings.dedup();
    let input_sha256 = crate::model::file_sha256(path);
    let confirmed_mappings = build_scoped::confirmed_mappings(&input_sha256, &classes);
    Ok(RawAbcDumpReport {
        schema_version: "1".to_string(),
        source_kind: "raw_abc".to_string(),
        input_sha256,
        byte_length: raw.len(),
        minor_version: abc.minor_version,
        major_version: abc.major_version,
        confirmed_mappings,
        classes,
        interfaces,
        warnings,
    })
}

/// Analyze a SWF file on disk and produce the canonical ABC dump.
pub fn analyze_swf_file(path: &Path) -> Result<AbcDumpReport, AbcPipelineError> {
    let raw = std::fs::read(path).map_err(AbcPipelineError::Io)?;
    let swf = SwfFile::parse(&raw).map_err(AbcPipelineError::Swf)?;
    let blocks = swf::extract_abc_blocks(&swf).map_err(AbcPipelineError::Swf)?;
    if blocks.is_empty() {
        return Err(AbcPipelineError::NoAbcBlocks);
    }
    build_report(&swf, &blocks)
}

/// Build the report from an already-parsed SWF and its ABC blocks.
pub fn build_report(swf: &SwfFile, blocks: &[AbcBlock]) -> Result<AbcDumpReport, AbcPipelineError> {
    let mut parsed = Vec::new();
    let mut block_summaries = Vec::new();
    let mut warnings = Vec::new();
    for block in blocks {
        match parser::parse_abc(&block.data, block.block_index) {
            Ok(abc) => {
                block_summaries.push(AbcBlockSummary::new(
                    block,
                    abc.minor_version,
                    abc.major_version,
                ));
                parsed.push(abc);
            }
            Err(e) => {
                warnings.push(format!(
                    "abc block {} (tag {}): {e}",
                    block.block_index, block.tag_code
                ));
            }
        }
    }
    if parsed.is_empty() {
        return Err(AbcPipelineError::NoAbcBlocks);
    }

    let mut classes = Vec::new();
    let mut interfaces = Vec::new();
    for (bi, abc) in parsed.iter().enumerate() {
        let (layouts, lw) = layout::compute_layouts(abc, bi, &parsed);
        warnings.extend(lw);
        for l in layouts {
            if l.instance_flags & model::InstanceInfo::CLASS_INTERFACE != 0 {
                interfaces.push(l.qname.clone());
            }
            classes.push(l);
        }
    }
    interfaces.sort();
    interfaces.dedup();

    // Deterministic ordering: blocks in tag order, classes in trait order.
    let swf_summary = SwfSummary {
        signature: swf.header.signature_str(),
        version: swf.header.version,
        compression: match swf.header.compression {
            swf::container::Compression::None => "none".to_string(),
            swf::container::Compression::Zlib => "zlib".to_string(),
        },
        declared_length: swf.header.declared_length,
        actual_input_length: swf.header.actual_input_length,
        decompressed_body_length: swf.header.decompressed_body_length,
        frame_rate_raw: swf.frame_rate.raw,
        frame_rate: swf.frame_rate.as_f64(),
        frame_count: swf.frame_count,
        frame_size: swf.frame_size.to_json(),
        tag_count: swf.tags.len(),
        tag_stream_offset: swf.tag_stream_offset,
    };

    Ok(AbcDumpReport {
        schema_version: "1".into(),
        source_kind: "direct_abc".into(),
        swf: swf_summary,
        abc_blocks: block_summaries,
        classes,
        interfaces,
        warnings,
    })
}
