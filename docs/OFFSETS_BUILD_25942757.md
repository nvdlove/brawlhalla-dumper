# Brawlhalla Offsets — Build 25942757

> Measured against a live process on this exact build. Every row below was read
> from the running game; rows that are known **dead** are listed separately at the
> end so nobody re-adopts them.

## Build identity

| Field | Value |
|---|---|
| buildid | `25942757` |
| Gameplay ABC SHA-256 | `7d308423eaebcc82dfdda4ecc0e57d3abe78569534023aa7f9d776f626356db9` |
| Game SWZ SHA-256 | `1c05aabcb2eb05eb3722d8a2dd5681e0d22b3dffb2945b483a7acf90bbc99e6a` |
| ABC version | `16/46` |
| class count | `854` |

Profile: `entity_layout_profile.json` (status: `live_validated`, read-only, no epoch-local addresses).

## What moved since the previous build (`legacy_ee6e68`)

| Item | Old | **New** |
|---|---|---|
| Entity qname | `_-C1c` | **`Entity`** |
| GameType qname | `_-76G` | **`_-h3U`** |
| GameType roster (`Vector.<Entity>`) | `0x580` | **`0x598`** |
| GameType local Entity | `0x600` | **`0x620`** |
| Entity instance size | — | **`0x638`** (1592 bytes) |

Anyone still using `0x580` / `0x600` is reading the wrong slots. This is the single
most common cause of "it binds but sees no entities".

## Entity layout

| Field | Value |
|---|---|
| qname | `Entity` (legacy `_-C1c`, prev `_-T13`) |
| class index | `157` |
| instance size | `0x638` |
| u32 pool | start `0x20`, count `175` |
| atom pool | start `0x2E0`, count `72` |
| double pool | start `0x520`, count `35` |

### Entity fields (38 resolved, two-chain agreement 37/38)

| Semantic | Offset | Type | New name | Prev name |
|---|---|---|---|---|
| `position_x_register` | `0x2C` | uint | `_-11W` | `_-K6A` |
| `move_lock_u1z_encoded` | `0x34` | uint | `_-23G` | `_-d5x` |
| `velocity_y_register` | `0x38` | uint | `_-P5S` | `_-q3w` |
| `position_y_register` | `0x64` | uint | `_-75K` | `_-4t` |
| `move_lock_s61` | `0x78` | Boolean | `_-P4K` | `_-71j` |
| `post_dash` | `0x8C` | Boolean | `_-M3V` | `_-G45` |
| `move_lock_r3s` | `0x90` | Boolean | `_-u55` | `_-KT` |
| `dashing` | `0xE0` | Boolean | `_-P50` | `_-f1e` |
| `dash_running` | `0xE4` | Boolean | `_-w47` | `_-H4c` |
| `dash_jumping` | `0xE8` | Boolean | `_-no` | `_-v5p` |
| `fast_falling_encoded` | `0x138` | uint | `_-4V` | `_-X4U` |
| `collision_origin_x_register` | `0x144` | uint | `_-M43` | `_-92C` |
| `wall_slide_state` | `0x15C` | uint | `_-r51` | `_-P5i` |
| `velocity_x_register` | `0x164` | uint | `_-v1D` | `_-j17` |
| `dodge_locked_encoded` | `0x178` | uint | `_-l4c` | `_-K2x` |
| `post_dash_start_ms` | `0x1A8` | uint | `_-26T` | `_-P47` |
| `team_id` | `0x1B4` | uint | `_-25G` | `_-L4W` |
| `stun_start_ms` | `0x1B8` | uint | `_-u4B` | `_-R5y` |
| `stun_duration_ms` | `0x1BC` | uint | `_-v3y` | `_-Q4d` |
| `stunned_encoded` | `0x1CC` | uint | `_-H5X` | `_-U67` |
| `facing_left_encoded` | `0x1D8` | uint | `_-i3X` | `_-c5f` |
| `air_jump_xor_key` | `0x1F8` | uint | `_-ef` | `_-e5z` |
| `dodge_active_encoded` | `0x238` | uint | `_-y1o` | `_-23y` |
| `state_id` | `0x25C` | uint | `_-65w` | `_-S2E` |
| `entity_id` | `0x260` | uint | `_-11` | `_-H4y` |
| `dodge_type_id` | `0x26C` | uint | `_-Q42` | `_-X4z` |
| `dodge_direction_mask` | `0x278` | uint | `_-O5C` | `_-Q3y` |
| `dash_id` | `0x298` | uint | `_-L3a` | `_-S4n` |
| `air_jumps_encoded` | `0x2A4` | uint | `_-3j` | `_-N1e` |
| `collision_origin_y_register` | `0x2D0` | uint | `_-E3d` | `_-I1p` |
| `airborne_encoded` | `0x2D4` | uint | `_-j5M` | `_-L1M` |
| `input_controller` | `0x380` | _-i4Z | `_-R5q` | `_-S5Z` |
| `position_store` | `0x430` | _-N5C | `_-Z2G` | `_-m3x` |
| `graphics_wrapper` | `0x440` | _-Q1J | `_-Vh` | `_-d4u` |
| `game_stats` | `0x448` | GameStats | `_-K53` | `_-n3v` |
| `power_handler` | `0x4C8` | _-F5N | `_-Kc` | `_-33w` |
| `game_backref` | `0x518` | _-h3U | `_-N1k` | `_-B3k` |
| `damage` | `0x5D8` | Number | `_-W22` | `_-U4c` |

## Subobjects hanging off Entity

| Role | Class | Entity offset |
|---|---|---|
| `position_store` | `_-N5C` | `0x430` |
| `game_stats` | `GameStats` | `0x448` |
| `power_handler` | `_-F5N` | `0x4C8` |
| `input_controller` | `_-i4Z` | `0x380` |
| `graphics_wrapper` | `_-Q1J` | `0x440` |
| `game_backref` | `_-h3U` | `0x518` |

## InputController (`_-i4Z`, entity `0x380`, size `0xA8`)

| Meaning | Offset |
|---|---|
| cooked input mask | `0x54` |
| committed mask | `0x3C` |
| device | `0x40` |
| player backref | `0x60` |
| game backref | `0xA0` |

## HeroType (entity `0x3E0`, size `0x1D0`)

| Field | Offset | Type |
|---|---|---|
| `mWeapon2SourceCostume` | `0x68` | CostumeType |
| `mWeapon1SourceCostume` | `0x70` | CostumeType |
| `mSpecialPower2_Forward` | `0x80` | String |
| `mSpecialPower2_Down` | `0x88` | String |
| `mSpecialPower2` | `0x90` | String |
| `mSpecialPower1_Forward` | `0x98` | String |
| `mSpecialPower1_Down` | `0xA0` | String |
| `mSpecialPower1` | `0xA8` | String |
| `mHeroName` | `0x120` | String |
| `mDisplayName` | `0x128` | String |
| `mCostumeName` | `0x140` | String |
| `mBaseWeapon2` | `0x198` | String |
| `mBaseWeapon1` | `0x1A0` | String |

## Roots discovered this session (not in the old profile)

| Meaning | Location | Evidence |
|---|---|---|
| **CameraController** | `GameType + 0x660` | live: screen `1276x601` = client size; rect x tracked the action (−297.6 → −296.7 → −453.0) |
| Stage collision manager | `GameType + 0x6E0` | hard floor at y=400, bounds x[0,1760], static=6 dynamic=1 |

`GameType + 0x6B8` (the previously documented stage slot) is **wrong** on this build.

## Adobe AIR module RVAs

Base = `Adobe AIR.dll`. Verified by reading the live vtable of a known object.

| Symbol | RVA | Status |
|---|---|---|
| ScriptObject C++ vtable | `0xD43BE0` | **verified** |
| NumberVector vtable | `0xD657B0` | verified |
| IntVector vtable | `0xD65270` | verified |
| ArrayObject vtable | `0xD62EB0` | verified |
| VectorSmashSecret | `0x120B710` | verified |
| ObjectVector vtable | `0xD65210` | **PHANTOM — 0 hits, do not use** |
| Rectangle C++ vtable | `0xED9D68` | **STALE — no object references it** |
| Point C++ vtable | `0xEDF4D8` | **STALE** |

Note: `GameType`'s own vtable is just the generic ScriptObject vtable, so "scan for the
GameType vtable" is not a usable discovery strategy on this build — it matches every
script object in the process.

## AS3 container layouts

| Container | Layout |
|---|---|
| Vector (generic) | data `+0x38`, length `+0x40`, entries begin at `data + 0x10`, each atom tagged `ptr \| 1` |
| IntVector | values at `backing + 0x04` |
| NumberVector | values at `backing + 0x08` |
| vector cookie | `backing + 0` == `secret ^ length` |

## Active power geometry (verified chain)

| Step | Offset |
|---|---|
| Entity -> power handler | `entity + 0x4C8` |
| handler -> active power | `handler + 0xE8` |
| -> PowerType | `power + 0xE8` |
| cast index | `+0xB4` |
| `fire_complete` (recovery flag) | `+0x50` |
| `facing_left` | `+0x28` |
| frame fields | `+0x74`, `+0x7C`, `+0xA0` |
| AOE radius X / Y | `+0x358` / `+0x350` |
| shape centre X / Y | `+0x518` / `+0x510` |
| geometry remap array | `+0x4A0` |

Hitboxes are **ellipses** (normalised-distance test), not AABBs. Treating them as
boxes over-reports corner hits.

## Measured world constants

| Constant | Value | Source |
|---|---|---|
| tick rate | ~60-63 fps (16.0 ms/frame) | measured from `start_frame` deltas |
| `PLAYER_FRAME_SCALE` | `0.384` | engine |
| gravity | `3.75` per tick² (frame-scaled `1.44`) | engine |
| ground / air friction | `2.5` / `1.2` | engine |
| run speed | `30` | engine |
| body box | `48 x 120` (half `24` / `60`), centre `y − 60` | engine |
| axis convention | `+X` right, **`+Y` down** | verified: fighters stand at y≈399, floor 400 |

## Known-dead offsets (do NOT use)

| What | Where | Why |
|---|---|---|
| GameSettings chain for scoring id | `GameType+0x540 -> +0x58 -> +0x8C` | unreadable on this build; a Training-Mode gate built on it always fails |
| ObjectVector vtable | AIR `+0xD65210` | phantom constant |
| Rectangle / Point vtables | AIR `+0xED9D68` / `+0xEDF4D8` | no live object carries them |
| GameType local entity | `+0x600` | moved to `0x620` |
| GameType roster | `+0x580` | moved to `0x598` |
| Stage collision manager | `+0x6B8` | moved to `+0x6E0` |

## How to re-verify after a patch

Re-derive offsets statically with `tools/rebind/run_rebind.ps1`, then confirm them
against the running game from Training Room:

```powershell
cargo run --release --bin brawlhalla-dumper -- ce-rebind --out-dir output/ce/current --pool-index <pool> --max-scan-mib 1024 --pretty
```

If a snapshot reports a roster but no entities, the consumer is on the old
`0x580` / `0x600` roots.
