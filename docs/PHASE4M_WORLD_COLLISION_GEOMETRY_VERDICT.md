# Phase 4M — World Collision Geometry Verdict

## Verdict

**PASS / CLOSED FOR PINNED BUILD**

Phase 4M now resolves current-cast collision geometry from local PowerType frame data into world-space placement for the proven target-method families, including active and background `_-P17` instances. The implementation remains read-only and fail-soft for unsupported anchor families.

## Build Pin

- Brawlhalla executable SHA-256: `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f`
- Adobe AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- AIR PE timestamp: `0x66D58B62`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- Gameplay pool: `646`
- Runtime class catalog: `815` classes
- Anchor profile: `exact_known_build`

Canonical rebind: `output/ce/phase4m_rebind_final/`

## Current Runtime Fields

| Meaning | Current field |
|---|---|
| Entity power handler | `Entity+0x4C8 -> _-F5q` |
| Background power vector | `_-F5q+0xE0 -> _-T4J : Vector.<_-P17>` |
| Active power | `_-F5q+0xE8 -> _-P17` |
| Attack-start facing latch | `_-P17._-b27 @ +0x28` |
| Fire gate | `_-P17._-J4P @ +0x50` |
| Cast index | `_-P17._-ME @ +0xB4` |
| Live cast/collision origin | `_-P17._-M5t : Point @ +0xC8` |
| Initial/source cast origin | `_-P17._-23R : Point @ +0xD8` |
| PowerType | `_-P17._-uM @ +0xE8` |
| TargetMethod | `PowerType._-A3W @ +0x20` |
| Center X / Y | `_-c2Y +0x518` / `_-d4b +0x510` |
| Radius X / Y | `_-U6a +0x358` / `_-H12 +0x350` |
| Collision remap | `_-p57 +0x4A0` |

`_-M5t` is validated as a current AIR Point object and is used by the current `_-P17._-L28` collision-placement path.

## Source-Pinned Placement Semantics

Current `_-P17._-L28` selects world placement by `PowerType._-A3W`:

| A3W | Semantic family | World placement |
|---:|---|---|
| `1/6/8/9/10/14` | entity-origin family | entity collision origin + `b27`-mirrored local CenterOffset |
| `3` | Path | `M5t` |
| `5` | RangedAoE | `M5t` + `b27`-mirrored local CenterOffset |
| `13` | Collider | `M5t` + current CenterOffset - mapped previous/first CenterOffset |

Additional current-source semantics identified during closure include `UseCollisionAsTargetPos` (`PowerType._-22H @ +0x68`), which can update `M5t` from a collision-contact/result position. Combo source/target propagation is deliberately retained as a later expansion rather than guessed into this phase.

## Live Acceptance

All canonical acceptance captures are four-sample frozen/stable proofs:

| Family | Evidence | Live result |
|---|---|---|
| Entity origin / A3W 1 | `output/live/phase4m/ce_entity_origin_active_final_bundle.json` | `BaseNeutral`, PowerID 1; validated world geometry |
| Path / A3W 3 | `output/live/phase4m/jiro_path_m5t_exact.json` | `SwordSmashDownShinobi`, PowerID 1910; `M5t` world geometry 4/4 |
| RangedAoE / A3W 5 | `output/live/phase4m/aurus_ranged_aoe_supported.json` | `ChakramSmashDownGroundActualGladiator`, PowerID 3158; `M5t` world geometry 4/4 |
| Collider / A3W 13 | `output/live/phase4m/qinghua_background_collider_exact.json` | background PowerIDs 3237/3238; `T4J` + `M5t` world placement 4/4; PowerID 3238 has live geometry |

Evidence SHA-256:

- entity-origin bundle: `c37423d931e3ad35bce3b8e3a807d096b29abb24995c1297b35df4bef2a51fcd`
- Path: `1a515c010a8f696c65eda69824254f170dada10bc5c064559113de87fdac3d54`
- RangedAoE: `f1ab248791ada5fd375bfd5942e51ab416f54cc7e94584660a21485c4ea5bc3e`
- Collider/background: `4bb4e8c3aaec5f3d14081f4cb54f99fa2eff26aa42c4cca8d9cea0c5f13aba03`

## Friend CT Acceleration

`D:\projects\games\bh\Brawlhalla.CT` was used as a semantic lead corpus during closure. Its historical labels `CastOrigin`, `InitialCastOrigin`, facing/mirroring fields, and PowerType property names materially shortened the current-source search. All addresses were independently remapped through the pinned current SWF/ABC before use; no historical offset was promoted solely because the CT claimed it.

The reusable crosswalk and trust policy are documented in `docs/FRIEND_CT_ACCELERATION.md`.

## Quality Gate

Post-update gate:

- `cargo fmt -- --check`: PASS
- Rust unit tests: **359 / 359 PASS**
- schema/integration tests: **84 / 84 PASS**
- total tests: **443 / 443 PASS**
- `cargo clippy -- -D warnings`: PASS
- `cargo build`: PASS
- live `ce-rebind`: PASS, 9 steps, 815 runtime classes, active local snapshot
- generated manifest: 71 semantic symbols
- generated CE table: read-only

Canonical output hashes after final rebind:

- manifest: `52c3dfbf1734a5efc9f504c7928b66b5c9cea2394136a57e2790d582148dacf0`
- table: `9976e1da50140e49d875ae3447687dd01fbf0ba01d3e835e3e1efbe9036779e3`
- ABC analysis: `628feb02835acb2dc9bfe522e3b0b12bc924c86a2dc8fd060587745cc8e818b3`
- semantic bridge: `7a5f158e76b0cd6859c448292db5fa494b090ff0525714e017d08275bd1e82ce`
- instance roots: `a378e088846d1353836ca5050b55d590416789b91b5473eca4846646ce9f54c2`
- gameplay snapshot: `522a0645d982412af4e7bd8720d22e8b67ac34bad6ddf4e24a946e2180ccc268`

## Boundary

Unsupported target/list-anchor families remain optional and cannot invalidate the core gameplay snapshot. No game-memory mutation is required by Phase 4M or by the generated project CE table.

**Phase 4M is closed for this pinned build.**