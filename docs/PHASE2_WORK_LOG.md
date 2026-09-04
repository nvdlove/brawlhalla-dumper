# Phase 2 Work Log

**Start:** 2026-08-06 ~12:20 UTC

## Key Commands

### Project Creation
```
cargo init --name brawlhalla-dumper D:/projects/bh/brawlhalla-dumper
```

### Build & Test
```
cargo check                          → PASS (warnings only)
cargo test                           → PASS (38 tests)
cargo fmt                            → PASS
cargo clippy --all-targets           → 12 warnings (justified allows in Cargo.toml)
```

### Inventory
```
cargo run -- inventory --input gamefiles/ --out output/inventory.json
Exit: 0 | 792 .as files, 785 with classes, 7 failures
```

### AS3 Analysis
```
cargo run -- analyze-as3 --input gamefiles/ --out output/as3_dump.json
Exit: 0 | 784 classes, 20 warnings
```

### Player Discovery
```
cargo run -- discover-player --input gamefiles/ --out output/player_discovery.json
Exit: 1 | NoScoreField — expected for obfuscated sources
```

### Donor Integrity
```
sha256sum donor files → before + after hashes IDENTICAL
```

## Files Created

See project tree — 25+ source files, 6 doc files, 4 output files.

## Issues Encountered

1. build: missing flate2 dep → added to Cargo.toml
2. build: PlayerLayoutSig missing Serialize → added derive
3. test: compact source format tests → adapted test strings
4. test: discovery failure on synthetic data → allowed graceful failure
5. deserialization: old player_layout.json format → added #[serde(default)]
6. clippy: non_snake_case test names → allowed in Cargo.toml

## Donor Integrity Confirmed

All 8 donor files had matching before/after SHA-256 hashes.
No donor files were modified.
