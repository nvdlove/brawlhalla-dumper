# Phase 3B CLI Specification

**Contract**: `output/phase3b_cli_contract.json` (validated by
`schemas/phase3b_cli_contract.schema.json`)
**Status**: **implemented and live-exercised** — `live fingerprint` and
`live validate-air-anchors` exist in `src/live/cmds.rs` (Windows). The
remaining commands (inspect-runtime, inspect-game, inspect-roster,
inspect-local-player, inspect-camera, validate-stable-refs, snapshot) are
Phase 3C+ and remain planned semantics.

## 1. Commands

| Command | Purpose | Key gate | Status |
|---|---|---|---|
| `live fingerprint` | identify process + AIR module, record hashes | exe + AIR sha256 present | **implemented** |
| `live validate-air-anchors` | validate >= 2 independent AIR anchors | profile match; RVA bounds; cross-check | **implemented** |
| `live inspect-runtime` | report PlayerAvmCore/Toplevel/PoolObject candidates | anchors validated; per-structure pinned budget | planned (3C) |
| `live inspect-game` | find/validate GameType via ranked strategies | graph consistency; cameraSettings by evidence | planned |
| `live inspect-roster` | enumerate Entity roster from `GameType.entities` | vector layout validated; elements pass EntityValidator | planned |
| `live inspect-local-player` | validate `GameType.localPlayer` | appears once in roster | planned |
| `live inspect-camera` | validate CameraController candidate | back-reference + zoom/bounds | planned |
| `live validate-stable-refs` | run the four stable-ref experiments | epoch-tagged conclusions | planned |
| `live snapshot` | coherent read-only snapshot | root identity stable; single epoch | planned |

### Implemented command details

```text
brawlhalla-dumper live fingerprint --out output/live/runtime_fingerprint.json
    [--pid <PID>] [--process-name <NAME>] [--modules-out <PATH>] [--pretty]
    budget: 1 MiB target reads | timeout: 30 s

brawlhalla-dumper live validate-air-anchors --fingerprint <fp.json> --out <path>
    [--pid <PID>] [--probe-historical-candidates] [--repeat <N>] [--delay-ms <N>] [--pretty]
    repeat default 5 (cap 20), delay default 100 ms (cap 2000)
    budget: 4 MiB target reads | timeout: 30 s
```

Behavior highlights:

- Automatic discovery prefers a candidate with a loaded module whose basename
  is exactly `Adobe AIR.dll` (case-insensitive); ambiguous → exit 2; none → exit 10.
- Strict mode refuses unknown builds (`exit 20`); `--probe-historical-candidates`
  allows read-only probing of documented RVAs while keeping them classified as
  candidates (never promoted to `exact_known_build`).
- `--pid` on `validate-air-anchors` must equal the fingerprint's PID; a
  different PID is a fingerprint mismatch (`exit 19`), never silently retried.
- If no sample can be captured the command fails structurally (`exit 1`) rather
  than emitting an empty anchor result.
- Every sample re-verifies the process epoch (PID + start time) and the AIR
  module base/size/SHA-256; stale → exit 19.
- `AVMCORE_SLOT_RVA` is recorded as `legacy_diagnostic_only` (MMgc/GC context),
  never counted as a PlayerAvmCore route.
- All live JSON self-validates against the committed schemas before being
  written; addresses render as fixed 16-digit hex strings.
- Fingerprint/validation mode requests the minimum rights it needs
  (`PROCESS_QUERY_LIMITED_INFORMATION`, plus `PROCESS_VM_READ` for validation).

## 2. Exit codes (implemented)

```text
0   success
1   generic/structured failure (io/json/schema errors, zero captured samples)
2   ambiguous candidates (multiple Brawlhalla processes)
10  no process candidates found
11  architecture unsupported (non-x86_64)
12  Adobe AIR.dll module not found
19  stale snapshot / fingerprint mismatch (epoch, AIR module, or --pid mismatch)
20  strict-mode refusal for an unknown build
21  read budget exceeded
22  timeout
```

(Exit codes 13–18 from the Phase 3A design draft remain reserved for later
phases; Phase 3B uses the compact set above, mapped in `src/main.rs`.)

## 3. Edge-case behavior

- **Brawlhalla not running** -> exit 10.
- **Unknown AIR build, strict mode** -> exit 20 (expected refusal, recorded
  honestly; use `--probe-historical-candidates` for a diagnostic probe).
- **Stale pointer / epoch change** -> exit 19; the run is aborted, never averaged.
- **Multiple Brawlhalla instances** -> exit 2 with the candidate PID list.
- **Exact known build** (Phase 3B live run: `714be535…66E4`) -> strict mode
  proceeds and validates routes against the historical RVAs.
