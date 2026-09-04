# Static Analysis Pipeline

**Date:** 2026-08-06

## Pipeline Overview

```
.as files (gamefiles/) ──→ as3_parser ──→ ClassSource ──→ analyzer ──→ DumpReport (JSON/Rust)
                                                                     │
.swf file ──→ swf/ container ──→ abc/ parser ──→ layout ──→ AbcDumpReport ─┐
                                                                              ├─→ verify-static (per-class, per-field)
.as files ──────→ as3 pipeline ──→ DumpReport ───────────────────────────────┘
```

## Pipeline Steps

### 1. File Discovery (inventory)
- Walk input directory
- Filter by `.as` extension
- Count, categorize, report failures

### 2. AS3 Parsing (as3_parser)
- Regex-based extraction of class declarations
- Field extraction (var declarations, skipping static)
- Method extraction (function declarations, getters/setters, skipping static)
- Brace-counting for class body bounds
- Inner class exclusion

### 3. Classification (classifier)
- Maps AS3 type strings to Tamarin pool types:
  - `Boolean`, `int`, `uint` → U32 pool (4 bytes)
  - `Number` → Double pool (8 bytes)
  - Everything else → Atom pool (8 bytes)

### 4. Slot Layout (slot_layout)
- Pool layout computation: u32_start = parent_size; atom_start = align8(u32_start + u32_count*4); double_start = atom_start + atom_count*8
- Instance size = align8(double_start + double_count*8)
- Per-slot offset calculation

### 5. Inheritance Resolution
- Walk super chain
- Cache parent sizes
- Cycle detection (depth guard at 32)
- Unknown parents default to Object base (0x20)

### 6. Player Discovery (identifier)
- Find (GameSession, Player) pair by structural signature
- Damage field: score Number fields by usage patterns (`+=`, `> N`, `< 0`, `= 0`)
- Score field: find int field reset near damage resets
- Cache classes: find static var references to GameSession

### 7. SWF/ABC Analysis (swf/ + abc/ — Phase 2.2B)
- Parse SWF container: FWS/CWS supported, ZWS structured unsupported error,
  declared-length validation, bit-packed FrameSize RECT, bounded tag headers
- Extract every DoABC tag (72 and 82) with flags/name metadata
- Parse ABC: constant pools (index-zero aware), namespaces, all required
  multiname kinds incl. TypeName, methods and flags, metadata, instance/class/
  script info, method bodies, and all seven trait kinds
- Resolve real QNames; preserve trait_index / abc_slot_id / pool_index /
  byte_offset as distinct concepts
- Compute pool classification and byte-offset layout with explicit parent-size
  confidence (computed / reference_only / unresolved)
- `verify-static` compares AS3 and ABC class layouts per class and per field

### 8. Output (output/)
- JSON: pretty-printed, deterministic (BTreeMap key ordering)
- Rust: module-per-class with const definitions

## Determinism Guarantees

- `BTreeMap` for all class and slot ordering
- Sorted field traversal within pools
- No embedded timestamps in canonical class dump
- Run timestamps only in run manifest (captured_at field, skippable)
