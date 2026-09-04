# Phase 3B Verdict

Answers to the Phase 3B acceptance questions, from the **real live run** against
the running Brawlhalla process (PID 17208).

| # | Question | Answer |
|---|----------|--------|
| 1 | Final Git commit | Phase 3B implementation `5b85b11` + evidence `b049820` + hardening `a6c2c61`; the clean re-run (Phase 3C Gate A) was executed from committed source `379ecfb` (`live_source_commit`), tree clean |
| 2 | Tests passing | 262 (208 unit + 54 schema validation) — recomputed after Phase 3C Gate A preflight fixes |
| 3 | Strict Clippy | Pass — `cargo clippy --all-targets -- -D warnings`, zero warnings |
| 4 | Executable name | `Brawlhalla.exe` |
| 5 | PID | 17208 |
| 6 | Architecture | x86_64 (process machine 0x0 native, native 0x8664 AMD64, 64-bit pointers) |
| 7 | Executable SHA-256 | `da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f` |
| 8 | Exe PE timestamp / SizeOfImage | `0x66D58989` / `192512` |
| 9 | AIR module path | `C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla\Adobe AIR\Versions\1.0\Adobe AIR.dll` |
| 10 | AIR base / size | `0x00007FFD3AF70000` / `20910080` (Toolhelp == PE SizeOfImage, cross-check match) |
| 11 | AIR SHA-256 | `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4` |
| 12 | AIR PE timestamp / SizeOfImage | `0x66D58B62` / `20910080` |
| 13 | Exact known AIR hash profile available? | **Yes** — the live hash equals the donor-pinned `AIR_DLL_HASH_PINNED_AGAINST` (2026-05-11) |
| 14 | Strict anchor mode result | `exit 0`, 5/5 samples, profile `exact_known_build` (no unknown-build refusal needed) |
| 15 | Historical-candidate probe result | `exit 0`, 5/5 samples, `historical_candidates_promoted=false`, profile `exact_known_build` |
| 16 | P (PLAYERAVMCORE_SLOT_RVA) | `0x0000059091B7C000` |
| 17 | P vtable plausible? | Yes — in-AIR, readable, entries 0–3 readable+executable in AIR |
| 18 | P vtable == historical PlayerAvmCore vtable RVA? | **Yes** — observed `0xE42880` == `PLAYERAVMCORE_VTABLE_RVA` |
| 19 | T (PLAYERTOPLEVEL_SLOT_RVA) | `0x000003B49FC1B220` |
| 20 | `T + 0x20 == P`? | **No** — `*[T+0x20] = 0x3B49FC3A030` ≠ P. Route A failed (documented) |
| 21 | H (HOST_SLOT_RVA) | `0x0000059091B77000` |
| 22 | `P + 0xAC0 == H`? | **Yes** — Route B passed, stable across all 5 samples |
| 23 | C (CODECONTEXT_SLOT_RVA) | `0x000003B49F9B8380` |
| 24 | `T + 0x120 == C`? | **Yes** — Route C passed, stable across all 5 samples |
| 25 | S (SCRIPTPLAYER_SLOT_RVA) | `0x000003B49F999030` (canonical/readable; vtable in-module but non-exec page; supporting only) |
| 26 | Independent routes passed | 2 (Route B, Route C) |
| 27 | Stable across all samples? | Yes (both passing routes stable across all 5 captured samples; zero read failures) |
| 28 | Target bytes read | fingerprint 4096 (of 1 MiB cap); each anchor validation 880 (of 4 MiB cap) |
| 29 | Player/Entity/GameType reads? | **None** — no game-object reads occurred |
| 30 | Mutation/stealth APIs? | **None** — safety scan clean; only the 11 approved query/read APIs |
| 31 | Anchor profile status | `exact_known_build` |
| 32 | Ready for next runtime-discovery phase? | **Yes** — see below |

## Phase 3B verdict

```text
READY_FOR_PHASE_3C_RUNTIME_DISCOVERY
```

## Basis

- Phase 3C Gate A preflight corrected PE `Machine` parsing (u16) and ARM64
  pointer width; the clean committed rerun (source `379ecfb`) now reports
  `process.pe_machine = 0x8664` and `air.pe_machine = 0x8664` (both AMD64).
- The running Adobe AIR build is **byte-identical** to the historical build the
  pinned RVAs were recorded against (exact SHA-256 match).
- **Two independent AIR runtime relationships were empirically validated against
  the running process** and stable across all repeated samples:
  - Route B: `P + 0xAC0 == H` (PlayerAvmCore → Host back-reference)
  - Route C: `T + 0x120 == C` (PlayerToplevel → CodeContext)
- Both PlayerAvmCore and PlayerToplevel vtables are plausible and match their
  historical vtables exactly.
- The read-only boundary was respected: no Player/Entity/GameType/roster/camera
  reads, no mutation/stealth APIs, budgets enforced, all outputs schema-validated.

## Honest limitations carried into Phase 3C

1. **Route A failed** — `T + 0x20` does not equal `P` on this build (the field
   holds a different PlayerAvmCore-family pointer). Route A must not be treated
   as a validated back-reference; its offset needs repinning.
2. **`ABC_ENV_OFFSET` (P + 0xAD8) reads null** — the active ABC environment
   pointer must be located during Phase 3C; it is not at the historical offset.
3. **ScriptPlayer vtable classification — superseded by Phase 3C §24.**
   Phase 3B scored "plausible = false" because the vtable table page is
   non-executable; that test was wrong for C++ vtable tables. Phase 3C
   reclassified ScriptPlayer: vtable table readable + in-module, 8/8 sampled
   entries point into executable AIR pages → **validated** (see
   `docs/PHASE3C_RUNTIME_METADATA_DISCOVERY.md`). ScriptPlayer remains a
   supporting root for discovery, not for class enumeration.
4. Results are for a single process instance / single live run
   (`not_yet_cross_restart_verified` applies to the runtime observations).

Phase 3C follow-up (see `docs/PHASE3C_VERDICT.md`): Route A repin found three
stable T→P candidates (0x718/0xE98/0xFB0) — ambiguous, not auto-selected;
P+0xAD8 still null; PoolObject validated via two routes; class walk
structurally refused on the namedTraits hashtable layout.

See `docs/PHASE3B_AIR_ANCHOR_VALIDATION.md` for per-check detail.
