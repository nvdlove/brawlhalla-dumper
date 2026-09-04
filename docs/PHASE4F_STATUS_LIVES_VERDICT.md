# Phase 4F verdict — Entity status, stunned state, deaths, and lives semantics

Status: **PASS — CURRENT-BUILD STATUS/STUN/STATS CHAIN, TRAINING-SAFE LIVES SEMANTICS, 25-SYMBOL READ-ONLY CE SURFACE, AND FRESH SELF-HEALING REBIND CONFIRMED**

## Scope

Phase 4F extends the authenticated current-build Entity snapshot with raw Entity state, stunned/hitstun state, exact GameStats identity, deaths, current match StartingLives, and mode-safe lives remaining.

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Current gameplay ABC SHA-256:

`ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Exact current-build mappings

| Semantic | Current field/path | Offset | Evidence |
| --- | --- | ---: | --- |
| raw Entity state ID | `Entity._-y25` | `Entity+0x260` | current ABC explicitly diagnoses `_ -y25` as the Entity state and current switch/assignment sites use IDs 0..9 |
| stunned | `Entity._-75s` via `_ -II()` / `_ -h2n()` | `Entity+0x154` | current telemetry exports `_ -II()` as `Stunned` / `TargetStunned`; setter uses the exact current packed-Boolean encoding |
| GameStats | `Entity._-DN` | `Entity+0x448` | constructor creates `new GameStats(game,this)`; live object is authenticated by exact current Traits* |
| deaths | `GameStats._-U1G` | `GameStats+0x8C` | incremented on death and serialized as `Deaths` |
| match settings | `GameType._-I1j` | `GameType+0x540` | exact current `_ -71N` ScriptObject identity |
| StartingLives | `_ -71N._-H50` | `Settings+0x28` | current settings field used directly by the game lives calculation |
| lives remaining | `StartingLives - Deaths` | derived | current game code writes `livesRemaining = _-H50 - Entity._-DN._-U1G` |

## Fail-closed runtime implementation

Canonical module:

`src/live/runtime/status_fields.rs`

The Phase 4F decoder publishes values only after:

1. the Entity span and native ScriptObject vptr validate;
2. Entity state ID is within the exact current observed/implemented range `0..9`;
3. the stunned packed Boolean has a valid current selector `<24`;
4. `Entity+0x448` resolves to a ScriptObject whose AVM VTable points to the exact current `GameStats` Traits*;
5. GameStats instance size is exactly `0x130`;
6. `GameType+0x540` resolves to a ScriptObject whose AVM VTable points to the exact current `_ -71N` Traits*;
7. settings instance size is exactly `0x68`;
8. deaths and StartingLives are readable u32 values;
9. lives remaining is published only if `StartingLives > 0` and `Deaths <= StartingLives`.

A training/non-stock configuration with `StartingLives == 0` is valid, but `lives_remaining` is intentionally `null`. This prevents unsigned underflow and avoids pretending training has stock semantics.

## Focused tests

`status_fields.rs` currently covers:

- valid state/stun/deaths/lives decode;
- training `StartingLives=0` with lives remaining not applicable;
- wrong GameStats Traits rejection;
- state ID outside `0..9` rejection;
- invalid packed-stun selector rejection;
- wrong game-settings Traits rejection.

Focused result: `6 / 6 PASS`.

## Live Phase 4F acceptance

Authoritative 20-sample live run:

`output/live/phase4f/status_snapshot_current.json`

SHA-256:

`481DF7451E005C1451B1D8C68109D468773D1167610CA4E136EACA26301CD392`

Observed:

- samples: `20 / 20` valid;
- invalid samples: `0`;
- failed Phase 4F checks: `0`;
- both roster Entities: `validated_current_build_entity_status`;
- Phase 4F status: `validated_current_build_entity_status_snapshot`;
- local state IDs observed: `4` and `5`;
- local stunned in the bounded run: `false`;
- a direct authenticated live read immediately before the run decoded the same `_ -75s` packed Boolean as `true`, giving current-build live evidence for both stunned polarities;
- local deaths during the bounded run: `297`;
- configured StartingLives: `0`;
- lives remaining: `null`, as required for the current Training Mode configuration.

The installed Cheat Engine dashboard later observed the same authenticated live GameStats chain at `Deaths: 327`, demonstrating that the read-only table refreshes the live stats object rather than freezing the dumper snapshot.

## Evidence boundary

| Semantic | Current evidence status |
| --- | --- |
| Entity state ID | live transition confirmed for pinned build (`4 <-> 5`; fresh rebind later observed `0`) |
| stunned | exact current semantics plus live `true` and `false` observations confirmed |
| deaths | exact current semantics and live changing counter confirmed |
| StartingLives | exact current semantics and live Training Mode value `0` confirmed; nonzero stock-mode sample pending |
| lives remaining | exact game formula and live Training Mode `null` behavior confirmed; nonzero stock-mode sample pending |

A nonzero stock-mode lives sample is an evidence-quality follow-up, not a guessed implementation dependency.

## Read-only CE integration

Phase 4F expands the semantic CE manifest from 20 to **25 read-only symbols** and the authenticated runtime type set from 8 to **10 types**.

New authenticated types:

- `GameStats`, instance size `0x130`;
- `_ -71N`, instance size `0x68`.

New symbols:

- `local.entity_state_id`;
- `local.stunned`;
- `local.deaths`;
- `match.configured_starting_lives`;
- `local.lives_remaining`.

The generated Cheat Engine Lua independently validates the exact GameStats and game-settings Traits* identities every tick and applies the same no-underflow lives rule as Rust.

Real installed Cheat Engine acceptance displayed:

```text
Status: VALID / soft-healed current epoch
State ID: 5    Stunned: no
Deaths: 327    Lives: N/A (configured 0)
Validation: build + roots + roster + combat + movement + status OK
Mode: READ ONLY / no write or freeze code
```

No write/freeze/Auto Assembler/injection path was added.

## Fresh self-healing rebind acceptance

Authoritative directory:

`output/ce/phase4f_rebind_final/`

Fresh command:

```text
brawlhalla-dumper ce-rebind --out-dir output/ce/phase4f_rebind_final --pool-index 646 --max-scan-mib 1024 --pretty
```

Result:

- status: `pass`;
- stages: `9 / 9` exit code `0`;
- runtime classes: `815`;
- exact gameplay ABC re-extracted;
- semantic bridge regenerated;
- concrete roots/roster rediscovered;
- Phase 4F snapshot regenerated;
- authenticated semantic types: `10`;
- read-only semantic symbols: `25`;
- status-aware `table.ct` regenerated.

Fresh snapshot values at acceptance included:

- `phase4f_status = validated_current_build_entity_status_snapshot`;
- local status = `validated_current_build_entity_status`;
- state ID = `0`;
- stunned = `false`;
- deaths = `329`;
- StartingLives = `0`;
- lives remaining = `null`.

Artifact SHA-256 values:

- `snapshot.json` — `F8B0C761D3CA48F1DC0D438E5370FDAA883A5399454737E23EE320EB8794D7BA`
- `manifest.json` — `0FBB10AB597F5EDC88C456E11733528ACFE59A8A6E370900042B40E42C3FD592`
- `table.ct` — `EBD4F5893C35239EE172C12DCC61ED1D65D4E8248919E1AAC6396CEC216F2ACB`
- `rebind_run.json` — `D6F0217DD1F704A6B146B8512629CE882152CF8D084523F996103F7848742366`

The regenerated table contains the Phase 4F State/Stunned and Deaths/Lives rows, includes the status validation path, and contains no guarded write/AutoAssembler/injection API call.

## Verdict

**PHASE 4F STATUS / STUN / DEATHS / TRAINING-SAFE LIVES SEMANTICS IS CLOSED FOR THE CURRENT PINNED BUILD.**

The only intentionally pending evidence item is a nonzero stock-mode StartingLives/lives-remaining sample. The current implementation already has the exact game formula and fails closed outside a safe relation, so no guessed stock value is exposed.
