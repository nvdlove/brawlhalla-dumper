# Build 26796548 offset update (gameplay ABC `8771a971`)

Status: **statically derived, pending a live Training Room pass.** Every offset
below was recovered from the shipped gameplay ABC and agrees across three
independent alignment chains. None of them is marked live-validated until
`ce-rebind` passes against the running game.

## Build identity

| Artifact | SHA-256 |
|---|---|
| Gameplay ABC (`BrawlhallaAir.swf`, tag 72) | `8771a9711717d9a3b32afd0c2f6424fd945ae235c012df87752361690d423e82` |
| `BrawlhallaAir.swf` | `39fcd81cdc85898e56066bb1e0059f25e31b66f6aca37f6c4d5292c908adbbf6` |
| `Game.swz` | `80265c78d6953ca1a52227c656cac82d33118161d6d43838de34212619074a5b` |
| `Brawlhalla.exe` | `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f` |
| `Adobe AIR.dll` | `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4` (unchanged) |

Steam buildid `26796548`. ABC 16/46, 860 classes. Live gameplay pool index **670**
(668 is now a BattlePass popup pool). Adobe AIR is byte-identical, so the
Tamarin runtime, MultinameTraitsHashtable and Traits layouts carry over.

## Method

1. `tools/rebind/run_rebind.ps1` extracts the ABC from `BrawlhallaAir.swf`,
   analyzes it, decompiles it with FFDec and line-aligns `Entity` against the
   ada232 and legacy ee6e68 sources (two chains).
2. The previous live-validated build (25942757) was decompiled from its packaged
   ABC and every one of the 112 CE recipes was translated field-by-field
   25942757 → 8771a971 (third chain): scrambled names through alignment votes,
   real names by name, each step's class taken from the previous field's
   declared type.
3. Fields the voter cannot see (real-named `aaGame` backrefs, interface-typed
   position store) were resolved by declared type, which is unique in each class.

All three chains agree on every Entity field. 102 distinct recipe fields were
checked: 26 moved, 74 unchanged, the remaining 2 (keyboard masks) resolved once
the case-colliding FFDec source file was located.

## What moved

Only the Entity u32/atom layout and two GameType bitfields changed. PowerType,
ActivePower `_-O4h`, PowerHandler `_-t2E`, InputController `_-02v`, keyboard
`_-x3N`, GameSettings `_-r1M`, ItemType, ScoringType, GameStats and
CameraController `_-t4Q` kept every offset the dumper reads (1.0 vote confidence).

| Entity semantic | 25942757 | **8771a971** |
|---|---|---|
| team_id | `0x1B4` | **`0x198`** |
| position_x_register / position_y_register | `0x2C` / `0x64` | **`0x19C` / `0x3C`** |
| position_store (interface `_-C1r`, impl `_-43w`, vector `+0x20`) | `0x430` | **`0x2E0`** |
| velocity_x_register / velocity_y_register | `0x164` / `0x38` | **`0x15C` / `0x2CC`** |
| state_id / entity_id | `0x25C` / `0x260` | **`0x254` / `0x258`** |
| air_jumps_encoded / air_jump_xor_key | `0x2A4` / `0x1F8` | **`0x29C` / `0x24`** |
| stun_start_ms / stun_duration_ms | `0x1B8` / `0x1BC` | **`0x1A0` / `0x1A4`** |
| stunned_encoded | `0x1CC` | **`0x1F4`** |
| facing_left_encoded / airborne_encoded | `0x1D8` / `0x2D4` | **`0x234` / `0x20`** |
| dodge_active / dodge_type / dodge_direction | `0x238` / `0x26C` / `0x278` | **`0x58` / `0x268` / `0x274`** |
| dashing / dash_running / dash_jumping / post_dash | `0xE0`/`0xE4`/`0xE8`/`0x8C` | **`0xD0`/`0xD4`/`0xD8`/`0x7C`** |
| dash_id / wall_slide / fast_falling / dodge_locked | `0x298`/`0x15C`/`0x138`/`0x178` | **`0x294`/`0x148`/`0x1E4`/`0x150`** |
| collision_origin x / y | `0x144` / `0x2D0` | **`0x2C` / `0x54`** |
| move_lock u1z / s61 / r3s, post_dash_start | `0x34`/`0x78`/`0x90`, `0x1A8` | **`0x28`/`0x68`/`0x80`, `0x18C`** |
| input_controller | `0x380` | **`0x388`** |
| damage, game_stats, power_handler, graphics, GameType backref | `0x5D8`, `0x448`, `0x4C8`, `0x440`, `0x518` | unchanged |

| GameType | 25942757 | **8771a971** |
|---|---|---|
| secondary_state_flags / state_flags | `0x214` / `0x218` | **`0x218` / `0x21C`** |
| settings, roster, local Entity, camera, clocks, clock mode | — | unchanged |

`stun_duration_ms` was mis-voted by one chain (both stun fields mapped to
`_-46g`); the source shows the same `start + duration < t` / `duration = 300`
pattern as every earlier build, which places it at `_-D3z@0x1A4`.

## Defects fixed in the previous re-pin

The previous attempt cloned the 25942757 layout into this build. That produced:

- position / velocity / screen projection reading garbage (store at `0x430`);
- `entity_id` reading 0 and `state_id` reading values ≥ 41 from wrong slots —
  the state cap had been raised 9 → 63 to admit them. Restored to **9**: the
  current source only ever assigns state literals 0, 2, 3, 6, 7, 8, 9;
- the InputController pinned as `_-I4k` (a 0x70 class that happens to sit at
  `Entity+0x380`) instead of `_-02v` at `0x388`, and the keyboard as `_-x1x`
  instead of `_-x3N`;
- the CE table embedding gameplay pool `646` for this build instead of `670`;
- active-power recipes published as `confirmed_live` from a compile-time
  constant meant for the two historical builds;
- the CE manifest schema not knowing this build at all, and the snapshot schema
  binding this build's provenance to 25942757 offsets.

Each build now has its own exact-hash schema branch; cross-build provenance is
rejected in both directions.

## Verification

```powershell
cargo test --offline --release --bin brawlhalla-dumper --test schema_validation
cargo build --offline --release
```

417 Rust tests and 173 schema/integration tests pass. New regressions pin the
derived Entity slots, slot uniqueness and pool bounds, the moved GameType flags,
the corrected InputController/keyboard classes, pool 670 in the generated CT,
and both directions of cross-build schema rejection.

## Remaining live step

Start Brawlhalla in Training Room and run:

```powershell
cargo run --release --bin brawlhalla-dumper -- ce-rebind --out-dir output/ce/current --pool-index 670 --max-scan-mib 1024 --pretty
```

The pipeline is fail-closed: any offset above that does not hold in the running
process is rejected rather than published.
