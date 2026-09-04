#!/usr/bin/env python3
"""Apply reviewer-driven Phase 3B hardening (one-shot, do not re-run).

1. `--pid` on validate-air-anchors must equal the fingerprint pid (else
   FingerprintMismatch, exit 19) instead of an opaque stale-snapshot failure.
2. Zero captured samples is a structural failure, not a warning-only run.
3. PHASE3B_CLI_SPEC.md exit-code table corrected to match error.rs reality.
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


print('== src/live/cmds.rs ==')
patch('src/live/cmds.rs', [
    ('--pid must match fingerprint',
     '''        let pid = args.pid.unwrap_or(fp_pid);
        let handle = ProcessHandle::open(pid, ACCESS_ANCHOR_VALIDATION).map_err(|_| {''',
     '''        // `--pid` is an override for the *same* process the fingerprint
        // describes; a different PID is a fingerprint mismatch, not a stale
        // snapshot to retry against.
        if let Some(explicit) = args.pid {
            if explicit != fp_pid {
                return Err(LiveError::FingerprintMismatch {
                    reason: format!(
                        "--pid {explicit} does not match the fingerprint process pid {fp_pid}"
                    ),
                });
            }
        }
        let pid = fp_pid;
        let handle = ProcessHandle::open(pid, ACCESS_ANCHOR_VALIDATION).map_err(|_| {'''),
    ('zero captured samples is structural',
     '''        let stability = aggregate_stability(&samples);
        let stable_routes = [''',
     '''        let stability = aggregate_stability(&samples);
        if stability.samples_captured == 0 {
            return Err(LiveError::Other(
                "no samples were captured; refusing to emit an empty anchor result".into(),
            ));
        }
        let stable_routes = ['''),
])

print('== docs/PHASE3B_CLI_SPEC.md ==')
patch('docs/PHASE3B_CLI_SPEC.md', [
    ('exit-code table accurate',
     '''```text
0   success
2   ambiguous candidates (multiple Brawlhalla processes)
10  no process candidates found
11  architecture unsupported (non-x86_64)
12  Adobe AIR.dll module not found
19  stale snapshot (epoch / AIR module / fingerprint mismatch)
20  strict-mode refusal for an unknown build
21  read budget exceeded / timeout / other structured failure
22  (reserved for future structured failures)
```''',
     '''```text
0   success
1   generic/structured failure (io/json/schema errors, zero captured samples)
2   ambiguous candidates (multiple Brawlhalla processes)
10  no process candidates found
11  architecture unsupported (non-x86_64)
12  Adobe AIR.dll module not found
19  stale snapshot / fingerprint mismatch (epoch, AIR module, or --pid mismatch)
20  strict-mode refusal for an unknown build
21  read budget exceeded
22  timeout
```'''),
    ('--pid note in behavior highlights',
     '''- Strict mode refuses unknown builds (`exit 20`); `--probe-historical-candidates`
  allows read-only probing of documented RVAs while keeping them classified as
  candidates (never promoted to `exact_known_build`).''',
     '''- Strict mode refuses unknown builds (`exit 20`); `--probe-historical-candidates`
  allows read-only probing of documented RVAs while keeping them classified as
  candidates (never promoted to `exact_known_build`).
- `--pid` on `validate-air-anchors` must equal the fingerprint's PID; a
  different PID is a fingerprint mismatch (`exit 19`), never silently retried.
- If no sample can be captured the command fails structurally (`exit 1`) rather
  than emitting an empty anchor result.'''),
])

print('ALL HARDENING PATCHES APPLIED')
