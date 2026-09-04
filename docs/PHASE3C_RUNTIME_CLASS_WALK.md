# Phase 3C — Runtime Class Walk

> **Historical / superseded operationally by Phase 3C.2.** The `Q+0x188` named-traits assumption below is rejected on the current build. The corrected live path is `PoolObject+0x0F8 -> m_loadedTraits -> backing+0x10 Quad[]`; see `PHASE3C2_STATIC_REPIN.md`.

Command: `live walk-runtime-classes` → `output/live/runtime_class_catalog.json`
(exit code **25** = `EXIT_POOL_UNRESOLVED`, mapped from the failing
`named_traits_hashtable_validated` gate).

## Gates (structural refusal, no heap-scan fallback)

| gate | live result |
|---|---|
| pool_validated (2 routes agree) | **true** |
| named_traits_hashtable_validated (bounded size/capacity, readable entries) | **false** |
| string_layout_pinned (LENGTH/DATA/FLAGS usable) | **true** |
| traits_qname_anchor (traits_v3::QNAME_OFFSET usable) | **true** |

## Why the walk refused

The validated PoolObject `Q = 0x000003B49F9AFE50` links to a readable
object at `*[Q + 0x188] = 0x000001DE2D2080B0`, but the heap_hashtable layout
does not hold up on this build:

```text
+0x10 size     = 2444709952   (unbounded garbage -> size check fails)
+0x14 capacity = 1424         (plausible but insufficient alone)
+0x08 entries  = 0x0000000001010000  (entries+0x10 span unreadable)
```

Because the size/count invariants fail, the walker **cannot trust** the
bucket count or the entries buffer, so it refuses to enumerate classes rather
than guess a registry layout. This is the honest failure path mandated by the
master prompt: no synthetic/static names, no raw-string heap scan.

## Output artifact

`output/live/runtime_class_catalog.json` is the structured failure document:

```json
{
  "gated": true,
  "gate_reason": "namedTraits not validated",
  "buckets_scanned": 0,
  "class_count": 0,
  "classes": [],
  "wanted": [ { "name": "Object", "resolved": false, ... },
              { "name": "Entity", "resolved": false, ... },
              { "name": "GameType", "resolved": false, ... },
              { "name": "CameraController", "resolved": false, ... } ]
}
```

No class was resolved. **Object / Entity / GameType runtime metadata proof is
NOT achieved in Phase 3C.**

## Exact missing pins (the Phase 3D blockers)

1. **namedTraits hashtable layout**: the correct `size`/`entries` fields of
   the heap_hashtable behind `PoolObject::NAMED_TRAITS_HASHTABLE` (+0x188)
   for this AIR build. Current candidate offsets read garbage.
2. **AbcEnv**: no scoped anchors; `P+0xAD8` null. An alternative
   relationship-driven route (e.g. through the validated DomainEnv chain) was
   not pinned.
3. **TraitsBindings / slot metadata**: `insufficient` — class slot/layout
   metadata cannot be resolved yet (not required for a QName-only catalog,
   but required for the Entity 282-field cross-check).

Until (1) is resolved, no class can be enumerated from the validated pool,
and Phase 3D's class-to-object bridge cannot be justified.

---

## Phase 3C.1 update

The walker no longer consumes a generic HeapHashtable. It consumes a
validated `MultinameTraitsHashtable` (`src/live/runtime/class_catalog.rs`):
direct Quad iteration (stride 0x20), `name == 0` slots skipped, direct
Stringp keys, direct Traits values (no ClassClosure-or-Traits guessing),
exact Quad-name ↔ Traits-qname agreement, and ClassClosure only via the
documented Traits → ClassClosure relation with the bidirectional
`CLS_TRAITS == Traits` back-reference.

The live walk on this build is gated (exit 34, `mnht_layout_unresolved`):
no runtime catalog was produced. The walker's direct-Quad path is covered by
deterministic fake-memory tests (key↔qname agreement, mismatch rejection,
empty-slot skip, closure backref agree/mismatch).