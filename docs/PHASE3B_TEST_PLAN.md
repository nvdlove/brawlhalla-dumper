# Phase 3B Test Plan

**Status**: Phase 3A ships the pure fake-memory infrastructure
(`src/live_design/memory.rs` `FakeWorld`); Phase 3B adds the real backend
behind the same `MemoryReader` trait.

## 1. Fake-memory scenario matrix (implemented in Phase 3A)

| Scenario | Fixture | Asserted behavior |
|---|---|---|
| valid AIR module | `FakeWorld::build` | slot RVA readable; vtable into executable region |
| valid PlayerAvmCore candidate | `FakeWorld::build` | anchor pointer canonical |
| bad vtable | `break_entity_vtable` | `stale` |
| unreadable pointer | unmapped address | `unreadable` |
| GameType + two-Entity roster | `FakeWorld::build` | `confirmed_for_snapshot` |
| local player | `local_player_addr` | `GameType+0x5D0` points into roster |
| zero-player no-match | `set_roster_length(0)` | length 0; no active match |
| stale GameType transition | `bump_match` epoch test | cache invalidated |
| roster reallocation | `move_roster` | old element pointer stale; length updated |
| mismatched Game pointer | `point_entity_game_elsewhere` | `rejected` |
| bad damage NaN | `nan_damage` | `candidate` (medium) |
| pointer overflow | address arithmetic tests | `None`, no wrap |
| unknown build | fingerprint test | `anchors_trusted == false` |
| torn multi-object snapshot | `TornReader` | retry then `GiveUp`, never spins |

## 2. Design layers exercised

- typed address arithmetic: overflow + category separation
- validation scoring: per-status transitions
- state machine: canonical pipeline + invalidation events
- epoch invalidation: process/module/match bumps
- snapshot retry: bounded, single-epoch coherence

## 3. Phase 3B acceptance (future)

- `MemoryReader` implemented over real process reads with the same error
  taxonomy (`Unreadable` etc.).
- The narrow milestone runs against a live Brawlhalla process and validates at
  least two independent AIR anchors.
- No Player/Entity offsets are read or claimed before anchor validation.
- The same scenario matrix runs against the real backend; every fake scenario
  must map to a documented real-world equivalent.
