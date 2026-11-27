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

    // -- platform upgrade foundation --
    // Display strings for these variants use the `SCREAMING_CODE: detail`
    // convention so logs and CI can grep a stable code prefix.
    #[error("NOT_IMPLEMENTED: {0}")]
    NotImplemented(&'static str),

    #[allow(dead_code)]
    #[error("BUILD_MISMATCH: expected {expected}, found {found}")]
    BuildMismatch { expected: String, found: String },

    #[allow(dead_code)]
    #[error("SIGNATURE_COLLISION: symbol '{symbol}' matched {count} locations")]
    SignatureCollision { symbol: String, count: usize },

    #[allow(dead_code)]
    #[error("LIVE_ACCESS_DENIED: {reason}")]
    LiveAccessDenied { reason: String },

    #[allow(dead_code)]
    #[error("OFFSET_INVALID: {name}: {reason}")]
    OffsetInvalid { name: String, reason: String },

    #[error("INVALID_INPUT: {reason}")]
    InvalidInput { reason: String },

    #[allow(dead_code)]
    #[error(
        "AMBIGUOUS_MIGRATION: symbol '{symbol}' matched {} candidates: {}",
        .candidates.len(),
        .candidates.join(", ")
    )]
    AmbiguousMigration {
        symbol: String,
        candidates: Vec<String>,
    },
}

/// Canonical short alias used by the platform-upgrade modules.
pub type BhError = DumperError;

/// Process exit code: success (emitted by the CLI on `Ok`, never by an error).
///
/// Part of the documented contract; the process exit path never reads it.
#[allow(dead_code)]
pub const EXIT_SUCCESS: i32 = 0;
/// Process exit code: general failure.
pub const EXIT_GENERAL: i32 = 1;
/// Process exit code: invalid input (bad arguments, unreadable/invalid input data).
pub const EXIT_INVALID_INPUT: i32 = 2;
/// Process exit code: target build does not match the expected build identity.
pub const EXIT_BUILD_MISMATCH: i32 = 3;
/// Process exit code: verification failure (signature collision, invalid offset).
pub const EXIT_VERIFICATION_FAILED: i32 = 4;
/// Process exit code: runtime/live access unavailable or denied.
pub const EXIT_LIVE_UNAVAILABLE: i32 = 5;
/// Process exit code: cross-build migration is ambiguous.
pub const EXIT_AMBIGUOUS_MIGRATION: i32 = 6;

impl DumperError {
    /// Deterministic process exit code for CLI error propagation.
    ///
    /// The mapping is part of the platform contract:
    /// 0 success, 1 general, 2 invalid input, 3 build mismatch,
    /// 4 verification failure, 5 runtime access unavailable,
    /// 6 ambiguous migration.
    pub fn exit_code(&self) -> i32 {
        match self {
            DumperError::InvalidInput { .. } | DumperError::Argument(_) => EXIT_INVALID_INPUT,
            DumperError::BuildMismatch { .. } => EXIT_BUILD_MISMATCH,
            DumperError::SignatureCollision { .. } | DumperError::OffsetInvalid { .. } => {
                EXIT_VERIFICATION_FAILED
            }
            DumperError::LiveAccessDenied { .. } => EXIT_LIVE_UNAVAILABLE,
            DumperError::AmbiguousMigration { .. } => EXIT_AMBIGUOUS_MIGRATION,
            _ => EXIT_GENERAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_follow_the_platform_contract() {
        assert_eq!(
            DumperError::InvalidInput { reason: "x".into() }.exit_code(),
            2
        );
        assert_eq!(DumperError::Argument("x".into()).exit_code(), 2);
        assert_eq!(
            DumperError::BuildMismatch {
                expected: "a".into(),
                found: "b".into()
            }
            .exit_code(),
            3
        );
        assert_eq!(
            DumperError::SignatureCollision {
                symbol: "s".into(),
                count: 2
            }
            .exit_code(),
            4
        );
        assert_eq!(
            DumperError::OffsetInvalid {
                name: "n".into(),
                reason: "r".into()
            }
            .exit_code(),
            4
        );
        assert_eq!(
            DumperError::LiveAccessDenied { reason: "r".into() }.exit_code(),
            5
        );
        assert_eq!(
            DumperError::AmbiguousMigration {
                symbol: "s".into(),
                candidates: vec!["a".into(), "b".into()]
            }
            .exit_code(),
            6
        );
        assert_eq!(DumperError::NotImplemented("x").exit_code(), 1);
        assert_eq!(DumperError::Analysis("x".into()).exit_code(), 1);
    }

    #[test]
    fn new_variants_display_screaming_code_style() {
        assert_eq!(
            DumperError::NotImplemented("pe::run_pe").to_string(),
            "NOT_IMPLEMENTED: pe::run_pe"
        );
        assert_eq!(
            DumperError::BuildMismatch {
                expected: "a".into(),
                found: "b".into()
            }
            .to_string(),
            "BUILD_MISMATCH: expected a, found b"
        );
        assert_eq!(
            DumperError::AmbiguousMigration {
                symbol: "s".into(),
                candidates: vec!["b1".into(), "b2".into()]
            }
            .to_string(),
            "AMBIGUOUS_MIGRATION: symbol 's' matched 2 candidates: b1, b2"
        );
    }
}
