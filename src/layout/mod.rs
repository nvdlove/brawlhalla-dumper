//! Structure layout inference.
//!
//! Contract: infer field offsets, strides, and vtable shapes for runtime
//! structures from static evidence (disassembly field accesses) and
//! validated snapshot buffers, and publish layout artifacts consumed by
//! `offsets`, `symbols`, and `dump`. Read-only.
//!
//! Status: skeleton — implemented by the layout wave.

use crate::error::BhError;

/// CLI arguments for `layouts`.
#[derive(Debug, Clone, clap::Args)]
pub struct LayoutsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `layouts` subcommand.
pub fn run_layouts(args: &LayoutsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("layout::run_layouts"))
}
