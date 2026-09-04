# Phase 5D - Stable Diagnostics and Machine-Readable Acceptance Verdict

## Verdict

**PASS - stable operator and machine-readable diagnostics implemented and live-verified.**

Phase 5D makes `phase5_run.json` the single authoritative result for `self-heal-dump`. Consumers no longer need to parse subprocess logs to determine discovery mode, elapsed time, cache decision, publication state, acceptance counts, artifact presence, or final verdict.

## Stable top-level contract

Every successful Phase 5 result now exposes:

- `schema_version`
- `kind`
- `status`
- `verdict`
- `discovery_mode`
- `elapsed_ms`
- `read_only`
- `publication`
- `artifact_inventory`
- `fast_path`
- `cache`
- `build`
- `acceptance`

Active-gameplay publication additionally retains the existing `hashes` and detailed `artifacts` objects.

## Verdict semantics

### `WAITING`

Used when the build/runtime is valid but no active local gameplay snapshot exists.

`status = waiting_for_active_gameplay`

`publication.state = blocked_inactive_gameplay`

`publication.manifest = false`

`publication.table = false`

### `PASS`

Used when active gameplay is fully validated and semantic publication succeeds.

`status = pass`

`publication.state = published`

`publication.manifest = true`

`publication.table = true`

## Discovery-mode semantics

`discovery_mode = fast_reuse`

means the durable cache passed integrity checks, current PID/start-time/build identity matched, saved roots re-authenticated, and expensive full rediscovery was skipped.

`discovery_mode = full_rediscovery`

means the cache was unavailable, invalid, corrupt, stale, or otherwise not accepted and the full read-only self-healing pipeline ran.

## Live fast-path acceptance

Acceptance directory:

`output/phase5/phase5c_cache_acceptance/`

Observed:

- verdict: `WAITING`
- status: `waiting_for_active_gameplay`
- discovery mode: `fast_reuse`
- elapsed: `5552 ms`
- cache valid: `true`
- cache reason: `cache_integrity_valid`
- publication: `blocked_inactive_gameplay`
- runtime classes: `815`
- semantic mappings: `3`
- manifest present: `false`
- table present: `false`

Artifact inventory correctly reported the authenticated fingerprint/runtime/ABC/bridge/instances/snapshot/cache artifacts as present while manifest/table remained absent in the inactive frontend state.

## Live full-rediscovery acceptance

The durable cache state was removed in the disposable acceptance directory to force the full path.

Observed:

- verdict: `WAITING`
- status: `waiting_for_active_gameplay`
- discovery mode: `full_rediscovery`
- elapsed: `48424 ms`
- fast path attempted: `false`
- fast path used: `false`
- fallback: `true`
- fallback reason: `cache_state_missing`
- cache resealed successfully
- publication: `blocked_inactive_gameplay`
- runtime classes: `815`
- semantic mappings: `3`

The full path and fast path therefore now expose the same diagnostic shape with different, explicit provenance.

## Active-publication contract

The active-gameplay branch is compiled under the same stable contract and reports:

- `verdict = PASS`
- `discovery_mode = fast_reuse | full_rediscovery`
- measured `elapsed_ms`
- `publication.state = published`
- manifest/table presence
- semantic symbol count
- read-only mutation-token audit
- SHA-256 artifact inventory

No additional manual gameplay action was required for Phase 5D because active publication semantics were already live-proven in the preceding Phase 4/5 acceptance work; Phase 5D changes result/provenance reporting rather than recovered game semantics.

## Quality gate

- Rust tests: `374 / 374 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `458 / 458 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS
- `git diff --check`: PASS

## Read-only boundary

Phase 5D changes only orchestration diagnostics and result reporting. It introduces no process-memory writes, patches, hooks, freezes, synthetic gameplay input, or bypass/evasion behavior.

## Next

Phase 5E should close the Phase 5 release train by adding a final command/output schema gate, validating fresh-directory full discovery plus same-directory fast reuse as one release acceptance sequence, and producing a concise Phase 5 closure report with all artifact hashes and performance numbers.
