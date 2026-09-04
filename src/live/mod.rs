//! Phase 3B **live** backend: real read-only process fingerprinting and
//! independent Adobe AIR runtime-anchor validation.
//!
//! This module is deliberately separate from `live_design` (the pure Phase 3A
//! model layer). Only the following read-only Windows APIs are used:
//!
//! ```text
//! OpenProcess, CloseHandle, GetProcessTimes, IsWow64Process2,
//! QueryFullProcessImageNameW, CreateToolhelp32Snapshot,
//! Process32First/Next, Module32First/Next, ReadProcessMemory,
//! VirtualQueryEx
//! ```
//!
//! Never requested: `PROCESS_ALL_ACCESS`, `PROCESS_VM_WRITE`,
//! `PROCESS_VM_OPERATION`, `PROCESS_CREATE_THREAD`,
//! `PROCESS_SUSPEND_RESUME`, `PROCESS_DUP_HANDLE`, or any mutation/stealth
//! API. All reads are bounded by explicit per-command byte budgets.

pub mod anchor_profile;
pub mod anchor_validation;
pub mod cmds;
pub mod error;
pub mod fingerprint;
pub mod handle;
pub mod memory;
pub mod modules;
pub mod output;
pub mod pe;
pub mod process;
pub mod runtime;
