# Phase 3C.1 Live Layout Repin

> **Historical / superseded operationally by Phase 3C.2.** Preserve the observations below, but do not use `Q+0x188` as a current named-traits offset. Current-build AIR repins `m_loadedTraits` to `Q+0x0F8`; see `PHASE3C2_STATIC_REPIN.md`.

## Run

- Clean live source commit: `7f3ccf5b4d426075e7221d5a0d3a3719438462ed`
- Process: Brawlhalla.exe PID 17208 (start `2026-08-07T01:06:49Z`),
  AIR SHA-256 `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`,
  AIR base `0x7FFD3AF70000`, size 20910080, `exact_known_build`.
- Commands (5 samples, 100 ms): `probe-named-traits` (exit 0, 95,870 bytes),
  `walk-runtime-classes` (exit 34, 1,224 bytes), `compare-runtime-static`
  (exit 30).
- Evidence: `evidence/phase3c1/{header_probe,class_catalog,static_comparison}`.

## Root derivation (fresh per run, never reused absolute addresses)

- Pool Q revalidated through the two independent routes
  (P+0xAE8 == T+0x100 == `0x000003B49F9AFE50`).
- `NT = *[Q + 0x188] = 0x000001DE2D2080B0` — identical to the Phase 3C
  observation (same process epoch).

## Observed bounded header window at NT (qword view)

```text
+0x00 0x00007FFD3BCDB3C0   canonical; INSIDE the AIR module
                           (base + 0xD6B3C0) — vtable-like header word
+0x08 0x0000000001010000
+0x10 0x0000059091B75040   the "plausible pointer" hypothesis — span
                           unmapped at every nearby numQuads candidate
+0x18 0x0000000000538A4F
+0x20 0x000000000DAD769C
+0x28 0x000000000039A929
...   (small, non-canonical qwords, no power-of-two pair)
```

## Old generic model diagnostic (recorded, then rejected)

- `+0x08` "entries" = `0x1010000` (not a plausible heap pointer),
- `+0x10` low u32 "size" = `0x91B75040` = 2,444,709,952 (> cap),
- `+0x14` low u32 "capacity" = `0x590` = 1424.
- Rejection reason recorded verbatim: `size 2444709952 exceeds the plausible
  cap 16384`.

## Candidate scoring summary

16 candidate layouts were tested. Every one was rejected by the mandatory
invariants. Representative rejections:

- `mo=0x0, po=0x8/0xC`: numQuads=0 (not power of two), size 16,842,752.
- `mo=0x0, po=0x10/0x14`: numQuads=1424 (not power of two).
- `mo=0x10, po=0x0/0x4`: numQuads=32765 > cap.
- `mo=0x10, po=0x18/0x1C`: numQuads=0.
- `mo=0x10, po=0x10/0x14`: structurally rejected by the new overlap rule
  (the pair overlaps the m_quads qword), and independently 0x590 is not a
  power of two.

The full qword at `+0x10` (`0x59091B75040`) is recorded **before** any u32
interpretation (Phase 3C.1 §8).

## Cross-registry comparison

- `Q+0x108` global_traits → `0x000003B49FA14580` (near Q)
- `Q+0x110` lookup_cache → `0x000003B49FA14568` (near Q)
- `Q+0x188` namedTraits  → `0x000001DE2D2080B0` (different heap region)

The namedTraits object lives in a different allocation region than the two
other registries, so no container-layout corroboration could be obtained
(`cross_registry_layout_agreement = false`).

## Conclusion

The historical `MultinameHashtable` header model does **not** fit the live
header of this exact AIR build under the mandatory invariants. The layout is
**unresolved**; the class walk is correctly gated (exit 34). No layout was
guessed to force a catalog. The full raw observations are in
`output/live/named_traits_layout_probe.json` (schema-validated).
