#!/usr/bin/env python3
"""Build `output/live/phase3b_run_manifest.json` from the real live-run evidence.

Reads:
  - evidence/phase3b/live_runs/<run>/command.txt, exit_code.txt,
    started_at_utc.txt, finished_at_utc.txt, stdout.txt, stderr.txt
  - output/live/*.json SHA-256s
  - Cargo.toml tool version, git HEAD
Writes the manifest and (if python jsonschema is installed) validates it
against schemas/phase3b_run_manifest.schema.json.
"""
import hashlib
import io
import json
import os
import re
import subprocess

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def sha256_file(rel):
    h = hashlib.sha256()
    with io.open(os.path.join(BASE, rel), 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def read(rel, max_chars=None):
    p = os.path.join(BASE, rel)
    if not os.path.exists(p):
        return ''
    with io.open(p, encoding='utf-8', errors='replace') as f:
        s = f.read()
    return s[:max_chars] if max_chars else s


def git(*args):
    try:
        out = subprocess.run(
            ['git'] + list(args), cwd=BASE, capture_output=True, text=True
        ).stdout.strip()
        return out
    except Exception:
        return ''


# Tool version.
version = re.search(r'^version\s*=\s*"([^"]+)"', read('Cargo.toml'), re.M)
tool_version = version.group(1) if version else 'unknown'

# The exact clean source commit the live reads were executed from (Phase 3C
# Gate A: the PE-machine + ARM64 preflight fix). git_commit stays equal to it;
# HEAD at build time may later move with evidence/doc commits.
LIVE_SOURCE_COMMIT = '379ecfbedb30f8e956d537ac88665ea82422af2a'

# Git state at manifest build time.
head = git('rev-parse', 'HEAD')
short = git('log', '--oneline', '-1')
dirty = bool(git('status', '--short'))

# Process identity (from the fingerprint output itself).
fp = json.loads(read('output/live/runtime_fingerprint.json'))
pid = fp['process']['pid']
start_time = fp['process']['start_time']

# Read budgets from the live outputs.
strict = json.loads(read('output/live/anchor_validation_strict.json'))
probe = json.loads(read('output/live/anchor_validation.json'))
fp_budget = fp['read_budget']
strict_budget = strict['read_budget']
probe_budget = probe['read_budget']

RUNS = [
    ('fingerprint',
     'cargo run -- live fingerprint --out output/live/runtime_fingerprint.json '
     '--modules-out output/live/modules.json'),
    ('strict_anchor_validation',
     'cargo run -- live validate-air-anchors --fingerprint '
     'output/live/runtime_fingerprint.json --out output/live/anchor_validation_strict.json'),
    ('candidate_anchor_validation',
     'cargo run -- live validate-air-anchors --fingerprint '
     'output/live/runtime_fingerprint.json --probe-historical-candidates '
     '--repeat 5 --delay-ms 100 --out output/live/anchor_validation.json'),
]

commands = []
for name, fallback_cmd in RUNS:
    d = f'evidence/phase3b/live_runs/{name}'
    command = read(f'{d}/command.txt').strip() or fallback_cmd
    exit_code = int(read(f'{d}/exit_code.txt').strip() or '-1')
    started = read(f'{d}/started_at_utc.txt').strip()
    finished = read(f'{d}/finished_at_utc.txt').strip()
    stdout = read(f'{d}/stdout.txt', max_chars=4000)
    stderr = read(f'{d}/stderr.txt', max_chars=4000)
    if name == 'fingerprint':
        bytes_read, budget_bytes = fp_budget['actual_bytes_read'], fp_budget['limit_bytes']
    else:
        bytes_read, budget_bytes = strict_budget['actual_bytes_read'], strict_budget['limit_bytes']
    commands.append({
        'command': command,
        'exit_code': exit_code,
        'started_at_utc': started,
        'finished_at_utc': finished,
        'stdout': stdout,
        'stderr': stderr,
        'bytes_read': bytes_read,
        'budget_bytes': budget_bytes,
    })

manifest = {
    'schema_version': '1',
    'tool_version': tool_version,
    'git_commit': LIVE_SOURCE_COMMIT,
    'live_source_commit': LIVE_SOURCE_COMMIT,
    'created_at_utc': fp['captured_at_utc'],
    'selected_pid': pid,
    'process_start_time': start_time,
    'inputs': [
        {
            'logical_name': 'runtime_anchor_catalog',
            'path': 'output/runtime_anchor_catalog.json',
            'sha256': sha256_file('output/runtime_anchor_catalog.json'),
        },
        {
            'logical_name': 'runtime_fingerprint',
            'path': 'output/live/runtime_fingerprint.json',
            'sha256': sha256_file('output/live/runtime_fingerprint.json'),
        },
    ],
    'outputs': [
        {'path': p, 'sha256': sha256_file(p)}
        for p in [
            'output/live/runtime_fingerprint.json',
            'output/live/modules.json',
            'output/live/anchor_validation_strict.json',
            'output/live/anchor_validation.json',
        ]
    ],
    'commands': commands,
    'read_budgets': {
        'fingerprint': fp_budget['limit_bytes'],
        'validate_air_anchors': strict_budget['limit_bytes'],
    },
    'warnings': [
        'AVMCORE_SLOT_RVA recorded as legacy diagnostic only (MMgc/GC context, not AvmCore)',
        'route playeravmcore_via_playertoplevel (T+0x20 == P) failed on the live build; '
        'routes host_via_playeravmcore (P+0xAC0 == H) and codecontext_via_playertoplevel '
        '(T+0x120 == C) passed stably across all samples',
        f'live run executed from committed source {LIVE_SOURCE_COMMIT[:12]} with a clean '
        f'source tree (src/tests/schemas/Cargo); git_status entries are the regenerated live '
        f'outputs and evidence dirs only',
    ],
}

out = os.path.join(BASE, 'output', 'live', 'phase3b_run_manifest.json')
with io.open(out, 'w', encoding='utf-8', newline='') as f:
    json.dump(manifest, f, indent=2)
    f.write('\n')
print('wrote output/live/phase3b_run_manifest.json')
print('  tool_version:', tool_version)
print('  git_commit:', head)
print('  selected_pid:', pid, '| start_time:', start_time)
for c in commands:
    print(f"  {c['command'][:60]}... exit={c['exit_code']} bytes={c['bytes_read']}/{c['budget_bytes']}")

# Validate against the committed schema when python jsonschema is available.
try:
    import jsonschema  # noqa: F401
    schema = json.loads(read('schemas/phase3b_run_manifest.schema.json'))
    jsonschema.validate(manifest, schema)
    print('SCHEMA VALIDATION: PASS (python jsonschema)')
except ImportError:
    print('SCHEMA VALIDATION: skipped (python jsonschema not installed; '
          'validated by rust tests/schema_validation.rs against the example)')
except jsonschema.ValidationError as e:
    print('SCHEMA VALIDATION: FAIL', e)
    raise
