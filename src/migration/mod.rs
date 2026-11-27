//! Cross-build comparison and migration.
//!
//! Contract: compare the artifacts of two build identities (`--old` and
//! `--new`), classify each known symbol as unchanged / relocated /
//! ambiguous / removed, and emit a migration report. A symbol matching
//! several candidates fails with `BhError::AmbiguousMigration` (exit 6);
//! a wrong target fails with `BhError::BuildMismatch` (exit 3). `verify`
//! re-checks previously accepted artifacts against a build.
//!
//! Status: skeleton — implemented by the migration wave.

use crate::error::BhError;
use std::path::PathBuf;

/// CLI arguments for `compare --old --new`.
#[derive(Debug, Clone, clap::Args)]
pub struct CompareArgs {
    /// Artifact directory or build id of the older build.
    #[arg(long, value_name = "OLD")]
    pub old: PathBuf,
    /// Artifact directory or build id of the newer build.
    #[arg(long, value_name = "NEW")]
    pub new: PathBuf,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `verify`.
#[derive(Debug, Clone, clap::Args)]
pub struct VerifyArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `compare` subcommand.
pub fn run_compare(args: &CompareArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("migration::run_compare"))
}

/// Entry point for the `verify` subcommand.
pub fn run_verify(args: &VerifyArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("migration::run_verify"))
}
