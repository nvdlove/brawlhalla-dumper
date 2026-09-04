# Phase 2.2A Truth-Repair Work Log

## Baseline (before repair)

- Repository clean at `bed1ca0` with a claimed `READY_FOR_PHASE_2_2B_ABC`.
- Direct inspection of committed outputs disproved the claim (defects below).

## Confirmed defects → repairs

1. **Stable-reference parser dropped a record.**
   The `0x490` line used one separator space and failed the two-space regex.
   → Parser now accepts one-or-more separators, preserves labels with `/`,
   spaces, parentheses, and hyphens, and reports malformed lines instead of
   silently dropping them. All 4 records parse; tests
   `stable_parses_all_four_records`, `stable_semantic_matching`,
   `stable_no_silent_record_loss`.

2. **Stable-reference matching claimed offset-only semantic matches.**
   `0x4C0 → inputHandler` and `0x3E8 → loadouts` were labelled `static_match`.
   → Matching now requires name/type evidence, separate concepts
   (`offset_match`, `name_match`, `type_match`, `semantic_alias_match`,
   `verified_static_match`). Results are now honest:
   `0x5D8 static_match`, `0x4C0 static_mismatch`, `0x490 semantic_alias_candidate`,
   `0x3E8 static_mismatch`.

3. **Docs and JSON disagreed.**
   → Both are now produced from the same typed result model; the verdict and
   `output/reference_comparison.json` agree exactly.

4. **False "282/282 ordered" historical claim.**
   The earlier unordered `(kind, offset)` match conflated pool shape with
   declaration order. → The comparison now separates
   `pool_counts_match`, `instance_size_match`, `memory_layout_shape`
   (282/282, sorted by kind then offset) from `declaration_order`
   (99/282, source/trait order), plus 7 semantic anchors and an explicit
   `identity_assessment: strong_candidate`.

5. **Player discovery selected wrong semantic fields.**
   `bounceThresholdX` was labelled damage; `_SafeStr_18377:GameActor` was
   labelled the Game pointer. → Exact-name resolution with type checks now
   selects `damage @ 0x5D8`, `Game @ 0x518`, `playerID @ 0x170`,
   `entityID @ 0x25C`, `teamIndex @ 0x1B0`, `posX @ 0x23C`, `posY @ 0x238`.
   Regression tests: `bounce_threshold_not_damage`,
   `gameactor_not_selected_as_game`, `emits_both_player_id_and_entity_id`.

6. **Message matching was global instead of section/class scoped.**
   → Section-to-class mapping added; ENTITY matches against `Entity` only.
   Tests: `message_class_scoped_matching`, `message_stale_team_offset`,
   `message_pointer_chain_no_duplicates`.

7. **Pointer-typed fields miscategorized.**
   → Field-table rows are `object_field_offset`; only explicit
   `+0x…` chain steps are `pointer_chain_step`.

8. **Comparison used a small fixture, not the real file.**
   The real `message.txt` does not exist; the real separator-format
   `minioffsets.txt` is used and recorded with absolute path + hash in the
   run manifest. 44 records / 7 sections / 5 chains.

9. **Interface parse-failure warnings and absolute host paths.**
   → Interfaces are excluded cleanly (7 excluded, one informational warning).
   Canonical warnings and paths are relative `/`; zero drive prefixes.
   Negative schema test `negative_inventory_rejects_drive_prefix_path`.

10. **Incomplete run manifest.**
    → Manifest now records git commit, all generation commands, five inputs
    with hashes (directories get a deterministic path-manifest hash), four
    outputs with hashes, tool version, UTC timestamp, working directory.

11. **Inconsistent test matrix / verdict counts.**
    → `docs/TEST_MIGRATION_MATRIX.md` rewritten: 36 rows, row statuses sum
    to 36, verdict reports the actual `cargo test` count (67).

12. **Permissive schemas.**
    → All five schemas validate nested structures, enums, hex patterns,
    nonnegative ranges, and required fields; nine negative tests prove
    malformed nested records are rejected.

13. **`verify-static` does not verify AS3 against ABC.**
    → Not repaired in this pass (out of scope). Documented as a Phase 2.2B
    blocker in the verdict.

## Build matrix

| Command | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo check --all-targets` | 0 |
| `cargo test --all-targets` | 0 (67 passed) |
| `cargo clippy --all-targets -- -D warnings` | 0 |

## Determinism

The four canonical outputs (`inventory.json`, `as3_dump.json`,
`player_discovery.json`, `reference_comparison.json`) are byte-identical
across two independent runs (full 64-char SHA-256 in
`evidence/phase2_2a_truth_repair/determinism/`).

## Evidence

- `evidence/phase2_2a_truth_repair/build/` — command logs with exit codes
- `evidence/phase2_2a_truth_repair/determinism/run1`, `run2` + SHA256SUMS
- `evidence/phase2_2a_truth_repair/schema_validation/` — schema test results
- `evidence/phase2_2a_truth_repair/baseline/` — pre-repair state snapshot

## Safety

Static analysis only. No `ReadProcessMemory`, `WriteProcessMemory`, process
attachment, module enumeration, hooks, injection, automation, networking,
licensing, anti-debugging, HWID, or evasion code was added. A safety grep of
`src/` is stored under the evidence tree.
