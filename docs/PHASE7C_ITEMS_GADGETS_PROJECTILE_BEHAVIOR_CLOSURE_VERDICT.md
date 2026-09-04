# Phase 7C — Items / Gadgets / Spawned Objects / Projectile Behavior Closure Verdict

Decision: **PHASE_7C_CLOSED**

## Scope
Read-only current-build/static semantic recovery for ItemType identity and behavior, spawned item objects, ItemSpawn geometry, Hazard semantics, MovingPlatform semantics, and ItemType-to-PowerType behavior relationships. No writes, injection, hooks, automation, anti-cheat evasion, or epoch-local pointer publication.

## Current-build evidence
- ItemType: 74 discovered, 74 validated, 74 identity+behavior records, 0 rejected.
- Weapons: 31; non-weapons: 43.
- Item -> Power behavior graph: 61 edges, 61/61 resolved to the exhaustive Phase 7A PowerType identity catalog.
- Training Room live spawned-item snapshot: 3 discovered, 2 stable decoded records, 1 stale/partial rejected.
- Live controls: ProxMine ItemID 3; WeaponCrate ItemID 1.
- Training Room ItemSpawn rectangles: 6 validated.
- Hazard live count on this Training Room map: 0; Hazard meanings are source/static-proven, not live-witnessed on this map.
- MovingPlatform was live-witnessed in the prior current-state scan; this Training Room map had 0.

## Item projectile / behavior semantics
Item object runtime class _ -545 (obfuscated QName without the space) carries position, velocity, lifecycle, owner, ItemType, collision, and held/thrown state. ItemType drives PowerType events including OnCollisionPower, OnTriggeredPower, OnExplodePower, and OnCaughtPower. PathType enum recovered: None, BoomerangHoming, Linear, Rocket, RocketHoming, Crawl.

Observed catalog totals: 47 ItemTypes with OnCollisionPower, 9 with OnTriggeredPower, 5 with OnExplodePower, 7 proximity-triggered, 9 stick-to-walls, 2 stick-to-players; two PathType=HomingBoomerang records.

## Lifecycle evidence
- state 0: resting / settled world item (live witnessed)
- state 1: thrown / moving transition (q3z)
- state 4: spawn-delay / pre-activation; transitions to 2 after delay
- state 7: removal/despawn transition (E5b)
- states 2/4/5/6/7/8 are explicitly non-pickup states in u1r; remaining numeric labels are intentionally not overnamed.

## Quality gate
- Rust unit tests: 383/383 PASS
- Schema/integration tests: 127/127 PASS
- Combined: 510/510 PASS
- Clippy all-targets -D warnings: PASS
- git diff --check: PASS (pre-existing line-ending warnings only)

## Tooling caveat
The optimized release binary completes the authenticated 74-record ItemType behavior scan. The unoptimized debug executable currently overflows the Windows thread stack when executing that live scan. Debug compilation, unit tests, schema tests, and Clippy remain clean. This is tracked as a developer-runtime stack-layout limitation and does not alter the accepted release artifact or read-only semantic evidence.

## Evidence SHA-256
- itemtype_behavior_catalog.json: 93f7ed9bb349c2d866e2e0f6df455c1e7d6e9d6f351d040858423f34c72cc4a0
- live_items_training.json: a0c6f81fea5e3c57885e319fe2ea2591389a36e5c7296381bcfa55b8ce033fba
- world_objects_training.json: b1f91373c681ae84520639be52d1766d2c361562af01775e4092e0482dfb7abf
- item_power_behavior_graph.json: b3e9bc93a4c5056393a958a8afd95aacf129fdc1e441427b51a8b016f6939f84

Phase 7C is frozen unless a critical correctness defect explicitly reopens it.