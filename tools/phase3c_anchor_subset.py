#!/usr/bin/env python3
"""Extract the Phase 3C structure-scoped anchor subset.

Reads output/runtime_anchor_catalog.json and filters anchors whose qualified
symbol or name matches one of the Phase 3C structure scopes. Writes a compact
report to stdout (the actual subset JSON is produced by the Rust tooling so the
catalog remains the single source of truth).
"""
import json
import io

SCOPES = [
    'playeravmcore', 'playertoplevel', 'codecontext', 'scriptplayer',
    'poolobject', 'abcenv', 'domain', 'domainenv',
    'traits', 'traits_v2', 'traits_v3', 'traitsbindings',
    'classclosure', 'vtable', 'scriptobject',
    'namespace', 'namespace_v2', 'multiname', 'constantpool',
]

c = json.load(io.open('output/runtime_anchor_catalog.json', encoding='utf-8'))
anchors = c['anchors']
print('total anchors in catalog:', len(anchors))
print('top-level keys:', list(c.keys()))

# Understand the anchor record shape.
print('\nFIRST RECORD KEYS:', list(anchors[0].keys()) if anchors else 'none')
print('SAMPLE:', json.dumps(anchors[0], indent=2)[:800] if anchors else '')

matched = []
for a in anchors:
    sym = str(a.get('qualified_symbol', '')).lower()
    name = str(a.get('name', '')).lower()
    qn = sym + ' ' + name
    scope = None
    for s in SCOPES:
        if s in qn:
            scope = s
            break
    if scope:
        matched.append((scope, a))

print('\n=== MATCHED BY SCOPE ===')
from collections import Counter
counts = Counter(m[0] for m in matched)
for s in SCOPES:
    print(f'  {s:20s} {counts.get(s, 0):4d}')
print('total matched:', len(matched))

print('\n=== SAMPLE RECORDS PER SCOPE (first 3) ===')
seen = set()
for scope, a in matched:
    if scope in seen:
        continue
    seen.add(scope)
    print(f'--- {scope} ---')
    for _s, r in [m for m in matched if m[0] == scope][:3]:
        print('  ', json.dumps({k: r.get(k) for k in
              ('qualified_symbol', 'name', 'value', 'category', 'status', 'hex',
               'source', 'source_line', 'comment')})[:300])

print('\n=== NONZERO / NON-PIN_REQUIRED PER SCOPE ===')
for s in SCOPES:
    recs = [a for sc, a in matched if sc == s]
    usable = [a for a in recs
              if str(a.get('status', '')).lower() != 'pin_required'
              and (a.get('value') or a.get('hex')) not in (0, '0', '0x0', None, '')]
    print(f'  {s:20s} usable={len(usable):3d}  pin_required={len(recs) - len(usable):3d}')
