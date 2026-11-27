//! AOB (array-of-bytes) signature engine.
//!
//! Contract: derive relocation-resistant wildcarded signatures from the
//! native function catalog, verify uniqueness within the target build
//! (a non-unique match fails with `BhError::SignatureCollision`), and
//! publish signature artifacts consumed by `offsets`, `symbols`, and
//! `migration`. Read-only: signatures are matched against static bytes,
//! never written anywhere.
//!
//! Status: skeleton — implemented by the signatures wave.

use crate::error::BhError;

/// CLI arguments for `signatures`.
#[derive(Debug, Clone, clap::Args)]
pub struct SignaturesArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `signature <symbol>`.
#[derive(Debug, Clone, clap::Args)]
pub struct SignatureArgs {
    /// Symbol whose signature is derived/verified.
    #[arg(value_name = "SYMBOL")]
    pub symbol: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `signatures` subcommand (catalog-wide pass).
pub fn run_signatures(args: &SignaturesArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("signatures::run_signatures"))
}

/// Entry point for the `signature <symbol>` subcommand (single symbol).
pub fn run_signature(args: &SignatureArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("signatures::run_signature"))
}
