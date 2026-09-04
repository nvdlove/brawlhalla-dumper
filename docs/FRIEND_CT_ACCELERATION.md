# Friend CT Acceleration Map

## Source

- File: `D:\projects\games\bh\Brawlhalla.CT`
- SHA-256: `2e0c41ddea23f6e46f8010c54766a4c6c8b909d93918456c3991cd7eebe5c26b`
- Size: 1,796,260 bytes
- Table metadata: build 2026-08-07, Player `§_-K6t§`, generator `tools/build_brawlhalla_ct.py v80`
- Inventory: 2,861 entries; 2,475 address rows; 2,377 pointer-chain rows; 258 AA/Lua entries; ~170 KiB root Lua.

## Trust Model

The CT is a high-value semantic lead corpus. Names, old offsets, changelog notes, and pointer relationships are used to select current-build targets quickly. The CT is **not** an address authority: every promoted field must be remapped through the current SWF/ABC layout and, where runtime-visible, pass the dumper's current-build structural/live validation.

Security review of the table text found no URL/network calls, process spawning, downloader behavior, or DLL-injection primitives. It is not read-only, however: optional scripts contain game-memory writes. The project therefore mines the XML/Lua statically and does not execute the friend table as part of validation.

## Current-Build Semantic Crosswalk

| Semantic lead from CT | Friend CT offset | Current build field | Current offset | Status |
|---|---:|---|---:|---|
| TargetMethod | `0x020` | `PowerType._-A3W` | `0x020` | current ABC confirmed |
| UseCollisionAsTargetPos | `0x064` | `PowerType._-22H` | `0x068` | loader + ABC confirmed |
| MirrorImpulseOffset | `0x0C0` | `PowerType._-yf` | `0x0C4` | loader + ABC confirmed |
| MirrorOffsetCenter | `0x24C` | `PowerType._-p1V` | `0x254` | loader + ABC confirmed |
| ForcePowerFacing | `0x28C` | `PowerType._-Y3Q` | `0x294` | loader + ABC confirmed |
| ComboUseSameTargetPos | `0x2AC` | `PowerType._-w37` | `0x2B4` | loader + ABC confirmed |
| ComboUseTargetAsSource | historical semantic lead | `PowerType._-z4o` | `0x1AC` | loader + ABC confirmed |
| ComboUseSameSourcePos | historical semantic lead | `PowerType._-w7` | `0x1B4` | loader + ABC confirmed |
| PowerName | `0x338` | `PowerType._-b4t` | `0x340` | current ABC confirmed |
| AoERadiusY | `0x348` | `PowerType._-H12` | `0x350` | Phase 4L confirmed |
| AoERadiusX | `0x350` | `PowerType._-U6a` | `0x358` | Phase 4L confirmed |
| BGPowerOnFire | `0x4A8` | `PowerType._-J5S` | `0x4B0` | loader + ABC confirmed |
| CenterOffsetY | `0x508` | `PowerType._-d4b` | `0x510` | Phase 4L confirmed |
| CenterOffsetX | `0x510` | `PowerType._-c2Y` | `0x518` | Phase 4L confirmed |
| Power.CastOrigin | `P17+0xC8` | `_-P17._-M5t : Point` | `0xC8` | current ABC + live confirmed |
| Power.InitialCastOrigin | `P17+0xD8` | `_-P17._-23R : Point` | `0xD8` | current ABC/source confirmed |
| Power.FacingLeft | `P17+0x28` | `_-P17._-b27 : Boolean` | `0x28` | current ABC + live confirmed |

Current SWF analysis backing this crosswalk is `output/scratch/friend_ct_accel_swf_analysis.json` and resolves 815 classes from the pinned gameplay SWF.

## Immediate Acceleration Results

The CT labels materially shortened Phase 4M source analysis. In particular, the old `CastOrigin`, `InitialCastOrigin`, and facing labels pointed directly to current `M5t`, `23R`, and `b27`, while the PowerType names exposed the current source-position and mirroring controls. Current `_ -P17._-L28` source then provided the exact world-placement branch table.

The same workflow should be reused for future phases:

`CT semantic name -> current loader slug -> current ABC offset -> source call sites -> live structural proof -> promote to dumper`

High-value next leads are combo source/target propagation, facing/mirroring overrides, input/raw-keyboard state, PowerType frame data, runtime hitbox vectors, camera internals, and item/projectile state. Historical CT offsets must never be copied without the current-build remap step.
## Phase 4N acceleration result

The CT semantic labels were used as search seeds for Power source/target propagation. Current offsets were re-derived from the pinned SWF/ABC rather than copied. This reduced Phase 4N discovery to a semantic crosswalk plus targeted validation.

An authenticated revisit of all `3709` known PowerType instances produced `output/live/phase4n/nondefault_power_catalog.json` (SHA-256 `617497be3aac87baf53afb246931e20072eec7733a261cac09f4ffea1121ac14`) and enumerated exactly which current Powers exercise each propagation flag. That catalog eliminated blind live-move hunting and provided the rare-mode coverage policy used by the Phase 4N verdict.
