<div align="center">

# Brawlhalla Dumper

**A read-only, self-healing runtime dumper for Brawlhalla.**
Fingerprints the live game, rediscovers its Adobe AIR / Tamarin runtime, validates gameplay state and generates a read-only Cheat Engine viewer — and refuses anything it cannot prove.

[![Release](https://img.shields.io/github/v/release/nvdlove/brawlhalla-dumper?style=flat-square)](https://github.com/nvdlove/brawlhalla-dumper/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/nvdlove/brawlhalla-dumper/total?style=flat-square)](https://github.com/nvdlove/brawlhalla-dumper/releases)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-0078D6?style=flat-square)
![Build](https://img.shields.io/badge/Brawlhalla%20build-26796548-orange?style=flat-square)
[![Discord](https://img.shields.io/badge/Discord-join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.com/invite/loaders)

<img src="docs/images/dumper-live.png" alt="brawlhalla-dumper running a live dump next to Brawlhalla in Training Room" width="900">

</div>

> **Read-only. Offline / Training Room / research use.**
> No memory writes, injection, hooks, packet manipulation, anti-cheat bypasses, ban evasion, ranked automation or online cheat functionality.

---

## Quick start

1. Download **`brawlhalla-dumper.exe`** from [the latest release](https://github.com/nvdlove/brawlhalla-dumper/releases/latest). It is one standalone file — schemas and the AIR runtime anchor set are compiled in.
2. Start Brawlhalla and enter **Training Room**.
3. **Double-click the exe.** It runs the full live dump, writes everything to an `out\` folder next to itself and stays open until you press Enter.

Prefer a terminal? Same dump:

```powershell
.\brawlhalla-dumper.exe ce-rebind --out-dir out --pool-index 670 --max-scan-mib 1024 --pretty
```

### What you get in `out\`

| File | Contents |
|---|---|
| `table.ct` | Read-only Cheat Engine dashboard over 112 validated semantics (no write / freeze / AutoAssembler) |
| `OFFSETS.md` / `OFFSETS.txt` | Address-free, human-readable offset recipes for the running build |
| `snapshot.json` | Validated gameplay snapshot: roster, local player, movement, combat, status, input, camera |
| `manifest.json` | Build-scoped semantic manifest the CE table is generated from |
| `fingerprint.json`, `runtime_classes.json`, `gameplay.abc`, `abc_analysis.json`, `bridge.json`, `instances.json`, `rebind_run.json` | Every intermediate step, for auditing |

---

## Supported builds

Builds are selected by exact gameplay ABC SHA-256. Unknown builds **fail closed** — no guessing.

| Brawlhalla build | Gameplay ABC | Pool | Status |
|---|---|---|---|
| **26796548** (current) | `8771a971…` | 670 | live-validated — `ce-rebind` 9 / 9, 25-sample soak, attack capture (11 PowerTypes) |
| 25942757 | `7d308423…` | 668 | live-validated — `ce-rebind` 9 / 9, 25-sample soak |
| scrambled | `ada232fb…` | 646 | live-validated |
| legacy | `ee6e68d4…` | 646 | live-validated — 100-sample soak |

Adobe AIR `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4` (unchanged across all four). How the current build was re-derived and confirmed: [docs/OFFSET_UPDATE_8771A971.md](docs/OFFSET_UPDATE_8771A971.md).

---

## What it recovers

**112 first-class semantics** across 860 gameplay runtime classes:

| Area | Semantics |
|---|---|
| Roots | Entity / GameType / CameraController identity, roster, local controlled player |
| Movement | world + screen position, velocity, facing, grounded / airborne, air jumps, dodge state |
| Action | dashing, dash id, wall slide, fast fall, dodge lock, post-dash |
| Status | lives / deaths, stun state and timers, entity state, match settings, match and round clocks |
| Combat | held item / weapon, active Power id + name, cast index, source Power, frame timing |
| Hitboxes | cast collision geometry, world-space collision geometry, source / target propagation, attack facing |
| Hit parameters | 19 fields: base damage, variable / fixed / fire / cast impulse, impulse offsets, fixed stun, minimum impulse, hit cooldowns, zero-damage and damage-everyone flags, post-hit multipliers |
| Input | 12 fields: InputController, active device, committed and cooked masks, keyboard down / action-this-frame masks, raw keyboard and gamepad wrappers, direction / action timing |

---

## How it works

Most memory tooling trusts static offsets that rot every patch. This one rediscovers and proves runtime semantics from the live process on every run:

```text
Brawlhalla.exe → Adobe AIR fingerprint → Tamarin runtime metadata → Traits / class discovery
   → live instance reacquisition → validated gameplay semantics → semantic manifest → read-only CE table
```

Every object is authenticated before it is read: exact AIR fingerprint, native ScriptObject and Traits identity, instance sizes, ownership back-references, Tamarin Vector / Array identity and smash cookies, bounded memory ranges and cross-object consistency. If any proof fails, that semantic is rejected — never guessed. The generated CE table re-runs the same chain after a restart instead of trusting stale pointers.

### Updating after a game patch

Each patch re-scrambles the gameplay ABC: identifiers rotate and fields reorder inside each typed pool. `tools/rebind` re-derives the layout **without the game running**:

```powershell
cd tools/rebind
.\run_rebind.ps1
```

It extracts the ABC from `BrawlhallaAir.swf`, decompiles it with FFDec (Java 8+), line-aligns `Entity` against previously mapped builds and emits `entity_layout_profile.json`, which stays `static_only_pending_live_validation` until `ce-rebind` passes against the running game.

---

## Build from source

Requires Windows 10/11 x64 and stable Rust.

```powershell
cargo build --release --bin brawlhalla-dumper
```

Use the release binary for live commands (the debug build can overflow its initial Windows stack). Static analysis does not need the game running.

<details>
<summary><b>Command reference</b></summary>

```powershell
# full live chain (what double-click runs)
brawlhalla-dumper ce-rebind --out-dir out --pool-index 670 --max-scan-mib 1024 --pretty

# static analysis
brawlhalla-dumper analyze-swf --input <swf> --out output/abc_dump.json
brawlhalla-dumper analyze-as3 --input <decompiled-as3-dir> --out output/as3_dump.json

# fingerprint the running game
brawlhalla-dumper live fingerprint --out output/live/runtime_fingerprint.json --modules-out output/live/modules.json
```

`ce-rebind` runs nine steps: process / AIR fingerprint → runtime class walk → gameplay ABC extraction → ABC analysis → semantic bridge → live root reacquisition → gameplay snapshot → CE manifest → read-only CE table.

Platform commands — `fingerprint`, `pe`, `classes`, `layouts`, `offsets`, `signatures`, `symbols`, `dump`, `compare`, `builds`, `snapshot`, `verify`, `doctor` — share one build-identity and output envelope (`src/core`). Run any command with `--help`.

</details>

<details>
<summary><b>Tests</b></summary>

```powershell
cargo test --offline --release --bin brawlhalla-dumper --test schema_validation
```

| Check | Result |
|---|---|
| Rust tests | 422 / 422 |
| Schema / integration tests | 173 / 173 (local run) |
| `ce-rebind`, build 26796548 | 9 / 9, including from an empty folder with only the exe |
| Passive soak, build 26796548 | 25 / 25 samples, 0 failed checks |
| Attack capture, build 26796548 | active Power validated in 49 / 80 samples, 11 PowerTypes |

142 schema tests validate generated artifacts under `output/`, which is not published. On a fresh clone the Rust tests and the 31 fixture-backed schema tests pass; the rest need a local run first. Clippy reports 4 pre-existing lints in the dumper crate (`chunks_exact`, `question_mark`) and f32-fallback / `is_multiple_of` warnings in the GUI / ESP binaries.

</details>

<details>
<summary><b>Architecture</b></summary>

```text
src/
├── main.rs, cli.rs, launcher.rs     entry points (launcher = double-click default)
├── ce_manifest.rs                   semantic manifest + read-only CE generation
├── ce_rebind.rs                     full current-epoch rebuild pipeline
├── embedded_schemas.rs              JSON schemas compiled into the exe
├── live/
│   ├── memory.rs                    bounded read-only process-memory backend
│   ├── fingerprint.rs               process / AIR build identity
│   └── runtime/                     pool, mnht, traits, class catalog, instances,
│                                    entity_layout (per-build), *_fields decoders
└── static_analysis/                 swf/, abc/, semantic bridge
data/                                AIR / Tamarin runtime anchor subset (embedded)
tools/rebind/                        patch-day ABC extraction, decompile, alignment
docs/                                per-phase design notes, evidence rules, verdicts
```

</details>

---

## Limitations

- Live validation is pinned to known Adobe AIR / gameplay builds; a new patch needs a rebind (see above).
- The double-click default uses the current build's gameplay pool (670); on other builds it refuses rather than misreads.
- World-space collision is modeled for collision target methods 1 / 3 / 5 / 6 / 8 / 9 / 10 / 13 / 14; others (e.g. 2, 12) are rejected as `unsupported_anchor_family`.
- Some states can only be witnessed while they are happening in game (attacks, stuns, dodges).
- The `offline-training-esp` overlays carry layouts for the legacy and ada232 builds only.

## Not included — by design

Process-memory writes, DLL injection, hooks, debugger-based mutation, AutoAssembler scripts, frozen values, packet interception / modification / replay, ranked or online cheating offsets, botting or ranked automation, anti-cheat or detection bypasses, HWID / IP ban evasion, spoofing, credential or account manipulation.

---

## Documentation

Every phase — static SWF / ABC parsing, AIR / Tamarin discovery, class → Traits → instance bridging, gameplay, combat, hitbox, hit-parameter and input semantics, self-healing CE generation, confidence / provenance, PowerType and animation recovery — is written up under [`docs/`](docs/) so each claim traces back to its evidence and validation rules. Runtime data is only promoted after structural and relationship checks succeed; the project separates **observed**, **validated**, **inferred** and **unknown**.

## Community

Questions, builds and updates: **[Discord](https://discord.com/invite/loaders)**.

## License

No license has been selected yet. The source is publicly viewable, but no redistribution, modification or reuse rights should be assumed until one is added.
