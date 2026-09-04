# Phase 3 Risk Register

Each risk: likelihood (L/M/H), impact (L/M/H), detection, mitigation, fallback.

| # | Risk | L | I | Detection | Mitigation | Fallback |
|---|---|---|---|---|---|---|
| 1 | Historical AIR RVAs wrong on an unknown build | H | H | AIR module hash not in profile DB | fingerprint gate; `strict_allows()` only for exact builds | refuse anchors (exit 20) |
| 2 | Duplicate/unscoped old constant names | H | H | catalog lists 51 duplicate groups | fully-qualified symbols only | per-structure re-derivation |
| 3 | ASLR moves module bases | H | M | module base read fresh each attach | derive addresses from live module base, never store absolute addresses | re-enumerate modules |
| 4 | Process restarts | M | H | PID + start time change | epoch = PID + start time; `verify_epoch` on every sample; exit 19 | full re-attach |
| 5 | AIR module updates | M | H | AIR sha256 changed | new profile or unknown-build handling | exit 20 strict / probe mode |
| 6 | Match transitions (lobby -> game -> lobby) | H | M | roster length 0, GameType changes | `NoActiveMatch` state; `bump_match` | wait for next match |
| 7 | Roster vector reallocation | M | M | data pointer/length changes between snapshots | re-read root identity; epoch-tagged cache | re-validate vector layout |
| 8 | Stale Entity pointers | H | M | vtable/readability failure; localPlayer orphaned | state machine -> `Stale`; bounded retry | re-discover roster |
| 9 | Torn multi-object snapshots | M | M | root identity differs before/after | `root_identity_stable` + max-3 retry | discard snapshot |
| 10 | Tamarin GC movement / object lifetime | M | M | object vanishes between reads | snapshot epoch; retry; validation | mark stale |
| 11 | Unknown Vector internals | H | H | length > capacity or unreadable data | candidate layout + validation, `RosterLayoutUnverified` | no roster claim |
| 12 | Conflicting stable labels (0x4C0, 0x3E8) | M | M | static vs user label disagree | keep `semantic_conflict`; experiment design | no conclusion |
| 13 | Position encoding uncertainty | H | M | raw u32 not float-like | record 4 interpretations; movement correlation | no promotion |
| 14 | cameraSettings duplicate-name ambiguity | M | M | two offsets with one name | evidence-based selection (type/vtable/backref) | leave unresolved |
| 15 | PIN_REQUIRED Tamarin fields | H | H | value 0x0 with pin-required wording | never treat as valid; 374 blocked in catalog | narrower milestone |
| 16 | Heap-scan false positives | M | M | object passes fields but wrong class | multi-level validation + game relation | strategy D is fallback only |
| 17 | **Historical back-reference offsets drift** | M | H | relationship equality fails | independent routes; never rely on one field | Phase 3C repin pass |
| 18 | **ABC environment moved on this build** | M | M | `P + 0xAD8` reads null | record as supporting failure; locate in 3C | no ABC walk in 3B |
| 19 | **Vtable page reported non-executable** | L | L | `VirtualQueryEx` protection classification | distinguish vtable table page (readable) from entry targets (executable) | keep object supporting-only |

Cross-cutting: **no live read is ever trusted from a single source**; every
fact carries per-check evidence (see `RUNTIME_VALIDATION_RULES.md`).

## Phase 3B live-run notes (2026-08-07, PID 17208)

- Risk 1 did **not** materialize: the running AIR hash exactly matches the
  pinned profile → `exact_known_build`; strict mode proceeded.
- Risk 17 **materialized for route A**: `T + 0x20` ≠ `P` on the live build
  (all mechanical checks passed; equality failed). Routes B (`P+0xAC0 == H`)
  and C (`T+0x120 == C`) passed stably → the milestone still succeeded on two
  independent routes.
- Risk 18 **materialized**: `P + 0xAD8` (ABC_ENV) is null. Recorded honestly;
  repin required before any ABC-environment walk in Phase 3C.
- Risk 19 observed on ScriptPlayer's vtable page (in-module, non-executable);
  ScriptPlayer remains supporting-only.
- The exact-known-hash gate made historical RVAs trustworthy for this run,
  which is why the two validated relationships count as strong evidence
  (`exact_known_build`, not merely `compatible_candidate`).

## Phase 3C notes (2026-08-07, same epoch PID 17208)

- Risk 19 **reclassified (corrected)**: requiring the vtable table page itself
  to be executable was the wrong test. Phase 3C validated ScriptPlayer's
  vtable table as readable + in-module with 8/8 sampled entries pointing into
  executable AIR pages.
- Risk 17 remains **ambiguous** after repin: three stable T→P candidates
  (0x718, 0xE98, 0xFB0); no offset selected without further relationship
  evidence.
- Risk 18 persists: P+0xAD8 (AbcEnv) is null; no scoped abcenv anchors exist.
- **New blocker (Risk 20)**: the namedTraits hashtable layout behind
  `PoolObject + 0x188` does not validate on this build (size/entries read
  garbage), so the class registry is unreachable and the Phase 3C class walk
  refused structurally. This is the primary gate for Phase 3D.
- The phase remains read-only; safety scan zero-hit across all 12 forbidden
  APIs.

---

## Phase 3C.1 update

**Risk 20 (namedTraits layout) refined**: the generic HeapHashtable
interpretation is revoked. The dedicated MultinameTraitsHashtable probe
tested 16 candidate layouts against the live header (AIR `714be535…`) and
all were rejected by the mandatory invariants; cross-registry corroboration
failed (namedTraits in a different heap region than +0x108/+0x110). The
layout remains the primary Phase 3D gate. New risk: the observed header's
`+0x00` word is a canonical pointer inside the AIR module, which is more
consistent with an object/vtable-prefixed structure than the historical
MultinameHashtable prefix — the field at `Q+0x188` itself may need repinning
in a later pass. The phase remains read-only; safety scan zero-hit.