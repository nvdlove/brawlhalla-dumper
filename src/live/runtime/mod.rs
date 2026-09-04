//! Phase 3C runtime Tamarin metadata discovery layer.
//!
//! Pure over the [`crate::live::memory::LiveMemory`] trait: every discovery
//! function consumes a memory backend, an AIR module bounds context, typed
//! addresses, and scoped anchor records. The Windows API stays in the
//! `live::memory`/`live::process` layer, so all of this logic is
//! deterministically testable with `FakeLiveMemory`.
//!
//! Design notes vs the recommended file layout:
//!   - `scoped_anchors.rs`        -> `anchors.rs` (loads the committed subset)
//!   - `bounded_scan.rs`          -> `probe.rs` (object probe + bounded scan)
//!   - `object_probe.rs`          -> `probe.rs`
//!   - `abc_env.rs`/`domain.rs`   -> `metadata.rs` (relationship-driven chain)
//!   - `namespace.rs`/`multiname.rs`/`strings.rs` -> `strings.rs` + `names.rs`
//!   - `class_catalog.rs`         -> `class_catalog.rs`
//!   - `output.rs`                -> `output.rs`
//!
//! The extra modules (`pool.rs`, `repin.rs`, `traits.rs`) keep their roles.

pub mod action_fields;
pub mod address;
pub mod anchors;
pub mod class_catalog;
pub mod combat_fields;
pub mod entity_layout;
pub mod gameplay_fields;
pub mod gameplay_snapshot;
pub mod input_fields;
pub mod instances;
pub mod live_pools;
pub mod metadata;
pub mod mnht;
pub mod names;
pub mod object_vector;
pub mod output;
pub mod pool;
pub mod probe;
pub mod recovery_fields;
pub mod repin;
pub mod state_fields;
pub mod status_fields;
pub mod strings;
pub mod traits;
