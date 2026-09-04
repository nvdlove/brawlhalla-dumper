# Phase 7F — Loaded Cross-Asset Animation Corpus and Power Coverage Closure Verdict

Status: **PASS — CLOSED / FROZEN**

## Scope

Phase 7F expands the closed Phase 7E current-registry graph into an authenticated, read-only corpus of all `_-e4G` animation registries accepted from the exhaustive loaded-process scan, then joins that corpus against the exhaustive Phase 7E `PowerType -> CastAnim` metadata.

The corpus is address-free and does not claim that unloaded animation assets are resident.

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

## Loaded registry scan

- stage 1 bytes: **536,870,912**; truncated: **true**
- stage 2 bytes: **924,581,888**; truncated: **false**
- discovered `_-e4G` registry instances: **1,103**
- accepted unique registries: **1,091**
- rejected instances: **12**
- duplicate accepted registries: **0**

The 12 rejected candidates all failed closed during dependent Tamarin string validation. None contribute records to the accepted corpus.

## Animation corpus

Accepted corpus:

- unique registries: **1,091**
- total sequence records: **6,933**
- globally unique sequence names: **4,076**
- maximum sequences in one registry: **725** (`Animation_Emote.swf/a__EmoteAnimation`)

Large gameplay registries include:

- Pistols: 560
- Fists: 508
- Axe: 280
- Unarmed: 273
- Katar: 262
- Scythe: 236
- Spear: 227
- Hammer: 211
- Sword: 207
- Boots: 183
- Chakram: 156
- Orb: 143
- GreatSword: 134
- Bow: 129
- Lance: 125
- Cannon: 125

## Phase 7E parity

The loaded corpus contains exactly one registry keyed:

`Animation_Chakram.swf/a__ChakramAnimation`

Its **156 / 156** sequences exactly match the certified Phase 7E Chakram catalog across Power-independent stable fields:

- sequence ID
- name
- source start
- total frames
- loop start
- recover marker
- free marker

Difference count: **0**.

## Exhaustive Power -> animation corpus coverage

Phase 7E provides 3,709 authenticated PowerTypes:

- PowerTypes with non-null CastAnim: **1,357**
- unique CastAnim names: **1,056**

Phase 7F coverage against all accepted loaded registries:

- covered unique CastAnim names: **1,056 / 1,056 (100%)**
- uncovered unique CastAnim names: **0**
- covered PowerTypes with CastAnim: **1,357 / 1,357 (100%)**
- uncovered PowerTypes with CastAnim: **0**

Multiplicity remains explicit:

- CastAnim names found in exactly one registry: **938**
- CastAnim names found in multiple registries: **118**
- maximum registry multiplicity: **21** (`JumpLand`)
- registries referenced by at least one Power CastAnim: **22**

Therefore a CastAnim string alone is not always sufficient to identify the exact visual asset; registry/asset context remains required when a name is shared.

## Machine-readable artifacts

- `output/phase7f/animation_corpus.json`
- `output/phase7f/power_animation_corpus_coverage.json`
- `schemas/phase7f_animation_corpus.schema.json`
- `schemas/phase7f_power_animation_corpus_coverage.schema.json`

## Evidence boundary

Phase 7F proves the accepted animation registries present in the scanned process epoch and demonstrates complete name coverage for the exhaustive Power CastAnim set. It does **not** claim every possible non-Power cosmetic/map/UI animation asset was loaded at scan time.

## Final gate

- Rust tests: **383 / 383 PASS**
- schema / integration tests: **149 / 149 PASS**
- combined: **532 / 532 PASS**
- Clippy all-targets `-D warnings`: **PASS**
- `git diff --check`: **PASS**; 23 known line-ending warnings, 0 whitespace errors

## SHA-256

- `animation_corpus.json`: 9e8f550b22fcc8a5424c6d313365d4a384dcdb563d8db82c1967a95793e623b0
- `power_animation_corpus_coverage.json`: 99a1aa6f4205ccd15152112f8f74d6674af0138c45697ab505d0d98112c063fb
- animation corpus schema: 7f487cdbec993519fd993c0ee19b0ed5ac01b3e72f21db489a7627ffeefaf932
- coverage schema: 47ed83806e800227e0371a4a1ce85c0bd380d8002bdc1a51156507e9f682caa3

## Decision

**PHASE 7F CLOSED / FROZEN.**

Reopen only for a demonstrated defect or an explicitly scoped extension. Deeper entity/weapon/legend state-machine semantics belong in subsequent phases.