# Phase 3 Live-Read Architecture (Design + Phase 3B Realization)

**Phase**: 3A design (`src/live_design/`) — **3B implemented** (`src/live/`)
**Scope**: `D:\projects\bh\brawlhalla-dumper\src\live_design\` (pure model) and
`src\live\` (Windows read-only backend)
**Status**: Level 0 (fingerprint) and Level 1 (AIR anchors) are **implemented
and live-validated**; Level 2+ (runtime discovery of Player/Entity/GameType)
remain design.

This document describes the architecture of a **read-only** Windows live-memory
system. Phase 3A shipped the pure design layer plus a deterministic `FakeMemory`
backend. Phase 3B implements the same interfaces against the OS and validates
the AIR runtime anchors against a running Brawlhalla process (see
`PHASE3B_WINDOWS_BACKEND.md`, `PHASE3B_FINGERPRINT_RESULTS.md`,
`PHASE3B_AIR_ANCHOR_VALIDATION.md`).

## 1. Non-negotiable runtime boundary

Allowed access rights (as implemented): `PROCESS_QUERY_LIMITED_INFORMATION`,
`PROCESS_VM_READ` (anchor-validation mode). `PROCESS_QUERY_INFORMATION` may be
added only when genuinely required.

Allowed operations (all implemented): process enumeration, `OpenProcess`,
`ReadProcessMemory`, `VirtualQueryEx`, module enumeration, PE/version
inspection, `GetProcessTimes`, `IsWow64Process2`, `CloseHandle`.

Prohibited in this project (zero implementation hits): `WriteProcessMemory`,
`VirtualAllocEx`, `VirtualFreeEx`, `CreateRemoteThread`, `NtCreateThreadEx`,
`SetWindowsHookEx`, `DebugActiveProcess`, `QueueUserAPC`, `SuspendThread`,
`SetThreadContext`, `DuplicateHandle`, DLL injection, manual mapping, inline
hooks, debugger attachment, kernel drivers, handle hijacking, process
masquerading, anti-debugging, anti-cheat bypass, detection evasion, packet
interception / injection, `SendInput`, controller automation, network clients,
licensing clients, HWID manipulation.

## 2. Layered pipeline

```mermaid
flowchart LR
    subgraph L0["Level 0 — fingerprint"]
        P[process enumeration] --> F[runtime_fingerprint.json]
        F -->|exe + AIR hashes| S[anchor_profile_status]
    end
    subgraph L1["Level 1 — anchors"]
        S --> A[scoped anchor catalog<br/>runtime_anchor_catalog.json]
        A --> V[validate-air-anchors]
        V -->|RVA bounds / readability / canonicality / cross-check| AV[(RuntimeValidated)]
    end
    subgraph L2["Level 2 — runtime discovery"]
        AV --> R[Strategy A: QName/Traits walker]
        AV --> G[Strategy B: Entity -&gt; Game]
        AV --> H[Strategy C: historical roots]
        AV --> SC[Strategy D: bounded scan — fallback]
        R & G & H & SC --> GT[GameType candidate]
    end
    subgraph L3["Level 3 — game objects"]
        GT -->|entities @ 0x550| RS[roster Vector]
        GT -->|localPlayer @ 0x5D0| LP[local player]
        GT -->|cameraSettings by evidence| CAM[CameraController]
        RS --> EV[EntityValidator] --> LP
    end
    subgraph L4["Level 4 — snapshot"]
        EV --> SN[readonly_snapshot.json]
        SN -->|root identity re-read| ST[Stale / Torn / Accept]
    end
```

**Phase 3B status**: Levels 0–1 complete. `live fingerprint` and
`live validate-air-anchors` run against the real process; two independent AIR
relationship routes (B: `P+0xAC0 == H`, C: `T+0x120 == C`) were validated
stably on an `exact_known_build`. Level 2 starts in Phase 3C.

Every arrow that touches target memory passes through the `LiveMemory` trait
(`src/live/memory.rs`), the only place OS read APIs live.

## 3. Static anchors used by the design

| Anchor | Value | Source |
|---|---|---|
| `Entity.damage` | 0x5D8 | static AS3 / ABC / user stable ref |
| `Entity.Game` | 0x518 | static AS3 / ABC |
| `Entity.playerID` | 0x170 | static AS3 / ABC |
| `Entity.entityID` | 0x25C | static AS3 / ABC |
| `Entity.teamIndex` | 0x1B0 | static AS3 / ABC |
| `Entity.posX` / `posY` | 0x23C / 0x238 (uint) | static AS3 / ABC |
| `GameType.entities` | 0x550 | static AS3 / ABC |
| `GameType.localPlayer` | 0x5D0 | static AS3 / ABC |
| `CameraController.Game` | 0x80 | static AS3 |
| `CameraController.cameraBounds` | 0x68 | static AS3 |
| `CameraController.cameraZoom` | 0xD0 | static AS3 |
| `PLAYERAVMCORE_SLOT_RVA` | 0x1219040 | scoped Tamarin catalog (pinned_reference per source) |

The static baseline is regression-tested by the Phase 2.2A/2.2B outputs; the
Phase 3 design never reinterprets `posX`/`posY` as floats (see
`RUNTIME_VALIDATION_RULES.md` §Position).

## 4. Modules

| Module | Responsibility | Status |
|---|---|---|
| `live_design::*` | typed addresses, epochs, state machine, fingerprint model, MemoryReader contract, validation, snapshot | design/pure (unchanged) |
| `live::process` | discovery + ranking, `effective_machine`, `normalize_arch` | implemented |
| `live::handle` | RAII `ProcessHandle` (exactly-once CloseHandle) | implemented |
| `live::modules` | module matching (`Adobe AIR.dll` exact basename) | implemented |
| `live::memory` | `LiveMemory` trait, `ProcessMemory` (ReadProcessMemory + VirtualQueryEx + budget), `FakeLiveMemory` | implemented |
| `live::pe` | MZ/PE parsing, SHA-256, file size | implemented |
| `live::fingerprint` | `FingerprintDoc`/`ModulesDoc` + `compare_pe` | implemented |
| `live::anchor_profile` | known AIR hash profile, strict/candidate policy | implemented |
| `live::anchor_validation` | slot/vtable checks, routes A/B/C, sampling, stability | implemented |
| `live::cmds` | `cmd_fingerprint`, `cmd_validate_air_anchors` (Windows) | implemented |

`live design-check` (`src/live_design_check.rs`) still exercises the pure
layers on deterministic fake memory and writes `output/phase3a_design_check.json`.

## 5. What Phase 3B implemented (narrow milestone — done)

> Attach read-only to a running Brawlhalla process, fingerprint the executable
> and Adobe AIR module, and validate at least two independent AIR runtime
> anchors **without** reading or claiming a Player/Entity yet.

Outcome: fingerprint PID 17208, `Adobe AIR.dll`
`714be535…66E4` = **exact_known_build**; strict + candidate-probe validation
both stable with `independent_routes_passed = 2` (routes B and C). Route A
(`T+0x20 == P`) failed and `ABC_ENV_OFFSET` reads null — recorded as Phase 3C
repinning items. Verdict:
`READY_FOR_PHASE_3C_RUNTIME_DISCOVERY`.
