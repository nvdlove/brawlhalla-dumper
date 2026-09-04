//! Typed errors for SWF container parsing.
//!
//! Every binary parsing error carries a byte offset, a context, and enough
//! structured fields for tests and JSON diagnostics.

use std::fmt;

/// Errors produced while parsing a SWF container.
#[allow(dead_code)] // full typed variant set; some variants await future raising sites
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwfError {
    UnexpectedEof {
        offset: usize,
        context: &'static str,
        needed: usize,
        remaining: usize,
    },
    InvalidSignature {
        offset: usize,
        found: [u8; 3],
    },
    UnsupportedCompression {
        kind: String,
    },
    DeclaredLengthMismatch {
        declared: u64,
        actual: u64,
    },
    InvalidRect {
        offset: usize,
        reason: String,
    },
    TagOutOfBounds {
        code: u16,
        offset: usize,
        length: usize,
        remaining: usize,
    },
    IntegerOverflow {
        offset: usize,
        what: &'static str,
    },
    ResourceLimit {
        what: &'static str,
        limit: usize,
    },
    Zlib(String),
}

impl fmt::Display for SwfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SwfError::UnexpectedEof { offset, context, needed, remaining } => write!(
                f,
                "unexpected eof at 0x{offset:x} in {context}: needed {needed} bytes, {remaining} remaining"
            ),
            SwfError::InvalidSignature { offset, found } => write!(
                f,
                "invalid swf signature at 0x{offset:x}: {:?} (expected FWS/CWS/ZWS)",
                String::from_utf8_lossy(found)
            ),
            SwfError::UnsupportedCompression { kind } => {
                write!(f, "unsupported swf compression: {kind}")
            }
            SwfError::DeclaredLengthMismatch { declared, actual } => write!(
                f,
                "declared swf length {declared} does not match actual {actual}"
            ),
            SwfError::InvalidRect { offset, reason } => {
                write!(f, "invalid rect at 0x{offset:x}: {reason}")
            }
            SwfError::TagOutOfBounds { code, offset, length, remaining } => write!(
                f,
                "tag {code} at 0x{offset:x} declares {length} payload bytes but only {remaining} remain"
            ),
            SwfError::IntegerOverflow { offset, what } => {
                write!(f, "integer overflow at 0x{offset:x} while {what}")
            }
            SwfError::ResourceLimit { what, limit } => {
                write!(f, "resource limit exceeded for {what}: limit {limit}")
            }
            SwfError::Zlib(e) => write!(f, "zlib decompression error: {e}"),
        }
    }
}

impl std::error::Error for SwfError {}
