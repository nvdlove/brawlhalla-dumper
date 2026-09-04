# Stable-Reference Validation Plan

**Source**: `references/stable.txt` (user-provided, not yet live-verified)
**Status**: experiment design only (Phase 3A)

Static comparison status today (from `output/reference_comparison.json`):

| Ref | Static candidate | Status |
|---|---|---|
| 0x5D8 | `Entity.damage` | static_match / high |
| 0x490 | `Entity.prevGroundPlatform` | semantic_alias_candidate / medium |
| 0x4C0 | `Entity.inputHandler` | **conflict** with user label `VisualBase` |
| 0x3E8 | `Entity.loadouts` | **conflict** with user label `HeroType/Legend` |

Conflicts are preserved, not erased. Phase 3B resolves them empirically.

## 1. Damage — 0x5D8

Experiment: training/offline match; capture at 0 damage; receive damage;
capture again; reset/respawn; repeat across at least 3 fresh process or match
epochs.

Acceptance: finite double; changes with displayed damage; same offset for
multiple Entities; resets coherently.

## 2. Current floor / platform — 0x490 vs 0x488

Static: `0x488 groundPlatform`, `0x490 prevGroundPlatform`. User label for
0x490: `CurrentFloorPtr/Platform`.

Experiment: stand on platform; jump; land on same platform; move to a
different platform; walk off edge; respawn. Record both pointers every
snapshot. Determine empirically whether 0x488 = current / 0x490 = previous, or
another runtime semantic exists. The user label does not automatically win.

## 3. VisualBase — 0x4C0

Static: `Entity.inputHandler:InputPowerHandler`. User label: `VisualBase`.

Experiment: pointer/vtable identity; object class evidence; lifetime relative
to the Entity; whether it changes with control/input state; whether it behaves
like a display/visual object.

Until proven: status remains **semantic_conflict**.

## 4. HeroType / Legend — 0x3E8

Static: `Entity.loadouts:Vector.<Loadout>`. User label: `HeroType/Legend
pointer`.

Experiment: validate whether the object is vector-like; read candidate
length/data only after vector layout validation; compare across
legends/loadouts.

Not called a direct HeroType pointer unless live evidence demonstrates it.
