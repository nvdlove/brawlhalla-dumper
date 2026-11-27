//! Pipeline orchestrator.
//!
//! Contract: `dump` runs the full read-only static pipeline in order —
//! build identity (`core::build_id`) → `pe` → `native` → `signatures` →
//! `offsets` → `layout` → `symbols` — writing one envelope-wrapped
//! artifact per stage into the output directory. `update --new`
//! re-runs the pipeline for a new build and reconciles it against the
//! build-history database via `migration` + `builds`. Read-only.
//!
//! Status: skeleton — implemented by the pipeline wave.

use crate::error::BhError;
use std::path::PathBuf;

/// CLI arguments for `dump`.
#[derive(Debug, Clone, clap::Args)]
pub struct DumpArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `update --new`.
#[derive(Debug, Clone, clap::Args)]
pub struct UpdateArgs {
    /// New build's PE binary or artifact directory.
    #[arg(long, value_name = "NEW")]
    pub new: PathBuf,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `dump` subcommand.
pub fn run_dump(args: &DumpArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("dump::run_dump"))
}

/// Entry point for the `update` subcommand.
pub fn run_update(args: &UpdateArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("dump::run_update"))
}
