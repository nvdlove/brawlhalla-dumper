# Phase 3C — Runtime vs Static Metadata Comparison

Command: `live compare-runtime-static --runtime output/live/runtime_class_catalog.json
--static output/as3_dump.json --out output/live/runtime_static_class_comparison.json`

Exit code **30** = `EXIT_CLASS_CATALOG_UNAVAILABLE`.

## Result

The comparison refused structurally before producing an artifact:

```text
runtime blocker (exit 30): runtime class catalog is gated or absent
```

The runtime class catalog is gated (`gated: true`, zero resolved classes), so
there is nothing honest to compare against the static AS3 model. Per Phase 3C
§36 a fake success file was **not** created; the refusal is the documented
result.

## Design

The comparison is metadata-to-metadata only (runtime QNames resolved through
the metadata graph vs the static `output/as3_dump.json` class table). It
never compares instance field values. Possible statuses per class:
`qname_match / super_match / interface_match / trait_count_match /
layout_match / partial_metadata_match / runtime_metadata_insufficient /
mismatch`.

## When it will run

Only after `walk-runtime-classes` produces a non-gated catalog (blocked on the
namedTraits hashtable layout, see `docs/PHASE3C_RUNTIME_CLASS_WALK.md`).
