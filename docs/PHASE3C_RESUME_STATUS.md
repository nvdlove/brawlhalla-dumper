# Phase 3C — Resume Status Checklist

Reconstructed on resume from actual source/evidence (not from file existence).

Statuses: `COMPLETE`, `PARTIAL`, `NOT STARTED`, `BLOCKED`.

Governing prompts:

- `BRAWLHALLA_DUMPER_PHASE3C_RUNTIME_DISCOVERY_MASTER_PROMPT.md` (authoritative)
- `BRAWLHALLA_DUMPER_PHASE3C_RESUME_PROMPT.md`

---

## Checklist

| Item | Status | Evidence |
|---|---|---|
| Phase 3B PE Machine repair | COMPLETE | `src/live/pe.rs` parses `Machine` (u16 @ PE+0x04) and `NumberOfSections` (u16 @ PE+0x06); regression tests assert `0x8664` with nonzero sections. Committed `379ecfb`. |
| ARM64 pointer-width repair | COMPLETE | `src/live/process.rs`: `Arm64 => 64`; regression test `Arch::Arm64.pointer_width() == 64`. Committed `379ecfb`. |
| clean committed Phase 3B live rerun | COMPLETE | `output/live/phase3b_run_manifest.json` records `live_source_commit = 379ecfbe…` with a clean tree; AIR SHA-256 `714be535…`; Routes B and C stable 5/5, Route A failed (T+0x20 != P). Committed `68e3ca1`. |
| scoped structure-anchor subset | COMPLETE | `output/runtime_structure_anchor_subset.json` (192 anchors, 25 scopes; 156 usable nonzero, 35 pin_required); generator `tools/phase3c_anchor_subset.py`. |
| structure pin-sufficiency budget | COMPLETE | `output/runtime_structure_budget.json` (14 structures; `class_walk_feasible = true`; blockers `abcenv`, `traitsbindings`, `scriptobject`); generator `tools/build_phase3c_subset_budget.py`. |
| Route-A T→P repin | PARTIAL | Engine complete + fake tests (`src/live/runtime/repin.rs`: unique→strong_candidate, ambiguous, unresolved, unstable). Live repin not yet run. |
| PoolObject validation | PARTIAL | Engine complete + fake tests (`pool.rs`: routes agree/disagree, hashtable bounds). Live validation not yet run. |
| AbcEnv discovery | PARTIAL | Engine reports `unresolved` honestly when `P+0xAD8` reads null (metadata.rs); no scoped `abcenv` anchors exist (`insufficient` in budget). Live run pending. |
| Domain / DomainEnv discovery | PARTIAL | Relationship chain S→SwfPlayer(+0xF0)→DomainEnv(+0x50)→Domain(+0xD0/+0xD8) implemented + fake tests. Live run pending. |
| runtime string layout | PARTIAL | Bounded string reader complete (`strings.rs`, pinned LENGTH/DATA/FLAGS/EXTERNAL anchors) + UTF-8/UTF-16/external-chunk tests. Live validation pending. |
| namespace / multiname resolution | PARTIAL | `names.rs` multiname→string, namespace URI, NamespaceSet iteration (bounded) + tests. Live resolution pending. |
| Traits / TraitsBindings | PARTIAL | Traits reader (`traits.rs` qname/kind/slot-count/super/closure) + tests. `traitsbindings` scope is `insufficient` in the budget — slot metadata must stay unresolved. |
| ClassClosure / VTable metadata | PARTIAL | ClassClosure→Traits link (0x8) + vtable capture implemented (`traits.rs`); vtable entry-executability semantics used by the new `scriptplayer_vtable` step. Live pending. |
| ScriptPlayer vtable-table correction | PARTIAL | Corrected semantics implemented as a discovery step (`scriptplayer_vtable`: table readable + in-module + entries executable) + 2 fake tests. Phase 3B docs not yet reconciled; live evidence pending. |
| runtime class catalog | PARTIAL | Gated walker (`class_catalog.rs`) over namedTraits hashtable + fake tests resolving Object/Entity/GameType. Live walk pending. |
| Object runtime metadata proof | NOT STARTED | Requires live class walk. |
| Entity runtime metadata proof | NOT STARTED | Requires live class walk. |
| GameType runtime metadata proof | NOT STARTED | Requires live class walk. |
| runtime/static comparison | PARTIAL | `cmd_compare_runtime_static` implemented (metadata-only qname comparison). Live inputs pending. |
| schemas | COMPLETE | 7 new schemas in `schemas/` (anchor subset, budget, repin profile, metadata discovery, class catalog, static comparison, phase3c manifest) + positive/negative schema tests. |
| fake-memory tests | COMPLETE | Runtime layer fully fake-memory testable; 314 tests green (incl. malformed/ambiguous/stale cases: canonicality, invalid UTF-16, hostile counts, oversize hashtable, route disagreement, budget-style caps). |
| live evidence | NOT STARTED | `evidence/phase3c/preflight/*` exists (Gate A); `anchor_subset`, `repin`, `runtime_metadata`, `class_walk`, `static_comparison`, `build`, `schemas`, `safety` folders pending. |
| read budgets | COMPLETE | REPIN 8 MiB / INSPECT 16 MiB / WALK 32 MiB (`cmds.rs`), MAX_SINGLE_READ 1 MiB, scan cap 0x1000, string/class/bucket caps in the runtime layer. |
| safety scan | NOT STARTED | To run at evidence stage (zero forbidden API hits in `src/`). |
| strict build matrix | COMPLETE | `fmt --check`, `check --all-targets`, `test --all-targets` (314), `clippy --all-targets -D warnings` — all exit 0. |
| manifest | NOT STARTED | `output/live/phase3c_run_manifest.json` pending (post live run). |
| docs | PARTIAL | Phase 3C docs pending (preflight corrections + anchor audit docs exist from Gate A; repin/discovery/class-walk/comparison/work-log/verdict pending). |
| commits | PARTIAL | Gate A commits `379ecfb` (preflight fixes) + `68e3ca1` (clean rerun) exist. Runtime-discovery source commit pending before live runs. |

---

## Interrupted-work boundary

Files already existing when resumed (uncommitted, from the interrupted agent):

- `src/cli.rs`, `src/live/cmds.rs`, `src/live/error.rs`, `src/live/mod.rs`, `src/main.rs` (Phase 3C CLI wiring, exit codes 23–33)
- `src/live/runtime/` (12 modules: address, anchors, class_catalog, metadata, names, output, pool, probe, repin, strings, traits, mod)
- `tools/phase3c_anchor_subset.py`, `tools/build_phase3c_subset_budget.py`, `tools/phase3c_anchor_detail.py`, `tools/phase3c_traits_hashtable.py`, `tools/phase3c_wire_commands.py`
- `output/runtime_structure_anchor_subset.json`, `output/runtime_structure_budget.json`

Repairs performed on resume (all in place, build matrix green):

1. Registered `runtime::output` in `mod.rs` (4 `E0433`s).
2. Fixed `is_readable_span(usize)`/`add_rx(u64)` mismatches.
3. Fixed `E0499` borrow in the `--filter` block of `cmd_walk_runtime_classes`.
4. Removed dead code / wired typed addresses (`RuntimeAddress` into probe, `RuntimeStringAddress` into string reader; `ModuleRva` reserved).
5. Moved fake-memory test addresses into the canonical 48-bit user range (`0x0000_9000…` → `0x0000_7000…`; the originals exceeded `0x7FFF_FFFF_FFFF` and were never testable — the module had never compiled).
6. Corrected inherited fixture bugs (invalid-UTF-16 bytes; hashtable size/bucket fixture).
7. Wired the documented Phase 3C exit codes into the commands (repin ambiguous 24, pool 25, abcenv 26, domain 27, string layout 28, traits layout 29, class-not-found 31, stale graph 33).
8. Added the `scriptplayer_vtable` discovery step (Phase 3C §24 correction).
9. Added 7 schemas + schema tests; full build matrix green (314 tests).

## Next actions (per master prompt ordering)

1. Commit runtime source + schemas → record `live_source_commit`.
2. Verify clean tree, then live `repin-runtime` → `inspect-avm-runtime` → gated `walk-runtime-classes` → `compare-runtime-static`.
3. Evidence tree, safety scan, `phase3c_run_manifest.json`, Phase 3C docs, verdict.
