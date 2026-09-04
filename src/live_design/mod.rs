//! Phase 3A read-only live-memory **design** module.
//!
//! Everything in this module is pure, deterministic, and performs no process
//! access: typed addresses with checked arithmetic, process/module/match
//! epochs, the stale-pointer state machine, runtime fingerprints, validation
//! evidence and scoring, the fake-memory backend, and snapshot retry logic.
//!
//! The Phase 3B Windows backend will implement the `memory::MemoryReader`
//! interface contract; no Windows API is referenced or called here.
//!
//! Scope guard: this module intentionally contains none of
//! `OpenProcess` / `ReadProcessMemory` / `VirtualQueryEx` /
//! `EnumProcessModules` / `CreateToolhelp32Snapshot`.

pub mod address;
pub mod epoch;
pub mod fingerprint;
pub mod memory;
pub mod snapshot;
pub mod state;
pub mod validation;
