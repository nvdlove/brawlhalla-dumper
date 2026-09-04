# Phase 7B - Complete PowerType Propagation/Facing Catalog Closure Verdict

## Verdict

**PASS - Phase 7B CLOSED.**

Phase 7B joins the exhaustive Phase 7A PowerID/name catalog with the sealed exhaustive Phase 4N non-default propagation/facing scan to produce one complete stable property record for every authenticated PowerType in the pinned build.

## Coverage

- total PowerType records: 3709
- explicit Phase 4N non-default records: 520
- default records proven by absence from the exhaustive Phase 4N non-default set: 3189
- identity records: 3709
- epoch-local addresses published: alse

Phase 4N explicitly established that all 3709 / 3709 authenticated PowerTypes were revisited and that exactly 520 had at least one non-default field. Therefore absence from that sealed set is sufficient evidence for the seven Phase 4N fields to carry their default values in this pinned build.

## Complete fields

Every record now carries:

- UseCollisionAsTargetPos
- MirrorImpulseOffset
- ComboUseTargetAsSource
- ComboUseSameSourcePos
- ComboUseSameTargetPos
- MirrorOffsetCenter
- ForcePowerFacing

Each row has one of two explicit provenance labels:

- phase4n_exhaustive_nondefault_observation
- phase4n_exhaustive_default_by_absence

## Controls

- 97 / LanceDown: default-by-exhaustive-absence
- 1115 / OrbAirSideMiss: explicit non-default ComboUseSameSourcePos
- 2806 / LanceSmashNeutralComboGreekSpeedster: default-by-exhaustive-absence
- 2860 / BootsSmashSideWallCheckGreekSpeedster: explicit UseCollisionAsTargetPos
- 3197 / OrbSmashDownAstroGirl: explicit MirrorImpulseOffset
- 3248 / OrbSmashSideCombo2AstroGirl: default-by-exhaustive-absence

## Quality gate

- Rust tests: 383 / 383 PASS
- schema/integration tests: 119 / 119 PASS
- combined: 502 / 502 PASS
- Clippy all-targets -D warnings: PASS
- git diff --check: PASS (pre-existing line-ending warnings only)

## Evidence hashes

- complete catalog: $cat
- Phase 7B schema: $schema

## Safety boundary

Phase 7B is an offline read-only evidence join. It adds no runtime mutation, injection, gameplay automation, hooks, anti-cheat evasion, enforcement bypass, kernel write path, or firmware capability.

## Next

Phase 7C should expand the reverse into items, spawned objects, projectiles, and gadgets using the same sequence: static semantic recovery -> exact Traits identity -> authenticated live instance discovery -> stable address-free catalog -> confidence/provenance.