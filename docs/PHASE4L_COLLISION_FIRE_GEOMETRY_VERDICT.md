# Phase 4L Current-Cast Fire Gate / Local Collision Geometry Verdict

**Verdict:** PHASE 4L CURRENT-CAST FIRE GATE AND LOCAL COLLISION GEOMETRY ARE EVIDENCE-COMPLETE AND CLOSED FOR THE CURRENT PINNED BUILD.

## Build pin

- Brawlhalla PID during final acceptance: `12876`
- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- Gameplay pool: `646`
- Runtime gameplay classes: `815 / 815`

## Scope

Phase 4L authenticates two related but distinct pieces of current-build combat state:

1. the per-current-cast fire-complete gate used by `_-P17`; and
2. the current cast's local collision geometry, including PowerType geometry remapping for simultaneous/reused AoE slots.

It deliberately does **not** claim that the fire-complete gate is a generic "hitbox active" boolean, and it deliberately does **not** publish world-space AoE centers yet.

## Current-build semantic fields

| Semantic | Current field | Offset |
| --- | --- | ---: |
| current-cast fire-complete gate | `_-P17._-J4P` | `+0x50` |
| current cast index | `_-P17._-ME` | `+0xB4` |
| next cast/fire threshold | `_-P17._-K2K` | `+0xA0` |
| geometry remap | `PowerType._-p57` | `+0x4A0` |
| AoE radius X | `PowerType._-U6a` | `+0x358` |
| AoE radius Y | `PowerType._-H12` | `+0x350` |
| center offset X | `PowerType._-c2Y` | `+0x518` |
| center offset Y | `PowerType._-d4b` | `+0x510` |

## Fire-gate semantics

The current `_-P17` update path evaluates the fire transition when the simulation frame reaches `_-K2K`.

When `!_-J4P && current_frame >= _-K2K`, the current code executes the cast-fire/collision path, including `_-R5P`, `_-H3f`, the damage predicate and the collision query, then sets `_-J4P = true`.

If another cast follows, the same update may then increment `_-ME`, advance `_-K2K`, and reset `_-J4P = false` for the new cast.

Therefore:

> `_-J4P` is a **per-current-cast fire-complete gate**, not a generic persistent hitbox-active flag.

This distinction is live-proven. Non-final casts in `BaseNeutralCombo` fire and advance within one simulation update, so a frame-boundary observer normally sees the next cast with `J4P=false`. Final/non-advancing casts can leave `J4P=true` observable between simulation frames.

## Exact same-cast one-frame A/B proof

Final-bundle pre-fire capture:

`output/live/phase4l/final_bundle_fire_false.json`

SHA-256:

`72fb7f059c7c135263ca3893aa9a569f43575dfa8741c1fcbeb2b04a26d16005`

All `4 / 4` samples were identical:

```text
frame                 62179
Power                  BaseNeutral
PowerID                1
cast                   2
Damages                true
FireComplete           false
next threshold         62180
frames until threshold 1
geometry first slot    2
geometry count         1
slot 2 center          (+76,+4)
slot 2 radius          (45,33)
```

Final-bundle post-fire capture:

`output/live/phase4l/final_bundle_fire_true.json`

SHA-256:

`83c8277edfdfdf3876334efca237f0bb0ea7c59293e8555ec22701120e9f34fe`

All `4 / 4` samples were identical:

```text
frame                 62180
Power                  BaseNeutral
PowerID                1
cast                   2
Damages                true
FireComplete           true
next threshold         62180
frames until threshold 0
geometry first slot    2
geometry count         1
slot 2 center          (+76,+4)
slot 2 radius          (45,33)
```

The two observations differ by exactly one simulation frame. Power identity, cast index, damage capability and collision geometry are unchanged. The authenticated fire-complete gate alone transitions from false to true at the recovered threshold.

## PowerType geometry remap

Current source semantics:

```text
packed = (geometry_count << 16) | first_geometry_slot

_-M65(cast) = packed & 0xFFFF
_-p9(cast)  = packed >>> 16
```

When `PowerType._-p57 == null`, the current cast maps directly to one same-index geometry slot.

When `_-p57` exists, its per-cast packed value selects an arbitrary first slot plus a geometry count. This is the mechanism used for simultaneous/reused AoE geometry.

Current `PowerType` validation also explicitly permits geometry vector lengths to differ from cast count when `_-p57` exists. The Phase 4L decoder reproduces that split rather than assuming one geometry per cast.

## AVM2 Array / Atom authentication

The current `_-p57` object is an AIR `ArrayObject` whose dense storage was authenticated against the bundled Tamarin source and live memory.

Current build ArrayObject fields used by Phase 4L:

```text
native vptr RVA       0xD62EB0
dense AtomList data   +0x28
dense length          +0x30
denseStart            +0x38
denseUsed             +0x3C
logical length        +0x40
```

Current traced AtomList layout:

```text
smash cookie          +0x08
Atom entries          +0x10
Atom stride           8 bytes
```

The list cookie must satisfy the same current AIR smash-secret relation used by authenticated vectors.

AVM2 integer Atom encoding is pinned from the bundled Tamarin implementation:

```text
kIntptrType = 6
encoded     = (value << 3) | 6
decoded     = atom >> 3
```

A live `BaseNeutralCombo` `p57` entry was:

```text
Atom           0x0000000000100006
Decoded packed 0x00020000
First slot     0
Count          2
```

## Vector.<int> geometry layout

Current build `Vector.<int>` was authenticated live:

```text
native vptr RVA       0xD65270
backing pointer       +0x38
length                +0x48
backing smash cookie  +0x00
signed i32 values     +0x04
stride                4 bytes
```

The Phase 4L decoder requires exact native identity, bounded length, readable backing, valid smash cookie and in-range remapped slots before exposing geometry.

## Remapped simultaneous-AoE proof

Canonical capture:

`output/live/phase4l/combo_geometry_frozen.json`

SHA-256:

`3a75193be1ff42d8795cfb802103bcb650e42a8c0a3ce66cb983f3bf8c82a512`

All `4 / 4` samples were identical for `BaseNeutralCombo` PowerID `2`, cast `0`:

```text
p57 first slot = 0
p57 count      = 2

slot 0:
  center (+51,-8)
  radius (22,37)

slot 1:
  center (+74,-29)
  radius (37,36)
```

The live `p57` Array contains six entries for the six combo casts, and each entry decodes to the same packed `0x00020000`, so the same two simultaneous geometry slots are intentionally reused by all six casts.

## Production Rust decoder

`ActivePowerSnapshot` now additionally publishes:

```text
cast_fire_complete
collision_geometry_status
collision_geometry_first_slot
collision_geometry_count
collision_geometry[]
```

Each geometry item contains:

```text
geometry_slot
center_offset_x
center_offset_y
radius_x
radius_y
```

The production validation check is:

`phase4l_current_cast_fire_gate_and_collision_geometry`

Geometry is an optional validated overlay. Unsupported or structurally invalid geometry does not erase already-authenticated Power identity, timing, source-Power or damage semantics.

The snapshot schema remains strict with `additionalProperties: false` and now includes a bounded `power_collision_geometry` definition.

## Fail-closed regressions

Phase 4L adds deterministic coverage for:

- direct no-remap `cast -> same-index geometry`;
- dense `p57` ArrayObject with tagged integer Atom remap;
- simultaneous two-slot collision geometry;
- malformed `p57` AtomList smash cookie rejection.

No unvalidated pointer or remap span is published as geometry.

## Self-healing CE manifest

Fresh canonical Phase 4L bundle:

`output/ce/phase4l_rebind_final/`

Result:

- rebind: `9 / 9` PASS
- runtime classes: `815 / 815`
- semantic symbols: `66`
- new Collision symbols: `4`

Collision symbols:

```text
local.active_power_cast_fire_complete
local.active_power_collision_geometry_first_slot
local.active_power_collision_geometry_count
local.active_power_collision_geometry
```

Canonical manifest SHA-256:

`26927db8d62de200ff0053cbfc436124d5ce703ac481145f3ed0fc878716597a`

Canonical table SHA-256:

`f974f75495af52da64808917e199458ecf86ea51d68c1cf5b70feb408498110c`

## Real installed Cheat Engine acceptance

The generated Phase 4L table was loaded in the installed Cheat Engine against live PID `12876`.

No Lua syntax/runtime error occurred. The dashboard remained:

`Status: VALID / soft-healed current epoch`

On frame `62179` it independently displayed:

```text
Active Power: BaseNeutral (PowerID 1)
Active Cast: index 2
Power Semantics: SourcePowerID 1    Damages yes
Power Timing: ... next 62180 (1f) ...
Power Collision: FireComplete no    AoE x1    #2 C(76,4) R(45,33)
Mode: READ ONLY / no write or freeze code
```

After exactly one Training Mode frame step to frame `62180`, the same table independently displayed:

```text
Active Power: BaseNeutral (PowerID 1)
Active Cast: index 2
Power Semantics: SourcePowerID 1    Damages yes
Power Timing: ... next 62180 (0f) ...
Power Collision: FireComplete yes    AoE x1    #2 C(76,4) R(45,33)
Mode: READ ONLY / no write or freeze code
```

The geometry remained constant while the fire gate transitioned.

## Quality gate

After the Rust, schema, manifest and CE integration changes:

- `cargo fmt -- --check`: PASS
- `cargo check`: PASS
- Rust tests: `355 / 355` PASS
- schema/integration tests: `84 / 84` PASS
- combined tests: `439 / 439` PASS
- `cargo clippy -- -D warnings`: PASS
- `cargo build`: PASS

## Machine-readable closure evidence

`output/live/phase4l/phase4l_evidence.json`

SHA-256:

`8b99ea6733f3affd9c0d4debed21eca303b0510bcf347b1113de113662a4c454`

The evidence generator independently asserts the same-cast one-frame false/true boundary, unchanged collision geometry, remapped two-AoE `p57` case, 66-symbol read-only manifest and fresh 9/9 rebind.

## Read-only boundary

Phase 4L adds observation only. The generated CE table still contains no process-memory writes, Auto Assembler, debugger control, code injection or freeze records.

Training Mode Frame Step and local input were used only to create deterministic evidence frames.

## Deliberate boundary for Phase 4M

Phase 4L publishes **local Power collision geometry**, not final world-space collision rectangles/ellipses.

The current `_-P17._-L28` path selects different source-anchor calculations according to `PowerType._-A3W`, including Entity-position and runtime Point-based branches. Mirroring/facing and source/target position flags also participate.

Those branches must be authenticated independently before a world-space collision center is published.

## Closure

**PHASE 4L CURRENT-CAST FIRE GATE AND LOCAL COLLISION GEOMETRY ARE CLOSED FOR THE CURRENT PINNED BUILD.**

The dumper and generated self-healing CE consumer can now recover the exact per-cast fire-complete gate and bounded current-cast collision geometry, including simultaneous/reused AoE slots selected through the current `p57` remap semantics.
