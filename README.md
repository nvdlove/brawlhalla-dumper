# Brawlhalla Dumper

Read-only Brawlhalla static/runtime dumper for the pinned current Adobe AIR build.

The project combines deterministic SWF/ABC parsing, Tamarin runtime metadata discovery, live gameplay-state validation, and generation of a self-healing **read-only** Cheat Engine dashboard/semantic manifest.

> **Scope:** offline/training/research use. The project intentionally does not provide process-memory writes, injection, hooks, packet manipulation, anti-cheat bypasses, ban evasion, ranked automation, or online cheat support.

## Current status

The current pinned build is fully validated for the modeled offline gameplay snapshot.

- Adobe AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Runtime gameplay classes: `815 / 815`
- Self-healing semantic manifest: **112 symbols**
- Hit-parameter semantics: **19 first-class symbols**
- Input semantics: **12 first-class symbols**
- Final `ce-rebind`: **9 / 9 PASS**
- Rust tests: **369 / 369 PASS**
- Schema/integration tests: **84 / 84 PASS**
- Combined tests: **453 / 453 PASS**
- Passive live soak: **100 / 100 samples, 0 failed checks**
- Generated Cheat Engine table: **read-only; no write/freeze/AutoAssembler path**

## What it recovers

The current read-only runtime pipeline validates and exposes:

- runtime PoolObject / Traits / TraitsBindings / class metadata
- all 815 gameplay runtime classes
- Entity / GameType / CameraController identity and live roots
- local player and roster membership
- world/screen position and velocity
- facing, grounded/airborne state, jumps and dodge state
- lives/deaths, stun/state, match settings and timer context
- held item / weapon identity
- active Power identity, name, cast index and source Power
- active-power timing
- collision geometry and world-space collision geometry
- source/target propagation and facing semantics
- current-cast hit parameters, damage/impulse/stun/cooldown fields
- InputController state
- standard keyboard `_ -t3B` identity, raw down mask (`E50`) and action mask (`Q4u`)

The generated CE dashboard is a viewer over authenticated runtime semantics; it does not mutate game memory.

## Quick start

### Build

```powershell
cargo build
```

### Static analysis

```powershell
cargo run -- analyze-swf --input <game-or-test-swf> --out output/abc_dump.json
```

```powershell
cargo run -- analyze-as3 --input <decompiled-as3-directory> --out output/as3_dump.json
```

### Fingerprint the running game

```powershell
cargo run -- live fingerprint --out output/live/runtime_fingerprint.json --modules-out output/live/modules.json
```

### Build a validated gameplay snapshot

The live pipeline is build-scoped and fail-closed. Runtime roots/classes must first be authenticated for the current process epoch.

A complete current-epoch workflow is available through `ce-rebind`:

```powershell
cargo run -- ce-rebind --out-dir output/ce/current --pool-index 646 --max-scan-mib 1024 --pretty
```

A successful run performs the full chain:

1. process/AIR fingerprint
2. runtime class walk
3. gameplay ABC extraction
4. ABC analysis
5. semantic bridge
6. live instance/root reacquisition
7. gameplay snapshot
8. CE semantic manifest generation
9. read-only CE table generation

## Generated files

A successful `ce-rebind` directory contains artifacts such as:

```text
fingerprint.json
runtime_classes.json
gameplay.abc
abc_analysis.json
bridge.json
instances.json
snapshot.json
manifest.json
table.ct
rebind_run.json
```

Generated output is intentionally ignored by Git and should not be committed to the public source repository.

## Safety / trust model

The live backend is deliberately read-only and fail-closed.

It uses process-query/read operations and runtime validation rather than hard-trusting stale pointers. Important runtime objects are authenticated through combinations of:

- exact pinned AIR fingerprint
- current native ScriptObject identity
- runtime Traits identity
- instance-size checks
- exact ownership/back-reference checks
- Tamarin vector/Array identities
- smash-cookie validation
- bounded pointer/range validation
- current-process epoch reacquisition

If the build or required runtime evidence does not match, the relevant semantic path is rejected instead of guessed.

## Explicitly not included

This repository does **not** implement:

- `WriteProcessMemory`-style game mutation
- DLL injection or hooks
- AutoAssembler cheats
- packet interception/modification
- online/ranked offsets intended for cheating
- botting or ranked automation
- anti-cheat bypasses
- HWID/IP ban evasion or spoofing

## Build and test

```powershell
cargo fmt --all -- --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build
```

Current validated result: **453 / 453 tests passing**.

## Architecture

```text
src/
├── main.rs
├── cli.rs
├── ce_manifest.rs          semantic-manifest + read-only CE generation
├── ce_rebind.rs            full current-epoch rebuild pipeline
├── live/
│   ├── memory.rs           bounded read-only process memory backend
│   ├── fingerprint.rs      process / AIR build identity
│   └── runtime/
│       ├── pool.rs
│       ├── mnht.rs
│       ├── traits.rs
│       ├── class_catalog.rs
│       ├── instances.rs
│       ├── gameplay_snapshot.rs
│       ├── gameplay_fields.rs
│       ├── combat_fields.rs
│       ├── state_fields.rs
│       ├── status_fields.rs
│       ├── action_fields.rs
│       ├── recovery_fields.rs
│       └── input_fields.rs
└── static_analysis/
    ├── swf/
    └── abc/
```

## Phase documentation

Detailed evidence and design notes live under `docs/`.

The latest runtime milestones cover the Phase 3 runtime bridge and Phase 4 gameplay semantics, including movement, status, action/recovery, active Power timing, collision geometry, world geometry, propagation, hit parameters, and input-state validation.

## License

No license has been selected yet. Add a license before treating the repository as generally reusable by third parties.
