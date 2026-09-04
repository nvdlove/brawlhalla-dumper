# Phase 4J Recovery / Move-Lock Verdict

**Verdict:** PHASE 4J RECOVERY / MOVE-LOCK SEMANTICS ARE 100% EVIDENCE-COMPLETE AND CLOSED FOR THE CURRENT PINNED BUILD.

## Build pin

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- Gameplay pool: `646`

## Exact current-build semantics

Phase 4J reproduces the current gameplay ABC semantics rather than assigning labels from observation alone:

- active source PowerID follows current `_-F5q._-h53(PowerType)` semantics;
- `PowerType._-jr/+0x40` selects the handler `_-O5T/+0x88` override when nonzero, otherwise the typed source `_-n5X/+0x420` PowerType is used;
- active-Power `Damages` follows current `_-P17._-zJ()` semantics over `PowerType +0x5A8/+0x5A0`, the cast-indexed `Vector.<Number> +0x500`, and the `+0x5B0` fallback;
- the `Vector.<Number>` path validates native identity, length, backing pointer, and current smash cookie before exposing a value;
- stun start is current `Entity._-06I @ +0x1CC`;
- stun duration is current `Entity._-K4i @ +0x1D0`;
- stun remaining is `max(0, stun_start + stun_duration - simulation_time)` while stunned and `0` otherwise;
- MoveLocked reproduces current `Entity._-Y1S(simulation_time)` including state, U1z, dodge, stun, D4f, r3S, S61, dashing, post-dash, and the typed active-Power slide-charge exception.

## Authoritative machine-readable evidence

`output/live/phase4j/phase4j_evidence.json`

SHA-256:

`4eabdbe15618744e8b3c11a3a7884192934d8dcb4a6cd8ff9040d8b820521bfe`

All requested Phase 4J live proof targets are closed.

## Active source PowerID + Damages=true

Authoritative capture:

`output/live/phase4j/groundpound_frozen_after_fix.json`

SHA-256:

`4b79e3b2f7d2d492c9a787e22ab3894a1d191ae354609d22f9e7057a2762031f`

Observed on the frozen active ground-pound frame:

- active Power: `BaseGroundPound`;
- PowerID: `16`;
- SourcePowerID: `16`;
- cast index: `6`;
- Damages: `true`;
- MoveLocked: `true`.

The production check `phase4j_active_source_power_id_matches_h53_semantics` passes on the live typed chain.

## Damages=false closure

Authoritative capture:

`output/live/phase4j/active_power_damages_false_exact.json`

SHA-256:

`e10c3ecdb3e7d2dc40d4fd85e0e75894c3405ac04cecb699b4408d6629e627d7`

A deterministic frame-step whiff transitioned the active Power from `BaseNeutral` through its combo path to `BaseNeutralMiss`, then stopped on the exact miss frame.

Observed identically across `4 / 4` frozen canonical samples:

- active Power: `BaseNeutralMiss`;
- PowerID: `5`;
- SourcePowerID: `1`;
- cast index: `0`;
- Damages: `false`;
- active-Power status: `validated_current_build_active_power`.

The false result is independently supported by the current live `BaseNeutralMiss` PowerType data:

- `+0x5A0 = 0`;
- `+0x5A8 = 0`;
- cast vector length `1`, element `0 = 0`;
- `+0x5B0 = 0`.

The production checks pass:

- `phase4j_active_source_power_id_matches_h53_semantics`;
- `phase4j_active_power_damages_matches_zJ_semantics` with `damages=Some(false)`.

## Stun + positive remaining timer + MoveLocked=true

Authoritative canonical snapshot:

`output/live/phase4j/stun_frozen_exact.json`

SHA-256:

`ebdcf33866617b8ba4394f63482391c0434534acf0618fec2b219612d32c0930`

The training bot landed a real hit and the process was frame-stepped/frozen on the stun transition.

Observed identically across the frozen canonical samples:

- Stunned: `true`;
- stun start: `3,119,072 ms`;
- stun duration: `272 ms`;
- simulation time: `3,119,098 ms`;
- stun remaining: `246 ms`;
- MoveLocked: `true`;
- move-lock reason: `stunned`.

Production checks pass:

- `phase4f_stunned_randomized_bool_decodes`;
- `phase4j_stun_timer_current_build`;
- `phase4j_is_move_locked_matches_Y1S`.

## Idle / false baseline

Authoritative baseline:

`output/live/phase4j/recovery_snapshot_integrated.json`

SHA-256:

`9e9f3030d5a5f4d974c73fd2361aa590d089b4fa1c2560af713810e887db4706`

Across the bounded idle baseline:

- Stunned: `false`;
- StunRemaining: `0`;
- MoveLocked: `false`.

This closes both sides of the stateful Boolean/timer behavior rather than proving only the active case.

## CE semantic manifest

The canonical fresh manifest contains **55 read-only symbols** and no Phase 4J pending proof labels.

Phase 4J symbols now report evidence-backed live proof states:

- `local.active_source_power_id` -> `confirmed_live_active_source_power_id_for_pinned_build`;
- `local.active_power_damages` -> `confirmed_live_true_and_false_active_power_damages_for_pinned_build`;
- `local.stun_start_ms` -> `confirmed_live_idle_null_and_stun_transition_for_pinned_build`;
- `local.stun_duration_ms` -> `confirmed_live_idle_null_and_stun_transition_for_pinned_build`;
- `local.stun_remaining_ms` -> `confirmed_live_zero_and_positive_stun_remaining_for_pinned_build`;
- `local.move_locked` -> `confirmed_live_true_and_false_move_lock_for_pinned_build`;
- `local.stunned` -> `confirmed_live_true_and_false_stunned_for_pinned_build`.

Canonical manifest:

`output/ce/phase4j_rebind_final/manifest.json`

SHA-256:

`647d62784c8835f25564499510ed5c06eaf073a21b3fcfb1d4a58f1a6e9cba99`

## Fresh self-healing rebind acceptance

Canonical directory:

`output/ce/phase4j_rebind_final/`

A clean current-process rebind completed all `9 / 9` stages successfully in `44,087 ms`:

1. fingerprint;
2. runtime-class walk;
3. gameplay ABC extraction;
4. ABC analysis;
5. semantic Traits bridge;
6. live instance / roster rediscovery;
7. gameplay snapshot;
8. CE manifest generation;
9. read-only `.CT` generation.

The fresh rebind recovered all `815` gameplay classes and independently captured the frozen false-damage state:

`BaseNeutralMiss (PowerID 5) -> SourcePowerID 1 -> Damages false -> cast 0`.

Rebind run SHA-256:

`1c420f58250048a5236f080fd8fec3e8596b6ca9efae19b882f68877a65840af`

Generated table:

`output/ce/phase4j_rebind_final/table.ct`

SHA-256:

`e3663a6dbba5f5d5cc2da09c2e3537a945939ba9721bba86e6ac0f2cb3b94b26`

## Regression / quality gate

After the proof-state metadata update:

- `cargo fmt -- --check`: PASS;
- `cargo check`: PASS;
- Rust unit tests: `351 / 351` PASS;
- schema/integration tests: `84 / 84` PASS;
- total tests: `435 / 435` PASS;
- `cargo clippy -- -D warnings`: PASS.

## Read-only boundary

The generated CE consumer remains read-only. Phase 4J does not add game-memory writes, freezes, debugger control, Auto Assembler, DLL injection, or mutation APIs. Frame Step used for evidence capture is Brawlhalla's own Training Mode control; the dumper itself continues to read process state only.

Unknown builds or stale typed chains continue to fail closed and require rebind.

## Closure

**PHASE 4J RECOVERY / MOVE-LOCK SEMANTICS ARE CLOSED FOR THE CURRENT PINNED BUILD.**

There are no remaining Phase 4J live-transition proof gaps: source PowerID, Damages=true, Damages=false, Stunned=true, positive stun remaining, MoveLocked=true, and their idle/false baselines are all supported by authenticated current-build live evidence and reproduced by the canonical Rust snapshot path.
