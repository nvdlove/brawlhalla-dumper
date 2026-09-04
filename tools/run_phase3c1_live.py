#!/usr/bin/env python3
"""Execute the Phase 3C.1 live commands and capture the mandated evidence.

Every live evidence folder gets:
  command.txt stdout.txt stderr.txt exit_code.txt
  started_at_utc.txt finished_at_utc.txt
  git_head.txt git_status.txt git_status_source_scope.txt output_sha256.txt

Runs (in dependency order, per Phase 3C.1 §34):
  fingerprint            -> evidence/phase3c1/fingerprint
  probe-named-traits     -> evidence/phase3c1/header_probe
                             (includes cross-registry + repeated samples)
  walk-runtime-classes   -> evidence/phase3c1/class_catalog
  compare-runtime-static -> evidence/phase3c1/static_comparison

Structured non-zero exit codes are expected for some commands (e.g.
EXIT_MNHT_LAYOUT_UNRESOLVED when the layout cannot be confirmed); they are
recorded verbatim, never swallowed.
"""
import datetime
import hashlib
import io
import os
import shutil
import subprocess

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
FP = 'output/live/runtime_fingerprint.json'


def now_utc():
    return datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')


def sha256_file(rel):
    p = os.path.join(BASE, rel)
    if not os.path.exists(p):
        return '<missing>'
    h = hashlib.sha256()
    with io.open(p, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def git(*args):
    try:
        out = subprocess.run(
            ['git'] + list(args), cwd=BASE, capture_output=True, text=True
        ).stdout.strip()
        return out
    except Exception:
        return ''


def write(rel, text):
    with io.open(os.path.join(BASE, rel), 'w', encoding='utf-8', newline='') as f:
        f.write(text)


def run(name, folder, argv, out_rel):
    ev = os.path.join('evidence/phase3c1', folder)
    os.makedirs(os.path.join(BASE, ev), exist_ok=True)
    command = ' '.join(argv)
    write(os.path.join(ev, 'command.txt'), command + '\n')
    write(os.path.join(ev, 'started_at_utc.txt'), now_utc() + '\n')
    write(os.path.join(ev, 'git_head.txt'), git('rev-parse', 'HEAD') + '\n')
    write(os.path.join(ev, 'git_status.txt'), git('status', '--short') + '\n')
    write(os.path.join(ev, 'git_status_source_scope.txt'),
          git('status', '--short', '--', 'src', 'tests', 'schemas', 'Cargo.toml', 'Cargo.lock') + '\n')
    print('== %s ==' % name)
    print(command)
    p = subprocess.run(argv, cwd=BASE, capture_output=True, text=True)
    write(os.path.join(ev, 'stdout.txt'), p.stdout)
    write(os.path.join(ev, 'stderr.txt'), p.stderr)
    write(os.path.join(ev, 'exit_code.txt'), '%d\n' % p.returncode)
    write(os.path.join(ev, 'finished_at_utc.txt'), now_utc() + '\n')
    for rel in out_rel:
        dst = os.path.join(ev, os.path.basename(rel))
        src = os.path.join(BASE, rel)
        if os.path.exists(src):
            shutil.copy2(src, dst)
        else:
            write(os.path.join(ev, os.path.basename(rel) + '.missing'), 'missing\n')
    sha_lines = []
    for rel in out_rel:
        sha_lines.append('%s  %s\n' % (sha256_file(rel), rel))
    write(os.path.join(ev, 'output_sha256.txt'), ''.join(sha_lines))
    print('exit: %d' % p.returncode)
    print('--- stdout ---')
    print(p.stdout[-2000:])
    if p.stderr.strip():
        print('--- stderr ---')
        print(p.stderr[-1500:])
    return p.returncode


def build_matrix_evidence():
    """Capture the strict build matrix at the live source commit."""
    ev = os.path.join(BASE, 'evidence/phase3c1/build')
    os.makedirs(ev, exist_ok=True)
    write(os.path.join(ev, 'git_head.txt'), git('rev-parse', 'HEAD') + '\n')
    write(os.path.join(ev, 'git_status.txt'), git('status', '--short') + '\n')
    matrix = {
        'fmt': ['cargo', 'fmt', '--all', '--', '--check'],
        'check': ['cargo', 'check', '--all-targets'],
        'test': ['cargo', 'test', '--all-targets'],
        'clippy': ['cargo', 'clippy', '--all-targets', '--', '-D', 'warnings'],
    }
    for name, argv in matrix.items():
        p = subprocess.run(argv, cwd=BASE, capture_output=True, text=True)
        write(os.path.join(ev, name + '_stdout.txt'), p.stdout)
        write(os.path.join(ev, name + '_stderr.txt'), p.stderr)
        write(os.path.join(ev, name + '_exit.txt'), '%d\n' % p.returncode)
        print('build[%s] exit=%d' % (name, p.returncode))
        # Pull the test-result lines into a short summary.
        if name == 'test':
            summary = '\n'.join(
                ln for ln in p.stdout.splitlines()
                if 'test result' in ln or 'FAILED' in ln
            ) + '\n'
            write(os.path.join(ev, name + '_summary.txt'), summary)
            print(summary)


def main():
    print('LIVE SOURCE COMMIT: %s' % git('rev-parse', 'HEAD'))
    build_matrix_evidence()

    # 1. fresh fingerprint (same process epoch; refreshed from the clean tree)
    run('fingerprint', 'fingerprint', [
        'cargo', 'run', '--quiet', '--', 'live', 'fingerprint',
        '--out', FP,
        '--modules-out', 'output/live/modules.json',
    ], [FP, 'output/live/modules.json'])

    # 2. namedTraits header probe (5 samples, 100 ms delay)
    run('probe-named-traits', 'header_probe', [
        'cargo', 'run', '--quiet', '--', 'live', 'probe-named-traits',
        '--fingerprint', FP,
        '--out', 'output/live/named_traits_layout_probe.json',
        '--profile-out', 'output/live/multiname_traits_layout_profile.json',
        '--repeat', '5',
        '--delay-ms', '100',
        '--pretty',
    ], [
        'output/live/named_traits_layout_probe.json',
        'output/live/multiname_traits_layout_profile.json',
    ])

    # 3. gated class walk (resolves the MNHT internally)
    run('walk-runtime-classes', 'class_catalog', [
        'cargo', 'run', '--quiet', '--', 'live', 'walk-runtime-classes',
        '--fingerprint', FP,
        '--out', 'output/live/runtime_class_catalog.json',
        '--repeat', '5',
        '--delay-ms', '100',
        '--pretty',
    ], ['output/live/runtime_class_catalog.json'])

    # 4. metadata-only runtime/static comparison
    run('compare-runtime-static', 'static_comparison', [
        'cargo', 'run', '--quiet', '--', 'live', 'compare-runtime-static',
        '--runtime', 'output/live/runtime_class_catalog.json',
        '--static', 'output/as3_dump.json',
        '--out', 'output/live/runtime_static_class_comparison.json',
        '--pretty',
    ], ['output/live/runtime_static_class_comparison.json'])


if __name__ == '__main__':
    main()
