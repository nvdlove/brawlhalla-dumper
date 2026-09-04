# Phase 3D live instance bridge

Status: **ACTIVE GAMEPLAY SNAPSHOT + LOCAL-CONTROLLED ENTITY CONFIRMED FOR CURRENT BUILD**

Exact AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Current saved process epoch used by the evidence below:

- PID: `48332`
- process start: `2026-08-21T13:48:58Z`
- AIR base: `0x00007FFB4FC20000`

Absolute heap addresses in this document are **epoch-local evidence**, never stable offsets.

## Exact ScriptObject ABI pin

Current AIR constructor analysis establishes the x64 ScriptObject header as:

- `+0x00`: native C++ vptr
- `+0x08`: `MMgc::RCObject::composite`
- `+0x10`: AVM `VTable*`
- `+0x18`: delegate
- `VTable +0x28`: `Traits*`
- `VTable +0x30`: create-instance proc

The current generic ScriptObject constructor is AIR RVA `0xBF50C` and writes native C++ vtable RVA `0xD43BE0`. For the saved epoch that is `0x00007FFB50963BE0`. A live instance is not promoted merely because it contains an AVM VTable pointer: its exact constructor-written native vptr, AVM VTable, Traits binding, readable instance span, and delegate invariants must all pass.

The old `ScriptObject +0x08 -> VTable` hypothesis is rejected; `+0x08` is RCObject bookkeeping and has a regression test.

## Live concrete roots

The hardened `probe-instances` scan produced exactly two concrete semantic ScriptObjects after exact-vptr validation:

| Semantic | Object | AVM VTable | Result |
| --- | --- | --- | --- |
| GameType (`_-76G`) | `0x000004A184714850` | `0x000004A1845D1030` | live validated |
| CameraController (`_-W1X`) | `0x000004A183948358` | `0x000004A1844955E0` | live validated |

`CameraController +0x80 == 0x000004A184714850`, so the camera-to-GameType relation is independently live-confirmed.

Primary evidence: `output/live/phase3d/instances_live_current.json`.

## Entity roster: GameType `+0x580`

Exact ABC and decompiled current-build AS identify GameType field `_-E2K` at `+0x580` as `Vector.<_-C1c>` and establish its operational role as the main Entity collection:

- game/update code repeatedly iterates it as Entities;
- `GameType::_-i1z` inserts Entities with `_-E2K.push(param1)`;
- reset logic sets `_-E2K.length = 0`.

The live field currently points to `0x000004A184B6CEF8`. It is validated as a current-build `ObjectVectorObject` using:

- exact ObjectVector native vptr;
- DEBUGGER-created byte;
- embedded AtomList data/length;
- exact TracedAtomList native vptr;
- smash-cookie check against the current AIR secret;
- per-entry object-Atom decoding;
- exact Entity ScriptObject/VTable identity;
- `Entity +0x518 == originating GameType`.

Earlier front-end snapshots had length `0` and correctly reported `validated_empty`. The active-gameplay closure capture now validates the same vector at length `2`, with both entries promoted as exact current-build Entity ScriptObjects and both `Entity +0x518` back-references resolving to the validated GameType. Current active evidence is `output/live/phase3d/gameplay_snapshot_now.json` and `output/live/phase3d/instances_active_rescan.json`.

## Controlled/local Entity selector: GameType `+0x600`

Exact ABC names the scalar Entity field at `+0x600` as `_-y`. Static assignment provenance is stronger than a type-only guess:

`GameType::_-i1z(param1: Entity, param2: _-IS)` assigns `_-y = param1` only when `param2 != null` and the Entity flag predicate passes. Class `_-IS` contains `mType` and `mControllerID`; bot/AI construction paths commonly pass `null`, while controller-backed player paths pass an `_ -IS` record. The field is cleared on reset and later receives special equality/team treatment.

`GameType::_-P3t(Entity, _-IS)` strengthens that provenance further: non-null `_ -IS` records carry `mType` and `mControllerID`, and the method dispatches them through controller maps (for example, `mType == 2` resolves `_-P2A._-A1U.get(mControllerID)` before binding the Entity). This is controller-binding metadata, not an arbitrary Entity-creation argument. The exact meaning of every `mType` value is still intentionally not over-labeled.

The dumper therefore treats `+0x600` as a **local-controlled Entity selector candidate**. It is promoted to `local_controlled_entity_confirmed_for_build` only if all of the following are simultaneously true:

1. `+0x600` is non-null;
2. it is an exact current-build Entity ScriptObject;
3. `Entity +0x518` points back to the validated GameType;
4. it is a member of the validated `+0x580` Entity roster.

The active-gameplay closure capture resolves `GameType +0x600` to `0x000004A185D2B850`. That object passes exact Entity identity, has `Entity +0x518 == 0x000004A184714850`, and is roster index `0` in the validated length-2 `+0x580` vector. It is therefore promoted as `local_controlled_entity_confirmed_for_build` for this exact AIR build and process epoch.

## Lightweight root-reuse snapshot

`live probe-gameplay-snapshot` reuses the epoch-local roots from a prior hardened `probe-instances` artifact. Before every sample it rechecks the process epoch and re-authenticates GameType, CameraController, the camera relation, and Entity VTable-to-Traits binding. It performs no heap scan.

Two independent 120-sample root-reuse watches have now remained stable. The newest run read only `22,200` target bytes. All 120 newest samples reported:

- roots: validated;
- camera -> GameType: validated;
- GameType state flags: exactly `0x00000008` throughout;
- Entity vector pointer: unchanged at `0x000004A184B6CEF8`;
- Entity roster: `validated_empty`, length `0` throughout;
- controlled Entity: absent throughout.

A fresh full `probe-instances --max-scan-mib 1024` immediately after that watch independently reproduced exactly two concrete semantic ScriptObjects (the same GameType and CameraController), one validated empty roster, zero Entity instances, and the same camera -> GameType link. This rules out a second discovered active-match GameType within the dumper's bounded current scan; it does **not** fabricate an active-gameplay result while the live roster is empty.

A one-shot sample in that earlier zero-Entity state read about `185` target bytes. The active closure sample read `273` target bytes after root authentication.

The command also records raw GameType state field `_-g1R` at exact ABC offset `+0x214`. Earlier front-end watches held `0x00000008`; the active closure sample observed `0x00008000`. Decompiled current-build code repeatedly assigns `8` in reset/exit/front-end transition paths, but the artifact deliberately preserves raw values rather than over-labeling the field as a formal enum.

Evidence:

- `output/live/phase3d/gameplay_snapshot_watch_v1.json`
- `output/live/phase3d/gameplay_snapshot_state_v1.json`
- `output/live/phase3d/gameplay_snapshot_watch_current.json`
- `output/live/phase3d/instances_live_rescan.json`

## Active gameplay closure capture

At `2026-08-22T06:34:13Z`, the lightweight root-reuse command reached the previously missing active state in the same saved process epoch:

- GameType: `0x000004A184714850` — exact live ScriptObject identity revalidated;
- CameraController: `0x000004A183948358` — exact live ScriptObject identity revalidated;
- camera -> GameType at `+0x80` — exact relation revalidated;
- Entity VTable: `0x000004A1844C2030` — refreshed from current Entity Traits and matched the saved epoch-local VTable;
- Entity roster vector at `GameType +0x580`: `0x000004A184B6CEF8`, length `2`, status `validated`;
- roster[0]: `0x000004A185D2B850`, exact Entity identity + GameType back-reference;
- roster[1]: `0x000004A1B719A0A0`, exact Entity identity + GameType back-reference;
- local-controlled selector at `GameType +0x600`: `0x000004A185D2B850`;
- controlled Entity membership: exact match to validated roster index `0`;
- snapshot status: `validated_active_gameplay_with_local_controlled_entity`;
- raw GameType state field `+0x214`: `0x00008000` in the closure sample.

Primary active snapshot: `output/live/phase3d/gameplay_snapshot_now.json`.

A fresh independent `probe-instances --max-scan-mib 1024` immediately reproduced the same two Entity objects as concrete heap-discovered ScriptObjects, the same length-2 Entity roster, two validated `Entity +0x518 -> GameType` relations, and the same `GameType +0x600` scalar Entity relation. Stage 2 fully covered the selected AVM address family (`807,309,312` bytes, not truncated). Evidence: `output/live/phase3d/instances_active_rescan.json`.

The two paths are intentionally redundant: the lightweight snapshot proves the local-controlled promotion rule in-place, while the full scan independently rediscovers the concrete Entity instances from Traits -> AVM VTable -> ScriptObject identity.

## Current Phase 3D boundary

| Item | Status |
| --- | --- |
| semantic class -> Traits | confirmed |
| Traits -> AVM VTable | live confirmed |
| exact ScriptObject ABI/native vptr | live/static confirmed |
| concrete GameType instance | live confirmed |
| concrete CameraController instance | live confirmed |
| CameraController -> GameType | live confirmed |
| GameType Entity roster field | live confirmed; active capture length 2 |
| concrete Entity from roster | live confirmed; two exact Entity ScriptObjects |
| local controlled Entity | live confirmed for current build; `GameType+0x600` is validated roster index 0 |
| active gameplay snapshot | live confirmed; `validated_active_gameplay_with_local_controlled_entity` |

All Phase 3D promotion gates are now satisfied for the exact current AIR build. Heap addresses remain process-epoch-local evidence and must not be promoted to stable offsets.

## Validation checkpoint

After active-gameplay capture, the full independent instance rescan, fixture repair, and final closure rerun:

- unit tests: `312/312` PASS
- schema tests: `82/82` PASS
- combined: `394/394` PASS
- `cargo fmt -- --check`: PASS
- `cargo check --all-targets`: PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS
- `git diff --check`: PASS apart from pre-existing CRLF-to-LF warnings

The live `probe-gameplay-snapshot` command also validates its emitted JSON against `schemas/gameplay_snapshot.schema.json` before writing the artifact.
