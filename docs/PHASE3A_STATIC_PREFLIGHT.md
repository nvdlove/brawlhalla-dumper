# Phase 3A Static Preflight

Three correctness closures completed before the live design was accepted.

## 1. SWF FrameRate FIXED8

The SWF movie header stores FrameRate as a **FIXED8.8** value (raw u16 scaled
by 256), not a plain integer.

- `src/static_analysis/swf/tags.rs`: new `Fixed8 { raw: u16 }` with
  `as_f64() = raw / 256.0`.
- `src/static_analysis/swf/mod.rs`: `SwfFile.frame_rate: Fixed8`.
- `src/static_analysis/abc/mod.rs`: `SwfSummary` exposes both
  `frame_rate_raw` (u16) and `frame_rate` (f64).
- `tools/generate_synthetic_swf.py`: encodes 60.0 fps as
  `60 * 256 = 0x3C00`.
- Tests: 0 fps, 1 fps, 29.97-ish (7672/256 = 29.96875), 60 fps, raw
  round-trip — all green.
- `schemas/abc_dump.schema.json` updated; fixture hashes regenerated.

Evidence: `output/abc_dump.json` reports `frame_rate_raw: 15360,
frame_rate: 60.0`.

## 2. Bounded CWS decompression

Previously the decoder read to end and checked the size *afterwards*, allowing
a corrupt stream to expand far beyond the limit.

- `src/static_analysis/swf/container.rs`: `decompress_zlib_bounded` wraps the
  decoder in `.take(allowed + 1)` where `allowed` is the declared body length.
  The produced-length bound is checked **before** propagating decoder errors,
  so a stream cut by the cap is reported as `DeclaredLengthMismatch`, never as
  an unbounded allocation.
- Adversarial test `cws_expansion_cannot_exceed_allowed_bound`: an 8 MiB
  expansion with declared length 16 is rejected structurally; the bound is
  asserted directly for `allowed` in {16, 17, 1024}.

## 3. Real AS3<->ABC interface verification

`verify_class` previously hardcoded `let interface_match = true;`.

- `src/model.rs`: `ClassEntry.interfaces: Vec<String>` (the AS3 parser already
  captured `implements IFoo, IBar`).
- `src/static_analysis/analyzer.rs`: carries `source.implements` into the
  entry.
- `src/static_analysis/verify.rs`: real set comparison. Policy:
  `interface_match` = order-insensitive **set equality**; declaration order is
  tracked as a note; a differing set yields an `interface_mismatch` field diff
  and status.
- Synthetic fixture: `SyntheticEntity implements IDamageable, IEntity` in both
  the `.as` and the ABC `instance_info.interfaces`.
- Negative tests: missing, extra, different, multiple, and order-only
  (order-only stays `exact_match` with a note).
- Schemas: `class_dump` (interfaces property), `abc_dump`
  (frame_rate_raw/frame_rate), `static_verification` (interface_mismatch
  status + diff kind).

Result: `verify-static` still reports `1 exact` for SyntheticEntity with
`interface_match: True`.

## Acceptance

```
FIXED8 60 fps encodes/decodes correctly          PASS (test + abc_dump evidence)
CWS expansion cannot exceed the declared bound   PASS (adversarial test)
AS3 implements-list preserved                    PASS (synthetic_as3_dump)
ABC implements-list preserved                    PASS (abc_dump)
verify-static detects interface mismatch         PASS (negative tests)
synthetic exact_match still passes               PASS
all Phase 2.2A/2.2B outputs remain valid         PASS (schema tests)
```
