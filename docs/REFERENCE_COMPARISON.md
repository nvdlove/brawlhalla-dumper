# Reference Comparison — Phase 2.2A Truth Repair

## Stable reference offsets (`references/stable.txt`)

Source kind: `user_provided_stable_reference`. These values are reference
evidence, not live-verified by this tool.

| Offset | Claimed field | Tool result | Confidence | Notes |
|---|---|---|---|---|
| `0x5D8` | Damage (double) | `static_match` → `Entity.damage` (Number) | high | exact name + type + offset |
| `0x4C0` | VisualBase | `static_mismatch` | none | offset collides with `Entity.inputHandler`; no semantic identity |
| `0x490` | CurrentFloorPtr/Platform | `semantic_alias_candidate` → `prevGroundPlatform` / `groundPlatform` (SegmentData) | medium | alias by name/type; not an exact semantic match |
| `0x3E8` | HeroType/Legend pointer | `static_mismatch` | none | offset collides with `Entity.loadouts`; no semantic identity |

Offset equality alone never produces a `static_match`. Match concepts used:
`offset_match`, `name_match`, `type_match`, `semantic_alias_match`,
`verified_static_match`.

## Historical layout comparison (dump `Entity` vs reference `§_-S5s§`)

| Metric | Result |
|---|---|
| pool_counts_match | true (175 u32 / 72 atom / 35 double) |
| instance_size_match | true (0x638) |
| memory_layout_shape | 282 / 282 (sorted by kind then offset) |
| declaration_order | 99 / 282 (source/trait order) |
| semantic anchors | 7 / 7 match at identical offsets |
| identity_assessment | strong_candidate |

Semantic anchors (all match): `damage` 0x5D8, `Game` 0x518, `playerID` 0x170,
`entityID` 0x25C, `teamIndex` 0x1B0, `posX` 0x23C, `posY` 0x238.

The two layout metrics are deliberately separate: pool-shape equality is not
treated as declaration-order equality.

## Message reference (`minioffsets.txt` — the real separator-format file)

`message.txt` does not exist under `D:\projects\bh`; the real reference file
`minioffsets.txt` was parsed and compared.

- 7 sections: ENTITY, PHYSOBJECT, VELOCITY, LEGEND, LEVEL, CAMERA, RUNTIME ITEM
- 44 table entries, 5 pointer chains, 0 parse warnings
- Matching is section-scoped (ENTITY → `Entity` class only)

Selected ENTITY results:

| Symbol | Offset | Status | Match |
|---|---|---|---|
| Team | 0x1A8 | stale_candidate | current `Entity.teamIndex` is 0x1B0 |
| Damage | 0x5D8 | match | `Entity.damage` (Number) |
| Level | 0x518 | ambiguous | `Entity.Game` (GameType) at same offset, different name |
| Legend | 0x3E8 | ambiguous | `Entity.loadouts` at same offset, different name |

Non-ENTITY sections (PHYSOBJECT, VELOCITY, CAMERA, LEGEND, LEVEL,
RUNTIME ITEM) resolve to `reference_only` / `missing_from_dump` unless the
corresponding class is statically comparable. Pointer chains are emitted once
as `pointer_chain_step` records.

## Tamarin constants

858 constants parsed from `stratum-main/generated/dumper/tamarin_structs.rs`
(categorized / unknown counts in `output/reference_comparison.json`).
