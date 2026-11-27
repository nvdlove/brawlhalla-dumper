//! Build-history database.
//!
//! Contract: append-only registry of known build identities
//! ([`crate::core::build_id::BuildIdentity`]) and their artifact links.
//! `builds list` enumerates, `builds inspect <id>` shows one record,
//! `builds diff --old --new` compares two records, `builds latest` prints
//! the most recent registration. The database location defaults from
//! `bh-dumper.toml` (`build_db`) and may be overridden by `--build-id`/
//! `--output` context. Read-only with respect to the game; the database
//! file itself is written only via atomic envelope writes.
//!
//! Status: skeleton — implemented by the builds wave.

use crate::error::BhError;

/// CLI arguments for `builds <list|inspect|diff|latest>`.
#[derive(Debug, Clone, clap::Args)]
pub struct BuildsArgs {
    #[command(subcommand)]
    pub command: BuildsCommand,
}

#[derive(Debug, Clone, clap::Subcommand)]
pub enum BuildsCommand {
    /// List all registered builds.
    List,
    /// Inspect one registered build.
    Inspect {
        /// Build id (`brawlhalla-<arch>-<ts>-<sha12>`).
        #[arg(value_name = "BUILD_ID")]
        build_id: String,
    },
    /// Diff two registered builds.
    Diff {
        /// Older build id.
        #[arg(long, value_name = "OLD")]
        old: String,
        /// Newer build id.
        #[arg(long, value_name = "NEW")]
        new: String,
    },
    /// Show the most recently registered build.
    Latest,
}

/// Entry point for the `builds` subcommand family.
pub fn run_builds(args: &BuildsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("builds::run_builds"))
}
