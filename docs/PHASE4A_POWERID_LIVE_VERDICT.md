# Phase 4A PowerID Live Verdict

Status: **CLOSED — current-build live non-null PowerID confirmed**

## Scope

This verdict covers the current AIR/Brawlhalla build already pinned by the Phase 3C→4D evidence chain. It promotes `local.power_id` from semantic-chain-only evidence to live non-null runtime evidence.

The chain remains read-only and fail-closed:

```text
Local Entity
  +0x4C8 -> _-F5q power/combat handler
      +0xE8 -> _-P17 active Power (optional; null means idle)
          +0xE8 -> PowerType
              +0x2C -> PowerID : uint
```

Every non-null object is authenticated through current-build ScriptObject/VTable/Traits identity before the value is published.

## Live capture

Fresh bounded capture artifacts:

```text
output/live/phase4a/powerid_live_now_1.json
output/live/phase4a/powerid_live_now_2.json
output/live/phase4a/powerid_live_now_3.json
output/live/phase4a/powerid_live_now_4.json
output/live/phase4a/powerid_live_now_5.json
```

Capture configuration:

```text
5 windows × 120 samples = 600 samples
sample delay             = 5 ms
continue-after-active    = enabled
local held ItemID        = 103 [weapon]
```

Observed results:

```text
total samples             600
Phase 4A valid             599
transitional fail-closed     1
active-Power samples       409
distinct live PowerIDs      20
```

Distinct live PowerIDs observed:

```text
30
31
33
34
35
37
38
40
41
46
48
49
50
1383
1603
3627
3628
3629
3638
3641
```

Per-ID active-sample counts:

```text
30   = 14
31   = 11
33   = 12
34   = 49
35   = 25
37   = 22
38   = 25
40   = 12
41   = 28
46   = 22
48   = 12
49   = 49
50   = 32
1383 = 11
1603 = 12
3627 = 7
3628 = 13
3629 = 12
3638 = 39
3641 = 2
```

Representative fully authenticated samples included:

```text
PowerID 37
  active Power  = 0x000004A18AED0238
  PowerType     = 0x000004A18897C0A0
  held ItemID   = 103

PowerID 1383
  active Power  = 0x000004A18AED09E0
  PowerType     = 0x000004A18897C850
  held ItemID   = 103

PowerID 30
  active Power  = 0x000004A18AED09E0
  PowerType     = 0x000004A1887F4850
  held ItemID   = 103
```

Absolute addresses above are evidence for this process epoch only and must never be reused as constants.

## Transitional sample

One sample (`powerid_live_now_1.json`, sample 117) reported Phase 4A `invalid_or_partial` while the player was rapidly attacking.

The surrounding invariants remained valid:

- GameType root authenticated
- Camera root authenticated
- Entity roster authenticated
- local-controlled Entity authenticated
- held item / ItemType authenticated
- Phase 3E gameplay fields valid
- Phase 3F projection valid

Only the active-Power subchain was transitional for that sample, and no PowerID was published. This is accepted evidence of correct fail-closed behavior during object churn rather than a stale-address promotion.

## Manifest promotion

The CE manifest generator now considers any validated active-Power sample inside the bounded snapshot run as sufficient live non-null evidence, while still requiring the final snapshot to pass the normal Phase 3E/3F/4A manifest-generation gates.

This prevents transient PowerID proof from depending on the final millisecond of a run.

Generated proof artifact:

```text
output/ce/powerid_confirmed/manifest.json
output/ce/powerid_confirmed/table.ct
```

`local.power_id` now emits:

```text
access      = read_only
value_type  = u32_optional
live_proof  = confirmed_live_nonnull
root        = LocalEntity
```

with recipe:

```text
0x4C8 : exact _-F5q
0xE8  : optional exact _-P17
0xE8  : exact PowerType
0x2C  : PowerID
```

Validation rules remain:

```text
null active Power => idle
non-null _-P17 must match exact current Traits
PowerType must match exact current Traits
PowerID must be non-zero
```

## Verdict

`local.power_id` is **CONFIRMED_FOR_CURRENT_BUILD / LIVE_NON_NULL_CONFIRMED**.

Phase 4A PowerID promotion is closed. Future builds must re-enter the build fingerprint + semantic rebind pipeline rather than inheriting this build's epoch-local pointers.
