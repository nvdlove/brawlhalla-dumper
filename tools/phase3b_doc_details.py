#!/usr/bin/env python3
"""Dump route checks, anchors, and warnings from the final Phase 3B probe output."""
import json
import io
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def load(rel):
    with io.open(os.path.join(BASE, rel), encoding='utf-8') as f:
        return json.load(f)


d = load('output/live/anchor_validation.json')
s = d['samples'][0]


def dump_route(route):
    for c in route.get('checks', []):
        print(' ', c['name'], '=', c.get('pass', c.get('passed')), '|', c['detail'])
    print(' status:', route.get('status'))


print('=== ROUTE A (playeravmcore_via_playertoplevel) sample 0 ===')
dump_route(s['route_a'])
print()
print('=== ROUTE B (host_via_playeravmcore) sample 0 ===')
dump_route(s['route_b'])
print()
print('=== ROUTE C (codecontext_via_playertoplevel) sample 0 ===')
dump_route(s['route_c'])
print()
print('=== ANCHORS (last captured sample) ===')
for a in d['anchors']:
    print(' ', a['qualified_symbol'], '| rva=', a['rva'], '| slot=', a['slot_address'],
          '| ptr=', a['observed_pointer'], '| status=', a['status'])
print()
print('=== WARNINGS ===')
for w in d['warnings']:
    print(' -', w)
print()
print('=== PROFILE ASSESSMENT ===')
print(json.dumps(d['profile_assessment'], indent=2))
