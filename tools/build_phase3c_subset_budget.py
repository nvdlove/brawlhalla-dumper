#!/usr/bin/env python3
"""Generate the Phase 3C scoped anchor subset and structure pin budget.

Sources of truth:
  output/runtime_anchor_catalog.json  (authoritative, never mutated)

Outputs (deterministic; no timestamps):
  output/runtime_structure_anchor_subset.json
  output/runtime_structure_budget.json
"""
import hashlib
import io
import json
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')

SCOPES = [
    'playeravmcore', 'playertoplevel', 'codecontext', 'scriptplayer',
    'poolobject', 'abcenv', 'domain', 'domainenv',
    'traits', 'traitsbindings', 'classclosure', 'vtable', 'scriptobject',
    'namespace', 'multiname', 'constantpool', 'string', 'heap_hashtable',
    'namespace_set', 'hashtable_bucket', 'avmcore', 'scope_chain',
    'traits_v2', 'traits_v3', 'vector',
    # Phase 3C.1: candidate conceptual scopes (historical Tamarin semantics).
    # No catalog anchors exist; the live probe must repin their layout.
    'multiname_traits_hashtable', 'multiname_traits_quad',
]

# Prefixes that must be treated as their own scope (longest first) so that
# `traits_v2` does not collapse into `traits`.
SPECIFIC = ['traits_v2', 'traits_v3', 'traitsbindings', 'namespace_v2']


def scope_of(q):
    ql = q.lower()
    for s in SPECIFIC:
        if s in ql:
            return s
    for s in SCOPES:
        if s in ql:
            return s
    return None


def sha256_file(path):
    h = hashlib.sha256()
    with io.open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


cat_path = os.path.join(BASE, 'output', 'runtime_anchor_catalog.json')
catalog = json.load(io.open(cat_path, encoding='utf-8'))
cat_sha = sha256_file(cat_path)

anchors = []
per_scope = {}
for a in catalog['anchors']:
    q = a['qualified_symbol']
    sc = scope_of(q)
    if sc is None:
        continue
    rec = {k: a.get(k) for k in (
        'qualified_symbol', 'module_path', 'symbol', 'value', 'hex',
        'category', 'source_line', 'comment', 'status', 'build_scope',
        'validation_requirements', 'conflicts')}
    anchors.append(rec)
    per_scope.setdefault(sc, []).append(rec)

anchors.sort(key=lambda r: (scope_of(r['qualified_symbol']) or '',
                            r['qualified_symbol']))

pin_required = [a for a in anchors if a.get('status') == 'pin_required']
usable = [a for a in anchors if a.get('status') != 'pin_required'
          and a.get('value') not in (0, '0', '0x0', None, '')]

subset = {
    'schema_version': '1',
    'source': 'output/runtime_anchor_catalog.json',
    'source_sha256': cat_sha,
    'scopes': SCOPES,
    'anchors': anchors,
    'summary': {
        'total': len(anchors),
        'pin_required': len(pin_required),
        'usable_nonzero': len(usable),
        'per_scope': {s: len(v) for s, v in sorted(per_scope.items())},
    },
    'warnings': [
        'historical reference data; every anchor must be re-validated against the live build',
        'no PIN_REQUIRED zero anchor may be used as a runtime offset',
        'multiname_traits_hashtable / multiname_traits_quad are candidate '
        'conceptual structures (historical Tamarin semantics); no catalog '
        'anchors exist and live repin is required (Phase 3C.1)',
    ],
}

out = os.path.join(BASE, 'output', 'runtime_structure_anchor_subset.json')
io.open(out, 'w', encoding='utf-8', newline='').write(
    json.dumps(subset, indent=2) + '\n')
print('wrote output/runtime_structure_anchor_subset.json'
      f' ({len(anchors)} anchors)')

# ── Structure pin budget ──────────────────────────────────────────────────────
STRUCTURES = [
    ('playeravmcore', 'P root; pool/env/host relations',
     ['P+0xAE8==T+0x100 pool', 'P+0xAC0==H'], 'sufficient'),
    ('playertoplevel', 'T root; pool/class-array relations',
     ['T+0x100 pool', 'T+0xD8 class array'], 'sufficient'),
    ('poolobject', 'active pool + class-by-name registry',
     ['P+0xAE8 == T+0x100 (2 independent)', 'Q+0x188 namedTraits reachable'],
     'sufficient'),
    ('heap_hashtable', 'generic MMgc hashtable structures (diagnostic only; '
     'NOT the PoolObject::namedTraits container)',
     ['entries/size/capacity generic header sane'], 'partially_sufficient'),
    ('multiname_traits_hashtable', 'PoolObject::namedTraits container (Phase 3C.1)',
     ['Q+0x188 -> m_quads direct Quad array', 'numQuads power-of-two',
      'size <= numQuads', 'occupied == size'], 'candidate'),
    ('multiname_traits_quad', 'direct Quad<Traits*> record',
     ['+0x00 Stringp name', '+0x08 Namespacep', '+0x10 Traits* value',
      '+0x18 apisAndMultiNS'], 'candidate'),
    ('hashtable_bucket', 'traits/classclosure lookup',
     ['bucket+0x10 value pointer', 'bucket+0x18 chain flag'], 'partially_sufficient'),
    ('traits', 'class metadata / slot layout',
     ['traits_v3 QNAME 0x88', 'traits_v2 SUPER 0x18'], 'partially_sufficient'),
    ('string', 'runtime class-name reading',
     ['LENGTH +0x20 pinned', 'FLAGS +0x24 pinned', 'DATA +0x10 pinned'], 'sufficient'),
    ('multiname', 'qname -> name string', ['NAME_STRING_OFFSET 0x8'], 'partially_sufficient'),
    ('namespace_set', 'namespace resolution', ['COUNT 0x30', 'FIRST 0x38'],
     'partially_sufficient'),
    ('classclosure', 'class -> traits', ['CLS_TRAITS 0x8 pinned'], 'sufficient'),
    ('abcenv', 'ABC environment', [], 'insufficient'),
    ('domainenv', 'Domain/DomainEnv chain', ['PRIMARY_DOMAIN 0xD0', 'SECONDARY_DOMAIN 0xD8'],
     'partially_sufficient'),
    ('traitsbindings', 'traits name/slot binding', [], 'insufficient'),
    ('scriptobject', 'instance metadata', [], 'insufficient'),
]


def scope_anchors(sc):
    return [a for a in anchors if scope_of(a['qualified_symbol']) == sc]


def usable_of(sc):
    return [a for a in scope_anchors(sc) if a.get('status') != 'pin_required'
            and a.get('value') not in (0, '0', '0x0', None, '')]


def pin_req_of(sc):
    return [a for a in scope_anchors(sc) if a.get('status') == 'pin_required']


structures = []
for name, needed, rels, status in STRUCTURES:
    u = usable_of(name)
    p = pin_req_of(name)
    structures.append({
        'structure': name,
        'required_for': [x.strip() for x in needed.split(';')] if needed else [],
        'usable_nonzero_anchors': [a['qualified_symbol'] for a in u],
        'candidate_anchors': [a['qualified_symbol'] for a in u
                              if a.get('status') == 'candidate'],
        'pin_required': [a['qualified_symbol'] for a in p],
        'conflicting_anchors': sorted({
            c for a in u for c in (a.get('conflicts') or [])}),
        'minimum_relationships_needed': list(rels),
        'status': status,
        'reason': '',
    })

REASONS = {
    'heap_hashtable': 'kept as a diagnostic model only; not the namedTraits container',
    'multiname_traits_hashtable': 'candidate historical Tamarin model; the header '
                                  'must be repinned live (Phase 3C.1 probe)',
    'multiname_traits_quad': 'candidate historical Quad layout; stride 0x20 must '
                             'be live-validated',
}
for _s in structures:
    if _s['structure'] in REASONS:
        _s['reason'] = REASONS[_s['structure']]

core = {s['structure']: s['status'] for s in structures}
feasible = all(core.get(k) == 'sufficient'
               for k in ('poolobject', 'string', 'classclosure'))
blockers = [s['structure'] for s in structures if s['status'] == 'insufficient']

budget = {
    'schema_version': '1',
    'source': 'output/runtime_anchor_catalog.json',
    'source_sha256': cat_sha,
    'structures': structures,
    'class_walk_feasible': feasible,
    'class_walk_blockers': blockers,
    'verdict': (
        'qname-level class catalog may be feasible: PoolObject::namedTraits is '
        'modeled as a MultinameTraitsHashtable (candidate historical model) that '
        'requires live repin before traversal; heap_hashtable is no longer the '
        'namedTraits container. TraitsBindings/slot metadata and AbcEnv remain '
        'insufficient and must be reported unresolved'
        if feasible else 'class walk blocked by insufficient pins'),
    'warnings': [
        'statuses are static-budget estimates; live validation may overturn them',
        'reference_only anchors require per-use empirical validation',
        'multiname_traits_hashtable / multiname_traits_quad are candidate '
        'historical Tamarin models: no catalog anchors exist and their layout '
        'must be repinned live (Phase 3C.1 probe) before namedTraits traversal',
    ],
}

out = os.path.join(BASE, 'output', 'runtime_structure_budget.json')
io.open(out, 'w', encoding='utf-8', newline='').write(
    json.dumps(budget, indent=2) + '\n')
print('wrote output/runtime_structure_budget.json')
print('class_walk_feasible:', feasible, '| blockers:', blockers)
