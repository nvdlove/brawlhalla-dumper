# Phase 3E verdict â€” validated gameplay fields

Status: **PASS â€” CURRENT-BUILD LIVE GAMEPLAY SNAPSHOT CONFIRMED**

## Scope

Phase 3D established the exact live object bridge and active roots. Phase 3E adds current-build semantic reads for the validated Entity roster and CameraController while explicitly rejecting stale historical field aliases.

Build pins:

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- process epoch used by closure: PID `48332`, start `2026-08-21T13:48:58Z`

Absolute heap addresses are process-epoch evidence only and are never promoted as stable offsets.

## Current-build Entity contract

| Semantic field | Current runtime field / path | Build-scoped location |
| --- | --- | ---: |
| Entity ID | `_-z25` | `Entity+0x264` |
| Team/collision affiliation | `_-G1h` | `Entity+0x1C4` |
| Damage | `_-U4c:Number` | `Entity+0x5D8` |
| Position store | `_-N3m` | `Entity+0x3E0` |
| X register selector | `_-J13` | `Entity+0x208` |
| Y register selector | `_-e2n` | `Entity+0x080` |
| Position vector | `_-t5R._-d1D:Vector.<Number>` | store `+0x20` |

The position path is fail-closed on exact native vector identity, length `32`, bounded register indexes, readable backing storage, vector smash-cookie validation, and finite Number values.

## Current-build CameraController contract

| Semantic field | Current field | Offset |
| --- | --- | ---: |
| tracked Entity bounds | `_-kI:Rectangle` | `+0x40` |
| target/clamped bounds | `_-V3x:Rectangle` | `+0x50` |
| current/smoothed bounds | `_-m3k:Rectangle` | `+0x68` |
| level camera bounds | `_-4A:Rectangle` | `+0x78` |
| GameType | `_-O55` | `+0x80` |
| screen width | `_-X3j:Number` | `+0x98` |
| screen height | `_-K2A:Number` | `+0xA8` |

Rectangle objects are accepted only with the exact current AIR native Rectangle vptr, readable payload, finite values, and positive dimensions. The target rectangle must be contained by the level rectangle.

## Live closure snapshot

Artifact: `output/live/phase3e/gameplay_fields_live.json`

Top-level Phase 3E status:

`validated_current_build_gameplay_snapshot`

Local controlled Entity is validated roster index `0`.

| Roster | Address | Entity ID | Team ID | Damage | X | Y |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 0 | `0x000004A185D2B850` | 1 | 1 | 0.0 | 977.3436225925797 | 1848.99 |
| 1 | `0x000004A1B719A0A0` | 2 | 2 | 0.0 | 1263.2883759687422 | 1848.99 |

Camera closure:

- status: `validated_current_build_camera_fields`;
- screen: `1310 x 628`;
- tracked/current world rectangle: approximately `2920.3822 x 1400` at `(-339.8751, 1068.99)`;
- target rectangle: approximately `4770 x 2286.6870` at `(-995, 625.6465)`;
- level boundary: `4770 x 2683.125` at `(-995, 329.3)`;
- world-to-screen scale: `0.4485714285714287`;
- failed Phase 3E live checks: `0`.

The successful upgraded snapshot used only `681` bytes of target-memory reads after the already-saved roots were re-authenticated.

## Rejected stale semantics

Phase 3E explicitly rejects the former assumptions that `+0x170/+0x1B0/+0x238/+0x23C/+0x25C` are player ID/team/position/entity ID fields. Current decompiled behavior identifies those slots as unrelated timer/state/configuration fields. Position is now resolved through the randomized register store instead.

Detailed provenance is preserved in `audit/phase3e_semantic_evidence.md` and embedded in the JSON artifact under `static_semantic_provenance`.

## Implementation

- `src/live/runtime/gameplay_fields.rs` â€” current-build semantic field decoder and validation gates;
- `src/live/runtime/gameplay_snapshot.rs` â€” integrates Phase 3E reads into the existing authenticated root-reuse snapshot;
- `schemas/gameplay_snapshot.schema.json` â€” Phase 3E entity/position/camera contract;
- `tests/fixtures/gameplay_snapshot.json` â€” positive schema fixture updated for the Phase 3E contract.

Dedicated decoder regression coverage includes both valid paths and fail-closed rejection for a forged vector smash cookie and an out-of-bounds camera target.

## Final validation matrix

- `cargo fmt --all -- --check`: PASS
- `cargo check --all-targets`: PASS
- Rust unit tests: `316/316` PASS
- schema tests: `82/82` PASS
- combined tests: `398/398` PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS
- `git diff --check`: PASS

The only Git diagnostics at closure are existing CRLF/LF normalization warnings; there are no whitespace errors.

## Phase boundary

| Item | Verdict |
| --- | --- |
| active Entity roster | PASS |
| local-controlled Entity | PASS |
| current Entity ID | PASS |
| current team/collision affiliation | PASS |
| current damage state | PASS |
| randomized live X/Y | PASS |
| CameraController framing bounds | PASS |
| CameraController current/target/level bounds | PASS |
| screen dimensions + world-to-screen scale | PASS |
| stale historical semantic aliases rejected | PASS |
| fail-closed live snapshot | PASS |

**PHASE 3E CLOSED FOR THE CURRENT PINNED BUILD.**
