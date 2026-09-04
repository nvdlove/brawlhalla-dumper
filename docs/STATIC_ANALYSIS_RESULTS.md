# Static Analysis Results — Phase 2.2A Truth Repair

Real corpus: `D:\projects\bh\gamefiles` (792 `.as` files).

## Inventory (`output/inventory.json`)

| Metric | Value |
|---|---|
| .as files | 792 |
| class files | 785 |
| interface files | 7 |
| unique class QNames | 784 |
| duplicate QNames | 1 (MessageTrigger) |
| malformed | 0 |
| read errors | 0 |
| namespace/package helpers | 0 |
| interface-as-class-failure warnings | 0 |
| absolute Windows paths in canonical output | 0 |

## AS3 class dump (`output/as3_dump.json`)

- 784 classes, 14 warnings (built-in parent lookups and the duplicate-QName
  note only).
- No interface parse-failure warnings. All 7 interfaces are excluded from
  class layout with a single informational warning.
- Canonical warnings and paths are workspace-relative with `/`.

## Player / Entity discovery (`output/player_discovery.json`)

Winner: **Entity**, score **150**, confidence **high**.

Semantic fields resolved by exact name (with type checks):

| Role | Field | Offset | Resolution |
|---|---|---|---|
| damage | damage : Number | 0x5D8 | exact_name |
| game_ref | Game : GameType | 0x518 | exact_name |
| player_id | playerID : uint | 0x170 | exact_name |
| entity_id | entityID : uint | 0x25C | exact_name |
| team_index | teamIndex : uint | 0x1B0 | exact_name |
| pos_x | posX : uint | 0x23C | exact_name |
| pos_y | posY : uint | 0x238 | exact_name |
| current_floor | groundPlatform : SegmentData | 0x488 | alias |

`bounceThresholdX` is never selected as damage; `_SafeStr_18377:GameActor`
is never selected as the primary Game reference.

## Determinism

All four canonical outputs are byte-identical across two runs
(full SHA-256 values under `evidence/phase2_2a_truth_repair/determinism/`).

## JSON Schema validation

All five outputs validate against the strengthened schemas
(`schemas/*.schema.json`) using the `jsonschema` crate. Nine negative tests
prove malformed nested records are rejected.
