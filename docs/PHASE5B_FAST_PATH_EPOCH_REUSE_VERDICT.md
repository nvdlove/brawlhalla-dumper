# Phase 5B - Fast-Path Epoch Reuse Verdict

## Verdict

**PASS - unchanged-epoch fast path implemented and live-verified.**

Phase 5B adds a fast path to `self-heal-dump` that reuses the already-proven current-epoch runtime catalog, semantic bridge, and saved roots only after independently authenticating the current process/build identity.

## Fast-path acceptance contract

Reuse is allowed only when all of the following match the saved fingerprint:

- process PID;
- process start time;
- Brawlhalla executable SHA-256;
- Adobe AIR.dll SHA-256;
- `anchor_profile_status = exact_known_build`.

The reused roots are then passed through the existing `probe-gameplay-snapshot --skip-vtable-refresh` path, which independently rejects saved roots whose process epoch or AIR identity differs from the current fingerprint and re-authenticates GameType, CameraController, Entity VTable binding, camera/GameType linkage, roster state, and local gameplay state.

Any failed fast-path prerequisite falls back to the full Phase 4D self-healing `ce-rebind` discovery pipeline.

## Main-menu live acceptance

Same output/cache directory:

`output/phase5/main_menu_acceptance_v2/`

Observed:

- `fast_path.attempted = true`
- `fast_path.used = true`
- `fast_path.fallback = false`
- build profile: exact known build
- runtime classes retained: `815`
- semantic root mappings retained: `3`
- snapshot: `validated_roots_and_roster`
- gameplay inactive: correctly reported as `waiting_for_active_gameplay`
- publication remains blocked while inactive
- command exit code: `0`

## Runtime benchmark

Direct compiled-binary timings on the unchanged live epoch:

- current fingerprint: approximately `2114 ms`
- saved-root snapshot/re-authentication: approximately `2215 ms`
- component total: approximately `4329 ms`
- full `self-heal-dump` fast-path acceptance: `4585 ms`

The prior initial main-menu full discovery pass took approximately `96 s`, so unchanged-epoch acceptance is about **21x faster** while retaining the fail-closed epoch/build checks.

## Deterministic drift tests

Phase 5B adds tests proving fast-path rejection when any of the following changes:

- PID;
- process start time;
- executable SHA-256;
- AIR SHA-256;
- known-build profile status.

## Quality gate

- Rust tests: `372 / 372 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `456 / 456 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS
- `git diff --check`: PASS

## Read-only boundary

Phase 5B introduces no process-memory writes, hooks, patches, freezes, synthetic game input, or bypass/evasion behavior. It only reduces redundant read-only rediscovery when the previously proven process epoch remains authenticated.

## Next

Phase 5C should make the cache itself explicit and durable: version the cache contract, record the exact source artifact hashes used by the fast path, detect partial/corrupt cache state, and expose a concise machine-readable reason whenever the system chooses fast-path reuse versus full rediscovery.
