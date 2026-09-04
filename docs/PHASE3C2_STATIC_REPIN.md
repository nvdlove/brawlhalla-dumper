# Phase 3C.2 — Current-Build Static Repin and Entity Identity

## Truth state

**LIVE_RUNTIME_CONFIRMED + SAVED_RUNTIME_ABC_CONFIRMED**

The dumper's approved read-only live commands executed successfully against the running current build and confirmed the PoolObject/MNHT/class-walk path. Direct MCP process-memory access remained unavailable and was not used as a bypass path.

## Exact Adobe AIR build

- Binary: `C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla\Adobe AIR\Versions\1.0\Adobe AIR.dll`
- SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

## Live confirmation on the current build

The read-only runtime path confirmed the corrected layout against the running game:

- `Q+0x0F8 -> m_loadedTraits` reached a valid current-layout `MultinameTraitsHashtable`.
- Current MNHT tuple `(storage=+0x08, size=+0x10, capacity=+0x14)` promoted to `confirmed_for_build`.
- The builtin/playerglobal class walk resolved `563/563` occupied entries with `0` invalid after the Traits-name repin.
- `AvmCore+0x78` was validated as the live-pool linked-list head.
- The live-pool traversal terminated cleanly with `663` pools (`index 0..662`), `cycle_detected=false`, `truncated=false`.
- Gameplay pool `#646` resolved `815/815` runtime classes with `0` invalid and yielded the runtime-extracted ABC used below.

The direct MCP process-memory primitive remained unavailable; all successful runtime evidence above came through the dumper's bounded read-only live commands.

## PoolObject correction

Current AIR constructor disassembly at RVA `0xFCCBC`, cross-checked against archived avmplus `PoolObject` member order, repins the registry fields as:

| PoolObject field | Offset |
| --- | ---: |
| `m_loadedTraits` | `Q+0x0F8` |
| `m_cachedTraits` | `Q+0x100` |
| `m_loadedScripts` | `Q+0x108` |
| `m_cachedScripts` | `Q+0x110` |

The Phase 3C.1 donor interpretation `*[Q+0x188] = namedTraits` is rejected for this build. `Q+0x188` lies inside the embedded `_method_name_indices` `DataList` beginning at `Q+0x180`; the observed pointer resolves into MMgc/GC context state rather than a `MultinameTraitsHashtable`.

## Current MultinameTraitsHashtable layout

AIR constructor/init/lookup disassembly (`0x13C148`, `0x13C310`, lookup family around `0x13C7CC`) establishes:

### Table

| Field | Offset |
| --- | ---: |
| vtable | `+0x00` |
| backing GC container | `+0x08` |
| size / occupied count | `+0x10` (`u32`) |
| capacity / numQuads | `+0x14` (`u32`) |

### Backing object

| Field | Offset |
| --- | ---: |
| vtable | `+0x00` |
| capacity mirror | `+0x08` |
| first Quad | `+0x10` |

Quad stride is `0x20`:

| Quad member | Offset |
| --- | ---: |
| name `Stringp` | `+0x00` |
| namespace | `+0x08` |
| `Traits*` | `+0x10` |
| API / multi-namespace metadata | `+0x18` |

Historical direct-`m_quads` layouts remain bounded diagnostic fallback only; they are not the primary current-build interpretation.

## Current Traits / TraitsBindings repin

Current AIR disassembly establishes the relevant `Traits` fields:

| Traits field | Offset |
| --- | ---: |
| base `Traits*` | `+0x10` |
| `PoolObject*` | `+0x78` |
| instance traits | `+0x80` |
| namespace | `+0x88` |
| name `Stringp` | `+0x90` |
| `m_tbref` weak reference | `+0xC8` |
| `m_tmref` | `+0xD0` |
| declaring scope | `+0xD8` |
| resolved total object size (including AS3 slots) | `+0xF8` |

AIR function `0xDD5A0` constructs `TraitsBindings` with:

| TraitsBindings field | Offset |
| --- | ---: |
| owner `Traits*` | `+0x10` |
| base `TraitsBindings*` | `+0x18` |
| bindings payload | `+0x20` |
| `slotCount` | `+0x28` (`u32`) |
| `methodCount` | `+0x2C` (`u32`) |
| slot size | `+0x30` |
| types-valid state | `+0x34` |

AIR accessors around `0xDD6DA` and `0xDFDED` independently dereference `Traits+0xC8` through the weak-reference helper and read `TraitsBindings+0x28`, confirming the `slotCount` path.

The dumper therefore exposes a slot count only when the weak reference resolves, the `TraitsBindings::owner` back-reference equals the originating `Traits`, and the count passes a bounded sanity check. Missing/cleared/invalid bindings remain zero rather than guessed.

## Current gameplay semantic identities

Saved runtime-extracted ABC:

- Artifact: `output/live/phase3c2/pool646_current.abc`
- SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`
- ABC version: 16/46
- Parsed classes: 815

All semantic aliases below are deliberately scoped to this exact ABC SHA-256 and are rechecked against structural fingerprints before promotion.

### Entity = `_-C1c`

- super: `Object`
- direct fields: `282`
- resolved instance size: `0x638`
- pools: u32 `175`, atom `72`, double `35`
- `Number`/double field at `0x5D8`
- `uint`/u32 fields at `0x170`, `0x1B0`, `0x238`, `0x23C`, `0x25C`
- atom field at `0x518` declares current `GameType` QName `_-76G`

### GameType = `_-76G`

- super: `Object`
- direct fields: `294`
- resolved instance size: `0x6F0`
- pools: u32 `152`, atom `140`, double `2`
- `Vector.<_-C1c>` at `0x580`
- scalar `_-C1c` at `0x600`
- independently linked from confirmed Entity through Entity `+0x518`

### CameraController = `_-W1X`

This fingerprint is unique among the 815 classes in the saved gameplay ABC:

- super: `Object`
- direct fields: `26`
- resolved instance size: `0xD8`
- pools: u32 `6`, atom `10`, double `10`
- `Vector.<_-C1c>` at `0x60`
- current GameType `_-76G` at `0x80`
- `flash.geom::Rectangle` anchors at `0x40`, `0x50`, `0x68`, `0x70`, `0x78`
- `Number` anchor at `0xD0`

`analyze-abc` emits all three as `confirmed_for_build`. A different ABC hash, missing structural invariant, changed field distribution, or broken relationship produces no inherited semantic mapping.

## Phase 3D semantic class-to-Traits bridge

The offline command:

```text
bridge-runtime-semantics \
  --runtime output/live/phase3c2/runtime_classes_pool646_structural.json \
  --abc-analysis audit/phase3c2_pool646_abc_analysis_v4.json \
  --out audit/phase3d_semantic_traits_bridge_v2.json
```

joins the exact-build ABC identities to the saved validated runtime class catalog. It fails closed unless every mapped runtime class is unique, `validated`, has the same resolved instance size as the ABC class, exposes nonzero Traits/pool addresses, and all mappings agree on one gameplay PoolObject.

Saved-process-epoch bridge result:

| Semantic class | Runtime QName | Saved Traits address | Size |
| --- | --- | --- | ---: |
| `Entity` | `_-C1c` | `0x000004A183EB4A88` | `0x638` |
| `GameType` | `_-76G` | `0x000004A183EC73F8` | `0x6F0` |
| `CameraController` | `_-W1X` | `0x000004A183885858` | `0xD8` |

All three resolve to gameplay PoolObject `0x000004A183A9D280` in the saved process epoch and share base Traits `0x000004A1833D9A88`.

These absolute addresses are **epoch evidence, not stable offsets or future-process addresses**. This section records the original Phase 3C.2 / early Phase 3D handoff boundary. Subsequent live work completed the concrete instance bridge, captured a non-empty validated Entity roster, promoted the local-controlled Entity, and then repinned current-build Entity ID/team/damage/position plus CameraController view fields. See `docs/PHASE3D_VERDICT.md` for the instance-bridge closure and `docs/PHASE3E_VERDICT.md` for the validated gameplay-field closure. The historical pending statements in the original Phase 3C.2 handoff are therefore superseded.

## Regression and fixture repairs

The strict ABC parser now correctly implements AVM2 constant-pool index-zero semantics (`count N` serializes `N-1` real entries). The synthetic SWF generator was repaired to encode string, namespace, and multiname counts accordingly. The generator also no longer hashes `SHA256SUMS.txt` into itself, restoring repeatable fixture manifests.

The stale class-catalog regression that treated `Traits+0x28` as a direct ClassClosure link was inverted: a plausible closure/back-reference pair at that historical offset must **not** be promoted.

## Validation

At the Phase 3C.2 / early Phase 3D handoff checkpoint:

- build-scoped `Entity`, `GameType`, and `CameraController` mapping tests: PASS
- semantic class-to-Traits bridge positive/negative tests: PASS
- semantic bridge JSON Schema positive/negative tests: PASS
- strict synthetic ABC fixture tests: PASS
- stale ClassClosure rejection test: PASS
- full core tests: `295/295` PASS
- schema tests: `80/80` PASS
- total: `375/375` PASS
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS

Historical Phase 3C and Phase 3C.1 reports remain preserved as evidence of the earlier hypothesis and failure mode. Their `Q+0x188` interpretation is superseded operationally by this document.
