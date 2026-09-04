#!/usr/bin/env python3
"""Extract Phase 3B live-run results for documentation and the run manifest."""
import json
import io
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def load(rel):
    with io.open(os.path.join(BASE, rel), encoding='utf-8') as f:
        return json.load(f)


print('=== FINGERPRINT ===')
fp = load('output/live/runtime_fingerprint.json')
p = fp['process']
print('schema_version:', fp['schema_version'])
print('captured_at_utc:', fp['captured_at_utc'])
print('pid:', p['pid'])
print('start_time:', p['start_time'])
print('architecture:', p['architecture'], '| machine:', p['machine_raw'], '| native:', p['native_machine_raw'], '| ptr_width:', p['pointer_width'])
print('exe:', p['executable_basename'])
print('exe_path:', p['executable_path'])
print('exe_sha256:', p['exe_sha256'])
print('exe_size:', p['file_size'])
print('exe_pe_timestamp:', hex(p['pe_timestamp']), '| exe_size_of_image:', p['size_of_image'])
print('loaded_pe_validation:', p.get('loaded_pe_validation'))
a = fp['air']
print('air_name:', a['module_name'])
print('air_path:', a['module_path'])
print('air_base:', a['module_base'])
print('air_size:', a['module_size'], '| toolhelp:', a['toolhelp_module_size'], '| pe_size_of_image:', a['size_of_image'])
print('air_sha256:', a['sha256'])
print('air_pe_timestamp:', hex(a['pe_timestamp']))
print('air_machine:', a.get('machine'))
print('size_cross_check:', a.get('size_cross_check'))
print('anchor_profile:', fp['anchor_profile'], '| status:', fp['anchor_profile_status'])
print('other_modules:', len(fp.get('other_modules', [])))
print()
print('=== MODULES (AIR + notable) ===')
mods = load('output/live/modules.json')
for m in mods.get('modules', [])[:12]:
    print(' ', m.get('module_name'), '|', m.get('module_base'), '|', m.get('module_size'))

print()
print('=== STRICT VALIDATION ===')
try:
    sv = load('output/live/anchor_validation_strict.json')
    print('mode:', sv.get('mode'))
    print('fingerprint_sha256:', sv.get('fingerprint_sha256'))
    print('profile:', json.dumps(sv.get('profile_assessment', {})))
    print('routes:')
    for r in sv.get('routes', []):
        print('   ', r['name'], '|', r['status'], '| stable=', r.get('stable_across_samples'))
    print('anchors:')
    for an in sv.get('anchors', []):
        print('   ', an['qualified_symbol'], '|', an['role'], '|', an['rva'], '|', an['observed_pointer'], '|', an['status'])
except Exception as e:
    print('strict read failed:', e)

print()
print('=== CANDIDATE PROBE ===')
d = load('output/live/anchor_validation.json')
print('schema_version:', d['schema_version'])
print('mode:', d['mode'])
print('fingerprint_sha256:', d['fingerprint_sha256'])
print('process_epoch:', json.dumps(d['process_epoch']))
print('air:', json.dumps(d['air']))
print('samples:', len(d['samples']))
print()
print('=== ANCHORS ===')
for an in d['anchors']:
    print(' ', an['qualified_symbol'], '| role=', an['role'], '| rva=', an['rva'], '| ptr=', an['observed_pointer'], '| status=', an['status'])
print()
print('=== ROUTES ===')
for r in d['routes']:
    print(' ', r['name'], '|', r['status'], '| stable=', r.get('stable_across_samples'))
    for c in r.get('checks', []):
        print('     -', c.get('name'), '=', c.get('passed'))
print()
print('=== PROFILE ASSESSMENT ===')
print(json.dumps(d['profile_assessment'], indent=2))
print()
print('=== READ STATS / WARNINGS ===')
print('read_stats:', json.dumps(d.get('read_stats', {})))
print('warnings:', json.dumps(d.get('warnings', [])))
print()
print('=== SAMPLE 0 DETAIL ===')
s = d['samples'][0]
for k in ('captured', 'read_failures', 'p', 't', 'h', 'c', 's'):
    print(' ', k, '=', s.get(k))
pv = s.get('p_vtable', {})
tv = s.get('t_vtable', {})
print(' p_vtable:', json.dumps({k: pv.get(k) for k in ('vtable', 'plausible', 'historical_vtable_match', 'vtable_rva_observed', 'entries_executable')}))
print(' t_vtable:', json.dumps({k: tv.get(k) for k in ('vtable', 'plausible', 'historical_vtable_match', 'vtable_rva_observed', 'entries_executable')}))
print()
print('=== LAST SAMPLE STABILITY ===')
last = d['samples'][-1]
print(' sample0 p==last p:', s.get('p') == last.get('p'))
print(' sample0 t==last t:', s.get('t') == last.get('t'))
print(' sample0 h==last h:', s.get('h') == last.get('h'))
print(' sample0 c==last c:', s.get('c') == last.get('c'))
print(' all routes stable:', [r.get('stable_across_samples') for r in d['routes']])
