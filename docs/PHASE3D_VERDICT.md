# Phase 3D verdict — live AVM instance bridge

Status: **PASS — ACTIVE GAMEPLAY + LOCAL-CONTROLLED ENTITY CONFIRMED FOR CURRENT BUILD**

Exact AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Validated process epoch used by the closure evidence:

- PID: `48332`
- process start: `2026-08-21T13:48:58Z`
- AIR base: `0x00007FFB4FC20000`

Absolute heap addresses below are epoch-local evidence only. They are not stable offsets.

## Closure result

Phase 3D now completes the full semantic-to-live-object chain:

`semantic class -> Traits* -> AVM VTable* -> concrete ScriptObject -> gameplay relation`

The current build is validated for all three target classes:

| Semantic class | Runtime QName | Traits* | AVM VTable* | Concrete live instance(s) |
| --- | --- | --- | --- | --- |
| `GameType` | `_-76G` | `0x000004A183EC73F8` | `0x000004A1845D1030` | `0x000004A184714850` |
| `CameraController` | `_-W1X` | `0x000004A183885858` | `0x000004A1844955E0` | `0x000004A183948358` |
| `Entity` | `_-C1c` | `0x000004A183EB4A88` | `0x000004A1844C2030` | `0x000004A185D2B850`, `0x000004A1B719A0A0` |

All promoted ScriptObjects satisfy the exact current-build native ScriptObject identity gate, including AIR native vptr identity, `ScriptObject+0x10 -> AVM VTable`, `VTable+0x28 -> Traits`, readable instance span, and delegate invariants.

## Active gameplay closure

The active closure sample at `2026-08-22T06:34:13Z` established:

- `CameraController +0x80 -> GameType` exactly;
- `GameType +0x580 -> Vector.<Entity>` exactly;
- roster vector `0x000004A184B6CEF8` validated with length `2`;
- roster index `0` -> Entity `0x000004A185D2B850`;
- roster index `1` -> Entity `0x000004A1B719A0A0`;
- both Entities satisfy `Entity +0x518 -> GameType` exactly;
- `GameType +0x600 -> 0x000004A185D2B850`;
- the `+0x600` Entity is an exact member of the validated roster at index `0`;
- promotion status: `local_controlled_entity_confirmed_for_build`;
- snapshot status: `validated_active_gameplay_with_local_controlled_entity`;
- raw `GameType +0x214` state field during the closure sample: `0x00008000`.

Primary evidence:

- `output/live/phase3d/gameplay_snapshot_now.json`

## Independent full-scan corroboration

A fresh `probe-instances --max-scan-mib 1024` independently rediscovered:

- `3` semantic AVM VTables;
- `4` concrete ScriptObject instances;
- `1` validated Entity roster;
- `2` validated `Entity -> GameType` relations;
- `1` validated `CameraController -> GameType` relation;
- the same `GameType +0x600` scalar Entity relation.

Stage 2 fully covered the selected AVM address family: `807,309,312` bytes with `stage2_truncated=false`. Stage 1 reached its intentional 512 MiB cap after already finding all three required semantic VTables.

Independent evidence:

- `output/live/phase3d/instances_active_rescan.json`

## Exact build-scoped layout pins used by Phase 3D

- ScriptObject native C++ vptr: AIR RVA `0xD43BE0`
- ScriptObject AVM VTable: `+0x10`
- ScriptObject delegate: `+0x18`
- AVM VTable Traits: `+0x28`
- AVM VTable create-instance proc: `+0x30`
- CameraController -> GameType: `+0x80`
- Entity -> GameType: `+0x518`
- GameType Entity roster: `+0x580`
- GameType local-controlled Entity selector: `+0x600`
- GameType raw state field: `+0x214`

These offsets are confirmed only for the pinned current AIR build and remain guarded by the existing fingerprint and runtime identity checks.

## Validation matrix

Final closure rerun:

- `cargo fmt --all -- --check`: PASS
- `cargo check --all-targets`: PASS
- Rust unit tests: `312/312` PASS
- schema tests: `82/82` PASS
- combined tests: `394/394` PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS

During closure, the positive gameplay snapshot fixture was found to be stale relative to the required `entity_vtable_resolution` schema field. The fixture was updated to the current schema contract and the full matrix was rerun successfully.

## Final Phase 3D boundary

| Item | Verdict |
| --- | --- |
| semantic class -> Traits | PASS |
| Traits -> AVM VTable | PASS |
| exact ScriptObject ABI/native identity | PASS |
| concrete GameType instance | PASS |
| concrete CameraController instance | PASS |
| concrete Entity instances | PASS |
| CameraController -> GameType | PASS |
| GameType Entity roster | PASS |
| Entity -> GameType | PASS |
| local-controlled Entity | PASS |
| validated active gameplay snapshot | PASS |

**PHASE 3D CLOSED FOR THE CURRENT PINNED BUILD.**
