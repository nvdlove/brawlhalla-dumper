# Brawlhalla Gameplay ABC Scramble Redump - Closure Verdict

## Verdict

**PASS - SCRAMBLED BUILD REDUMP CLOSED**

This closure is limited to read-only build identification, static/runtime semantic recovery, build-scoped layout selection, and validation. It adds no mutation path, gameplay automation, anti-cheat evasion, or bypass capability. Phase 6 remains frozen.

## Build identity

- Native executable / Adobe AIR layer: unchanged from the previously pinned build.
- Gameplay pool: `#646`.
- Previous gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`.
- Scrambled gameplay ABC SHA-256: `ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6`.
- Runtime/static class population: **815 / 815**.

## Scramble recovery

The update preserved class indices while scrambling obfuscated identifiers and permuting the Entity storage semantics.

- Classes mapped: **815 / 815**.
- Fields mapped: **10,901 / 10,901**.
- Class names changed: **628**.
- Field names changed: **8,963**.
- Core semantic remaps include Entity `_-C1c -> _-T13`, GameType `_-76G -> _-P1t`, graphics `_-I44 -> _-G5f`, animator `_-mk -> _-N6C`, active Power `_-P17 -> _-g4O`, animation registry `_-e4G -> _-G5H`, sequence `_-ZO -> _-h35`, Power asset `_-86a -> _-A28`, and CameraController `_-W1X -> _-H66`.

Entity is the material offset-migration case. A build-scoped profile contains **38 gameplay-critical Entity semantics** recovered from old/new source alignment and read-only live validation. Representative migrations:

- Entity ID: `0x264 -> 0x268`
- Team ID: `0x1C4 -> 0x1B4`
- Position store: `0x3E0 -> 0x2E0`
- InputController: `0x380 -> 0x388`
- Facing-left packed state: `0x30 -> 0x74`
- Velocity register X/Y: `0x58/0x6C -> 0x258/0x25C`
- Stunned packed state: `0x154 -> 0x5C`
- Airborne packed state: `0x248 -> 0x1CC`
- Dodge-active packed state: `0x184 -> 0x1EC`
- Power handler remains `0x4C8`
- GameStats remains `0x448`
- GameType back-reference remains `0x518`

## Dual-build integration

`src/live/runtime/entity_layout.rs` now selects an exact Entity layout from the gameplay ABC SHA-256:

- `ee6e68...` -> legacy profile
- `ada232...` -> `scrambled_ada232`
- unknown gameplay ABC SHA-256 -> **fail closed**

The layout is threaded through the read-only gameplay, movement/state, action, status, combat, recovery, and input decoders. Historical wrappers remain bound to the legacy layout for regression fixtures.

## Live acceptance

The final current-epoch live snapshot selected `scrambled_ada232` automatically and validated:

- root/roster/local controlled Entity: **PASS**
- gameplay / position / damage: **PASS**
- combat / held item / active Power: **PASS**
- movement / facing / airborne / dodge: **PASS**
- action / dash / wall-slide state: **PASS**
- Entity status / stun / GameStats: **PASS**
- recovery / move-lock: **PASS**
- InputController / keyboard / exact back-references: **PASS**

The position Number-vector chain also passed native-vptr, length-32, smash-cookie, register-bound, and finite-value validation.

## Validation gate

- Rust tests: **385 / 385 PASS**
- JSON schema/integration tests: **152 / 152 PASS**
- Combined: **537 / 537 PASS**
- Strict Clippy (`-D warnings`): **PASS**
- `git diff --check`: **PASS** (line-ending warnings are pre-existing working-tree notices, not whitespace errors)
- Dedicated scrambled Entity profile schema: **PASS**
- Address-free Entity profile negative test: **PASS**

## Stable artifact hashes

- `pool646.abc`: `ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6`
- `abc_dump.json`: `01320cb2e73c02963df35bd54aec9aa096213b2975abcd989cf0bf920cd59b2c`
- `symbol_remap.json`: `526b4dedb26283a34b2a0403f5ac1aed5552494bb79d4a02bb2e0314b7d356fd`
- `entity_semantic_field_remap.json`: `7687ad8ae73b43800e0d4ac260c8a4a65858183f2d110a2bdc624febbec21df1`
- `subobject_semantic_field_remaps.json`: `7bee75764854db9827b13a5a74588b858b6f7172e8b276578c418a8d2cf14603`
- `entity_layout_profile.json`: `573fe901ea4408e7ea08a42e4b51831647833fc91039c157543cdbc360bc9ead`
- `semantic_bridge.json`: `2a4dbe36359d6089ba8f6a7cd7ae8e378f6687055b88ea5fe9b5926239b5c485`
- `gameplay_snapshot_final.json`: `03ce3ef634c186ab9096a42c995a2ecd74f00761730a9f4ebba4d9e364181d82`
- `src/live/runtime/entity_layout.rs`: `157349842d7897dbf018c8271dfc15c198117709218c784195a3ab0109199935`
- `schemas/build_scramble_entity_layout_profile.schema.json`: `0704a6408d708f7e80f50b2a5b76d00ff1ef1aa02897e6774ee483e9e9e6d019`
- `schemas/gameplay_snapshot.schema.json`: `6343e9bac90e5ebcaa6a552afa9f845a9ff5be5186c0767c1526b60b9aca6bf5`
- `target/release/brawlhalla-dumper.exe`: `eff46a79c24cd724096392309dceabc4d6a3ee3605cdb908086255c8034bc8f6`

## Closure boundary

The redump/compatibility incident is closed for the recovered gameplay surface. The old build remains supported, the scrambled build is selected exactly by ABC hash, and unknown future hashes are not trusted. Future work can resume on the Phase 7 semantic/animation/world roadmap using this compatibility layer as the current build foundation.
