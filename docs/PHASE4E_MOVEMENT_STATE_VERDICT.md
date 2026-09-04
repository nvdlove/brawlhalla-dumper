# Phase 4E verdict — authenticated movement / traversal state + read-only CE integration

Status: **PASS — CURRENT-BUILD MOVEMENT STATE DECODER, LIVE TRANSITION PROOF, 20-SYMBOL CE SURFACE, AND FRESH SELF-HEALING REBIND CONFIRMED**

## Scope

Phase 4E extends the already-authenticated GameType / CameraController / Entity runtime bridge with read-only movement and traversal state for the pinned Brawlhalla AIR build.

The implementation does not use guessed historical offsets. Each field was re-established from the current runtime-extracted gameplay ABC and is read only after Entity/native/container validation. Velocity is not treated as fixed doubles inside Entity; the current build stores velocity through randomized register indices into the same authenticated `_-N3m` Number-vector store used by position.

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Current gameplay ABC SHA-256:

`ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Exact current-build Entity mappings

| Semantic | Current field | Entity offset | Representation | Evidence |
| --- | --- | ---: | --- | --- |
| facing-left | `_-f5j` | `0x30` | randomized packed Boolean | `_-V3F()` reader / current facing behavior |
| velocity X register | `_-A5D` | `0x58` | index into authenticated 32-slot Number store | current movement / dodge / wall-jump code |
| velocity Y register | `_-K1l` | `0x6C` | index into authenticated 32-slot Number store | current jump / vertical movement code |
| air-jump XOR key | `_-c1` | `0x8C` | u32 key | paired with `_-p5P` in `_-y5x()` |
| dodge active | `_-J2N` | `0x184` | randomized packed Boolean | `_-a48(true)` on dodge start, `_-a48(false)` on cleanup |
| airborne | `_-M1` | `0x248` | randomized packed Boolean | setter receives `_-N2F == null` |
| dodge type ID | `_-d4O` | `0x270` | u32 | selected current `_-Y59._-d3J` |
| dodge direction mask | `_-n2v` | `0x27C` | u32 bitmask | current dodge direction logic |
| air jumps used | `_-p5P` | `0x2A8` | XOR-protected u32 | `_-y5x()` decodes `_-p5P ^ _-c1` |
| Number store | `_-N3m` | `0x3E0` | ScriptObject -> Vector.<Number> | exact current ABI, vptr, length and smash-cookie validated |

Current build `_-05S()` returns a maximum air-jump count of `2`.

## Decoder invariants

`src/live/runtime/state_fields.rs` publishes movement state only after all required checks succeed:

1. Entity pointer is canonical/aligned and the exact Entity span is readable.
2. native ScriptObject vptr matches the pinned AIR build.
3. randomized packed-Boolean selectors are within the current `0..24` encoding range.
4. velocity register indices are distinct and within the exact 32-slot Number store.
5. `_-N3m` is an exact current ScriptObject.
6. the contained Number vector has the exact current native vptr.
7. Number vector length is exactly `32`.
8. backing-store smash cookie matches the pinned AIR secret and vector length.
9. decoded velocity values are finite.
10. decoded air-jump count is bounded by the current maximum `2`.
11. dodge direction masks outside the known current direction set fail closed.
12. when dodge is inactive, direction mask / direction / dodge type are suppressed to `null` so stale raw fields cannot be published as current dodge state.

## Live baseline acceptance

Authoritative final live snapshot:

`output/live/phase4e/movement_snapshot_final.json`

SHA-256:

`248F371EAEE7009FFD7AE02B540B10CBD4A55E6726B57312ECA56EDA536EED92`

Observed acceptance:

- samples: `20 / 20` valid;
- invalid samples: `0`;
- roster Entities: `2`;
- movement-state Entities: `2 / 2` valid;
- failed Phase 4E state checks: `0`;
- local controlled Entity state: `validated_current_build_movement_state`;
- final Phase 4E status: `validated_current_build_movement_state_snapshot`;
- idle dodge mask: `null`;
- idle dodge direction: `null`;
- idle dodge type: `null`.

## Live movement transition proof

Transition capture:

`output/live/phase4e/movement_transition_capture.json`

Observed:

- `120 / 120` samples valid;
- airborne changed `false <-> true`;
- grounded changed `true <-> false`;
- velocity X ranged approximately `-20.408 .. +54.732`;
- velocity Y ranged approximately `-42.359 .. +70.000`.

A second focused capture:

`output/live/phase4e/movement_dodge_jump_capture.json`

also remained `120 / 120` valid and independently exercised ground/air and velocity transitions.

### Final movement-completion capture

A final focused completion run was collected as eight bounded 120-sample files:

- `output/live/phase4e/movement_completion_01.json`
- `output/live/phase4e/movement_completion_02.json`
- `output/live/phase4e/movement_completion_03.json`
- `output/live/phase4e/movement_completion_04.json`
- `output/live/phase4e/movement_completion_05.json`
- `output/live/phase4e/movement_completion_06.json`
- `output/live/phase4e/movement_completion_07.json`
- `output/live/phase4e/movement_completion_08.json`

Compact evidence summary:

`output/live/phase4e/movement_completion_evidence.json`

SHA-256:

`5f181550b5a9c87c422485a2ba2f0c79a0f41895f5f0281ac2dd3d6ecfd943db`

Aggregate result:

- `960 / 960` local movement samples validated;
- invalid movement samples: `0`;
- facing observed both `left` and `right`;
- air-jump counter observed `0`, `1`, and `2`;
- nonzero air-jump samples: `135`;
- dodge active observed both `false` and `true`;
- active-dodge samples: `22`;
- active dodge direction masks observed: `4`, `10`;
- active dodge directions observed: `left`, `down_right`;
- active dodge type IDs observed: `1`, `4`;
- airborne observed both `false` and `true`;
- grounded observed both `false` and `true`;
- velocity X ranged approximately `-142.828 .. +78.000`;
- velocity Y ranged approximately `-144.713 .. +114.064`.

### Evidence boundary

All Phase 4E movement/traversal semantics now have direct live transition evidence for the pinned build:

| Semantic | Current evidence status |
| --- | --- |
| velocity X/Y | **confirmed live transition for pinned build** |
| airborne / grounded | **confirmed live transition for pinned build** |
| facing | **confirmed bidirectional live transition for pinned build** |
| air jumps used | **confirmed live `0 -> 1 -> 2` transition for pinned build** |
| dodge active | **confirmed live idle/active transition for pinned build** |
| dodge direction/type | **confirmed active live values plus idle null suppression for pinned build** |

The CE semantic manifest now carries these completed build-scoped `live_proof` labels. No movement-state proof remains pending for the pinned build.

## Read-only CE integration

Phase 4E expands the semantic CE manifest from 11 to **20 read-only symbols**.

New movement symbols include:

- `local.velocity_x`
- `local.velocity_y`
- `local.facing_left`
- `local.airborne`
- `local.grounded`
- `local.air_jumps_used`
- `local.dodge_active`
- `local.dodge_direction_mask`
- `local.dodge_type_id`

The generated Cheat Engine Lua dashboard independently revalidates the current Number-store ABI and decodes movement state every tick. It does not trust a transient dumper snapshot or cache dynamic Entity subobjects as stable addresses.

A real installed Cheat Engine load returned:

- `Status: VALID / soft-healed current epoch`
- live Entity / team / damage
- live world and screen coordinates
- `Velocity X/Y`
- `Facing`
- `Grounded` / `Airborne`
- `Air jumps used: n / 2`
- `Dodge`
- held-item / active-Power state
- `Validation: build + roots + roster + combat + movement state OK`
- `Mode: READ ONLY / no write or freeze code`

Generated-table guard tests reject CE memory-write, Auto Assembler, debugger/injection, and freeze-style mutation surfaces used by this project boundary.

## Final fresh self-healing rebind acceptance

Authoritative final rebind directory:

`output/ce/phase4e_rebind_final/`

The final acceptance deliberately rebuilt the entire runtime chain into a fresh output directory using:

```text
brawlhalla-dumper ce-rebind --out-dir output/ce/phase4e_rebind_final --pool-index 646 --max-scan-mib 1024 --pretty
```

Result:

- `status = pass`;
- all `9 / 9` stage exit codes = `0`;
- 815 current runtime classes recovered;
- exact gameplay ABC re-extracted;
- semantic class -> Traits bridge regenerated;
- concrete roots / roster rediscovered;
- Phase 4E snapshot regenerated;
- CE manifest regenerated with **20 symbols**;
- new read-only `table.ct` generated.

Nine stages:

1. fingerprint;
2. walk-runtime-classes;
3. dump-pool-abc;
4. analyze-abc;
5. bridge-runtime-semantics;
6. probe-instances;
7. probe-gameplay-snapshot;
8. generate-ce-manifest;
9. generate-ce-table.

Final authoritative artifacts:

- `output/ce/phase4e_rebind_final/rebind_run.json`
- `output/ce/phase4e_rebind_final/fingerprint.json`
- `output/ce/phase4e_rebind_final/runtime_classes.json`
- `output/ce/phase4e_rebind_final/gameplay.abc`
- `output/ce/phase4e_rebind_final/abc_analysis.json`
- `output/ce/phase4e_rebind_final/bridge.json`
- `output/ce/phase4e_rebind_final/instances.json`
- `output/ce/phase4e_rebind_final/snapshot.json`
- `output/ce/phase4e_rebind_final/manifest.json`
- `output/ce/phase4e_rebind_final/table.ct`

The regenerated snapshot reports:

`phase4e_status = validated_current_build_movement_state_snapshot`

The regenerated manifest reports:

- `access_mode = read_only`;
- `symbols = 20`.

The regenerated `.CT` contains the Phase 4E movement rows and movement-state validation path and contains no guarded write/AutoAssembler/injection API call.

## Test gates

Focused gates after final hardening:

- Phase 4E state decoder: `6 / 6` PASS;
- CE manifest / generator tests: `5 / 5` PASS;
- generated-table focused tests: `3 / 3` PASS;
- schema-validation suite: `84 / 84` PASS;
- `cargo check --all-targets`: PASS.

## Verdict

**PHASE 4E MOVEMENT / TRAVERSAL STATE IS 100% EVIDENCE-COMPLETE AND CLOSED FOR THE CURRENT PINNED BUILD.**

The final 960-sample completion run directly observed both facing polarities, the full `0/1/2` air-jump counter range, dodge idle/active transitions, multiple active dodge directions/types, ground/air transitions, and nonzero bidirectional velocity while every local movement sample remained validated. No Phase 4E live-transition evidence item remains pending.

Next semantic work should target additional read-only gameplay state such as lives/stocks, hitstun/recovery, current state/animation/action IDs, weapon/power display names, match timer/score, and other exact-build fields that can be tied to current ABC semantics and live runtime validation.
