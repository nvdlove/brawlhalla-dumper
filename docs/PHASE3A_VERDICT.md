# Phase 3A Verdict

**Date**: 2026-08-06

1. **Final commit**: see `PHASE3A_WORK_LOG.md`; the completion commit is
   recorded at the end of this pass (tree clean at the manifest commit).
2. **Tests passing**: 195 total — 153 unit (bin) + 42 schema-validation
   (integration).
3. **Strict Clippy**: `cargo clippy --all-targets -- -D warnings` exits 0 with
   zero warnings.
4. **FIXED8 corrected**: yes — `Fixed8 { raw }` with `as_f64() = raw / 256.0`;
   the 60 fps fixture encodes `0x3C00`; `abc_dump.json` reports
   `frame_rate_raw: 15360, frame_rate: 60.0`.
5. **Bounded CWS proven**: yes — the decoder is wrapped in `.take(allowed + 1)`
   and the adversarial test proves an 8 MiB expansion with a declared length of
   16 is rejected structurally without an unbounded allocation.
6. **Interface verification**: yes — `verify_class` compares the AS3
   `implements` list against the ABC `instance_info.interfaces` by set
   equality (order tracked as a note); `interface_mismatch` status + diff kind
   are emitted; 5 interface tests pass.
7. **Scoped runtime anchors cataloged**: **1289** from
   `stratum-main/generated/dumper/tamarin_structs.rs`.
8. **Module RVAs**: 5 (`module_rva`) plus 19 `slot_rva` and 17 `vtable_rva`
   that are also module-relative.
9. **Field offsets**: 524.
10. **PIN_REQUIRED / unusable**: 374 (zero-valued or explicitly unverified).
11. **Candidate AIR slot RVAs** (per source, pinned_reference):
    `AVMCORE_SLOT_RVA` 0x1218FE0, `PLAYERAVMCORE_SLOT_RVA` 0x1219040,
    `PLAYERTOPLEVEL_SLOT_RVA` 0x1218FF0, `HOST_SLOT_RVA` 0x1219038,
    `SCRIPTPLAYER_SLOT_RVA` 0x1219048, `CODECONTEXT_SLOT_RVA` 0x1219020.
12. **Independent PlayerAvmCore validation routes designed**: slot-RVA route
    (PLAYERAVMCORE_SLOT_RVA -> vtable validation), HOST_SLOT_RVA route
    (independent chain back to PlayerAvmCore), PLAYERTOPLEVEL route (AvmCore
    back-reference) — see `AIR_TAMARIN_DISCOVERY_DESIGN.md`.
13. **Process-epoch invalidation**: PID or start-time change
    (`bump_process`) zeroes module/match epochs and invalidates every cache.
14. **Match-epoch invalidation**: GameType pointer change (`bump_match`)
    invalidates the roster + local-player cache.
15. **Stale-Entity detection**: vtable/readability failure -> `Stale`;
    localPlayer no longer in roster -> `Stale`; game-relation mismatch ->
    rejected candidate.
16. **localPlayer vs entities validation**: `GameType.localPlayer` must appear
    exactly once among validated `GameType.entities` elements (Level 4
    relationship check).
17. **Vector layout status**: candidate only (`data +0x18`, `length +0x20`,
    `capacity +0x24`); `RosterLayoutUnverified` is reported rather than an
    empty roster when unvalidated.
18. **Stable references**: 0x5D8 `damage` = static_match/high; 0x490
    `prevGroundPlatform` = semantic_alias_candidate/medium (vs
    CurrentFloorPtr label); 0x4C0 `inputHandler` vs `VisualBase` =
    **semantic_conflict**; 0x3E8 `loadouts` vs `HeroType/Legend` =
    **semantic_conflict** — all four have designed experiments and none is
    resolved by assertion.
19. **posX/posY encoding**: raw u32 is not assumed float; the design records
    four interpretations (raw, i32, f32 bits, fixed-point) and promotes one
    only after movement correlation.
20. **First Phase 3B milestone**: attach read-only, fingerprint the executable
    + Adobe AIR module, and validate at least two independent AIR runtime
    anchors — without reading or claiming a Player/Entity.
21. **Actual process-access implementation in Phase 3A**: **none**. The safety
    scan reports 0 hits for `OpenProcess`, `ReadProcessMemory`,
    `VirtualQueryEx`, `EnumProcessModules`, `CreateToolhelp32Snapshot`,
    `WriteProcessMemory`, and every other prohibited API in production source.
22. **Ready to implement that narrow milestone**: yes — the fingerprint model,
    trust policy, anchor catalog, validation hierarchy, and state machine are
    deterministic and test-covered.

```
READY_FOR_PHASE_3B_LIVE_READ_IMPLEMENTATION
```
