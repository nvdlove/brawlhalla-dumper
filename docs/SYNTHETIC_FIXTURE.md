# Synthetic Fixture

A deterministic, network-free SWF/ABC fixture proving the standards-correct
parser end-to-end. The fixture deliberately uses `SyntheticEntity` — never the
real game `Entity` — so it can never be mistaken for a current Brawlhalla
binary.

## Generator

`tools/generate_synthetic_swf.py` builds every fixture byte-by-byte and prints
SHA-256 hashes. Run with:

```
python tools/generate_synthetic_swf.py
```

It reproduces the committed bytes exactly; hashes are pinned in
`tests/fixtures/SHA256SUMS.txt`.

## Primary class

```actionscript
class SyntheticEntity extends Object {
    public var entityID:uint;
    public var damage:Number;
    public var owner:Object;
    public var enabled:Boolean;
    public var target:SyntheticEntity;
}
```

ABC coverage: real U30 encoding, string pool, namespace pool, multiname pool
(QName), method infos (cinit/iinit/script init), a class trait, five slot
traits with declared types, and three method bodies.

## Pool classification class

`SyntheticTypes` covers the full Tamarin pool classification:

```actionscript
class SyntheticTypes extends Object {
    public var anyVal:*;         // atom
    public var intVal:int;       // u32
    public var uintVal:uint;     // u32
    public var boolVal:Boolean;  // u32
    public var numVal:Number;    // double
    public var selfRef:SyntheticTypes; // atom
}
```

## Fixtures produced

| File | Purpose |
|---|---|
| `synthetic_entity.swf` | FWS, tag 82 |
| `synthetic_entity_cws.swf` | CWS (zlib), tag 82 |
| `synthetic_entity_tag72.swf` | FWS, tag 72 (legacy framing) |
| `synthetic_entity_two_blocks.swf` | FWS, two tag-82 ABC blocks |
| `synthetic_types.swf` | FWS, tag 82, pool-classification class |
| `synthetic_entity.as` | matching AS3 source for `verify-static` |
| `malformed/*.bin` | 8 malformed inputs (see below) |

## Expected derived layout (SyntheticEntity)

```
pools:    u32 2 (entityID, enabled) · atom 2 (owner, target) · double 1 (damage)
instance: 0x40  (0x20 base + 2×4 + 2×8 + 1×8)
entityID @ 0x20  ·  enabled @ 0x24  ·  owner @ 0x28  ·  target @ 0x30  ·  damage @ 0x38
abc slot IDs 1..5 in declaration order (distinct from pool indices and offsets)
```

## Malformed corpus

`truncated_header`, `invalid_signature`, `declared_length_mismatch`,
`zws_unsupported`, `truncated_rect`, `bad_long_tag_length`,
`truncated_abc_pool`, `overlong_u30`. The corpus test feeds every file through
the full parse pipeline under `catch_unwind` and requires a structured result —
never a panic.

## Determinism

The generator contains no time, random, or host-path input, so the committed
`.swf` bytes are reproducible bit-for-bit.
