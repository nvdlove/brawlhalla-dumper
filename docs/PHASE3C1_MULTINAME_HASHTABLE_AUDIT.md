# Phase 3C.1 MultinameHashtable Audit

> **Historical / superseded operationally by Phase 3C.2.** This audit records the failed `Q+0x188` hypothesis. Current-build AIR uses `PoolObject::m_loadedTraits` at `Q+0x0F8` with wrapped Quad storage; see `PHASE3C2_STATIC_REPIN.md`.

## What changed

Phase 3C stopped honestly because the class walker decoded
`PoolObject::namedTraits` (`*[Q + 0x188]`) with a **generic HeapHashtable**
layout (`+0x08` entries buffer, `+0x10` low-u32 size, `+0x14` low-u32
capacity, `entries + 0x10` buckets). The live header rejected that model, and
the old reader had no alternative to offer.

Phase 3C.1 replaces that interpretation:

- `heap_hashtable` and `multiname_traits_hashtable` are now **separate,
  explicit container types**. Nothing in the namedTraits path uses the
  generic bucket model any more.
- A dedicated `MultinameTraitsHashtable` model lives in
  `src/live/runtime/mnht.rs` with a direct `Quad<Traits*>` array model
  (stride 0x20).
- `read_generic_heap_hashtable` is retained **only** as a diagnostic in the
  probe command (`old_generic_model`) to show why the old reading is rejected
  (Phase 3C.1 §5: "do not delete those models if they may be useful
  elsewhere").
- The anchor subset / structure budget now list `multiname_traits_hashtable`
  and `multiname_traits_quad` as candidate scopes; `heap_hashtable` is no
  longer listed as the required container for namedTraits enumeration
  (`output/runtime_structure_anchor_subset.json`,
  `output/runtime_structure_budget.json`).

## Model (candidate — see `MULTINAME_HASHTABLE_PROVENANCE.md`)

```text
MultinameTraitsHashtable
  m_quads  -> direct Quad<Traits*> array
  size     -> occupied count
  numQuads -> power-of-two capacity

Quad<Traits*>  (x64, stride 0x20)
  +0x00 Stringp name          (0 => empty slot)
  +0x08 Namespacep
  +0x10 Traits* value
  +0x18 apisAndMultiNS        (NOT generic collision flags)
```

## Header-layout probe (Phase 3C.1 §7–§11)

`probe-named-traits` derives Q fresh (P+0xAE8 and T+0x100 agreement), reads
`NT = *[Q + 0x188]`, dumps the bounded 0x80-byte header window (full qwords
**before** u32 halves), and mechanically scores every `(m_quads, size,
numQuads)` combination for `m_quads` offsets `{0x00..0x30}` with the pair
bounded to `±0x20` of the tested offset.

Mandatory header invariants:

- `m_quads` canonical, 8-aligned, readable;
- `numQuads` power of two, `<= MAX_MNHT_QUADS` (16384);
- `size <= numQuads`;
- direct array span `m_quads + numQuads*0x20` computed with checked
  arithmetic and fully readable;
- **u32 pairs whose qword windows overlap the m_quads qword itself are
  structurally rejected** (Phase 3C.1 §32; a canonical pointer's halves must
  never form an accepted pair by coincidence).

Promotion (§11): header arithmetic alone → `candidate`; header + direct Quad
validation (`occupied == size`, sample Stringp/Traits checks) →
`strong_candidate`; + repeated samples across all samples and
cross-registry agreement → `confirmed_for_build`.

## What is provably separate now

| Concern | Generic HeapHashtable | MultinameTraitsHashtable |
|---|---|---|
| Used for namedTraits | never | always (candidate model) |
| Header fields | entries/size/capacity | m_quads/size/numQuads |
| Iteration | `entries + 0x10` buckets | direct `m_quads` array |
| Quad key | `+0x10` bucket value | `+0x00` direct Stringp |
| Phase 3C.1 status | diagnostic only | live probe verdict: unresolved |

## Current status

The live probe (AIR `714be535…`) returned **unresolved**: no candidate
passed the mandatory invariants. See `PHASE3C1_LIVE_LAYOUT_REPIN.md` and
`PHASE3C1_VERDICT.md`.
