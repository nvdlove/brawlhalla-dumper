# Phase 7E — Animation Registry, Role Resolution, and Power-to-Animation Graph Closure Verdict

Status: **PASS — CLOSED / FROZEN**

## Scope

Phase 7E extends the closed Phase 7D animation/action-state layer with an authenticated catalog of the current local animation registry, runtime-resolved `_mk` semantic role bindings/fallbacks, exhaustive current-epoch `PowerType -> CastAnim` metadata, and a consolidated address-free graph.

All live reads are read-only. Every published artifact sets `epoch_local_addresses_included=false`.

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

## Authenticated animation registry

Current registry:

- asset: `a__ChakramAnimation`
- file: `Animation_Chakram.swf`
- registry path: `Entity -> _-I44 -> _-mk._-J62@0x270:_-e4G -> _-e4G._-B39@0x38:Vector.<_-ZO>`
- sequences: **156 / 156**
- unique sequence names: **156 / 156**
- rejected sequence objects: **0**

The ObjectVector native ABI, traced backing, vector smash cookie, `_-e4G`, and every `_-ZO` ScriptObject were revalidated before publication.

Recovered `_-ZO` timing fields include sequence name, source start, total frames, loop start, recover marker, free marker, and auxiliary marker.

## Runtime role resolution

`_-mk.nA()` establishes the canonical role lookup/fallback structure. Phase 7E publishes the actual runtime-resolved sequence for each role.

Current result:

- role slots: **55**
- dedicated requested clips: **41**
- fallback-resolved clips: **11**
- null direct lookups: **2** (`LookUp`, `LookDown`)
- base role: **1** (`Ready`)

Examples of proven current fallback resolution:

- `Drop -> Fall`
- `Danger -> Fall`
- `RespawnCarry -> Ready`
- `RespawnDrop -> Ready`
- `RespawnFall -> Fall`
- `DodgeRollWall -> DodgeAir`
- `InitSpawn -> Ready`
- `InitDrop -> Ready`
- `Armed -> Fall`
- `AirPickUp -> ItemPickUp`
- `DashToJump -> DashStart`

## Exhaustive PowerType -> CastAnim recovery

The previously authenticated Phase 7A 3,709-PowerType population was revalidated before animation metadata publication.

Results:

- authenticated PowerTypes: **3,709**
- revalidated PowerTypes: **3,709**
- unique Power IDs: **3,709**
- unique Power names: **3,709**
- PowerTypes with animation asset descriptor: **3,709**
- PowerTypes with non-null CastAnim: **1,357**
- PowerTypes without CastAnim: **2,352**
- unique CastAnim names: **1,056**
- unique CastAnim names present in the current Chakram registry: **59**
- current-registry Power -> CastAnim edges: **130**

The 1,056 unique CastAnim names are global Power metadata. The 156-node animation catalog is exhaustive only for the currently bound Chakram animation registry, not every animation asset in the game.

## Consolidated graph

`output/phase7e/animation_graph.json` contains:

- animation sequence nodes: **156**
- runtime role-resolution edges: **53**
- Power -> current-animation edges: **130**
- Power-driven current animation nodes: **59**
- directly observed live temporal transitions: **2**

Current family counts:

- attack: 69
- dodge: 19
- dash: 12
- run: 12
- jump: 10
- wall: 8
- fall: 6
- hit_react: 5
- ready: 4
- taunt: 4
- throw: 4
- other: 3

Direct live transition edges inherited from Phase 7D:

- `Ready -> AttackNeutral`
- `AttackNeutral -> Ready`

Role-resolution edges are explicitly not mislabeled as temporal transitions; they describe current selection/fallback bindings.

## Machine-readable contracts

- `schemas/phase7e_animation_catalog.schema.json`
- `schemas/phase7e_power_animation_links.schema.json`
- `schemas/phase7e_animation_graph.schema.json`

## Final gate

- Rust tests: **383 / 383 PASS**
- schema / integration tests: **142 / 142 PASS**
- combined: **525 / 525 PASS**
- Clippy all-targets `-D warnings`: **PASS**
- `git diff --check`: **PASS**; 23 known line-ending warnings, 0 whitespace errors

## SHA-256

- `animation_catalog.json`: 616d18c840cdcc502fd010905d3d312097e7495a6c37d6045e2146d2b3acb9e3
- `power_animation_links.json`: fbc1af88b83d0f2c0023e16fdb08f990bc5a7f9bd17b5d105768bab0a85b2f0f
- `animation_graph.json`: f0c9b1521163968ea032078286225cd943e3338619fe67717c1f6391c3b602eb
- animation catalog schema: 942d3875fa5fc3dd4d09a4d2bd2d56fd2f9ffc2a65d3e89611ef2fd2e852de25
- Power animation links schema: 9a96365364503ef225456aa66450f68f167a7ae9438f4c200d9b5a6108307107
- animation graph schema: 02df3c638fe9e7f1c58f2074654403c1509996e6945b2fd8f239c4802f93f911

## Decision

**PHASE 7E CLOSED / FROZEN.**

Reopen only for a demonstrated defect or an explicitly scoped extension. Cross-asset animation expansion belongs in Phase 7F rather than weakening this current-registry contract.