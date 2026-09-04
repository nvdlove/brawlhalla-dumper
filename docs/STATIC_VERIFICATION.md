# Static Verification

`verify-static` compares an AS3-derived class dump against an ABC-derived class
dump and produces a typed per-class / per-field report.

## Command

```powershell
cargo run -- verify-static `
  --as3 "output\synthetic_as3_dump.json" `
  --abc "output\abc_dump.json" `
  --out "output\static_verification.json"
```

The AS3 dump is generated with `analyze-as3` over the fixture AS3 source; the
ABC dump with `analyze-swf` over `tests/fixtures/synthetic_entity.swf`.

## Comparison model

Classes are matched by QName (with namespace normalization). For each matched
class the comparison covers: superclass, interfaces, field count, field names,
declared types, pool kind, pool index, byte offset, declaration order, pool
counts, and instance size.

Field comparison is keyed **by name**; declaration order is tracked separately,
so a rename is not conflated with a reordering.

## Result categories

| Status | Meaning |
|---|---|
| `exact_match` | identical fields, order, pools, size, super |
| `structural_match` | same layout but superclass differs |
| `semantic_name_mismatch` | field sets differ only in names |
| `declared_type_mismatch` | a matching field's declared type differs |
| `field_order_mismatch` | same fields, different declaration order |
| `layout_mismatch` | pool kind / pool index / byte offset differ |
| `missing_from_as3` | class or fields only in ABC |
| `missing_from_abc` | class or fields only in AS3 |
| `unresolved` | ABC size confidence unresolved — no exact claims |

## Synthetic result

`SyntheticEntity` produces `exact_match`: every field, type, pool index, byte
offset, pool count, and the `0x40` instance size agree between the AS3 and ABC
parsers. This proves **parser agreement**, not Brawlhalla correctness.

## Real-game claims

No real game SWF was found in `D:\projects\bh` (the only artifact is
`stratum-main/tests/fixtures/minimal.abc`, a donor unit-test fixture, not a
Brawlhalla binary). Real-game AS3/ABC verification is therefore **not claimed**;
the synthetic result is the only verified one. When a real SWF becomes
available, it can be fed through the same commands unchanged.
