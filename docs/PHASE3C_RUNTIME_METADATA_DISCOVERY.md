# Phase 3C — Runtime Metadata Discovery

> **Historical / superseded operationally by Phase 3C.2.** Preserve the failed donor-route evidence below, but use the current live-pool route (`AvmCore+0x78`) and `m_loadedTraits` at `Q+0x0F8`; see `PHASE3C2_STATIC_REPIN.md`.

Command: `live inspect-avm-runtime` → `output/live/runtime_metadata_discovery.json`
(exit code **26** = `EXIT_ABCENV_UNRESOLVED`; the discovery doc is the
honest structured artifact — every step reports its own status).

Roots re-derived fresh from AIR slots each sample (never reused absolute
addresses; same epoch as the Gate A fingerprint):

```text
P PlayerAvmCore    (slot RVA)
T PlayerToplevel   (slot RVA)
C CodeContext      (route C, T+0x120)
S ScriptPlayer     (supporting root)
```

## PoolObject — VALIDATED (2 independent routes)

```text
Q1 = *[P + 0xAE8] = 0x000003B49F9AFE50
Q2 = *[T + 0x100] = 0x000003B49F9AFE50
routes_agree = true
object probe: readable, aligned, vtable 0x00007FFD3BCCA438 canonical + inside
AIR module
```

This reproduces the historical `P + 0xAE8 active_pool candidate
0x000003B49F9AFE50` exactly — independent corroboration across process
epochs.

**namedTraits hashtable: NOT validated on this build.** `*[Q + 0x188] =
0x000001DE2D2080B0` is readable, but the heap_hashtable layout reads
`size = 2444709952` (+0x10) and `entries = 0x0000000001010000` (+0x8) whose
`entries + 0x10` span is not readable. The candidate layout
(ENTRIES +0x8 / SIZE +0x10 / CAPACITY +0x14, buckets at entries + 0x10,
stride 0x20) does **not** validate on this build. Reported honestly; the
class walk refuses (exit 25).

## AbcEnv — UNRESOLVED

`*[P + 0xAD8]` still reads null on this build (historical observation
reproduced). The scoped catalog has **no** `abcenv` anchors
(`insufficient` in the budget), so no structural fingerprint exists to
distinguish an alternative candidate. Per Phase 3C §18 the result is
`AbcEnvUnresolved` — no guess made.

## Domain / DomainEnv — VALIDATED (relationship chain)

```text
S + 0xF0  -> SwfPlayer  (readable)
SwfPlayer + 0x50 -> DomainEnv (readable)
DomainEnv + 0xD0 -> Domain primary = 0x000003B49F9AF280 (object probe OK)
DomainEnv + 0xD8 -> Domain secondary = 0x0 (null, acceptable)
```

## Namespace set — CANDIDATE (not validated)

`*[Q + 0xB0] = 0x000003B49FA16240` is readable, but the NamespaceSet URI
iteration (COUNT +0x30 / FIRST +0x38) resolved **0 URIs** — the namespace
object or URI-string layout does not line up on this build. Status:
`candidate`, not validated.

## CodeContext — VALIDATED

Route C (`*(T + 0x120) == C`) reproduced from the clean Gate A rerun.

## ScriptPlayer vtable classification — CORRECTED (Phase 3C §24)

New `scriptplayer_vtable` step:

```text
vtable table  = 0x00007FFD3BE0BAB0  (readable, inside AIR module)
sampled entries: 8/8 point into executable AIR pages
status: validated
```

This is the correction the master prompt required: a normal C++ vtable table
resides in readable non-executable memory; the correct test is
table-readable + in-module + entries-executable. The Phase 3B
"supporting-only because non-executable page" classification was exactly this
misconception and is superseded.

## Warnings carried in the output

- `abcenv has no scoped anchors; a null P+0xAD8 is reported unresolved, never guessed`
- `P+0xAD8` null result is not ignored (it is the reason the phase cannot
  reach AbcEnv through P).

## Read budget

1128 bytes read (budget 16 MiB). All reads pointer-aligned, bounded,
relationship-driven; no heap scan.
