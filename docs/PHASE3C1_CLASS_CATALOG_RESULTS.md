# Phase 3C.1 Class Catalog Results

## Outcome

The runtime class walk is **structurally gated** on this build.

```text
live walk-runtime-classes: gated=true classes=0
  reason=mnht_layout_unresolved bytes_read=1224 -> no catalog produced
exit code 34 (EXIT_MNHT_LAYOUT_UNRESOLVED)
```

No `Object` / `Entity` / `GameType` / `CameraController` runtime Traits were
resolved. No runtime class catalog was produced. No runtime-vs-static
comparison was produced (`compare-runtime-static` exit 30).

## Why

The walk resolves the MultinameTraitsHashtable first
(`resolve_named_traits`): header scoring → best candidate → `validate_table`
requiring `strong_candidate` (`occupied == size`, `invalid == 0`, sample
Stringp/Traits checks). The live header at `NT = 0x000001DE2D2080B0` failed
every candidate (see `PHASE3C1_LIVE_LAYOUT_REPIN.md`), so the walk refused
before enumerating a single Quad.

This is the correct, honest behavior: no layout was assumed to obtain a
successful catalog (Phase 3C.1 §43.30–31, "Do not guess a layout").

## What the walker is ready to do (gates pass)

The direct-Quad walker (`src/live/runtime/class_catalog.rs`) is fully
implemented and unit-tested against deterministic fake memory: it skips
`name == 0` slots, reads direct Stringp keys, resolves Traits values
directly (`resolve_traits_metadata`, never ClassClosure-or-Traits guessing),
requires exact Quad-name ↔ Traits-qname agreement for a validated class,
follows Traits → ClassClosure only through the documented
`traits_v2::CLASS_CLOSURE_OFFSET 0x28` relation with the bidirectional
`CLS_TRAITS == Traits` back-reference, and audits every occupied slot.

## Migration note

`output/live/runtime_class_catalog.json` on disk is the **migrated Phase 3C
gated artifact** (converted from the old `buckets_scanned` contract to the
Phase 3C.1 direct-Quad contract: `quads_scanned/occupied/empty/invalid/
table_address/quad_audit`). It is provenance, not a Phase 3C.1 walk product.

## Blocker for Phase 3D

A confirmed MultinameTraitsHashtable layout for AIR `714be535…` is required
before any runtime class can be enumerated from the validated pool.
