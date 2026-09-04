# Phase 4O - Current-Cast Hit Parameters Verdict

## Verdict

**CLOSED for the pinned current build.**

Phase 4O now decodes current-cast hit-result authoring data from authenticated `PowerType` objects for both the primary active `_-P17` Power and authenticated background Powers. The decoder is fail-closed on malformed vectors/booleans and preserves AS3 `NaN` on optional post-hit multiplier fields as **unset**, rather than incorrectly rejecting the entire hit record.

## Pinned build

- Brawlhalla PID at acceptance: `12876`
- Brawlhalla.exe SHA-256: `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f`
- Adobe AIR.dll SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- AIR PE timestamp: `0x66D58B62`
- Runtime gameplay classes: `815 / 815`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Current-build hit semantic map

| Semantic | Current field | Offset |
|---|---|---:|
| Base damage vector | `PowerType._-M5V` | `+0x500` |
| Variable impulse | `PowerType._-01P` | `+0x338` |
| Fixed impulse | `PowerType._-A6Z` | `+0x4E0` |
| Impulse offset X | `PowerType._-f5X` | `+0x4D8` |
| Impulse offset Y | `PowerType._-n1G` | `+0x4D0` |
| Impulse offset max X | `PowerType._-r5z` | `+0x4C8` |
| Fire impulse X | `PowerType._-l3l` | `+0x4F8` |
| Fire impulse Y | `PowerType._-Y4R` | `+0x4F0` |
| Fire impulse max X | `PowerType._-V4G` | `+0x4E8` |
| Fixed stun vector | `PowerType._-7g` | `+0x368` |
| Fixed stun scalar fallback | `PowerType._-DE` | `+0x298` |
| Minimum impulse | `PowerType._-q3` | `+0x25C` |
| Minimum time between hits | `PowerType._-02e` | `+0x260` |
| On-hit cooldown | `PowerType._-R65` | `+0x250` |
| Cast impulse Y | `PowerType._-e34` | `+0x2E8` |
| Cast impulse X | `PowerType._-E6F` | `+0x2EC` |
| Allow hit on zero damage | `PowerType._-H2h` | `+0x204` |
| Can damage everyone | `PowerType._-rk` | `+0x32C` |
| Post-hit impulse multiplier | `PowerType._-WJ` | `+0x530` |
| Post-hit damage multiplier | `PowerType._-H1u` | `+0x538` |

`Vector.<int>` and `Vector.<Number>` values are accepted only after current native identity, bounded length/backing span, and vector smash-cookie validation.

## Root-cause closure

The original Phase 4O decoder returned `None` for otherwise-valid live Powers because it required `PowerType._-WJ/+0x530` and `PowerType._-H1u/+0x538` to contain finite doubles.

Current decompiled source shows these fields are optional XML-authored values. Ordinary Powers can retain AS3's default `NaN` value when `PostHitImpulseMultiplier` or `PostHitDamageMultiplier` is not authored. Live memory confirmed `NaN` at both fields on the affected Power.

The decoder was corrected so:

- unreadable values still fail closed;
- finite authored values are preserved;
- AS3 `NaN` is serialized as `null` / unset;
- infinities remain invalid.

Regression test: `phase4o_optional_post_hit_multiplier_preserves_as3_nan_as_unset`.

## Live proof

Fresh live proof after the fix:

Primary Power:

- PowerID `2806` / `LanceSmashNeutralComboGreekSpeedster`
- cast index `1`
- hit status: `validated_current_build_current_cast_hit_parameters`
- base damage `0.0`
- variable impulse `0`
- fixed impulse `0`
- impulse offset `(1200, -1500)`
- fixed stun `25` frames / `400 ms`
- post-hit damage multiplier: unset
- post-hit impulse multiplier: unset

Background Power:

- PowerID `2883` / `LanceSmashNeutralBGComboGreekSpeedster`
- cast index `0`
- hit status: `validated_current_build_current_cast_hit_parameters`
- base damage `1.0`
- fixed impulse `1`
- impulse offset `(1200, -1500)`

Top-level runtime capability now publishes:

`phase4o_status = validated_current_build_hit_parameters_snapshot`

This status requires valid current-cast hit parameters for every active primary/background Power across all captured roster combat entities. Legitimately idle Power slots remain valid idle state rather than becoming false failures.

## Semantic manifest / CE integration

Phase 4O promotes 19 first-class read-only `Hit` semantic IDs, covering the full underlying current-cast hit-parameter set exposed by the runtime decoder (the two millisecond values remain deterministic `frames * 16` derivatives rather than duplicate symbols):

- `local.active_power_base_damage`
- `local.active_power_variable_impulse`
- `local.active_power_fixed_impulse`
- `local.active_power_impulse_offset_x`
- `local.active_power_impulse_offset_y`
- `local.active_power_fixed_stun_frames`
- `local.active_power_minimum_impulse`
- `local.active_power_on_hit_cooldown_frames`
- `local.active_power_allow_hit_on_zero_damage`
- `local.active_power_can_damage_everyone`
- `local.active_power_fire_impulse_x`
- `local.active_power_fire_impulse_y`
- `local.active_power_fire_impulse_max_x`
- `local.active_power_impulse_offset_max_x`
- `local.active_power_min_time_between_hits`
- `local.active_power_cast_impulse_x`
- `local.active_power_cast_impulse_y`
- `local.active_power_post_hit_damage_multiplier`
- `local.active_power_post_hit_impulse_multiplier`

The manifest now contains `112` semantic symbols total.

The generated read-only CE Lua dashboard includes an authenticated `power_hit_parameters(pt, cast, air)` decoder and a dedicated `Power Hit` row. Hit-parameter failure is isolated from other Power telemetry and displays an explicit unavailable reason rather than corrupting unrelated semantics.

## Final self-healing acceptance

Bundle: `output/ce/phase4o_112_rebind_e2e/`

- `ce-rebind`: `9 / 9 PASS`
- semantic symbols: `112`
- Hit symbols: `19`
- Input symbols: `12`
- final snapshot failed checks: `0`
- `phase4o_status`: `validated_current_build_hit_parameters_snapshot`
- manifest SHA-256: `6a5c4c760282b0ee00c959d43406939138c8413a5cd76181355ed9c36a13edba`
- table SHA-256: `e3bd608aeb5a47cea1fa937b44bade09661ae7c777d9a4614c85d7764a63a04a`
- snapshot SHA-256: `d74dc056bb6b13f68424617206e29511e801f21b1059a6e9324c157365b85df2`

## Read-only audit

The generated table contains no write APIs, Auto Assembler calls, or `<CheatEntry>` mutation records. The CE layer remains observation-only.

## Quality gate

- Rust tests: `369 / 369 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `453 / 453 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS
- fresh live `ce-rebind`: PASS

## Closure

Phase 4O is closed for the pinned build. Current-cast hit parameters are source-proven, runtime-validated, schema-modeled, promoted into the semantic manifest, displayed by the generated read-only CE table, and reproduced by a fresh self-healing rebind.
