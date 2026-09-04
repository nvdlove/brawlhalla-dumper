# ABC Format Scope

Exactly what the Phase 2.2B static parser supports, and what it does not.

## SWF signatures

| Signature | Compression | Support |
|---|---|---|
| `FWS` | none | Supported |
| `CWS` | zlib | Supported |
| `ZWS` | LZMA | Structured `UnsupportedCompression` error (never fed to zlib) |
| other | — | `InvalidSignature` error |

## ABC-bearing tag codes

| Code | Name | Payload |
|---|---|---|
| 72 | DoABC (legacy) | ABC data directly |
| 82 | DoABC2 | u32 flags + null-terminated name + ABC data |

All such tags in a file are extracted (no first-block-only behavior).

## ABC versions

Supported major versions: 46, 47. Unknown majors return
`UnsupportedVersion`; minor versions are informational.

## Namespace kinds

Kind byte is preserved; the namespace pool stores `(kind, name_string_index)`.
Kind values: `0x08 NAMESPACE`, `0x16 PACKAGE`, `0x17 PACKAGE_INTERNAL`,
`0x18 PROTECTED`, `0x19 EXPLICIT`, `0x1A STATIC_PROTECTED`, `0x05 PRIVATE`.
Resolution does not depend on the kind value beyond namespacing.

## Multiname kinds

| Kind | Name | Payload |
|---|---|---|
| 0x07 | QName | ns, name |
| 0x0D | QNameA | ns, name |
| 0x0F | RTQName | name |
| 0x10 | RTQNameA | name |
| 0x11 | RTQNameL | — |
| 0x12 | RTQNameLA | — |
| 0x09 | Multiname | name, ns_set |
| 0x0E | MultinameA | name, ns_set |
| 0x1B | MultinameL | ns_set |
| 0x1C | MultinameLA | ns_set |
| 0x1D | TypeName | base, param_count, params |

Unknown kinds return `UnknownMultinameKind` (kind, index, offset, block).

## Trait kinds

0 Slot, 1 Method, 2 Getter, 3 Setter, 4 Class, 5 Function, 6 Const.
Attributes (high nibble): Final 0x1, Override 0x2, Metadata 0x4.

## Method flags

NEED_ARGUMENTS 0x01, NEED_ACTIVATION 0x02, NEED_REST 0x04, HAS_OPTIONAL 0x08,
SET_DXNS 0x40, HAS_PARAM_NAMES 0x80. Optional and param-name records are
skipped/preserved correctly.

## Compression policy

`CWS` bodies are zlib-decompressed and the declared uncompressed length is
validated against the actual decompressed size (`DeclaredLengthMismatch`).
`ZWS` is rejected structurally before any decompressor runs.

## Resource limits

| Limit | Value |
|---|---|
| decompressed SWF size | 512 MiB (`MAX_DECOMPRESSED_SIZE`) |
| tags per SWF | 65,536 |
| ABC blocks per SWF | 1,024 |
| constant-pool entries | 2²² |
| string bytes | 2²⁴ |
| methods / classes / metadata / scripts / bodies | 2²⁰ |
| code length per body | 2²⁶ |
| exceptions per body | 2¹⁶ |
| traits per owner | 2¹⁶ |
| typename parameters | 2¹⁶ |
| inheritance depth | 32 |

All counts are checked before allocation; `count * stride` and
`offset + length` use checked arithmetic where needed.

## Known unsupported cases

- LZMA-compressed SWF (`ZWS`) — structured error.
- Multiname kinds outside the table above — structured error.
- ABC major versions outside {46, 47} — structured error.
- Real-game SWF verification — not claimed; only synthetic fixtures are
  verified in this phase.
