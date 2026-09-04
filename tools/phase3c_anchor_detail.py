#!/usr/bin/env python3
"""Dump full records for Phase 3C runtime-relevant anchors + string-layout search."""
import json
import io

c = json.load(io.open('output/runtime_anchor_catalog.json', encoding='utf-8'))
anchors = c['anchors']

WANT = [
    'playeravmcore::HOST_BACKREF_OFFSET', 'playeravmcore::ABC_ENV_OFFSET',
    'playeravmcore::ACTIVE_POOL_OFFSET', 'playertoplevel::AVMCORE_BACKREF_OFFSET',
    'playertoplevel::POOL_OBJECT_OFFSET', 'playertoplevel::CODE_CONTEXT_OFFSET',
    'playertoplevel::CLASS_ARRAY_OFFSET',
    'poolobject::', 'classclosure::CLS_TRAITS_OFFSET',
    'classclosure::FIRST_ATOM_STATIC_OFFSET', 'classclosure::STRIDE',
    'multiname::NAME_STRING_OFFSET', 'constantpool::',
    'namespace::TRAITS_HASHTABLE_OFFSET', 'TRAITS_REGISTRY_OFFSET_FROM_ANCHOR',
    'codecontext::', 'scriptplayer::',
]

FIELDS = ('qualified_symbol', 'symbol', 'value', 'hex', 'category', 'status',
          'source_line', 'build_scope', 'comment', 'conflicts')


def short(a, maxlen=220):
    out = {}
    for f in FIELDS:
        v = a.get(f)
        if isinstance(v, str) and len(v) > maxlen:
            v = v[:maxlen] + '…'
        out[f] = v
    return out


seen = set()
for a in anchors:
    q = a['qualified_symbol']
    for w in WANT:
        if w in q:
            if q in seen:
                break
            seen.add(q)
            print('---', q)
            print(json.dumps(short(a), indent=1)[:1500])
            break

print()
print('=== STRING-LAYOUT SEARCH (any anchor with string/stringp/length/chars) ===')
for a in anchors:
    q = a['qualified_symbol']
    txt = f"{q} {a.get('symbol','')} {a.get('comment','')}".lower()
    if any(k in txt for k in ('::string', 'stringp', 'string_length',
                              'string_chars', 'string_offset', 'wchar')):
        print(' ', q, '|', a.get('value'), a.get('hex'), a.get('status'),
              '|', (a.get('comment') or '')[:120])

print()
print('=== AVMCORE-scoped anchors (abc_env / stringpool relations) ===')
for a in anchors:
    q = a['qualified_symbol']
    if 'avmcore::' in q and a.get('status') != 'pin_required':
        print(' ', q, '|', a.get('value'), a.get('hex'), a.get('category'), a.get('status'),
              '|', (a.get('comment') or '')[:110])
