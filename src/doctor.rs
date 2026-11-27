//! Environment and toolchain self-diagnosis.
//!
//! Contract: `doctor` checks that the dumper can operate — config file
//! parses (`core::config`), required input artifacts exist and decode,
//! output directories are creatable, build DB is reachable — and reports
//! a pass/fail checklist. Diagnosis is read-only; it may create the
//! configured output directory probe file and immediately remove it, and
//! nothing else.
//!
//! Status: skeleton — implemented by the doctor wave.

use crate::error::BhError;

/// CLI arguments for `doctor`.
#[derive(Debug, Clone, clap::Args)]
pub struct DoctorArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `doctor` subcommand.
pub fn run_doctor(args: &DoctorArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("doctor::run_doctor"))
}
