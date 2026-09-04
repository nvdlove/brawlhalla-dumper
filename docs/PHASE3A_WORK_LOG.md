# Phase 3A Work Log

Working directory for every entry: `D:\projects\bh\brawlhalla-dumper`
(starting commit `ec12717`, clean tree).

## 2026-08-07 (UTC)

### T00 — Baseline audit
- `git status --short; git log --oneline -6` — exit 0.
- HEAD `ec12717`, tree clean. Evidence: `evidence/phase3a/baseline/`.

### T01 — Static preflight patches (FIXED8 + bounded CWS + interfaces)
- `python3 tools/patch_p3a_static.py` — exit 0.
- `python3 tools/generate_synthetic_swf.py` — exit 0 (fixtures + SHA256SUMS).
- Files changed: `src/static_analysis/swf/tags.rs`, `swf/container.rs`,
  `swf/mod.rs`, `abc/mod.rs`, `src/model.rs`, `src/static_analysis/analyzer.rs`,
  `abc/layout.rs`, `src/static_analysis/verify.rs` (rewritten with interface
  comparison), `tools/generate_synthetic_swf.py`, 3 schemas,
  `tests/schema_validation.rs`.
- Interpretation: FIXED8 = raw/256; CWS bounded by `.take(allowed+1)`;
  `ClassEntry.interfaces` now populated; `verify_class` compares interface sets.

### T02 — Live design module
- `src/live_design/{address,epoch,state,fingerprint,memory,validation,snapshot,mod}.rs`
  plus `src/live_design_check.rs` and CLI `live-design-check`.
- `python3 fix_p3a_*.py` (five fix passes) — exit 0 each.
- Interpretation: typed address categories with checked arithmetic; epoch /
  state machine / validation scoring / snapshot retry implemented pure;
  `FakeWorld` deterministic fake process; `live design-check` emits
  `output/phase3a_design_check.json`.

### T03 — Scoped anchor catalog
- `python3 tools/build_phase3a_anchors.py` — exit 0.
- Output: `output/runtime_anchor_catalog.json` (1289 anchors),
  `schemas/runtime_anchor_catalog.schema.json`.
- Interpretation: scope root `stratum::bot::dumper::tamarin_structs`; 51
  duplicate unqualified names now distinguishable; 374 PIN_REQUIRED blocked.

### T04 — Design artifacts
- `python3 tools/build_phase3a_design.py` — exit 0.
- Outputs: `phase3b_cli_contract.json`, `phase3b_validation_plan.json`,
  schemas (runtime_fingerprint / runtime_candidate / runtime_validation /
  readonly_snapshot / phase3b_cli_contract), 4 example instances.

### T05 — Schema validation tests
- `python3 fix_p3a_schematests.py; python3 fix_p3a_schematests2.py` — exit 0.
- `cargo test --test schema_validation` — 42 passed, 0 failed.
- Interpretation: 14 new Phase 3A schema tests (positive + negative) cover the
  catalog, contract, examples, and design-check report.

### T06 — Determinism (design outputs)
- Two identical regeneration runs into `evidence/phase3a/design_validation/
  run1` and `run2`; SHA-256 compared (see `design_validation/SHA256_*.txt`).
- Interpretation: canonical design outputs are byte-identical across runs.

### T07 — Strict build matrix
- `cargo fmt --all -- --check` — exit 0.
- `cargo check --all-targets` — exit 0, zero warnings.
- `cargo test --all-targets` — 195 passed (153 unit + 42 schema), exit 0.
- `cargo clippy --all-targets -- -D warnings` — exit 0, zero warnings.
- Evidence: `evidence/phase3a/static_preflight/`.

### T08 — Safety scan
- Grep over `src/ tests/ tools/` for `OpenProcess`, `ReadProcessMemory`,
  `WriteProcessMemory`, `VirtualQueryEx`, `CreateToolhelp32Snapshot`,
  `EnumProcessModules`, `CreateRemoteThread`, `VirtualAllocEx`,
  `SetWindowsHookEx`, `SendInput`, `DebugActiveProcess`, `NtCreateThreadEx`,
  `DuplicateHandle`, `WinHttp`, `WinInet`, `reqwest`, `socket`.
- Result: **0 implementation hits**. Evidence: `evidence/phase3a/safety/scan.txt`.

### T09 — Docs
- 16 documents created under `docs/` (architecture, fingerprint spec, address
  types, validation rules, state machine, AIR/Tamarin discovery, entity/roster,
  camera, stable refs, CLI spec, test plan, static preflight, anchor catalog,
  risk register, work log, verdict).
- Interpretation: `READY_FOR_PHASE_3B_LIVE_READ_IMPLEMENTATION`.

### T10 — Final commit
- `git add -A; git commit` — code + outputs, then the run manifest recording
  the final commit. Tree clean at the manifest commit.
