# Brawlhalla Dumper

A read-only Brawlhalla reverse-engineering toolkit for deterministic SWF/ABC analysis, Adobe AIR/Tamarin runtime discovery, validated gameplay-state extraction, and generation of a self-healing semantic Cheat Engine viewer.

> **Designed for offline/training/research use.**  
> This project does not implement process-memory writes, injection, hooks, packet manipulation, anti-cheat bypasses, ban evasion, ranked automation, or online cheat functionality.

---

## Current status

**Build 26796548** (gameplay ABC `8771a971…3e82`) is **live-validated**: offsets statically re-derived, then `ce-rebind` 9 / 9 and a 25-sample passive soak in Training Room with 0 failed checks. See [the build update notes](docs/OFFSET_UPDATE_8771A971.md).

- Adobe AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4` (unchanged)
- Gameplay classes: `860` · live gameplay pool `670`
- Entity layout: 38 semantics re-derived; three independent alignment chains agree on every field
- CE recipes cross-checked against the last live-validated build: 102 fields, 26 moved (all Entity), 74 unchanged
- Self-healing semantic manifest: **112 symbols**
- Hit-parameter semantics: **19 first-class symbols**
- Input semantics: **12 first-class symbols**
- Rust tests: **417 / 417 PASS**
- Schema/integration tests: **173 / 173 PASS**
- Generated Cheat Engine table: **read-only; no write/freeze/AutoAssembler path**

Every supported build is selected by exact gameplay ABC SHA-256; unknown builds fail closed.

| Build | Gameplay ABC | Status |
|---|---|---|
| 26796548 | `8771a971…` | live-validated: `ce-rebind` 9 / 9, 25-sample passive soak |
| 25942757 | `7d308423…` | live-validated: `ce-rebind` 9 / 9, 25-sample passive soak |
| scrambled | `ada232fb…` | live-validated |
| legacy | `ee6e68d4…` | live-validated: 100-sample passive soak |

---

## Why this project is different

Most game-memory tooling relies heavily on static offsets that can become stale after updates.

This project instead attempts to rediscover and validate runtime semantics from the current process:

```text
Brawlhalla.exe
    ↓
Adobe AIR fingerprint
    ↓
Tamarin runtime metadata
    ↓
Traits / class discovery
    ↓
live instance reacquisition
    ↓
validated gameplay semantics
    ↓
semantic manifest
    ↓
read-only Cheat Engine viewer
```

The runtime pipeline is fail-closed.

If the expected build identity, runtime relationships, object identities, or semantic invariants cannot be proven, the corresponding data is rejected instead of guessed.

---

## What it recovers

The current read-only runtime pipeline validates and exposes:

- runtime PoolObject / Traits / TraitsBindings / class metadata
- every gameplay runtime class (860 on the current build)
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
- current-cast hit parameters
- damage / impulse / stun / cooldown fields
- InputController state
- standard keyboard identity (build-scoped qname)
- raw keyboard down mask
- action-this-frame mask

The generated CE dashboard is a viewer over authenticated runtime semantics and does not mutate game memory.

---

## Requirements

- Windows 10/11 x64
- Rust stable toolchain
- A supported Brawlhalla / Adobe AIR build
- Brawlhalla running locally for live-runtime commands
- Cheat Engine only if you want to open the generated read-only `.ct` viewer

Static SWF/ABC analysis does not require the game to be running.

---

## Download

Grab `brawlhalla-dumper.exe` from [Releases](https://github.com/nvdlove/brawlhalla-dumper/releases). It is a single standalone executable: the JSON schemas and the AIR runtime anchor set are compiled in, so no repository checkout is needed.

Start Brawlhalla in Training Room, then **double-click `brawlhalla-dumper.exe`**. It runs the full live dump, writes everything to an `out\` folder next to the exe, and keeps the window open until you press Enter.

From a terminal the same dump is:

```powershell
.\brawlhalla-dumper.exe ce-rebind --out-dir out --pool-index 670 --max-scan-mib 1024 --pretty
```

The validated snapshot, semantic manifest, `OFFSETS.md` and the read-only `table.ct` land in `out\`. Any other subcommand works as documented below; the double-click default only applies when no arguments are given.

---

## Quick start

### Build

```powershell
cargo build --release --bin brawlhalla-dumper
```

Use the release binary for live commands; the debug build can overflow its initial Windows stack.

### Static SWF analysis

```powershell
cargo run --release --bin brawlhalla-dumper -- analyze-swf --input <game-or-test-swf> --out output/abc_dump.json
```

### Static AS3 analysis

```powershell
cargo run --release --bin brawlhalla-dumper -- analyze-as3 --input <decompiled-as3-directory> --out output/as3_dump.json
```

### Fingerprint the running game

```powershell
cargo run --release --bin brawlhalla-dumper -- live fingerprint --out output/live/runtime_fingerprint.json --modules-out output/live/modules.json
```

### Build a validated gameplay snapshot

The live pipeline is build-scoped and fail-closed.

Runtime roots and classes must first be authenticated for the current process epoch.

A complete current-epoch workflow is available through `ce-rebind`:

```powershell
cargo run --release --bin brawlhalla-dumper -- ce-rebind --out-dir output/ce/current --pool-index 670 --max-scan-mib 1024 --pretty
```

The gameplay pool index is build-specific: `670` for 26796548, `668` for 25942757, `646` for the older builds.

A successful run performs the full chain:

1. process / AIR fingerprint
2. runtime class walk
3. gameplay ABC extraction
4. ABC analysis
5. semantic bridge
6. live instance / root reacquisition
7. gameplay snapshot
8. CE semantic manifest generation
9. read-only CE table generation

---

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

Generated runtime output is intentionally ignored by Git and should not be committed to the public source repository.

---

## Safety / trust model

The live backend is deliberately read-only and fail-closed.

It uses process-query/read operations and runtime validation instead of blindly trusting stale pointers or hardcoded addresses.

Important runtime objects are authenticated through combinations of:

- exact pinned AIR fingerprint
- current native ScriptObject identity
- runtime Traits identity
- instance-size checks
- exact ownership / back-reference checks
- Tamarin Vector / Array identities
- smash-cookie validation
- bounded pointer and memory-range validation
- current-process epoch reacquisition
- semantic consistency checks across related objects

If the build or required runtime evidence does not match, the relevant semantic path is rejected rather than guessed.

---

## Self-healing runtime design

The generated CE viewer is backed by a semantic manifest rather than a simple list of raw addresses.

The self-healing workflow is designed to reacquire current runtime state after pointer or process changes:

```text
process restart / epoch change
        ↓
fingerprint current build
        ↓
rediscover runtime metadata
        ↓
rebuild semantic bridge
        ↓
reacquire live roots
        ↓
validate gameplay snapshot
        ↓
regenerate semantic manifest
        ↓
regenerate read-only CE table
```

This reduces reliance on long-lived stale pointers and makes runtime failures explicit.

---

## Updating after a game patch

Every patch re-scrambles the gameplay ABC: identifiers rotate and fields are reordered inside each typed pool, so raw offsets rot. `tools/rebind` regenerates them without the game running:

```powershell
cd tools/rebind
.\run_rebind.ps1
```

It extracts the gameplay ABC from `BrawlhallaAir.swf`, analyzes it, decompiles it with FFDec (Java 8+), line-aligns `Entity` against two previously mapped builds and emits `entity_layout_profile.json`. The profile is `static_only_pending_live_validation` until `ce-rebind` passes against the running game. The [26796548 update notes](docs/OFFSET_UPDATE_8771A971.md) walk through a full re-derivation, including a third chain that translates every CE recipe from the last live-validated build.

---

## Semantic coverage

The current manifest contains **112 first-class semantic symbols** across multiple gameplay groups, including:

- local player
- movement
- status
- match context
- action state
- recovery / move lock
- active Power
- timing
- collision
- world geometry
- source / target propagation
- hit parameters
- input state

### Hit parameters

The current build exports **19 first-class Hit semantics**, including:

- base damage
- variable impulse
- fixed impulse
- impulse offsets
- fire impulse
- fixed stun
- minimum impulse
- minimum time between hits
- on-hit cooldown
- cast impulse
- zero-damage behavior
- damage-everyone behavior
- optional post-hit multipliers

Optional AS3-authored `NaN` values are treated as unset rather than automatically invalid.

### Input state

The current build exports **12 first-class Input semantics**.

The input pipeline includes authenticated handling for:

- InputController
- active input device
- committed input masks
- cooked gameplay masks
- standard keyboard object
- raw keyboard wrapper
- gamepad wrapper
- keyboard down mask
- action-this-frame mask
- direction / action timing fields

Passive input-state validation is complete for the pinned build.

Physical keyboard-transition witnessing is treated separately from passive runtime validation.

---

## Current limitations

- Live validation is currently pinned to a known Adobe AIR build.
- World-space collision is modeled for collision target methods 1/3/5/6/8/9/10/13/14; others (e.g. 2, 12) are rejected as `unsupported_anchor_family`.
- Runtime semantics may require rediscovery after a game or AIR update.
- The `offline-training-esp` overlays carry layouts for the legacy and ada232 builds only.
- The project does not claim compatibility with every historical or future Brawlhalla build.
- Some runtime states require those gameplay conditions to be active before they can be witnessed.
- Physical keyboard-transition validation is separate from passive input-state validation.
- Generated runtime artifacts are intentionally excluded from the public repository.
- The project does not provide online/ranked cheat functionality.

---

## Explicitly not included

This repository does **not** implement:

- `WriteProcessMemory`-style game mutation
- DLL injection
- hooks
- debugger-based game mutation
- AutoAssembler cheats
- frozen values
- packet interception
- packet modification
- packet replay
- ranked/online cheating offsets
- botting or ranked automation
- anti-cheat bypasses
- detection bypasses
- HWID/IP ban evasion
- spoofing for ban evasion
- credential or account manipulation

---

## Build and test

```powershell
cargo test --offline --release --bin brawlhalla-dumper --test schema_validation
cargo clippy --release --all-targets
cargo build --release
```

Current result:

```text
Rust tests:               417 / 417 PASS
Schema/integration tests: 173 / 173 PASS
Combined:                 590 / 590 PASS
Release build:            PASS
Clippy:                   4 pre-existing lints in the dumper crate
                          (chunks_exact, question_mark);
                          f32-fallback / is_multiple_of in the GUI/ESP binaries
ce-rebind (25942757):     9 / 9 PASS
ce-rebind (26796548):     9 / 9 PASS
Passive soak (26796548):  25 / 25 PASS, 0 failed checks
Attack capture (26796548): active Power validated in 49 / 80 samples,
                          11 distinct PowerTypes, power_live_nonnull=true
```

142 of the schema/integration tests validate generated artifacts under `output/`, which are not published. On a fresh clone the Rust tests and the fixture-backed schema tests (31) pass; the rest need those artifacts produced by a local run first.

---

## Architecture

```text
src/
├── main.rs
├── cli.rs
├── ce_manifest.rs          semantic manifest + read-only CE generation
├── ce_rebind.rs            full current-epoch rebuild pipeline
├── offset_dump.rs
├── live/
│   ├── memory.rs           bounded read-only process-memory backend
│   ├── fingerprint.rs      process / AIR build identity
│   ├── anchor_validation.rs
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
    ├── abc/
    └── semantic_bridge.rs

tools/rebind/               patch-day ABC extraction, decompile and source alignment
```

The platform commands (`fingerprint`, `pe`, `classes`, `layouts`, `offsets`, `signatures`, `symbols`, `dump`, `compare`, `builds`, `snapshot`, `verify`, `doctor`) live in their own modules under `src/` and share one build-identity and output envelope (`src/core`).

---

## Phase documentation

Detailed architecture notes, validation evidence, design decisions, and closure verdicts live under `docs/`.

The repository documents the progression from:

- static SWF/ABC parsing
- deterministic AS3 analysis
- Adobe AIR/Tamarin runtime discovery
- runtime class catalog reconstruction
- class → Traits → live-instance bridging
- local Entity / GameType / CameraController recovery
- gameplay semantic reconstruction
- movement / status / action / recovery semantics
- active Power identity and timing
- collision and world geometry
- source / target propagation
- hit-parameter recovery
- input-state validation
- self-healing CE generation
- runtime epoch reacquisition
- durable semantic rediscovery
- semantic confidence / provenance
- PowerType knowledge recovery
- animation / action-state reconstruction
- broader offline gameplay corpus mapping

Each phase is documented separately so claims can be traced back to the evidence and validation rules used to establish them.

---

## Validation philosophy

The project tries to distinguish between:

- **observed**
- **validated**
- **inferred**
- **unknown**

Whenever possible, runtime data is only promoted into the semantic layer after structural and relationship checks succeed.

The project intentionally avoids turning uncertain offsets into authoritative claims.

---

## Intended use

This project is intended for:

- reverse-engineering education
- offline game research
- runtime structure analysis
- Adobe AIR / Tamarin research
- static SWF / ABC inspection
- semantic game-state observation
- offline training tooling
- reproducible runtime validation experiments

It is not intended for online competitive cheating.

---

## Repository policy

Generated output, local runtime captures, crash dumps, large binaries, and machine-specific evidence should remain outside the public repository.

Do not commit:

```text
target/
output/
evidence/
audit/
dist/
*.zip
*.log
.env
*.key
*.pem
```

---

## License

No license has been selected yet.

Until a license is added, the source code remains publicly viewable but should not be assumed to grant redistribution, modification, or reuse rights.

A license should be selected before treating the repository as generally reusable by third parties.
