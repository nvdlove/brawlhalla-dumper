# Phase 3B Work Log

All timestamps UTC. Working directory: `D:\projects\bh\brawlhalla-dumper`.
Full command stdout/stderr/exit/timestamps archived under `evidence/phase3b/live_runs/<run>/`.

## Baseline audit (before edits)

| UTC | Command | Exit | Interpretation |
|-----|---------|------|----------------|
| pre-edit | `git status --short` / `git log --oneline -10` | 0 | Clean tree at `79121bd` (Phase 3A completion) |
| pre-edit | `cargo test --all-targets` | 0 | 195 tests green |
| pre-edit | `cargo clippy --all-targets -- -D warnings` | 0 | Zero warnings |

## Implementation

Built `src/live/` (error, handle, process, modules, memory, pe, fingerprint,
anchor_profile, anchor_validation, output, cmds, mod) + CLI wiring + 5 schemas +
examples + schema tests. Discovered and fixed during development:

- windows-sys 0.59 uses plain type aliases for `PROCESS_ACCESS_RIGHTS`,
  `PAGE_PROTECTION_FLAGS`, `MEMORY_STATE`, `CREATE_TOOLHELP_SNAPSHOT_FLAGS`,
  `IMAGE_FILE_MACHINE`, `PROCESS_NAME_FORMAT`, and `GetLastError()` returns
  plain `u32` (no `.0`).
- `IsWow64Process2` returns `IMAGE_FILE_MACHINE_UNKNOWN` (0) for native x64
  processes → `effective_machine()` falls back to the native machine.
- PE `SizeOfImage` lives at optional-header offset 0x38 (file offset
  `e_lfanew + 0x50`), not 0x68 — corrected; cross-checked against Toolhelp
  `modBaseSize` (both `20910080`, match).
- Route A with a null expected object must be `unknown`, not `fail`.

## Strict build matrix (pre-live)

| UTC | Command | Exit | Notes |
|-----|---------|------|-------|
| 2026-08-07 ~02:00 | `cargo fmt --all -- --check` | 0 | clean |
| 2026-08-07 ~02:00 | `cargo check --all-targets` | 0 | clean |
| 2026-08-07 ~02:00 | `cargo test --all-targets` | 0 | 257 (207 unit + 50 schema) |
| 2026-08-07 ~02:00 | `cargo clippy --all-targets -- -D warnings` | 0 | zero warnings |

Evidence: `evidence/phase3b/build/`.

## Safety scan

`evidence/phase3b/safety/scan.txt` — forbidden mutation/stealth API hits: **0**.
Allowed API set present exactly: OpenProcess, ReadProcessMemory, VirtualQueryEx,
CreateToolhelp32Snapshot, Process32First/Next, Module32First/Next,
QueryFullProcessImageName, GetProcessTimes, IsWow64Process2, CloseHandle.

## Live run 1 — fingerprint

| UTC | Command | Exit |
|-----|---------|------|
| 02:29:04 → 02:29:07 | `cargo run -- live fingerprint --out output/live/runtime_fingerprint.json --modules-out output/live/modules.json` | 0 |

Selected PID 17208 (`Brawlhalla.exe`), x86_64, AIR `0x7FFD3AF70000`
size 20910080, AIR SHA-256 `714be535…66E4` → **exact_known_build** (matches the
donor-pinned 2026-05-11 hash). Read budget 4096/1048576 bytes.

## Live run 2 — strict anchor validation

| UTC | Command | Exit |
|-----|---------|------|
| 02:29:07 → 02:29:19 | `cargo run -- live validate-air-anchors --fingerprint output/live/runtime_fingerprint.json --out output/live/anchor_validation_strict.json` | 0 |

Strict mode proceeded because the exact known AIR hash matched. 5/5 samples,
routes `[a=false b=true c=true]`, profile `exact_known_build`, 880/4194304 bytes.

## Live run 3 — historical-candidate probe

| UTC | Command | Exit |
|-----|---------|------|
| 02:29:19 → 02:29:34 | `cargo run -- live validate-air-anchors --fingerprint output/live/runtime_fingerprint.json --probe-historical-candidates --repeat 5 --delay-ms 100 --out output/live/anchor_validation.json` | 0 |

5/5 samples captured, zero read failures, routes stable `[a=false b=true c=true]`,
`historical_candidates_promoted=false`, profile `exact_known_build`,
`independent_routes_passed=2`.

## Evidence repair (read-budget serialization)

`read_budget` added to the fingerprint output (schema + examples updated);
all three live commands re-run against the corrected fingerprint so
`fingerprint_sha256` references stay coherent (evidence updated in place).
Post-patch: `cargo test --all-targets` 257 green, strict Clippy clean.

## Run manifest

`output/live/phase3b_run_manifest.json` built from evidence (hashes of all live
outputs, per-command exit codes/timestamps/byte budgets, PID + start time, HEAD
`79121bdf` with the uncommitted Phase 3B tree noted in warnings). SHA-256
`e64e30d08db5ef40d80286ca6008de6d3eca8e4816f8d1fd7e9f9126dc0d2b4e`.

## Post-live build matrix

Re-run after all evidence/output generation (see final report): `cargo test
--all-targets` 257 green; `cargo clippy --all-targets -- -D warnings` clean.

## Interpretation summary

- Process/AIR fingerprint stable across the whole session (epoch PID+start time
  unchanged, AIR hash unchanged on every sample).
- Two independent AIR relationship routes validated and stable ⇒
  `READY_FOR_PHASE_3C_RUNTIME_DISCOVERY`.
- Route A failed and `ABC_ENV_OFFSET` reads null — repinning items for Phase 3C.

## Clean committed rerun (Phase 3C Gate A, 2026-08-07)

Phase 3C Gate A required the live evidence to be reproduced from a **committed,
clean source tree** after correcting two defects:

1. **PE `Machine` parsing** — `src/live/pe.rs` read 4 bytes as `u32`
   (`e_lfanew+4..+8`), folding `NumberOfSections` into the machine value
   (impossible values like `0x68664`/`0x88664`). Fixed to a 16-bit `Machine`
   with a separate 16-bit `NumberOfSections`; regression test proves the old
   read cannot pass. Clean live result: `process.pe_machine = 34404 (0x8664)`,
   `air.pe_machine = 34404 (0x8664)`.
2. **ARM64 pointer width** — `Arch::Arm64` was modeled as 32-bit; fixed to 64
   with a regression test. The live target remains x86_64.

Source commit `379ecfb` (`live_source_commit`); evidence tree committed at
`ee80388`. The three live commands were re-run from the clean tree; per-run
`git_status.txt` entries are exclusively the regenerated live outputs and the
evidence dirs (source scope `src/tests/schemas/Cargo` clean — see
`git_status_source_scope.txt` in each run folder).

| UTC | Command | Exit |
|-----|---------|------|
| 03:11:22 | `live fingerprint` | 0 |
| ~03:11:24 | `live validate-air-anchors` (strict) | 0 |
| ~03:11:26 | `live validate-air-anchors` (probe, repeat 5) | 0 |

Clean rerun reproduced: AIR SHA-256 `714be535…66E4` (exact_known_build),
routes `[a=false b=true c=true]`, 5/5 samples, 2 independent routes stable.
Test count at this point: **262** (208 unit + 54 schema).
