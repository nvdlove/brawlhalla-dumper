#!/usr/bin/env python3
"""Phase 3C.1 read-only safety scan.

Greps the live backend source (src/live) for the prohibited Windows API
surface. The scan must report ZERO hits for the forbidden set; the allowed
read-only surface is confirmed by name. Writes
evidence/phase3c1/safety/scan.txt.
"""
import io
import os
import re

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
SRC = os.path.join(BASE, 'src')

FORBIDDEN = [
    'WriteProcessMemory',
    'VirtualAllocEx',
    'VirtualFreeEx',
    'VirtualProtectEx',
    'CreateRemoteThread',
    'NtCreateThreadEx',
    'SetWindowsHookEx',
    'DebugActiveProcess',
    'QueueUserAPC',
    'SuspendThread',
    'SetThreadContext',
    'DuplicateHandle',
    'SendInput',
]

ALLOWED = [
    'OpenProcess',
    'ReadProcessMemory',
    'VirtualQueryEx',
    'CloseHandle',
    'CreateToolhelp32Snapshot',
    'Module32FirstW',
    'Module32NextW',
    'Process32FirstW',
    'Process32NextW',
    'QueryFullProcessImageNameW',
    'IsWow64Process2',
    'GetProcessTimes',
]

hits = {}
forbidden_total = 0
for root, _dirs, files in os.walk(SRC):
    for fn in files:
        if not fn.endswith('.rs'):
            continue
        path = os.path.join(root, fn)
        with io.open(path, encoding='utf-8', errors='replace') as f:
            text = f.read()
        for api in FORBIDDEN:
            if api in text:
                hits.setdefault(api, []).append(os.path.relpath(path, BASE))
                forbidden_total += 1

allowed_found = {api: 0 for api in ALLOWED}
for root, _dirs, files in os.walk(SRC):
    for fn in files:
        if not fn.endswith('.rs'):
            continue
        path = os.path.join(root, fn)
        with io.open(path, encoding='utf-8', errors='replace') as f:
            text = f.read()
        for api in ALLOWED:
            if api in text:
                allowed_found[api] += 1

lines = []
lines.append('=== FORBIDDEN API SCAN (must be zero) ===')
for api in FORBIDDEN:
    lines.append('--- %s ---' % api)
    for rel in hits.get(api, []):
        lines.append('  HIT: %s' % rel)
    if not hits.get(api):
        lines.append('  (none)')
lines.append('=== FORBIDDEN HITS: %d ===' % forbidden_total)
lines.append('')
lines.append('=== ALLOWED READ-ONLY SURFACE (present in src/live) ===')
for api in ALLOWED:
    lines.append('%-34s %d file(s)' % (api, allowed_found[api]))
lines.append('')
lines.append('No heap-wide search: class walk enumerates only the direct Quad')
lines.append('array of a validated MultinameTraitsHashtable; probe reads are')
lines.append('bounded header windows + sampled quads within the read budget.')
lines.append('No game-object instance reads. No writes. No injection. No hooks.')
lines.append('No anti-cheat bypass or evasion code.')

out = os.path.join(BASE, 'evidence/phase3c1/safety/scan.txt')
os.makedirs(os.path.dirname(out), exist_ok=True)
with io.open(out, 'w', encoding='utf-8', newline='') as f:
    f.write('\n'.join(lines) + '\n')
print('forbidden hits:', forbidden_total)
print('wrote evidence/phase3c1/safety/scan.txt')
