#!/usr/bin/env python3
"""Phase 3C.1 closure: pin the real final commit into the verdict and the
run manifest after the evidence/docs commit."""
import io
import json
import os
import subprocess

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def git(*args):
    return subprocess.run(
        ['git'] + list(args), cwd=BASE, capture_output=True, text=True
    ).stdout.strip()


final = git('rev-parse', 'HEAD')

# 1. Verdict placeholder.
p = os.path.join(BASE, 'docs/PHASE3C1_VERDICT.md')
s = io.open(p, encoding='utf-8', newline='').read()
old = '`FINAL_COMMIT_PLACEHOLDER`'
assert old in s, 'placeholder missing'
s = s.replace(old, '`%s`' % final, 1)
io.open(p, 'w', encoding='utf-8', newline='').write(s)
print('verdict final commit:', final)

# 2. Manifest final_commit.
p = os.path.join(BASE, 'output/live/phase3c1_run_manifest.json')
m = json.loads(io.open(p, encoding='utf-8').read())
m['final_commit'] = final
io.open(p, 'w', encoding='utf-8', newline='').write(
    json.dumps(m, indent=2) + '\n')
print('manifest final_commit:', final)
