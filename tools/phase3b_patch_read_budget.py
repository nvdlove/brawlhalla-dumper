#!/usr/bin/env python3
"""Add read_budget serialization to the runtime fingerprint output.

Files patched:
  src/live/fingerprint.rs   - struct fields + to_json + test constructor
  src/live/cmds.rs          - single ProcessMemory reused for the loaded-PE read
  schemas/runtime_fingerprint.schema.json - required read_budget object
  output/examples/runtime_fingerprint.example.json
  output/examples/runtime_fingerprint.live.example.json
"""
import io
import json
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


print('== src/live/fingerprint.rs ==')
patch('src/live/fingerprint.rs', [
    ('struct fields',
     '''    pub anchor_profile: String,
    pub anchor_profile_status: String,
}''',
     '''    pub anchor_profile: String,
    pub anchor_profile_status: String,
    pub read_budget_limit: u64,
    pub read_budget_actual: u64,
}'''),
    ('to_json read_budget',
     '''            "anchor_profile": self.anchor_profile,
            "anchor_profile_status": self.anchor_profile_status,
        })''',
     '''            "anchor_profile": self.anchor_profile,
            "anchor_profile_status": self.anchor_profile_status,
            "read_budget": {
                "limit_bytes": self.read_budget_limit,
                "actual_bytes_read": self.read_budget_actual,
            },
        })'''),
    ('test constructor',
     '''            anchor_profile: "cd".repeat(32),
            anchor_profile_status: "unknown_build".to_string(),
        };''',
     '''            anchor_profile: "cd".repeat(32),
            anchor_profile_status: "unknown_build".to_string(),
            read_budget_limit: 1 << 20,
            read_budget_actual: 4096,
        };'''),
    ('test assert read_budget',
     '''        assert_eq!(v["schema_version"], json!("1"));
        assert_eq!(v["process"]["pid"], json!(17208));''',
     '''        assert_eq!(v["schema_version"], json!("1"));
        assert_eq!(v["process"]["pid"], json!(17208));
        assert_eq!(v["read_budget"]["limit_bytes"], json!(1 << 20));
        assert_eq!(v["read_budget"]["actual_bytes_read"], json!(4096));'''),
])

print('== src/live/cmds.rs ==')
patch('src/live/cmds.rs', [
    ('read_loaded_pe_header signature',
     '''    fn read_loaded_pe_header(h: &ProcessHandle, base: u64) -> Option<crate::live::pe::PeHeader> {
        let mut mem = ProcessMemory::new(h, FINGERPRINT_BUDGET);
        let mut buf = vec![0u8; 0x1000];''',
     '''    fn read_loaded_pe_header(
        mem: &mut ProcessMemory,
        base: u64,
    ) -> Option<crate::live::pe::PeHeader> {
        let mut buf = vec![0u8; 0x1000];'''),
    ('reuse single ProcessMemory',
     '''        let exe_mod = find_module(&modules, &exe_basename).cloned();
        let loaded_pe = match &exe_mod {
            Some(m) => read_loaded_pe_header(&handle, m.base),
            None => None,
        };''',
     '''        let exe_mod = find_module(&modules, &exe_basename).cloned();
        let mut mem = ProcessMemory::new(&handle, FINGERPRINT_BUDGET);
        let loaded_pe = match &exe_mod {
            Some(m) => read_loaded_pe_header(&mut mem, m.base),
            None => None,
        };'''),
    ('doc read_budget fields',
     '''            anchor_profile: air_sha256.clone(),
            anchor_profile_status: initial_status.as_str().to_string(),
        };''',
     '''            anchor_profile: air_sha256.clone(),
            anchor_profile_status: initial_status.as_str().to_string(),
            read_budget_limit: FINGERPRINT_BUDGET,
            read_budget_actual: mem.bytes_read(),
        };'''),
])

print('== schemas/runtime_fingerprint.schema.json ==')
patch('schemas/runtime_fingerprint.schema.json', [
    ('required read_budget',
     '''    "other_modules",
    "anchor_profile",
    "anchor_profile_status"
  ],''',
     '''    "other_modules",
    "anchor_profile",
    "anchor_profile_status",
    "read_budget"
  ],'''),
    ('properties read_budget',
     '''    "anchor_profile": { "type": "string", "minLength": 1 },
    "anchor_profile_status": {
      "type": "string",
      "enum": ["exact_known_build", "compatible_candidate", "unknown_build", "mismatched_build"]
    }''',
     '''    "anchor_profile": { "type": "string", "minLength": 1 },
    "anchor_profile_status": {
      "type": "string",
      "enum": ["exact_known_build", "compatible_candidate", "unknown_build", "mismatched_build"]
    },
    "read_budget": {
      "type": "object",
      "required": ["limit_bytes", "actual_bytes_read"],
      "additionalProperties": false,
      "properties": {
        "limit_bytes": { "type": "integer", "minimum": 0 },
        "actual_bytes_read": { "type": "integer", "minimum": 0 }
      }
    }'''),
])

print('== examples ==')
for path in ['output/examples/runtime_fingerprint.example.json',
             'output/examples/runtime_fingerprint.live.example.json']:
    d = json.load(io.open(path, encoding='utf-8'))
    d['read_budget'] = {'limit_bytes': 1048576, 'actual_bytes_read': 4096}
    io.open(path, 'w', encoding='utf-8', newline='').write(json.dumps(d, indent=2) + '\n')
    print(f'  OK   {path}')

print('ALL PATCHES APPLIED')
