#!/usr/bin/env python3
"""Execute the Phase 3C live commands and capture the mandated evidence.

Every live evidence folder gets:
  command.txt stdout.txt stderr.txt exit_code.txt
  started_at_utc.txt finished_at_utc.txt
  git_head.txt git_status.txt git_status_source_scope.txt output_sha256.txt

Runs (in dependency order):
  repin-runtime      -> evidence/phase3c/repin
  inspect-avm-runtime-> evidence/phase3c/runtime_metadata
  walk-runtime-classes -> evidence/phase3c/class_walk
  compare-runtime-static -> evidence/phase3c/static_comparison

Structured non-zero exit codes are expected for some commands; they are
recorded verbatim, never swallowed.
"""
import datetime
import hashlib
import io
import os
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
    ev = os.path.join('evidence/phase3c', folder)
    os.makedirs(os.path.join(BASE, ev), exist_ok=True)
    command = ' '.join(argv)
    write(os.path.join(ev, 'command.txt'), command + '\n')
    write(os.path.join(ev, 'started_at_utc.txt'), now_utc() + '\n')
    write(os.path.join(ev, 'git_head.txt'), git('rev-parse', 'HEAD') + '\n')
    write(os.path.join(ev, 'git_status.txt'), git('status', '--short') + '\n')
    write(os.path.join(ev, 'git_status_source_scope.txt'),
          git('status', '--short', '--', 'src', 'tests', 'schemas', 'Cargo.toml', 'Cargo.lock') + '\n')
    print(f'== {name} ==')
    print(command)
    p = subprocess.run(argv, cwd=BASE, capture_output=True, text=True)
    write(os.path.join(ev, 'stdout.txt'), p.stdout)
    write(os.path.join(ev, 'stderr.txt'), p.stderr)
    write(os.path.join(ev, 'exit_code.txt'), str(p.returncode) + '\n')
    write(os.path.join(ev, 'finished_at_utc.txt'), now_utc() + '\n')
    write(os.path.join(ev, 'output_sha256.txt'), sha256_file(out_rel) + ' ' + out_rel + '\n')
    print('exit_code:', p.returncode)
    print('stdout:', p.stdout.strip()[-400:])
    if p.stderr.strip():
        print('stderr tail:', p.stderr.strip()[-200:])
    return p.returncode


def main():
    codes = {}
    codes['repin'] = run(
        'repin-runtime',
        'repin',
        ['cargo', 'run', '--', 'live', 'repin-runtime',
         '--fingerprint', FP, '--repeat', '5', '--delay-ms', '100',
         '--out', 'output/live/runtime_repin_profile.json', '--pretty'],
        'output/live/runtime_repin_profile.json',
    )
    codes['inspect'] = run(
        'inspect-avm-runtime',
        'runtime_metadata',
        ['cargo', 'run', '--', 'live', 'inspect-avm-runtime',
         '--fingerprint', FP, '--repeat', '5', '--delay-ms', '100',
         '--out', 'output/live/runtime_metadata_discovery.json', '--pretty'],
        'output/live/runtime_metadata_discovery.json',
    )
    codes['walk'] = run(
        'walk-runtime-classes',
        'class_walk',
        ['cargo', 'run', '--', 'live', 'walk-runtime-classes',
         '--fingerprint', FP, '--repeat', '5', '--delay-ms', '100',
         '--out', 'output/live/runtime_class_catalog.json', '--pretty'],
        'output/live/runtime_class_catalog.json',
    )
    codes['compare'] = run(
        'compare-runtime-static',
        'static_comparison',
        ['cargo', 'run', '--', 'live', 'compare-runtime-static',
         '--runtime', 'output/live/runtime_class_catalog.json',
         '--static', 'output/as3_dump.json',
         '--out', 'output/live/runtime_static_class_comparison.json', '--pretty'],
        'output/live/runtime_static_class_comparison.json',
    )
    print('SUMMARY exit codes:', codes)


if __name__ == '__main__':
    main()
