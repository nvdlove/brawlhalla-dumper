//! Error types for the standalone Brawlhalla dumper.
//!
//! Some variants are reserved for future Phases (live-memory, etc.) and
//! are kept as part of the public API.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DumperError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("static analysis error: {0}")]
    Analysis(String),

    #[error("abc error: {0}")]
    Abc(String),

    // -- reserved for future Phases --
    #[allow(dead_code)]
    #[error("parse error: {0}")]
    Parse(String),

    #[allow(dead_code)]
    #[error("not a directory: {0}")]
    NotDirectory(String),

    #[allow(dead_code)]
    #[error("argument error: {0}")]
    Argument(String),

    #[allow(dead_code)]
    #[error("discovery error: {0}")]
    Discovery(String),

    #[allow(dead_code)]
    #[error("comparison error: {0}")]
    Comparison(String),

    #[allow(dead_code)]
    #[error("swf error: {0}")]
    Swf(String),
}
