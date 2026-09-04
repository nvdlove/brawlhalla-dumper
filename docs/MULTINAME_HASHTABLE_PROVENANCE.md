# MultinameHashtable Provenance

> **Historical model notice.** Phase 3C.2 current-build AIR disassembly supersedes the operational field/layout assumption below: `PoolObject::m_loadedTraits` is at `Q+0x0F8`, and current AIR wraps Quad storage behind a backing object. This file remains as donor/source provenance. See `PHASE3C2_STATIC_REPIN.md`.

Phase 3C.1 models `PoolObject::namedTraits` (`*[Q + 0x188]`) as a
`MultinameTraitsHashtable`. The layout below is **historical open-source
Tamarin evidence, paraphrased** — it is a *candidate model* until the exact
current Adobe AIR build confirms it live. It is NOT a claim about the modern
AIR binary.

## What historical Tamarin source establishes (paraphrased)

- `PoolObject` historically owns a member that points at a
  `MultinameTraitsHashtable` — a specialization of
  `MultinameHashtable<Traits*>` used for the "class by name" registry.
- A `MultinameHashtable<T>` holds:
  - `m_quads` — pointer to a **direct** `Quad<T>` array,
  - `size` — the number of occupied properties,
  - `numQuads` — the table capacity in Quad records.
- A historical `Quad<Traits*>` is exactly four machine words on x64
  (stride 0x20):
  1. `name` — Stringp key (`NULL` marks an **empty slot**),
  2. `namespace` — Namespacep (may be null),
  3. value — `Traits*`,
  4. API-version / multi-namespace metadata.
- Iteration walks the **direct `m_quads` array**; there is no
  `entries_buffer + 0x10` bucket header in this model.
- `numQuads` is a power of two; growth doubles it near an ~80% load
  threshold, so `size <= numQuads` is expected.

## What must be live-confirmed per build

| Property | Historical candidate | Required live proof |
|---|---|---|
| `m_quads` offset in the header | `{0x00..0x30}` | header invariants + direct Quad validation |
| `size` / `numQuads` offsets | u32 pair near `m_quads` | `numQuads` power-of-two, `size <= numQuads`, `occupied == size` |
| Quad stride | `0x20` | direct Quad enumeration |
| Quad field semantics | name/namespace/Traits/metadata | Stringp keys resolve; Traits pointers validate; key↔qname agreement |
| Container identity | `MultinameTraitsHashtable` | NOT a generic `HeapHashtable`; separate models (see `PHASE3C1_MULTINAME_HASHTABLE_AUDIT.md`) |

## Phase 3C.1 live outcome (AIR SHA-256 `714be535…`)

The live probe (`probe-named-traits`, 5 samples) **did not confirm** the
historical layout on this build: all 16 tested `(m_quads, size, numQuads)`
combinations were rejected by the mandatory invariants. Forensic details are
in `PHASE3C1_LIVE_LAYOUT_REPIN.md`. The historical model therefore remains a
candidate; nothing here should be cited as a current-AIR fact.

## Labeling rule

Any sentence in this repository describing a `MultinameTraitsHashtable`
offset or field must carry one of:

- `historical_public_tamarin_source` — the paraphrased model above,
- `generated_donor_reference` — the `tamarin_structs.rs` poolobject anchors,
- `current_live_observation` — the Phase 3C.1 probe,
- `current_build_confirmed` — would require a live layout that validated.

Phase 3C.1 achieved `current_live_observation` only; no offset reached
`current_build_confirmed`.
