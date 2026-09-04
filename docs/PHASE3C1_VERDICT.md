# Phase 3C.1 Verdict

> **Historical / superseded operationally by Phase 3C.2.** This document preserves the Phase 3C.1 observation and failed hypothesis. Current-build AIR disassembly repins `m_loadedTraits` to `Q+0x0F8`; `Q+0x188` is not a named-traits table. See `PHASE3C2_STATIC_REPIN.md`.

## Question set (Phase 3C.1 §44)

1. **What clean commit was used for live probing?**
   `7f3ccf5b4d426075e7221d5a0d3a3719438462ed` (clean tree; source scope
   clean at every capture).
2. **What is the final commit?**
   `c0c6ee3da12ceb3f0146799fc111fab3b738292e` (recorded after the evidence/docs commit).
3. **How many tests pass?**
   350 (272 unit + 78 schema) — `cargo test --all-targets` exit 0.
4. **Did strict Clippy pass?**
   Yes — `cargo clippy --all-targets -- -D warnings` exit 0, zero warnings.
5. **What current AIR SHA-256 was observed?**
   `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
   (`exact_known_build`).
6. **What current Q PoolObject address was observed?**
   `0x000003B49F9AFE50` (revalidated via P+0xAE8 == T+0x100).
7. **What current namedTraits pointer was observed?**
   `0x000001DE2D2080B0` (= `*[Q + 0x188]`, same process epoch as Phase 3C).
8. **Did the previous generic HeapHashtable layout validate?**
   No. Diagnostic: entries `0x1010000`, size `0x91B75040` (2,444,709,952
   > cap), capacity 1424 → rejected.
9. **What full qword was observed at namedTraits+0x10?**
   `0x0000059091B75040` (recorded before any u32 interpretation).
10. **What candidate offsets were tested for `m_quads`?**
    `{0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30}`; only `0x00` (→ AIR
    pointer) and `0x10` (→ `0x59091B75040`) yielded canonical readable
    pointer candidates, and their pair windows all failed.
11. **Which `m_quads` offset won?**
    None.
12. **What `size` offset won?**
    None.
13. **What `numQuads` offset won?**
    None.
14. **What live `size` was observed?**
    No candidate satisfied the invariants, so no validated size. The raw
    header u32s were recorded in the probe artifact.
15. **What live `numQuads` was observed?**
    No validated numQuads (all nearby u32 candidates failed power-of-two /
    bound / span checks).
16. **Was `numQuads` power-of-two?**
    Not for any accepted candidate (16 candidates tested, 0 accepted).
17. **What was the validated Quad stride?**
    Not validated (no table reached Quad enumeration).
18. **Did the array begin directly at `m_quads`?**
    Not demonstrated (no `m_quads` validated).
19. **How many occupied Quads were counted?**
    0 (the walk is gated before enumeration; the probe sampled no Quad
    because no table validated).
20. **Did occupied count equal header size?**
    N/A — no validated header.
21. **Did `Q+0x108` or `Q+0x110` corroborate the header layout?**
    No. Both objects live near Q (`0x3B49FA14580` / `0x3B49FA14568`) while
    namedTraits (`0x1DE2D2080B0`) is in a different heap region;
    `cross_registry_layout_agreement = false`.
22. **How many direct Stringp names resolved?**
    0 (no validated table to enumerate).
23. **How many direct Traits values validated?**
    0.
24. **How many had Quad-name == Traits-qname?**
    0.
25. **Was ClassClosure back-reference validation demonstrated?**
    In deterministic fake-memory unit tests (positive + mismatch cases);
    not reachable live because no Traits validated.
26. **How many runtime classes were cataloged?**
    0.
27. **Was `Object` resolved?** No.
28. **Was `Entity` resolved?** No.
29. **Was `GameType` resolved?** No.
30. **Was `CameraController` resolved?** No.
31. **Was AbcEnv required?**
    No — recorded unresolved, not required for the namedTraits walk
    (Phase 3C.1 §23).
32. **Was TraitsBindings required?**
    No — kept `insufficient`, not required for a QName-level catalog
    (Phase 3C.1 §24).
33. **Were any live Entity/GameType instances read?**
    No.
34. **Was any heap scan performed?**
    No — bounded header windows and the direct Quad array only.
35. **How many target bytes were read?**
    97,094 total: probe 95,870 + walk attempt 1,224 (fingerprint uses file
    hashing; compare reads files only). Read budgets enforced
    (probe 8 MiB, walk 32 MiB).
36. **Did every live output pass schema validation?**
    Yes — the probe and profile outputs are validated against their
    schemas by the CLI itself; the run manifest validates against
    `phase3c1_run_manifest.schema.json`; the migrated class catalog against
    the rewritten `runtime_class_catalog.schema.json`. All 78 schema tests
    pass.
37. **Did the safety scan remain read-only?**
    Yes — 0 hits across all 12 forbidden APIs
    (`evidence/phase3c1/safety/scan.txt`).
38. **What exact blocker remains?**
    The MultinameTraitsHashtable header layout for AIR `714be535…` is not
    confirmed: the observed header at `0x000001DE2D2080B0` does not match
    the historical candidate model under any tested `(m_quads, size,
    numQuads)` combination. Until a layout is repinned live, no runtime
    class can be enumerated from the validated pool.

## Required class proof (Phase 3C.1 §21)

```text
Object      -> NOT resolved (walk gated)
Entity      -> NOT resolved (walk gated)
GameType    -> NOT resolved (walk gated)
CameraController -> NOT resolved (walk gated)
```

## Strict Phase 3C.1 build discipline (Phase 3C.1 §39)

All four gates exit 0 with zero warnings at the live source commit and again
after the evidence/docs commit.

## Verdict

```text
NOT_READY_FOR_PHASE_3D_CLASS_TO_OBJECT_BRIDGE
```

The exact-build MultinameTraitsHashtable layout is **not** confirmed and the
direct registry traversal did **not** resolve `Object` / `Entity` /
`GameType`. Phase 3C.1 stopped honestly at the correct gate rather than
guessing a layout to force a catalog.
