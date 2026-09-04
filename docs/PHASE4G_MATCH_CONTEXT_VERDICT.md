# Phase 4G Match Context / Timer Verdict

## Verdict

**PHASE 4G CLOSED FOR THE PINNED CURRENT BUILD BASELINE.**

The dumper now resolves and validates configured match rules plus the current match/round countdown fields, publishes them through the read-only CE semantic manifest, renders them in the generated Cheat Engine dashboard, and reconstructs the expanded table from a fresh process-semantic rebind without reusing transient heap addresses.

This verdict is build-scoped to the exact AIR fingerprint already enforced by the runtime pipeline:

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- Gameplay pool: `646`

Unknown or changed builds remain fail-closed.

## Current-build semantics

Authenticated path:

```text
GameType +0x540 -> _-71N match settings
```

Current `_ -71N` field meanings recovered directly from current ABC behavior/toString/serialization:

| Field | Offset | Meaning |
|---|---:|---|
| `_-H50` | `0x28` | StartingLives |
| `_-B5h` | `0x2C` | ScoreToWin |
| `_-13Q` | `0x30` | RoundDuration seconds |
| `_-z1F` | `0x34` | MaxPlayers |
| `_-Z33` | `0x40` | GameSpeed percent |
| `mDuration` | `0x4C` | configured match Duration seconds |
| `_-K1U` | `0x50` | DamageRatio percent |
| `_-l1k` | `0x58` | `ScoringType*` |

`ScoringType` is authenticated by the exact current Traits identity before publishing:

```text
ScoringType instance size = 0x178
ScoringType +0x8C = _-F4F = ScoringID
ScoringID must be < 128 on this build
```

Runtime timer semantics recovered from current code:

```text
GameType +0x12C = _-z2B = remaining configured match seconds
GameType +0x18C = _-R2S = remaining round seconds
```

Current code computes `_ -z2B` from the configured match duration by taking the ceiling of remaining milliseconds divided by 1000. The decoder validates the remaining value against the configured duration, including the current game's small start/countdown allowance. Round remaining is bounded by configured RoundDuration.

## Live baseline evidence

Authoritative live snapshot:

`output/live/phase4g/match_context_current.json`

SHA-256:

`59EC547D99C218F764BE80E4A1A8276E6D605B236365E8AAAF5818087BC92F13`

Bounded result:

```text
samples                  20
valid match settings     20 / 20
invalid samples           0
failed Phase 4G checks    0
```

Observed Training context across all 20 samples:

```text
ScoringID          8
StartingLives      0
ScoreToWin         0
RoundDuration      0
MaxPlayers         2
GameSpeed          100
Duration           0
DamageRatio        100
Remaining match    0
Remaining round    0
```

The zero-duration / zero-countdown relationship is therefore directly live-confirmed for Training. A non-zero timed-match countdown remains intentionally marked pending rather than inferred from Training.

## Generated CE contract

Authoritative direct artifacts:

- `output/ce/phase4g/manifest.json`
  - SHA-256 `4233173518589A6FAB73674CC8898D58829E599428657E7AD2782177C4EAF211`
- `output/ce/phase4g/table.ct`
  - SHA-256 `59D3D089F4AC9B6E54C238161823953F323924DE45868857C29C28EBD636E125`

Manifest state:

```text
semantic symbols     34
semantic type pins   11
access mode           read_only
ScoringType pin       present
```

New read-only symbols:

```text
match.scoring_id
match.score_to_win
match.duration_seconds
match.remaining_seconds
match.round_duration_seconds
match.round_remaining_seconds
match.max_players
match.game_speed_percent
match.damage_ratio_percent
```

`match.configured_starting_lives` remains the earlier stock/life setting symbol.

The generated Lua independently re-authenticates `GameType`, `_ -71N`, and `ScoringType`, reads the rule/timer values from the process, applies the configured-duration consistency checks, and fails closed on mismatch. These dashboard values are not copied from the JSON manifest.

The generator's read-only guard rejects CE write/debug/mutation APIs. The authoritative Phase 4G table contains no `writeInteger`, `writeQword`, `writeDouble`, `autoAssemble`, or injection call.

## Real Cheat Engine acceptance

The generated table was loaded in the installed Cheat Engine build. The first real load correctly exposed a Lua syntax defect in the newly added timer validation block; the block was repaired and the table was regenerated. The second real load passed.

Observed live dashboard after repair:

```text
Status: VALID / soft-healed current epoch

Match Mode: ScoringID 8    MaxPlayers: 2
Match Rules: ScoreToWin 0    Duration 0s    Round 0s    Speed 100%    DamageRatio 100%
Match Timer: 0s remaining    Round: 0s

Validation: build + roots + roster + combat + movement + status + match context OK
Mode: READ ONLY / no write or freeze code
```

This real CE load is the authoritative Lua/runtime acceptance gate; XML validity alone is not considered sufficient.

## Fresh semantic rebind acceptance

Authoritative clean rebind directory:

`output/ce/phase4g_rebind_final/`

`ce-rebind` result:

```text
status             pass
steps              9 / 9
elapsed            38228 ms
runtime classes    815 / 815
semantic mappings  3
concrete instances 4
Entity/Game links  2
manifest symbols   34
table generated    yes
```

Important hashes:

- `rebind_run.json`: `3A69DF4E927F2883E2565B846D6C128B0011DA54E0EC643C6B7753B3536A6A7B`
- regenerated `manifest.json`: `FE5FDCE9E0E76C67F2929E648B902F53F2893A683D08276B9BB094C0B39AA7D3`
- regenerated `table.ct`: `448EDFB1E2701739AB023A87C30963139EC1A425E9A01EE40D88703D7E7B857E`

The clean rebind independently reacquired the current fingerprint, all 815 runtime classes, gameplay ABC, semantic bridge, concrete instances, gameplay/combat/movement/status/match snapshot, 34-symbol manifest, and expanded `.CT`.

No transient address from the prior table was treated as stable evidence.

## Evidence boundaries / intentionally pending

The following are **not** overclaimed:

- non-zero timed-match countdown: **pending live timed-match sample**
- non-zero round countdown: **pending live round-mode sample**
- non-zero stock StartingLives / computed lives remaining: **pending live stock-mode sample**
- human-readable ScoringType string: **pending runtime String ABI revalidation**

The numeric ScoringID and configured-rule fields are current-build grounded and live validated.

## Phase 4G conclusion

Phase 4G satisfies the current objective for a read-only, build-scoped, self-healing CE table: match context is now represented by semantic recovery recipes and exact runtime type validation, not static heap addresses.
