# Phase 4N - Power Source/Target Propagation Verdict

## Verdict

**CLOSED for the pinned current build.**

Phase 4N recovers and validates how primary and background `_-P17` Power instances carry source/target positions and PowerType propagation/facing controls across chained casts. Common reachable semantics are frozen-frame live-proven 4/4. Rare current-build modes are source-proven and exhaustively cataloged across all authenticated PowerType instances.

## Pinned build

- Brawlhalla PID at acceptance: `12876`
- Brawlhalla.exe SHA-256: `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f`
- Adobe AIR.dll SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- AIR PE timestamp: `0x66D58B62`
- Runtime gameplay classes: `815 / 815`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Current-build semantic map

| Semantic | Current field | Offset |
|---|---|---:|
| Initial/source cast origin | `_-P17._-23R` | `+0xD8` |
| Current/inherited target origin | `_-P17._-M5t` | `+0xC8` |
| UseCollisionAsTargetPos | `PowerType._-22H` | `+0x68` |
| MirrorImpulseOffset | `PowerType._-yf` | `+0xC4` |
| ComboUseTargetAsSource | `PowerType._-z4o` | `+0x1AC` |
| ComboUseSameSourcePos | `PowerType._-w7` | `+0x1B4` |
| MirrorOffsetCenter | `PowerType._-p1V` | `+0x254` |
| ForcePowerFacing | `PowerType._-Y3Q` | `+0x294` |
| ComboUseSameTargetPos | `PowerType._-w37` | `+0x2B4` |
| Background Power collection | `_-F5q._-T4J` | `+0xE0` |
| Primary active Power | `_-F5q._-x1u` | `+0xE8` |

The friend-supplied `Brawlhalla.CT` was used as a semantic-name accelerator. Its historical labels were **not** accepted as current offsets. Each current field above was re-resolved against the pinned SWF/ABC/runtime layout and then validated independently.

## Source semantics

Current decompiled source establishes:

- `ComboUseTargetAsSource`: a child Power receives the prior target position as its source/`23R` origin.
- `ComboUseSameSourcePos`: a child Power receives the prior source position as `23R`.
- `UseCollisionAsTargetPos`: collision/contact-result paths feed target-position/`M5t` state when enabled.
- `MirrorImpulseOffset` with `MirrorOffsetCenter`: changes the X-side decision used for impulse placement.
- `ForcePowerFacing`: a nonzero value directly overrides render `scaleX`.
- `ComboUseSameTargetPos` modes:
  - mode `1`: preserve inherited full `M5t`.
  - mode `2`: replace `M5t.y` with `23R.y`.
  - mode `3`: replace `M5t.x` with `23R.x`.
  - mode `4`: replace `M5t.y` with the current Entity target/contact-Y register.

Mode `2` is implemented in source but is unused by every authenticated PowerType in this pinned build.

## Exhaustive PowerType catalog

`output/live/phase4n/nondefault_power_catalog.json`

SHA-256: `617497be3aac87baf53afb246931e20072eec7733a261cac09f4ffea1121ac14`

- Authenticated PowerTypes revisited: `3709 / 3709`
- PowerTypes with at least one non-default Phase 4N field: `520`
- `UseCollisionAsTargetPos=true`: `60`
- `MirrorImpulseOffset=true`: `94`
- `ComboUseTargetAsSource=true`: `26`
- `ComboUseSameSourcePos=true`: `15`
- `ComboUseSameTargetPos != 0`: `400`
- `MirrorOffsetCenter != 0`: `18`
- `ForcePowerFacing != 0`: `4`

Observed SameTarget distribution among the relevant catalog entries:

- mode `0`: `120`
- mode `1`: `395`
- mode `2`: `0`
- mode `3`: `4`
- mode `4`: `1`

The four mode-3 Powers are `LanceAirDownGround` (83), `GreatswordAirDStanceClose` (2210), `GreatswordAirDStance` (2211), and `GreatswordAirDBGFX` (2260). The sole mode-4 Power is `CannonSmashDownBGWallBrute` (1420).

`ForcePowerFacing` is present only on four Seven wall-helper Powers, with values restricted to `-1` or `+1`.

## Frozen-frame live evidence

### TargetAsSource + SameTarget mode 1

`output/live/phase4n/qinghua_propagation_exact.json`

SHA-256: `b2d4e586b721f3e74896486ad675f07a629651448015d2b26e4c3d97324c5f16`

4/4 stable samples of background `OrbSmashSideBG2AstroGirl` / PowerID `3238`:

- `ComboUseTargetAsSource = true`
- `ComboUseSameTargetPos = 1`
- `23R = (1750.0, 1768.99)`
- `M5t = (1750.0, 1768.99)`

### MirrorImpulseOffset

`output/live/phase4n/qinghua_mirror_impulse_exact.json`

SHA-256: `0db52011e5d29b180143c87f96042423639d81b1cf236730d7542e6d1d60aa75`

4/4 stable samples of `OrbSmashDownAstroGirl` / PowerID `3197` with `MirrorImpulseOffset = true`.

### ComboUseSameSourcePos

`output/live/phase4n/orb_air_side_miss_same_source_exact.json`

SHA-256: `fb174e64db1f69dfc074fac22970d7a13cd8d1fd580e9a4559f63de1a0189144`

4/4 stable samples of `OrbAirSideMiss` / PowerID `1115`:

- `ComboUseSameSourcePos = true`
- `23R = (1751.3894189056, 1447.3167859002328)`

### UseCollisionAsTargetPos

`output/live/phase4n/thea_lance_use_collision_exact.json`

SHA-256: `885ef2ab35044a660cd3299adf9a695bf08f688763a1d2071710227ec4c7e28e`

4/4 stable samples of background `LanceSmashNeutralBGComboGreekSpeedster` / PowerID `2883`:

- `UseCollisionAsTargetPos = true`
- background P17 was authenticated through `_-F5q._-T4J/+0xE0`
- primary Power simultaneously remained `LanceSmashNeutralComboGreekSpeedster` / PowerID `2806`
- `M5t = (4286.004075138757, 990.2899999999993)`

This is a cleaner current-build proof than relying on a wall-only control branch because it demonstrates the flag on an authenticated background Power while the primary chain remains live.
### MirrorOffsetCenter

`output/live/phase4n/thea_mirror_center_exact.json`

SHA-256: `255ba8e5e4485f01ec04c3e2f7a329de2422f402e097fff87d4a9315b885d8fc`

4/4 stable samples of `BootsSmashSideComboGreekSpeedster` / PowerID `2845`:

- `MirrorImpulseOffset = true`
- `MirrorOffsetCenter = -500`

## Rust / schema / CE integration

Phase 4N telemetry is fail-soft and does not invalidate otherwise-valid primary combat state when optional propagation data is unavailable.

The final semantic manifest exposes ten `Power Propagation` symbols, including signed first-class fields for `MirrorOffsetCenter` and `ForcePowerFacing`.

Final bundle: `output/ce/phase4n_rebind_final2/`

- semantic symbols: `81`
- manifest SHA-256: `ad95d90b2ee7118db80872b8e293981bf6b2aee87911528de41580fcf7f636eb`
- table SHA-256: `a52e0732594d2857059ae3a91df8e79ca459bddb35b2443370b577e56cc6172d`
- snapshot SHA-256: `79467a381868ff69eb9bc3cbef8ee62e61120128ae8d40d6cad399af3e3045bb`
- `ce-rebind`: `9 / 9 PASS`

## Real Cheat Engine acceptance

The exact final `output/ce/phase4n_rebind_final2/table.ct` was loaded in installed Cheat Engine against the frozen Thea Lance neutral-signature frame.

Acceptance result:

- `Status: VALID / soft-healed current epoch`
- primary `Power Propagation` rendered `23R`, `M5t`, `CollisionTarget`, `TargetAsSource`, `SameSource`, `SameTarget`, `MirrorImpulse`, `MirrorCenter`, and `ForceFacing`.
- `BG Propagation` independently rendered background PowerID `2883` / `LanceSmashNeutralBGComboGreekSpeedster`.
- the background row displayed `CollisionTarget yes` while the primary Power remained PowerID `2806`.
- `Mode: READ ONLY / no write or freeze code`.

Acceptance screenshot:

`output/live/phase4n/ce_phase4n_use_collision_acceptance.png`

SHA-256: `048b7ab76c877c2b6f7530030c892e3eb32fd00181a59a50921d95e390cd4ba4`

An earlier CE acceptance pass also exposed a signed-display defect where `MirrorOffsetCenter = -500` initially rendered as its unsigned representation. The generator was corrected to preserve signed 32-bit semantics before the final acceptance above.
## Read-only audit

Final generated table contains zero occurrences of mutation APIs:

- `writeInteger`: 0
- `writeQword`: 0
- `writeDouble`: 0
- `writeFloat`: 0
- `writeBytes`: 0
- `writeString`: 0
- `writeProcessMemory`: 0
- `autoAssemble`: 0
- `<CheatEntry>`: 0

The text token `freeze` occurs only in two explanatory strings stating that freeze operations are **not** used.

## Final quality gate

After the signed-32 CE fix:

- Rust tests: `360 / 360 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `444 / 444 PASS`
- `cargo clippy -- -D warnings`: PASS
- `git diff --check`: PASS
- final live rebind: PASS

## Closure

Phase 4N is closed for this pinned build. Common propagation semantics are live-proven, rare currently-loaded semantics are source + exhaustive-catalog proven, unsupported/unused source branches remain explicitly distinguished from current-build runtime usage, and both Rust and generated CE consumers agree on signed and positional values.