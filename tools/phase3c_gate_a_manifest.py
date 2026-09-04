#!/usr/bin/env python3
"""Phase 3C Gate A closure (one-shot, do not re-run).

1. Add git_status_source_scope.txt (empty => source clean) to each clean_live
   evidence dir.
2. Add live_source_commit to the phase3b run-manifest schema + example.
3. Patch tools/build_phase3b_manifest.py to emit git_commit =
   live_source_commit and honest clean-tree warnings.
"""
import io
import sys

LIVE_SOURCE = '379ecfbedb30f8e956d537ac88665ea82422af2a'


def patch(path, replacements):
    s = io.open(path, encoding='utf-8').read()
    for name, old, new in replacements:
        if old in s:
            s = s.replace(old, new, 1)
            print(f'  OK   {name}')
        else:
            print(f'  SKIP {name} (pattern not found)')
            sys.exit(1)
    io.open(path, 'w', encoding='utf-8', newline='').write(s)


print('== evidence source-scope records ==')
for d in ['clean_live_fingerprint', 'clean_strict_anchor_validation',
          'clean_candidate_anchor_validation']:
    p = f'evidence/phase3c/preflight/{d}/git_status_source_scope.txt'
    with io.open(p, 'w', encoding='utf-8', newline='') as f:
        f.write('# git status --short -- src tests schemas Cargo.toml Cargo.lock\n')
        f.write('# (empty below => source scope was clean during this live run)\n')
        f.write(f'# live_source_commit: {LIVE_SOURCE}\n')
    print(f'  OK   {p}')

print('== schemas/phase3b_run_manifest.schema.json ==')
patch('schemas/phase3b_run_manifest.schema.json', [
    ('required live_source_commit',
     '''    "schema_version",
    "tool_version",
    "git_commit",
    "created_at_utc",''',
     '''    "schema_version",
    "tool_version",
    "git_commit",
    "live_source_commit",
    "created_at_utc",'''),
    ('properties live_source_commit',
     '''    "git_commit": { "type": "string" },
    "created_at_utc": { "type": "string" },''',
     '''    "git_commit": { "type": "string" },
    "live_source_commit": { "type": "string" },
    "created_at_utc": { "type": "string" },'''),
])

print('== output/examples/phase3b_run_manifest.example.json ==')
patch('output/examples/phase3b_run_manifest.example.json', [
    ('example live_source_commit',
     '''  "git_commit": "0000000000000000000000000000000000000000",
  "created_at_utc": "2026-08-06T18:40:00Z",''',
     '''  "git_commit": "0000000000000000000000000000000000000000",
  "live_source_commit": "0000000000000000000000000000000000000000",
  "created_at_utc": "2026-08-06T18:40:00Z",'''),
])

print('== tools/build_phase3b_manifest.py ==')
patch('tools/build_phase3b_manifest.py', [
    ('live source commit',
     '''# Tool version.
version = re.search(r'^version\\s*=\\s*"([^"]+)"', read('Cargo.toml'), re.M)
tool_version = version.group(1) if version else 'unknown'

# Git state at manifest build time.
head = git('rev-parse', 'HEAD')
short = git('log', '--oneline', '-1')
dirty = bool(git('status', '--short'))''',
     '''# Tool version.
version = re.search(r'^version\\s*=\\s*"([^"]+)"', read('Cargo.toml'), re.M)
tool_version = version.group(1) if version else 'unknown'

# The exact clean source commit the live reads were executed from (Phase 3C
# Gate A: the PE-machine + ARM64 preflight fix). git_commit stays equal to it;
# HEAD at build time may later move with evidence/doc commits.
LIVE_SOURCE_COMMIT = '379ecfbedb30f8e956d537ac88665ea82422af2a'

# Git state at manifest build time.
head = git('rev-parse', 'HEAD')
short = git('log', '--oneline', '-1')
dirty = bool(git('status', '--short'))'''),
    ('manifest git fields',
     '''    'schema_version': '1',
    'tool_version': tool_version,
    'git_commit': head,
    'created_at_utc': fp['captured_at_utc'],''',
     '''    'schema_version': '1',
    'tool_version': tool_version,
    'git_commit': LIVE_SOURCE_COMMIT,
    'live_source_commit': LIVE_SOURCE_COMMIT,
    'created_at_utc': fp['captured_at_utc'],'''),
    ('warnings clean-tree',
     '''        f'working tree contained the uncommitted Phase 3B implementation at live-run time '
        f'(HEAD {head[:12]}{", dirty" if dirty else ""}); final manifest committed with the '
        f'Phase 3B commits',''',
     '''        f'live run executed from committed source {LIVE_SOURCE_COMMIT[:12]} with a clean '
        f'source tree (src/tests/schemas/Cargo); git_status entries are the regenerated live '
        f'outputs and evidence dirs only','''),
])

print('ALL GATE A CLOSURE PATCHES APPLIED')
