# Phase 5A - Self-Healing Runtime Dumper Foundation Verdict

## Verdict

**PASS - foundation implemented and main-menu behavior live-verified.**

Phase 5A introduces the top-level `self-heal-dump` command. It reuses the proven read-only Phase 4D rebind pipeline and adds a fail-closed acceptance layer for build identity, runtime discovery, semantic publication, artifact hashing, and CE read-only auditing.

## New command

`brawlhalla-dumper self-heal-dump --out-dir <DIR>`

Current options:

- `--pool-index` (default `646`)
- `--max-scan-mib` (default `1024`)
- `--pretty`

## State behavior

### Active gameplay

The command performs the full discovery/rebind pipeline and requires an exact recognized build, loaded-PE validation, current runtime classes, semantic bridge, validated gameplay snapshot, semantic manifest, generated read-only CE table, zero forbidden mutation tokens, and a SHA-256 inventory.

### Frontend / main menu

A valid recognized build with no active local gameplay object is not an error. The command returns:

`status = waiting_for_active_gameplay`

and preserves the authenticated discovery bundle while refusing to publish live semantic manifest/table data from an inactive snapshot.

## Main-menu live acceptance

Artifact directory:

`output/phase5/main_menu_acceptance_v2/`

Observed:

- process/build identity: exact known build
- build drift detected: `false`
- runtime gameplay classes: `815`
- semantic root mappings: `3`
- snapshot status: `validated_roots_and_roster`
- Phase 3E status: `not_active`
- manifest generated: `false`
- table generated: `false`
- command exit code: `0`
- Phase 5 status: `waiting_for_active_gameplay`

## Build-drift gate

Phase 5 requires `anchor_profile_status = exact_known_build`. Unknown/drifted builds are rejected before stale semantic publication. Loaded PE validation also requires machine, MZ/PE headers, image size, and timestamp cross-checks to pass.

## Read-only publication gate

For a full active-gameplay publication, the generated CE table is rejected if any mutation token is present (`writeInteger`, `writeQword`, `writeDouble`, `writeFloat`, `writeBytes`, `writeString`, `writeProcessMemory`, `autoAssemble`, or `<CheatEntry>`).

## Quality gate

- Rust tests: `370 / 370 PASS`
- schema/integration tests: `84 / 84 PASS`
- combined: `454 / 454 PASS`
- `cargo clippy --all-targets -- -D warnings`: PASS
- `git diff --check`: PASS

## Next

Phase 5B should reduce expensive rediscovery for unchanged process epochs while preserving the same fail-closed guarantees. The fast path should validate PID/start-time/AIR/build identity and saved roots before reuse, falling back automatically to the full self-healing scan whenever any epoch or semantic check fails.
