# ABC Parser Architecture

Standards-correct SWF container + AVM2 ABC parsing for the standalone static
dumper. Byte parsing, name resolution, layout computation, and JSON emission
are kept in separate modules.

## Module layout

```
src/static_analysis/swf/            SWF container layer
├── mod.rs          SwfFile parse pipeline + DoABC block extraction
├── error.rs        Typed SwfError (offset + context + kind)
├── bit_reader.rs   Big-endian bit reader + FrameSize RECT decode
├── container.rs    Header parse (FWS/CWS/ZWS), zlib decompression, length validation
└── tags.rs         Short/long tag headers, movie header, End-tag handling

src/static_analysis/abc/            AVM2 ABC layer
├── mod.rs          build_report() -> canonical AbcDumpReport
├── error.rs        Typed AbcError (offset + context + kind)
├── reader.rs       Bounded byte reader with strict U30
├── model.rs        Parse-output data model (no serialization)
├── constant_pool.rs  int/uint/double/string/namespace/namespace_set/multiname pools
├── multiname.rs    All required multiname kinds incl. TypeName
├── traits.rs       All seven trait kinds + Final/Override/Metadata attributes
├── parser.rs       ABC syntax: methods, metadata, instance/class/script, bodies
├── resolver.rs     Pool-index -> typed name resolution
└── layout.rs       Pool classification + byte-offset layout + parent resolution

src/static_analysis/verify.rs       AS3-versus-ABC per-class/per-field comparison
src/slot_layout.rs                  Shared Tamarin pool-layout computation (both sides)
```

## Responsibility boundaries

| Concern | Owner |
|---|---|
| Bounded raw reads, strict U30 | `abc/reader.rs` |
| SWF decompression / container | `swf/container.rs` |
| Tag extraction | `swf/tags.rs` + `swf/mod.rs::extract_abc_blocks` |
| ABC syntax parsing | `abc/parser.rs` + `abc/traits.rs` + `abc/constant_pool.rs` |
| Name/type resolution | `abc/resolver.rs` |
| Layout computation | `abc/layout.rs` (uses `slot_layout.rs` for offsets) |
| Canonical output | `abc/mod.rs::build_report` (JSON via serde on layout types) |
| AS3/ABC verification | `verify.rs` |

Byte parsing never emits JSON; JSON emission never parses bytes.

## SWF layer

- `parse_header`: validates the 8-byte signature header (`FWS`/`CWS` supported,
  `ZWS` returns `UnsupportedCompression`; anything else `InvalidSignature`),
  validates the declared uncompressed length against the reconstructed stream.
- `decompress_body`: `FWS` passes through; `CWS` zlib-decompresses with a
  documented bound. Length mismatch is a `DeclaredLengthMismatch` error.
- `parse_movie_header`: decodes the bit-packed FrameSize RECT (5-bit nbits,
  four signed values, byte-aligned), then FrameRate and FrameCount, returning
  the real tag-stream offset. Tag parsing starts only after this header.
- `iter_tags`: short (6-bit length) and long (0x3F + u32 length) tag headers,
  bounded against remaining bytes (`TagOutOfBounds`), stops at End tag (code 0).
- `extract_abc_blocks`: collects every tag-82 (flags + null-terminated name +
  ABC) and tag-72 (raw ABC payload) block in tag order; never stops at the
  first block.

## ABC layer

- `reader::read_u30`: one to five bytes, at most 30 bits, rejects overlong
  encodings, missing terminators, values exceeding 30 bits, and truncation.
- Constant pools preserve index-zero semantics explicitly.
- Namespace indices resolve through the namespace pool (never as string
  indices); namespace kinds and names are preserved separately.
- Multinames resolve through the multiname pool; `TypeName` parses base +
  parameter count + parameter indices (bounded).
- Instance/class/script/method-body sections are all count- and bounds-checked.
- Trait parsing preserves `trait_index`, `abc_slot_id`, `pool_index`, and
  `byte_offset` as distinct concepts; default-value kind is read only when a
  nonzero `vindex` says so; metadata attribute is parsed as count + indices.

## Deviations from the suggested layout (documented)

- `bit_reader.rs` lives under `swf/` (it only serves the SWF RECT) instead of
  as a shared crate-level module.
- `resolver.rs` returns `(String, warnings)` instead of a typed
  `ResolveError`; unresolved references emit `<unresolved-multiname:INDEX>`
  strings plus warnings (the canonical-QName contract).
- `layout.rs` and `verify.rs` are `pub` under `static_analysis` rather than
  nested deeper; they are small enough to keep the tree flat.
