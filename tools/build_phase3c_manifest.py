#!/usr/bin/env python3
"""Build `output/live/phase3c_run_manifest.json` from the captured live evidence.

Reads the evidence/phase3c/{repin,runtime_metadata,class_walk,static_comparison}
folders (command/exit_code/timestamps/stdout/stderr), SHA-256s of the live
outputs, the fingerprint (process identity), and git state.

The manifest distinguishes:
  live_source_commit  -> the clean commit the live reads executed from
  evidence_commit     -> HEAD when the evidence was captured (same for the run)
  final_commit        -> HEAD after docs/evidence are committed (added later)
"""
import datetime
import hashlib
import io
import json
import os
import re
import subprocess

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')

# The clean commit the Phase 3C live reads were executed from (all four
# commands ran from this exact HEAD with a clean tree).
LIVE_SOURCE_COMMIT = 'b0523c393c152477cde2ac43eccc1b893f2daf71'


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

RUNS = [
    ('repin', 'repin-runtime',
     'cargo run -- live repin-runtime --fingerprint output/live/runtime_fingerprint.json '
     '--repeat 5 --delay-ms 100 --out output/live/runtime_repin_profile.json --pretty',
     'output/live/runtime_repin_profile.json', 8 << 20),
    ('runtime_metadata', 'inspect-avm-runtime',
     'cargo run -- live inspect-avm-runtime --fingerprint output/live/runtime_fingerprint.json '
     '--repeat 5 --delay-ms 100 --out output/live/runtime_metadata_discovery.json --pretty',
     'output/live/runtime_metadata_discovery.json', 16 << 20),
    ('class_walk', 'walk-runtime-classes',
     'cargo run -- live walk-runtime-classes --fingerprint output/live/runtime_fingerprint.json '
     '--repeat 5 --delay-ms 100 --out output/live/runtime_class_catalog.json --pretty',
     'output/live/runtime_class_catalog.json', 32 << 20),
    ('static_comparison', 'compare-runtime-static',
     'cargo run -- live compare-runtime-static --runtime output/live/runtime_class_catalog.json '
     '--static output/as3_dump.json --out output/live/runtime_static_class_comparison.json --pretty',
     'output/live/runtime_static_class_comparison.json', 0),
]

commands = []
for folder, name, command, out_rel, budget in RUNS:
    ev = os.path.join('evidence/phase3c', folder)
    stdout_text = read(os.path.join(ev, 'stdout.txt'))
    m = re.search(r'bytes_read=(\d+)', stdout_text)
    bytes_read = int(m.group(1)) if m else 0
    commands.append({
        'command': command,
        'exit_code': int(read(os.path.join(ev, 'exit_code.txt')) or -1),
        'started_at_utc': read(os.path.join(ev, 'started_at_utc.txt')).strip(),
        'finished_at_utc': read(os.path.join(ev, 'finished_at_utc.txt')).strip(),
        'stdout': stdout_text,
        'stderr': read(os.path.join(ev, 'stderr.txt')),
        'bytes_read': bytes_read,
        'budget_bytes': budget,
    })

inputs = [
    {'logical_name': 'runtime_fingerprint', 'path': 'output/live/runtime_fingerprint.json',
     'sha256': sha256_file('output/live/runtime_fingerprint.json')},
    {'logical_name': 'runtime_structure_anchor_subset', 'path': 'output/runtime_structure_anchor_subset.json',
     'sha256': sha256_file('output/runtime_structure_anchor_subset.json')},
    {'logical_name': 'runtime_structure_budget', 'path': 'output/runtime_structure_budget.json',
     'sha256': sha256_file('output/runtime_structure_budget.json')},
    {'logical_name': 'as3_dump', 'path': 'output/as3_dump.json',
     'sha256': sha256_file('output/as3_dump.json')},
]

# The comparison output is absent by design: compare-runtime-static refused
# structurally (exit 30) because the class catalog is gated, so no comparison
# artifact can honestly be produced.
outputs = []
for rel in [
    'output/live/runtime_repin_profile.json',
    'output/live/runtime_metadata_discovery.json',
    'output/live/runtime_class_catalog.json',
    'output/live/runtime_static_class_comparison.json',
]:
    sha = sha256_file(rel)
    if sha is not None:
        outputs.append({'path': rel, 'sha256': sha})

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
        'repin_runtime': 8 << 20,
        'inspect_avm_runtime': 16 << 20,
        'walk_runtime_classes': 32 << 20,
    },
    'warnings': [
        'repin-runtime exit 24: Route A is AMBIGUOUS on this build — 3 stable T→P matches (0x718, 0xE98, 0xFB0) across 5/5 samples; no offset auto-selected',
        'inspect-avm-runtime exit 26: AbcEnv unresolved (P+0xAD8 null; no scoped abcenv anchors)',
        'walk-runtime-classes exit 25: namedTraits hashtable layout does not validate on this build (size=2444709952 at +0x10, entries=0x1010000) — class walk structurally refused',
        'compare-runtime-static exit 30: refused because the runtime class catalog is gated (no resolved classes); no comparison artifact produced',
        'PoolObject validated through two independent routes (P+0xAE8 == T+0x100 == 0x000003B49F9AFE50); Domain/DomainEnv chain validated (0x000003B49F9AF280); ScriptPlayer vtable-table classification corrected (8/8 entries executable)',
        'git_status entries at run time were regenerated live outputs/evidence dirs only; source scope (src/tests/schemas/Cargo) was clean',
    ],
}

out = os.path.join(BASE, 'output/live/phase3c_run_manifest.json')
with io.open(out, 'w', encoding='utf-8', newline='') as f:
    json.dump(manifest, f, indent=2)
print('wrote', out)
print('commands exit codes:', [c['exit_code'] for c in commands])
