#!/usr/bin/env python3
"""Create schemas/phase3c1_run_manifest.schema.json by cloning the Phase 3C
manifest schema contract (identical shape) with Phase 3C.1 identity."""
import io
import json
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
src = json.load(io.open(
    os.path.join(BASE, 'schemas', 'phase3c_run_manifest.schema.json'),
    encoding='utf-8'))
src['title'] = 'Phase 3C.1 run manifest'
src['description'] = (
    'Immutable record of the Phase 3C.1 live run: exact clean source commit, '
    'process epoch, commands, exit codes, budgets, and input/output hashes. '
    'Never claims a clean run unless the working tree was clean. Same contract '
    'as the Phase 3C manifest; the Phase 3C.1 run adds namedTraits layout '
    'probe and class-catalog outputs to the outputs list.')
out = os.path.join(BASE, 'schemas', 'phase3c1_run_manifest.schema.json')
io.open(out, 'w', encoding='utf-8', newline='').write(
    json.dumps(src, indent=2) + '\n')
print('wrote schemas/phase3c1_run_manifest.schema.json')
