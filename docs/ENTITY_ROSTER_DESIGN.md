# Entity / Roster / Local-Player Design

**Status**: design only (Phase 3A)

## 1. GameType discovery strategies (ranked)

| Rank | Strategy | Route | Notes |
|---|---|---|---|
| A | runtime class/traits route | QName -> ClassClosure -> Traits -> instance/static slots | preferred long-term; requires validated Tamarin pins |
| B | known Entity -> Game | `Entity + 0x518 -> GameType`, then validate `localPlayer`/`entities` | strong graph-consistency; needs an initial Entity |
| C | roster/session historical roots | historical runtime/session anchors | only when fingerprint + independent validations support them |
| D | read-only bounded heap scan | readable committed regions, plausible vtable, Entity fingerprint, Game relation, IDs, damage | fallback only; strict byte/time limits; never scan executable/guard regions needlessly |

## 2. Static graph (preferred once a GameType exists)

```
GameType + 0x550 -> entities : Vector.<Entity>
GameType + 0x5D0 -> localPlayer : Entity
```

## 3. Vector layout candidates

Historical Tamarin hints (explicitly candidate, never hardcoded):

| Field | Offset (candidate) |
|---|---|
| data pointer | +0x18 |
| length | +0x20 |
| capacity | +0x24 |

If the vector layout is unknown, the system reports **`RosterLayoutUnverified`**
instead of fabricating an empty roster.

## 4. Roster validation rules

- `length <= capacity`
- `length` within a configurable roster bound (a sane limit, not a magic number)
- data pointer readable when `length > 0`
- element pointers canonical/readable
- elements pass `EntityValidator`
- localPlayer appears among the elements
- all accepted Entities point to the same GameType

## 5. Local-player validation

`GameType.localPlayer` must appear exactly once in the validated roster and
pass Entity validation (`confirmed_for_snapshot`). A localPlayer that no
longer belongs to the roster drives the state machine to `Stale`.
