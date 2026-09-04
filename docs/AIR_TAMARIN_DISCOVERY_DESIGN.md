# AIR / Tamarin Discovery Design

> **Historical design context.** Phase 3C.2 has since resolved the live QName/Traits path, repinned `m_loadedTraits` to `Q+0x0F8`, and validated `AvmCore+0x78` live-pool traversal. Keep this file as provenance; use `PHASE3C2_STATIC_REPIN.md` for current operational offsets.

**Input**: `output/runtime_anchor_catalog.json` (scoped names)
**Status**: design + **Phase 3B live anchor validation complete** (routes B and C
validated on the running process); runtime QName/Traits walker remains Phase 3C design.

## 1. Candidate routes

```mermaid
flowchart TD
    AIR["Adobe AIR module<br/>(fingerprinted hash)"] --> P[PLAYERAVMCORE_SLOT_RVA<br/>0x1219040 pinned_reference]
    AIR --> H[HOST_SLOT_RVA<br/>0x1219038 pinned_reference]
    AIR --> T[PLAYERTOPLEVEL_SLOT_RVA<br/>0x1218FF0 pinned_reference]
    P -->|vtable validation| AVM[PlayerAvmCore candidate]
    H -->|independent chain| AVM
    T -->|AvmCore back-reference| AVM
    AVM -->|HOST_BACKREF_OFFSET| CHK[host cross-check]
    AVM -->|vtable entries executable| V[VTABLE validation]
```

Every route requires, before promotion:
1. AIR module fingerprint match (or explicit unknown-build handling),
2. `RVA < module size` and `base + RVA` in-image,
3. readability of the target page,
4. pointer canonicality,
5. vtable validation,
6. an independent cross-check,
7. object-relationship validation.

**Phase 3B live result (2026-08-07, PID 17208):**

| Route | Relation | Result | Stable |
|---|---|---|---|
| A — PlayerAvmCore via PlayerToplevel | `T + 0x20 == P` | **FAIL** (`*[T+0x20] = 0x3B49FC3A030` ≠ P `0x59091B7C000`) | consistently failing |
| B — Host via PlayerAvmCore | `P + 0xAC0 == H` | **PASS** (`*[P+0xAC0] = 0x59091B77000` == H) | true |
| C — CodeContext via PlayerToplevel | `T + 0x120 == C` | **PASS** (`*[T+0x120] = 0x3B49F9B8380` == C) | true |

Both PlayerAvmCore and PlayerToplevel vtables match their historical RVAs
exactly (`0xE42880`, `0xECCA78`) and are plausible (in-AIR, entries
readable+executable).

## 2. Candidate historical fields (scoped, from the catalog)

| Structure | Candidate fields | Phase 3B status |
|---|---|---|
| `playeravmcore` | `HOST_BACKREF_OFFSET` 0xAC0, `ABC_ENV_OFFSET` 0xAD8, `ACTIVE_POOL_OFFSET` 0xAE8, `VTABLE_OFFSET` (0x0 pin_required) | `0xAC0` validated (route B); `0xAE8` valid; **`0xAD8` reads null — repin in 3C** |
| `playertoplevel` | `AVMCORE_BACKREF_OFFSET` 0x20, `CLASS_ARRAY_OFFSET`, `POOL_OBJECT_OFFSET` 0x100, `VTABLE_OFFSET` (0x0 pin_required) | vtable validated; **`0x20` does not point at P — repin in 3C**; `0x120` validated (route C) |
| `scriptplayer` | `ACTIVE_TOPLEVEL_OFFSET`, `ACTIVE_POOL_CACHE_OFFSET`, `SWF_PLAYER_OFFSET`, `VTABLE_OFFSET` (0x0 pin_required) | supporting only; vtable page non-exec (plausible=false) |
| `traits` | `SLOT_COUNT_OFFSET`, `SLOT_LIST_OFFSET` (0x0 pin_required) | design only |
| `traits_v2` | `COMBINED_SLOT_INDEX_OFFSET` 0xC8, `SLOT_ARRAY_OFFSET` 0x78, `SLOT_INDEX_HASHTABLE_OFFSET` 0x20 | design only |
| `traits_v3` | `SLOT_COUNT_U16_OFFSET` 0xF0, `SLOT_INIT_OFFSET` 0x98 | design only |
| `constantpool` / `namespace` / `namespace_v2` | `COUNT_OFFSET`, `CACHE_SLOT_OFFSET` 0x20, `VTABLE_OFFSET` (0x0 pin_required) | design only |

**Rule**: every design reference uses the fully qualified symbol from the
catalog (e.g.
`stratum::bot::dumper::tamarin_structs::playeravmcore::HOST_BACKREF_OFFSET`),
never a bare `HOST_BACKREF_OFFSET` — the catalog lists 51 duplicate
unqualified names. **No `PIN_REQUIRED` zero placeholder is ever a valid
runtime offset.** (Phase 3B honored this: no PIN_REQUIRED offset was used.)

## 3. Runtime QName / Traits walker audit

Route: `PlayerAvmCore -> PlayerToplevel / PoolObject / Domain -> namespace /
multiname resolver -> Traits registry -> class Traits -> ClassClosure / VTable
-> slot metadata -> live object`.

For each structure used, Phase 3C must list: required pinned fields, candidate
historical fields, unresolved PIN_REQUIRED fields, independent validation, and
a fallback.

**Audit conclusion**: the catalog contains 374 PIN_REQUIRED anchors and only
46 pinned references. The walker is **not** yet reliable — Phase 3B completed
the narrow fingerprint + anchor milestone instead, and Phase 3C may use the
walker only once the pinned-field budget is demonstrated per structure.

## 4. Open items carried from Phase 3B to Phase 3C

1. Route A back-reference: locate the real `PlayerToplevel → PlayerAvmCore`
   field on this build (historical `+0x20` holds a different pointer).
2. `ABC_ENV_OFFSET`: the active ABC environment is not at `P + 0xAD8` (null).
3. ScriptPlayer vtable page protection: verify why the vtable reports
   non-executable before using ScriptPlayer as anything but supporting evidence.
4. Cross-restart verification of the two validated routes (single-instance run
   so far).

---

## Phase 3C.1 update

`PoolObject::namedTraits` is now modeled as a `MultinameTraitsHashtable`
(candidate historical Tamarin semantics — `MULTINAME_HASHTABLE_PROVENANCE.md`).
A new `probe-named-traits` command repins the header live: bounded 0x80-byte
window, full qwords before u32 halves, mandatory invariants (numQuads
power-of-two, `size <= numQuads`, checked span, structural overlap rejection),
`occupied == size` for strong confirmation, cross-registry checks via
`Q+0x108` / `Q+0x110` / `Q+0x188`.

Live result on AIR `714be535…`: `unresolved` — no candidate validated.
Open design question: whether `Q+0x188` in this build points at the
historical MultinameHashtable at all, or at a differently-laid-out object
(the header's `+0x00` word is a canonical pointer inside the AIR module,
vtable-like).