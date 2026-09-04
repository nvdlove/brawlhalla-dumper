# Runtime Anchor Catalog

**Artifact**: `output/runtime_anchor_catalog.json`
**Schema**: `schemas/runtime_anchor_catalog.schema.json`
**Source**: `D:\projects\bh\stratum-main\generated\dumper\tamarin_structs.rs`
**Generator**: `tools/build_phase3a_anchors.py`

## 1. Purpose

The old `reference_comparison.json` flattened Tamarin constants and lost
module context, making names like `VTABLE_OFFSET`, `GAMESESSION_OFFSET`,
`SIZE_OFFSET`, and `COUNT_OFFSET` ambiguous. The catalog rebuilds every
constant with its **real Rust module scope** so every reference is
unambiguous.

Scope root (derived from `stratum-main/src/bin/*.rs` wiring):
`stratum::bot::dumper::tamarin_structs`

## 2. Counts

| Metric | Value |
|---|---|
| Anchors cataloged | 1289 |
| `pub const` declarations in source | 1297 (8 unparsed multi-line string/array constants: `AIR_DLL_HASH_PINNED_AGAINST`, `BODY_PART_NAMES`, `CORE_ITEMS`, `LABEL_PREFIXES`, `ROTATION_FIELDS`, `SCALE_FIELDS`, `SWAPPABLE_FIELDS`, `WEAPONS` — no offset semantics) |
| module RVAs | 5 |
| slot RVAs | 19 |
| vtable RVAs | 17 |
| field offsets | 524 |
| sizes | 48 |
| build identity | 1 |
| other constants | 675 |
| **pin_required** (0x0 / unverified) | **374** |
| pinned_reference (per source) | 46 |
| candidate | 7 |
| reference_only | 862 |
| duplicate unqualified names | 51 |

## 3. Usage rules

- Always reference anchors by `qualified_symbol`
  (`stratum::bot::dumper::tamarin_structs::playeravmcore::HOST_BACKREF_OFFSET`),
  never by bare name.
- **A `0x0` PIN_REQUIRED placeholder is never a valid runtime offset.**
- `status` reflects what the source claims; promotion to a live anchor still
  requires the full validation hierarchy (see `RUNTIME_VALIDATION_RULES.md`).

## 4. Candidate AIR anchors (per source: pinned_reference)

| Qualified symbol | Value |
|---|---|
| `...::AVMCORE_SLOT_RVA` | 0x1218FE0 |
| `...::PLAYERAVMCORE_SLOT_RVA` | 0x1219040 |
| `...::PLAYERTOPLEVEL_SLOT_RVA` | 0x1218FF0 |
| `...::HOST_SLOT_RVA` | 0x1219038 |
| `...::SCRIPTPLAYER_SLOT_RVA` | 0x1219048 |
| `...::CODECONTEXT_SLOT_RVA` | 0x1219020 |
| `...::PLAYER_VTABLE_RVA` | 0xD43BE0 |
| `...::PLAYERAVMCORE_VTABLE_RVA` | 0xE42880 |
| `...::PLAYERTOPLEVEL_VTABLE_RVA` | 0xECCA78 |
| `...::ATOM_STATIC_GETTER_RVA` | 0xB9908 (reference_only) |

These are **candidate reference anchors only** — they are not "current"
without an AIR module fingerprint and independent validation. `VtableRva` /
`VtableSlot` arithmetic is provided by `src/live_design/address.rs`.

## 5. Determinism

The catalog is a pure function of the source file; `source_sha256` pins the
exact input. Regenerating produces byte-identical JSON.
