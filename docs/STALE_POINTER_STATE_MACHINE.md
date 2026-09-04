# Stale-Pointer State Machine

**Module**: `src/live_design/state.rs`, `src/live_design/epoch.rs`,
`src/live_design/snapshot.rs`
**Status**: implemented in Phase 3A (pure)

## 1. States

```
NoProcess, ProcessFound, ModulesFingerprinting, ModulesReady,
RuntimeAnchorCandidate, RuntimeValidated, NoActiveMatch, GameCandidate,
GameValidated, RosterCandidate, RosterValidated, LocalPlayerValidated,
Stale, ReadError, BuildMismatch
```

## 2. Canonical transitions

```mermaid
stateDiagram-v2
    [*] --> NoProcess
    NoProcess --> ProcessFound: ProcessSpawned
    ProcessFound --> ModulesFingerprinting: ModulesDiscovered
    ModulesFingerprinting --> RuntimeAnchorCandidate: AnchorCandidate
    RuntimeAnchorCandidate --> RuntimeValidated: AnchorValidated
    RuntimeAnchorCandidate --> ModulesFingerprinting: AnchorInvalidated
    RuntimeValidated --> ModulesFingerprinting: ModuleFingerprintChanged
    RuntimeValidated --> GameCandidate: GameTypeChanged
    GameCandidate --> GameValidated: GameValidated
    GameValidated --> GameCandidate: GameTypeChanged
    GameValidated --> RosterCandidate: RosterCandidateFound
    RosterCandidate --> RosterValidated: RosterValidated
    RosterValidated --> LocalPlayerValidated: LocalPlayerValidated
    GameValidated --> NoActiveMatch: RosterEmpty
    RosterValidated --> NoActiveMatch: RosterEmpty
    LocalPlayerValidated --> NoActiveMatch: RosterEmpty
    NoActiveMatch --> RosterCandidate: RosterRecovered
    LocalPlayerValidated --> Stale: StaleDetected
    RosterValidated --> ReadError: ReadFailure
    GameValidated --> BuildMismatch: BuildMismatchDetected
    Stale --> [*]
```

Events without a process are ignored; `ProcessDied` from any state returns to
`NoProcess` and invalidates everything.

## 3. Epochs

`RuntimeEpoch { process_epoch, module_epoch, match_epoch, snapshot_sequence }`

| Change | Action |
|---|---|
| PID / start-time change | `bump_process` — zeroes module + match, invalidates all caches |
| AIR base/hash change | `bump_module` — invalidates every RVA-derived address |
| GameType pointer change | `bump_match` — invalidates roster + local-player cache |
| new snapshot | `next_snapshot` — sequence increments |

A cached pointer is valid only when its tagged epoch `matches` the current
one. **Absolute addresses are never persisted across process restarts**; only
fingerprints, reference profiles, and discovery evidence survive.

## 4. Snapshot consistency (bounded retry)

```
read root identity
read dependent graph
read root identity again
if identity changed -> discard snapshot and retry (max 3, default)
```

`root_identity_stable` re-reads the root span; `decide_snapshot` returns
`Accept | Retry{retries_left} | GiveUp`. A snapshot is only coherent when its
epoch matches the current epoch. The retry loop never spins indefinitely.

## 5. Invalidation examples

- `GameType.entities` length becomes 0 -> `NoActiveMatch` (unless a transient
  read failure was already recorded).
- localPlayer no longer belongs to the roster -> `Stale`.
- vtable/readability failure -> `Stale`.
- an entity whose `Game` pointer differs from the roster GameType -> that
  entity candidate is rejected (validation, not a state change).
