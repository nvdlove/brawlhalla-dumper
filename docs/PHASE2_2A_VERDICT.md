# Phase 2.2A Truth-Repair Verdict

Baseline commit (revoked): `bed1ca0` — its `READY_FOR_PHASE_2_2B_ABC` claim
was not supported by the committed evidence. This pass repairs that evidence.

## Answers to the required questions

1. **How many tests actually passed?** 67 under `cargo test --all-targets`
   (53 unit/integration + 14 JSON Schema validation). 0 failures.
2. **Did strict Clippy pass?** Yes. `cargo clippy --all-targets -- -D warnings`
   exits 0 with zero warnings. `cargo fmt --all -- --check` and
   `cargo check --all-targets` also exit 0.
3. **Were all four stable records parsed?** Yes. `references/stable.txt`
   yields exactly 4 records (`0x5D8`, `0x4C0`, `0x490`, `0x3E8`). No valid
   record is silently dropped (the one-space separator bug is fixed).
4. **Result for each stable offset?**
   - `0x5D8 Damage` → `static_match`, `Entity.damage`, high confidence.
   - `0x4C0 VisualBase` → `static_mismatch`, offset collides with
     `Entity.inputHandler`; no semantic identity claimed.
   - `0x490 CurrentFloorPtr/Platform` → `semantic_alias_candidate`,
     candidates `prevGroundPlatform` / `groundPlatform` (both `SegmentData`),
     medium confidence, explicitly noted as not an exact semantic match.
   - `0x3E8 HeroType/Legend` → `static_mismatch`, offset collides with
     `Entity.loadouts`; no semantic identity claimed.
5. **Which field is selected as damage?** `Entity.damage` (Number) @ `0x5D8`.
   `bounceThresholdX` is never selected.
6. **Which field is selected as Game?** `Entity.Game` (GameType) @ `0x518`.
   `_SafeStr_18377:GameActor` is never selected over it.
7. **Memory-shape and declaration-order match counts?**
   - memory_layout_shape: **282 / 282** (sorted by kind then offset)
   - declaration_order: **99 / 282** (source/trait order)
   The two metrics are separate; no false "ordered 282/282" claim is made.
8. **How many semantic anchors match the historical reference?** 7 of 7:
   damage, Game, playerID, entityID, teamIndex, posX, posY all match at
   identical offsets. `identity_assessment = strong_candidate`.
9. **Was the real message.txt used?** The real file does not exist under
   `D:\projects\bh`. The real separator-format reference file
   `D:\projects\bh\minioffsets.txt` was used (recorded in the manifest).
10. **Sections / entries / pointer chains?** 7 sections parsed, 44 table
    entries, 5 pointer chains, 0 parse warnings.
11. **Were message matches section-scoped?** Yes. The ENTITY section is
    matched against the `Entity` class only. `Team 0x1A8` →
    `stale_candidate` (current `Entity.teamIndex` is `0x1B0`);
    `Damage 0x5D8` → `match`. No cross-class first-match leakage.
12. **Are interface warnings removed?** Yes. 7 interface files are excluded
    from class layout with one informational warning; zero
    interface-as-class-failure warnings.
13. **Are canonical paths host independent?** Yes. Zero warnings or entries
    containing `D:\`, `D:/`, `C:\`, or `C:/` in the canonical outputs.
    Paths are relative with `/`.
14. **Is run_manifest complete?** Yes. It records `git_commit` (nonempty),
    all four generation commands, five inputs (gamefiles dir manifest hash,
    player_layout.json, tamarin_structs.rs, minioffsets.txt,
    references/stable.txt) with SHA-256, four outputs with SHA-256,
    tool version, UTC timestamp, and working directory.
15. **Do strengthened schemas pass?** Yes. All five outputs pass real JSON
    Schema validation (jsonschema crate) and nine negative tests prove
    malformed nested records are rejected.
16. **Ready for Phase 2.2B?** The remaining Phase 2.2B work is
    explicitly the standards-correct SWF/ABC parser (`verify-static` does
    not yet verify AS3 against ABC — that is a documented Phase 2.2B blocker).

## Verdict

```
READY_FOR_PHASE_2_2B_ABC
```

## Strict Build Matrix

| Command | Exit | Notes |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo check --all-targets` | 0 | zero warnings |
| `cargo test --all-targets` | 0 | 67 passed, 0 failed |
| `cargo clippy --all-targets -- -D warnings` | 0 | zero warnings |

Evidence: `evidence/phase2_2a_truth_repair/build/`.
