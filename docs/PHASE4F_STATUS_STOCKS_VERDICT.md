# Phase 4F verdict — Entity status, stun, deaths, and stock context

Status: **PASS — CURRENT-BUILD STATUS LAYER + REAL CE DASHBOARD INTEGRATION CONFIRMED**

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Gameplay ABC SHA-256:

`ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Current-build semantic pins

- `Entity._-75s @ +0x154` — randomized Boolean decoded by `Entity._-II()` / stun telemetry.
- `Entity._-y25 @ +0x260` — current Entity state ID; bounded to the current-build state domain `0..=9`.
- `Entity._-DN @ +0x448 -> GameStats` — exact typed ScriptObject path.
- `GameStats._-U1G @ +0x8C` — serialized as `Deaths` and incremented on death in current code.
- `GameType._-I1j @ +0x540 -> _-71N` — exact typed current match-settings path.
- `_-71N._-H50 @ +0x28` — `StartingLives`.
- current game code derives lives remaining as `StartingLives - Deaths` only when stock configuration is applicable.

Every subordinate ScriptObject is guarded by native ScriptObject identity, AVM VTable readability, and exact current Traits* identity from the runtime class catalog.

## Live Rust acceptance

Authoritative artifact:

`output/live/phase4f/status_snapshot_current.json`

Bounded live run:

- samples: `20/20` Phase 4F valid;
- invalid samples: `0`;
- final roster Entities: `2/2` status-valid;
- failed Phase 4F checks: `0`;
- local Entity state ID changed between `0` and `5` during the bounded run, directly confirming a live state transition;
- stun decoded as `false` in the observed run;
- `StartingLives = 0` in the current Training configuration;
- `lives_remaining = null` as designed for a zero-life/non-stock configuration;
- local `GameStats.Deaths` was readable and typed, but the training-mode value must not be reinterpreted as current stock deaths without stock-mode evidence.

## Evidence labels

| Semantic | Current verdict |
| --- | --- |
| Entity state ID | `confirmed_live_transition_for_pinned_build` |
| stunned | current-build semantics + live false baseline confirmed; live true pending |
| GameStats Deaths | exact current semantic + live typed read confirmed |
| StartingLives | current-build semantics + live Training value `0` confirmed; nonzero stock value pending |
| lives remaining | exact current formula + live Training null confirmed; nonzero stock value pending |

The manifest deliberately does not claim a nonzero stock-count proof from Training mode.

## Generated Cheat Engine integration

Phase 4F expands the generated read-only semantic manifest to `25` symbols. New status/match symbols include:

- `local.entity_state_id`
- `local.stunned`
- `local.deaths`
- `match.configured_starting_lives`
- `local.lives_remaining`

Generated table:

`output/ce/phase4f/table.ct`

Real installed Cheat Engine acceptance visibly returned:

- `Status: VALID / soft-healed current epoch`
- live Entity / Team / Damage / world and screen coordinates;
- movement-state rows;
- `State ID: 3    Stunned: no` in the observed CE sample;
- `Deaths: 684    Lives: N/A (configured 0)` in Training mode;
- `Validation: build + roots + roster + combat + movement + status OK`;
- epoch PID `48332`;
- `Mode: READ ONLY / no write or freeze code`.

The generated Lua still contains no direct memory-write, Auto Assembler, debugger, injection, or freeze path.

## Validation matrix at Phase 4F integration point

- `cargo fmt --all -- --check`: PASS
- `cargo check --all-targets`: PASS
- Rust unit tests: `337/337` PASS
- schema tests: `84/84` PASS
- combined tests: `421/421` PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS
- `git diff --check`: PASS (known line-ending warnings only)

## Boundary

Phase 4F closes the current-build read-only status layer. The remaining useful gaps are:

1. nonzero stock-mode StartingLives / lives-remaining acceptance;
2. live `stunned=true` transition acceptance;
3. higher-level match timer / score context;
4. stronger animation/action-state semantics beyond the current bounded Entity state ID;
5. human-readable ItemType / PowerType names in the generated dashboard.

**PHASE 4F CLOSED FOR THE CURRENT PINNED BUILD WITH STOCK-MODE AND STUN-TRUE TRANSITION EVIDENCE EXPLICITLY PENDING.**
