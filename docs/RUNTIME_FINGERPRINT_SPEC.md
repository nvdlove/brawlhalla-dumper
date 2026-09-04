# Runtime Fingerprint Specification

**Schema**: `schemas/runtime_fingerprint.schema.json`
**Model**: `src/live_design/fingerprint.rs`
**Status**: design contract (no capture code in Phase 3A)

## 1. Model

```json
{
  "schema_version": "1",
  "captured_at_utc": "2026-08-06T00:00:00Z",
  "process": {
    "pid": 0, "start_time": "", "architecture": "x86_64",
    "executable_path": "", "exe_sha256": "<64 hex>",
    "pe_timestamp": 0, "size_of_image": 0, "file_version": ""
  },
  "air": {
    "module_name": "Adobe AIR.dll", "module_path": "",
    "module_base": "0x...", "module_size": 0, "sha256": "<64 hex>",
    "pe_timestamp": 0, "file_version": ""
  },
  "other_modules": [{"name": "", "base": "0x...", "size": 0}],
  "anchor_profile": "",
  "anchor_profile_status": "exact_known_build | compatible_candidate | unknown_build | mismatched_build"
}
```

## 2. Trust policy

| Status | Historical RVAs trusted? |
|---|---|
| `exact_known_build` | yes |
| `compatible_candidate` | only with independent cross-checks |
| `unknown_build` | **no** |
| `mismatched_build` | **no** |

`anchors_trusted()` is true only for `exact_known_build` with both hashes
present. Historical module RVAs must never automatically become trusted on an
unknown AIR hash — a different AIR build may move every RVA.

## 3. Capture rules (Phase 3B)

- The fingerprint is captured before any object pointer is read.
- The exe and AIR module hashes gate every RVA-derived address.
- `captured_at_utc` is run metadata and lives in the fingerprint (a runtime
  artifact), never in canonical static outputs.

## 4. Example

`output/examples/runtime_fingerprint.example.json` is validated by
`tests/schema_validation.rs` and matches the Rust model serialization
(`serde` snake_case).
