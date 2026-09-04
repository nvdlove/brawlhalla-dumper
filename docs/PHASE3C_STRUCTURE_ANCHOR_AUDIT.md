# Phase 3C — Scoped Structure Anchor Audit

Authoritative source: `output/runtime_anchor_catalog.json` (generated from
`D:\projects\bh\stratum-main\generated\dumper\tamarin_structs.rs`).

Phase 3C projection: `output/runtime_structure_anchor_subset.json`
(192 anchors across 25 scopes; **156 usable nonzero**, 35 `PIN_REQUIRED`).
Generator: `tools/phase3c_anchor_subset.py`.

## Rules applied

- Every anchor retains its fully qualified symbol — unqualified duplicate
  names are never used.
- `PIN_REQUIRED` anchors with `value = 0` are **never** used as runtime
  offsets (`AnchorSet::offset` refuses them structurally).
- `value = 0, status = pin_required` is never promoted to a runtime offset.

## Pin-sufficiency budget

`output/runtime_structure_budget.json` (14 structures; generator
`tools/build_phase3c_subset_budget.py`):

| structure | status | notes |
|---|---|---|
| playeravmcore | sufficient | P root + pool/host relations |
| playertoplevel | sufficient | T root + pool/class-array relations |
| poolobject | sufficient | Q + namedTraits hashtable relation |
| heap_hashtable | partially_sufficient | entries/size/capacity layout is a candidate assumption |
| hashtable_bucket | partially_sufficient | stride 0x20 assumed, not pinned |
| traits | partially_sufficient | qname path usable; some older fields PIN_REQUIRED |
| string | sufficient | LENGTH/DATA/FLAGS/EXTERNAL pinned |
| multiname | partially_sufficient | NAME_STRING_OFFSET usable |
| namespace_set | partially_sufficient | COUNT/FIRST candidate, no usable anchors |
| classclosure | sufficient | CLS_TRAITS_OFFSET pinned_reference |
| abcenv | **insufficient** | no scoped anchors; relationship-only discovery |
| domainenv | partially_sufficient | primary/secondary candidate |
| traitsbindings | **insufficient** | slot metadata cannot be safely resolved |
| scriptobject | **insufficient** | no usable anchors |

`class_walk_feasible = true` **structurally** (pool + string + traits qname +
hashtable anchors exist), with explicit blockers: `abcenv`, `traitsbindings`,
`scriptobject`.

## How the budget was consumed

- Class-catalog walker gates on: validated PoolObject, validated namedTraits
  hashtable, pinned string layout, usable traits qname anchor.
- `TraitsBindings`/slot metadata is deliberately NOT walked (insufficient).
- `AbcEnv` discovery is relationship-driven only (P+0xAD8 + structural probe),
  never a blind scan.

## Live relationship result

The live run validated:

```text
*[P + 0xAE8] == *[T + 0x100] == 0x000003B49F9AFE50   (PoolObject, 2 routes)
DomainEnv chain -> Domain 0x000003B49F9AF280          (validated)
```

and did **not** validate the namedTraits hashtable layout on this build
(`size` at +0x10 read 2444709952, `entries` at +0x8 read 0x1010000), so the
class walk refused structurally (see `docs/PHASE3C_RUNTIME_CLASS_WALK.md`).

---

## Phase 3C.1 update

**Revoked**: the statement that `PoolObject::namedTraits` should be decoded
with the generic HeapHashtable header. `heap_hashtable` is now a diagnostic
model only. `PoolObject::namedTraits` is modeled as a
`MultinameTraitsHashtable` (candidate historical Tamarin semantics) with a
direct `Quad<Traits*>` array; see
`docs/MULTINAME_HASHTABLE_PROVENANCE.md` and
`docs/PHASE3C1_MULTINAME_HASHTABLE_AUDIT.md`.

The budget now lists `multiname_traits_hashtable` and `multiname_traits_quad`
as candidate scopes (`output/runtime_structure_budget.json`). The live
probe result is `unresolved` for AIR `714be535…` — the historical header
layout did not validate (see `docs/PHASE3C1_LIVE_LAYOUT_REPIN.md`).