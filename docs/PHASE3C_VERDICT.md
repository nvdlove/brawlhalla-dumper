# Phase 3C — Verdict

> **Historical / superseded operationally by Phase 3C.2.** This verdict remains evidence for the earlier phase, but its `Q+0x188` operational assumption is no longer current. See `PHASE3C2_STATIC_REPIN.md` for the corrected live/runtime state.

Answers to the master-prompt question set, based only on committed source and
captured live evidence.

## Answers

1. **Clean commit used for the live run** — `b0523c393c152477cde2ac43eccc1b893f2daf71`
   (`output/live/phase3c_run_manifest.json` `live_source_commit`; source scope
   clean at run time).
2. **Final Git commit** — see the docs/evidence commit created with this
   verdict (recorded as `final_commit` in the manifest if updated).
3. **Tests passing** — **318** (`cargo test --all-targets`: 246 bin unit +
   72 integration, including file-based validation of the live Phase 3C
   outputs).
4. **Strict Clippy** — passed (`clippy --all-targets -- -D warnings`, exit 0,
   zero warnings).
5. **Corrected PE Machine values** — `process.pe_machine = 0x8664`,
   `air.pe_machine = 0x8664`, loaded-vs-disk comparison true.
6. **ARM64 pointer width** — corrected to 64 (`Arch::Arm64 => 64`).
7. **AIR SHA-256 reproduced by the clean rerun** — yes,
   `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`.
8. **Routes B and C after clean rerun** — both stable 5/5
   (`*(P+0xAC0) == H`, `*(T+0x120) == C`).
9. **Route A after clean rerun** — `*(T + 0x20) != P` (historical failure
   reproduced; carried into Phase 3C as the repin input).
10. **New T→P field offset found** — yes, **three** stable candidates:
    `T + 0x718`, `T + 0xE98`, `T + 0xFB0`.
11. **Number of matches** — 3.
12. **Unique / stable / ambiguous** — **ambiguous** (all three present in
    5/5 samples; no auto-selection per promotion rules).
13. **Active PoolObject candidate** — `0x000003B49F9AFE50`
    (`*[P+0xAE8] == *[T+0x100]`), identical to the historical observation.
14. **Independent relationships validating it** — **2** (P route and T
    route agree) + object probe (canonical, readable, vtable in AIR module).
15. **P+0xAD8 still null** — **yes**.
16. **AbcEnv found elsewhere** — **no**. No scoped `abcenv` anchors exist;
    reported `AbcEnvUnresolved`, not guessed.
17. **Evidence validating it** — n/a (unresolved).
18. **Domain/DomainEnv path validated** — **yes**:
    `S→SwfPlayer(+0xF0)→DomainEnv(+0x50)→Domain(+0xD0) = 0x000003B49F9AF280`
    (object-probed), secondary null.
19. **Runtime string layout validated** — anchors pinned (`string` scope
    sufficient: LENGTH/DATA/FLAGS/EXTERNAL usable) and the reader passes the
    fake-memory suite, but **live string resolution was not demonstrated**
    (NamespaceSet URI iteration resolved 0 URIs on this build).
20. **Namespaces/multinames readable through the graph** — **no** (0 URIs
    resolved via the candidate NamespaceSet).
21. **Traits/TraitsBindings sufficiently pinned** — Traits qname path usable;
    **TraitsBindings insufficient** (slot metadata unresolved).
22. **ScriptPlayer vtable classification corrected** — **yes**: table
    readable + in-module, 8/8 sampled entries point into executable AIR pages
    (Phase 3B's "non-executable page ⇒ supporting-only" was the misconception).
23. **Runtime classes enumerated** — **0** (walk structurally refused).
24. **Object resolved** — **no**.
25. **Entity resolved** — **no**.
26. **GameType resolved** — **no**.
27. **CameraController resolved** — **no**.
28. **Game-object instance read** — **no** (metadata-only traversal).
29. **Heap scan performed** — **no** (bounded object-field scans only; every
    scan recorded and budgeted).
30. **Target bytes read** — **23 464** total across the four commands
    (21 400 + 1 128 + 936 + 0) against budgets of 8/16/32 MiB.
31. **Live outputs validated against schema** — **yes**: repin profile,
    metadata discovery, class catalog (gated) and the run manifest all pass
    their schemas (integration tests validate the actual files). The
    comparison artifact is absent by design (command refused).
32. **Safety scan read-only** — **yes**: zero implementation hits for all 12
    forbidden APIs.
33. **What blocks the next phase** — (a) **namedTraits hashtable layout** on
    this AIR build (size/entries at +0x10/+0x8 read garbage; the class
    registry is unreachable from the validated PoolObject), (b) **AbcEnv**
    (null P+0xAD8, no scoped anchors, no alternative relationship pinned),
    (c) **TraitsBindings/slot metadata** (insufficient). Until (a) is
    resolved no class can be enumerated, so no Object/Entity/GameType
    metadata can be proven and the class-to-object bridge cannot be
    justified.

---

## Verdict

```text
NOT_READY_FOR_PHASE_3D_CLASS_TO_OBJECT_BRIDGE
```

Phase 3C honestly achieved: corrected PE/architecture preflight, clean
committed live rerun, PoolObject validation through two independent routes,
Domain/DomainEnv validation, ScriptPlayer vtable classification correction,
bounded repin discovery (ambiguous, 3 stable candidates), and a
structurally-refusing class walk with exact missing pins documented. It did
**not** resolve `Object`, `Entity`, or `GameType` through runtime metadata
traversal, so the READY gate is not met.

## Required next-step inputs (exact missing pins)

- The true `size`/`entries` field offsets of the heap_hashtable behind
  `PoolObject::NAMED_TRAITS_HASHTABLE` (+0x188) for AIR SHA-256
  `714be535…` (or a different validated route into the class registry).
- A relationship-driven AbcEnv route (DomainEnv/Domain linkage) or scoped
  `abcenv` anchors.
- TraitsBindings/slot-metadata pins for the Entity 282-field cross-check
  (optional for a QName-only catalog, required for layout proof).

---

## Phase 3C.1 update

For the namedTraits/class-registry question, this verdict is superseded by
`docs/PHASE3C1_VERDICT.md`. Phase 3C.1 added the MultinameTraitsHashtable
model and a dedicated live header probe; the probe returned `unresolved` for
AIR `714be535…`, so the class walk remains gated and the phase verdict stays
`NOT_READY_FOR_PHASE_3D_CLASS_TO_OBJECT_BRIDGE`.