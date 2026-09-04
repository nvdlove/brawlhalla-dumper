//! Structured errors for the Phase 3B live backend.
//!
//! Every error carries a documented process exit code so the CLI can fail
//! structurally (e.g. `exit 19` for a stale snapshot) instead of guessing.

use std::fmt;

/// Exit code when multiple Brawlhalla candidates cannot be safely distinguished.
pub const EXIT_AMBIGUOUS: i32 = 2;
/// Exit code when no Brawlhalla candidate is found.
pub const EXIT_NO_CANDIDATES: i32 = 10;
/// Exit code when the target architecture is unsupported (not x86_64).
pub const EXIT_UNSUPPORTED_ARCH: i32 = 11;
/// Exit code when `Adobe AIR.dll` is not loaded by the target process.
pub const EXIT_NO_AIR_MODULE: i32 = 12;
/// Exit code when the running process no longer matches the supplied fingerprint.
pub const EXIT_STALE_SNAPSHOT: i32 = 19;
/// Exit code when strict mode refuses an unknown build.
pub const EXIT_STRICT_REFUSED: i32 = 20;
/// Exit code when the command-level read budget is exceeded.
pub const EXIT_BUDGET_EXCEEDED: i32 = 21;
/// Exit code when the command-level time budget is exceeded.
pub const EXIT_TIMEOUT: i32 = 22;
/// Generic failure exit code.
pub const EXIT_GENERIC: i32 = 1;
/// Phase 3C: runtime structure anchors insufficient for a traversal.
pub const EXIT_RUNTIME_ANCHORS_INSUFFICIENT: i32 = 23;
/// Phase 3C: repin result is ambiguous (no unique stable match).
pub const EXIT_REPIN_AMBIGUOUS: i32 = 24;
/// Phase 3C: active PoolObject could not be validated.
pub const EXIT_POOL_UNRESOLVED: i32 = 25;
/// Phase 3C: AbcEnv could not be located.
pub const EXIT_ABCENV_UNRESOLVED: i32 = 26;
/// Phase 3C: Domain/DomainEnv could not be validated.
pub const EXIT_DOMAIN_UNRESOLVED: i32 = 27;
/// Phase 3C: runtime string layout is unresolved.
pub const EXIT_STRING_LAYOUT_UNRESOLVED: i32 = 28;
/// Phase 3C: Traits layout is unresolved.
pub const EXIT_TRAITS_LAYOUT_UNRESOLVED: i32 = 29;
/// Phase 3C: class catalog could not be produced.
pub const EXIT_CLASS_CATALOG_UNAVAILABLE: i32 = 30;
/// Phase 3C: requested class not found in the catalog.
pub const EXIT_CLASS_NOT_FOUND: i32 = 31;
/// Phase 3C: resource limit exceeded.
///
/// Reserved for the walkers that emit structured `ResourceLimit` errors; the
/// current Phase 3C walkers enforce caps silently (buckets/classes/strings are
/// clamped, never exploded), so this code is not yet returned by a command.
#[allow(dead_code)]
pub const EXIT_RESOURCE_LIMIT: i32 = 32;
/// Phase 3C: runtime graph went stale mid-discovery (roots not recapturable).
pub const EXIT_STALE_RUNTIME_GRAPH: i32 = 33;
/// Phase 3C.1: the MultinameTraitsHashtable header layout could not be
/// validated for `PoolObject::namedTraits` (no accepted header candidate, or
/// the `occupied == size` invariant failed).
pub const EXIT_MNHT_LAYOUT_UNRESOLVED: i32 = 34;

#[derive(Debug)]
pub enum LiveError {
    /// The live backend is only implemented on Windows. Constructed by the
    /// non-Windows command stubs, which are not compiled on Windows.
    #[allow(dead_code)]
    PlatformUnsupported,
    /// `--pid` did not resolve to a live process.
    ProcessNotFound { pid: u32, detail: String },
    /// Automatic discovery found no Brawlhalla candidate.
    NoCandidates { detail: String },
    /// Automatic discovery found multiple candidates it cannot distinguish.
    AmbiguousCandidates { candidates: Vec<String> },
    /// The target process architecture is not x86_64.
    UnsupportedArchitecture {
        machine_raw: u32,
        normalized: String,
    },
    /// `Adobe AIR.dll` is not loaded by the target.
    AirModuleNotFound { pid: u32 },
    /// A Windows API call failed; the raw error code is preserved.
    Win { operation: &'static str, code: u32 },
    /// `ReadProcessMemory` returned fewer bytes than requested.
    PartialRead {
        address: u64,
        requested: usize,
        got: usize,
        last_error: u32,
    },
    /// The command-level target-memory read budget was exceeded.
    BudgetExceeded { limit_bytes: u64 },
    /// The command exceeded its wall-clock budget.
    Timeout { limit_secs: u64 },
    /// The running process epoch differs from the supplied fingerprint.
    StaleSnapshot { reason: String },
    /// Strict mode refuses because the AIR build is not exactly known.
    StrictRefusedUnknownBuild { air_sha256: String },
    /// The supplied fingerprint is invalid or mismatched.
    FingerprintMismatch { reason: String },
    /// Schema validation of an output failed.
    Schema { path: String, errors: Vec<String> },
    /// A structured Phase 3C runtime blocker with a distinct exit code.
    RuntimeBlocker { code: i32, reason: String },
    /// I/O failure.
    Io(std::io::Error),
    /// JSON serialization/parsing failure.
    Json(serde_json::Error),
    /// Any other message-bearing failure.
    Other(String),
}

impl LiveError {
    /// The process exit code to use when this error terminates the CLI.
    pub fn exit_code(&self) -> i32 {
        match self {
            LiveError::AmbiguousCandidates { .. } => EXIT_AMBIGUOUS,
            LiveError::NoCandidates { .. } => EXIT_NO_CANDIDATES,
            LiveError::UnsupportedArchitecture { .. } => EXIT_UNSUPPORTED_ARCH,
            LiveError::AirModuleNotFound { .. } => EXIT_NO_AIR_MODULE,
            LiveError::StaleSnapshot { .. } | LiveError::FingerprintMismatch { .. } => {
                EXIT_STALE_SNAPSHOT
            }
            LiveError::StrictRefusedUnknownBuild { .. } => EXIT_STRICT_REFUSED,
            LiveError::BudgetExceeded { .. } => EXIT_BUDGET_EXCEEDED,
            LiveError::Timeout { .. } => EXIT_TIMEOUT,
            LiveError::RuntimeBlocker { code, .. } => *code,
            _ => EXIT_GENERIC,
        }
    }
}

impl fmt::Display for LiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LiveError::PlatformUnsupported => {
                write!(f, "live backend requires Windows (unsupported platform)")
            }
            LiveError::ProcessNotFound { pid, detail } => {
                write!(f, "process {pid} not found: {detail}")
            }
            LiveError::NoCandidates { detail } => write!(f, "no Brawlhalla candidate: {detail}"),
            LiveError::AmbiguousCandidates { candidates } => write!(
                f,
                "multiple indistinguishable candidates: {}",
                candidates.join(", ")
            ),
            LiveError::UnsupportedArchitecture {
                machine_raw,
                normalized,
            } => write!(
                f,
                "unsupported architecture machine=0x{machine_raw:X} normalized={normalized} (only x86_64 is supported)"
            ),
            LiveError::AirModuleNotFound { pid } => {
                write!(f, "Adobe AIR.dll not loaded by pid {pid}")
            }
            LiveError::Win { operation, code } => {
                write!(f, "Windows API {operation} failed with error {code}")
            }
            LiveError::PartialRead {
                address,
                requested,
                got,
                last_error,
            } => write!(
                f,
                "partial ReadProcessMemory at 0x{address:x}: requested {requested} bytes, got {got} (last_error {last_error})"
            ),
            LiveError::BudgetExceeded { limit_bytes } => {
                write!(f, "target-memory read budget of {limit_bytes} bytes exceeded")
            }
            LiveError::Timeout { limit_secs } => {
                write!(f, "command exceeded the {limit_secs}s wall-clock budget")
            }
            LiveError::StaleSnapshot { reason } => {
                write!(f, "stale snapshot: {reason}")
            }
            LiveError::StrictRefusedUnknownBuild { air_sha256 } => write!(
                f,
                "strict mode refused: AIR sha256 {air_sha256} has no exact known-build profile"
            ),
            LiveError::FingerprintMismatch { reason } => {
                write!(f, "fingerprint mismatch: {reason}")
            }
            LiveError::Schema { path, errors } => {
                write!(f, "schema validation failed for {path}: {}", errors.join("; "))
            }
            LiveError::RuntimeBlocker { code, reason } => {
                write!(f, "runtime blocker (exit {code}): {reason}")
            }
            LiveError::Io(e) => write!(f, "io error: {e}"),
            LiveError::Json(e) => write!(f, "json error: {e}"),
            LiveError::Other(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for LiveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LiveError::Io(e) => Some(e),
            LiveError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LiveError {
    fn from(e: std::io::Error) -> Self {
        LiveError::Io(e)
    }
}

impl From<serde_json::Error> for LiveError {
    fn from(e: serde_json::Error) -> Self {
        LiveError::Json(e)
    }
}
