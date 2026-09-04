#!/usr/bin/env python3
"""Append Phase 3C.1 update sections to the six existing docs and refresh
the README verdict block."""
import io
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def append(p, section):
    path = os.path.join(BASE, p)
    s = io.open(path, encoding='utf-8', newline='').read()
    if not s.endswith('\n'):
        s += '\n'
    s += '\n' + section
    io.open(path, 'w', encoding='utf-8', newline='').write(s)
    print('updated', p)


# 1. Structure anchor audit — revoke heap_hashtable-as-namedTraits.
append('docs/PHASE3C_STRUCTURE_ANCHOR_AUDIT.md', '''---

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
layout did not validate (see `docs/PHASE3C1_LIVE_LAYOUT_REPIN.md`).''')

# 2. Runtime class walk — new walker contract.
append('docs/PHASE3C_RUNTIME_CLASS_WALK.md', '''---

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
empty-slot skip, closure backref agree/mismatch).''')

# 3. Phase 3C verdict — superseded for namedTraits.
append('docs/PHASE3C_VERDICT.md', '''---

## Phase 3C.1 update

For the namedTraits/class-registry question, this verdict is superseded by
`docs/PHASE3C1_VERDICT.md`. Phase 3C.1 added the MultinameTraitsHashtable
model and a dedicated live header probe; the probe returned `unresolved` for
AIR `714be535…`, so the class walk remains gated and the phase verdict stays
`NOT_READY_FOR_PHASE_3D_CLASS_TO_OBJECT_BRIDGE`.''')

# 4. AIR Tamarin discovery design — MNHT candidate model.
append('docs/AIR_TAMARIN_DISCOVERY_DESIGN.md', '''---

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
vtable-like).''')

# 5. Risk register — update Risk 20.
append('docs/PHASE3_RISK_REGISTER.md', '''---

## Phase 3C.1 update

**Risk 20 (namedTraits layout) refined**: the generic HeapHashtable
interpretation is revoked. The dedicated MultinameTraitsHashtable probe
tested 16 candidate layouts against the live header (AIR `714be535…`) and
all were rejected by the mandatory invariants; cross-registry corroboration
failed (namedTraits in a different heap region than +0x108/+0x110). The
layout remains the primary Phase 3D gate. New risk: the observed header's
`+0x00` word is a canonical pointer inside the AIR module, which is more
consistent with an object/vtable-prefixed structure than the historical
MultinameHashtable prefix — the field at `Q+0x188` itself may need repinning
in a later pass. The phase remains read-only; safety scan zero-hit.''')

# 6. README — refresh the verdict block.
append('README.md', '''### Phase 3C.1 (namedTraits MultinameHashtable repin)

```text
NOT_READY_FOR_PHASE_3D_CLASS_TO_OBJECT_BRIDGE   (Phase 3C.1)
```

`PoolObject::namedTraits` was modeled as a `MultinameTraitsHashtable` and a
dedicated live header probe (`probe-named-traits`) was added. The probe
returned `unresolved` for the current AIR build (`714be535…`): all 16 tested
header layouts were rejected by the mandatory invariants, so the class walk
remains gated (exit 34) and no runtime catalog was produced — honestly, not
by guessing a layout. See `docs/PHASE3C1_VERDICT.md`.''')

print('ALL DOC UPDATES APPLIED')
