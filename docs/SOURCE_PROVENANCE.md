# Source Provenance

**Date:** 2026-08-06

## Donor Files

All donor files from `D:/projects/bh/stratum-main/` were NOT modified. SHA-256 hashes confirmed unchanged.

| Donor Path | SHA-256 | New Path | Mode | Changes |
|---|---|---|---|---|
| src/bot/dumper/types.rs | f1ba9fcb... | src/model.rs | Adapted | Added SourceKind, removed Stratum DumpReport fields, made fields optional for backward compat |
| src/bot/dumper/slot_decoder.rs | fc65ad61... | src/slot_layout.rs | Adapted | Module path changed, renamed parse_hex to pub(crate) |
| src/bot/dumper/emit_json.rs | 431fc3ff... | src/output/json.rs | Adapted | Module path changed, removed Stratum header |
| src/bot/dumper/emit_rust.rs | 52691a21... | src/output/rust.rs | Adapted | Removed obfstr dependency, removed rustc syntax check, simplified to write_to_file |
| src/bot/dumper/swf_source/parser.rs | 21371c95... | src/static_analysis/as3_parser.rs | Adapted | Module path changed, test format fixed for compact sources |
| src/bot/dumper/swf_source/classifier.rs | e7607387... | src/static_analysis/classifier.rs | Adapted | Module path changed |
| src/bot/dumper/swf_source/analyzer.rs | bb25ad63... | src/static_analysis/analyzer.rs | Adapted | Module path changed, DumpReport fields updated |
| src/bot/dumper/swf_source/identifier.rs | 593233f4... | src/static_analysis/identifier.rs | Adapted | Module path changed, added Serialize/Deserialize |
| src/bot/dumper/swf_source/abc_layout.rs | a6ad8bc4... | src/static_analysis/swf/ + abc/ + layout.rs | Reimplemented | Phase 2.2B replaced the placeholder with a standards-correct SWF container + AVM2 ABC parser; layout logic lives in src/static_analysis/abc/layout.rs |

## New Modules (Not Ported)

| Module | Purpose |
|---|---|
| src/cli.rs | Clap CLI definition |
| src/main.rs | Command dispatch |
| src/error.rs | Error types (thiserror) |
| src/provenance.rs | Value provenance tracking types |
| src/reference/ | Reference artifact comparison |
| src/static_analysis/swf/ | SWF container layer (Phase 2.2B) |
| src/static_analysis/abc/ | AVM2 ABC parser + layout (Phase 2.2B) |
| src/static_analysis/verify.rs | AS3-vs-ABC static verification (Phase 2.2B) |
| src/output/report.rs | Structured report generation |

## Prohibited APIs — Absent

The standalone crate contains NO reachable implementation of:
- WriteProcessMemory — absent
- remote-thread creation — absent
- DLL injection — absent
- inline hooks — absent
- network packet interception — absent
- SendInput — absent
- keyboard/controller automation — absent
- HWID patching — absent
- license activation — absent
- license-server communication — absent

## Dependencies

| Crate | Purpose |
|---|---|
| serde + serde_json | JSON serialization |
| regex | AS3 source parsing |
| clap | CLI argument parsing |
| sha2 | (reserved for future hash verification) |
| thiserror | Error type derivation |
| flate2 | SWF decompression (Zlib) |
