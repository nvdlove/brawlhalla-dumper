#!/usr/bin/env python3
"""Dump Phase 3B route check details, modules.json shape, and budget keys."""
import json
import io
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def load(rel):
    with io.open(os.path.join(BASE, rel), encoding='utf-8') as f:
        return json.load(f)


print('=== MODULES.JSON SHAPE ===')
m = load('output/live/modules.json')
print('top keys:', list(m.keys()))
print('schema_version:', m.get('schema_version'))
mods = m.get('modules') or m.get('module_list') or []
print('module count:', len(mods))
if mods:
    print('first entry:', json.dumps(mods[0]))
    for e in mods:
        if e.get('module_name') and 'AIR' in str(e.get('module_name')):
            print('AIR entry:', json.dumps(e))
            break

print()
for label, rel in [('STRICT', 'output/live/anchor_validation_strict.json'),
                   ('PROBE', 'output/live/anchor_validation.json')]:
    d = load(rel)
    print(f'=== {label}: ROUTE CHECKS ===')
    for r in d.get('routes', []):
        print('route:', r['name'], '| status:', r['status'])
        for c in r.get('checks', []):
            print('   check:', c.get('name'), '| passed:', c.get('passed'), '| detail:', c.get('detail', ''))
        for n in r.get('notes', []):
            print('   note:', n)
    print(f'=== {label}: SAMPLE 0 ROUTE CHECKS ===')
    s0 = d.get('samples', [{}])[0]
    for rk in ('route_a', 'route_b', 'route_c', 'routes'):
        if rk in s0:
            print(' ', rk, json.dumps(s0[rk])[:400])
    print(f'=== {label}: RECURSIVE KEY SEARCH (read|bytes|budget) ===')
    hits = []

    def walk(o, path=''):
        if isinstance(o, dict):
            for k, v in o.items():
                p = f'{path}.{k}' if path else k
                if any(t in k.lower() for t in ('read', 'byte', 'budget')):
                    hits.append((p, v))
                walk(v, p)
        elif isinstance(o, list):
            for i, v in enumerate(o[:2]):
                walk(v, f'{path}[{i}]')

    walk(d)
    for p, v in hits:
        print(' ', p, '=', json.dumps(v)[:200])
    print(' sample keys:', list(s0.keys()))
    print(' top keys:', list(d.keys()))
    print()
