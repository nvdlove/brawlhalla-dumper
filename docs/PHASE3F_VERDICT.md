# Phase 3F verdict — authenticated world-to-screen projection

Status: **PASS — CURRENT-BUILD LIVE SCREEN PROJECTION CONFIRMED**

## Scope

Phase 3D established authenticated live GameType, CameraController, Entity roster, and local-controlled Entity roots. Phase 3E established current-build Entity identity/team/damage/position and CameraController geometry. Phase 3F closes the next read-only layer: exact current-build world-to-screen projection, including the camera shake/translation Point that is applied after scale/translation.

Build pins:

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- process epoch: PID `48332`, start `2026-08-21T13:48:58Z`
- live artifact: `output/live/phase3e/gameplay_snapshot_phase3f.json`
- artifact SHA-256: `6e7f3cb28418ad0cd74c4fd50f5f13d1daec25b14845f31789414e7a35a4bc39`

Absolute heap addresses remain process-epoch-local evidence and are never promoted as stable offsets.

## Exact current-build projection contract

CameraController inputs:

| Semantic input | Current runtime field | Build-scoped location |
| --- | --- | ---: |
| current/smoothed world rectangle | `_-m3k:Rectangle` | `CameraController+0x68` |
| shake/translation offset | `_-E5g:Point` | `CameraController+0x48` |
| screen width | `_-X3j:Number` | `CameraController+0x98` |
| screen height | `_-K2A:Number` | `CameraController+0xA8` |

Current native Point ABI:

- native Point vptr: AIR RVA `0xEDF4D8`;
- `Point+0x20 -> x`;
- `Point+0x28 -> y`.

The current CameraController applies the world transform as:

```text
scale = screen_width / current_bounds.width
screen_x = (world_x - current_bounds.x) * scale + shake.x
screen_y = (world_y - current_bounds.y) * scale + shake.y
```

This matches the current-build CameraController behavior that applies `_ -m3k` to the world-layer scale/translation and then adds `_ -E5g.x/y`.

## Live closure snapshot

Phase 3E remained fully valid:

`validated_current_build_gameplay_snapshot`

Phase 3F promoted to:

`validated_current_build_screen_projection`

Camera closure values:

- screen: `1310 x 628`;
- current world rectangle: `(-339.875083521885, 1068.98999999999, 2920.382165605095, 1399.9999999999998)`;
- world-to-screen scale: `0.4485714285714287`;
- shake Point: `0x000004A185045370`;
- shake value: `(0.0, 0.0)`;
- live target-memory reads after root reuse: `713` bytes;
- failed live validation checks: `0`.

A second bounded temporal corroboration run used `--repeat 20 --delay-ms 100 --continue-after-active`. It produced `20/20` Phase 3F-valid samples, `0` samples with failed Entity/Camera checks, two projections in every sample, and only `14,260` bytes of target-memory reads total. The observed game state was stationary during that window, so coordinates were constant while identity/projection validation remained stable. Evidence: `output/live/phase3e/gameplay_projection_soak20.json` (SHA-256 `bf013329039e5628d64ea86f409f17062d965bb50acc49375e063a67c11ebd77`).

Projected roster:

| Roster | Address | Entity ID | World X | World Y | Screen X | Screen Y | In viewport |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 0 | `0x000004A185D2B850` | 1 | 977.3436225925797 | 1848.99 | 590.8666767427742 | 349.88571428571885 | yes |
| 1 | `0x000004A1B719A0A0` | 2 | 1263.2883759687422 | 1848.99 | 719.1333232572244 | 349.88571428571885 | yes |

Local-controlled Entity remains roster index `0`, Entity ID `1`, and has an exact projected screen position of approximately `(590.87, 349.89)` in the closure sample.

## Fail-closed promotion rules

A screen projection is emitted only when all of these already-validated inputs are available:

- current-build Entity position chain;
- current CameraController Rectangle;
- finite positive world-to-screen scale;
- finite positive screen dimensions;
- exact current-build Point native identity;
- finite shake Point coordinates.

The Phase 3F status is promoted only when:

1. Phase 3E is already `validated_current_build_gameplay_snapshot`;
2. every validated roster Entity produces a finite projection;
3. the local-controlled Entity has a matching projection.

`in_viewport` is an observation, not an identity gate; off-screen but valid Entities may still have a valid projection.

## Implementation

- `src/live/runtime/gameplay_fields.rs`
  - current Point ABI/vptr validation;
  - `CameraController+0x48` shake capture;
  - `ScreenProjectionSnapshot`;
  - exact projection function;
  - deterministic transform regression test.
- `src/live/runtime/gameplay_snapshot.rs`
  - roster projection integration;
  - local-controlled projection;
  - independent `phase3f_status` promotion.
- `src/cli.rs`, `src/main.rs`, `src/live/cmds.rs`
  - opt-in bounded `--continue-after-active` soak mode;
  - default stop-on-first-active behavior preserved;
  - soak intent recorded in the JSON contract.
- `schemas/gameplay_snapshot.schema.json`
  - Point contract;
  - projection contract;
  - Phase 3F status and projection fields;
  - camera shake provenance.
- `tests/fixtures/gameplay_snapshot.json`
  - inactive positive fixture updated with fail-closed Phase 3F state.
- `audit/phase3f_projection_evidence.md`
  - compact build-scoped semantic/live evidence.

## Final validation matrix

- `cargo fmt --all -- --check`: PASS
- `cargo check --all-targets`: PASS
- Rust unit tests: `317/317` PASS
- schema tests: `82/82` PASS
- combined tests: `399/399` PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS
- `git diff --check`: PASS

The only Git diagnostics are the existing CRLF/LF normalization warnings; there are no whitespace errors.

## Phase boundary

| Item | Verdict |
| --- | --- |
| Phase 3E authenticated gameplay snapshot | PASS |
| current CameraController shake Point | PASS |
| exact Point native ABI/vptr | PASS |
| exact world-to-screen scale | PASS |
| shake-aware projection formula | PASS |
| both live roster Entity projections | PASS |
| local-controlled Entity projection | PASS |
| viewport membership observation | PASS |
| schema + fail-closed contract | PASS |

**PHASE 3F CLOSED FOR THE CURRENT PINNED BUILD.**
