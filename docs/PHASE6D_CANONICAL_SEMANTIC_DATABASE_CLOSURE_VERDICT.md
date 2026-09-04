# Phase 6D - Canonical Semantic Database Closure Verdict

## Verdict

**PASS - Phase 6D CLOSED.**

Phase 6D consolidates the normalized Phase 6B build model, Phase 6C confidence/provenance, and the sealed Phase 4R read-only semantic manifest into one canonical queryable source of truth. Phase 5 and Phases 6A/6B/6C remain frozen.

## Commands

Build the canonical database:

rawlhalla-dumper.exe database build --history <history.json> --confidence <confidence.json> --manifest <manifest.json> --out <semantic_db.json> --pretty

Query the database:

rawlhalla-dumper.exe database query --database <semantic_db.json> --term <text> --pretty

An optional --out path emits the query result as JSON.

## Canonical database contents

Current pinned-build database:

output/phase6d/semantic_db.json

Contains:

- classes: 815
- normalized fields: 10901
- confidence-backed core semantic types: 3
- proven read-only semantic symbols: 112
- epoch-local addresses included: alse
- read-only: 	rue

Core semantic identities:

- Entity -> _-C1c (CONFIRMED_CURRENT_BUILD)
- GameType -> _-76G (CONFIRMED_CURRENT_BUILD)
- CameraController -> _-W1X (CONFIRMED_CURRENT_BUILD)

## Semantic symbol consolidation

The 112 sealed read-only symbols from the Phase 4R manifest are retained as stable build-scoped semantic definitions while the manifest's epoch_evidence, process roots, and reusable live addresses are deliberately omitted.

Groups represented include:

- Local Player
- Combat
- Movement
- Action
- Recovery
- Hit
- Collision
- Power Propagation
- Timing
- Status
- Match
- Projection
- Input

Each canonical symbol retains its stable id, group, root identity, value type, read-only access mode, proof label, path/formula steps, and validation requirements.

## Build/source gates

Database build refuses:

- non-Phase-6B history input
- non-Phase-6C confidence input
- history/confidence build-identity mismatch
- semantic manifests that are not ead_only
- manifest AIR hashes that do not match the target build
- any manifest symbol that claims non-read-only access

## Query acceptance

### CameraController

- semantic types: 1
- result identifies the confidence-backed CameraController -> _-W1X mapping.

### power

- classes: 1
- fields: 301
- symbols: 51
- total results: 353

### input

- fields: 2
- symbols: 12
- total results: 14

Queries are case-insensitive and search class QName, field QName/name/type, semantic name/runtime QName, and symbol id/group/root.

## Schemas

- schemas/phase6d_semantic_database.schema.json
  SHA-256: $s1
- schemas/phase6d_database_query.schema.json
  SHA-256: $s2

Negative tests reject:

- databases claiming epoch-local addresses are included
- semantic symbols with non-read-only access
- empty query terms

## Quality gate

- Rust tests: 379 / 379 PASS
- schema/integration tests: 105 / 105 PASS
- combined: 484 / 484 PASS
- cargo clippy --all-targets -- -D warnings: PASS
- git diff --check: PASS

## Evidence hashes

- semantic_db.json: $db
- query_cameracontroller.json: $q1
- query_power.json: $q2
- query_input.json: $q3

## Read-only boundary

Phase 6D is offline canonicalization/querying over previously sealed read-only evidence. It performs no live process writes, injection, hooks, input automation, anti-cheat evasion, or enforcement bypass.

## Next

Phase 6E should build the PowerType knowledge base on top of the canonical DB: authenticated PowerType catalog records, PowerID/name lookup, cast/hit/timing/collision/source-target properties, deterministic query/export, and build-diff compatibility without expanding the runtime mutation surface.
