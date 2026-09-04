# Phase 2.2B Verdict

Answers to the Phase 2.2B acceptance questions.

1. **What is the final Git commit?** The Phase 2.2B completion commit — see
   `git log` (recorded in `output/phase2_2b_run_manifest.json`).
2. **How many total tests pass?** **138** — 111 unit/integration + 27 JSON
   Schema validation, under `cargo test --all-targets`.
3. **Did strict Clippy pass?** Yes — `cargo clippy --all-targets -- -D warnings`
   exits 0 with zero warnings (evidence: `evidence/phase2_2b/build/clippy.txt`).
4. **Which SWF signatures are supported?** `FWS` (uncompressed) and `CWS`
   (zlib). `ZWS` returns a structured `UnsupportedCompression` error.
5. **Which ABC tag codes are supported?** 72 (DoABC legacy) and 82 (DoABC2).
6. **How many ABC blocks were parsed in the multi-block test?** 2 — the
   `synthetic_entity_two_blocks.swf` test parses both blocks.
7. **Which multiname kinds are supported?** 0x07 QName, 0x0D QNameA, 0x0F
   RTQName, 0x10 RTQNameA, 0x11 RTQNameL, 0x12 RTQNameLA, 0x09 Multiname,
   0x0E MultinameA, 0x1B MultinameL, 0x1C MultinameLA, 0x1D TypeName.
8. **Which trait kinds are supported?** 0 Slot, 1 Method, 2 Getter, 3 Setter,
   4 Class, 5 Function, 6 Const — with Final/Override/Metadata attributes.
9. **Did the parser resolve `SyntheticEntity`?** Yes — real QName emitted,
   no placeholder names.
10. **Did it resolve every required field name and type?** Yes — `entityID:uint`,
    `damage:Number`, `owner:Object`, `enabled:Boolean`, `target:SyntheticEntity`.
11. **Were ABC slot IDs preserved separately from byte offsets?** Yes —
    `trait_index`, `abc_slot_id`, `pool_index`, and `byte_offset` are distinct
    fields in `abc_dump.json`.
12. **What were the fixture pool counts and instance size?** u32 2, atom 2,
    double 1; instance size `0x40`.
13. **Did CWS parsing pass?** Yes — `synthetic_entity_cws.swf` decompresses and
    parses (unit test `cws_fixture_decompresses_and_parses`).
14. **Did ZWS produce the required structured result?** Yes —
    `UnsupportedCompression` error, never fed to zlib.
15. **Did malformed inputs avoid panics?** Yes — the 8-fixture malformed corpus
    runs under `catch_unwind` and always yields a structured result.
16. **Was the deferred donor test completed?** Yes —
    `abc_layout::abc_pools_classify_any_and_class_refs_as_atoms` parses
    `synthetic_types.swf` with the new reader: `*`/class-ref → atom,
    int/uint/Boolean → u32, Number → double. Deferred count is now 0.
17. **Did `verify-static` read both AS3 and ABC inputs?** Yes — it deserializes
    `DumpReport` (AS3) and `AbcDumpReport` (ABC) and compares them.
18. **Did the synthetic class produce `exact_match`?** Yes — `SyntheticEntity`
    is `exact_match` with zero pool/field diffs.
19. **Did all negative comparison tests pass?** Yes — changed name, type, order,
    superclass, missing field, pool index, and byte offset are each detected.
20. **Are all required outputs present?** Yes — `abc_dump.json`,
    `synthetic_as3_dump.json`, `static_verification.json`, schemas, fixtures,
    docs, evidence, and the run manifest.
21. **Are all new outputs deterministic?** Yes — byte-identical across two runs
    (evidence: `evidence/phase2_2b/determinism/`).
22. **Did all new outputs pass JSON Schema validation?** Yes — `abc_dump.json`
    and `static_verification.json` validate against their schemas plus 17
    negative cases (27 schema tests total).
23. **Was a real game SWF found?** No. The only candidate artifact is
    `stratum-main/tests/fixtures/minimal.abc` (a donor unit-test fixture, not a
    Brawlhalla binary; signature is not an SWF).
24. **If found, what was the parse result?** N/A — intentionally not parsed;
    no real-game claim is made.
25. **Is the static pipeline ready for a separately scoped read-only live
    phase?** Yes — every static requirement passes on synthetic proof; the
    remaining live-memory work (a separate, read-only phase) can now be
    designed against stable, deterministic static anchors.

---

```
READY_FOR_PHASE_3_LIVE_READ_DESIGN
```

This verdict authorizes only the **design** of a future read-only backend. It
does not authorize writes, injection, hooks, automation, or evasion — and no
such implementation exists in this repository.
