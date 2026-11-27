//! Unified symbol database.
//!
//! Contract: merge the outputs of `native`, `signatures`, `offsets`, and
//! `migration` into one queryable symbol table carrying
//! [`crate::core::Confidence`] provenance per entry. `symbols` emits the
//! database; `search <substring>` is the ad-hoc query view. Read-only.
//!
//! Status: skeleton — implemented by the symbols wave.

use crate::error::BhError;

/// CLI arguments for `symbols`.
#[derive(Debug, Clone, clap::Args)]
pub struct SymbolsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `search <substring>`.
#[derive(Debug, Clone, clap::Args)]
pub struct SearchArgs {
    /// Case-insensitive substring matched against symbol names.
    #[arg(value_name = "SUBSTRING")]
    pub substring: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `symbols` subcommand.
pub fn run_symbols(args: &SymbolsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("symbols::run_symbols"))
}

/// Entry point for the `search <substring>` subcommand.
pub fn run_search(args: &SearchArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("symbols::run_search"))
}
