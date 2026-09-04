# Phase 5C - Durable Cache Integrity Verdict

## Verdict

**PASS - versioned durable cache integrity implemented and live-verified.**

Phase 5C extends `self-heal-dump` with a versioned `cache_state.json` contract. Fast-path reuse is now permitted only when the durable cache state exists, has the expected schema/kind, and every cached source artifact matches its recorded SHA-256.

## Cache contract

Schema version: `1`

Kind: `phase5_runtime_cache`

Tracked source artifacts:

- `fingerprint.json`
- `runtime_classes.json`
- `gameplay.abc`
- `abc_analysis.json`
- `bridge.json`
- `instances.json`

The cache state also records the process epoch and build identity from the saved fingerprint.

## Fast-path decision rules

The system now records explicit reasons including:

- `cache_state_missing`
- `cache_schema_mismatch`
- `cache_kind_mismatch`
- `cache_artifact_missing:<name>`
- `cache_hash_mismatch:<name>`
- `cache_integrity_valid`

A missing, partial, malformed, or hash-mismatched cache is never reused. The command falls back to the full read-only discovery/rebind pipeline and reseals a fresh cache after successful discovery.

## Immutable cached fingerprint fix

During Phase 5C testing, live corruption recovery exposed that the Phase 5B fast path copied `current_fingerprint.json` over the cached `fingerprint.json`. Although the process/build identity was equivalent, the fresh capture timestamp changed the file hash and invalidated the cache on the next run.

Phase 5C removes that overwrite. The cached fingerprint remains immutable evidence. A fresh current fingerprint is still independently captured and compared for PID, start time, executable SHA-256, AIR SHA-256, and exact-known-build status before saved roots are reused.

Live verification confirmed `fingerprint.json` remains byte-for-byte unchanged during fast reuse.

## Live acceptance

Acceptance directory:

`output/phase5/phase5c_cache_acceptance/`

### Bootstrap

With no cache state:

- fast path used: `false`
- fallback: `true`
- reason: `cache_state_missing`
- full discovery: successful
- cache written: `true`
- status: `waiting_for_active_gameplay`

### Valid cache reuse

- fast path attempted: `true`
- fast path used: `true`
- fallback: `false`
- reason: `cache_integrity_valid`
- main-menu snapshot: `validated_roots_and_roster`
- publication remains correctly blocked while gameplay is inactive

### Deliberate corruption test

`bridge.json` in the disposable acceptance cache was modified after sealing.

Observed decision:

- fast reuse refused
- fallback reason: `cache_hash_mismatch:bridge`
- full read-only rediscovery executed
- fresh cache automatically resealed
- command exit code: `0`

The immediately following run reused the repaired cache successfully.

## Performance

Post-recovery valid-cache fast acceptance completed in approximately `6373 ms` in the measured debug build. Earlier Phase 5B measurements were approximately `4585 ms`; both avoid the expensive full heap rediscovery.

## Current cache-state artifact

`output/phase5/phase5c_cache_acceptance/cache_state.json`

SHA-256:

`158202ad12d8ce1d0541ba62b6ffbf51d8c31c320bbff445584365f8e555a99a`

## Deterministic tests

Added tests cover:

- exact cache hashes accepted;
- deliberate cached bridge corruption rejected with `cache_hash_mismatch:bridge`;
- missing cache state rejected with `cache_state_missing`;
- existing Phase 5B PID/start-time/EXE/AIR/profile drift rejection remains intact.

## Quality gate

- Rust tests: `374 / 374 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `458 / 458 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS
- `git diff --check`: PASS

## Read-only boundary

Phase 5C does not add process-memory writes, patches, hooks, freezes, synthetic gameplay input, or bypass/evasion behavior. Cache recovery only chooses between authenticated read-only reuse and the existing full read-only rediscovery pipeline.

## Next

Phase 5D should improve operator-facing diagnostics and machine-readable acceptance: add a compact top-level summary of discovery mode, elapsed timing, cache decision, publication state, and artifact inventory so external tooling can consume one stable result without parsing subprocess logs.
