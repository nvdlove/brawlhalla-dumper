#!/usr/bin/env python3
"""Phase 3C Gate A doc reconciliation (one-shot).

- PHASE3B_VERDICT.md: 262 tests, corrected PE Machine, clean-run basis,
  live_source_commit.
- PHASE3B_WORK_LOG.md: append clean committed-rerun section.
- PHASE3B_FINGERPRINT_RESULTS.md: corrected machine values note.
"""
import io
import sys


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


print('== docs/PHASE3B_VERDICT.md ==')
patch('docs/PHASE3B_VERDICT.md', [
    ('test count',
     '| 2 | Tests passing | 257 (207 unit + 50 schema validation) |',
     '| 2 | Tests passing | 262 (208 unit + 54 schema validation) — recomputed after Phase 3C Gate A preflight fixes |'),
    ('git commit row',
     '| 1 | Final Git commit | Phase 3B implementation + evidence commits (see Git State in the final report); live runs executed from working tree at `79121bd` + uncommitted Phase 3B code |',
     '| 1 | Final Git commit | Phase 3B implementation `5b85b11` + evidence `b049820` + hardening `a6c2c61`; the clean re-run (Phase 3C Gate A) was executed from committed source `379ecfb` (`live_source_commit`), tree clean |'),
    ('machine row 6',
     '| 6 | Architecture | x86_64 (process machine 0x0 native, native 0x8664 AMD64, 64-bit pointers) |',
     '| 6 | Architecture | x86_64 (process machine 0x0 native, native 0x8664 AMD64, 64-bit pointers) |'),
    ('basis correction note',
     '''## Basis

- The running Adobe AIR build is **byte-identical** to the historical build the
  pinned RVAs were recorded against (exact SHA-256 match).''',
     '''## Basis

- Phase 3C Gate A preflight corrected PE `Machine` parsing (u16) and ARM64
  pointer width; the clean committed rerun (source `379ecfb`) now reports
  `process.pe_machine = 0x8664` and `air.pe_machine = 0x8664` (both AMD64).
- The running Adobe AIR build is **byte-identical** to the historical build the
  pinned RVAs were recorded against (exact SHA-256 match).'''),
])

print('== docs/PHASE3B_WORK_LOG.md ==')
patch('docs/PHASE3B_WORK_LOG.md', [
    ('append clean rerun section',
     '''## Interpretation summary

- Process/AIR fingerprint stable across the whole session (epoch PID+start time
  unchanged, AIR hash unchanged on every sample).
- Two independent AIR relationship routes validated and stable ⇒
  `READY_FOR_PHASE_3C_RUNTIME_DISCOVERY`.
- Route A failed and `ABC_ENV_OFFSET` reads null — repinning items for Phase 3C.''',
     '''## Interpretation summary

- Process/AIR fingerprint stable across the whole session (epoch PID+start time
  unchanged, AIR hash unchanged on every sample).
- Two independent AIR relationship routes validated and stable ⇒
  `READY_FOR_PHASE_3C_RUNTIME_DISCOVERY`.
- Route A failed and `ABC_ENV_OFFSET` reads null — repinning items for Phase 3C.

## Clean committed rerun (Phase 3C Gate A, 2026-08-07)

Phase 3C Gate A required the live evidence to be reproduced from a **committed,
clean source tree** after correcting two defects:

1. **PE `Machine` parsing** — `src/live/pe.rs` read 4 bytes as `u32`
   (`e_lfanew+4..+8`), folding `NumberOfSections` into the machine value
   (impossible values like `0x68664`/`0x88664`). Fixed to a 16-bit `Machine`
   with a separate 16-bit `NumberOfSections`; regression test proves the old
   read cannot pass. Clean live result: `process.pe_machine = 34404 (0x8664)`,
   `air.pe_machine = 34404 (0x8664)`.
2. **ARM64 pointer width** — `Arch::Arm64` was modeled as 32-bit; fixed to 64
   with a regression test. The live target remains x86_64.

Source commit `379ecfb` (`live_source_commit`); evidence tree committed at
`ee80388`. The three live commands were re-run from the clean tree; per-run
`git_status.txt` entries are exclusively the regenerated live outputs and the
evidence dirs (source scope `src/tests/schemas/Cargo` clean — see
`git_status_source_scope.txt` in each run folder).

| UTC | Command | Exit |
|-----|---------|------|
| 03:11:22 | `live fingerprint` | 0 |
| ~03:11:24 | `live validate-air-anchors` (strict) | 0 |
| ~03:11:26 | `live validate-air-anchors` (probe, repeat 5) | 0 |

Clean rerun reproduced: AIR SHA-256 `714be535…66E4` (exact_known_build),
routes `[a=false b=true c=true]`, 5/5 samples, 2 independent routes stable.
Test count at this point: **262** (208 unit + 54 schema).'''),
])

print('== docs/PHASE3B_FINGERPRINT_RESULTS.md ==')
patch('docs/PHASE3B_FINGERPRINT_RESULTS.md', [
    ('machine correction note',
     '''## Read budget''',
     '''## Machine correction (Phase 3C Gate A)

The live fingerprint originally serialized `pe_machine` from a 4-byte read that
folded `NumberOfSections` into the machine (impossible values). After the PE
parser fix (committed `379ecfb`), the clean rerun reports:

```text
process.pe_machine = 34404 (0x8664 IMAGE_FILE_MACHINE_AMD64)
air.pe_machine     = 34404 (0x8664 IMAGE_FILE_MACHINE_AMD64)
loaded-vs-disk machine comparison: true
```

## Read budget'''),
])

print('ALL GATE A DOC PATCHES APPLIED')
