# Runtime Validation Rules

**Module**: `src/live_design/validation.rs`
**Status**: implemented in Phase 3A (pure scoring over `FakeMemory`)

## 1. Validation hierarchy

### Level 0 — module validation
- `RVA < module size`
- `module base + RVA` does not overflow
- result lies inside the module image
- target page readable

### Level 1 — pointer validation
- non-null
- canonical x64 user-mode address (<= 2^48 - 1)
- 8-byte aligned when appropriate
- target region committed and readable
- `address + required span` does not overflow

### Level 2 — vtable validation
- read `object[0]`
- vtable pointer canonical
- vtable points into the expected module image or an approved
  executable/read-only region
- first required vtable entries point into executable module regions
- a historical vtable RVA is **supporting evidence only** — never required
  on an unknown build

### Level 3 — structure validation
- several independent fields readable and coherent (IDs, team, damage, game
  back-reference)

### Level 4 — relationship validation
- `Entity.Game` -> the same `GameType` for all roster members
- `GameType.localPlayer` -> an Entity inside `GameType.entities`
- `CameraController.Game` -> the same `GameType`
- Entity IDs distinct where expected
- localPlayer pointer appears exactly once in the roster

### Level 5 — temporal validation
- values remain coherent across multiple read snapshots within one match
  epoch; an epoch mismatch invalidates the cache

## 2. EntityValidator checks

| Check | Offset | Notes |
|---|---|---|
| object_span_readable | base..+0x640 | instance size 0x638 + slack |
| vtable_plausible | +0x0 | into an executable region |
| game_pointer_readable | +0x518 | 8-byte pointer |
| player_id_readable | +0x170 | |
| entity_id_readable | +0x25C | |
| team_index_readable | +0x1B0 | |
| damage_finite_double | +0x5D8 | NaN/Inf fails |
| game_relation_consistent | +0x518 | equals the validated GameType |
| appears_in_roster | — | when the roster is available |

## 3. Statuses and scoring

- span unreadable -> `unreadable`
- vtable implausible -> `stale`
- game relation inconsistent -> `rejected`
- all checks pass + in roster -> `confirmed_for_snapshot`
- all checks pass, no roster -> `high_confidence`
- exactly one soft failure -> `candidate` (medium)
- multiple failures -> `stale`

**Supporting evidence is never identity proof**: `damage` in [0,1000] or a
small `playerID` may raise confidence but never confirm an object.

## 4. Evidence model

Every runtime fact carries:

```json
{
  "name": "", "address": "", "category": "",
  "sources": ["static_as3", "direct_abc", "historical_tamarin",
              "stable_user_reference", "message_reference", "runtime_read",
              "cross_object_relationship", "temporal_observation"],
  "status": "", "confidence": "",
  "checks": [{"check": "", "result": "pass|fail|unknown", "evidence": ""}],
  "epoch": {}, "notes": []
}
```

No field becomes `confirmed` from a single source. Schemas:
`schemas/runtime_candidate.schema.json`, `schemas/runtime_validation.schema.json`.

## 5. Position-field interpretation

`Entity.posX` (0x23C) and `posY` (0x238) are statically `uint`. The raw u32 is
**not** assumed to be IEEE754. The design records four candidate readings per
snapshot — raw u32, signed i32, f32 bit-reinterpretation, fixed-point — and
promotes an interpretation only after observed movement correlation
(stand still / move horizontally / jump / return / compare local vs remote).
