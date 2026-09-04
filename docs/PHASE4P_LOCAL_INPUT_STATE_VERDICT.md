# Phase 4P - Local Input State Verdict

## Verdict

**CLOSED for the pinned current build, with one explicit live-evidence limitation.**

Phase 4P identifies and validates the local controlled Entity input pipeline, authenticates the current `InputController` and standard keyboard objects through exact current-build native identity and backreferences, decodes the cooked gameplay command mask and associated timing/source fields, and exposes the result through the gameplay snapshot, semantic manifest, and generated read-only Cheat Engine dashboard.

The current build has structural and live-state proof for the input objects and fields. A genuine physical key-transition witness was not captured during the bounded acceptance windows, so Phase 4P does **not** claim dynamic per-key transition proof beyond the source-established command-bit mapping.

## Pinned build

- Brawlhalla PID at acceptance: `12876`
- Brawlhalla.exe SHA-256: `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f`
- Adobe AIR.dll SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- AIR PE timestamp: `0x66D58B62`
- Runtime gameplay classes: `815 / 815`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Current-build semantic map

### Entity -> InputController

| Semantic | Current field | Offset |
|---|---|---:|
| InputController pointer | `_-C1c._-l2N : _-c1J` | `+0x380` |

### InputController `_-c1J`

| Semantic | Current field | Offset |
|---|---|---:|
| Mirror horizontal inputs | `_-o1o` | `+0x20` |
| Input source changed latch | `_-aV` | `+0x24` |
| Direction change tick | `_-oe` | `+0x34` |
| Last action tick | `_-k4v` | `+0x38` |
| Last committed gameplay mask | `_-z3l` | `+0x3C` |
| Active input device | `_-z2P` | `+0x40` |
| Cooked gameplay mask | `_-36L` | `+0x54` |
| Raw keyboard pointer | `_-C5u` | `+0x58` |
| Entity/player backreference | `_-z23` | `+0x60` |
| Standard keyboard pointer | `_-b1G` | `+0x70` |
| Gamepad pointer | `_-X6q` | `+0x88` |
| Replay-device pointer | `_-8I` | `+0x98` |
| GameType backreference | `_-O55` | `+0xA0` |

### Standard keyboard `_-t3B`

| Semantic | Current field | Offset |
|---|---|---:|
| Keyboard-down mask | `_-E50` | `+0x48` |
| Action-this-frame mask | `_-Q4u` | `+0x4C` |
| InputController backreference | `_-l2N` | `+0x58` |
| GameType backreference | `_-O55` | `+0x70` |

## Command mask

The current Commands initializer establishes a bounded 14-bit gameplay mask:

`INPUT_GAMEPLAY_MASK = 0x3FFF`

Directional bits are:

- Up: `0x0001`
- Down: `0x0002`
- Left: `0x0004`
- Right: `0x0008`

The decoder rejects cooked or committed masks with bits outside the current 14-bit gameplay range.

## Runtime authentication

Phase 4P promotes input state only after all required current-build checks pass, including:

- local Entity span is readable;
- Entity native ScriptObject vptr matches the current AIR epoch;
- `Entity+0x380` yields a sane/readable `InputController`;
- InputController native ScriptObject vptr matches the current AIR epoch;
- InputController player backreference equals the exact local controlled Entity;
- InputController GameType backreference equals the exact current GameType;
- boolean slots decode strictly as `0` or `1`;
- active-device selector is bounded to the known current IDs;
- cooked and committed masks remain inside `0x3FFF`;
- standard keyboard, when present, has the exact current native identity;
- standard keyboard backreferences match the authenticated InputController and GameType;
- keyboard masks are readable;
- an active keyboard source requires the authenticated standard keyboard object.

This is fail-closed: malformed pointers, mismatched identities/backreferences, invalid booleans, or out-of-range masks do not become trusted semantics.

## Live evidence

Primary artifact:

`output/live/phase4p/keyboard_observability.json`

SHA-256: `eb088ac72c1b08df2f3d4df182872f77c3b42d0bb5f03e82aa6a4fc2fc3c52be`

Observed authenticated local state:

- `phase4p_status = validated_current_build_input_state_snapshot`
- local input status: `validated_current_build_input_state`
- active device ID: `1`
- active device: `keyboard`
- keyboard status: `validated_current_build_standard_keyboard`
- cooked mask: `0x0000`
- committed mask: `0x0000`
- keyboard-down mask: `0x00000000`
- action-this-frame mask: `0x00000000`
- InputController -> local Entity backreference: exact
- InputController -> GameType backreference: exact
- keyboard -> InputController backreference: exact
- keyboard -> GameType backreference: exact

The bounded sample also showed a live `input_source_changed_latch = true` while the authenticated active source remained keyboard.

Additional Phase 4P artifacts:

| Artifact | SHA-256 |
|---|---|
| `baseline.json` | `054f62c2f79d8b3e504f3652d29fcf174020adc5bc79dac63c949eb30d759717` |
| `right_transition.json` | `b52eb75a4dc33bf368fb84863ad61080c74b9af74cf6d84ee41d4ceac1e22c8f` |
| `d_transition_bg.json` | `ea7a41446ad26f547f03fcdec331d0d3905545148ffa25dbb4190645777b9b08` |
| `d_transition_appactivate.json` | `92a361befa8c2fec12fcc2611feb3d3795fbf9c13aa5ba52c553cb3fbf2a8f95` |
| `d_transition_postmessage.json` | `a9df03b3309640889617adc59c94075b8ec32a98c49e80026bf2b9becaed3d91` |

The attempted transition captures are retained as diagnostic evidence, not promoted as proof of a genuine physical key transition.

## Dynamic transition limitation

A real physical key transition was not observed during the bounded Phase 4P/4Q windows. In the passive 100-sample soak:

- active source stayed `keyboard`;
- cooked mask stayed `0x0000`;
- the authenticated keyboard object remained valid;
- no genuine physical key transition occurred during the capture window.

Synthetic Windows messages/input are not accepted as semantic proof. Accordingly, Phase 4P closes the current object/layout/source-selection/input-state model while leaving **physical transition witness** as an explicit optional future evidence item.

## Gameplay snapshot integration

The local controlled snapshot publishes:

- InputController address
- active device ID/name
- cooked gameplay mask
- last committed gameplay mask
- directional bits/booleans
- source-changed latch
- mirror-horizontal state
- direction-change tick
- last-action tick
- standard keyboard address/status
- keyboard-down mask
- action-this-frame mask
- raw-keyboard/gamepad/replay-device addresses when present

Top-level capability status:

`phase4p_status = validated_current_build_input_state_snapshot`

## Semantic manifest / Cheat Engine integration

Phase 4P exposes 12 read-only Input semantic IDs:

- `local.input_controller_ptr`
- `local.input_mask`
- `local.input_last_committed_mask`
- `local.input_active_device`
- `local.input_source_changed`
- `local.input_direction_change_tick`
- `local.input_last_action_tick`
- `local.input_keyboard_ptr`
- `local.input_keyboard_down_mask`
- `local.input_keyboard_action_mask`
- `local.input_gamepad_ptr`
- `local.input_raw_keyboard_ptr`

The generated CE runtime independently re-authenticates the standard keyboard and its InputController/GameType backreferences before rendering input telemetry. The CE layer remains read-only.

## Temporal stability

Phase 4Q subsequently exercised this Phase 4P model for 100 samples at 100 ms intervals.

Across all 100 samples:

- failed validation checks: `0`
- Phase 4P status remained `validated_current_build_input_state_snapshot`
- standard keyboard status remained `validated_current_build_standard_keyboard`
- active device remained `keyboard`

See `docs/PHASE4Q_PASSIVE_SOAK_VERDICT.md`.

## Quality gate

Fresh gate after Phase 4P documentation closure:

- Rust tests: `369 / 369 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `453 / 453 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS

## Closure

Phase 4P is closed for the pinned current build as a read-only authenticated local-input-state model. The InputController and standard-keyboard objects, exact current-build relationships, source selector, masks, timestamps, and semantic consumers are validated and stable. Physical key-transition behavior remains deliberately labeled as not yet live-witnessed rather than being inferred from synthetic input attempts.
