#!/usr/bin/env python3
"""Make phase3c1_schemas_tests.py robust: patch the budget schema via
json load/modify/dump instead of exact-string matching (the schema file's
indentation differed from the script's assumption)."""
import io

p = 'tools/phase3c1_schemas_tests.py'
s = io.open(p, encoding='utf-8', newline='').read()

old = '''# ── 2. budget schema: add "candidate" status ────────────────────────────────
p = 'schemas/runtime_structure_budget.schema.json'
s = load(p)
old = '"enum": [\\n       "sufficient",\\n       "partially_sufficient",\\n       "insufficient"\\n      ]'
new = '"enum": [\\n       "sufficient",\\n       "partially_sufficient",\\n       "insufficient",\\n       "candidate"\\n      ]'
assert s.count(old) == 1, 'budget schema enum not found'
save(p, s.replace(old, new, 1))
print('patched schemas/runtime_structure_budget.schema.json (candidate status)')'''
new = '''# ── 2. budget schema: add "candidate" status ────────────────────────────────
p = 'schemas/runtime_structure_budget.schema.json'
budget_schema = json.loads(load(p))
status_enum = budget_schema['properties']['structures']['items']['properties']['status']['enum']
assert status_enum == ['sufficient', 'partially_sufficient', 'insufficient'], status_enum
status_enum.append('candidate')
save(p, json.dumps(budget_schema, indent=2) + '\\n')
print('patched schemas/runtime_structure_budget.schema.json (candidate status)')'''
assert s.count(old) == 1, 'budget section not found'
s = s.replace(old, new, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('phase3c1_schemas_tests.py fixed')
