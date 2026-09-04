# Phase 3B — Read-Only Windows Live Backend

Status: **implemented and exercised against the running Brawlhalla process**
Scope: process identity, module enumeration, AIR runtime anchor probing. No game-object reads.

## 1. Architecture

The live implementation is **separate from `src/live_design/`** (the Phase 3A pure
model/test layer, which is unchanged). Real process code lives in:

```text
src/live/
├── mod.rs               module root, re-exports
├── error.rs             LiveError: Win/PartialRead/BudgetExceeded/Timeout/
│                        StaleSnapshot/StrictRefusedUnknownBuild/AmbiguousCandidates/
│                        NoCandidates/UnsupportedArchitecture/AirModuleNotFound/...
├── handle.rs            RAII ProcessHandle (OpenProcess + exactly-once CloseHandle)
├── process.rs           pure discovery/ranking: is_brawlhalla_name, select_candidate,
│                        effective_machine, normalize_arch (unit-tested, cross-platform)
├── modules.rs           pure module matching: is_air_module, find_module,
│                        path_basename, AIR_MODULE_NAME (unit-tested)
├── memory.rs            LiveMemory trait; FakeLiveMemory (tests); ProcessMemory
│                        (ReadProcessMemory + VirtualQueryEx + budget)
├── pe.rs                MZ/PE signature + machine/timestamp/SizeOfImage parsing,
│                        sha256_file, file_size (pure, unit-tested)
├── fingerprint.rs       FingerprintDoc/ModulesDoc JSON models + compare_pe
├── anchor_profile.rs    known AIR hash profile, strict/candidate policy, assess()
├── anchor_validation.rs slot/vtable validation, routes A/B/C, sampling, stability,
│                        aggregate_stability, capture_sample, AnchorGraphBuilder tests
├── output.rs            hex64 (fixed 16-digit format), format_utc, write_json
└── cmds.rs              cmd_fingerprint / cmd_validate_air_anchors (Windows impl
                         gated by #[cfg(windows)]; non-Windows returns PlatformUnsupported)
```

Responsibilities are separated per the Phase 3B spec (process discovery, RAII
handles, module discovery, read-only memory, region querying, PE/file identity,
fingerprint construction, anchor-profile policy, anchor probing, relationship
validation, JSON output).

## 2. Read-only boundary

Requested process rights:

```text
PROCESS_QUERY_LIMITED_INFORMATION  (0x1000)  — discovery, identity, architecture
PROCESS_VM_READ                    (0x0010)  — anchor-validation mode only
```

`ACCESS_FINGERPRINT` = `PROCESS_QUERY_LIMITED_INFORMATION`.
`ACCESS_ANCHOR_VALIDATION` = `PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ`.

The handle wrapper records the requested access mask; the recorded mask for the
live run was `0x1010`. Only the following APIs are used (safety scan in
`evidence/phase3b/safety/scan.txt`):

```text
OpenProcess, ReadProcessMemory, VirtualQueryEx, CreateToolhelp32Snapshot,
Process32First/Next, Module32First/Next, QueryFullProcessImageName,
GetProcessTimes, IsWow64Process2, CloseHandle
```

Zero hits for `WriteProcessMemory`, `VirtualAllocEx`, `VirtualFreeEx`,
`VirtualProtectEx` (mutation), `CreateRemoteThread`, `NtCreateThreadEx`,
`SetWindowsHookEx`, `DebugActiveProcess`, `QueueUserAPC`, `SuspendThread`,
`SetThreadContext`, `DuplicateHandle`, `SendInput`, injection/hooking/evasion.

If ordinary read-only access fails the command reports `AccessDenied`/`ProcessNotFound`
and exits; no stealth escalation is attempted.

## 3. RAII process handle (`handle.rs`)

- Non-null handle validation.
- `CloseHandle` exactly once via `Drop`.
- Not `Clone` (ownership is exclusive).
- PID + requested access recorded; Windows error code preserved via `LiveError::Win`.
- Pure tests for error formatting.

## 4. Memory backend (`memory.rs`)

`LiveMemory` contract:

- `read_exact`: exact requested span or `LiveError::PartialRead` (partial reads are
  **rejected**, never zero-filled silently). `GetLastError` preserved. Checked
  `u64 → usize` conversions; address wrap rejected; zero-length reads well-defined.
  Single-read cap `MAX_SINGLE_READ = 1 MiB`.
- Command budget: fingerprint `1 MiB`, anchor validation `4 MiB`; exceeding the
  budget fails structurally (`LiveError::BudgetExceeded`).
- `region_at` via `VirtualQueryEx` → `classify_region`: state (commit/reserve/free),
  protection string, readable/writable/executable/guard. A page is not readable
  merely because it exists: `MEM_FREE`, `PAGE_NOACCESS`, `PAGE_GUARD` are not readable.
- `is_readable_span`, `is_executable_address` used by anchor validation.
- `FakeLiveMemory` is the deterministic test backend (mirrors Phase 3A fake-memory
  philosophy); `ShortReadMemory` mock proves partial reads surface as errors.

## 5. Executable-region validation

- `is_in_module(address, module)` (modules.rs)
- `is_readable_span(address, len)` (memory.rs)
- `is_executable_address(address)` — committed + any Windows execute variant
  (`PAGE_EXECUTE*`) + not guard. Writable data pages are never treated as executable.

## 6. Exit-code contract (main.rs mapping)

```text
 2 ambiguous candidates        10 no candidates
11 unsupported architecture    12 Adobe AIR.dll not found
19 stale snapshot (epoch/AIR/fingerprint mismatch)
20 strict unknown-build refusal (strict mode, no known AIR profile)
21 read budget exceeded        22 timeout / other structured failure
```

Non-Windows builds return `PlatformUnsupported`.

## 7. Build hygiene

- `#[cfg(windows)]` gates real process code; the crate compiles with normal Rust
  semantics elsewhere.
- windows-sys 0.59 target dependency with only the required features:
  `Win32_Foundation`, `Win32_System_Threading`, `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_Diagnostics_Debug`, `Win32_System_Memory`, `Win32_System_SystemInformation`.
- `cargo fmt --all -- --check`, `cargo check --all-targets`,
  `cargo test --all-targets`, `cargo clippy --all-targets -- -D warnings` all pass
  with zero warnings (evidence: `evidence/phase3b/build/`).
