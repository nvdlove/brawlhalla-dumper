//! Full PE intelligence for a target binary (imports, exports,
//! relocations, rich section metadata, debug/PDB hints).
//!
//! Contract: read-only static analysis of the PE file selected by the
//! global `--input`. Header-level identity already lives in
//! [`crate::core::build_id`]; this module owns everything deeper. Emits an
//! envelope-wrapped JSON artifact via [`crate::core::envelope`].
//!
//! Status: skeleton — implemented by the PE wave.

use crate::error::BhError;

/// CLI arguments for `pe`.
#[derive(Debug, Clone, clap::Args)]
pub struct PeArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `pe` subcommand.
pub fn run_pe(args: &PeArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("pe::run_pe"))
}
