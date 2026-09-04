#!/usr/bin/env python3
import json
import io
import sys

sys.stdout.reconfigure(encoding='utf-8', errors='replace')

c = json.load(io.open('output/runtime_anchor_catalog.json', encoding='utf-8'))
anchors = c['anchors']

SCOPES = ['traits', 'heap_hashtable', 'namespace_set', 'hashtable_bucket',
          'domain', 'string', 'avmcore', 'methodinfo', 'slot', 'script_object',
          'scope_chain', 'vector']

print('=== TRAITS + HASHTABLE + DOMAIN + STRING USABLE ANCHORS ===')
for a in anchors:
    q = a['qualified_symbol']
    if a.get('status') == 'pin_required':
        continue
    if any(s in q for s in SCOPES):
        print(f"  {q} | {a.get('value')} {a.get('hex')} | {a.get('category')} | {a.get('status')} | {(a.get('comment') or '')[:150]}")
