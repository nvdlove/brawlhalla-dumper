# Phase 6C - Semantic Confidence and Provenance Closure Verdict

## Verdict

**PASS - Phase 6C CLOSED.**

Phase 6C adds a fail-closed semantic confidence and provenance layer on top of the normalized Phase 6B history model without changing the frozen Phase 5 runtime or Phase 6A/6B contracts.

## Commands

Assess one normalized build:

rawlhalla-dumper.exe confidence assess --history <history.json> --out <confidence.json> --pretty

Compare confidence across two normalized builds:

rawlhalla-dumper.exe confidence compare --old <old.json> --new <new.json> --out <transition.json> --pretty

## Confidence states

- CONFIRMED - semantic survived a different gameplay ABC build unchanged and remained validated.
- CONFIRMED_CURRENT_BUILD - bridge is confirmed for the exact pinned build and runtime class is validated.
- STRUCTURALLY_MATCHED - runtime structure validates but build-level semantic confirmation is absent.
- PROVISIONAL - candidate exists but needs stronger validation/revalidation.
- UNRESOLVED - required semantic identity or runtime QName is missing.
- STALE - prior mapping must not be trusted after a build transition/removal.

## Current pinned-build assessment

Input:

output/phase6b/history/phase5.json

Result:

- semantic count: 3
- CameraController: CONFIRMED_CURRENT_BUILD
- Entity: CONFIRMED_CURRENT_BUILD
- GameType: CONFIRMED_CURRENT_BUILD

Each entry includes explicit evidence for semantic identity presence, runtime QName presence, bridge confirmation, runtime-class validation, exact-known-build status, and exclusion of epoch-local addresses.

## Same-build transition proof

Compared Phase 4R -> Phase 5 normalized history:

- gameplay ABC changed: alse
- all 3 semantics remain CONFIRMED_CURRENT_BUILD
- transition: stable_same_build
- stale flags: alse

This proves confidence is not degraded by process-epoch churn.

## Synthetic changed-build proof

Compared Phase 5 -> synthetic future build where gameplay ABC changed and CameraController was remapped.

Observed:

- CameraController: CONFIRMED_CURRENT_BUILD -> PROVISIONAL
- old CameraController mapping marked stale: 	rue
- transition: uild_changed_semantic_changed_revalidation_required
- unchanged Entity: promoted to CONFIRMED
- unchanged GameType: promoted to CONFIRMED
- transition for unchanged semantics: cross_build_confirmed_stable

This proves Phase 6C distinguishes stable cross-build identity from changed mappings that require revalidation.

## Schemas

- schemas/phase6c_semantic_confidence.schema.json
  SHA-256: $s1
- schemas/phase6c_confidence_transition.schema.json
  SHA-256: $s2

Negative tests reject unknown confidence labels and unknown transition reasons.

## Quality gate

- Rust tests: 378 / 378 PASS
- schema/integration tests: 100 / 100 PASS
- combined: 478 / 478 PASS
- cargo clippy --all-targets -- -D warnings: PASS
- git diff --check: PASS

## Evidence hashes

- phase5_confidence.json: $h1
- phase4r_to_phase5_confidence.json: $h2
- phase5_to_synthetic_future_confidence.json: $h3

## Read-only boundary

Phase 6C processes normalized artifact metadata only. It performs no game-memory writes, code injection, hooks, gameplay automation, anti-cheat evasion, or enforcement bypass.

## Next

Phase 6D should build the canonical semantic database by merging normalized class/field history, semantic mappings, confidence/provenance, and stable build identity into one queryable source of truth that downstream CLI, reports, and future GUI layers can consume.
