//! Read-only runtime snapshots and the platform `live` subcommands.
//!
//! Contract (snapshot files): `snapshot capture` freezes a bounded
//! read-only view of the validated runtime into a portable artifact;
//! `snapshot inspect <file>` decodes one; `snapshot diff --old --new`
//! compares two. Snapshots are captured exclusively through the existing
//! read-only Windows backend in [`crate::live`] — this module adds no new
//! process-access capability.
//!
//! Contract (live platform commands): `live status` reports process/AIR
//! readiness; `live modules` lists loaded modules; `live verify-build`
//! checks the running process against the expected build identity
//! (`BhError::BuildMismatch`, exit 3, on drift); `live resolve <symbol>`
//! resolves a symbol to a module+RVA; `live snapshot` captures directly.
//! When live access is unavailable or disallowed these fail with
//! `BhError::LiveAccessDenied` (exit 5). Strictly read-only: no writes,
//! no injection, no hooks.
//!
//! Status: skeleton — implemented by the snapshot/live wave.

use crate::error::BhError;
use std::path::PathBuf;

/// CLI arguments for `snapshot <capture|inspect|diff>`.
#[derive(Debug, Clone, clap::Args)]
pub struct SnapshotArgs {
    #[command(subcommand)]
    pub command: SnapshotCommand,
}

#[derive(Debug, Clone, clap::Subcommand)]
pub enum SnapshotCommand {
    /// Capture a read-only runtime snapshot.
    Capture,
    /// Inspect a captured snapshot file.
    Inspect {
        /// Snapshot artifact path.
        #[arg(value_name = "SNAPSHOT")]
        snapshot: PathBuf,
    },
    /// Diff two snapshot artifacts.
    Diff {
        /// Older snapshot artifact.
        #[arg(long, value_name = "OLD")]
        old: PathBuf,
        /// Newer snapshot artifact.
        #[arg(long, value_name = "NEW")]
        new: PathBuf,
    },
}

/// CLI arguments for `live status`.
#[derive(Debug, Clone, clap::Args)]
pub struct LiveStatusArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `live modules`.
#[derive(Debug, Clone, clap::Args)]
pub struct LiveModulesArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `live verify-build`.
#[derive(Debug, Clone, clap::Args)]
pub struct LiveVerifyBuildArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `live resolve <symbol>`.
#[derive(Debug, Clone, clap::Args)]
pub struct LiveResolveArgs {
    /// Symbol to resolve to a module+RVA in the live process.
    #[arg(value_name = "SYMBOL")]
    pub symbol: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `live snapshot`.
#[derive(Debug, Clone, clap::Args)]
pub struct LiveSnapshotArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `snapshot` subcommand family.
pub fn run_snapshot(args: &SnapshotArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_snapshot"))
}

/// Entry point for `live status`.
pub fn run_live_status(args: &LiveStatusArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_live_status"))
}

/// Entry point for `live modules`.
pub fn run_live_modules(args: &LiveModulesArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_live_modules"))
}

/// Entry point for `live verify-build`.
pub fn run_live_verify_build(args: &LiveVerifyBuildArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_live_verify_build"))
}

/// Entry point for `live resolve <symbol>`.
pub fn run_live_resolve(args: &LiveResolveArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_live_resolve"))
}

/// Entry point for `live snapshot`.
pub fn run_live_snapshot(args: &LiveSnapshotArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("snapshot::run_live_snapshot"))
}
