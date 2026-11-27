//! Known-offset ingestion and validation.
//!
//! Contract: ingest curated offset records (TOML/JSON), validate each
//! against the current build's signature/structural evidence, and publish
//! the validated offset table consumed by `symbols`, `dump`, and `layout`.
//! A record that fails validation fails the run with
//! `BhError::OffsetInvalid` (exit 4). Read-only.
//!
//! Status: skeleton — implemented by the offsets wave.

use crate::error::BhError;

/// CLI arguments for `offsets`.
#[derive(Debug, Clone, clap::Args)]
pub struct OffsetsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `offset <name>`.
#[derive(Debug, Clone, clap::Args)]
pub struct OffsetArgs {
    /// Offset record name to inspect/validate.
    #[arg(value_name = "NAME")]
    pub name: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `offsets` subcommand (validate and emit all).
pub fn run_offsets(args: &OffsetsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("offsets::run_offsets"))
}

/// Entry point for the `offset <name>` subcommand (single record).
pub fn run_offset(args: &OffsetArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("offsets::run_offset"))
}
