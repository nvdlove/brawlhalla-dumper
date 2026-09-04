#!/usr/bin/env python3
"""Phase 3C.1 schema + test + generator updates.

1. Rewrites schemas/runtime_class_catalog.schema.json to the direct-Quad
   walker contract (quads_scanned/occupied/empty/invalid/table_address/
   quad_audit replace buckets_scanned).
2. Extends schemas/runtime_structure_budget.schema.json status enum with
   "candidate".
3. Patches tools/build_phase3c_subset_budget.py: heap_hashtable is no longer
   the namedTraits container; adds multiname_traits_hashtable /
   multiname_traits_quad budget entries and scopes; honest verdict/warnings.
4. Patches tests/schema_validation.rs: fixes the class catalog tests to the
   new shape and adds positive/negative tests for the three new schemas.
"""
import io
import json
import os

BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')


def load(p):
    return io.open(os.path.join(BASE, p), encoding='utf-8').read()


def save(p, s):
    io.open(os.path.join(BASE, p), 'w', encoding='utf-8', newline='').write(s)


# ── 1. class catalog schema (direct-Quad walker shape) ──────────────────────
def check_schema():
    return {
        'type': 'object',
        'required': ['name', 'passed', 'detail'],
        'properties': {
            'name': {'type': 'string'},
            'passed': {'type': 'boolean'},
            'detail': {'type': 'string'},
        },
        'additionalProperties': False,
    }


def audit_schema():
    return {
        'type': 'object',
        'required': [
            'index', 'quad_address', 'name_address', 'name',
            'namespace_address', 'namespace_uri', 'traits_address',
            'traits_name', 'name_matches_traits', 'status', 'checks',
        ],
        'properties': {
            'index': {'type': 'integer', 'minimum': 0},
            'quad_address': {'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$'},
            'name_address': {'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$'},
            'name': {'type': 'string'},
            'namespace_address': {'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$'},
            'namespace_uri': {'type': ['string', 'null']},
            'traits_address': {'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$'},
            'traits_name': {'type': 'string'},
            'name_matches_traits': {'type': 'boolean'},
            'status': {
                'type': 'string',
                'enum': [
                    'empty', 'validated', 'candidate', 'rejected',
                    'invalid_name', 'invalid_traits',
                ],
            },
            'checks': {'type': 'array', 'items': check_schema()},
        },
        'additionalProperties': False,
    }


class_catalog_schema = {
    '$schema': 'http://json-schema.org/draft-07/schema#',
    'title': 'Phase 3C.1 runtime class catalog',
    'description': (
        'Runtime class metadata produced by direct traversal of the validated '
        'MultinameTraitsHashtable Quad array (never raw-string heap scanning). '
        'Gated structurally: when gates fail the document records gated=true '
        'and the exact reason. Quad audit entries capture name<->qname '
        'agreement per occupied slot.'
    ),
    'type': 'object',
    'required': [
        'gated', 'table_address', 'gate_reason', 'gates', 'quads_scanned',
        'occupied', 'empty', 'invalid', 'class_count', 'classes',
        'quad_audit', 'wanted',
    ],
    'properties': {
        'gated': {'type': 'boolean'},
        'table_address': {'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$'},
        'gate_reason': {'type': 'string'},
        'gates': {'type': 'array', 'items': check_schema()},
        'quads_scanned': {'type': 'integer', 'minimum': 0},
        'occupied': {'type': 'integer', 'minimum': 0},
        'empty': {'type': 'integer', 'minimum': 0},
        'invalid': {'type': 'integer', 'minimum': 0},
        'class_count': {'type': 'integer', 'minimum': 0},
        'classes': {
            'type': 'array',
            'items': {
                'type': 'object',
                'required': [
                    'qname', 'traits_address', 'class_closure_address',
                    'vtable_address', 'base_traits_address', 'kind',
                    'slot_count', 'status', 'checks',
                ],
                'properties': {
                    'qname': {
                        'type': 'object',
                        'required': ['local_name', 'namespace', 'qualified'],
                        'properties': {
                            'local_name': {'type': 'string'},
                            'namespace': {'type': 'string'},
                            'qualified': {'type': 'string'},
                        },
                        'additionalProperties': False,
                    },
                    'traits_address': {
                        'type': 'string', 'pattern': '^0x[0-9a-fA-F]+$',
                    },
                    'class_closure_address': {
                        'type': ['string', 'null'],
                        'pattern': '^0x[0-9a-fA-F]+$',
                    },
                    'vtable_address': {
                        'type': ['string', 'null'],
                        'pattern': '^0x[0-9a-fA-F]+$',
                    },
                    'base_traits_address': {
                        'type': ['string', 'null'],
                        'pattern': '^0x[0-9a-fA-F]+$',
                    },
                    'kind': {'type': 'integer', 'minimum': 0},
                    'slot_count': {'type': 'integer', 'minimum': 0},
                    'status': {
                        'type': 'string',
                        'enum': ['validated', 'high_confidence', 'candidate', 'unresolved'],
                    },
                    'checks': {'type': 'array', 'items': check_schema()},
                },
                'additionalProperties': False,
            },
        },
        'quad_audit': {'type': 'array', 'items': audit_schema()},
        'wanted': {
            'type': 'array',
            'items': {
                'type': 'object',
                'required': ['name', 'resolved', 'traits_address'],
                'properties': {
                    'name': {'type': 'string'},
                    'resolved': {'type': 'boolean'},
                    'traits_address': {
                        'type': ['string', 'null'],
                        'pattern': '^0x[0-9a-fA-F]+$',
                    },
                },
                'additionalProperties': False,
            },
        },
    },
    'additionalProperties': False,
}

save('schemas/runtime_class_catalog.schema.json',
     json.dumps(class_catalog_schema, indent=2) + '\n')
print('rewrote schemas/runtime_class_catalog.schema.json')

# ── 2. budget schema: add "candidate" status ────────────────────────────────
p = 'schemas/runtime_structure_budget.schema.json'
budget_schema = json.loads(load(p))
status_enum = budget_schema['properties']['structures']['items']['properties']['status']['enum']
assert status_enum == ['sufficient', 'partially_sufficient', 'insufficient'], status_enum
status_enum.append('candidate')
save(p, json.dumps(budget_schema, indent=2) + '\n')
print('patched schemas/runtime_structure_budget.schema.json (candidate status)')

# ── 3. subset/budget generator ──────────────────────────────────────────────
p = 'tools/build_phase3c_subset_budget.py'
s = load(p)

old = """    'namespace', 'multiname', 'constantpool', 'string', 'heap_hashtable',
    'namespace_set', 'hashtable_bucket', 'avmcore', 'scope_chain',
    'traits_v2', 'traits_v3', 'vector',
]"""
new = """    'namespace', 'multiname', 'constantpool', 'string', 'heap_hashtable',
    'namespace_set', 'hashtable_bucket', 'avmcore', 'scope_chain',
    'traits_v2', 'traits_v3', 'vector',
    # Phase 3C.1: candidate conceptual scopes (historical Tamarin semantics).
    # No catalog anchors exist; the live probe must repin their layout.
    'multiname_traits_hashtable', 'multiname_traits_quad',
]"""
assert s.count(old) == 1, 'generator SCOPES not found'
s = s.replace(old, new, 1)

old = """    ('heap_hashtable', 'namedTraits enumeration',
     ['Q+0x188 -> size/capacity/entries sane'], 'partially_sufficient'),"""
new = """    ('heap_hashtable', 'generic MMgc hashtable structures (diagnostic only; '
     'NOT the PoolObject::namedTraits container)',
     ['entries/size/capacity generic header sane'], 'partially_sufficient'),
    ('multiname_traits_hashtable', 'PoolObject::namedTraits container (Phase 3C.1)',
     ['Q+0x188 -> m_quads direct Quad array', 'numQuads power-of-two',
      'size <= numQuads', 'occupied == size'], 'candidate'),
    ('multiname_traits_quad', 'direct Quad<Traits*> record',
     ['+0x00 Stringp name', '+0x08 Namespacep', '+0x10 Traits* value',
      '+0x18 apisAndMultiNS'], 'candidate'),"""
assert s.count(old) == 1, 'generator heap_hashtable entry not found'
s = s.replace(old, new, 1)

old = """    'verdict': (
        'qname-level class catalog may be feasible (pool + string + traits qname'
        ' + hashtable anchors exist); full TraitsBindings/slot metadata and AbcEnv'
        ' remain insufficient and must be reported unresolved'
        if feasible else 'class walk blocked by insufficient pins'),"""
new = """    'verdict': (
        'qname-level class catalog may be feasible: PoolObject::namedTraits is '
        'modeled as a MultinameTraitsHashtable (candidate historical model) that '
        'requires live repin before traversal; heap_hashtable is no longer the '
        'namedTraits container. TraitsBindings/slot metadata and AbcEnv remain '
        'insufficient and must be reported unresolved'
        if feasible else 'class walk blocked by insufficient pins'),"""
assert s.count(old) == 1, 'generator verdict not found'
s = s.replace(old, new, 1)

old = """    'warnings': [
        'statuses are static-budget estimates; live validation may overturn them',
        'reference_only anchors require per-use empirical validation',
    ],"""
new = """    'warnings': [
        'statuses are static-budget estimates; live validation may overturn them',
        'reference_only anchors require per-use empirical validation',
        'multiname_traits_hashtable / multiname_traits_quad are candidate '
        'historical Tamarin models: no catalog anchors exist and their layout '
        'must be repinned live (Phase 3C.1 probe) before namedTraits traversal',
    ],"""
assert s.count(old) == 1, 'generator budget warnings not found'
s = s.replace(old, new, 1)

old = """    'warnings': [
        'historical reference data; every anchor must be re-validated against the live build',
        'no PIN_REQUIRED zero anchor may be used as a runtime offset',
    ],"""
new = """    'warnings': [
        'historical reference data; every anchor must be re-validated against the live build',
        'no PIN_REQUIRED zero anchor may be used as a runtime offset',
        'multiname_traits_hashtable / multiname_traits_quad are candidate '
        'conceptual structures (historical Tamarin semantics); no catalog '
        'anchors exist and live repin is required (Phase 3C.1)',
    ],"""
assert s.count(old) == 1, 'generator subset warnings not found'
s = s.replace(old, new, 1)

old = """core = {s['structure']: s['status'] for s in structures}"""
new = """REASONS = {
    'heap_hashtable': 'kept as a diagnostic model only; not the namedTraits container',
    'multiname_traits_hashtable': 'candidate historical Tamarin model; the header '
                                  'must be repinned live (Phase 3C.1 probe)',
    'multiname_traits_quad': 'candidate historical Quad layout; stride 0x20 must '
                             'be live-validated',
}
for _s in structures:
    if _s['structure'] in REASONS:
        _s['reason'] = REASONS[_s['structure']]

core = {s['structure']: s['status'] for s in structures}"""
assert s.count(old) == 1, 'generator core anchor not found'
s = s.replace(old, new, 1)

save(p, s)
print('patched tools/build_phase3c_subset_budget.py')

# ── 4. schema_validation.rs ─────────────────────────────────────────────────
p = 'tests/schema_validation.rs'
s = load(p)

old = '        "buckets_scanned": 4,\n        "class_count": 3,'
new = ('        "table_address": "0x700000004000",\n'
       '        "quads_scanned": 4,\n'
       '        "occupied": 3,\n'
       '        "empty": 1,\n'
       '        "invalid": 0,\n'
       '        "quad_audit": [],\n'
       '        "class_count": 3,')
assert s.count(old) == 1, 'positive class catalog buckets_scanned not found'
s = s.replace(old, new, 1)

old = '"buckets_scanned": 0, "class_count": 0, "classes": [],'
new = ('"table_address": "0x700000004000", "quads_scanned": 0, "occupied": 0, '
       '"empty": 0, "invalid": 0, "quad_audit": [], "class_count": 0, '
       '"classes": [],')
assert s.count(old) == 1, 'negative class catalog buckets_scanned not found'
s = s.replace(old, new, 1)

new_tests = r'''
#[test]
fn validate_named_traits_probe_positive() {
    let candidate = serde_json::json!({
        "m_quads_offset": "0x10", "size_offset": "0x18", "num_quads_offset": "0x1C",
        "m_quads": "0x700000005000", "size": 3, "num_quads": 4,
        "accepted": true, "score": 8, "rejection_reasons": [],
        "checks": [check("num_quads_power_of_two", true, "4")]
    });
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "named_traits_field_offset": "0x188",
        "samples": [{
            "index": 0,
            "q": "0x3B49F9AFE50",
            "pool_validated": true,
            "named_traits": "0x1DE2D2080B0",
            "old_generic_model": {
                "attempted": true, "entries_buffer": "0x0", "size": 0,
                "capacity": 0, "rejected": true,
                "reasons": ["entries 0x0 is not a canonical pointer"]
            },
            "named_traits_header": {
                "full_qword_at_0x10": "0x700000005000",
                "qword_view": [{ "offset": "0x10", "qword": "0x700000005000" }],
                "u32_view": [{ "offset": "0x10", "low32": 0x5000, "high32": 0x7000 }]
            },
            "candidate_layouts": [candidate.clone()],
            "selected_layout": candidate,
            "table": {
                "m_quads": "0x700000005000", "size": 3, "num_quads": 4,
                "m_quads_offset": "0x10", "size_offset": "0x18", "num_quads_offset": "0x1C",
                "quad_stride": "0x20", "status": "strong_candidate",
                "checks": [check("occupied_equals_size", true, "3 == 3")]
            },
            "quad_sample": [
                { "index": 0, "status": "resolved", "name": "Entity",
                  "name_address": "0x700000010000", "namespace_address": "0x0",
                  "traits_address": "0x700000009000", "traits_readable": true },
                { "index": 3, "status": "empty" }
            ],
            "stats": { "occupied": 3, "empty": 1, "invalid": 0,
                       "size": 3, "occupied_equals_size": true },
            "registry_objects": [
                { "field": "global_traits", "offset": "0x108", "address": "0x1DE2D2080B0",
                  "best_layout": null, "candidate_count": 2 },
                { "field": "named_traits", "offset": "0x188", "address": "0x1DE2D2080B0",
                  "best_layout": null, "candidate_count": 2 }
            ]
        }],
        "aggregate": {
            "samples": 5,
            "layout_offsets_stable_across_samples": true,
            "selected_m_quads_offset": "0x10",
            "selected_size_offset": "0x18",
            "selected_num_quads_offset": "0x1C",
            "quad_stride": "0x20",
            "cross_registry_layout_agreement": true,
            "status": "confirmed_for_build",
            "bytes_read": 4096,
            "budget_bytes": 8388608
        },
        "warnings": []
    });
    assert_valid_data(
        "named traits probe positive",
        "schemas/named_traits_layout_probe.schema.json",
        data,
    );
}

#[test]
fn negative_named_traits_probe_rejects_bogus_status() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "named_traits_field_offset": "0x188",
        "samples": [],
        "aggregate": {
            "samples": 0,
            "layout_offsets_stable_across_samples": false,
            "selected_m_quads_offset": null,
            "selected_size_offset": null,
            "selected_num_quads_offset": null,
            "quad_stride": "0x20",
            "cross_registry_layout_agreement": false,
            "status": "trust_me",
            "bytes_read": 0,
            "budget_bytes": 8388608
        },
        "warnings": []
    });
    assert_invalid(
        "named traits probe bogus status",
        "schemas/named_traits_layout_probe.schema.json",
        data,
    );
}

#[test]
fn validate_mnht_layout_profile_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 17208, "start_time": "2026-08-07T01:06:49Z" },
        "source_evidence": [
            "historical_public_tamarin_source (paraphrased MultinameHashtable semantics)",
            "generated_donor_reference (tamarin_structs.rs poolobject anchors)",
            "current_live_observation (this probe run)"
        ],
        "named_traits_field_offset": "0x188",
        "object_address": "0x3B49F9AFE50",
        "layout": {
            "m_quads_offset": "0x10", "size_offset": "0x18", "num_quads_offset": "0x1C",
            "quad_stride": "0x20", "quad_name_offset": "0x0", "quad_namespace_offset": "0x8",
            "quad_traits_offset": "0x10", "quad_metadata_offset": "0x18"
        },
        "samples": [{
            "index": 0, "q": "0x3B49F9AFE50", "named_traits": "0x1DE2D2080B0",
            "m_quads": "0x700000005000", "size": 3, "num_quads": 4, "occupied": 3,
            "table_status": "strong_candidate"
        }],
        "validation": {
            "occupied_equals_size": true,
            "quad_names_resolved": true,
            "traits_validated": true,
            "class_closure_backref_ok": "checked in walk-runtime-classes, not in the layout probe"
        },
        "status": "confirmed_for_build"
    });
    assert_valid_data(
        "mnht layout profile positive",
        "schemas/multiname_traits_layout_profile.schema.json",
        data,
    );
}

#[test]
fn negative_mnht_layout_profile_rejects_missing_layout() {
    let data = serde_json::json!({
        "schema_version": "1",
        "air_sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3",
        "process_epoch": { "pid": 1, "start_time": "x" },
        "source_evidence": [],
        "named_traits_field_offset": "0x188",
        "object_address": null,
        "layout": null,
        "samples": [],
        "validation": {
            "occupied_equals_size": false,
            "quad_names_resolved": false,
            "traits_validated": false,
            "class_closure_backref_ok": "n/a"
        },
        "status": "unresolved"
    });
    let mut doc = data;
    doc["layout"] = serde_json::json!({
        "m_quads_offset": "0x10", "size_offset": "0x18", "num_quads_offset": "0x1C",
        "quad_stride": "0x20", "quad_name_offset": "0x0", "quad_namespace_offset": "0x8",
        "quad_traits_offset": "0x10", "quad_metadata_offset": "0x18",
        "surprise_field": "0x0"
    });
    assert_invalid(
        "mnht layout profile extra field",
        "schemas/multiname_traits_layout_profile.schema.json",
        doc,
    );
}

#[test]
fn validate_phase3c1_manifest_positive() {
    let data = serde_json::json!({
        "schema_version": "1",
        "tool_version": "0.1.0",
        "git_commit": "0123456789abcdef0123456789abcdef01234567",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "2026-08-07T00:00:00Z",
        "selected_pid": 17208,
        "process_start_time": "2026-08-07T01:06:49Z",
        "working_tree_clean_before_live": true,
        "inputs": [
            { "logical_name": "runtime_fingerprint", "path": "output/live/runtime_fingerprint.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "outputs": [
            { "path": "output/live/named_traits_layout_probe.json",
              "sha256": "facf7b94c4ecc46cddd018a594e7ba8e281df655134dc4efae18cc627698e6c3" }
        ],
        "commands": [
            { "command": "cargo run -- live probe-named-traits --fingerprint output/live/runtime_fingerprint.json --out output/live/named_traits_layout_probe.json",
              "exit_code": 0,
              "started_at_utc": "2026-08-07T00:00:00Z",
              "finished_at_utc": "2026-08-07T00:00:01Z",
              "stdout": "", "stderr": "",
              "bytes_read": 4096, "budget_bytes": 8388608 }
        ],
        "read_budgets": { "named_traits_probe": 8388608 },
        "warnings": []
    });
    assert_valid_data(
        "phase3c1 manifest positive",
        "schemas/phase3c1_run_manifest.schema.json",
        data,
    );
}

#[test]
fn negative_phase3c1_manifest_rejects_bad_commit() {
    let mut doc = serde_json::json!({
        "schema_version": "1",
        "tool_version": "0.1.0",
        "live_source_commit": "0123456789abcdef0123456789abcdef01234567",
        "created_at_utc": "x",
        "selected_pid": 1,
        "process_start_time": "x",
        "working_tree_clean_before_live": true,
        "inputs": [], "outputs": [], "commands": [],
        "read_budgets": {}, "warnings": []
    });
    doc["live_source_commit"] = serde_json::json!("short");
    assert_invalid(
        "phase3c1 manifest bad commit",
        "schemas/phase3c1_run_manifest.schema.json",
        doc,
    );
}
'''

s = s.rstrip() + '\n' + new_tests
save(p, s)
print('patched tests/schema_validation.rs')

# ── sanity: no committed live output is schema-read in tests ────────────────
live_reads = [ln for ln in s.split('\n') if 'output/live/' in ln]
print('schema_validation.rs output/live references:')
for ln in live_reads:
    print('  ', ln.strip())
