# Phase 4H verdict — authenticated Tamarin String ABI + human-readable gameplay names

Status: **PASS — HUMAN-READABLE SCORING / ITEM / POWER NAMES CONFIRMED IN RUST SNAPSHOT, GENERATED CE MANIFEST, REAL CHEAT ENGINE DASHBOARD, AND FRESH SELF-HEALING REBIND**

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Current gameplay ABC SHA-256:

`ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Scope

Phase 4H adds human-readable names without introducing ID lookup tables or weakening the existing numeric semantic gates. Numeric `ScoringID`, `ItemID`, and `PowerID` remain authoritative. A name is published only when the live Tamarin `String` object itself passes the bounded runtime decoder; otherwise the consumer falls back to the numeric ID.

The generated CE table remains read-only. Phase 4H does not add memory writes, freezes, Auto Assembler mutation, debugger/injection behavior, or anti-cheat bypass behavior.

## Corrected current AIR / Tamarin String ABI

The earlier runtime reader treated bit `0x04` as an external-chunk indirection. Current Tamarin source and live memory prove the actual layout:

- `String +0x10` — `m_buffer` union;
- `String +0x18` — `m_extra` union;
- `String +0x20` — `m_length` characters;
- `String +0x24` — `m_bitsAndFlags`;
- width bit `0` — 8-bit string;
- width bit `1` — UTF-16 string;
- type `0` — dynamic;
- type `1` — static;
- type `2` — dependent;
- type `3` — rejected/reserved.

For a dependent String:

`characters = master.m_buffer + dependent.m_buffer.offset_bytes`

The offset is in **bytes**, regardless of string width. The decoder validates the master String, requires the master to be direct (not dependent/reserved), requires matching width, checks byte alignment for UTF-16, checks `start + child_length <= master_length`, caps length at 512 characters, uses checked arithmetic, and rejects invalid UTF-16.

Implementation:

- `src/live/runtime/strings.rs`

Focused String regression coverage includes dynamic, static, dependent UTF-8, dependent UTF-16, master-range rejection, dependent-master rejection, reserved type rejection, oversized length rejection, null direct buffer rejection, and invalid UTF-16 rejection.

## Current-build name field mappings

| Semantic | Typed object | Field | Value |
| --- | --- | ---: | --- |
| scoring name | `ScoringType` | `+0xD8` | Tamarin `String*` (`_-L2a`) |
| held item / weapon name | `ItemType` | `+0x168` | Tamarin `String*` (`_-i3r`) |
| active Power name | `PowerType` | `+0x340` | Tamarin `String*` (`_-b4t`) |

All three parent objects are already authenticated by exact current-build `ScriptObject -> AVM VTable -> Traits*` identity before the corresponding name pointer is used.

## Direct live ABI proof

### ScoringType

The live dependent String backing `ScoringType +0xD8` resolved to:

`TRAINING`

for live `ScoringID = 8`.

The direct dependent-string reconstruction used the live master buffer plus the child byte offset and produced the exact eight-character scoring name without an ID lookup table.

### ItemType

An authenticated live `ItemType` with `ItemID = 103` decoded:

`Sword`

Later fresh-rebind acceptance independently decoded:

`ItemID = 133 -> Orb`

This demonstrates the path is dynamic rather than hardcoded for one weapon.

### PowerType

An authenticated saved live `PowerType` with `PowerID = 37` decoded:

`SwordSide`

The integrated 20-sample Phase 4H run additionally decoded multiple active names, including:

- `SwordDown`
- `SwordDownHit`
- `SwordAirDown`
- `SwordAirDownHit`
- `SwordNeutral`
- `SwordNeutralCombo`

Real CE acceptance later observed:

`PowerID = 1115 -> OrbAirSideMiss`

## Rust gameplay snapshot integration

Phase 4H extends the existing snapshots with optional decoded name values:

- `held_item.item_name`
- `active_power.power_name`
- `match_life_settings.scoring_name`

It also preserves the underlying epoch-local String addresses for diagnostic evidence:

- `item_name_string_address`
- `power_name_string_address`
- `scoring_name_string_address`

A failed/missing String decode does **not** invalidate an otherwise valid ItemID, PowerID, or ScoringID chain. This is deliberate fail-safe degradation: numeric identity survives; the optional label is omitted.

Authoritative integrated live run:

`output/live/phase4h/names_snapshot_current.json`

SHA-256:

`36ed83ca3c0d7ef195ceea09c8446a841c72332dccea9965f524946c36faaf47`

Observed across 20 samples:

- scoring name: `TRAINING` in `20/20` samples;
- item name: `Sword` in `20/20` samples;
- active Power names observed naturally during the same bounded run;
- Phase 4A combat status remained validated;
- Phase 4F/status + match context remained validated.

## CE semantic manifest

Phase 4H expands the generated manifest from 34 to **37 read-only semantic symbols**:

- `match.scoring_name`
- `local.item_name`
- `local.power_name`

The manifest adds an explicit `string_optional` value type. Each name recipe includes typed parent-object traversal, the current String field offset, `read_tamarin_string`, bounded-length validation, and dependent-master range validation.

All three name symbols report:

`confirmed_live_name_for_pinned_build`

The name proof is build-scoped and safe only under the exact AIR SHA-256 gate above.

Authoritative fresh-rebind manifest:

`output/ce/phase4h_rebind_final/manifest.json`

SHA-256:

`a8381430c67bf813f367d4d60366412d24cb07f84724fb09d2215d13054ceb3c`

## Generated Cheat Engine consumer

The generated Lua now contains its own bounded `tamarin_string()` decoder. It independently reads the current process each timer tick and supports current dynamic/static/dependent Tamarin Strings.

Display behavior is fail-safe:

- when a name validates: `Orb (ItemID 133)` / `OrbAirSideMiss (PowerID 1115)` / `TRAINING (ScoringID 8)`;
- when a name does not validate: the corresponding numeric ID remains visible;
- idle active Power remains `Idle`;
- unarmed state remains `Unarmed`.

The generated table contains no guarded memory-write, Auto Assembler, debugger, injection, or freeze API used by this project boundary.

## Real installed Cheat Engine acceptance

Source table:

`output/ce/phase4h_rebind_final/table.ct`

SHA-256:

`c77493098ac8e82526361ecf7d180404c50f2904a870cad232135fed228a61f9`

Observed against the real Brawlhalla process:

- dashboard status: `VALID / soft-healed current epoch`;
- match mode: `TRAINING (ScoringID 8)`;
- held item: `Orb (ItemID 133) [weapon]`;
- active Power: `OrbAirSideMiss (PowerID 1115)`;
- validation remained `build + roots + roster + combat + movement + status + match context OK`;
- mode remained `READ ONLY / no write or freeze code`.

Machine-readable acceptance summary:

`output/live/phase4h/ce_acceptance.json`

## Fresh self-healing rebind acceptance

A clean output directory was used:

`output/ce/phase4h_rebind_final/`

Command:

```text
brawlhalla-dumper ce-rebind --out-dir output/ce/phase4h_rebind_final --pool-index 646 --max-scan-mib 1024 --pretty
```

Result:

- all `9 / 9` stages passed;
- elapsed time: approximately `40.3 s`;
- 815 current runtime classes recovered;
- exact gameplay ABC re-extracted;
- semantic Traits bridge rebuilt;
- live roots / roster independently rediscovered;
- fresh gameplay snapshot generated;
- fresh manifest generated with **37 read-only symbols**;
- fresh generated `.CT` includes the Tamarin String reader and name-aware dashboard.

The fresh one-sample rebind snapshot itself decoded:

- `ScoringID 8 -> TRAINING`;
- `ItemID 133 -> Orb`;
- active Power was idle in that one sample, while build-scoped Power-name live proof is retained from the authenticated Phase 4H active-Power evidence.

## Regression coverage

Phase 4H integration adds/extends tests so names are decoded through production code paths:

- combat snapshot test asserts `ItemID 103 -> Sword`;
- combat snapshot test asserts active Power `-> SwordSide`;
- match-settings test asserts `ScoringID 8 -> TRAINING`;
- runtime String tests cover all supported String representations and malformed cases;
- CE generator tests keep enforcing read-only output.

## Verdict

**PHASE 4H HUMAN-READABLE NAME RESOLUTION IS CLOSED FOR THE CURRENT PINNED BUILD.**

The dumper and generated self-healing CE table now expose human-readable scoring-mode, item/weapon, and active-Power names directly from authenticated live Tamarin String objects, with numeric fallback and no hardcoded ID-to-name table.
