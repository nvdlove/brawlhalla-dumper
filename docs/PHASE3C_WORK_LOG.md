# Phase 3C — Work Log

## Context

Phase 3C runtime discovery resumed after the previous agent ran out of
credits mid-wiring (`src/live/runtime/` scaffolded but uncompilable, 7
compile errors). See `docs/PHASE3C_RESUME_STATUS.md` for the full checklist
reconstruction.

## Commits created

| commit | content |
|---|---|
| `379ecfb` (pre-resume) | Gate A: PE Machine u16 + ARM64=64 fixes |
| `68e3ca1` (pre-resume) | Gate A: clean live rerun, `live_source_commit` manifest |
| `badfb8e` | Phase 3C runtime discovery layer (12 modules), CLI wiring, exit codes 23–33, 7 schemas, tools, resume-status doc — build matrix green (314 tests) |
| `324fcdf` | live-run evidence capture runner |
| `a3706cd` | `compare-runtime-static` accepts `--static` per the Phase 3C CLI contract |
| `b0523c3` | `walk-runtime-classes` prints the gated summary (byte counts evidenced); manifest builder parses `bytes_read` |

## Resume repairs (in `badfb8e`)

1. Registered `runtime::output` in `mod.rs` (4× E0433).
2. Fixed `is_readable_span(usize)` / `add_rx(u64)` signature mismatches.
3. Fixed the `E0499` borrow in the `--filter` block.
4. Wired typed addresses: `RuntimeAddress` into `validate_object` /
   `bounded_scan_fields`, `RuntimeStringAddress` into `read_runtime_string`
   (module-RVA category reserved as documented).
5. Fixed inherited test fixtures that could never run (module had never
   compiled): non-canonical fake addresses `0x0000_9000_…` →
   `0x0000_7000_…`, invalid-UTF-16 fixture bytes, hashtable size/bucket
   fixtures.
6. Wired the documented exit codes 23–33 into the commands.
7. Added the `scriptplayer_vtable` discovery step (Phase 3C §24 correction).

## Live run (clean tree @ `b0523c3`)

All four commands ran from committed source with `git status --short` clean
in source scope (PID 17208, start `2026-08-07T01:06:49Z`, AIR
`714be535…`). Evidence: `evidence/phase3c/{repin,runtime_metadata,class_walk,
static_comparison}/` + manifest `output/live/phase3c_run_manifest.json`.

| command | exit | meaning | bytes read |
|---|---|---|---|
| repin-runtime | 24 | Route A ambiguous: 3 stable T→P fields (0x718/0xE98/0xFB0) | 21400 |
| inspect-avm-runtime | 26 | AbcEnv unresolved (P+0xAD8 null); pool + domain validated | 1128 |
| walk-runtime-classes | 25 | gated: namedTraits hashtable layout not validated | 936 |
| compare-runtime-static | 30 | refused: class catalog gated | 0 |

## Safety

`evidence/phase3c/safety/scan.txt`: zero hits for all 12 forbidden APIs in
`src/`. No process mutation — reads only.

## Build matrix (final)

`cargo fmt --all -- --check`, `cargo check --all-targets`,
`cargo test --all-targets` (246 bin + 72 integration incl. live-output
schema tests = **318**), `cargo clippy --all-targets -- -D warnings` — all
exit 0, zero warnings. Evidence in `evidence/phase3c/build/` and
`evidence/phase3c/schemas/`.
