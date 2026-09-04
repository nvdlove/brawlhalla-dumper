#!/usr/bin/env python3
"""Build `output/live/phase3c1_run_manifest.json` from the captured live
evidence (evidence/phase3c1/...).

Commands read their exact command lines from each evidence folder's
command.txt so the manifest never drifts from what actually ran.
"""
import datetime
import hashlib
import io
import json
import os
import re
import subprocess

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')

# Clean commit the Phase 3C.1 live reads were executed from (all commands ran
# from this exact HEAD with a clean source tree).
LIVE_SOURCE_COMMIT = '7f3ccf5b4d426075e7221d5a0d3a3719438462ed'


def sha256_file(rel):
    if not os.path.exists(os.path.join(BASE, rel)):
        return None
    h = hashlib.sha256()
    with io.open(os.path.join(BASE, rel), 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def read(rel):
    p = os.path.join(BASE, rel)
    if not os.path.exists(p):
        return ''
    with io.open(p, encoding='utf-8', errors='replace') as f:
        return f.read()


def git(*args):
    try:
        return subprocess.run(
            ['git'] + list(args), cwd=BASE, capture_output=True, text=True
        ).stdout.strip()
    except Exception:
        return ''


version = re.search(r'^version\s*=\s*"([^"]+)"', read('Cargo.toml'), re.M)
tool_version = version.group(1) if version else 'unknown'
head = git('rev-parse', 'HEAD')
dirty = bool(git('status', '--short', '--', 'src', 'tests', 'schemas', 'Cargo.toml', 'Cargo.lock'))

fp = json.loads(read('output/live/runtime_fingerprint.json'))
pid = fp['process']['pid']
start_time = fp['process']['start_time']
exe_sha = fp['process']['exe_sha256']
air_sha = fp['air']['sha256']
air_base = fp['air']['module_base']


def bytes_for(folder, out_rel):
    """Prefer the printed bytes_read=N; fall back to the output JSON's
    read_budget_actual when the command does not print one."""
    stdout_text = read(os.path.join('evidence/phase3c1', folder, 'stdout.txt'))
    m = re.search(r'bytes_read=(\d+)', stdout_text)
    if m:
        return int(m.group(1))
    if out_rel and os.path.exists(os.path.join(BASE, out_rel)):
        try:
            doc = json.loads(read(out_rel))
            for key in ('read_budget_actual', 'bytes_read'):
                if isinstance(doc, dict) and isinstance(doc.get(key), int):
                    return doc[key]
            agg = doc.get('aggregate') if isinstance(doc, dict) else None
            if isinstance(agg, dict) and isinstance(agg.get('bytes_read'), int):
                return agg['bytes_read']
        except Exception:
            pass
    return 0


RUNS = [
    ('fingerprint', 'fingerprint',
     read(os.path.join('evidence/phase3c1/fingerprint', 'command.txt')).strip(),
     'output/live/runtime_fingerprint.json', 1 << 20),
    ('header_probe', 'probe-named-traits',
     read(os.path.join('evidence/phase3c1/header_probe', 'command.txt')).strip(),
     'output/live/named_traits_layout_probe.json', 8 << 20),
    ('class_catalog', 'walk-runtime-classes',
     read(os.path.join('evidence/phase3c1/class_catalog', 'command.txt')).strip(),
     'output/live/runtime_class_catalog.json', 32 << 20),
    ('static_comparison', 'compare-runtime-static',
     read(os.path.join('evidence/phase3c1/static_comparison', 'command.txt')).strip(),
     'output/live/runtime_static_class_comparison.json', 0),
]

commands = []
for folder, name, command, out_rel, budget in RUNS:
    ev = os.path.join('evidence/phase3c1', folder)
    stdout_text = read(os.path.join(ev, 'stdout.txt'))
    commands.append({
        'command': command,
        'exit_code': int(read(os.path.join(ev, 'exit_code.txt')) or -1),
        'started_at_utc': read(os.path.join(ev, 'started_at_utc.txt')).strip(),
        'finished_at_utc': read(os.path.join(ev, 'finished_at_utc.txt')).strip(),
        'stdout': stdout_text,
        'stderr': read(os.path.join(ev, 'stderr.txt')),
        'bytes_read': bytes_for(folder, out_rel),
        'budget_bytes': budget,
    })

inputs = [
    {'logical_name': 'runtime_fingerprint', 'path': 'output/live/runtime_fingerprint.json',
     'sha256': sha256_file('output/live/runtime_fingerprint.json')},
    {'logical_name': 'runtime_structure_anchor_subset',
     'path': 'output/runtime_structure_anchor_subset.json',
     'sha256': sha256_file('output/runtime_structure_anchor_subset.json')},
    {'logical_name': 'runtime_structure_budget', 'path': 'output/runtime_structure_budget.json',
     'sha256': sha256_file('output/runtime_structure_budget.json')},
    {'logical_name': 'as3_dump', 'path': 'output/as3_dump.json',
     'sha256': sha256_file('output/as3_dump.json')},
]

outputs = []
for rel in [
    'output/live/runtime_fingerprint.json',
    'output/live/modules.json',
    'output/live/named_traits_layout_probe.json',
    'output/live/multiname_traits_layout_profile.json',
    'output/live/runtime_class_catalog.json',
    'output/live/runtime_static_class_comparison.json',
]:
    sha = sha256_file(rel)
    if sha is not None:
        outputs.append({'path': rel, 'sha256': sha})

probe = json.loads(read('output/live/named_traits_layout_probe.json'))
probe_status = probe.get('aggregate', {}).get('status', '?')

manifest = {
    'schema_version': '1',
    'tool_version': tool_version,
    'git_commit': head,
    'live_source_commit': LIVE_SOURCE_COMMIT,
    'evidence_commit': LIVE_SOURCE_COMMIT,
    'created_at_utc': datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'),
    'selected_pid': pid,
    'process_start_time': start_time,
    'exe_sha256': exe_sha,
    'air_sha256': air_sha,
    'air_base': air_base,
    'working_tree_clean_before_live': not dirty,
    'inputs': inputs,
    'outputs': outputs,
    'commands': commands,
    'read_budgets': {
        'fingerprint': 1 << 20,
        'probe_named_traits': 8 << 20,
        'walk_runtime_classes': 32 << 20,
    },
    'warnings': [
        'probe-named-traits exit 0 but status=unresolved: no MultinameTraitsHashtable header candidate validated for AIR 714be535... (16 candidate layouts tested, all rejected; reasons in the probe artifact)',
        'walk-runtime-classes exit 34 (EXIT_MNHT_LAYOUT_UNRESOLVED): the class walk is structurally gated because the namedTraits layout cannot be confirmed; no Phase 3C.1 runtime catalog was produced',
        'output/live/runtime_class_catalog.json on disk is the migrated Phase 3C gated artifact (direct-Quad contract migration), NOT a Phase 3C.1 walk product',
        'compare-runtime-static exit 30: refused because the runtime class catalog is gated or absent; no comparison artifact produced',
        'forensic header reading: NT+0x00 = 0x7FFD3BCDB3C0 (canonical pointer INTO the AIR module, vtable-like); NT+0x10 full qword = 0x59091B75040 (span unmapped at every nearby numQuads); no coherent power-of-two size/numQuads pair in the 0x80 window',
        'cross-registry layout agreement failed: PoolObject+0x108/+0x110 objects live near Q (0x3B49F...) but +0x188 namedTraits (0x1DE2D...) is in a different heap region',
        'git_status entries at run time were regenerated live outputs/evidence dirs only; source scope (src/tests/schemas/Cargo) was clean',
    ],
}

out = os.path.join(BASE, 'output/live/phase3c1_run_manifest.json')
with io.open(out, 'w', encoding='utf-8', newline='') as f:
    f.write(json.dumps(manifest, indent=2) + '\n')
print('wrote output/live/phase3c1_run_manifest.json')
print('probe status:', probe_status, '| commands:', len(commands),
      '| outputs:', len(outputs))
