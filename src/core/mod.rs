//! Shared foundation for the platform-upgrade waves.
//!
//! Everything under `core` is pure and read-only: deterministic build
//! identity ([`build_id`]), the machine-readable artifact envelope
//! ([`envelope`]), and optional read-side configuration ([`config`]).
//!
//! Note for wave agents: this crate declares a local module named `core`,
//! which shadows the sysroot `core` crate in bare paths. Always refer to
//! this module through an explicit `crate::core::...` path.
//!
//! The confidence vocabulary is *not* duplicated here: it is re-exported
//! from the pre-existing [`crate::provenance`] module so every wave shares
//! one definition of [`Confidence`].

pub mod build_id;
pub mod config;
pub mod envelope;

pub use crate::provenance::{Confidence, DiscoveryMethod, ValueCategory, ValueProvenance};
pub use build_id::{build_id_string, identify_bytes, identify_path, BuildIdentity, PeHeaders};
pub use envelope::{ArtifactEnvelope, ToolInfo};
