//! CLI command implementations for the live backend.
//!
//! Windows-only orchestration lives in `windows_impl`; other platforms return
//! `PlatformUnsupported` so the crate still compiles with normal semantics.

use crate::live::error::LiveError;
use std::path::PathBuf;

pub struct FingerprintArgs {
    pub pid: Option<u32>,
    pub process_name: Option<String>,
    pub out: PathBuf,
    pub modules_out: Option<PathBuf>,
    pub pretty: bool,
}

pub struct ValidateArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub pid: Option<u32>,
    pub probe_historical_candidates: bool,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: repin the PlayerToplevel->PlayerAvmCore back-reference.
pub struct RepinArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: inspect the AVM runtime metadata graph.
pub struct InspectArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: walk the runtime class registry (gated).
pub struct ProbeLivePoolsArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub max_pools: usize,
    pub pretty: bool,
}

/// Phase 3C.2: extract one validated live PoolObject ScriptBuffer as ABC bytes.
pub struct DumpPoolAbcArgs {
    pub fingerprint_path: PathBuf,
    pub pool_index: usize,
    pub out: PathBuf,
}

/// Phase 3C: walk the runtime class registry (gated).
pub struct WalkClassesArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub filter: Option<String>,
    pub pool_index: Option<usize>,
    pub max_classes: usize,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3D: bounded read-only discovery of ScriptObject instances from a
/// build-scoped semantic Traits bridge.
pub struct ProbeInstancesArgs {
    pub fingerprint_path: PathBuf,
    pub bridge_path: PathBuf,
    pub out: PathBuf,
    pub max_scan_mib: u64,
    pub pretty: bool,
}

/// Phase 7A: decode stable PowerID/name identities from an authenticated current-epoch PowerType instance scan.
pub struct DumpPowerIdentitiesArgs {
    pub fingerprint_path: PathBuf,
    pub instances_path: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}
/// Phase 7C: discover and decode stable ItemType identities from the current exact-build runtime.
pub struct DumpItemIdentitiesArgs {
    pub fingerprint_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub max_scan_mib: u64,
    pub pretty: bool,
}
/// Phase 7C: discover stable ItemSpawn/Hazard/MovingPlatform state for the current exact-build runtime.
pub struct DumpWorldObjectsArgs {
    pub fingerprint_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub max_scan_mib: u64,
    pub pretty: bool,
}
/// Phase 7C: discover stable live spawned-item state for the current exact-build runtime.
pub struct DumpLiveItemsArgs {
    pub fingerprint_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub max_scan_mib: u64,
    pub pretty: bool,
}
/// Phase 7D: decode the validated local Entity's visual animation state through
/// Entity -> _-I44 -> _-mk. Output is address-free and read-only.
pub struct DumpAnimationStateArgs {
    pub fingerprint_path: PathBuf,
    pub snapshot_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub power_instances_path: Option<PathBuf>,
    pub out: PathBuf,
    pub pretty: bool,
}
/// Phase 7D: fast passive sampling of the validated local Entity animation + active Power timing.
pub struct CaptureAnimationTransitionArgs {
    pub fingerprint_path: PathBuf,
    pub snapshot_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub duration_ms: u64,
    pub interval_ms: u64,
    pub pretty: bool,
}
/// Phase 7E: enumerate the authenticated current animation registry into an address-free catalog.
pub struct DumpAnimationCatalogArgs {
    pub fingerprint_path: PathBuf,
    pub snapshot_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}
/// Phase 7E: revalidate the authenticated PowerType population and publish stable Power -> CastAnim links.
pub struct DumpPowerAnimationLinksArgs {
    pub fingerprint_path: PathBuf,
    pub power_instances_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub animation_catalog_path: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}
/// Phase 7F: discover all loaded animation registries and publish an address-free corpus.
pub struct DumpAnimationCorpusArgs {
    pub fingerprint_path: PathBuf,
    pub class_catalog_path: PathBuf,
    pub out: PathBuf,
    pub max_scan_mib: u64,
    pub pretty: bool,
} // Phase 3D: lightweight snapshots from epoch-local roots already proven by
/// `probe-instances`.
pub struct ProbeGameplaySnapshotArgs {
    pub fingerprint_path: PathBuf,
    pub roots_path: PathBuf,
    pub bridge_path: PathBuf,
    pub class_catalog_path: Option<PathBuf>,
    pub out: PathBuf,
    pub repeat: usize,
    pub delay_ms: u64,
    pub continue_after_active: bool,
    pub skip_vtable_refresh: bool,
    pub pretty: bool,
}

/// Phase 3C: metadata-only comparison of runtime vs static classes.
pub struct CompareStaticArgs {
    pub runtime_path: PathBuf,
    pub static_path: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

/// Phase 3C.1: bounded header probe + layout repin of PoolObject::namedTraits
/// as a MultinameTraitsHashtable.
pub struct ProbeNamedTraitsArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub profile_out: Option<PathBuf>,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Fingerprint command target-memory read budget (1 MiB).
pub const FINGERPRINT_BUDGET: u64 = 1 << 20;
/// Anchor-validation target-memory read budget (4 MiB).
pub const ANCHOR_BUDGET: u64 = 4 << 20;
/// Hard wall-clock budget for either live command (30 s).
pub const TIME_BUDGET_SECS: u64 = 30;

/// Maximum repeat samples and delay for `validate-air-anchors`.
pub const MAX_REPEAT: usize = 20;
pub const MAX_DELAY_MS: u64 = 2000;
/// Phase 3C per-command read budgets.
pub const REPIN_BUDGET: u64 = 8 << 20;
pub const INSPECT_BUDGET: u64 = 16 << 20;
pub const WALK_BUDGET: u64 = 32 << 20;
pub const LIVE_POOLS_BUDGET: u64 = 64 << 20;
/// Phase 3D read budget: fixed 512 MiB VTable discovery plus up to 1 GiB
/// family-constrained ScriptObject coverage and bounded validation overhead.
pub const INSTANCE_DISCOVERY_BUDGET: u64 = 1600 << 20;
/// Lightweight Phase 3D root-reuse snapshot budget (4 MiB).
pub const GAMEPLAY_SNAPSHOT_BUDGET: u64 = 4 << 20;
/// Optional semantic-VTable refresh uses the same proven 512 MiB Stage-1
/// coverage as `probe-instances`, but performs no ScriptObject heap scan.
pub const GAMEPLAY_VTABLE_REFRESH_BUDGET: u64 = 544 << 20;
pub const MAX_GAMEPLAY_SNAPSHOT_REPEAT: usize = 120;
/// Phase 3D post-scan roster reacquisition window. A GameType roster can be
/// structurally valid but transiently empty during death/respawn or match-state
/// churn. Re-read the live Game fields for up to ~2 seconds before concluding
/// that there is no active Entity. Every candidate is still fully validated.
pub const ROSTER_REACQUIRE_ATTEMPTS: usize = 40;
pub const ROSTER_REACQUIRE_DELAY_MS: u64 = 50;
/// Phase 3C.2 pool ABC extraction budget (metadata + up to 16 MiB payload).
pub const DUMP_POOL_ABC_BUDGET: u64 = 20 << 20;
pub const MAX_POOL_ABC_BYTES: u64 = 16 << 20;
/// Phase 3C.1 namedTraits header/layout probe budget (8 MiB: bounded header
/// windows + sample quads + the occupied==size full-array scan).
pub const PROBE_NT_BUDGET: u64 = 8 << 20;

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use crate::live::anchor_profile::{
        assess, initial_profile_status, strict_allows, ValidationMode,
    };
    use crate::live::anchor_validation::{aggregate_stability, capture_sample, RouteStatus};
    use crate::live::fingerprint::{
        compare_pe, AirDoc, FingerprintDoc, ModulesDoc, OtherModule, ProcessDoc,
    };
    use crate::live::handle::{
        ProcessHandle, ACCESS_ANCHOR_VALIDATION, ACCESS_FINGERPRINT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use crate::live::memory::{LiveMemory, ProcessMemory};
    use crate::live::modules::{find_module, is_air_module, LoadedModule, AIR_MODULE_NAME};
    use crate::live::output::{format_utc, hex64, write_json};
    use crate::live::pe::{file_size, parse_pe, sha256_file};
    use crate::live::process::{
        normalize_arch, select_candidate, Arch, ProcessCandidate, Selection,
    };
    use serde_json::{json, Value};
    use std::mem::size_of;
    use std::path::Path;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, FILETIME, HANDLE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
        MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, IsWow64Process2, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    };

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Small helpers ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    struct SnapshotGuard(HANDLE);

    impl Drop for SnapshotGuard {
        fn drop(&mut self) {
            if !self.0.is_null() && (self.0 as isize) != -1 {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    fn wide_to_string(w: &[u16]) -> String {
        let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
        String::from_utf16_lossy(&w[..end])
    }

    fn last_error(op: &'static str) -> LiveError {
        LiveError::Win {
            operation: op,
            code: unsafe { GetLastError() },
        }
    }

    fn filetime_to_unix(low: u32, high: u32) -> i64 {
        let ft = ((high as i64) << 32) | low as i64;
        ft / 10_000_000 - 11_644_473_600
    }

    fn parse_hex64(s: &str) -> Option<u64> {
        u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()
    }

    fn now_unix() -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    /// Runtime self-validation of a generated JSON document against one of
    /// the committed schemas. Makes the CLI fail structurally if its output
    /// drifts from the documented contract.
    fn validate_json_schema(data: &Value, schema_path: &Path) -> Result<(), LiveError> {
        let schema_text = std::fs::read_to_string(schema_path).map_err(LiveError::Io)?;
        let schema: Value = serde_json::from_str(&schema_text).map_err(LiveError::Json)?;
        let compiled = jsonschema::JSONSchema::compile(&schema).map_err(|e| LiveError::Schema {
            path: schema_path.display().to_string(),
            errors: vec![e.to_string()],
        })?;
        if let Err(errs) = compiled.validate(data) {
            let errors: Vec<String> = errs.map(|e| e.to_string()).collect();
            return Err(LiveError::Schema {
                path: schema_path.display().to_string(),
                errors,
            });
        }
        Ok(())
    }

    fn check_timeout(start: &Instant) -> Result<(), LiveError> {
        if start.elapsed().as_secs() > TIME_BUDGET_SECS {
            return Err(LiveError::Timeout {
                limit_secs: TIME_BUDGET_SECS,
            });
        }
        Ok(())
    }

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Windows API wrappers ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    fn query_image_path(h: &ProcessHandle) -> Result<String, LiveError> {
        let mut buf = vec![0u16; 32_768];
        let mut len = buf.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(h.raw(), PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len)
        };
        if ok == 0 {
            return Err(last_error("QueryFullProcessImageNameW"));
        }
        Ok(wide_to_string(&buf[..len as usize]))
    }

    fn process_start_time_unix(h: &ProcessHandle) -> Result<i64, LiveError> {
        let mut creation: FILETIME = unsafe { std::mem::zeroed() };
        let mut exit: FILETIME = unsafe { std::mem::zeroed() };
        let mut kernel: FILETIME = unsafe { std::mem::zeroed() };
        let mut user: FILETIME = unsafe { std::mem::zeroed() };
        let ok =
            unsafe { GetProcessTimes(h.raw(), &mut creation, &mut exit, &mut kernel, &mut user) };
        if ok == 0 {
            return Err(last_error("GetProcessTimes"));
        }
        Ok(filetime_to_unix(
            creation.dwLowDateTime,
            creation.dwHighDateTime,
        ))
    }

    fn process_arch(h: &ProcessHandle) -> Result<(Arch, u32, u32), LiveError> {
        let mut process_machine: u16 = 0;
        let mut native_machine: u16 = 0;
        let ok = unsafe { IsWow64Process2(h.raw(), &mut process_machine, &mut native_machine) };
        if ok == 0 {
            return Err(last_error("IsWow64Process2"));
        }
        let pm = process_machine as u32;
        let nm = native_machine as u32;
        // Native processes report IMAGE_FILE_MACHINE_UNKNOWN (0); the native
        // machine is authoritative in that case.
        let effective = crate::live::process::effective_machine(process_machine, native_machine);
        let arch = normalize_arch(effective).ok_or_else(|| LiveError::UnsupportedArchitecture {
            machine_raw: pm,
            normalized: format!("0x{effective:X}"),
        })?;
        Ok((arch, pm, nm))
    }

    fn enumerate_processes() -> Result<Vec<(u32, String)>, LiveError> {
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snap.is_null() || (snap as isize) == -1 {
            return Err(last_error("CreateToolhelp32Snapshot"));
        }
        let _guard = SnapshotGuard(snap);
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut out = Vec::new();
        let mut ok = unsafe { Process32FirstW(snap, &mut entry) } != 0;
        while ok {
            out.push((entry.th32ProcessID, wide_to_string(&entry.szExeFile)));
            ok = unsafe { Process32NextW(snap, &mut entry) } != 0;
        }
        Ok(out)
    }

    fn enumerate_modules(pid: u32) -> Result<Vec<LoadedModule>, LiveError> {
        let snap =
            unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) };
        if snap.is_null() || (snap as isize) == -1 {
            return Err(last_error("CreateToolhelp32Snapshot"));
        }
        let _guard = SnapshotGuard(snap);
        let mut me: MODULEENTRY32W = unsafe { std::mem::zeroed() };
        me.dwSize = size_of::<MODULEENTRY32W>() as u32;
        let mut out = Vec::new();
        let mut ok = unsafe { Module32FirstW(snap, &mut me) } != 0;
        while ok {
            out.push(LoadedModule {
                name: wide_to_string(&me.szModule),
                path: wide_to_string(&me.szExePath),
                base: me.modBaseAddr as u64,
                size: me.modBaseSize as u64,
            });
            ok = unsafe { Module32NextW(snap, &mut me) } != 0;
        }
        Ok(out)
    }

    /// Read-only loaded-PE header read (allowed: reading loaded PE headers).
    fn read_loaded_pe_header(
        mem: &mut ProcessMemory,
        base: u64,
    ) -> Option<crate::live::pe::PeHeader> {
        let mut buf = vec![0u8; 0x1000];
        if mem.read_exact(base, &mut buf).is_ok() {
            parse_pe(&buf)
        } else {
            None
        }
    }

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Process discovery ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    /// Discover the target process. Returns the selected PID.
    fn discover_process(pid: Option<u32>, process_name: Option<&str>) -> Result<u32, LiveError> {
        if let Some(pid) = pid {
            // Explicit --pid: verify it exists (open + drop).
            let _probe =
                ProcessHandle::open(pid, PROCESS_QUERY_LIMITED_INFORMATION).map_err(|_| {
                    LiveError::ProcessNotFound {
                        pid,
                        detail: "OpenProcess failed".into(),
                    }
                })?;
            return Ok(pid);
        }
        let all = enumerate_processes()?;
        let total_enumerated = all.len();
        let mut candidates = Vec::new();
        let filter = process_name.map(|s| s.to_ascii_lowercase());
        for (pid, name) in all {
            let lower = name.to_ascii_lowercase();
            let name_match = match &filter {
                Some(f) => lower.contains(f),
                None => crate::live::process::is_brawlhalla_name(&name),
            };
            if !name_match {
                continue;
            }
            // Inspect architecture + AIR module presence with minimum rights.
            if let Ok(h) = ProcessHandle::open(pid, PROCESS_QUERY_LIMITED_INFORMATION) {
                let arch = process_arch(&h).ok().map(|(a, _, _)| a);
                let modules = enumerate_modules(pid).unwrap_or_default();
                let has_air = find_module(&modules, AIR_MODULE_NAME).is_some();
                candidates.push(ProcessCandidate {
                    pid,
                    exe_name: name,
                    exe_path: query_image_path(&h).ok(),
                    arch,
                    has_air_module: has_air,
                });
            }
        }
        match select_candidate(&candidates) {
            Selection::Selected(pid) => Ok(pid),
            Selection::None => Err(LiveError::NoCandidates {
                detail: format!("{total_enumerated} process(es) enumerated"),
            }),
            Selection::Ambiguous(list) => Err(LiveError::AmbiguousCandidates { candidates: list }),
        }
    }

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Fingerprint command ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    pub fn cmd_fingerprint(args: FingerprintArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let pid = discover_process(args.pid, args.process_name.as_deref())?;
        check_timeout(&start)?;

        let handle = ProcessHandle::open(pid, ACCESS_FINGERPRINT).map_err(|_| {
            LiveError::ProcessNotFound {
                pid,
                detail: "OpenProcess failed".into(),
            }
        })?;
        let exe_path = query_image_path(&handle)?;
        let (arch, p_machine, n_machine) = process_arch(&handle)?;
        if arch != Arch::X86_64 {
            return Err(LiveError::UnsupportedArchitecture {
                machine_raw: p_machine,
                normalized: arch.as_str().to_string(),
            });
        }
        let start_utc = format_utc(process_start_time_unix(&handle)?);
        let captured_at = format_utc(now_unix());

        let modules = enumerate_modules(pid)?;
        let air = find_module(&modules, AIR_MODULE_NAME)
            .ok_or(LiveError::AirModuleNotFound { pid })?
            .clone();
        check_timeout(&start)?;

        // Executable identity.
        let exe_basename = crate::live::modules::path_basename(&exe_path).to_string();
        let exe_sha256 = sha256_file(Path::new(&exe_path))?;
        let exe_file_size = file_size(Path::new(&exe_path))?;
        let disk_pe = parse_pe(&std::fs::read(&exe_path)?);
        let exe_mod = find_module(&modules, &exe_basename).cloned();
        let mut mem = ProcessMemory::new(&handle, FINGERPRINT_BUDGET);
        let loaded_pe = match &exe_mod {
            Some(m) => read_loaded_pe_header(&mut mem, m.base),
            None => None,
        };
        let loaded_pe_validation = compare_pe(disk_pe, loaded_pe);

        // AIR identity.
        let air_sha256 = sha256_file(Path::new(&air.path))?;
        let air_file_size = file_size(Path::new(&air.path))?;
        let air_pe = parse_pe(&std::fs::read(&air.path)?);
        let air_size_of_image = air_pe.map(|p| p.size_of_image).unwrap_or(0);

        let initial_status = initial_profile_status(&air_sha256);

        let doc = FingerprintDoc {
            captured_at_utc: captured_at.clone(),
            process: ProcessDoc {
                pid,
                start_time: start_utc,
                architecture: arch.as_str().to_string(),
                machine_raw: p_machine,
                native_machine_raw: n_machine,
                pointer_width: arch.pointer_width(),
                executable_path: exe_path,
                executable_basename: exe_basename,
                file_size: exe_file_size,
                exe_sha256,
                pe_machine: disk_pe.map(|p| p.machine as u32).unwrap_or(0),
                pe_timestamp: disk_pe.map(|p| p.timestamp).unwrap_or(0),
                size_of_image: disk_pe.map(|p| p.size_of_image).unwrap_or(0),
                file_version: String::new(),
                loaded_pe_validation,
            },
            air: AirDoc {
                module_name: air.name.clone(),
                module_path: air.path.clone(),
                module_base: air.base,
                module_size: air.size,
                toolhelp_module_size: air.size,
                file_size: air_file_size,
                sha256: air_sha256.clone(),
                pe_machine: air_pe.map(|p| p.machine as u32).unwrap_or(0),
                pe_timestamp: air_pe.map(|p| p.timestamp).unwrap_or(0),
                size_of_image: air_size_of_image,
                file_version: String::new(),
                size_cross_check_match: air_size_of_image as u64 == air.size,
            },
            other_modules: modules
                .iter()
                .filter(|m| !is_air_module(&m.name))
                .map(|m| OtherModule {
                    name: m.name.clone(),
                    base: m.base,
                    size: m.size,
                })
                .collect(),
            anchor_profile: air_sha256.clone(),
            anchor_profile_status: initial_status.as_str().to_string(),
            read_budget_limit: FINGERPRINT_BUDGET,
            read_budget_actual: mem.bytes_read(),
        };

        let fp_json = doc.to_json();
        validate_json_schema(
            &fp_json,
            Path::new("schemas/runtime_fingerprint.schema.json"),
        )?;
        write_json(&args.out, &fp_json, args.pretty)?;

        if let Some(mo) = &args.modules_out {
            let mods_doc = ModulesDoc {
                captured_at_utc: captured_at,
                pid,
                modules: modules
                    .iter()
                    .map(|m| (m.name.clone(), m.path.clone(), m.base, m.size))
                    .collect(),
            };
            let mods_json = mods_doc.to_json();
            validate_json_schema(&mods_json, Path::new("schemas/live_modules.schema.json"))?;
            write_json(mo, &mods_json, args.pretty)?;
        }

        println!(
            "live fingerprint: pid={} exe={} arch={} exe_sha256={} air={} base={} size={} air_sha256={} pe_ts=0x{:X} profile={} -> {}",
            pid,
            doc.process.executable_basename,
            doc.process.architecture,
            doc.process.exe_sha256,
            air.name,
            hex64(air.base),
            air.size,
            air_sha256,
            air_pe.map(|p| p.timestamp).unwrap_or(0),
            initial_status.as_str(),
            args.out.display()
        );
        Ok(())
    }

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Anchor-validation command ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    fn verify_epoch(
        handle: &ProcessHandle,
        expected_pid: u32,
        expected_start: &str,
        expected_air_base: u64,
        expected_air_size: u64,
    ) -> Result<(), LiveError> {
        if handle.pid() != expected_pid {
            return Err(LiveError::StaleSnapshot {
                reason: format!("pid changed: {} != {expected_pid}", handle.pid()),
            });
        }
        let start_now = format_utc(process_start_time_unix(handle)?);
        if start_now != expected_start {
            return Err(LiveError::StaleSnapshot {
                reason: format!("process start time changed: {start_now} != {expected_start}"),
            });
        }
        let modules = enumerate_modules(handle.pid())?;
        let air = find_module(&modules, AIR_MODULE_NAME)
            .ok_or(LiveError::AirModuleNotFound { pid: handle.pid() })?;
        if air.base != expected_air_base {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "AIR module base changed: {} != {}",
                    hex64(air.base),
                    hex64(expected_air_base)
                ),
            });
        }
        if air.size != expected_air_size {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "AIR module size changed: {} != {expected_air_size}",
                    air.size
                ),
            });
        }
        Ok(())
    }

    pub fn cmd_validate_air_anchors(args: ValidateArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let fp_text = std::fs::read_to_string(&args.fingerprint_path)?;
        let fp: Value = serde_json::from_str(&fp_text)?;

        let fp_sha256 = sha256_file(&args.fingerprint_path)?;
        let fp_pid =
            fp["process"]["pid"]
                .as_u64()
                .ok_or_else(|| LiveError::FingerprintMismatch {
                    reason: "process.pid missing".into(),
                })? as u32;
        let fp_start = fp["process"]["start_time"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "process.start_time missing".into(),
            })?
            .to_string();
        let fp_air_base = fp["air"]["module_base"]
            .as_str()
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.module_base missing".into(),
            })?;
        let fp_air_size =
            fp["air"]["module_size"]
                .as_u64()
                .ok_or_else(|| LiveError::FingerprintMismatch {
                    reason: "air.module_size missing".into(),
                })?;
        let fp_air_sha = fp["air"]["sha256"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.sha256 missing".into(),
            })?
            .to_string();

        // `--pid` is an override for the *same* process the fingerprint
        // describes; a different PID is a fingerprint mismatch, not a stale
        // snapshot to retry against.
        if let Some(explicit) = args.pid {
            if explicit != fp_pid {
                return Err(LiveError::FingerprintMismatch {
                    reason: format!(
                        "--pid {explicit} does not match the fingerprint process pid {fp_pid}"
                    ),
                });
            }
        }
        let pid = fp_pid;
        let handle = ProcessHandle::open(pid, ACCESS_ANCHOR_VALIDATION).map_err(|_| {
            LiveError::ProcessNotFound {
                pid,
                detail: "OpenProcess failed".into(),
            }
        })?;

        // Epoch verification against the supplied fingerprint.
        verify_epoch(&handle, fp_pid, &fp_start, fp_air_base, fp_air_size)?;

        let modules = enumerate_modules(pid)?;
        let air = find_module(&modules, AIR_MODULE_NAME)
            .ok_or(LiveError::AirModuleNotFound { pid })?
            .clone();

        // AIR file hash must match the fingerprint (re-verified per sample).
        let air_sha256 = sha256_file(Path::new(&air.path))?;
        if !air_sha256.eq_ignore_ascii_case(&fp_air_sha) {
            return Err(LiveError::StaleSnapshot {
                reason: "AIR SHA-256 differs from fingerprint".into(),
            });
        }

        let initial = initial_profile_status(&air_sha256);
        let mode = if args.probe_historical_candidates {
            ValidationMode::HistoricalCandidateProbe
        } else {
            ValidationMode::Strict
        };

        // Strict default: refuse unknown builds (expected, recorded honestly).
        if mode == ValidationMode::Strict && !strict_allows(initial) {
            return Err(LiveError::StrictRefusedUnknownBuild {
                air_sha256: air_sha256.clone(),
            });
        }

        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&handle, ANCHOR_BUDGET);
        let mut samples = Vec::new();
        let mut warnings = Vec::new();

        for i in 0..repeat {
            check_timeout(&start)?;
            // Re-verify the process epoch on every sample.
            verify_epoch(&handle, fp_pid, &fp_start, fp_air_base, fp_air_size)?;
            let sha_now = sha256_file(Path::new(&air.path))?;
            if !sha_now.eq_ignore_ascii_case(&air_sha256) {
                return Err(LiveError::StaleSnapshot {
                    reason: "AIR SHA-256 changed during sampling".into(),
                });
            }
            let sample = capture_sample(&mut mem, air.base, air.size, i as u32);
            if !sample.captured {
                warnings.push(format!(
                    "sample {} not fully captured ({} read failure(s))",
                    i,
                    sample.read_failures.len()
                ));
            }
            samples.push(sample);
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }

        let stability = aggregate_stability(&samples);
        if stability.samples_captured == 0 {
            return Err(LiveError::Other(
                "no samples were captured; refusing to emit an empty anchor result".into(),
            ));
        }
        let stable_routes = [
            stability.route_a_stable,
            stability.route_b_stable,
            stability.route_c_stable,
        ];
        let assessment = assess(mode, initial, &stable_routes);

        if initial != crate::live::anchor_profile::ProfileStatus::ExactKnownBuild {
            warnings.push(
                "no exact known AIR build profile; historical RVAs are candidates only".into(),
            );
        }
        warnings.push(
            "AVMCORE_SLOT_RVA recorded as legacy diagnostic only (MMgc/GC context, not AvmCore)"
                .into(),
        );

        let route_status = |stable: bool, name: &str| -> Value {
            let all_fail = samples.iter().filter(|s| s.captured).all(|s| match name {
                "playeravmcore_via_playertoplevel" => s.route_a.status == RouteStatus::Fail,
                "host_via_playeravmcore" => s.route_b.status == RouteStatus::Fail,
                _ => s.route_c.status == RouteStatus::Fail,
            });
            json!({
                "name": name,
                "status": if stable { "pass" } else if all_fail { "fail" } else { "unknown" },
                "stable_across_samples": stable,
            })
        };

        let routes = vec![
            route_status(stability.route_a_stable, "playeravmcore_via_playertoplevel"),
            route_status(stability.route_b_stable, "host_via_playeravmcore"),
            route_status(stability.route_c_stable, "codecontext_via_playertoplevel"),
        ];

        let doc = json!({
            "schema_version": "1",
            "fingerprint_sha256": fp_sha256,
            "process_epoch": {
                "pid": fp_pid,
                "start_time": fp_start,
                "requested_access": format!("0x{:X}", handle.requested_access()),
            },
            "air": {
                "module_name": air.name,
                "module_base": hex64(air.base),
                "module_size": air.size,
                "sha256": air_sha256,
            },
            "mode": mode.as_str(),
            "samples": samples.iter().map(|s| s.to_json()).collect::<Vec<_>>(),
            "anchors": samples
                .iter()
                .rev()
                .find(|s| s.captured)
                .map(|s| s.slot_results.iter().map(|r| r.to_json()).collect::<Vec<_>>())
                .unwrap_or_default(),
            "routes": routes,
            "profile_assessment": {
                "status": assessment.status.as_str(),
                "independent_routes_passed": assessment.independent_routes_passed,
                "required_independent_routes": assessment.required_independent_routes,
                "historical_candidates_promoted": assessment.historical_candidates_promoted,
                "reason": assessment.reason,
            },
            "read_budget": {
                "limit_bytes": ANCHOR_BUDGET,
                "actual_bytes_read": mem.bytes_read(),
            },
            "stability": {
                "samples_attempted": stability.samples_attempted,
                "samples_captured": stability.samples_captured,
                "route_a_stable": stability.route_a_stable,
                "route_b_stable": stability.route_b_stable,
                "route_c_stable": stability.route_c_stable,
                "p_vtable_stable": stability.p_vtable_stable,
                "t_vtable_stable": stability.t_vtable_stable,
                "supporting_stable": stability.supporting_stable,
                "s_stable": stability.s_stable,
            },
            "warnings": warnings,
        });

        validate_json_schema(&doc, Path::new("schemas/anchor_validation.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;

        println!(
            "live validate-air-anchors: mode={} samples={} captured={} routes_stable=[a={} b={} c={}] profile={} bytes_read={} -> {}",
            mode.as_str(),
            stability.samples_attempted,
            stability.samples_captured,
            stability.route_a_stable,
            stability.route_b_stable,
            stability.route_c_stable,
            assessment.status.as_str(),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    // ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ Phase 3C runtime commands ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚ÂÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬

    struct RuntimeAttach {
        _handle: ProcessHandle,
        pid: u32,
        fp_start: String,
        air_base: u64,
        air_size: u64,
        air_sha256: String,
    }

    fn attach_runtime(fp_path: &Path) -> Result<RuntimeAttach, LiveError> {
        let fp: Value = serde_json::from_str(&std::fs::read_to_string(fp_path)?)?;
        let fp_pid =
            fp["process"]["pid"]
                .as_u64()
                .ok_or_else(|| LiveError::FingerprintMismatch {
                    reason: "process.pid missing".into(),
                })? as u32;
        let fp_start = fp["process"]["start_time"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "process.start_time missing".into(),
            })?
            .to_string();
        let fp_air_base = fp["air"]["module_base"]
            .as_str()
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.module_base missing".into(),
            })?;
        let fp_air_size =
            fp["air"]["module_size"]
                .as_u64()
                .ok_or_else(|| LiveError::FingerprintMismatch {
                    reason: "air.module_size missing".into(),
                })?;
        let fp_air_sha = fp["air"]["sha256"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.sha256 missing".into(),
            })?
            .to_string();
        let handle = ProcessHandle::open(fp_pid, ACCESS_ANCHOR_VALIDATION).map_err(|_| {
            LiveError::ProcessNotFound {
                pid: fp_pid,
                detail: "OpenProcess failed".into(),
            }
        })?;
        verify_epoch(&handle, fp_pid, &fp_start, fp_air_base, fp_air_size)?;
        let modules = enumerate_modules(fp_pid)?;
        let air = find_module(&modules, AIR_MODULE_NAME)
            .ok_or(LiveError::AirModuleNotFound { pid: fp_pid })?
            .clone();
        let air_sha = sha256_file(Path::new(&air.path))?;
        if !air_sha.eq_ignore_ascii_case(&fp_air_sha) {
            return Err(LiveError::StaleSnapshot {
                reason: "AIR SHA-256 differs from fingerprint".into(),
            });
        }
        Ok(RuntimeAttach {
            _handle: handle,
            pid: fp_pid,
            fp_start,
            air_base: air.base,
            air_size: air.size,
            air_sha256: air_sha,
        })
    }

    /// Re-derive P/T/C/S from the AIR slots on one sample (never reuse
    /// absolute addresses from previous evidence).
    fn capture_roots(
        mem: &mut ProcessMemory,
        air_base: u64,
        air_size: u64,
        i: u32,
    ) -> Option<(u64, u64, u64, u64)> {
        let s = capture_sample(mem, air_base, air_size, i);
        if !s.captured {
            return None;
        }
        match (s.p, s.t, s.c, s.s) {
            (Some(p), Some(t), Some(c), Some(ss)) if p != 0 && t != 0 => Some((p, t, c, ss)),
            _ => None,
        }
    }

    pub fn cmd_repin_runtime(args: RepinArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        if anchors.is_empty() {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_RUNTIME_ANCHORS_INSUFFICIENT,
                reason: "scoped anchor subset is empty".into(),
            });
        }
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, REPIN_BUDGET);
        let mut samples = Vec::new();
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            let Some((p, t, _, _)) =
                capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32)
            else {
                return Err(LiveError::RuntimeBlocker {
                    code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
                    reason: "runtime roots not captured (P/T slots null or uncapturable)".into(),
                });
            };
            let (matches, _) = crate::live::runtime::repin::sample_t_to_p(&mut mem, &bounds, t, p);
            samples.push(matches);
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let repin = crate::live::runtime::repin::aggregate_repin(&samples);
        let doc = crate::live::runtime::output::repin_profile_doc(
            &attach.air_sha256,
            attach.pid,
            &attach.fp_start,
            &repin,
            0x20,
        );
        validate_json_schema(&doc, Path::new("schemas/runtime_repin_profile.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live repin-runtime: status={} stable={:?} observed={:?} bytes_read={} -> {}",
            repin.status,
            repin
                .stable_offsets
                .iter()
                .map(|o| format!("0x{o:X}"))
                .collect::<Vec<_>>(),
            repin
                .observed_offsets
                .iter()
                .map(|o| format!("0x{o:X}"))
                .collect::<Vec<_>>(),
            mem.bytes_read(),
            args.out.display()
        );
        if repin.status != "strong_candidate" {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_REPIN_AMBIGUOUS,
                reason: format!(
                    "repin status '{}': no unique stable TÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã‚Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢P field (stable_offsets={:?})",
                    repin.status,
                    repin
                        .stable_offsets
                        .iter()
                        .map(|o| format!("0x{o:X}"))
                        .collect::<Vec<_>>()
                ),
            });
        }
        Ok(())
    }

    pub fn cmd_inspect_avm_runtime(args: InspectArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, INSPECT_BUDGET);
        let mut roots = None;
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            if let Some(r) = capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32) {
                roots = Some(r);
            }
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let (p, t, c, s) = roots.ok_or_else(|| LiveError::RuntimeBlocker {
            code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
            reason: "runtime roots not captured (P/T/C/S slots null or uncapturable)".into(),
        })?;
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let pool = crate::live::runtime::pool::validate_pool(&mut mem, &bounds, p, t)?;
        let steps = crate::live::runtime::metadata::discover_avm_metadata(
            &mut mem, &bounds, p, t, c, s, pool.q,
        )?;
        let string_pinned = anchors
            .get("string", "LENGTH_OFFSET")
            .map(|a| a.is_usable())
            .unwrap_or(false);
        let qname_ok = anchors
            .get("traits_v3", "QNAME_OFFSET")
            .map(|a| a.is_usable())
            .unwrap_or(false);
        let gate = crate::live::runtime::output::class_walk_gate_doc(
            pool.pool_ok,
            pool.named_traits_address.is_some(),
            string_pinned,
            qname_ok,
        );
        let doc = crate::live::runtime::output::metadata_discovery_doc(
            &attach.air_sha256,
            attach.pid,
            &attach.fp_start,
            &[
                ("P".to_string(), p),
                ("T".to_string(), t),
                ("C".to_string(), c),
                ("S".to_string(), s),
            ],
            &pool,
            &steps,
            &gate,
        );
        validate_json_schema(
            &doc,
            Path::new("schemas/runtime_metadata_discovery.schema.json"),
        )?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live inspect-avm-runtime: pool_ok={} named_traits={} abcenv={} domain={} bytes_read={} -> {}",
            pool.pool_ok,
            pool.named_traits_address.is_some(),
            steps.iter().find(|x| x.name == "abcenv").map(|x| x.status.as_str()).unwrap_or("?"),
            steps.iter().find(|x| x.name == "domain").map(|x| x.status.as_str()).unwrap_or("?"),
            mem.bytes_read(),
            args.out.display()
        );
        if !pool.pool_ok {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_POOL_UNRESOLVED,
                reason: "active PoolObject not validated (independent routes disagree)".into(),
            });
        }
        let abc = steps.iter().find(|x| x.name == "abcenv");
        if abc.map(|x| x.status.as_str()) == Some("unresolved") {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_ABCENV_UNRESOLVED,
                reason: "AbcEnv unresolved (P+0xAD8 null; no scoped abcenv anchors)".into(),
            });
        }
        let dom = steps.iter().find(|x| x.name == "domain");
        if dom.map(|x| x.status.as_str()) == Some("unresolved") {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_DOMAIN_UNRESOLVED,
                reason: "Domain/DomainEnv unresolved (relationship chain failed)".into(),
            });
        }
        Ok(())
    }

    // -- Phase 3C.1 probe-named-traits -------------------------------------

    fn layout_candidate_json(c: &crate::live::runtime::mnht::LayoutCandidate) -> Value {
        json!({
            "m_quads_offset": format!("0x{:X}", c.m_quads_offset),
            "size_offset": format!("0x{:X}", c.size_offset),
            "num_quads_offset": format!("0x{:X}", c.num_quads_offset),
            "m_quads": hex64(c.m_quads),
            "size": c.size,
            "num_quads": c.num_quads,
            "accepted": c.accepted,
            "score": c.score,
            "rejection_reasons": c.rejection_reasons,
            "checks": c.checks.iter().map(|x| json!({"name": x.name, "passed": x.passed, "detail": x.detail})).collect::<Vec<_>>(),
        })
    }

    /// (m_quads_offset, size_offset, num_quads_offset) layout signature.
    type LayoutSig = (u64, u64, u64);

    struct ProbeSampleOut {
        doc: Value,
        layout_signature: Option<LayoutSig>,
        registry_signatures: Vec<(String, Option<LayoutSig>)>,
    }

    /// One bounded probe sample: revalidate the pool, discover NT, dump the
    /// bounded header, score all candidate layouts, and validate the winner
    /// (header + sampled Quads + occupied==size). Full qwords are always
    /// recorded before u32 halves are interpreted.
    fn probe_named_traits_sample(
        mem: &mut ProcessMemory,
        pool: &crate::live::runtime::pool::PoolValidation,
        index: u32,
    ) -> Result<ProbeSampleOut, LiveError> {
        use crate::live::runtime::mnht as m;
        use crate::live::runtime::pool as pool_mod;
        let q = pool.q;
        let nt = pool.named_traits_address;
        let mut registry_signatures = Vec::new();
        let mut registries: Vec<Value> = Vec::new();
        for (field, offset) in [
            ("loaded_traits", pool_mod::Q_LOADED_TRAITS_OFFSET),
            ("cached_traits", pool_mod::Q_CACHED_TRAITS_OFFSET),
            ("loaded_scripts", pool_mod::Q_LOADED_SCRIPTS_OFFSET),
            ("cached_scripts", pool_mod::Q_CACHED_SCRIPTS_OFFSET),
        ] {
            let addr = pool_mod::pool_registry_field(mem, q, offset)?;
            let mut rec = json!({
                "field": field,
                "offset": format!("0x{offset:X}"),
                "address": addr.map(hex64),
                "best_layout": Value::Null,
                "candidate_count": 0,
            });
            let mut sig = None;
            if let Some(a) = addr {
                let cands = m::score_candidate_layouts(mem, a);
                rec["candidate_count"] = json!(cands.len());
                if let Some(b) = m::best_candidate(&cands) {
                    sig = Some((b.m_quads_offset, b.size_offset, b.num_quads_offset));
                    rec["best_layout"] = layout_candidate_json(&b);
                }
            }
            registry_signatures.push((field.to_string(), sig));
            registries.push(rec);
        }

        let mut old_generic = json!({"attempted": false});
        let mut header = Value::Null;
        let mut candidates_json: Vec<Value> = Vec::new();
        let mut selected = Value::Null;
        let mut table_json = Value::Null;
        let mut quad_sample: Vec<Value> = Vec::new();
        let mut stats_json = json!({
            "occupied": 0, "empty": 0, "invalid": 0, "size": 0,
            "occupied_equals_size": false,
        });
        let mut layout_signature = None;

        if let Some(nt_addr) = nt {
            if let Ok(words) = m::read_header_window(mem, nt_addr) {
                header = json!({
                    "full_qword_at_0x10": hex64(words.iter().find(|w| w.offset == 0x10).map(|w| w.qword).unwrap_or(0)),
                    "qword_view": words.iter().map(|w| json!({"offset": format!("0x{:X}", w.offset), "qword": hex64(w.qword)})).collect::<Vec<_>>(),
                    "u32_view": words.iter().map(|w| json!({"offset": format!("0x{:X}", w.offset), "low32": w.low32, "high32": w.high32})).collect::<Vec<_>>(),
                });
            }
            if let Ok(g) = m::read_generic_heap_hashtable(mem, nt_addr) {
                let (sane, reason) = g.sane();
                old_generic = json!({
                    "attempted": true,
                    "entries_buffer": hex64(g.entries_buffer),
                    "size": g.size,
                    "capacity": g.capacity,
                    "rejected": !sane,
                    "reasons": if sane { vec![] } else { vec![reason] },
                });
            }
            let cands = m::score_candidate_layouts(mem, nt_addr);
            candidates_json = cands.iter().map(layout_candidate_json).collect::<Vec<_>>();
            if let Some(best) = m::best_candidate(&cands) {
                selected = layout_candidate_json(&best);
                layout_signature =
                    Some((best.m_quads_offset, best.size_offset, best.num_quads_offset));
                if let Ok(tbl) = m::validate_table(mem, nt_addr, &best) {
                    let sample_end = tbl.num_quads.min(m::MAX_SAMPLE_QUADS);
                    for i in 0..sample_end {
                        let Ok(quad) = m::read_quad(mem, tbl.m_quads, i) else {
                            continue;
                        };
                        if quad.name == 0 {
                            quad_sample.push(json!({"index": i, "status": "empty"}));
                            continue;
                        }
                        let name = crate::live::runtime::strings::read_runtime_string(
                            mem,
                            crate::live::runtime::address::RuntimeStringAddress::new(quad.name),
                        )
                        .ok();
                        let traits_readable =
                            quad.traits != 0 && mem.is_readable_span(quad.traits, 0x10);
                        quad_sample.push(json!({
                            "index": i,
                            "name": name.as_ref().map(|s| s.string.clone()).unwrap_or_default(),
                            "name_address": hex64(quad.name),
                            "namespace_address": hex64(quad.namespace),
                            "traits_address": hex64(quad.traits),
                            "traits_readable": traits_readable,
                            "status": if name.is_some() { "resolved" } else { "name_invalid" },
                        }));
                    }
                    let stats = m::quad_stats(mem, tbl.m_quads, tbl.num_quads, tbl.num_quads);
                    stats_json = json!({
                        "occupied": stats.occupied, "empty": stats.empty, "invalid": stats.invalid,
                        "size": tbl.size,
                        "occupied_equals_size": stats.occupied == tbl.size,
                    });
                    table_json = json!({
                        "m_quads": hex64(tbl.m_quads),
                        "size": tbl.size,
                        "num_quads": tbl.num_quads,
                        "m_quads_offset": format!("0x{:X}", tbl.m_quads_offset),
                        "size_offset": format!("0x{:X}", tbl.size_offset),
                        "num_quads_offset": format!("0x{:X}", tbl.num_quads_offset),
                        "quad_stride": format!("0x{:X}", tbl.quad_stride),
                        "status": tbl.status,
                        "checks": tbl.checks.iter().map(|c| json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
                    });
                }
            }
        }

        let doc = json!({
            "index": index,
            "q": hex64(q),
            "pool_validated": pool.pool_ok,
            "named_traits": nt.map(hex64),
            "old_generic_model": old_generic,
            "named_traits_header": header,
            "candidate_layouts": candidates_json,
            "selected_layout": selected,
            "table": table_json,
            "quad_sample": quad_sample,
            "stats": stats_json,
            "registry_objects": registries,
        });
        Ok(ProbeSampleOut {
            doc,
            layout_signature,
            registry_signatures,
        })
    }

    pub fn cmd_probe_named_traits(args: ProbeNamedTraitsArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, PROBE_NT_BUDGET);
        let mut probes = Vec::new();
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            let Some((p, t, _, _)) =
                capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32)
            else {
                return Err(LiveError::RuntimeBlocker {
                    code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
                    reason: "runtime roots not captured (P/T slots null or uncapturable)".into(),
                });
            };
            let pool = crate::live::runtime::pool::validate_pool(&mut mem, &bounds, p, t)?;
            probes.push(probe_named_traits_sample(&mut mem, &pool, i as u32)?);
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }

        let signatures: Vec<(u64, u64, u64)> =
            probes.iter().filter_map(|p| p.layout_signature).collect();
        let any_selected = !signatures.is_empty();
        let stable = any_selected
            && signatures.len() == probes.len()
            && signatures.iter().all(|s| *s == signatures[0]);
        let selected = signatures.first().copied();

        // Phase 3C.1 ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â§11 promotion: header arithmetic alone is at most a
        // candidate. strong_candidate requires a sample whose table validated
        // (occupied == size + sample checks); confirmed_for_build additionally
        // requires every sample to validate a strong table, stable offsets,
        // and cross-registry agreement.
        let strong_table = |p: &ProbeSampleOut| -> bool {
            p.doc["table"]
                .as_object()
                .map(|t| t["status"] == "strong_candidate")
                .unwrap_or(false)
        };
        let any_strong = probes.iter().any(strong_table);
        let all_strong = !probes.is_empty() && probes.iter().all(strong_table);

        let mut cross_agreements = 0usize;
        let mut cross_eligible = 0usize;
        for p in &probes {
            let sigs: Vec<(u64, u64, u64)> = p
                .registry_signatures
                .iter()
                .filter_map(|(_, b)| b.as_ref().copied())
                .collect();
            if sigs.len() < 2 {
                continue;
            }
            cross_eligible += 1;
            if sigs
                .iter()
                .any(|a| sigs.iter().filter(|b| *b == a).count() >= 2)
            {
                cross_agreements += 1;
            }
        }
        let cross_registry_agreement = cross_eligible > 0 && cross_agreements == cross_eligible;

        let status = if any_selected && all_strong && stable && cross_registry_agreement {
            "confirmed_for_build"
        } else if any_selected && any_strong && stable {
            "strong_candidate"
        } else if any_selected {
            "ambiguous"
        } else {
            "unresolved"
        };

        let doc = json!({
            "schema_version": "1",
            "air_sha256": attach.air_sha256,
            "process_epoch": { "pid": attach.pid, "start_time": attach.fp_start },
            "named_traits_field_offset": "0xF8",
            "samples": probes.iter().map(|p| p.doc.clone()).collect::<Vec<_>>(),
            "aggregate": {
                "samples": repeat,
                "layout_offsets_stable_across_samples": stable && any_selected,
                "selected_m_quads_offset": selected.map(|s| format!("0x{:X}", s.0)),
                "selected_size_offset": selected.map(|s| format!("0x{:X}", s.1)),
                "selected_num_quads_offset": selected.map(|s| format!("0x{:X}", s.2)),
                "quad_stride": "0x20",
                "cross_registry_layout_agreement": cross_registry_agreement,
                "status": status,
                "bytes_read": mem.bytes_read(),
                "budget_bytes": PROBE_NT_BUDGET,
            },
            "warnings": [
                "Phase 3C.1 donor Q+0x188 is rejected for this AIR build; current static repin uses Q+0xF8 m_loadedTraits",
                "current AIR layout wraps Quad storage: table+0x08 backing object, backing+0x10 first Quad",
                "confirmed_for_build still requires stable live validation across all samples plus cross-registry agreement",
            ],
        });
        validate_json_schema(
            &doc,
            Path::new("schemas/named_traits_layout_probe.schema.json"),
        )?;
        write_json(&args.out, &doc, args.pretty)?;

        // Build-scoped layout profile (never mutates the historical catalog).
        let profile_samples: Vec<Value> = probes
            .iter()
            .map(|p| {
                let d = &p.doc;
                json!({
                    "index": d["index"],
                    "q": d["q"],
                    "named_traits": d["named_traits"],
                    "m_quads": d["table"]["m_quads"],
                    "size": d["table"]["size"],
                    "num_quads": d["table"]["num_quads"],
                    "occupied": d["stats"]["occupied"],
                    "table_status": d["table"]["status"],
                })
            })
            .collect();
        let layout = selected.map(|(mo, so, nqo)| {
            json!({
                "m_quads_offset": format!("0x{mo:X}"),
                "size_offset": format!("0x{so:X}"),
                "num_quads_offset": format!("0x{nqo:X}"),
                "quad_stride": "0x20",
                "quad_name_offset": "0x0",
                "quad_namespace_offset": "0x8",
                "quad_traits_offset": "0x10",
                "quad_metadata_offset": "0x18",
            })
        });
        let last_table = probes.iter().rev().find_map(|p| {
            if p.doc["table"].is_null() {
                None
            } else {
                Some(p.doc["table"].clone())
            }
        });
        let occupied_eq = last_table
            .as_ref()
            .map(|t| {
                t["checks"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .any(|c| c["name"] == "occupied_equals_size" && c["passed"] == true)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        let profile = json!({
            "schema_version": "1",
            "air_sha256": attach.air_sha256,
            "process_epoch": { "pid": attach.pid, "start_time": attach.fp_start },
            "source_evidence": [
                "current_AIR_static_disassembly (PoolObject ctor RVA 0xFCCBC; MultinameTraitsHashtable ctor RVA 0x13C148)",
                "public_avmplus_PoolObject_source (m_loadedTraits/m_cachedTraits member order)",
                "historical_public_tamarin_source (MultinameHashtable Quad semantics)",
                "Phase3C1 donor Q+0x188 retained as rejected historical evidence",
                "current_live_observation (this probe run)",
            ],
            "named_traits_field_offset": "0xF8",
            "object_address": probes.first().and_then(|p| p.doc["q"].as_str().and_then(parse_hex64)).map(hex64),
            "layout": layout,
            "samples": profile_samples,
            "validation": {
                "occupied_equals_size": occupied_eq,
                "quad_names_resolved": status != "unresolved",
                "traits_validated": last_table.as_ref().map(|t| t["status"] == "strong_candidate").unwrap_or(false),
                "class_closure_backref_ok": "checked in walk-runtime-classes, not in the layout probe",
            },
            "status": status,
        });
        let profile_out = args
            .profile_out
            .unwrap_or_else(|| PathBuf::from("output/live/multiname_traits_layout_profile.json"));
        validate_json_schema(
            &profile,
            Path::new("schemas/multiname_traits_layout_profile.schema.json"),
        )?;
        write_json(&profile_out, &profile, args.pretty)?;

        println!(
            "live probe-named-traits: q={} namedTraits={} best_layout=({},{},{}) status={} cross_registry={} bytes_read={} -> {}",
            probes.first().map(|p| p.doc["q"].as_str().unwrap_or("?")).unwrap_or("?"),
            probes.first().and_then(|p| p.doc["named_traits"].as_str()).unwrap_or("null"),
            selected.map(|s| format!("0x{:X}", s.0)).unwrap_or_else(|| "none".into()),
            selected.map(|s| format!("0x{:X}", s.1)).unwrap_or_else(|| "-".into()),
            selected.map(|s| format!("0x{:X}", s.2)).unwrap_or_else(|| "-".into()),
            status,
            cross_registry_agreement,
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_probe_live_pools(args: ProbeLivePoolsArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, LIVE_POOLS_BUDGET);
        check_timeout(&start)?;
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let (p, _, _, _) = capture_roots(&mut mem, attach.air_base, attach.air_size, 0)
            .ok_or_else(|| LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
                reason: "runtime PlayerAvmCore root not captured".into(),
            })?;
        let targets = ["Object", "Entity", "GameType", "CameraController"];
        let walk = crate::live::runtime::live_pools::walk_live_pools(
            &mut mem,
            &bounds,
            p,
            args.max_pools,
            &targets,
        )?;
        let entries = walk.entries.iter().map(|e| json!({
            "index": e.index,
            "node": hex64(e.node),
            "next": if e.next == 0 { Value::Null } else { json!(hex64(e.next)) },
            "weak_ref": if e.weak_ref == 0 { Value::Null } else { json!(hex64(e.weak_ref)) },
            "pool": if e.pool == 0 { Value::Null } else { json!(hex64(e.pool)) },
            "pool_valid": e.pool_valid,
            "loaded_traits": e.loaded_traits.map(hex64),
            "table_status": e.table_status,
            "size": e.size,
            "num_quads": e.num_quads,
            "valid_names": e.valid_names,
            "invalid_names": e.invalid_names,
            "name_sample": e.name_sample,
            "loaded_target_hits": e.loaded_target_hits,
            "cached_traits": e.cached_traits.map(hex64),
            "cached_table_status": e.cached_table_status,
            "cached_size": e.cached_size,
            "cached_num_quads": e.cached_num_quads,
            "cached_valid_names": e.cached_valid_names,
            "cached_invalid_names": e.cached_invalid_names,
            "cached_name_sample": e.cached_name_sample,
            "cached_target_hits": e.cached_target_hits,
            "target_hits": e.target_hits,
        })).collect::<Vec<_>>();
        let target_candidates = walk
            .entries
            .iter()
            .filter(|e| !e.target_hits.is_empty())
            .map(|e| {
                json!({
                    "index": e.index,
                    "pool": hex64(e.pool),
                    "target_hits": e.target_hits,
                    "loaded_target_hits": e.loaded_target_hits,
                    "cached_target_hits": e.cached_target_hits,
                    "size": e.size,
                    "num_quads": e.num_quads,
                    "cached_size": e.cached_size,
                    "cached_num_quads": e.cached_num_quads,
                })
            })
            .collect::<Vec<_>>();
        let doc = json!({
            "schema_version": "1",
            "air_sha256": attach.air_sha256,
            "process_epoch": { "pid": attach.pid, "start_time": attach.fp_start },
            "avmcore": hex64(p),
            "live_pools_offset": "0x78",
            "node_layout": { "next_offset": "0x38", "weak_ref_offset": "0x40", "weak_ref_referent_offset": "0x0" },
            "head": if walk.head == 0 { Value::Null } else { json!(hex64(walk.head)) },
            "pool_count": walk.entries.len(),
            "cycle_detected": walk.cycle_detected,
            "truncated": walk.truncated,
            "targets": targets,
            "target_candidates": target_candidates,
            "entries": entries,
            "bytes_read": mem.bytes_read(),
        });
        validate_json_schema(&doc, Path::new("schemas/live_pool_catalog.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live probe-live-pools: pools={} target_candidates={} cycle={} truncated={} bytes_read={} -> {}",
            walk.entries.len(),
            doc["target_candidates"].as_array().map(|a| a.len()).unwrap_or(0),
            walk.cycle_detected,
            walk.truncated,
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_dump_pool_abc(args: DumpPoolAbcArgs) -> Result<(), LiveError> {
        const POOL_CODE_OFFSET: u64 = 0x118;
        const POOL_ABC_START_OFFSET: u64 = 0x120;
        const SCRIPT_BUFFER_DATA_OFFSET: u64 = 0x08;
        const SCRIPT_BUFFER_LENGTH_OFFSET: u64 = 0x10;

        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, DUMP_POOL_ABC_BUDGET);
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let (p, _, _, _) = capture_roots(&mut mem, attach.air_base, attach.air_size, 0)
            .ok_or_else(|| LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
                reason: "runtime PlayerAvmCore root not captured".into(),
            })?;
        let pool = crate::live::runtime::live_pools::pool_object_at_index(
            &mut mem,
            &bounds,
            p,
            args.pool_index,
        )?;
        let code = mem.read_u64(pool + POOL_CODE_OFFSET)?;
        let abc_start = mem.read_u64(pool + POOL_ABC_START_OFFSET)?;
        if !crate::live::runtime::mnht::is_canonical_ptr(code) || !mem.is_readable_span(code, 0x18)
        {
            return Err(LiveError::Other(format!(
                "live-pool {} ScriptBuffer is unreadable/non-canonical ({})",
                args.pool_index,
                hex64(code)
            )));
        }
        let data = mem.read_u64(code + SCRIPT_BUFFER_DATA_OFFSET)?;
        let length = mem.read_u64(code + SCRIPT_BUFFER_LENGTH_OFFSET)?;
        if data == 0 || data > 0x7FFF_FFFF_FFFF || !(4..=MAX_POOL_ABC_BYTES).contains(&length) {
            return Err(LiveError::Other(format!(
                "live-pool {} ScriptBuffer data/length rejected: data={} length=0x{:X}",
                args.pool_index,
                hex64(data),
                length
            )));
        }
        let expected_abc_start = data
            .checked_add(4)
            .ok_or_else(|| LiveError::Other("ABC data pointer overflow".into()))?;
        if abc_start != expected_abc_start {
            return Err(LiveError::Other(format!(
                "live-pool {} abcStart mismatch: pool={} expected data+4={}",
                args.pool_index,
                hex64(abc_start),
                hex64(expected_abc_start)
            )));
        }
        let length_usize = usize::try_from(length)
            .map_err(|_| LiveError::Other("ABC length does not fit usize".into()))?;
        if !mem.is_readable_span(data, length_usize) {
            return Err(LiveError::Other(format!(
                "live-pool {} ABC span {}+0x{:X} is not fully readable",
                args.pool_index,
                hex64(data),
                length
            )));
        }

        let mut bytes = vec![0u8; length_usize];
        let mut off = 0usize;
        while off < bytes.len() {
            check_timeout(&start)?;
            let end = (off + crate::live::memory::MAX_SINGLE_READ).min(bytes.len());
            mem.read_exact(data + off as u64, &mut bytes[off..end])?;
            off = end;
        }
        if bytes.len() < 4 || bytes[0..4] != [0x10, 0x00, 0x2E, 0x00] {
            return Err(LiveError::Other(format!(
                "live-pool {} ScriptBuffer does not begin with ABC 16/46 header",
                args.pool_index
            )));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        if let Some(parent) = args.out.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(&args.out, &bytes)?;
        let sha256 = crate::model::file_sha256(&args.out);
        println!(
            "live dump-pool-abc: pool_index={} pool={} data={} bytes={} sha256={} bytes_read={} -> {}",
            args.pool_index,
            hex64(pool),
            hex64(data),
            bytes.len(),
            sha256,
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_walk_runtime_classes(args: WalkClassesArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, WALK_BUDGET);
        let mut roots = None;
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            if let Some(r) = capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32) {
                roots = Some(r);
            }
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let (p, t, _, _) = roots.ok_or_else(|| LiveError::RuntimeBlocker {
            code: crate::live::error::EXIT_STALE_RUNTIME_GRAPH,
            reason: "runtime roots not captured (P/T slots null or uncapturable)".into(),
        })?;
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let (selected_pool, pool_ok, nt) = if let Some(index) = args.pool_index {
            let pool_addr = crate::live::runtime::live_pools::pool_object_at_index(
                &mut mem, &bounds, p, index,
            )?;
            let nt = crate::live::runtime::pool::pool_registry_field(
                &mut mem,
                pool_addr,
                crate::live::runtime::pool::Q_LOADED_TRAITS_OFFSET,
            )?
            .ok_or_else(|| LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_POOL_UNRESOLVED,
                reason: format!("live-pool index {index} m_loadedTraits is null/unreadable"),
            })?;
            (pool_addr, true, nt)
        } else {
            let pool = crate::live::runtime::pool::validate_pool(&mut mem, &bounds, p, t)?;
            let nt = pool
                .named_traits_address
                .ok_or_else(|| LiveError::RuntimeBlocker {
                    code: crate::live::error::EXIT_POOL_UNRESOLVED,
                    reason: "PoolObject::m_loadedTraits pointer is null/unreadable".into(),
                })?;
            (pool.q, pool.pool_ok, nt)
        };
        let table = match crate::live::runtime::mnht::resolve_named_traits(&mut mem, nt) {
            Ok(t) => t,
            Err(e) => {
                // Gated evidence line: record the honest read count even
                // when the layout cannot be confirmed (the command still
                // exits with the structured MNHT blocker code).
                println!(
                        "live walk-runtime-classes: gated=true classes=0 reason=mnht_layout_unresolved bytes_read={} -> no catalog produced",
                        mem.bytes_read()
                    );
                return Err(LiveError::RuntimeBlocker {
                    code: crate::live::error::EXIT_MNHT_LAYOUT_UNRESOLVED,
                    reason: format!("MultinameTraitsHashtable layout not confirmed: {e}"),
                });
            }
        };
        let result = crate::live::runtime::class_catalog::walk_classes(
            &mut mem,
            &bounds,
            pool_ok,
            &table,
            &anchors,
            &["Object", "Entity", "GameType", "CameraController"],
            args.max_classes,
        )?;
        let mut doc = result.to_json();
        // Optional name filter.
        if let Some(f) = &args.filter {
            let keep = f.to_ascii_lowercase();
            let mut filtered_len = None;
            if let Some(classes) = doc.get_mut("classes").and_then(|c| c.as_array_mut()) {
                classes.retain(|c| {
                    c["qname"]["local_name"]
                        .as_str()
                        .map(|n| n.to_ascii_lowercase().contains(&keep))
                        .unwrap_or(false)
                });
                filtered_len = Some(classes.len());
            }
            if let Some(len) = filtered_len {
                if let Some(count) = doc.get_mut("class_count") {
                    *count = serde_json::json!(len);
                }
            }
        }
        validate_json_schema(&doc, Path::new("schemas/runtime_class_catalog.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        // Print the summary before any structured gate refusal so byte counts
        // and bucket statistics are always evidenced, even when gated.
        let found = result.found.keys().cloned().collect::<Vec<_>>();
        println!(
            "live walk-runtime-classes: pool={} pool_index={} gated={} classes={} quads={} occupied={} empty={} invalid={} found=[{}] bytes_read={} -> {}",
            hex64(selected_pool),
            args.pool_index.map(|i| i.to_string()).unwrap_or_else(|| "builtin".into()),
            result.gated,
            result.classes.len(),
            result.quads_scanned,
            result.occupied,
            result.empty,
            result.invalid,
            found.join(","),
            mem.bytes_read(),
            args.out.display()
        );
        if result.gated {
            // Map the first failing gate to the documented structured exit code.
            let code = result
                .gates
                .iter()
                .find(|g| !g.passed)
                .map(|g| match g.name.as_str() {
                    "string_layout_pinned" => crate::live::error::EXIT_STRING_LAYOUT_UNRESOLVED,
                    "traits_qname_anchor" => crate::live::error::EXIT_TRAITS_LAYOUT_UNRESOLVED,
                    "named_traits_layout_confirmed" => {
                        crate::live::error::EXIT_MNHT_LAYOUT_UNRESOLVED
                    }
                    _ => crate::live::error::EXIT_POOL_UNRESOLVED,
                })
                .unwrap_or(crate::live::error::EXIT_CLASS_CATALOG_UNAVAILABLE);
            return Err(LiveError::RuntimeBlocker {
                code,
                reason: result.gate_reason,
            });
        }
        if args.filter.is_some() && doc["class_count"].as_u64().unwrap_or(0) == 0 {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_CLASS_NOT_FOUND,
                reason: format!(
                    "no runtime class matches filter '{}'",
                    args.filter.as_deref().unwrap_or("")
                ),
            });
        }
        Ok(())
    }

    pub fn cmd_probe_instances(args: ProbeInstancesArgs) -> Result<(), LiveError> {
        use crate::live::runtime::instances::{
            discover_instances, CheckJson, InstanceTarget, MAX_INSTANCE_SCAN_BYTES,
        };
        use crate::live::runtime::object_vector::{
            inspect_entity_vector, validate_entity_object, CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA,
            CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA, CURRENT_VECTOR_SMASH_SECRET_RVA,
            TRACED_LIST_COOKIE_OFFSET, TRACED_LIST_ENTRIES_OFFSET, VECTOR_ATOM_LIST_DATA_OFFSET,
            VECTOR_ATOM_LIST_LEN_OFFSET, VECTOR_DEBUG_CREATED_OFFSET,
        };

        let attach = attach_runtime(&args.fingerprint_path)?;
        let air = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let bridge: Value = serde_json::from_str(&std::fs::read_to_string(&args.bridge_path)?)?;
        let abc_hash = bridge
            .get("abc_sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("semantic bridge missing gameplay ABC hash".into()))?;
        let layout = crate::live::runtime::entity_layout::entity_layout_for_abc_sha256(abc_hash)
            .ok_or_else(|| {
                LiveError::Other(format!("no exact instance-root layout for {abc_hash}"))
            })?;
        let mappings = bridge
            .get("mappings")
            .and_then(|v| v.as_array())
            .ok_or_else(|| LiveError::Other("semantic bridge has no mappings array".into()))?;
        let mut targets = Vec::new();
        for m in mappings {
            if m.get("status").and_then(|v| v.as_str()) != Some("confirmed_for_build") {
                continue;
            }
            let semantic_name = m
                .get("semantic_name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| LiveError::Other("bridge mapping missing semantic_name".into()))?;
            if !matches!(
                semantic_name,
                "Entity" | "GameType" | "CameraController" | "PowerType"
            ) {
                continue;
            }
            let runtime_qname = m
                .get("runtime_qname")
                .and_then(|v| v.as_str())
                .ok_or_else(|| LiveError::Other("bridge mapping missing runtime_qname".into()))?;
            let traits_address = m
                .get("traits_address")
                .and_then(|v| v.as_str())
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other("bridge mapping missing traits_address".into()))?;
            let instance_size = m
                .get("instance_size")
                .and_then(|v| v.as_u64())
                .ok_or_else(|| LiveError::Other("bridge mapping missing instance_size".into()))?;
            if instance_size == 0 || instance_size > 0x10000 {
                return Err(LiveError::Other(format!(
                    "bridge mapping {} has implausible instance_size 0x{:X}",
                    semantic_name, instance_size
                )));
            }
            targets.push(InstanceTarget {
                semantic_name: semantic_name.to_string(),
                runtime_qname: runtime_qname.to_string(),
                traits_address,
                instance_size: instance_size as u32,
            });
        }
        if targets.len() < 3 {
            return Err(LiveError::Other(format!(
                "semantic bridge did not provide all three confirmed targets (got {})",
                targets.len()
            )));
        }

        let scan_limit = (args.max_scan_mib.saturating_mul(1 << 20)).min(MAX_INSTANCE_SCAN_BYTES);
        if scan_limit < (8 << 20) {
            return Err(LiveError::Other(
                "--max-scan-mib must provide at least 8 MiB".into(),
            ));
        }
        let mut mem = ProcessMemory::new(&attach._handle, INSTANCE_DISCOVERY_BUDGET);
        // Epoch is rechecked immediately before the long heap scan.
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        for target in &targets {
            if !mem.is_readable_span(target.traits_address, 0x108) {
                return Err(LiveError::StaleSnapshot {
                    reason: format!(
                        "{} Traits {} is not readable in the current epoch",
                        target.semantic_name,
                        hex64(target.traits_address)
                    ),
                });
            }
        }

        let result = discover_instances(&mut mem, &air, &targets, scan_limit)?;
        let mut entity_game_pairs = Vec::new();
        let mut camera_game_links = Vec::new();
        let mut game_fields = Vec::new();
        let mut entity_rosters = Vec::new();
        let mut scalar_entity_relations = Vec::new();
        let mut seen_entity_pairs = std::collections::BTreeSet::new();

        let objects = result
            .instances
            .iter()
            .filter_map(|i| {
                parse_hex64(&i.object_address).map(|addr| (i.semantic_name.as_str(), addr))
            })
            .collect::<Vec<_>>();
        let entities = objects
            .iter()
            .filter(|(n, _)| *n == "Entity")
            .map(|(_, a)| *a)
            .collect::<Vec<_>>();
        let games = objects
            .iter()
            .filter(|(n, _)| *n == "GameType")
            .map(|(_, a)| *a)
            .collect::<Vec<_>>();
        let cameras = objects
            .iter()
            .filter(|(n, _)| *n == "CameraController")
            .map(|(_, a)| *a)
            .collect::<Vec<_>>();

        let entity_vtable = result
            .vtables
            .iter()
            .find(|v| v.semantic_name == "Entity")
            .and_then(|v| parse_hex64(&v.vtable_address));
        let entity_instance_size = targets
            .iter()
            .find(|t| t.semantic_name == "Entity")
            .map(|t| t.instance_size);

        for &g in &games {
            // ABC `pool_kind: atom` means pointer-width placement, not tagged
            // Atom representation. Tamarin valueStorageType() maps concrete AS3
            // classes (including Vector<T>) to SST_scriptobject, so these fields
            // are raw ScriptObject* values. Only Object/* use SST_atom.
            //
            // The roster is allowed to become transiently empty/null during
            // death/respawn and other match-state churn. Because instance
            // discovery is the expensive part of a rebind, do a short targeted
            // post-scan reacquisition here rather than treating the first empty
            // sample as terminal. Each non-empty candidate is still validated by
            // inspect_entity_vector(), including Entity identity and +0x518 Game
            // back-reference.
            let mut entities_vector = mem.read_u64(g + layout.roster_offset).ok();
            let mut scalar_entity = mem.read_u64(g + layout.local_entity_offset).ok();
            let mut roster_attempts = 0usize;
            let mut roster = None;

            if let (Some(vtable), Some(instance_size)) = (entity_vtable, entity_instance_size) {
                for attempt in 0..ROSTER_REACQUIRE_ATTEMPTS {
                    roster_attempts = attempt + 1;
                    entities_vector = mem.read_u64(g + layout.roster_offset).ok();
                    scalar_entity = mem.read_u64(g + layout.local_entity_offset).ok();

                    match entities_vector {
                        Some(vector) if vector != 0 => {
                            let current = inspect_entity_vector(
                                &mut mem,
                                &air,
                                vector,
                                vtable,
                                instance_size,
                                g,
                            );
                            let transient_empty = current.status == "validated_empty";
                            roster = Some(current);
                            if !transient_empty {
                                break;
                            }
                        }
                        Some(0) => {
                            roster = None;
                        }
                        None => break,
                        _ => unreachable!(),
                    }

                    if attempt + 1 < ROSTER_REACQUIRE_ATTEMPTS {
                        std::thread::sleep(Duration::from_millis(ROSTER_REACQUIRE_DELAY_MS));
                    }
                }
            }

            game_fields.push(json!({
                "game": hex64(g),
                "entities_vector": entities_vector.map(hex64),
                "scalar_entity": scalar_entity.map(hex64),
                "storage": "SST_scriptobject",
                "roster_reacquire_attempts": roster_attempts,
            }));

            let mut validated_roster_entities = std::collections::BTreeSet::new();
            if let Some(roster) = roster {
                for entry in &roster.entries {
                    if entry.status != "validated_entity" {
                        continue;
                    }
                    let Some(entity) = entry.object_address.as_deref().and_then(parse_hex64) else {
                        continue;
                    };
                    validated_roster_entities.insert(entity);
                    if seen_entity_pairs.insert((g, entity)) {
                        entity_game_pairs.push(json!({
                            "game": hex64(g),
                            "entity": hex64(entity),
                            "entity_game_offset": "0x518",
                            "game_entities_vector_offset": format!("0x{:X}", layout.roster_offset),
                            "vector_index": entry.index,
                            "storage": "Vector.<Entity> AtomList entry; object tag 0x1",
                            "source": "validated_entity_roster",
                            "status": "relation_confirmed"
                        }));
                    }
                }
                entity_rosters.push(json!({
                    "game": hex64(g),
                    "field_offset": format!("0x{:X}", layout.roster_offset),
                    "reacquire_attempts": roster_attempts,
                    "snapshot": roster
                }));
            } else if entities_vector == Some(0) {
                entity_rosters.push(json!({
                    "game": hex64(g),
                    "field_offset": format!("0x{:X}", layout.roster_offset),
                    "reacquire_attempts": roster_attempts,
                    "status": "null_vector"
                }));
            } else {
                entity_rosters.push(json!({
                    "game": hex64(g),
                    "field_offset": format!("0x{:X}", layout.roster_offset),
                    "reacquire_attempts": roster_attempts,
                    "status": "unavailable"
                }));
            }

            // Direct heap-scan Entities are independent corroboration. Do not
            // require them to equal the scalar Entity slot: a roster can contain
            // many entities while +0x600 is a separate singular relation.
            for &e in &entities {
                let entity_game = mem.read_u64(e + 0x518).ok();
                if entity_game == Some(g) && seen_entity_pairs.insert((g, e)) {
                    entity_game_pairs.push(json!({
                        "game": hex64(g),
                        "entity": hex64(e),
                        "entity_game_offset": "0x518",
                        "storage": "SST_scriptobject",
                        "source": "bounded_heap_scan",
                        "scalar_entity_match": scalar_entity == Some(e),
                        "status": "relation_confirmed"
                    }));
                }
            }

            match (scalar_entity, entity_vtable, entity_instance_size) {
                (Some(0), _, _) => scalar_entity_relations.push(json!({
                    "game": hex64(g),
                    "field_offset": format!("0x{:X}", layout.local_entity_offset),
                    "entity": hex64(0),
                    "status": "absent"
                })),
                (Some(entity), Some(vtable), Some(instance_size)) => {
                    let (checks, object_ok) =
                        validate_entity_object(&mut mem, &air, entity, vtable, instance_size, g);
                    let roster_member = validated_roster_entities.contains(&entity);
                    scalar_entity_relations.push(json!({
                        "game": hex64(g),
                        "field_offset": format!("0x{:X}", layout.local_entity_offset),
                        "entity": hex64(entity),
                        "object_identity_valid": object_ok,
                        "validated_roster_member": roster_member,
                        "semantic_label": "scalar_entity_only_not_yet_local_player",
                        "status": if object_ok { "validated_entity_relation" } else { "invalid_entity_relation" },
                        "checks": checks.into_iter().map(CheckJson::from).collect::<Vec<_>>()
                    }));
                }
                _ => scalar_entity_relations.push(json!({
                    "game": hex64(g),
                    "field_offset": format!("0x{:X}", layout.local_entity_offset),
                    "status": "unreadable_or_missing_entity_vtable"
                })),
            }
        }
        let discovered_games = games
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        for &c in &cameras {
            if let Ok(g) = mem.read_u64(c + 0x80) {
                if discovered_games.contains(&g) {
                    camera_game_links.push(json!({
                        "camera": hex64(c),
                        "game": hex64(g),
                        "camera_game_offset": "0x80",
                        "storage": "SST_scriptobject",
                        "status": "relation_confirmed"
                    }));
                }
            }
        }

        let doc = json!({
            "schema_version": "1",
            "air_sha256": attach.air_sha256,
            "process_epoch": {"pid": attach.pid, "start_time": attach.fp_start},
            "source_bridge": args.bridge_path.display().to_string(),
            "scan": result,
            "relations": {
                "game_fields": game_fields,
                "entity_rosters": entity_rosters,
                "scalar_entity_relations": scalar_entity_relations,
                "entity_game_pairs": entity_game_pairs,
                "camera_game_links": camera_game_links,
                "current_layout_offsets": {
                    "entity_game": "0x518",
                    "gametype_entities_vector": format!("0x{:X}", layout.roster_offset),
                    "gametype_scalar_entity": format!("0x{:X}", layout.local_entity_offset),
                    "camera_game": "0x80",
                    "vector_debug_created": format!("0x{:X}", VECTOR_DEBUG_CREATED_OFFSET),
                    "vector_atom_list_data": format!("0x{:X}", VECTOR_ATOM_LIST_DATA_OFFSET),
                    "vector_atom_list_len": format!("0x{:X}", VECTOR_ATOM_LIST_LEN_OFFSET),
                    "traced_list_cookie": format!("0x{:X}", TRACED_LIST_COOKIE_OFFSET),
                    "traced_list_entries": format!("0x{:X}", TRACED_LIST_ENTRIES_OFFSET),
                    "object_vector_cpp_vtable_rva": format!("0x{:X}", CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA),
                    "traced_atom_list_cpp_vtable_rva": format!("0x{:X}", CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA),
                    "vector_smash_secret_rva": format!("0x{:X}", CURRENT_VECTOR_SMASH_SECRET_RVA),
                    "concrete_class_storage": "SST_scriptobject raw pointer",
                    "object_any_storage": "SST_atom; object tag 0x1 when applicable"
                }
            },
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live probe-instances: vtables={} instances={} rosters={} entity_game_pairs={} camera_links={} scanned={}+{} truncated={} bytes_read={} -> {}",
            doc["scan"]["vtables"].as_array().map(|a| a.len()).unwrap_or(0),
            doc["scan"]["instances"].as_array().map(|a| a.len()).unwrap_or(0),
            doc["relations"]["entity_rosters"].as_array().map(|a| a.len()).unwrap_or(0),
            doc["relations"]["entity_game_pairs"].as_array().map(|a| a.len()).unwrap_or(0),
            doc["relations"]["camera_game_links"].as_array().map(|a| a.len()).unwrap_or(0),
            doc["scan"]["stage1_bytes_scanned"].as_u64().unwrap_or(0),
            doc["scan"]["stage2_bytes_scanned"].as_u64().unwrap_or(0),
            doc["scan"]["stage1_truncated"].as_bool().unwrap_or(false)
                || doc["scan"]["stage2_truncated"].as_bool().unwrap_or(false),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    fn confirmed_bridge_target(bridge: &Value, semantic: &str) -> Result<(u64, u32), LiveError> {
        let matches = bridge
            .get("mappings")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|m| {
                m.get("semantic_name").and_then(Value::as_str) == Some(semantic)
                    && m.get("status").and_then(Value::as_str) == Some("confirmed_for_build")
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(LiveError::Other(format!(
                "semantic bridge must contain exactly one confirmed {semantic} mapping (got {})",
                matches.len()
            )));
        }
        let m = matches[0];
        let traits = m
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| {
                LiveError::Other(format!("{semantic} mapping missing traits_address"))
            })?;
        let size = m
            .get("instance_size")
            .and_then(Value::as_u64)
            .filter(|v| *v > 0 && *v <= 0x10000)
            .ok_or_else(|| {
                LiveError::Other(format!("{semantic} mapping has invalid instance_size"))
            })? as u32;
        Ok((traits, size))
    }

    fn unique_saved_instance_root(
        source: &Value,
        semantic: &str,
        expected_traits: u64,
        expected_size: u32,
    ) -> Result<(u64, u64), LiveError> {
        let matches = source["scan"]["instances"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i.get("semantic_name").and_then(Value::as_str) == Some(semantic))
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "saved roots must contain exactly one validated {semantic} instance (got {})",
                    matches.len()
                ),
            });
        }
        let i = matches[0];
        let object = i
            .get("object_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::StaleSnapshot {
                reason: format!("saved {semantic} root has no object_address"),
            })?;
        let vtable = i
            .get("vtable_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::StaleSnapshot {
                reason: format!("saved {semantic} root has no vtable_address"),
            })?;
        let source_traits = i
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64);
        let source_size = i.get("instance_size").and_then(Value::as_u64);
        if source_traits != Some(expected_traits) || source_size != Some(u64::from(expected_size)) {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "saved {semantic} root disagrees with the exact-build semantic bridge"
                ),
            });
        }
        Ok((object, vtable))
    }

    fn unique_saved_vtable(
        source: &Value,
        semantic: &str,
        expected_traits: u64,
    ) -> Result<u64, LiveError> {
        let matches = source["scan"]["vtables"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| v.get("semantic_name").and_then(Value::as_str) == Some(semantic))
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "saved roots must contain exactly one validated {semantic} VTable (got {})",
                    matches.len()
                ),
            });
        }
        let v = matches[0];
        let address = v
            .get("vtable_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::StaleSnapshot {
                reason: format!("saved {semantic} VTable has no address"),
            })?;
        let source_traits = v
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64);
        if source_traits != Some(expected_traits) {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "saved {semantic} VTable disagrees with the exact-build semantic bridge"
                ),
            });
        }
        Ok(address)
    }

    pub fn cmd_dump_animation_state(args: DumpAnimationStateArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::validate_current_scriptobject_instance;
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::BTreeMap;

        const ENTITY_GFX_OFFSET: u64 = 0x440; // _-C1c._-z3q : _-I44
        const I44_ANIMATOR_OFFSET: u64 = 0x70; // _-I44._-l3T : _-mk
        const MK_STATE_MASK_OFFSET: u64 = 0x78; // _-v3C
        const MK_FRAME_INDEX_OFFSET: u64 = 0x7C; // _-j3K
        const MK_REQUEST_MODE_OFFSET: u64 = 0x80; // _-JK
        const MK_DEFERRED_NAME_OFFSET: u64 = 0x100; // _-Y2R : String
        const MK_CURRENT_SEQUENCE_OFFSET: u64 = 0x238; // _-d2W : _-ZO
        const MK_QUEUED_SEQUENCE_OFFSET: u64 = 0x248; // _-K62 : _-ZO
        const MK_FRAME_ACCUMULATOR_OFFSET: u64 = 0x2A0; // _-F2O : Number
        const ZO_TRANSITION_FRAME_OFFSET: u64 = 0x24; // _-u5E
        const ZO_LOOP_START_OFFSET: u64 = 0x2C; // _-M4b
        const ZO_INTERRUPT_FRAME_OFFSET: u64 = 0x34; // _-PF
        const ZO_TOTAL_FRAMES_OFFSET: u64 = 0x38; // _-nu
        const ZO_NAME_OFFSET: u64 = 0x58; // _-M4H : String
        const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
        const READ_BUDGET: u64 = 8 << 20;

        fn class_pin(classes: &[Value], qname: &str) -> Result<(u64, u32), LiveError> {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            Ok((traits, size))
        }
        fn validate_typed(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            object: u64,
            traits: u64,
            size: u32,
            label: &str,
        ) -> Result<(), LiveError> {
            if object == 0 {
                return Err(LiveError::Other(format!("{label} pointer is null")));
            }
            let vtable = mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET)?;
            let (_, ok) =
                validate_current_scriptobject_instance(mem, air, object, vtable, traits, size);
            if !ok {
                return Err(LiveError::Other(format!(
                    "{label} failed current-build ScriptObject validation"
                )));
            }
            Ok(())
        }
        fn read_u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_f64_at(mem: &mut ProcessMemory, address: u64) -> Result<f64, LiveError> {
            let mut bytes = [0u8; 8];
            mem.read_exact(address, &mut bytes)?;
            Ok(f64::from_le_bytes(bytes))
        }
        fn read_opt_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }
        fn sequence_summary(
            mem: &mut ProcessMemory,
            sequence: u64,
        ) -> Result<Option<Value>, LiveError> {
            if sequence == 0 {
                return Ok(None);
            }
            let name = read_opt_string(mem, sequence + ZO_NAME_OFFSET)?
                .ok_or_else(|| LiveError::Other("animation sequence has null/empty name".into()))?;
            let total_frames = read_u32_at(mem, sequence + ZO_TOTAL_FRAMES_OFFSET)?;
            let loop_start = read_u32_at(mem, sequence + ZO_LOOP_START_OFFSET)?;
            let transition_frame = read_u32_at(mem, sequence + ZO_TRANSITION_FRAME_OFFSET)?;
            let interrupt_frame = read_u32_at(mem, sequence + ZO_INTERRUPT_FRAME_OFFSET)?;
            if total_frames == 0 || total_frames > 10000 {
                return Err(LiveError::Other(format!(
                    "animation '{name}' has implausible total frame count {total_frames}"
                )));
            }
            Ok(Some(json!({
                "name": name,
                "total_frames": total_frames,
                "loop_start_frame": loop_start,
                "transition_frame": transition_frame,
                "interrupt_frame": interrupt_frame
            })))
        }

        fn decode_power_contract(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            power_type: u64,
            power_type_traits: u64,
            power_type_size: u32,
            power_asset_traits: u64,
            power_asset_size: u32,
        ) -> Result<Value, LiveError> {
            validate_typed(
                mem,
                air,
                power_type,
                power_type_traits,
                power_type_size,
                "PowerType",
            )?;
            let asset = mem.read_u64(power_type + 0x388)?;
            validate_typed(
                mem,
                air,
                asset,
                power_asset_traits,
                power_asset_size,
                "Power asset descriptor _-86a",
            )?;
            let cast_anim = read_opt_string(mem, asset + 0xB8)?;
            let asset_power_name = read_opt_string(mem, asset + 0x28)?;
            let recover_time = read_u32_at(mem, power_type + 0x28)?;
            let fixed_recover_time = read_u32_at(mem, power_type + 0x2D4)?;
            let g_cancel_time = read_u32_at(mem, power_type + 0x290)?;
            let min_charge_time = read_u32_at(mem, power_type + 0x2D8)?;
            let fixed_min_charge_time = read_u32_at(mem, power_type + 0x21C)?;
            let allow_recover_move = read_u32_at(mem, power_type + 0x1F4)?;
            let allow_jump_during_recover = read_u32_at(mem, power_type + 0x1FC)?;
            if allow_recover_move > 1 || allow_jump_during_recover > 1 {
                return Err(LiveError::Other(
                    "Power recovery Boolean outside {0,1}".into(),
                ));
            }
            Ok(json!({
                "power_id": read_u32_at(mem, power_type + 0x2C)?,
                "asset_power_name": asset_power_name,
                "cast_anim": cast_anim,
                "recover_time": recover_time,
                "fixed_recover_time": fixed_recover_time,
                "g_cancel_time": g_cancel_time,
                "min_charge_time": min_charge_time,
                "fixed_min_charge_time": fixed_min_charge_time,
                "allow_recover_move": allow_recover_move != 0,
                "allow_jump_during_recover": allow_jump_during_recover != 0
            }))
        }
        let attach = attach_runtime(&args.fingerprint_path)?;
        let snapshot: Value = serde_json::from_str(&std::fs::read_to_string(&args.snapshot_path)?)?;
        let entity_str = snapshot
            .pointer("/final_sample/snapshot/local_controlled_entity")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                LiveError::Other("snapshot has no validated local controlled Entity".into())
            })?;
        let entity = parse_hex64(entity_str)
            .ok_or_else(|| LiveError::Other("local Entity address is not valid hex".into()))?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let (entity_traits, entity_size) = class_pin(classes, "_-C1c")?;
        let (i44_traits, i44_size) = class_pin(classes, "_-I44")?;
        let (mk_traits, mk_size) = class_pin(classes, "_-mk")?;
        let (p17_traits, p17_size) = class_pin(classes, "_-P17")?;
        let (power_type_traits, power_type_size) = class_pin(classes, "PowerType")?;
        let (power_asset_traits, power_asset_size) = class_pin(classes, "_-86a")?;
        if entity_size != 0x638
            || i44_size != 0x98
            || mk_size != 0x2A8
            || power_type_size != 0x5B8
            || power_asset_size != 0xC0
        {
            return Err(LiveError::Other(format!("Phase 7D layout drift: Entity=0x{entity_size:X} I44=0x{i44_size:X} mk=0x{mk_size:X} P17=0x{p17_size:X} PowerType=0x{power_type_size:X} asset=0x{power_asset_size:X}")));
        }

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, READ_BUDGET);
        validate_typed(&mut mem, &air, entity, entity_traits, entity_size, "Entity")?;
        let i44 = mem.read_u64(entity + ENTITY_GFX_OFFSET)?;
        validate_typed(
            &mut mem,
            &air,
            i44,
            i44_traits,
            i44_size,
            "Entity graphics _-I44",
        )?;
        let animator = mem.read_u64(i44 + I44_ANIMATOR_OFFSET)?;
        validate_typed(
            &mut mem,
            &air,
            animator,
            mk_traits,
            mk_size,
            "Entity animator _-mk",
        )?;

        let state_mask = read_u32_at(&mut mem, animator + MK_STATE_MASK_OFFSET)?;
        let frame_index = read_u32_at(&mut mem, animator + MK_FRAME_INDEX_OFFSET)?;
        let request_mode = read_u32_at(&mut mem, animator + MK_REQUEST_MODE_OFFSET)?;
        let fractional_frame = read_f64_at(&mut mem, animator + MK_FRAME_ACCUMULATOR_OFFSET)?;
        if !fractional_frame.is_finite() || !(0.0..=10000.0).contains(&fractional_frame) {
            return Err(LiveError::Other(format!(
                "animation fractional frame is invalid: {fractional_frame}"
            )));
        }
        let deferred_name = read_opt_string(&mut mem, animator + MK_DEFERRED_NAME_OFFSET)?;
        let current_sequence_ptr = mem.read_u64(animator + MK_CURRENT_SEQUENCE_OFFSET)?;
        let queued_sequence_ptr = mem.read_u64(animator + MK_QUEUED_SEQUENCE_OFFSET)?;
        let current_sequence = sequence_summary(&mut mem, current_sequence_ptr)?
            .ok_or_else(|| LiveError::Other("current animation sequence is null".into()))?;
        let queued_sequence = sequence_summary(&mut mem, queued_sequence_ptr)?;
        let total_frames = current_sequence["total_frames"].as_u64().unwrap_or(0);
        if u64::from(frame_index) >= total_frames {
            return Err(LiveError::Other(format!(
                "current animation frame {frame_index} is outside total_frames {total_frames}"
            )));
        }

        let local_combat = snapshot.pointer("/final_sample/snapshot/local_controlled_combat");
        let mut combat = BTreeMap::<String, Value>::new();
        let mut power_animation = Value::Null;
        let mut selected_asset = Value::Null;
        let mut source_power_animation = Value::Null;
        let mut active_power_timing = Value::Null;
        if let Some(value) = local_combat {
            combat.insert(
                "active_power_state".into(),
                value
                    .get("active_power_state")
                    .cloned()
                    .unwrap_or(Value::Null),
            );
            combat.insert(
                "held_item".into(),
                value
                    .pointer("/held_item/item_name")
                    .cloned()
                    .unwrap_or(Value::Null),
            );
            if let Some(power) = value.get("active_power").filter(|p| !p.is_null()) {
                combat.insert(
                    "active_power_id".into(),
                    power.get("power_id").cloned().unwrap_or(Value::Null),
                );
                combat.insert(
                    "active_power_name".into(),
                    power.get("power_name").cloned().unwrap_or(Value::Null),
                );
                combat.insert(
                    "source_power_id".into(),
                    power.get("source_power_id").cloned().unwrap_or(Value::Null),
                );
                combat.insert(
                    "cast_index".into(),
                    power.get("cast_index").cloned().unwrap_or(Value::Null),
                );

                if let Some(power_type_str) =
                    power.get("power_type_address").and_then(Value::as_str)
                {
                    let power_type = parse_hex64(power_type_str).ok_or_else(|| {
                        LiveError::Other("active PowerType address invalid".into())
                    })?;
                    power_animation = decode_power_contract(
                        &mut mem,
                        &air,
                        power_type,
                        power_type_traits,
                        power_type_size,
                        power_asset_traits,
                        power_asset_size,
                    )?;
                }

                if let Some(p17_str) = power.get("object_address").and_then(Value::as_str) {
                    let p17 = parse_hex64(p17_str)
                        .ok_or_else(|| LiveError::Other("active P17 address invalid".into()))?;
                    validate_typed(
                        &mut mem,
                        &air,
                        p17,
                        p17_traits,
                        p17_size,
                        "active Power _-P17",
                    )?;
                    let asset = mem.read_u64(p17 + 0xF0)?;
                    validate_typed(
                        &mut mem,
                        &air,
                        asset,
                        power_asset_traits,
                        power_asset_size,
                        "active P17 selected asset _-86a",
                    )?;
                    selected_asset = json!({
                        "asset_power_name": read_opt_string(&mut mem, asset + 0x28)?,
                        "cast_anim": read_opt_string(&mut mem, asset + 0xB8)?,
                        "animation_transition_marker": read_f64_at(&mut mem, p17 + 0x168)?
                    });
                }

                if let Some(p17_str) = power.get("object_address").and_then(Value::as_str) {
                    let p17 = parse_hex64(p17_str).ok_or_else(|| {
                        LiveError::Other("active P17 address invalid for timing".into())
                    })?;
                    let simulation_time_ms = snapshot
                        .pointer("/final_sample/snapshot/match_life_settings/simulation_time_ms")
                        .and_then(Value::as_u64)
                        .ok_or_else(|| {
                            LiveError::Other("snapshot has no validated simulation_time_ms".into())
                        })?;
                    let simulation_frame = simulation_time_ms / 16;
                    let start_frame = u64::from(read_u32_at(&mut mem, p17 + 0x74)?);
                    let recovery_end_frame = u64::from(read_u32_at(&mut mem, p17 + 0x7C)?);
                    let next_cast_frame = u64::from(read_u32_at(&mut mem, p17 + 0xA0)?);
                    let cast_index_live = read_u32_at(&mut mem, p17 + 0xB4)?;
                    let flags = read_u32_at(&mut mem, p17 + 0x8C)?;
                    let fire_complete = read_u32_at(&mut mem, p17 + 0x50)?;
                    let g_cancel_latched = read_u32_at(&mut mem, p17 + 0x58)?;
                    let enabled = read_u32_at(&mut mem, p17 + 0x3C)?;
                    if fire_complete > 1 || g_cancel_latched > 1 || enabled > 1 {
                        return Err(LiveError::Other(
                            "active P17 timing Boolean outside {0,1}".into(),
                        ));
                    }
                    active_power_timing = json!({
                        "simulation_time_ms": simulation_time_ms,
                        "simulation_frame": simulation_frame,
                        "start_frame": start_frame,
                        "elapsed_frames": simulation_frame.saturating_sub(start_frame),
                        "next_cast_frame": next_cast_frame,
                        "frames_until_next_cast": next_cast_frame.saturating_sub(simulation_frame),
                        "recovery_end_frame": recovery_end_frame,
                        "frames_until_recovery_end": recovery_end_frame.saturating_sub(simulation_frame),
                        "cast_index": cast_index_live,
                        "flags": flags,
                        "cast_fire_complete": fire_complete != 0,
                        "g_cancel_latched": g_cancel_latched != 0,
                        "power_enabled": enabled != 0
                    });
                }
                let active_id = power
                    .get("power_id")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32);
                let source_id = power
                    .get("source_power_id")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32);
                if let (Some(source_id), Some(instances_path)) =
                    (source_id, args.power_instances_path.as_ref())
                {
                    if Some(source_id) != active_id {
                        let instances_doc: Value =
                            serde_json::from_str(&std::fs::read_to_string(instances_path)?)?;
                        let instances = instances_doc
                            .get("instances")
                            .and_then(Value::as_array)
                            .or_else(|| {
                                instances_doc
                                    .pointer("/scan/instances")
                                    .and_then(Value::as_array)
                            })
                            .ok_or_else(|| {
                                LiveError::Other(
                                    "Power instance artifact has no instances array".into(),
                                )
                            })?;
                        let mut match_address = None;
                        for item in instances.iter().filter(|item| {
                            item.get("runtime_qname").and_then(Value::as_str) == Some("PowerType")
                        }) {
                            let Some(addr_str) = item.get("object_address").and_then(Value::as_str)
                            else {
                                continue;
                            };
                            let Some(addr) = parse_hex64(addr_str) else {
                                continue;
                            };
                            let vtable = mem.read_u64(addr + 0x10).unwrap_or(0);
                            let (_, valid) = validate_current_scriptobject_instance(
                                &mut mem,
                                &air,
                                addr,
                                vtable,
                                power_type_traits,
                                power_type_size,
                            );
                            if !valid {
                                continue;
                            }
                            if read_u32_at(&mut mem, addr + 0x2C)? == source_id
                                && match_address.replace(addr).is_some()
                            {
                                return Err(LiveError::Other(format!("source PowerID {source_id} resolved to multiple validated PowerTypes")));
                            }
                        }
                        let source = match_address.ok_or_else(|| LiveError::Other(format!("source PowerID {source_id} not found in authenticated PowerType instances")))?;
                        source_power_animation = decode_power_contract(
                            &mut mem,
                            &air,
                            source,
                            power_type_traits,
                            power_type_size,
                            power_asset_traits,
                            power_asset_size,
                        )?;
                    }
                }
            }
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7d_animation_state_snapshot",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {"air_sha256": attach.air_sha256},
            "validation": {
                "entity": "validated_current_build_scriptobject",
                "graphics_wrapper": "validated_current_build_scriptobject",
                "animation_state_machine": "validated_current_build_scriptobject",
                "chain": "Entity._-z3q@0x440 -> _-I44._-l3T@0x70 -> _-mk"
            },
            "animation": {
                "current_sequence": current_sequence,
                "frame_index": frame_index,
                "fractional_frame": fractional_frame,
                "state_mask": state_mask,
                "state_mask_hex": format!("0x{state_mask:08X}"),
                "request_mode": request_mode,
                "queued_sequence": queued_sequence,
                "deferred_request_name": deferred_name
            },
            "combat_context": combat,
            "power_animation_contract": power_animation,
            "selected_power_asset": selected_asset,
            "source_power_animation_contract": source_power_animation,
            "active_power_timing": active_power_timing,
            "source_semantics": {
                "current_sequence": "_-mk._-d2W@0x238:_-ZO",
                "sequence_name": "_-ZO._-M4H@0x58:String",
                "current_frame": "_-mk._-j3K@0x7C:uint",
                "fractional_frame": "_-mk._-F2O@0x2A0:Number",
                "total_frames": "_-ZO._-nu@0x38:uint",
                "queued_sequence": "_-mk._-K62@0x248:_-ZO",
                "deferred_request_name": "_-mk._-Y2R@0x100:String",
                "power_cast_anim": "PowerType._-o50@0x388:_-86a -> _-86a._-g13@0xB8:String",
                "recover_time": "PowerType._-N5y@0x28:uint",
                "fixed_recover_time": "PowerType._-85w@0x2D4:uint",
                "g_cancel_time": "PowerType._-eY@0x290:uint",
                "power_start_frame": "_-P17._-45o@0x74:uint",
                "power_next_cast_frame": "_-P17._-K2K@0xA0:uint",
                "power_recovery_end_frame": "_-P17._-A1h@0x7C:uint",
                "power_cast_index": "_-P17._-ME@0xB4:uint"
            },
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-animation-state: animation={} frame={}/{} request_mode={} -> {}",
            doc["animation"]["current_sequence"]["name"]
                .as_str()
                .unwrap_or("?"),
            frame_index,
            total_frames,
            request_mode,
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_capture_animation_transition(
        args: CaptureAnimationTransitionArgs,
    ) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::validate_current_scriptobject_instance;
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::time::{Duration, Instant};

        const ENTITY_GFX_OFFSET: u64 = 0x440;
        const ENTITY_HANDLER_OFFSET: u64 = 0x4C8;
        const I44_ANIMATOR_OFFSET: u64 = 0x70;
        const HANDLER_ACTIVE_POWER_OFFSET: u64 = 0xE8;
        const MK_STATE_MASK_OFFSET: u64 = 0x78;
        const MK_FRAME_INDEX_OFFSET: u64 = 0x7C;
        const MK_REQUEST_MODE_OFFSET: u64 = 0x80;
        const MK_CURRENT_SEQUENCE_OFFSET: u64 = 0x238;
        const MK_FRAME_ACCUMULATOR_OFFSET: u64 = 0x2A0;
        const ZO_NAME_OFFSET: u64 = 0x58;
        const ZO_TOTAL_FRAMES_OFFSET: u64 = 0x38;
        const POWER_TYPE_OFFSET: u64 = 0xE8;
        const P17_SELECTED_ASSET_OFFSET: u64 = 0xF0;
        const POWER_ID_OFFSET: u64 = 0x2C;
        const POWER_NAME_OFFSET: u64 = 0x340;
        const ASSET_CAST_ANIM_OFFSET: u64 = 0xB8;
        const P17_START_OFFSET: u64 = 0x74;
        const P17_END_OFFSET: u64 = 0x7C;
        const P17_NEXT_CAST_OFFSET: u64 = 0xA0;
        const P17_CAST_INDEX_OFFSET: u64 = 0xB4;
        const P17_FIRE_COMPLETE_OFFSET: u64 = 0x50;
        const GAME_ALT_CURRENT_TIME_OFFSET: u64 = 0x124;
        const GAME_PRIMARY_CURRENT_TIME_OFFSET: u64 = 0x168;
        const GAME_CLOCK_MODE_OFFSET: u64 = 0x1A4;
        const GAME_SECONDARY_STATE_FLAGS_OFFSET: u64 = 0x210;
        const GAME_STATE_FLAGS_OFFSET: u64 = 0x214;
        const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
        const READ_BUDGET: u64 = 64 << 20;

        fn class_pin(classes: &[Value], qname: &str) -> Result<(u64, u32), LiveError> {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            Ok((traits, size))
        }
        fn validate_typed(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            object: u64,
            traits: u64,
            size: u32,
        ) -> bool {
            if object == 0 {
                return false;
            }
            let Ok(vtable) = mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET) else {
                return false;
            };
            validate_current_scriptobject_instance(mem, air, object, vtable, traits, size).1
        }
        fn read_u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_f64_at(mem: &mut ProcessMemory, address: u64) -> Result<f64, LiveError> {
            let mut bytes = [0u8; 8];
            mem.read_exact(address, &mut bytes)?;
            Ok(f64::from_le_bytes(bytes))
        }
        fn read_opt_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }
        fn primary_clock(state: u32, secondary: u32, mode: u32) -> bool {
            const DIRECT_PRIMARY: u32 = 4 | 2 | 4_194_304 | 1024 | 2048 | 8192 | 262_144 | 524_288;
            if state & DIRECT_PRIMARY != 0 {
                return true;
            }
            if state & 32_768 != 0 || (state & 32 != 0 && secondary & 32_768 != 0) {
                return true;
            }
            mode == 2 && (state & 16 != 0 || (state & 32 != 0 && secondary & 16 != 0))
        }
        fn state_labels(mask: u32) -> Vec<&'static str> {
            let mut labels = Vec::new();
            if mask & 0x0000_0002 != 0 {
                labels.push("airborne");
            }
            if mask & 0x0000_4000 != 0 {
                labels.push("dodge_active");
            }
            labels
        }

        if args.duration_ms == 0 || args.duration_ms > 30_000 {
            return Err(LiveError::Other("duration_ms must be in 1..=30000".into()));
        }
        if args.interval_ms == 0 || args.interval_ms > 1000 {
            return Err(LiveError::Other("interval_ms must be in 1..=1000".into()));
        }

        let attach = attach_runtime(&args.fingerprint_path)?;
        let snapshot: Value = serde_json::from_str(&std::fs::read_to_string(&args.snapshot_path)?)?;
        let entity = snapshot
            .pointer("/final_sample/snapshot/local_controlled_entity")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("snapshot has no validated local Entity".into()))?;
        let game = snapshot
            .pointer("/final_sample/snapshot/game/object_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("snapshot has no validated GameType".into()))?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let (entity_traits, entity_size) = class_pin(classes, "_-C1c")?;
        let (game_traits, game_size) = class_pin(classes, "_-76G")?;
        let (i44_traits, i44_size) = class_pin(classes, "_-I44")?;
        let (mk_traits, mk_size) = class_pin(classes, "_-mk")?;
        let (handler_traits, handler_size) = class_pin(classes, "_-F5q")?;
        let (p17_traits, p17_size) = class_pin(classes, "_-P17")?;
        let (power_type_traits, power_type_size) = class_pin(classes, "PowerType")?;
        let (asset_traits, asset_size) = class_pin(classes, "_-86a")?;

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, READ_BUDGET);
        for (label, object, traits, size) in [
            ("Entity", entity, entity_traits, entity_size),
            ("GameType", game, game_traits, game_size),
        ] {
            if !validate_typed(&mut mem, &air, object, traits, size) {
                return Err(LiveError::Other(format!(
                    "{label} failed current-build validation"
                )));
            }
        }
        let i44 = mem.read_u64(entity + ENTITY_GFX_OFFSET)?;
        if !validate_typed(&mut mem, &air, i44, i44_traits, i44_size) {
            return Err(LiveError::Other(
                "Entity graphics _-I44 validation failed".into(),
            ));
        }
        let animator = mem.read_u64(i44 + I44_ANIMATOR_OFFSET)?;
        if !validate_typed(&mut mem, &air, animator, mk_traits, mk_size) {
            return Err(LiveError::Other(
                "Entity animator _-mk validation failed".into(),
            ));
        }
        let handler = mem.read_u64(entity + ENTITY_HANDLER_OFFSET)?;
        if !validate_typed(&mut mem, &air, handler, handler_traits, handler_size) {
            return Err(LiveError::Other(
                "Entity Power handler _-F5q validation failed".into(),
            ));
        }

        let started = Instant::now();
        let deadline = started + Duration::from_millis(args.duration_ms);
        let mut samples = Vec::<Value>::new();
        let mut invalid_samples = 0u64;
        let mut active_samples = 0u64;
        while Instant::now() < deadline {
            let wall_ms = started.elapsed().as_millis() as u64;
            let sample = (|| -> Result<Value, LiveError> {
                let state = read_u32_at(&mut mem, game + GAME_STATE_FLAGS_OFFSET)?;
                let secondary = read_u32_at(&mut mem, game + GAME_SECONDARY_STATE_FLAGS_OFFSET)?;
                let mode = read_u32_at(&mut mem, game + GAME_CLOCK_MODE_OFFSET)?;
                let use_primary = primary_clock(state, secondary, mode);
                let sim_ms = read_u32_at(
                    &mut mem,
                    game + if use_primary {
                        GAME_PRIMARY_CURRENT_TIME_OFFSET
                    } else {
                        GAME_ALT_CURRENT_TIME_OFFSET
                    },
                )?;
                let sim_frame = sim_ms / 16;

                let sequence = mem.read_u64(animator + MK_CURRENT_SEQUENCE_OFFSET)?;
                let animation_name = if sequence == 0 {
                    None
                } else {
                    read_opt_string(&mut mem, sequence + ZO_NAME_OFFSET)?
                };
                let total_frames = if sequence == 0 {
                    0
                } else {
                    read_u32_at(&mut mem, sequence + ZO_TOTAL_FRAMES_OFFSET)?
                };
                let frame_index = read_u32_at(&mut mem, animator + MK_FRAME_INDEX_OFFSET)?;
                let fractional_frame =
                    read_f64_at(&mut mem, animator + MK_FRAME_ACCUMULATOR_OFFSET)?;
                let state_mask = read_u32_at(&mut mem, animator + MK_STATE_MASK_OFFSET)?;
                let request_mode = read_u32_at(&mut mem, animator + MK_REQUEST_MODE_OFFSET)?;
                if !fractional_frame.is_finite() {
                    return Err(LiveError::Other(
                        "non-finite animation frame accumulator".into(),
                    ));
                }

                let p17 = mem.read_u64(handler + HANDLER_ACTIVE_POWER_OFFSET)?;
                let power = if p17 == 0 {
                    Value::Null
                } else {
                    if !validate_typed(&mut mem, &air, p17, p17_traits, p17_size) {
                        return Err(LiveError::Other("active _-P17 validation raced".into()));
                    }
                    let power_type = mem.read_u64(p17 + POWER_TYPE_OFFSET)?;
                    if !validate_typed(
                        &mut mem,
                        &air,
                        power_type,
                        power_type_traits,
                        power_type_size,
                    ) {
                        return Err(LiveError::Other("active PowerType validation raced".into()));
                    }
                    let asset = mem.read_u64(p17 + P17_SELECTED_ASSET_OFFSET)?;
                    if !validate_typed(&mut mem, &air, asset, asset_traits, asset_size) {
                        return Err(LiveError::Other(
                            "selected Power asset validation raced".into(),
                        ));
                    }
                    let power_id = read_u32_at(&mut mem, power_type + POWER_ID_OFFSET)?;
                    let power_name = read_opt_string(&mut mem, power_type + POWER_NAME_OFFSET)?;
                    let cast_anim = read_opt_string(&mut mem, asset + ASSET_CAST_ANIM_OFFSET)?;
                    let start_frame = read_u32_at(&mut mem, p17 + P17_START_OFFSET)?;
                    let end_frame = read_u32_at(&mut mem, p17 + P17_END_OFFSET)?;
                    let next_cast_frame = read_u32_at(&mut mem, p17 + P17_NEXT_CAST_OFFSET)?;
                    let cast_index = read_u32_at(&mut mem, p17 + P17_CAST_INDEX_OFFSET)?;
                    let fire_complete = read_u32_at(&mut mem, p17 + P17_FIRE_COMPLETE_OFFSET)?;
                    if fire_complete > 1 {
                        return Err(LiveError::Other("P17 fire-complete Boolean invalid".into()));
                    }
                    json!({
                        "power_id": power_id,
                        "power_name": power_name,
                        "selected_cast_anim": cast_anim,
                        "cast_index": cast_index,
                        "start_frame": start_frame,
                        "elapsed_frames": sim_frame.saturating_sub(start_frame),
                        "next_cast_frame": next_cast_frame,
                        "frames_until_next_cast": next_cast_frame.saturating_sub(sim_frame),
                        "recovery_end_frame": end_frame,
                        "frames_until_recovery_end": end_frame.saturating_sub(sim_frame),
                        "cast_fire_complete": fire_complete != 0
                    })
                };
                Ok(json!({
                    "wall_ms": wall_ms,
                    "simulation_time_ms": sim_ms,
                    "simulation_frame": sim_frame,
                    "animation": {
                        "name": animation_name,
                        "frame_index": frame_index,
                        "fractional_frame": fractional_frame,
                        "total_frames": total_frames,
                        "state_mask": state_mask,
                        "state_mask_hex": format!("0x{state_mask:08X}"),
                        "state_labels": state_labels(state_mask),
                        "request_mode": request_mode
                    },
                    "power": power
                }))
            })();
            match sample {
                Ok(value) => {
                    if !value["power"].is_null() {
                        active_samples += 1;
                    }
                    samples.push(value);
                }
                Err(error) => {
                    invalid_samples += 1;
                    samples.push(
                        json!({"wall_ms": wall_ms, "invalid": true, "reason": error.to_string()}),
                    );
                }
            }
            std::thread::sleep(Duration::from_millis(args.interval_ms));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7d_animation_transition_capture",
            "status": if invalid_samples == 0 { "pass" } else { "partial" },
            "read_only": true,
            "epoch_local_addresses_included": false,
            "duration_ms": args.duration_ms,
            "interval_ms": args.interval_ms,
            "sample_count": samples.len(),
            "active_power_sample_count": active_samples,
            "invalid_sample_count": invalid_samples,
            "samples": samples,
            "state_mask_semantics": {
                "0x00000002": {"name": "airborne", "provenance": "Entity._-kN() == randomized _-M1 airborne Boolean"},
                "0x00004000": {"name": "dodge_active", "provenance": "Entity._-327() == validated dodge-active Boolean"}
            }
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live capture-animation-transition: samples={} active={} invalid={} -> {}",
            doc["sample_count"].as_u64().unwrap_or(0),
            active_samples,
            invalid_samples,
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_animation_catalog(args: DumpAnimationCatalogArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::{
            decode_object_atom, validate_current_scriptobject_instance,
        };
        use crate::live::runtime::object_vector::{
            CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA, CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA,
            CURRENT_VECTOR_SMASH_SECRET_RVA, TRACED_LIST_COOKIE_OFFSET, TRACED_LIST_ENTRIES_OFFSET,
            VECTOR_ATOM_LIST_DATA_OFFSET, VECTOR_ATOM_LIST_LEN_OFFSET, VECTOR_DEBUG_CREATED_OFFSET,
        };
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::BTreeSet;

        const ENTITY_GFX_OFFSET: u64 = 0x440;
        const I44_ANIMATOR_OFFSET: u64 = 0x70;
        const MK_REGISTRY_OFFSET: u64 = 0x270; // _-J62 : _-e4G
        const REGISTRY_SEQUENCE_VECTOR_OFFSET: u64 = 0x38; // _-B39 : Vector.<_-ZO>
        const REGISTRY_ASSET_NAME_OFFSET: u64 = 0x30; // _-x5v : String
        const REGISTRY_FILE_NAME_OFFSET: u64 = 0x40; // _-42c : String
        const ZO_SOURCE_START_OFFSET: u64 = 0x20; // _-83a
        const ZO_RECOVER_OFFSET: u64 = 0x24; // _-u5E
        const ZO_SEQUENCE_ID_OFFSET: u64 = 0x28; // _-512
        const ZO_LOOP_OFFSET: u64 = 0x2C; // _-M4b
        const ZO_AUX_MARKER_OFFSET: u64 = 0x30; // _-K51
        const ZO_FREE_OFFSET: u64 = 0x34; // _-PF
        const ZO_TOTAL_OFFSET: u64 = 0x38; // _-nu
        const ZO_SERIALIZED_OFFSET: u64 = 0x3C; // _-p3C
        const ZO_NAME_OFFSET: u64 = 0x58; // _-M4H : String
        const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
        const MAX_SEQUENCES: u32 = 4096;
        const READ_BUDGET: u64 = 32 << 20;
        struct AnimationRoleBinding {
            field: &'static str,
            offset: u64,
            requested_name: Option<&'static str>,
            fallback_field: Option<&'static str>,
            kind: &'static str,
        }
        const ROLE_BINDINGS: &[AnimationRoleBinding] = &[
            AnimationRoleBinding {
                field: "_-D3H",
                offset: 0x260,
                requested_name: None,
                fallback_field: None,
                kind: "base_animation",
            },
            AnimationRoleBinding {
                field: "_-g21",
                offset: 0x148,
                requested_name: Some("ItemPickUp"),
                fallback_field: None,
                kind: "direct_lookup",
            },
            AnimationRoleBinding {
                field: "_-X4L",
                offset: 0x178,
                requested_name: Some("FirstPickUp"),
                fallback_field: None,
                kind: "direct_lookup",
            },
            AnimationRoleBinding {
                field: "_-d1Q",
                offset: 0x110,
                requested_name: Some("LookUp"),
                fallback_field: None,
                kind: "direct_lookup",
            },
            AnimationRoleBinding {
                field: "_-h3x",
                offset: 0x118,
                requested_name: Some("LookDown"),
                fallback_field: None,
                kind: "direct_lookup",
            },
            AnimationRoleBinding {
                field: "_-U4x",
                offset: 0x198,
                requested_name: Some("Fall"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-A6l",
                offset: 0x188,
                requested_name: Some("FallTurn"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-fT",
                offset: 0x138,
                requested_name: Some("Jump"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-t5c",
                offset: 0x140,
                requested_name: Some("JumpLand"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-Q22",
                offset: 0x128,
                requested_name: Some("JumpStart"),
                fallback_field: Some("_-t5c"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-c5b",
                offset: 0x190,
                requested_name: Some("JumpDown"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-X3J",
                offset: 0x130,
                requested_name: Some("JumpOff"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-Z5e",
                offset: 0x1A0,
                requested_name: Some("Drop"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-D1q",
                offset: 0x160,
                requested_name: Some("HitReact"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-o5P",
                offset: 0x88,
                requested_name: Some("WallCling"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-nO",
                offset: 0x168,
                requested_name: Some("HitReactLaunch"),
                fallback_field: Some("_-D1q"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-Y3E",
                offset: 0x230,
                requested_name: Some("Danger"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-R4I",
                offset: 0xD0,
                requested_name: Some("RunStart"),
                fallback_field: Some("_-X5y"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-93U",
                offset: 0xC0,
                requested_name: Some("RunStop"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-dD",
                offset: 0xB8,
                requested_name: Some("RunTurn"),
                fallback_field: Some("_-R4I"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-h4J",
                offset: 0x120,
                requested_name: Some("RunFromJump"),
                fallback_field: Some("_-R4I"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-de",
                offset: 0xF8,
                requested_name: Some("ReadyTurn"),
                fallback_field: Some("_-dD"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-o4o",
                offset: 0xC8,
                requested_name: Some("RunStartStop"),
                fallback_field: Some("_-93U"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-830",
                offset: 0xA0,
                requested_name: Some("WallJump"),
                fallback_field: Some("_-fT"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-L4J",
                offset: 0x98,
                requested_name: Some("WallJumpUp"),
                fallback_field: Some("_-fT"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-v3y",
                offset: 0x90,
                requested_name: Some("WallPushAway"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-V2e",
                offset: 0xF0,
                requested_name: Some("RespawnCarry"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-z2",
                offset: 0xE8,
                requested_name: Some("RespawnDrop"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-9T",
                offset: 0xE0,
                requested_name: Some("RespawnFall"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-J1V",
                offset: 0x1C0,
                requested_name: Some("DodgeAir"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-S6I",
                offset: 0x1A8,
                requested_name: Some("DodgeAirUpAngle"),
                fallback_field: Some("_-J1V"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-X6s",
                offset: 0x1F0,
                requested_name: Some("DodgeAirDownAngle"),
                fallback_field: Some("_-J1V"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-13N",
                offset: 0x1B0,
                requested_name: Some("DodgeSpot"),
                fallback_field: Some("_-J1V"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-94B",
                offset: 0x1D8,
                requested_name: Some("DodgeAirFast"),
                fallback_field: Some("_-J1V"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-Q23",
                offset: 0x1D0,
                requested_name: Some("DodgeAirFastUpAngle"),
                fallback_field: Some("_-94B"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-4q",
                offset: 0x1E8,
                requested_name: Some("DodgeAirFastDownAngle"),
                fallback_field: Some("_-94B"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-oX",
                offset: 0x1C8,
                requested_name: Some("DodgeAirFastUp"),
                fallback_field: Some("_-Q23"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-c2P",
                offset: 0x1E0,
                requested_name: Some("DodgeAirFastDown"),
                fallback_field: Some("_-4q"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-J3O",
                offset: 0x1B8,
                requested_name: Some("DodgeRollWall"),
                fallback_field: Some("_-J1V"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-H5R",
                offset: 0x150,
                requested_name: Some("InitSpawn"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-a1L",
                offset: 0x158,
                requested_name: Some("InitDrop"),
                fallback_field: Some("_-z2"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-X6y",
                offset: 0x250,
                requested_name: Some("ThrowCharge"),
                fallback_field: Some("_-D3H"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-z3S",
                offset: 0x258,
                requested_name: Some("AirThrowCharge"),
                fallback_field: Some("_-X6y"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-r2Q",
                offset: 0x268,
                requested_name: Some("Armed"),
                fallback_field: Some("_-Y3E"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-46f",
                offset: 0xB0,
                requested_name: Some("TauntStart"),
                fallback_field: Some("_-g21"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-R1D",
                offset: 0xA8,
                requested_name: Some("TauntEnd"),
                fallback_field: Some("_-g21"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-z5P",
                offset: 0x278,
                requested_name: Some("AirPickUp"),
                fallback_field: Some("_-g21"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-H5Y",
                offset: 0x180,
                requested_name: Some("FallFast"),
                fallback_field: Some("_-U4x"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-m2h",
                offset: 0x200,
                requested_name: Some("DashStart"),
                fallback_field: Some("_-h4J"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-P5t",
                offset: 0x1F8,
                requested_name: Some("DashToReady"),
                fallback_field: Some("_-m2h"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-m4l",
                offset: 0x218,
                requested_name: Some("DashToDash"),
                fallback_field: Some("_-m2h"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-S1u",
                offset: 0x210,
                requested_name: Some("DashToJump"),
                fallback_field: Some("_-m2h"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-i2H",
                offset: 0x208,
                requested_name: Some("DashRun"),
                fallback_field: Some("_-m2h"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-F2d",
                offset: 0x228,
                requested_name: Some("DashBack"),
                fallback_field: Some("_-m2h"),
                kind: "fallback_lookup",
            },
            AnimationRoleBinding {
                field: "_-Gv",
                offset: 0x220,
                requested_name: Some("DashBackToRun"),
                fallback_field: Some("_-R4I"),
                kind: "fallback_lookup",
            },
        ];

        fn class_pin(classes: &[Value], qname: &str) -> Result<(u64, u32), LiveError> {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            Ok((traits, size))
        }
        fn validate_typed(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            object: u64,
            traits: u64,
            size: u32,
            label: &str,
        ) -> Result<(), LiveError> {
            if object == 0 {
                return Err(LiveError::Other(format!("{label} pointer is null")));
            }
            let vtable = mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET)?;
            if !validate_current_scriptobject_instance(mem, air, object, vtable, traits, size).1 {
                return Err(LiveError::Other(format!(
                    "{label} failed current-build ScriptObject validation"
                )));
            }
            Ok(())
        }
        fn read_u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_opt_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }

        let attach = attach_runtime(&args.fingerprint_path)?;
        let snapshot: Value = serde_json::from_str(&std::fs::read_to_string(&args.snapshot_path)?)?;
        let entity = snapshot
            .pointer("/final_sample/snapshot/local_controlled_entity")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("snapshot has no validated local Entity".into()))?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let (entity_traits, entity_size) = class_pin(classes, "_-C1c")?;
        let (i44_traits, i44_size) = class_pin(classes, "_-I44")?;
        let (mk_traits, mk_size) = class_pin(classes, "_-mk")?;
        let (registry_traits, registry_size) = class_pin(classes, "_-e4G")?;
        let (sequence_traits, sequence_size) = class_pin(classes, "_-ZO")?;
        if entity_size != 0x638
            || i44_size != 0x98
            || mk_size != 0x2A8
            || registry_size != 0x50
            || sequence_size != 0x70
        {
            return Err(LiveError::Other(format!(
                "Phase 7E layout drift: Entity=0x{entity_size:X} I44=0x{i44_size:X} mk=0x{mk_size:X} e4G=0x{registry_size:X} ZO=0x{sequence_size:X}"
            )));
        }

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, READ_BUDGET);
        validate_typed(&mut mem, &air, entity, entity_traits, entity_size, "Entity")?;
        let i44 = mem.read_u64(entity + ENTITY_GFX_OFFSET)?;
        validate_typed(
            &mut mem,
            &air,
            i44,
            i44_traits,
            i44_size,
            "Entity graphics _-I44",
        )?;
        let animator = mem.read_u64(i44 + I44_ANIMATOR_OFFSET)?;
        validate_typed(
            &mut mem,
            &air,
            animator,
            mk_traits,
            mk_size,
            "Entity animator _-mk",
        )?;
        let registry = mem.read_u64(animator + MK_REGISTRY_OFFSET)?;
        validate_typed(
            &mut mem,
            &air,
            registry,
            registry_traits,
            registry_size,
            "animation registry _-e4G",
        )?;
        let asset_name = read_opt_string(&mut mem, registry + REGISTRY_ASSET_NAME_OFFSET)?;
        let file_name = read_opt_string(&mut mem, registry + REGISTRY_FILE_NAME_OFFSET)?;

        let vector = mem.read_u64(registry + REGISTRY_SEQUENCE_VECTOR_OFFSET)?;
        if vector == 0 || !mem.is_readable_span(vector, 0x48) {
            return Err(LiveError::Other(
                "animation sequence vector is null/unreadable".into(),
            ));
        }
        let expected_vector_native = air.base + CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA;
        if mem.read_u64(vector)? != expected_vector_native {
            return Err(LiveError::Other(
                "animation sequence vector native vptr drift".into(),
            ));
        }
        let mut created = [0u8; 1];
        mem.read_exact(vector + VECTOR_DEBUG_CREATED_OFFSET, &mut created)?;
        if created[0] != 1 {
            return Err(LiveError::Other(
                "animation sequence vector debug-created flag invalid".into(),
            ));
        }
        let data = mem.read_u64(vector + VECTOR_ATOM_LIST_DATA_OFFSET)?;
        let length = read_u32_at(&mut mem, vector + VECTOR_ATOM_LIST_LEN_OFFSET)?;
        if length == 0 || length > MAX_SEQUENCES {
            return Err(LiveError::Other(format!(
                "animation sequence vector length {length} outside 1..={MAX_SEQUENCES}"
            )));
        }
        let backing_span = TRACED_LIST_ENTRIES_OFFSET as usize + length as usize * 8;
        if data == 0 || !mem.is_readable_span(data, backing_span) {
            return Err(LiveError::Other(
                "animation sequence vector backing unreadable".into(),
            ));
        }
        let expected_backing_native = air.base + CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA;
        if mem.read_u64(data)? != expected_backing_native {
            return Err(LiveError::Other(
                "animation sequence backing native vptr drift".into(),
            ));
        }
        let secret = read_u32_at(&mut mem, air.base + CURRENT_VECTOR_SMASH_SECRET_RVA)?;
        let cookie = read_u32_at(&mut mem, data + TRACED_LIST_COOKIE_OFFSET)?;
        if cookie != (secret ^ length) {
            return Err(LiveError::Other(
                "animation sequence vector smash cookie mismatch".into(),
            ));
        }

        let mut names = BTreeSet::<String>::new();
        let mut sequences = Vec::<Value>::with_capacity(length as usize);
        for index in 0..length {
            let atom = mem.read_u64(data + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8)?;
            let object = decode_object_atom(atom).ok_or_else(|| {
                LiveError::Other(format!(
                    "animation sequence index {index} is not an object atom"
                ))
            })?;
            validate_typed(
                &mut mem,
                &air,
                object,
                sequence_traits,
                sequence_size,
                "animation sequence _-ZO",
            )?;
            let name = read_opt_string(&mut mem, object + ZO_NAME_OFFSET)?.ok_or_else(|| {
                LiveError::Other(format!("animation sequence {index} has empty name"))
            })?;
            if !names.insert(name.clone()) {
                return Err(LiveError::Other(format!(
                    "duplicate animation sequence name '{name}'"
                )));
            }
            let total_frames = read_u32_at(&mut mem, object + ZO_TOTAL_OFFSET)?;
            let loop_start_frame = read_u32_at(&mut mem, object + ZO_LOOP_OFFSET)?;
            let recover_frame = read_u32_at(&mut mem, object + ZO_RECOVER_OFFSET)?;
            let free_frame = read_u32_at(&mut mem, object + ZO_FREE_OFFSET)?;
            let auxiliary_frame_marker = read_u32_at(&mut mem, object + ZO_AUX_MARKER_OFFSET)?;
            if total_frames == 0 || total_frames > 10_000 {
                return Err(LiveError::Other(format!(
                    "animation '{name}' total frame count {total_frames} implausible"
                )));
            }
            sequences.push(json!({
                "index": index,
                "sequence_id": read_u32_at(&mut mem, object + ZO_SEQUENCE_ID_OFFSET)?,
                "name": name,
                "source_start_frame": read_u32_at(&mut mem, object + ZO_SOURCE_START_OFFSET)?,
                "total_frames": total_frames,
                "loop_start_frame": loop_start_frame,
                "recover_frame": recover_frame,
                "free_frame": free_frame,
                "auxiliary_frame_marker": auxiliary_frame_marker,
                "serialized_frame_data_offset": read_u32_at(&mut mem, object + ZO_SERIALIZED_OFFSET)?
            }));
        }
        let mut role_bindings = Vec::<Value>::with_capacity(ROLE_BINDINGS.len());
        let mut dedicated_role_count = 0usize;
        let mut fallback_role_count = 0usize;
        let mut null_role_count = 0usize;
        for role in ROLE_BINDINGS {
            let pointer = mem.read_u64(animator + role.offset)?;
            let resolved_name = if pointer == 0 {
                null_role_count += 1;
                None
            } else {
                validate_typed(
                    &mut mem,
                    &air,
                    pointer,
                    sequence_traits,
                    sequence_size,
                    "animation role sequence _-ZO",
                )?;
                read_opt_string(&mut mem, pointer + ZO_NAME_OFFSET)?
            };
            let requested_present = role.requested_name.is_some_and(|name| names.contains(name));
            let resolved_matches_requested = role
                .requested_name
                .zip(resolved_name.as_deref())
                .is_some_and(|(requested, resolved)| requested == resolved);
            if role.requested_name.is_some() && resolved_name.is_some() {
                if resolved_matches_requested {
                    dedicated_role_count += 1;
                } else {
                    fallback_role_count += 1;
                }
            }
            role_bindings.push(json!({
                "field": role.field,
                "field_offset": role.offset,
                "field_offset_hex": format!("0x{:X}", role.offset),
                "kind": role.kind,
                "requested_name": role.requested_name,
                "requested_present_in_sequence_vector": requested_present,
                "fallback_field": role.fallback_field,
                "resolved_name": resolved_name,
                "resolved_in_sequence_vector": resolved_name.as_deref().is_some_and(|name| names.contains(name)),
                "resolved_matches_requested": resolved_matches_requested
            }));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7e_animation_catalog",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {"air_sha256": attach.air_sha256},
            "registry": {
                "asset_name": asset_name,
                "file_name": file_name,
                "sequence_count": length,
                "unique_name_count": names.len(),
                "source": "_-mk._-J62@0x270:_-e4G -> _-e4G._-B39@0x38:Vector.<_-ZO>"
            },
            "sequences": sequences,
            "role_bindings": role_bindings,
            "role_summary": {
                "role_count": ROLE_BINDINGS.len(),
                "dedicated_role_count": dedicated_role_count,
                "fallback_role_count": fallback_role_count,
                "null_role_count": null_role_count,
                "base_role_count": ROLE_BINDINGS.iter().filter(|role| role.requested_name.is_none()).count()
            },
            "field_semantics": {
                "name": "_-ZO._-M4H@0x58:String",
                "source_start_frame": "_-ZO._-83a@0x20:uint",
                "total_frames": "_-ZO._-nu@0x38:uint",
                "loop_start_frame": "_-ZO._-M4b@0x2C:uint",
                "recover_frame": "_-ZO._-u5E@0x24:uint; AnimDef Recover marker normalized by source start",
                "free_frame": "_-ZO._-PF@0x34:uint; AnimDef Free marker normalized by source start",
                "auxiliary_frame_marker": "_-ZO._-K51@0x30:uint; constructor marker not globally renamed"
            },
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-animation-catalog: sequences={} unique={} -> {}",
            length,
            names.len(),
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_power_animation_links(
        args: DumpPowerAnimationLinksArgs,
    ) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::validate_current_scriptobject_instance;
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::{BTreeMap, BTreeSet};

        const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
        const POWER_ID_OFFSET: u64 = 0x2C;
        const POWER_NAME_OFFSET: u64 = 0x340;
        const POWER_ASSET_OFFSET: u64 = 0x388; // PowerType._-o50 : _-86a
        const ASSET_POWER_NAME_OFFSET: u64 = 0x28; // _-86a._-83P
        const ASSET_CAST_ANIM_OFFSET: u64 = 0xB8; // _-86a._-g13 / CastAnim
        const READ_BUDGET: u64 = 256 << 20;
        const EXPECTED_POWER_COUNT: usize = 3709;

        fn class_pin(classes: &[Value], qname: &str) -> Result<(u64, u32), LiveError> {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            Ok((traits, size))
        }
        fn validate_typed(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            object: u64,
            traits: u64,
            size: u32,
            label: &str,
        ) -> Result<(), LiveError> {
            if object == 0 {
                return Err(LiveError::Other(format!("{label} pointer is null")));
            }
            let vtable = mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET)?;
            if !validate_current_scriptobject_instance(mem, air, object, vtable, traits, size).1 {
                return Err(LiveError::Other(format!(
                    "{label} failed current-build ScriptObject validation"
                )));
            }
            Ok(())
        }
        fn read_u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_opt_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }

        let attach = attach_runtime(&args.fingerprint_path)?;
        let instances: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.power_instances_path)?)?;
        let saved_pid = instances
            .pointer("/process_epoch/pid")
            .and_then(Value::as_u64)
            .ok_or_else(|| LiveError::Other("Power instance artifact missing PID".into()))?
            as u32;
        let saved_start = instances
            .pointer("/process_epoch/start_time")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("Power instance artifact missing start time".into()))?;
        let saved_air = instances
            .get("air_sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("Power instance artifact missing AIR hash".into()))?;
        if saved_pid != attach.pid
            || saved_start != attach.fp_start
            || saved_air != attach.air_sha256
        {
            return Err(LiveError::StaleSnapshot {
                reason:
                    "Phase 7E Power instance artifact does not match current process epoch/build"
                        .into(),
            });
        }
        let power_instances = instances
            .pointer("/scan/instances")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                LiveError::Other("Power instance artifact has no scan.instances".into())
            })?
            .iter()
            .filter(|item| item.get("runtime_qname").and_then(Value::as_str) == Some("PowerType"))
            .collect::<Vec<_>>();
        if power_instances.len() != EXPECTED_POWER_COUNT {
            return Err(LiveError::Other(format!(
                "expected {EXPECTED_POWER_COUNT} authenticated PowerTypes, got {}",
                power_instances.len()
            )));
        }

        let class_catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = class_catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let (power_traits, power_size) = class_pin(classes, "PowerType")?;
        let (asset_traits, asset_size) = class_pin(classes, "_-86a")?;
        if power_size != 0x5B8 || asset_size != 0xC0 {
            return Err(LiveError::Other(format!(
                "Phase 7E Power animation layout drift: PowerType=0x{power_size:X} _-86a=0x{asset_size:X}"
            )));
        }

        let animation_catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.animation_catalog_path)?)?;
        if animation_catalog.get("kind").and_then(Value::as_str)
            != Some("phase7e_animation_catalog")
            || animation_catalog.get("status").and_then(Value::as_str) != Some("pass")
            || animation_catalog.get("read_only").and_then(Value::as_bool) != Some(true)
            || animation_catalog
                .get("epoch_local_addresses_included")
                .and_then(Value::as_bool)
                != Some(false)
            || animation_catalog
                .pointer("/build/air_sha256")
                .and_then(Value::as_str)
                != Some(attach.air_sha256.as_str())
        {
            return Err(LiveError::Other(
                "Phase 7E animation catalog contract/build mismatch".into(),
            ));
        }
        let animation_names = animation_catalog
            .get("sequences")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("animation catalog missing sequences".into()))?
            .iter()
            .filter_map(|sequence| sequence.get("name").and_then(Value::as_str))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, READ_BUDGET);
        let mut seen_ids = BTreeSet::<u32>::new();
        let mut seen_names = BTreeSet::<String>::new();
        let mut unique_cast_anims = BTreeSet::<String>::new();
        let mut cast_counts = BTreeMap::<String, usize>::new();
        let mut records = Vec::<Value>::with_capacity(power_instances.len());
        let mut with_asset = 0usize;
        let mut with_cast_anim = 0usize;
        let mut cast_edges_in_current_registry = 0usize;

        for item in &power_instances {
            let object = item
                .get("object_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other("PowerType instance address invalid".into()))?;
            validate_typed(
                &mut mem,
                &air,
                object,
                power_traits,
                power_size,
                "PowerType",
            )?;
            let power_id = read_u32_at(&mut mem, object + POWER_ID_OFFSET)?;
            let power_name = read_opt_string(&mut mem, object + POWER_NAME_OFFSET)?
                .ok_or_else(|| LiveError::Other("PowerType has empty name".into()))?;
            if power_id == 0 || !seen_ids.insert(power_id) {
                return Err(LiveError::Other(format!(
                    "PowerType ID is zero/duplicate: {power_id}"
                )));
            }
            if !seen_names.insert(power_name.clone()) {
                return Err(LiveError::Other(format!(
                    "PowerType name is duplicate: {power_name}"
                )));
            }

            let asset = mem.read_u64(object + POWER_ASSET_OFFSET)?;
            let (asset_power_name, cast_anim) = if asset == 0 {
                (None, None)
            } else {
                with_asset += 1;
                validate_typed(
                    &mut mem,
                    &air,
                    asset,
                    asset_traits,
                    asset_size,
                    "Power animation asset _-86a",
                )?;
                (
                    read_opt_string(&mut mem, asset + ASSET_POWER_NAME_OFFSET)?,
                    read_opt_string(&mut mem, asset + ASSET_CAST_ANIM_OFFSET)?,
                )
            };
            let in_current_registry = cast_anim
                .as_ref()
                .is_some_and(|name| animation_names.contains(name));
            if let Some(name) = cast_anim.as_ref() {
                with_cast_anim += 1;
                unique_cast_anims.insert(name.clone());
                *cast_counts.entry(name.clone()).or_default() += 1;
                if in_current_registry {
                    cast_edges_in_current_registry += 1;
                }
            }
            records.push(json!({
                "power_id": power_id,
                "power_name": power_name,
                "asset_power_name": asset_power_name,
                "cast_anim": cast_anim,
                "cast_anim_in_current_registry": in_current_registry
            }));
        }
        records.sort_by_key(|record| record["power_id"].as_u64().unwrap_or(u64::MAX));
        let cast_animation_summary = cast_counts
            .into_iter()
            .map(|(name, power_count)| {
                json!({
                    "cast_anim": name,
                    "power_count": power_count,
                    "in_current_registry": animation_names.contains(&name)
                })
            })
            .collect::<Vec<_>>();
        let unique_cast_anims_in_current_registry = unique_cast_anims
            .iter()
            .filter(|name| animation_names.contains(*name))
            .count();

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7e_power_animation_links",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {"air_sha256": attach.air_sha256},
            "population": {
                "authenticated_power_types": power_instances.len(),
                "revalidated_power_types": records.len(),
                "unique_power_ids": seen_ids.len(),
                "unique_power_names": seen_names.len(),
                "with_animation_asset": with_asset,
                "with_cast_anim": with_cast_anim,
                "without_cast_anim": records.len().saturating_sub(with_cast_anim),
                "unique_cast_anim_count": unique_cast_anims.len(),
                "unique_cast_anims_in_current_registry": unique_cast_anims_in_current_registry,
                "power_cast_edges_in_current_registry": cast_edges_in_current_registry
            },
            "current_animation_registry": {
                "asset_name": animation_catalog.pointer("/registry/asset_name"),
                "file_name": animation_catalog.pointer("/registry/file_name"),
                "sequence_count": animation_names.len()
            },
            "powers": records,
            "cast_animation_summary": cast_animation_summary,
            "field_semantics": {
                "power_id": "PowerType._-j4@0x2C:uint",
                "power_name": "PowerType._-b4t@0x340:String",
                "animation_asset": "PowerType._-o50@0x388:_-86a",
                "asset_power_name": "_-86a._-83P@0x28:String",
                "cast_anim": "_-86a._-g13@0xB8:String / XML CastAnim"
            },
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-power-animation-links: powers={} cast={} unique_cast={} current_registry_edges={} -> {}",
            records.len(),
            with_cast_anim,
            unique_cast_anims.len(),
            cast_edges_in_current_registry,
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_animation_corpus(args: DumpAnimationCorpusArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::{
            decode_object_atom, discover_instances, validate_current_scriptobject_instance,
            InstanceTarget, MAX_INSTANCE_SCAN_BYTES,
        };
        use crate::live::runtime::object_vector::{
            CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA, CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA,
            CURRENT_VECTOR_SMASH_SECRET_RVA, TRACED_LIST_COOKIE_OFFSET, TRACED_LIST_ENTRIES_OFFSET,
            VECTOR_ATOM_LIST_DATA_OFFSET, VECTOR_ATOM_LIST_LEN_OFFSET, VECTOR_DEBUG_CREATED_OFFSET,
        };
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::{BTreeMap, BTreeSet};

        const REGISTRY_QNAME: &str = "_-e4G";
        const REGISTRY_SIZE: u32 = 0x50;
        const SEQUENCE_QNAME: &str = "_-ZO";
        const SEQUENCE_SIZE: u32 = 0x70;
        const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
        const REGISTRY_SEQUENCE_VECTOR_OFFSET: u64 = 0x38;
        const REGISTRY_ASSET_NAME_OFFSET: u64 = 0x30;
        const REGISTRY_FILE_NAME_OFFSET: u64 = 0x40;
        const ZO_SOURCE_START_OFFSET: u64 = 0x20;
        const ZO_RECOVER_OFFSET: u64 = 0x24;
        const ZO_SEQUENCE_ID_OFFSET: u64 = 0x28;
        const ZO_LOOP_OFFSET: u64 = 0x2C;
        const ZO_AUX_MARKER_OFFSET: u64 = 0x30;
        const ZO_FREE_OFFSET: u64 = 0x34;
        const ZO_TOTAL_OFFSET: u64 = 0x38;
        const ZO_NAME_OFFSET: u64 = 0x58;
        const MAX_SEQUENCES: u32 = 4096;
        const SCAN_BUDGET: u64 = 3 << 30;

        fn class_pin(classes: &[Value], qname: &str) -> Result<(u64, u32), LiveError> {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            Ok((traits, size))
        }
        fn validate_typed(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            object: u64,
            traits: u64,
            size: u32,
        ) -> bool {
            if object == 0 {
                return false;
            }
            let Ok(vtable) = mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET) else {
                return false;
            };
            validate_current_scriptobject_instance(mem, air, object, vtable, traits, size).1
        }
        fn read_u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_opt_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }
        fn decode_registry(
            mem: &mut ProcessMemory,
            air: &ModuleBounds,
            registry: u64,
            sequence_traits: u64,
        ) -> Result<(String, String, Vec<Value>, String), LiveError> {
            let asset_name = read_opt_string(mem, registry + REGISTRY_ASSET_NAME_OFFSET)?
                .ok_or_else(|| LiveError::Other("registry asset name missing".into()))?;
            let file_name = read_opt_string(mem, registry + REGISTRY_FILE_NAME_OFFSET)?
                .ok_or_else(|| LiveError::Other("registry file name missing".into()))?;
            let vector = mem.read_u64(registry + REGISTRY_SEQUENCE_VECTOR_OFFSET)?;
            if vector == 0 || !mem.is_readable_span(vector, 0x48) {
                return Err(LiveError::Other(
                    "registry sequence vector null/unreadable".into(),
                ));
            }
            if mem.read_u64(vector)? != air.base + CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA {
                return Err(LiveError::Other(
                    "registry sequence vector native vptr drift".into(),
                ));
            }
            let mut created = [0u8; 1];
            mem.read_exact(vector + VECTOR_DEBUG_CREATED_OFFSET, &mut created)?;
            if created[0] != 1 {
                return Err(LiveError::Other(
                    "registry sequence vector debug flag invalid".into(),
                ));
            }
            let data = mem.read_u64(vector + VECTOR_ATOM_LIST_DATA_OFFSET)?;
            let length = read_u32_at(mem, vector + VECTOR_ATOM_LIST_LEN_OFFSET)?;
            if length == 0 || length > MAX_SEQUENCES {
                return Err(LiveError::Other(format!(
                    "registry sequence count {length} outside 1..={MAX_SEQUENCES}"
                )));
            }
            let span = TRACED_LIST_ENTRIES_OFFSET as usize + length as usize * 8;
            if data == 0 || !mem.is_readable_span(data, span) {
                return Err(LiveError::Other(
                    "registry sequence backing unreadable".into(),
                ));
            }
            if mem.read_u64(data)? != air.base + CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA {
                return Err(LiveError::Other(
                    "registry traced backing vptr drift".into(),
                ));
            }
            let secret = read_u32_at(mem, air.base + CURRENT_VECTOR_SMASH_SECRET_RVA)?;
            let cookie = read_u32_at(mem, data + TRACED_LIST_COOKIE_OFFSET)?;
            if cookie != (secret ^ length) {
                return Err(LiveError::Other(
                    "registry sequence smash cookie mismatch".into(),
                ));
            }
            let mut names = BTreeSet::<String>::new();
            let mut sequences = Vec::<Value>::with_capacity(length as usize);
            let mut signature = String::new();
            for index in 0..length {
                let atom =
                    mem.read_u64(data + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8)?;
                let object = decode_object_atom(atom).ok_or_else(|| {
                    LiveError::Other(format!(
                        "registry sequence index {index} is not object atom"
                    ))
                })?;
                if !validate_typed(mem, air, object, sequence_traits, SEQUENCE_SIZE) {
                    return Err(LiveError::Other(format!(
                        "registry sequence index {index} failed _-ZO validation"
                    )));
                }
                let name = read_opt_string(mem, object + ZO_NAME_OFFSET)?
                    .ok_or_else(|| LiveError::Other("registry sequence name empty".into()))?;
                if !names.insert(name.clone()) {
                    return Err(LiveError::Other(format!(
                        "registry contains duplicate sequence name '{name}'"
                    )));
                }
                let id = read_u32_at(mem, object + ZO_SEQUENCE_ID_OFFSET)?;
                let source_start = read_u32_at(mem, object + ZO_SOURCE_START_OFFSET)?;
                let total = read_u32_at(mem, object + ZO_TOTAL_OFFSET)?;
                let loop_start = read_u32_at(mem, object + ZO_LOOP_OFFSET)?;
                let recover = read_u32_at(mem, object + ZO_RECOVER_OFFSET)?;
                let free = read_u32_at(mem, object + ZO_FREE_OFFSET)?;
                let aux = read_u32_at(mem, object + ZO_AUX_MARKER_OFFSET)?;
                if total == 0 || total > 10_000 {
                    return Err(LiveError::Other(format!(
                        "registry animation '{name}' total frame count {total} implausible"
                    )));
                }
                signature.push_str(&format!(
                    "{id}|{name}|{source_start}|{total}|{loop_start}|{recover}|{free}|{aux};"
                ));
                sequences.push(json!({
                    "index": index,
                    "sequence_id": id,
                    "name": name,
                    "source_start_frame": source_start,
                    "total_frames": total,
                    "loop_start_frame": loop_start,
                    "recover_frame": recover,
                    "free_frame": free,
                    "auxiliary_frame_marker": aux
                }));
            }
            Ok((asset_name, file_name, sequences, signature))
        }

        let attach = attach_runtime(&args.fingerprint_path)?;
        let class_catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = class_catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let (registry_traits, registry_size) = class_pin(classes, REGISTRY_QNAME)?;
        let (sequence_traits, sequence_size) = class_pin(classes, SEQUENCE_QNAME)?;
        if registry_size != REGISTRY_SIZE || sequence_size != SEQUENCE_SIZE {
            return Err(LiveError::Other(format!(
                "Phase 7F layout drift: e4G=0x{registry_size:X} ZO=0x{sequence_size:X}"
            )));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let scan_limit = (args.max_scan_mib.saturating_mul(1 << 20)).min(MAX_INSTANCE_SCAN_BYTES);
        let target = InstanceTarget {
            semantic_name: "AnimationRegistry".into(),
            runtime_qname: REGISTRY_QNAME.into(),
            traits_address: registry_traits,
            instance_size: registry_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, SCAN_BUDGET);
        let scan = discover_instances(&mut mem, &air, &[target], scan_limit)?;
        if scan.stage2_truncated {
            return Err(LiveError::Other(
                "Phase 7F registry scan stage2 truncated; refusing incomplete corpus".into(),
            ));
        }

        let discovered = scan
            .instances
            .iter()
            .filter(|item| item.runtime_qname == REGISTRY_QNAME)
            .collect::<Vec<_>>();
        let mut unique = BTreeMap::<String, (String, Value)>::new();
        let mut rejected = 0usize;
        let mut duplicate_instances = 0usize;
        let mut rejection_reasons = BTreeMap::<String, usize>::new();
        for instance in &discovered {
            let Some(registry) = parse_hex64(&instance.object_address) else {
                rejected += 1;
                *rejection_reasons
                    .entry("invalid_object_address".into())
                    .or_default() += 1;
                continue;
            };
            if !validate_typed(&mut mem, &air, registry, registry_traits, registry_size) {
                rejected += 1;
                *rejection_reasons
                    .entry("registry_revalidation_failed".into())
                    .or_default() += 1;
                continue;
            }
            match decode_registry(&mut mem, &air, registry, sequence_traits) {
                Ok((asset_name, file_name, sequences, signature)) => {
                    let key = format!("{file_name}/{asset_name}");
                    let record = json!({
                        "key": key,
                        "asset_name": asset_name,
                        "file_name": file_name,
                        "sequence_count": sequences.len(),
                        "unique_name_count": sequences.len(),
                        "sequences": sequences
                    });
                    match unique.get(&key) {
                        Some((existing_signature, _)) if existing_signature == &signature => {
                            duplicate_instances += 1;
                        }
                        Some(_) => {
                            return Err(LiveError::Other(format!(
                                "duplicate registry key '{key}' has divergent sequence content"
                            )));
                        }
                        None => {
                            unique.insert(key, (signature, record));
                        }
                    }
                }
                Err(error) => {
                    rejected += 1;
                    let reason = error.to_string();
                    *rejection_reasons.entry(reason).or_default() += 1;
                }
            }
        }
        let registries = unique
            .into_values()
            .map(|(_, record)| record)
            .collect::<Vec<_>>();
        let mut global_names = BTreeSet::<String>::new();
        let mut total_sequence_records = 0usize;
        let mut max_registry_sequence_count = 0usize;
        for registry in &registries {
            let sequences = registry["sequences"].as_array().expect("constructed array");
            total_sequence_records += sequences.len();
            max_registry_sequence_count = max_registry_sequence_count.max(sequences.len());
            for sequence in sequences {
                if let Some(name) = sequence["name"].as_str() {
                    global_names.insert(name.to_owned());
                }
            }
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let rejection_summary = rejection_reasons
            .into_iter()
            .map(|(reason, count)| json!({"reason": reason, "count": count}))
            .collect::<Vec<_>>();
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7f_loaded_animation_corpus",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {"air_sha256": attach.air_sha256},
            "summary": {
                "discovered_registry_instances": discovered.len(),
                "unique_registry_count": registries.len(),
                "duplicate_registry_instances": duplicate_instances,
                "rejected_registry_instances": rejected,
                "total_sequence_records": total_sequence_records,
                "global_unique_sequence_names": global_names.len(),
                "max_registry_sequence_count": max_registry_sequence_count
            },
            "scan": {
                "stage1_bytes_scanned": scan.stage1_bytes_scanned,
                "stage2_bytes_scanned": scan.stage2_bytes_scanned,
                "stage1_truncated": scan.stage1_truncated,
                "stage2_truncated": scan.stage2_truncated
            },
            "rejection_summary": rejection_summary,
            "registries": registries,
            "field_semantics": {
                "registry_asset_name": "_-e4G._-x5v@0x30:String",
                "registry_sequence_vector": "_-e4G._-B39@0x38:Vector.<_-ZO>",
                "registry_file_name": "_-e4G._-42c@0x40:String",
                "sequence_name": "_-ZO._-M4H@0x58:String"
            },
            "evidence_boundary": "Corpus covers authenticated _-e4G registry instances present in the scanned current process epoch; it is not a claim that unloaded animation assets are resident.",
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-animation-corpus: discovered={} unique={} duplicates={} rejected={} sequence_records={} unique_names={} stage2_truncated={} -> {}",
            discovered.len(),
            registries.len(),
            duplicate_instances,
            rejected,
            total_sequence_records,
            global_names.len(),
            scan.stage2_truncated,
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_live_items(args: DumpLiveItemsArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::{
            discover_instances, InstanceTarget, MAX_INSTANCE_SCAN_BYTES,
        };
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;

        const ITEM_OBJECT_QNAME: &str = "_-545";
        const ITEM_OBJECT_SIZE: u32 = 0x208;
        const SCAN_BUDGET: u64 = 2 << 30;
        const ITEM_TYPE_ID_OFFSET: u64 = 0xD8;
        const ITEM_TYPE_WEAPON_OFFSET: u64 = 0x24;
        const ITEM_TYPE_NAME_OFFSET: u64 = 0x168;

        let attach = attach_runtime(&args.fingerprint_path)?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let matches = classes
            .iter()
            .filter(|class| {
                class.pointer("/qname/qualified").and_then(Value::as_str) == Some(ITEM_OBJECT_QNAME)
                    && class.get("status").and_then(Value::as_str) == Some("validated")
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(LiveError::Other(format!(
                "expected one validated {ITEM_OBJECT_QNAME} class, got {}",
                matches.len()
            )));
        }
        let class = matches[0];
        let traits_address = class
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("item-object Traits address missing".into()))?;
        let instance_size = class
            .get("instance_size")
            .and_then(Value::as_u64)
            .ok_or_else(|| LiveError::Other("item-object instance_size missing".into()))?
            as u32;
        if instance_size != ITEM_OBJECT_SIZE {
            return Err(LiveError::Other(format!(
                "item-object size drift: expected 0x{ITEM_OBJECT_SIZE:X}, got 0x{instance_size:X}"
            )));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let scan_limit = (args.max_scan_mib.saturating_mul(1 << 20)).min(MAX_INSTANCE_SCAN_BYTES);
        let target = InstanceTarget {
            semantic_name: "SpawnedItem".into(),
            runtime_qname: ITEM_OBJECT_QNAME.into(),
            traits_address,
            instance_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, SCAN_BUDGET);
        let scan = discover_instances(&mut mem, &air, &[target], scan_limit)?;

        fn u32_at(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut b = [0u8; 4];
            mem.read_exact(address, &mut b)?;
            Ok(u32::from_le_bytes(b))
        }
        fn f64_at(mem: &mut ProcessMemory, address: u64) -> Result<f64, LiveError> {
            let mut b = [0u8; 8];
            mem.read_exact(address, &mut b)?;
            Ok(f64::from_le_bytes(b))
        }
        fn sane_f64(value: f64) -> Option<f64> {
            value.is_finite().then_some(value)
        }

        let mut records = Vec::new();
        let mut rejected = 0usize;
        for instance in scan
            .instances
            .iter()
            .filter(|item| item.runtime_qname == ITEM_OBJECT_QNAME)
        {
            let object = parse_hex64(&instance.object_address)
                .ok_or_else(|| LiveError::Other("item-object address invalid".into()))?;
            let item_type = mem.read_u64(object + 0xE0)?;
            if item_type == 0 {
                rejected += 1;
                continue;
            }
            let item_id = u32_at(&mut mem, item_type + ITEM_TYPE_ID_OFFSET)?;
            let weapon_raw = u32_at(&mut mem, item_type + ITEM_TYPE_WEAPON_OFFSET)?;
            if item_id == 0 || item_id > 4095 || weapon_raw > 1 {
                rejected += 1;
                continue;
            }
            let name_ptr = mem.read_u64(item_type + ITEM_TYPE_NAME_OFFSET)?;
            if name_ptr == 0 {
                rejected += 1;
                continue;
            }
            let name = read_runtime_string(&mut mem, RuntimeStringAddress::new(name_ptr))?.string;
            if name.is_empty() {
                rejected += 1;
                continue;
            }
            let state_code = u32_at(&mut mem, object + 0x90)?;
            if state_code > 9 {
                rejected += 1;
                continue;
            }
            let x = sane_f64(f64_at(&mut mem, object + 0x1A0)?);
            let y = sane_f64(f64_at(&mut mem, object + 0x198)?);
            let velocity_x = sane_f64(f64_at(&mut mem, object + 0x148)?);
            let velocity_y = sane_f64(f64_at(&mut mem, object + 0x140)?);
            records.push(json!({
                "item_id":item_id,
                "name":name,
                "is_weapon":weapon_raw != 0,
                "state_code":state_code,
                "spawn_time":u32_at(&mut mem, object + 0x78)?,
                "owner_entity_id":u32_at(&mut mem, object + 0x64)?,
                "last_interaction_time":u32_at(&mut mem, object + 0x5C)?,
                "x":x,"y":y,"velocity_x":velocity_x,"velocity_y":velocity_y,
                "held_item_object_present":mem.read_u64(object + 0xE8)? != 0,
                "held_by_power_present":mem.read_u64(object + 0xF0)? != 0,
                "collision_surface_present":mem.read_u64(object + 0x110)? != 0
            }));
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let mut state_counts = std::collections::BTreeMap::<u32, usize>::new();
        for record in &records {
            if let Some(code) = record["state_code"].as_u64() {
                *state_counts.entry(code as u32).or_default() += 1;
            }
        }
        let doc = json!({
            "schema_version":"1","kind":"phase7c_live_item_snapshot","status":"pass","read_only":true,"epoch_local_addresses_included":false,
            "build":{"air_sha256":attach.air_sha256},
            "class":{"runtime_qname":ITEM_OBJECT_QNAME,"instance_size":"0x208"},
            "semantics":{"spawn_time":"_-N3G@0x78","lifecycle_state":"_-a2U@0x90","item_type":"_-w5D@0xE0","x":"_-Y4A@0x1A0 via _-A5x/_-84j","y":"_-u1l@0x198 via _-S5d/_-se","velocity_x":"_-F2D@0x148","velocity_y":"_-f5i@0x140","owner_entity_id":"_-A4V@0x64"},
            "state_constants":{"0":"_-X3Z","1":"_-y4U","2":"_-91K","3":"_-K1A","4":"_-e4y","5":"_-u57","6":"_-mA","7":"_-k16","8":"_-iO","9":"_-Se"},
            "proven_transitions":["constructor:param6->state","state4->state2 after spawn delay","state1->state0 when speed falls below threshold","q3z sets state1","E5b sets state7"],
            "scan":{"stage1_truncated":scan.stage1_truncated,"stage2_truncated":scan.stage2_truncated,"stage1_bytes_scanned":scan.stage1_bytes_scanned,"stage2_bytes_scanned":scan.stage2_bytes_scanned},
            "counts":{"discovered":scan.instances.iter().filter(|item| item.runtime_qname == ITEM_OBJECT_QNAME).count(),"validated_records":records.len(),"rejected":rejected,"state_counts":state_counts},
            "records":records,"bytes_read":mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-live-items: discovered={} records={} rejected={} stage2_truncated={} -> {}",
            doc["counts"]["discovered"].as_u64().unwrap_or(0),
            doc["counts"]["validated_records"].as_u64().unwrap_or(0),
            rejected,
            scan.stage2_truncated,
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_world_objects(args: DumpWorldObjectsArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::{
            discover_instances, InstanceTarget, MAX_INSTANCE_SCAN_BYTES,
        };
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::BTreeMap;

        const SCAN_BUDGET: u64 = 2 << 30;
        let attach = attach_runtime(&args.fingerprint_path)?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let wanted = [
            ("ItemSpawn", 0x68u32),
            ("Hazard", 0x88u32),
            ("MovingPlatform", 0xC0u32),
        ];
        let mut targets = Vec::new();
        for (qname, expected_size) in wanted {
            let matches = classes
                .iter()
                .filter(|class| {
                    class.pointer("/qname/qualified").and_then(Value::as_str) == Some(qname)
                        && class.get("status").and_then(Value::as_str) == Some("validated")
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(LiveError::Other(format!(
                    "expected one validated {qname} class, got {}",
                    matches.len()
                )));
            }
            let class = matches[0];
            let traits_address = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| LiveError::Other(format!("{qname} Traits address missing")))?;
            let instance_size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .ok_or_else(|| LiveError::Other(format!("{qname} instance_size missing")))?
                as u32;
            if instance_size != expected_size {
                return Err(LiveError::Other(format!(
                    "{qname} size drift: expected 0x{expected_size:X}, got 0x{instance_size:X}"
                )));
            }
            targets.push(InstanceTarget {
                semantic_name: qname.into(),
                runtime_qname: qname.into(),
                traits_address,
                instance_size,
            });
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let scan_limit = (args.max_scan_mib.saturating_mul(1 << 20)).min(MAX_INSTANCE_SCAN_BYTES);
        let mut mem = ProcessMemory::new(&attach._handle, SCAN_BUDGET);
        let scan = discover_instances(&mut mem, &air, &targets, scan_limit)?;

        fn read_u32_exact(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_f64_exact(mem: &mut ProcessMemory, address: u64) -> Result<f64, LiveError> {
            let mut bytes = [0u8; 8];
            mem.read_exact(address, &mut bytes)?;
            Ok(f64::from_le_bytes(bytes))
        }
        fn finite(value: f64, label: &str) -> Result<f64, LiveError> {
            if value.is_finite() {
                Ok(value)
            } else {
                Err(LiveError::Other(format!("{label} is not finite")))
            }
        }

        let mut spawn_records = Vec::new();
        let mut hazard_records = Vec::new();
        let mut platform_records = Vec::new();
        let mut by_type = BTreeMap::<String, usize>::new();
        for item in &scan.instances {
            *by_type.entry(item.runtime_qname.clone()).or_default() += 1;
            let object = parse_hex64(&item.object_address)
                .ok_or_else(|| LiveError::Other("world object address invalid".into()))?;
            match item.runtime_qname.as_str() {
                "ItemSpawn" => {
                    let x = finite(read_f64_exact(&mut mem, object + 0x48)?, "ItemSpawn.x")?;
                    let y = finite(read_f64_exact(&mut mem, object + 0x40)?, "ItemSpawn.y")?;
                    let width =
                        finite(read_f64_exact(&mut mem, object + 0x58)?, "ItemSpawn.width")?;
                    let height =
                        finite(read_f64_exact(&mut mem, object + 0x60)?, "ItemSpawn.height")?;
                    let platform_attached = mem.read_u64(object + 0x28)? != 0;
                    spawn_records.push(json!({"x":x,"y":y,"width":width,"height":height,"right":x+width,"bottom":y+height,"platform_attached":platform_attached}));
                }
                "Hazard" => {
                    let face_left = read_u32_exact(&mut mem, object + 0x20)?;
                    let ready_latch = read_u32_exact(&mut mem, object + 0x24)?;
                    if face_left > 1 || ready_latch > 1 {
                        return Err(LiveError::Other("Hazard Boolean slot outside {0,1}".into()));
                    }
                    hazard_records.push(json!({
                        "face_left":face_left != 0,
                        "ready_animation_latch":ready_latch != 0,
                        "next_ready_time":read_u32_exact(&mut mem, object + 0x28)?,
                        "cooldown_ms":read_u32_exact(&mut mem, object + 0x2C)?,
                        "position_anchor_platform_present":mem.read_u64(object + 0x48)? != 0,
                        "visual_parent_platform_present":mem.read_u64(object + 0x40)? != 0,
                        "trap_power_vector_present":mem.read_u64(object + 0x50)? != 0,
                        "anim_offset_x":finite(read_f64_exact(&mut mem, object + 0x80)?, "Hazard.anim_offset_x")?,
                        "anim_offset_y":finite(read_f64_exact(&mut mem, object + 0x78)?, "Hazard.anim_offset_y")?,
                        "anim_rotation_radians":finite(read_f64_exact(&mut mem, object + 0x70)?, "Hazard.anim_rotation")?
                    }));
                }
                "MovingPlatform" => {
                    let moved = read_u32_exact(&mut mem, object + 0x20)?;
                    let paused = read_u32_exact(&mut mem, object + 0x24)?;
                    if moved > 1 || paused > 1 {
                        return Err(LiveError::Other(
                            "MovingPlatform Boolean slot outside {0,1}".into(),
                        ));
                    }
                    let name_ptr = mem.read_u64(object + 0x48)?;
                    let identifier = if name_ptr == 0 {
                        None
                    } else {
                        Some(
                            read_runtime_string(&mut mem, RuntimeStringAddress::new(name_ptr))?
                                .string,
                        )
                    };
                    let sampled_x_raw = read_f64_exact(&mut mem, object + 0xB8)?;
                    let sampled_y_raw = read_f64_exact(&mut mem, object + 0xB0)?;
                    let sampled_x = sampled_x_raw.is_finite().then_some(sampled_x_raw);
                    let sampled_y = sampled_y_raw.is_finite().then_some(sampled_y_raw);
                    platform_records.push(json!({
                        "identifier":identifier,
                        "moved_this_frame":moved != 0,
                        "paused_or_disabled":paused != 0,
                        "path_phase_offset":read_u32_exact(&mut mem, object + 0x28)?,
                        "last_sample_tick":read_u32_exact(&mut mem, object + 0x2C)?,
                        "numeric_platform_id":read_u32_exact(&mut mem, object + 0x30)?,
                        "x":finite(read_f64_exact(&mut mem, object + 0xA0)?, "MovingPlatform.x")?,
                        "y":finite(read_f64_exact(&mut mem, object + 0x98)?, "MovingPlatform.y")?,
                        "path_speed_scale":finite(read_f64_exact(&mut mem, object + 0xA8)?, "MovingPlatform.path_speed_scale")?,
                        "sampled_x":sampled_x,
                        "sampled_y":sampled_y
                    }));
                }
                _ => {}
            }
        }
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let doc = json!({
            "schema_version":"1",
            "kind":"phase7c_world_object_snapshot",
            "status":"pass",
            "read_only":true,
            "epoch_local_addresses_included":false,
            "build":{"air_sha256":attach.air_sha256},
            "scan":{"stage1_bytes_scanned":scan.stage1_bytes_scanned,"stage2_bytes_scanned":scan.stage2_bytes_scanned,"stage1_truncated":scan.stage1_truncated,"stage2_truncated":scan.stage2_truncated},
            "counts":{"item_spawns":spawn_records.len(),"hazards":hazard_records.len(),"moving_platforms":platform_records.len()},
            "semantics":{
                "ItemSpawn":{"x":"_-U4k._-A47@0x48","y":"_-U4k._-X3o@0x40","width":"ItemSpawn._-I4y@0x58","height":"ItemSpawn._-E4q@0x60"},
                "Hazard":{"face_left":"_-R6a@0x20","next_ready_time":"_-A5A@0x28","cooldown_ms":"_-V6@0x2C","trap_powers":"_-T1b@0x50","anim_rotation_radians":"_-Em@0x70","anim_offset_y":"_-Fq@0x78","anim_offset_x":"_-h2k@0x80"},
                "MovingPlatform":{"moved_this_frame":"_-G1m@0x20","paused_or_disabled":"_-R24@0x24","identifier":"_-63T@0x48","y":"_-m33@0x98","x":"_-84s@0xA0","path_speed_scale":"_-F5f@0xA8","sampled_y":"_-j40@0xB0","sampled_x":"_-14Z@0xB8"}
            },
            "item_spawns":spawn_records,
            "hazards":hazard_records,
            "moving_platforms":platform_records,
            "bytes_read":mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!("live dump-world-objects: item_spawns={} hazards={} moving_platforms={} stage2_truncated={} bytes_read={} -> {}", doc["counts"]["item_spawns"].as_u64().unwrap_or(0), doc["counts"]["hazards"].as_u64().unwrap_or(0), doc["counts"]["moving_platforms"].as_u64().unwrap_or(0), scan.stage2_truncated, mem.bytes_read(), args.out.display());
        Ok(())
    }
    pub fn cmd_dump_item_identities(args: DumpItemIdentitiesArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::{
            discover_instances, validate_current_scriptobject_instance, InstanceTarget,
            MAX_INSTANCE_SCAN_BYTES,
        };
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::{BTreeMap, BTreeSet};

        const ITEM_TYPE_SIZE: u32 = 0x280;
        const ITEM_IS_WEAPON_OFFSET: u64 = 0x24;
        const ITEM_ID_OFFSET: u64 = 0xD8;
        const ITEM_NAME_STRING_OFFSET: u64 = 0x168;
        const ITEM_SCAN_BUDGET: u64 = 2 << 30;

        fn read_bool(
            mem: &mut ProcessMemory,
            address: u64,
            label: &str,
        ) -> Result<bool, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            let raw = u32::from_le_bytes(bytes);
            if raw > 1 {
                return Err(LiveError::Other(format!(
                    "{label} Boolean outside {{0,1}}: {raw}"
                )));
            }
            Ok(raw != 0)
        }
        fn read_u32_field(mem: &mut ProcessMemory, address: u64) -> Result<u32, LiveError> {
            let mut bytes = [0u8; 4];
            mem.read_exact(address, &mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        fn read_f64_field(mem: &mut ProcessMemory, address: u64) -> Result<f64, LiveError> {
            let mut bytes = [0u8; 8];
            mem.read_exact(address, &mut bytes)?;
            Ok(f64::from_le_bytes(bytes))
        }
        fn read_optional_string(
            mem: &mut ProcessMemory,
            address: u64,
        ) -> Result<Option<String>, LiveError> {
            let ptr = mem.read_u64(address)?;
            if ptr == 0 {
                return Ok(None);
            }
            let value = read_runtime_string(mem, RuntimeStringAddress::new(ptr))?.string;
            Ok((!value.is_empty()).then_some(value))
        }
        fn decode_itemtype_behavior(
            mem: &mut ProcessMemory,
            object: u64,
        ) -> Result<Value, LiveError> {
            let path_type = read_u32_field(mem, object + 0xC8)?;
            let path_type_name = match path_type {
                0 => "None",
                1 => "BoomerangHoming",
                2 => "Linear",
                3 => "Rocket",
                4 => "RocketHoming",
                5 => "Crawl",
                _ => "Unknown",
            };
            let mut m = serde_json::Map::new();
            m.insert("path_type_code".into(), Value::from(path_type));
            m.insert("path_type".into(), Value::from(path_type_name));
            m.insert(
                "path_length".into(),
                Value::from(read_u32_field(mem, object + 0xCC)?),
            );
            m.insert(
                "trigger_timeout_ms".into(),
                Value::from(read_u32_field(mem, object + 0xBC)?),
            );
            m.insert(
                "duration_ms".into(),
                Value::from(read_u32_field(mem, object + 0xE4)?),
            );
            m.insert(
                "thrown_gravity".into(),
                Value::from(read_f64_field(mem, object + 0x210)?),
            );
            m.insert(
                "always_armed".into(),
                Value::from(read_bool(mem, object + 0xA4, "AlwaysArmed")?),
            );
            m.insert(
                "allow_repeated_collision".into(),
                Value::from(read_bool(mem, object + 0xA8, "AllowRepeatedCollision")?),
            );
            m.insert(
                "proximity_trigger".into(),
                Value::from(read_bool(mem, object + 0x44, "ProximityTrigger")?),
            );
            m.insert(
                "stick_to_walls".into(),
                Value::from(read_bool(mem, object + 0x30, "StickToWalls")?),
            );
            m.insert(
                "stick_to_players".into(),
                Value::from(read_bool(mem, object + 0x34, "StickToPlayers")?),
            );
            m.insert(
                "path_end_on_geometry".into(),
                Value::from(read_bool(mem, object + 0x48, "PathEndOnCollisionGeometry")?),
            );
            m.insert(
                "path_end_on_entity".into(),
                Value::from(read_bool(mem, object + 0x4C, "PathEndOnCollisionEntity")?),
            );
            m.insert(
                "collision_player_only".into(),
                Value::from(read_bool(mem, object + 0x58, "OnCollisionPlayerOnly")?),
            );
            m.insert(
                "force_no_hitstop".into(),
                Value::from(read_bool(mem, object + 0x70, "ForceNoHitstop")?),
            );
            m.insert(
                "force_no_geometry_collision".into(),
                Value::from(read_bool(mem, object + 0x74, "ForceNoGeometryCollision")?),
            );
            m.insert(
                "expire_on_geometry_collision".into(),
                Value::from(read_bool(mem, object + 0x80, "ExpireOnGeometryCollision")?),
            );
            m.insert(
                "on_triggered_power".into(),
                read_optional_string(mem, object + 0x128)?
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            m.insert(
                "on_hit_mode".into(),
                read_optional_string(mem, object + 0x130)?
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            m.insert(
                "on_explode_power".into(),
                read_optional_string(mem, object + 0x138)?
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            m.insert(
                "on_collision_power".into(),
                read_optional_string(mem, object + 0x148)?
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            m.insert(
                "on_caught_power".into(),
                read_optional_string(mem, object + 0x150)?
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            Ok(Value::Object(m))
        }
        let attach = attach_runtime(&args.fingerprint_path)?;
        let catalog: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.class_catalog_path)?)?;
        let classes = catalog
            .get("classes")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("runtime class catalog has no classes array".into()))?;
        let matches = classes
            .iter()
            .filter(|class| {
                class.pointer("/qname/qualified").and_then(Value::as_str) == Some("ItemType")
                    && class.get("status").and_then(Value::as_str) == Some("validated")
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(LiveError::Other(format!(
                "expected exactly one validated ItemType class, got {}",
                matches.len()
            )));
        }
        let class = matches[0];
        let traits_address = class
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("ItemType Traits address missing".into()))?;
        let instance_size = class
            .get("instance_size")
            .and_then(Value::as_u64)
            .ok_or_else(|| LiveError::Other("ItemType instance_size missing".into()))?
            as u32;
        if instance_size != ITEM_TYPE_SIZE {
            return Err(LiveError::Other(format!(
                "ItemType size drift: expected 0x{ITEM_TYPE_SIZE:X}, got 0x{instance_size:X}"
            )));
        }

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let scan_limit = (args.max_scan_mib.saturating_mul(1 << 20)).min(MAX_INSTANCE_SCAN_BYTES);
        if scan_limit < (8 << 20) {
            return Err(LiveError::Other(
                "--max-scan-mib must provide at least 8 MiB".into(),
            ));
        }
        let target = InstanceTarget {
            semantic_name: "ItemType".into(),
            runtime_qname: "ItemType".into(),
            traits_address,
            instance_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, ITEM_SCAN_BUDGET);
        let scan = discover_instances(&mut mem, &air, &[target], scan_limit)?;
        let vtables = scan
            .vtables
            .iter()
            .filter(|v| v.runtime_qname == "ItemType")
            .collect::<Vec<_>>();
        if vtables.len() != 1 {
            return Err(LiveError::Other(format!(
                "expected one authenticated ItemType VTable, got {}",
                vtables.len()
            )));
        }
        let expected_vtable = parse_hex64(&vtables[0].vtable_address)
            .ok_or_else(|| LiveError::Other("ItemType VTable address invalid".into()))?;

        let mut by_id = BTreeMap::<u32, (String, bool)>::new();
        let mut behavior_by_id = BTreeMap::<u32, Value>::new();
        let mut names = BTreeSet::<String>::new();
        let mut validated = 0usize;
        let mut rejected = 0usize;
        for item in scan
            .instances
            .iter()
            .filter(|item| item.runtime_qname == "ItemType")
        {
            let object = parse_hex64(&item.object_address)
                .ok_or_else(|| LiveError::Other("ItemType object address invalid".into()))?;
            let (_, valid) = validate_current_scriptobject_instance(
                &mut mem,
                &air,
                object,
                expected_vtable,
                traits_address,
                instance_size,
            );
            if !valid {
                rejected += 1;
                continue;
            }
            validated += 1;
            let item_id = read_u32_field(&mut mem, object + ITEM_ID_OFFSET)?;
            if item_id == 0 || item_id > 4095 {
                return Err(LiveError::Other(format!(
                    "validated ItemType {} has implausible ItemID {item_id}",
                    hex64(object)
                )));
            }
            let weapon_raw = read_u32_field(&mut mem, object + ITEM_IS_WEAPON_OFFSET)?;
            if weapon_raw > 1 {
                return Err(LiveError::Other(format!(
                    "ItemType {item_id} has invalid weapon Boolean {weapon_raw}"
                )));
            }
            let name_ptr = mem.read_u64(object + ITEM_NAME_STRING_OFFSET)?;
            if name_ptr == 0 {
                return Err(LiveError::Other(format!(
                    "ItemType {item_id} has null name String"
                )));
            }
            let name = read_runtime_string(&mut mem, RuntimeStringAddress::new(name_ptr))?.string;
            if name.is_empty() {
                return Err(LiveError::Other(format!(
                    "ItemType {item_id} has empty name"
                )));
            }
            let behavior = decode_itemtype_behavior(&mut mem, object)?;
            behavior_by_id.insert(item_id, behavior);
            if let Some(existing) = by_id.insert(item_id, (name.clone(), weapon_raw != 0)) {
                if existing != (name.clone(), weapon_raw != 0) {
                    return Err(LiveError::Other(format!(
                        "ItemID {item_id} has conflicting ItemType identities"
                    )));
                }
            }
            if !names.insert(name.clone()) {
                let other = by_id
                    .iter()
                    .find_map(|(id, (n, _))| (n == &name && *id != item_id).then_some(*id));
                if let Some(other_id) = other {
                    return Err(LiveError::Other(format!(
                        "ItemType name '{name}' maps to multiple IDs {other_id} and {item_id}"
                    )));
                }
            }
        }

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let records = by_id.into_iter().map(|(item_id, (name, is_weapon))| {
            let behavior = behavior_by_id.remove(&item_id).unwrap_or(Value::Null);
            json!({"item_id": item_id, "name": name, "is_weapon": is_weapon, "behavior": behavior})
        }).collect::<Vec<_>>();
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7c_itemtype_identity_catalog",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {"air_sha256": attach.air_sha256},
            "source": {
                "runtime_class_catalog": args.class_catalog_path,
                "item_type_instance_size": "0x280",
                "item_id_offset": "0xD8",
                "item_name_string_offset": "0x168",
                "item_is_weapon_offset": "0x24"
            },
            "scan": {
                "stage1_bytes_scanned": scan.stage1_bytes_scanned,
                "stage2_bytes_scanned": scan.stage2_bytes_scanned,
                "stage1_truncated": scan.stage1_truncated,
                "stage2_truncated": scan.stage2_truncated,
                "stage2_region_count": scan.stage2_region_count
            },
            "counts": {
                "discovered_itemtype_instances": scan.instances.iter().filter(|item| item.runtime_qname == "ItemType").count(),
                "validated_itemtype_instances": validated,
                "rejected_itemtype_instances": rejected,
                "identity_records": records.len(),
                "weapon_records": records.iter().filter(|record| record["is_weapon"].as_bool() == Some(true)).count(),
                "nonweapon_records": records.iter().filter(|record| record["is_weapon"].as_bool() == Some(false)).count()
            },
            "records": records,
            "bytes_read": mem.bytes_read()
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-item-identities: discovered={} validated={} records={} weapons={} nonweapons={} stage2_truncated={} bytes_read={} -> {}",
            doc["counts"]["discovered_itemtype_instances"].as_u64().unwrap_or(0),
            validated,
            doc["counts"]["identity_records"].as_u64().unwrap_or(0),
            doc["counts"]["weapon_records"].as_u64().unwrap_or(0),
            doc["counts"]["nonweapon_records"].as_u64().unwrap_or(0),
            scan.stage2_truncated,
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_dump_power_identities(args: DumpPowerIdentitiesArgs) -> Result<(), LiveError> {
        use crate::live::runtime::address::RuntimeStringAddress;
        use crate::live::runtime::instances::validate_current_scriptobject_instance;
        use crate::live::runtime::probe::ModuleBounds;
        use crate::live::runtime::strings::read_runtime_string;
        use std::collections::{BTreeMap, BTreeSet};

        const POWER_ID_OFFSET: u64 = 0x2C;
        const POWER_NAME_STRING_OFFSET: u64 = 0x340;
        const POWER_TYPE_SIZE: u32 = 0x5B8;
        const IDENTITY_BUDGET: u64 = 128 << 20;

        let attach = attach_runtime(&args.fingerprint_path)?;
        let source: Value = serde_json::from_str(&std::fs::read_to_string(&args.instances_path)?)?;
        let source_air = source
            .get("air_sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("instance scan missing air_sha256".into()))?;
        if !source_air.eq_ignore_ascii_case(&attach.air_sha256) {
            return Err(LiveError::StaleSnapshot {
                reason: "instance-scan AIR hash differs from current attachment".into(),
            });
        }
        let instances = source
            .pointer("/scan/instances")
            .and_then(Value::as_array)
            .ok_or_else(|| LiveError::Other("instance scan has no scan.instances array".into()))?;

        let power_vtables = source
            .pointer("/scan/vtables")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|v| v.get("runtime_qname").and_then(Value::as_str) == Some("PowerType"))
            .collect::<Vec<_>>();
        if power_vtables.len() != 1 {
            return Err(LiveError::Other(format!(
                "expected exactly one authenticated PowerType VTable, got {}",
                power_vtables.len()
            )));
        }
        let expected_vtable = power_vtables[0]
            .get("vtable_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("PowerType VTable address missing".into()))?;
        let expected_traits = power_vtables[0]
            .get("traits_address")
            .and_then(Value::as_str)
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::Other("PowerType Traits address missing".into()))?;

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let air = ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let mut mem = ProcessMemory::new(&attach._handle, IDENTITY_BUDGET);
        let mut by_id = BTreeMap::<u32, String>::new();
        let mut names = BTreeSet::<String>::new();
        let mut validated_instances = 0usize;
        let mut rejected_instances = 0usize;
        let mut empty_names = 0usize;

        for item in instances
            .iter()
            .filter(|item| item.get("runtime_qname").and_then(Value::as_str) == Some("PowerType"))
        {
            let object = item
                .get("object_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| {
                    LiveError::Other("PowerType instance missing object_address".into())
                })?;
            let source_traits = item
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64);
            let source_vtable = item
                .get("vtable_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64);
            let source_size = item.get("instance_size").and_then(Value::as_u64);
            if source_traits != Some(expected_traits)
                || source_vtable != Some(expected_vtable)
                || source_size != Some(u64::from(POWER_TYPE_SIZE))
            {
                rejected_instances += 1;
                continue;
            }
            let (_, valid) = validate_current_scriptobject_instance(
                &mut mem,
                &air,
                object,
                expected_vtable,
                expected_traits,
                POWER_TYPE_SIZE,
            );
            if !valid {
                rejected_instances += 1;
                continue;
            }
            validated_instances += 1;
            let mut power_id_bytes = [0u8; 4];
            mem.read_exact(object + POWER_ID_OFFSET, &mut power_id_bytes)?;
            let power_id = u32::from_le_bytes(power_id_bytes);
            if power_id == 0 {
                return Err(LiveError::Other(format!(
                    "validated PowerType {} has zero PowerID",
                    hex64(object)
                )));
            }
            let name_ptr = mem.read_u64(object + POWER_NAME_STRING_OFFSET)?;
            if name_ptr == 0 {
                empty_names += 1;
                continue;
            }
            let name = read_runtime_string(&mut mem, RuntimeStringAddress::new(name_ptr))?.string;
            if name.is_empty() {
                empty_names += 1;
                continue;
            }
            if let Some(existing) = by_id.insert(power_id, name.clone()) {
                if existing != name {
                    return Err(LiveError::Other(format!(
                        "PowerID {power_id} maps to conflicting names '{existing}' and '{name}'"
                    )));
                }
            }
            if !names.insert(name.clone()) {
                let other = by_id
                    .iter()
                    .find_map(|(id, n)| (n == &name && *id != power_id).then_some(*id));
                if let Some(other_id) = other {
                    return Err(LiveError::Other(format!(
                        "Power name '{name}' maps to multiple IDs {other_id} and {power_id}"
                    )));
                }
            }
        }

        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;

        let records = by_id
            .into_iter()
            .map(|(power_id, name)| json!({"power_id": power_id, "name": name}))
            .collect::<Vec<_>>();
        let doc = json!({
            "schema_version": "1",
            "kind": "phase7a_power_identity_catalog",
            "status": "pass",
            "read_only": true,
            "epoch_local_addresses_included": false,
            "build": {
                "air_sha256": attach.air_sha256,
                "source_fingerprint": args.fingerprint_path,
            },
            "source": {
                "authenticated_instance_scan": args.instances_path,
                "power_id_offset": "0x2C",
                "power_name_string_offset": "0x340",
                "power_type_instance_size": "0x5B8"
            },
            "counts": {
                "source_power_instances": instances.iter().filter(|item| item.get("runtime_qname").and_then(Value::as_str) == Some("PowerType")).count(),
                "validated_power_instances": validated_instances,
                "rejected_power_instances": rejected_instances,
                "identified_power_records": records.len(),
                "empty_or_null_names": empty_names,
            },
            "records": records,
            "bytes_read": mem.bytes_read(),
        });
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live dump-power-identities: source={} validated={} identified={} rejected={} empty_names={} bytes_read={} -> {}",
            doc["counts"]["source_power_instances"].as_u64().unwrap_or(0),
            validated_instances,
            doc["counts"]["identified_power_records"].as_u64().unwrap_or(0),
            rejected_instances,
            empty_names,
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }
    pub fn cmd_probe_gameplay_snapshot(args: ProbeGameplaySnapshotArgs) -> Result<(), LiveError> {
        use crate::live::runtime::combat_fields::{CombatTypePin, CombatTypePins};
        use crate::live::runtime::entity_layout::entity_layout_for_abc_sha256;
        use crate::live::runtime::gameplay_snapshot::{
            capture_gameplay_snapshot, ExactRoot, GameplayRoots,
        };
        use crate::live::runtime::instances::{discover_vtables_for_targets, InstanceTarget};
        use crate::live::runtime::status_fields::{StatusTypePin, StatusTypePins};
        use std::time::Duration;

        fn combat_pin_from_catalog(
            catalog: &Value,
            qname: &str,
            expected_size: u32,
        ) -> Result<CombatTypePin, LiveError> {
            let class = catalog
                .get("classes")
                .and_then(Value::as_array)
                .and_then(|classes| {
                    classes.iter().find(|class| {
                        class["qname"]["qualified"].as_str() == Some(qname)
                            && class.get("status").and_then(Value::as_str) == Some("validated")
                            && class.get("instance_size").and_then(Value::as_u64)
                                == Some(expected_size as u64)
                    })
                })
                .ok_or_else(|| {
                    LiveError::Other(format!(
                        "validated class {qname} missing from --class-catalog"
                    ))
                })?;
            let size = class
                .get("instance_size")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| {
                    LiveError::Other(format!("class {qname} has invalid instance_size"))
                })?;
            if size != expected_size {
                return Err(LiveError::Other(format!(
                    "class {qname} instance_size mismatch: catalog=0x{size:X} expected=0x{expected_size:X}"
                )));
            }
            let traits_address = class
                .get("traits_address")
                .and_then(Value::as_str)
                .and_then(parse_hex64)
                .ok_or_else(|| {
                    LiveError::Other(format!("class {qname} has invalid traits_address"))
                })?;
            Ok(CombatTypePin {
                qname: qname.into(),
                traits_address,
                instance_size: size,
            })
        }

        fn status_pin_from_catalog(
            catalog: &Value,
            qname: &str,
            expected_size: u32,
        ) -> Result<StatusTypePin, LiveError> {
            let pin = combat_pin_from_catalog(catalog, qname, expected_size)?;
            Ok(StatusTypePin {
                qname: pin.qname,
                traits_address: pin.traits_address,
                instance_size: pin.instance_size,
            })
        }

        if args.repeat == 0 || args.repeat > MAX_GAMEPLAY_SNAPSHOT_REPEAT {
            return Err(LiveError::Other(format!(
                "--repeat must be between 1 and {MAX_GAMEPLAY_SNAPSHOT_REPEAT}"
            )));
        }
        if args.delay_ms > MAX_DELAY_MS {
            return Err(LiveError::Other(format!(
                "--delay-ms must be <= {MAX_DELAY_MS}"
            )));
        }

        let attach = attach_runtime(&args.fingerprint_path)?;
        let source: Value = serde_json::from_str(&std::fs::read_to_string(&args.roots_path)?)?;
        let bridge: Value = serde_json::from_str(&std::fs::read_to_string(&args.bridge_path)?)?;
        let gameplay_abc_sha256 = bridge
            .get("abc_sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("semantic bridge is missing abc_sha256".into()))?;
        let entity_layout = entity_layout_for_abc_sha256(gameplay_abc_sha256).ok_or_else(|| {
            LiveError::Other(format!(
                "no exact Entity layout profile for gameplay ABC sha256 {gameplay_abc_sha256}"
            ))
        })?;
        let power_object_qname = match entity_layout.profile_name {
            "legacy_ee6e68" => "_-P17",
            "scrambled_ada232" => "_-g4O",
            // Build 25942757: identified structurally by the ActivePower slot
            // fingerprint (facing_left 0x28, fire_complete 0x50, frames
            // 0x74/0x7C/0xA0, cast index 0xB4) and confirmed by instance_size
            // 0x178, which is the size this pin validates against.
            "build_25942757" => "_-l4X",
            // Build 8771a971: PowerHandler `_-t2E` +0xE8 is typed `_-O4h` (0x178);
            // every ActivePower field the pins read kept its 25942757 offset.
            "build_8771a971" => "_-O4h",
            other => {
                return Err(LiveError::Other(format!(
                    "no exact combat PowerObject QName for Entity layout profile {other}"
                )))
            }
        };
        // The PowerHandler class is authored as the legacy `_-F5q` in the pin code;
        // this build renamed it. Its instance size (0x150) is unchanged, so only
        // the name needs substituting.
        let power_handler_qname = match entity_layout.profile_name {
            "legacy_ee6e68" => "_-F5q",
            "scrambled_ada232" => "_-F5q",
            "build_25942757" => "_-F5N",
            "build_8771a971" => "_-t2E",
            other => {
                return Err(LiveError::Other(format!(
                    "no exact PowerHandler QName for Entity layout profile {other}"
                )))
            }
        };
        // Per-build class names for the remaining pins (authored as legacy names).
        let (held_item_local, game_settings_local, keyboard_local) =
            match entity_layout.profile_name {
                "legacy_ee6e68" | "scrambled_ada232" => ("_-s2m", "_-71N", "_-t3B"),
                "build_25942757" => ("_-64Z", "_-I3W", "_-h5a"),
                // Keyboard is `_-x3N` (InputController +0x70; its +0x58/+0x70 backrefs
                // are typed `_-02v`/GameType). `_-x1x` shares the 0x78 size but is unrelated.
                "build_8771a971" => ("_-U6E", "_-r1M", "_-x3N"),
                other => {
                    return Err(LiveError::Other(format!(
                        "no exact item/settings/keyboard QNames for Entity layout profile {other}"
                    )))
                }
            };
        let _ = &keyboard_local;
        let class_catalog: Option<Value> = args
            .class_catalog_path
            .as_ref()
            .map(|path| -> Result<Value, LiveError> {
                Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
            })
            .transpose()?;
        let combat_pins = if let Some(catalog) = class_catalog.as_ref() {
            if catalog
                .get("gated")
                .and_then(Value::as_bool)
                .unwrap_or(true)
            {
                return Err(LiveError::Other(
                    "--class-catalog is gated or missing an explicit ungated status".into(),
                ));
            }
            Some(CombatTypePins {
                handler: combat_pin_from_catalog(catalog, power_handler_qname, 0x150)?,
                power: combat_pin_from_catalog(catalog, power_object_qname, 0x178)?,
                power_type: combat_pin_from_catalog(catalog, "PowerType", 0x5B8)?,
                held_item: combat_pin_from_catalog(catalog, held_item_local, 0x68)?,
                item_type: combat_pin_from_catalog(catalog, "ItemType", 0x280)?,
            })
        } else {
            None
        };
        let status_pins = if let Some(catalog) = class_catalog.as_ref() {
            Some(StatusTypePins {
                game_stats: status_pin_from_catalog(
                    catalog,
                    "GameStats",
                    if entity_layout.profile_name == "build_8771a971" {
                        0x120
                    } else {
                        0x130
                    },
                )?,
                game_settings: status_pin_from_catalog(catalog, game_settings_local, 0x68)?,
                scoring_type: status_pin_from_catalog(catalog, "ScoringType", 0x178)?,
            })
        } else {
            None
        };

        let source_pid = source["process_epoch"]["pid"].as_u64().map(|v| v as u32);
        let source_start = source["process_epoch"]["start_time"].as_str();
        if source_pid != Some(attach.pid) || source_start != Some(attach.fp_start.as_str()) {
            return Err(LiveError::StaleSnapshot {
                reason: format!(
                    "saved roots epoch does not match current fingerprint: source pid/start={source_pid:?}/{source_start:?}, current={}/{}",
                    attach.pid, attach.fp_start
                ),
            });
        }
        if source.get("air_sha256").and_then(Value::as_str) != Some(attach.air_sha256.as_str()) {
            return Err(LiveError::StaleSnapshot {
                reason: "saved roots AIR SHA-256 does not match current fingerprint".into(),
            });
        }

        let gameplay_abc_sha256 = bridge
            .get("abc_sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| LiveError::Other("semantic bridge is missing abc_sha256".into()))?;
        let entity_layout = entity_layout_for_abc_sha256(gameplay_abc_sha256).ok_or_else(|| {
            LiveError::Other(format!(
                "no exact Entity layout profile for gameplay ABC sha256 {gameplay_abc_sha256}"
            ))
        })?;

        let (entity_traits, entity_size) = confirmed_bridge_target(&bridge, "Entity")?;
        let (game_traits, game_size) = confirmed_bridge_target(&bridge, "GameType")?;
        let (camera_traits, camera_size) = confirmed_bridge_target(&bridge, "CameraController")?;
        let (game_object, game_vtable) =
            unique_saved_instance_root(&source, "GameType", game_traits, game_size)?;
        let (camera_object, camera_vtable) =
            unique_saved_instance_root(&source, "CameraController", camera_traits, camera_size)?;
        let saved_entity_vtable = unique_saved_vtable(&source, "Entity", entity_traits)?;

        let air = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let (entity_vtable, entity_vtable_source, vtable_refresh_bytes_read) =
            if args.skip_vtable_refresh {
                (
                    saved_entity_vtable,
                    "saved_current_epoch_vtable_skip_refresh",
                    0,
                )
            } else {
                let mut refresh_mem =
                    ProcessMemory::new(&attach._handle, GAMEPLAY_VTABLE_REFRESH_BUDGET);
                let refresh_targets = [InstanceTarget {
                    semantic_name: "Entity".into(),
                    runtime_qname: bridge["mappings"]
                        .as_array()
                        .and_then(|mappings| {
                            mappings.iter().find(|m| {
                                m.get("semantic_name").and_then(Value::as_str) == Some("Entity")
                            })
                        })
                        .and_then(|m| m.get("runtime_qname"))
                        .and_then(Value::as_str)
                        .unwrap_or("build_scoped_entity")
                        .to_string(),
                    traits_address: entity_traits,
                    instance_size: entity_size,
                }];
                let refreshed_vtables = discover_vtables_for_targets(
                    &mut refresh_mem,
                    &air,
                    &refresh_targets,
                    crate::live::runtime::instances::MAX_VTABLE_SCAN_BYTES,
                )?;
                let refreshed_entity_vtable = refreshed_vtables
                    .iter()
                    .find(|v| v.semantic_name == "Entity")
                    .and_then(|v| parse_hex64(&v.vtable_address));
                let entity_vtable = refreshed_entity_vtable.unwrap_or(saved_entity_vtable);
                let source = if refreshed_entity_vtable.is_some() {
                    "refreshed_from_current_traits"
                } else {
                    "saved_epoch_vtable"
                };
                (entity_vtable, source, refresh_mem.bytes_read())
            };

        let roots = GameplayRoots {
            game: ExactRoot {
                object_address: game_object,
                vtable_address: game_vtable,
                traits_address: game_traits,
                instance_size: game_size,
            },
            camera: ExactRoot {
                object_address: camera_object,
                vtable_address: camera_vtable,
                traits_address: camera_traits,
                instance_size: camera_size,
            },
            entity_vtable_address: entity_vtable,
            entity_traits_address: entity_traits,
            entity_instance_size: entity_size,
            entity_layout,
            combat_pins,
            status_pins,
        };
        let mut mem = ProcessMemory::new(&attach._handle, GAMEPLAY_SNAPSHOT_BUDGET);
        let mut samples = Vec::new();
        let mut reached_active = false;

        for index in 0..args.repeat {
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            let snapshot = capture_gameplay_snapshot(&mut mem, &air, &roots);
            if snapshot.game.status != "validated"
                || snapshot.camera.status != "validated"
                || !snapshot.camera_game_link.passed
                || !snapshot.entity_vtable_binding.passed
            {
                return Err(LiveError::StaleSnapshot {
                    reason: format!(
                        "reused Phase 3D roots failed live re-authentication at sample {index}"
                    ),
                });
            }
            reached_active = snapshot.local_controlled_entity.is_some();
            samples.push(json!({
                "sample_index": index,
                "captured_at_utc": format_utc(now_unix()),
                "snapshot": snapshot,
            }));
            if reached_active && !args.continue_after_active {
                break;
            }
            if index + 1 < args.repeat && args.delay_ms != 0 {
                std::thread::sleep(Duration::from_millis(args.delay_ms));
            }
        }

        let final_sample = samples.last().cloned().unwrap_or(Value::Null);
        let bytes_read = mem.bytes_read();
        let (
            movement_velocity_x_provenance,
            movement_velocity_y_provenance,
            movement_facing_provenance,
            movement_airborne_provenance,
            movement_air_jump_provenance,
            movement_dodge_active_provenance,
            movement_dodge_direction_provenance,
            movement_dodge_type_provenance,
            status_state_id_provenance,
            status_stunned_provenance,
            status_game_stats_provenance,
        ) = match entity_layout.profile_name {
            "legacy_ee6e68" => (
                "_-A5D@0x58 -> _-N3m Number register".to_string(),
                "_-K1l@0x6C -> _-N3m Number register".to_string(),
                "_-f5j@0x30 via _-V3F/_-j13/_-H3w".to_string(),
                "_-M1@0x248 via _-kN/_-X1n/_-H3w".to_string(),
                "_-p5P@0x2A8 XOR _-c1@0x8C; max=2".to_string(),
                "_-J2N@0x184 via _-327/_-a48/_-H3w".to_string(),
                "_-n2v@0x27C".to_string(),
                "_-d4O@0x270".to_string(),
                "_-y25@0x260".to_string(),
                "_-75s@0x154 via _-II/_-h2n/_-H3w".to_string(),
                "_-DN@0x448:GameStats".to_string(),
            ),
            // Build 25942757 shares the generic (layout-driven) provenance wording:
            // these strings are documentation of where each offset came from, not
            // inputs to any computation.
            "scrambled_ada232" | "build_25942757" | "build_8771a971" => (
                format!(
                    "build_scoped@0x{:X} -> position-store Number register",
                    entity_layout.velocity_x_register
                ),
                format!(
                    "build_scoped@0x{:X} -> position-store Number register",
                    entity_layout.velocity_y_register
                ),
                format!(
                    "build_scoped randomized bool @0x{:X}",
                    entity_layout.facing_left_encoded
                ),
                format!(
                    "build_scoped randomized bool @0x{:X}",
                    entity_layout.airborne_encoded
                ),
                format!(
                    "encoded@0x{:X} XOR key@0x{:X}; max=2",
                    entity_layout.air_jumps_encoded, entity_layout.air_jump_xor_key
                ),
                format!(
                    "build_scoped randomized bool @0x{:X}",
                    entity_layout.dodge_active_encoded
                ),
                format!("build_scoped@0x{:X}", entity_layout.dodge_direction_mask),
                format!("build_scoped@0x{:X}", entity_layout.dodge_type_id),
                format!("build_scoped@0x{:X}", entity_layout.state_id),
                format!(
                    "build_scoped randomized bool @0x{:X}",
                    entity_layout.stunned_encoded
                ),
                format!("build_scoped@0x{:X}:GameStats", entity_layout.game_stats),
            ),
            other => {
                return Err(LiveError::Other(format!(
                    "no exact static provenance vocabulary for Entity layout profile {other}"
                )))
            }
        };
        let doc = json!({
            "schema_version": "1",
            "air_sha256": attach.air_sha256,
            "process_epoch": {"pid": attach.pid, "start_time": attach.fp_start},
            "source_roots": args.roots_path.display().to_string(),
            "source_bridge": args.bridge_path.display().to_string(),
            "source_class_catalog": args.class_catalog_path.as_ref().map(|path| path.display().to_string()),
            "gameplay_abc_sha256": gameplay_abc_sha256,
            "entity_layout_profile": {
                "name": entity_layout.profile_name,
                "gameplay_abc_sha256": entity_layout.gameplay_abc_sha256,
            },
            "root_addresses": {
                "game": hex64(game_object),
                "camera": hex64(camera_object),
                "entity_vtable": hex64(entity_vtable),
            },
            "entity_vtable_resolution": {
                "source": entity_vtable_source,
                "saved": hex64(saved_entity_vtable),
                "resolved": hex64(entity_vtable),
                "refresh_bytes_read": vtable_refresh_bytes_read,
            },
            "static_semantic_provenance": {
                "game_state_flags": {
                    "runtime_field": "build_scoped_game_state_flags",
                    "offset": format!("0x{:X}", entity_layout.game_layout().state_flags),
                    "declared_type": "uint",
                    "note": "raw exact-build state bitfield; value 0x8 is repeatedly assigned by reset/exit/front-end transition paths"
                },
                "entity_roster": {
                    "runtime_field": "build_scoped_game_entity_roster",
                    "offset": format!("0x{:X}", entity_layout.roster_offset),
                    "declared_type": "Vector.<Entity>",
                    "evidence": "iterated as the main Entity collection; insertion uses push(param1); reset sets length=0"
                },
                "controlled_entity": {
                    "runtime_field": "build_scoped_controlled_entity",
                    "offset": format!("0x{:X}", entity_layout.local_entity_offset),
                    "declared_type": "Entity",
                    "assignment_site": "GameType::_-i1z(Entity, _-IS)",
                    "control_record": "_-IS{mType,mControllerID}",
                    "promotion_rule": format!("exact Entity identity + GameType backref + membership in validated 0x{:X} roster", entity_layout.roster_offset)
                },
                "entity_identity": {
                    "entity_id_field": "build_scoped_entity_id",
                    "entity_id_offset": format!("0x{:X}", entity_layout.entity_id),
                    "team_id_field": "build_scoped_team_id",
                    "team_id_offset": format!("0x{:X}", entity_layout.team_id),
                    "evidence": "build-scoped source alignment plus exact live roster validation; offsets are selected by gameplay ABC SHA-256"
                },
                "entity_damage": {
                    "runtime_field": "build_scoped_damage",
                    "offset": format!("0x{:X}", entity_layout.damage),
                    "declared_type": "Number",
                    "evidence": "initialized to zero, incremented by damage input, bounded, consumed by damage-dependent presentation/scoring, direct getter"
                },
                "entity_position": {
                    "store_field": "build_scoped_position_store",
                    "store_offset": format!("0x{:X}", entity_layout.position_store),
                    "x_register_field": "build_scoped_position_x_register",
                    "x_register_offset": format!("0x{:X}", entity_layout.position_x_register),
                    "y_register_field": "build_scoped_position_y_register",
                    "y_register_offset": format!("0x{:X}", entity_layout.position_y_register),
                    "store_runtime_class": "build_scoped_number_store",
                    "vector_field": "number_vector",
                    "vector_offset": "0x20",
                    "evidence": "current code accesses coordinates through N3m.R63(J13/e2n); live backing Vector.<Number> length 32 validated by native vptr and smash cookie"
                },
                "camera_view": {
                    "tracked_bounds": "_-kI@0x40",
                    "shake_offset": "_-E5g@0x48",
                    "target_bounds": "_-V3x@0x50",
                    "current_bounds": "_-m3k@0x68",
                    "level_bounds": "_-4A@0x78",
                    "screen_width": "_-X3j@0x98",
                    "screen_height": "_-K2A@0xA8",
                    "evidence": "current CameraController code constructs entity framing bounds, clamps target to level bounds, copies current bounds to world transform, and records screen dimensions"
                },
                "combat_state": {
                    "entity_handler": format!("build_scoped_power_handler@0x{:X}:_-F5q", entity_layout.power_handler),
                    "held_item": "_-F5q._-83h@0xD0:_-s2m",
                    "held_item_type": "_-s2m._-w5D@0x48:ItemType",
                    "item_id": match entity_layout.profile_name {
                        "build_8771a971" => "ItemType._-92Q@0xDC",
                        "build_25942757" => "ItemType._-32f@0xDC",
                        _ => "ItemType._-L65@0xD8",
                    },
                    "item_weapon_flag": "ItemType._-M6V@0x24",
                    "active_power": "_-F5q._-x1u@0xE8:_-P17",
                    "power_type": "_-P17._-uM@0xE8:PowerType",
                    "power_id": "PowerType._-j4@0x2C",
                    "evidence": "current exact ABC parses ItemID into _-L65 and PowerID into _-j4; every non-null live subobject is gated by exact current Traits* identity from the validated class catalog"
                },
                "movement_state": {
                    "velocity_x_register": movement_velocity_x_provenance,
                    "velocity_y_register": movement_velocity_y_provenance,
                    "facing": movement_facing_provenance,
                    "airborne": movement_airborne_provenance,
                    "air_jump_counter": movement_air_jump_provenance,
                    "dodge_active": movement_dodge_active_provenance,
                    "dodge_direction": movement_dodge_direction_provenance,
                    "dodge_type": movement_dodge_type_provenance,
                    "evidence": "exact gameplay-ABC source alignment plus live randomized-boolean, register, vector-vptr, length, and smash-cookie validation"
                },
                "entity_status": {
                    "state_id": status_state_id_provenance,
                    "stunned": status_stunned_provenance,
                    "game_stats": status_game_stats_provenance,
                    "deaths": "GameStats._-U1G@0x8C",
                    "game_settings": match entity_layout.profile_name {
                        "build_8771a971" => "GameType._-r1g@0x558:_-r1M",
                        "build_25942757" => "GameType._-d3Y@0x558:_-I3W",
                        _ => "GameType._-I1j@0x540:_-71N",
                    },
                    "starting_lives": match entity_layout.profile_name {
                        "build_8771a971" => "_-r1M._-U4N@0x28",
                        "build_25942757" => "_-I3W._-81d@0x28",
                        _ => "_-71N._-H50@0x28",
                    },
                    "evidence": "current ABC explicitly diagnoses _-y25 as entity state; combat/training telemetry exports Entity._-II() as Stunned/TargetStunned; GameStats._-U1G is incremented on death and serialized as Deaths; current game code computes livesRemaining as StartingLives - Deaths"
                }
            },
            "requested_repeat": args.repeat,
            "delay_ms": args.delay_ms,
            "continue_after_active": args.continue_after_active,
            "samples": samples,
            "final_sample": final_sample,
            "reached_active_local_controlled_entity": reached_active,
            "bytes_read": bytes_read,
        });
        validate_json_schema(&doc, Path::new("schemas/gameplay_snapshot.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live probe-gameplay-snapshot: samples={} active_local={} bytes_read={} game={} camera={} -> {}",
            doc["samples"].as_array().map(|v| v.len()).unwrap_or(0),
            reached_active,
            bytes_read,
            hex64(game_object),
            hex64(camera_object),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_compare_runtime_static(args: CompareStaticArgs) -> Result<(), LiveError> {
        let runtime: Value = serde_json::from_str(&std::fs::read_to_string(&args.runtime_path)?)?;
        if runtime
            .get("gated")
            .and_then(|g| g.as_bool())
            .unwrap_or(true)
        {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_CLASS_CATALOG_UNAVAILABLE,
                reason: "runtime class catalog is gated or absent".into(),
            });
        }
        let static_dump: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.static_path)?)?;
        let mut static_classes: std::collections::BTreeMap<String, u32> = Default::default();
        if let Some(classes) = static_dump.get("classes").and_then(|c| c.as_object()) {
            for (name, entry) in classes {
                let slots = entry
                    .get("slots")
                    .and_then(|s| s.as_array())
                    .map(|a| a.len() as u32)
                    .unwrap_or(0);
                static_classes.insert(name.clone(), slots);
            }
        }
        let runtime_qnames: Vec<String> = runtime
            .get("classes")
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|c| c["qname"]["local_name"].as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let doc = crate::live::runtime::output::static_class_comparison_doc(
            &runtime_qnames,
            &static_classes,
            "1",
        );
        validate_json_schema(
            &doc,
            Path::new("schemas/runtime_static_class_comparison.schema.json"),
        )?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live compare-runtime-static: runtime_classes={} static_classes={} qname_matches={} -> {}",
            runtime_qnames.len(),
            static_classes.len(),
            runtime_qnames.iter().filter(|n| static_classes.contains_key(*n)).count(),
            args.out.display()
        );
        Ok(())
    }
}

#[cfg(windows)]
pub use windows_impl::{
    cmd_capture_animation_transition, cmd_compare_runtime_static, cmd_dump_animation_catalog,
    cmd_dump_animation_corpus, cmd_dump_animation_state, cmd_dump_item_identities,
    cmd_dump_live_items, cmd_dump_pool_abc, cmd_dump_power_animation_links,
    cmd_dump_power_identities, cmd_dump_world_objects, cmd_fingerprint, cmd_inspect_avm_runtime,
    cmd_probe_gameplay_snapshot, cmd_probe_instances, cmd_probe_live_pools, cmd_probe_named_traits,
    cmd_repin_runtime, cmd_validate_air_anchors, cmd_walk_runtime_classes,
};

#[cfg(not(windows))]
pub fn cmd_fingerprint(_args: FingerprintArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_validate_air_anchors(_args: ValidateArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_repin_runtime(_args: RepinArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_inspect_avm_runtime(_args: InspectArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_probe_named_traits(_args: ProbeNamedTraitsArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_probe_live_pools(_args: ProbeLivePoolsArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_dump_pool_abc(_args: DumpPoolAbcArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_walk_runtime_classes(_args: WalkClassesArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_probe_instances(_args: ProbeInstancesArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_probe_gameplay_snapshot(_args: ProbeGameplaySnapshotArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_compare_runtime_static(_args: CompareStaticArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_dump_power_identities(_args: DumpPowerIdentitiesArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_dump_item_identities(_args: DumpItemIdentitiesArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_dump_world_objects(_args: DumpWorldObjectsArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_dump_live_items(_args: DumpLiveItemsArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_capture_animation_transition(
    _args: CaptureAnimationTransitionArgs,
) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}
#[cfg(not(windows))]
pub fn cmd_dump_power_animation_links(_args: DumpPowerAnimationLinksArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}
#[cfg(not(windows))]
pub fn cmd_dump_animation_corpus(_args: DumpAnimationCorpusArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}
#[cfg(not(windows))]
pub fn cmd_dump_animation_catalog(_args: DumpAnimationCatalogArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}
#[cfg(not(windows))]
pub fn cmd_dump_animation_state(_args: DumpAnimationStateArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}
