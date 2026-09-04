#!/usr/bin/env python3
"""Fix draft-07 nullable-$ref issues and migrate the committed Phase 3C
runtime_class_catalog.json to the Phase 3C.1 direct-Quad contract."""
import io
import json
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def load(p):
    return io.open(os.path.join(BASE, p), encoding='utf-8').read()


def save(p, s):
    io.open(os.path.join(BASE, p), 'w', encoding='utf-8', newline='').write(s)


# ── 1. probe schema: nullable refs via anyOf ────────────────────────────────
p = 'schemas/named_traits_layout_probe.schema.json'
s = load(p)
old = '"named_traits_header": { "type": ["object", "null"], "$ref": "#/definitions/header" },'
new = ('"named_traits_header": {\n'
       '          "anyOf": [ { "$ref": "#/definitions/header" }, { "type": "null" } ]\n'
       '        },')
assert s.count(old) == 1, 'header ref'
s = s.replace(old, new, 1)

old = '"selected_layout": { "type": ["object", "null"], "$ref": "#/definitions/layout_candidate" },'
new = ('"selected_layout": {\n'
       '          "anyOf": [ { "$ref": "#/definitions/layout_candidate" }, { "type": "null" } ]\n'
       '        },')
assert s.count(old) == 1, 'selected_layout ref'
s = s.replace(old, new, 1)

old = '"table": { "type": ["object", "null"], "$ref": "#/definitions/table" },'
new = ('"table": {\n'
       '          "anyOf": [ { "$ref": "#/definitions/table" }, { "type": "null" } ]\n'
       '        },')
assert s.count(old) == 1, 'table ref'
s = s.replace(old, new, 1)

old = ('              "best_layout": {\n'
       '                "type": ["object", "null"],\n'
       '                "$ref": "#/definitions/layout_candidate"\n'
       '              },')
new = ('              "best_layout": {\n'
       '                "anyOf": [\n'
       '                  { "$ref": "#/definitions/layout_candidate" },\n'
       '                  { "type": "null" }\n'
       '                ]\n'
       '              },')
assert s.count(old) == 1, 'best_layout ref'
s = s.replace(old, new, 1)

save(p, s)
print('fixed schemas/named_traits_layout_probe.schema.json nullable refs')

# ── 2. migrate the committed Phase 3C class catalog to the new contract ─────
p = 'output/live/runtime_class_catalog.json'
doc = json.loads(load(p))
assert 'buckets_scanned' in doc, 'expected old contract file'
assert doc.get('gated') is True, 'expected the gated Phase 3C artifact'

# Contract migration (Phase 3C.1 direct-Quad shape): buckets -> direct quads.
new_doc = {
    'gated': True,
    'table_address': '0x0',
    'gate_reason': (
        'Phase 3C gated evidence migrated to the Phase 3C.1 direct-Quad '
        'contract: namedTraits layout not confirmed at the Phase 3C run'
    ),
    'gates': [],
    'quads_scanned': 0,
    'occupied': 0,
    'empty': 0,
    'invalid': 0,
    'class_count': 0,
    'classes': [],
    'quad_audit': [],
    'wanted': doc.get('wanted', []),
}
for g in doc.get('gates', []):
    name = g.get('name', '')
    if name == 'named_traits_hashtable_validated':
        name = 'named_traits_layout_confirmed'
    new_doc['gates'].append({
        'name': name,
        'passed': g.get('passed', False),
        'detail': g.get('detail', ''),
    })
save(p, json.dumps(new_doc, indent=2) + '\n')
print('migrated output/live/runtime_class_catalog.json to the new contract')
