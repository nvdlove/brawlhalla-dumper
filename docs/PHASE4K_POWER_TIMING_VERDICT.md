# Phase 4K Power Timing / Execution Threshold Verdict

**Verdict:** PHASE 4K POWER TIMING / EXECUTION THRESHOLDS ARE EVIDENCE-COMPLETE AND CLOSED FOR THE CURRENT PINNED BUILD.

## Build pin

- Brawlhalla PID during final acceptance: `12876`
- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- Gameplay pool: `646`
- Runtime gameplay classes: `815 / 815`

The Windows reboot changed the process epoch and every heap root. The Phase 4K work was performed only after a fresh 9-stage semantic rebind recovered the current process, AIR module, gameplay pool, runtime classes, semantic Traits bridge, GameType, roster, controlled Entity, and CameraController.

## Scope

Phase 4K intentionally exposes exact current-build execution thresholds before assigning higher-level labels such as "startup", "active", or "recovery" to individual intervals.

The authenticated fields are:

| Semantic | Current class field | Offset |
| --- | --- | ---: |
| execution start frame | `_-P17._-45o` | `+0x74` |
| execution end threshold | `_-P17._-A1h` | `+0x7C` |
| next cast-transition threshold | `_-P17._-K2K` | `+0xA0` |
| current cast index | `_-P17._-ME` | `+0xB4` |
| current execution frame | `floor(simulation_time_ms / 16)` | derived |

## Static semantic provenance

Current `_-P17._-a4u(param1)` initializes execution timing from the current 16 ms simulation-frame domain:

- current frame is derived from the simulation clock quantized to 16 ms;
- `_-45o` is initialized to that current frame;
- `_-K2K` is initialized from the start frame plus the first `PowerType._-j3U` cast-time entry;
- `_-A1h` is constructed from the start frame, total cast-duration contribution, fixed recovery, variable recovery, and applicable charge/timing modifiers.

The current `_-P17` update path then:

- computes elapsed execution frames from `current_frame - _-45o`;
- evaluates a cast transition at `current_frame >= _-K2K`;
- advances `_-ME` and moves `_-K2K` by the next cast duration while casts remain;
- after the final cast gate, completes the execution when the end threshold is reached.

These relations are taken from the pinned gameplay ABC/decompiled current-build code, not inferred from value scans.

## Full one-frame live trace

Authoritative trace:

`output/live/phase4k/neutral_light_frame_trace_v3.json`

SHA-256:

`bc443afd7f8ffac17aa669d8044e570845d8bc2b67c3eaf9b5115a82c30f5f96`

The trace contains `32` consecutive Training Mode frame-step observations. Automated closure assertions verify that every adjacent `current_frame` differs by exactly one frame.

Observed execution chain:

```text
BaseNeutral (PowerID 1)
  start 40340
  next cast threshold 40345
  end threshold 40350

  frame 40344: cast 0, next threshold in 1 frame
  frame 40345: cast 1, next threshold advanced to 40346
  frame 40346: cast 2, next threshold advanced to 40347
  frame 40350: transition to BaseNeutralCombo preinitialization

BaseNeutralCombo (PowerID 2)
  initialized at 40351
  next cast threshold 40357
  end threshold 40362

  frame 40357: cast 1
  frame 40358: cast 2
  frame 40359: cast 3
  frame 40360: cast 4
  frame 40361: cast 5, end threshold in 1 frame
  frame 40362: transition to BaseNeutralMiss preinitialization

BaseNeutralMiss (PowerID 5)
  initialized at 40363
  next cast threshold 40363
  end threshold 40371

  frame 40370: end threshold in 1 frame
  frame 40371: active Power becomes null / idle
```

The trace therefore directly confirms both cast-threshold progression and execution-end behavior across three chained Power objects.

## Production Rust decoder

`ActivePowerSnapshot` now publishes the authenticated timing layer:

- `current_frame`
- `execution_start_frame`
- `elapsed_frames`
- `next_cast_frame`
- `frames_until_next_cast`
- `execution_end_frame`
- `frames_until_execution_end`
- `timing_status`

The current production check is:

`phase4k_active_power_timing_thresholds_current_build`

It validates the timing marker relationship before publishing derived countdowns. A transient Power object whose timing fields have not initialized yet does not invalidate the core combat snapshot.

The gameplay snapshot schema was extended to cover every new timing member while preserving `additionalProperties: false`.

## Final-bundle canonical frozen acceptance

Authoritative production capture:

`output/live/phase4k/timing_frozen_final_bundle.json`

SHA-256:

`52068e7f155159b5c971f933b73bc8c944fda72fd452d39d78566d54eb304240`

All `4 / 4` frozen samples were identical:

```text
Power               BaseNeutral
PowerID             1
cast index          0
current frame       62173
execution start     62173
elapsed             0 frames
next cast frame     62178
next threshold in   5 frames
execution end       62183
execution end in    10 frames
timing check        PASS
```

The capture used the exact roots/class catalog/semantic bridge from `output/ce/phase4k_rebind_final`, not the earlier bootstrap epoch bundle.

## CE semantic manifest

Phase 4K expands the manifest from `55` to **62 read-only symbols**.

New Timing group symbols:

```text
local.active_power_current_frame
local.active_power_execution_start_frame
local.active_power_elapsed_frames
local.active_power_next_cast_frame
local.active_power_frames_until_next_cast_threshold
local.active_power_execution_end_frame
local.active_power_frames_until_execution_end
```

All seven report:

`confirmed_live_frame_threshold_progression_for_pinned_build`

Canonical manifest:

`output/ce/phase4k_rebind_final/manifest.json`

SHA-256:

`90db336a68db886cc9e3bf2a08ca21b8dee8a31b0edfb64ede51c05f5f52af8f`

## Real installed Cheat Engine acceptance

Canonical table:

`output/ce/phase4k_rebind_final/table.ct`

SHA-256:

`72f4623805140e043ced595dea858460677e0da0dc1f8e67c7be752b0f416373`

The table was loaded in the installed Cheat Engine against the live PID `12876`. The Lua dashboard initialized successfully with no syntax/runtime error.

Idle acceptance displayed:

`Power Timing: idle`

A fresh active Power was then frozen on its initial frame. The real CE dashboard independently displayed:

```text
Status: VALID / soft-healed current epoch
Active Power: BaseNeutral (PowerID 1)
Active Cast: index 0
Power Semantics: SourcePowerID 1    Damages yes
Power Timing: frame 62173    start 62173    elapsed 0f    next 62178 (5f)    end 62183 (10f)
Mode: READ ONLY / no write or freeze code
```

This is the authoritative Lua/UI acceptance gate for the generated table.

## Fresh self-healing rebind

Canonical directory:

`output/ce/phase4k_rebind_final/`

Result:

- status: `PASS`
- stages: `9 / 9`
- elapsed: `52,539 ms`
- gameplay classes: `815 / 815`
- semantic symbols: `62`
- Timing symbols: `7`
- generated table: yes

The rebind reacquired the entire post-reboot process epoch rather than reusing pre-update heap addresses.

## Quality gate

After the Rust, schema, manifest, and CE integration changes:

- `cargo fmt -- --check`: PASS
- `cargo check`: PASS
- Rust unit tests: `352 / 352` PASS
- schema/integration tests: `84 / 84` PASS
- combined tests: `436 / 436` PASS
- `cargo clippy -- -D warnings`: PASS
- `cargo build`: PASS

## Machine-readable closure evidence

`output/live/phase4k/phase4k_evidence.json`

SHA-256:

`45f23f0e64466b8dc0d32c653319d48c15abce4a29f33581d721c295ce219d32`

The evidence generator independently asserts the one-frame trace boundaries, cast transitions, chained-Power initialization frames, end-threshold transitions, final 4/4 production snapshot, 62-symbol manifest, seven read-only Timing symbols, and 9/9 rebind success.

## Read-only boundary

Phase 4K adds observation only. The generated CE table still contains no game-memory writes, Auto Assembler, debugger control, injection, freeze records, or process-memory mutation path.

Training Mode Frame Step and local input were used solely to create deterministic offline evidence frames.

## Deliberate semantic boundary

Phase 4K does **not** yet claim that every interval between the recovered thresholds is universally equivalent to a human fighting-game label such as startup, hitbox-active, or recovery. Those labels can depend on Power-specific cast/hitbox data and chained execution semantics.

The exact execution thresholds are now authenticated. A subsequent phase can combine them with hitbox/collision activation to assign higher-level attack phases without guessing.

## Closure

**PHASE 4K POWER TIMING / EXECUTION THRESHOLDS ARE CLOSED FOR THE CURRENT PINNED BUILD.**

The current dumper and self-healing CE consumer can now recover and display active-Power execution start, elapsed frames, next cast-transition threshold, execution end threshold, and the corresponding countdowns directly from authenticated current-build runtime state.
