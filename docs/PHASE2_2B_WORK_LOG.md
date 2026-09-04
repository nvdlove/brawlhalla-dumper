# Phase 2.2B Work Log

All timestamps are UTC. Working directory: `D:\projects\bh\brawlhalla-dumper`.
Donor/reference inputs (`stratum-main`, `gamefiles`, `minioffsets.txt`) were
read-only. No live process access was implemented.

## Baseline

- Repo clean at `7924a9f` (Phase 2.2A final). Baseline evidence snapshotted to
  `evidence/phase2_2b/baseline/`.

## Implementation timeline

| Step | Work | Evidence |
|---|---|---|
| 1 | Synthetic fixture generator `tools/generate_synthetic_swf.py`; 5 valid + 8 malformed fixtures + SHA256SUMS | `tests/fixtures/` |
| 2 | `swf/` layer: typed `SwfError`, bit reader + RECT, container (FWS/CWS/ZWS policy), tag iteration, DoABC extraction (72/82) | unit tests |
| 3 | `abc/` layer: bounded `Reader` with strict U30, typed `AbcError`, pools, multinames (incl. TypeName), traits (all 7 kinds + metadata), parser (methods/metadata/instance/class/script/bodies), resolver, layout | unit tests |
| 4 | Replaced placeholder `swf_abc.rs`; wired `cmd_analyze_swf` → `output/abc_dump.json` | `src/static_analysis/mod.rs`, `src/main.rs` |
| 5 | Genuine `verify-static` (`verify.rs`): by-name field comparison, 9 status categories | negative tests |
| 6 | Bug fixes found by tests: spurious `class_count` byte in the fixture generator (desynced ABC stream), u64 overflow in RECT test packers, f64 test buffer, `declared_type_mismatch` precedence | git history |
| 7 | Malformed-corpus no-panic test (`catch_unwind` over all 8 malformed fixtures) | `swf/mod.rs` tests |
| 8 | Deferred donor test completed: `abc_layout::abc_pools_classify_any_and_class_refs_as_atoms` parses `synthetic_types.swf` through the new reader | unit test |
| 9 | Schemas `abc_dump.schema.json` + `static_verification.schema.json`; 17 negative schema tests | `tests/schema_validation.rs` |
| 10 | Canonical outputs generated: `abc_dump.json`, `synthetic_as3_dump.json`, `static_verification.json` | `output/` |
| 11 | Determinism: two full runs, all three outputs byte-identical | `evidence/phase2_2b/determinism/` |
| 12 | Strict build matrix: fmt/check/test/clippy all exit 0, zero warnings | `evidence/phase2_2b/build/` |
| 13 | Safety scan: 0 hits; real-input search: 1 non-game donor `.abc` found, not parsed | `evidence/phase2_2b/` |
| 14 | Docs: ARCHITECTURE, FORMAT_SCOPE, SYNTHETIC_FIXTURE, STATIC_VERIFICATION, VERDICT; matrix + README + pipeline + provenance updated | `docs/` |
| 15 | Aggregate run manifest; final commit; clean tree | `output/phase2_2b_run_manifest.json` |

## Notable defects found and fixed during the pass

1. The fixture generator wrote a spurious extra `class_count` byte between the
   instance and class-info sections, desynchronizing the whole ABC stream
   (symptom: `InvalidMethodIndex` deep inside the parse). Removed; fixture
   re-verified against the trace.
2. Both RECT test packers packed up to 65 bits into a `u64`, silently
   overflowing; rewritten bit-by-bit.
3. The `reads_scalars_bounded` f64 read reused an already-consumed buffer;
   given a dedicated 8-byte buffer.
4. `declared_type_mismatch` was masked by the cascade of pool-kind diffs it
   causes; made type mismatches take precedence over derived layout diffs.

## Final state

- Tests: 138 passing (111 unit/integration + 27 JSON Schema validation).
- Deterministic outputs: `abc_dump.json` `fd36b578…`, `synthetic_as3_dump.json`
  `bf1121fb…`, `static_verification.json` `bc4c1682…` (identical across runs).
- Synthetic `SyntheticEntity` verifies as `exact_match`.
- Commit: see `git log`; working tree clean.
