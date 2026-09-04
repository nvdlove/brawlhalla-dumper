# Phase 4D verdict — generated read-only Cheat Engine table + same-build self-healing

Status: **PASS — REAL CHEAT ENGINE LOAD + SOFT HEALING + AUTOMATIC PROCESS-EPOCH REBIND CONFIRMED**

## Scope

Phase 4D turns the validated runtime dumper into a generated Cheat Engine consumer while preserving the existing read-only and fail-closed invariants.

The generated table is an observation/dashboard surface. It does not emit memory writes, freeze records, Auto Assembler mutation, debugger operations, injection, or anti-cheat bypass behavior.

Pinned AIR SHA-256:

`714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`

Gameplay ABC SHA-256:

`ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Phase 4C generated table proof

The dumper now exposes:

- `generate-ce-manifest`
- `generate-ce-table`

The semantic manifest separates stable build-scoped recovery recipes from process-epoch-local addresses. The generated `.CT` embeds a read-only Lua dashboard which revalidates and re-follows dynamic state every tick.

A real load test was performed with the locally installed 64-bit Cheat Engine executable. The generated table attached to the running Brawlhalla process and displayed:

- `Status: VALID / soft-healed current epoch`
- local Entity pointer
- Entity ID / team ID
- damage
- randomized live world X/Y
- projected screen X/Y
- held ItemID / weapon status
- active PowerID when present
- validation status / process epoch

This is runtime proof; it is not only XML parsing or static Lua inspection.

## Generated-table read-only enforcement

`generate-ce-table` rejects generated Lua containing the guarded CE mutation/debug API families, including direct memory writes, Auto Assembler, debugger calls, and injection primitives. It also rejects generated `<CheatEntry>` records for this Phase 4C/4D dashboard surface.

The table's normal runtime operations are reads, process/module lookup, timers, UI labels, semantic revalidation, worker orchestration, and table replacement after a successful rebind.

## Same-epoch soft healing

Within the current process epoch the table continuously revalidates:

1. AIR image identity;
2. GameType / Camera ScriptObject identity;
3. AVM VTable -> exact Traits bindings;
4. Entity roster native Vector layout and smash cookie;
5. local Entity membership and Entity -> GameType back-reference;
6. randomized coordinate store / Number vector;
7. camera rectangle / shake Point projection path;
8. typed combat handler, held-item, ItemType, active-Power, and PowerType chains.

Transient subobject pointers are re-read instead of cached as stable addresses.

## Dumper-side fresh process-epoch rebind

The first-class command:

```text
brawlhalla-dumper ce-rebind --out-dir <dir> --pool-index 646 --max-scan-mib 1024 --pretty
```

reacquires a new same-build runtime epoch without carrying heap addresses across the restart boundary.

The command runs nine guarded stages:

1. fresh process/AIR fingerprint;
2. gameplay pool runtime-class walk;
3. exact pool ABC extraction;
4. current ABC semantic analysis;
5. semantic class -> current Traits bridge;
6. concrete instance rediscovery;
7. gameplay/combat snapshot;
8. CE semantic manifest regeneration;
9. fresh `.CT` regeneration.

A direct orchestration smoke completed all nine stages successfully.

## Automatic Cheat Engine process-epoch recovery

Final acceptance used an intentionally stale generated table whose embedded expected PID was changed to `1`, while the actual Brawlhalla PID was `48332`.

The table therefore had no valid epoch-local roots by construction.

Observed recovery sequence:

```text
stale table / EXPECTED_PID=1
        -> detect Brawlhalla PID 48332
        -> enter REBINDING state
        -> launch exactly one read-only ce-rebind worker
        -> rebuild current runtime semantics from scratch
        -> write rebind_run.json with status=pass
        -> generate canonical table.ct
        -> loadTable(fresh table)
        -> old timer/form replaced
        -> fresh table validates current epoch
        -> Status: VALID / soft-healed current epoch
```

Authoritative final acceptance artifacts:

- `output/ce/auto_rebind_final/rebind_run.json`
- `output/ce/auto_rebind_final/table.ct`
- `output/ce/auto_rebind_final/fingerprint.json`
- `output/ce/auto_rebind_final/runtime_classes.json`
- `output/ce/auto_rebind_final/gameplay.abc`
- `output/ce/auto_rebind_final/abc_analysis.json`
- `output/ce/auto_rebind_final/bridge.json`
- `output/ce/auto_rebind_final/instances.json`
- `output/ce/auto_rebind_final/snapshot.json`
- `output/ce/auto_rebind_final/manifest.json`

Final automatic-rebind run report: `status = pass` with all 9 step exit codes equal to `0`.

The resulting fresh dashboard visibly returned to the current epoch and displayed:

- local Entity `0x000004A185D2B850`;
- Entity ID `1`;
- team `1`;
- damage `0.000`;
- world position approximately `977.344 / 1848.990`;
- screen position approximately `590.867 / 349.886`;
- held ItemID `103`, weapon=true;
- active Power state `Idle`;
- epoch PID `48332`;
- validation: build + roots + roster + typed combat chain OK.

## Failure hardening discovered during acceptance

Early CE-launch prototypes exposed two integration defects:

1. using the wrong CE process-launch form;
2. retrying a failed launch from the 100 ms timer could create a helper-process fan-out.

The final design removes both failure modes:

- CE's installed `runCommand(exepath, parameter_table, cwd)` API is used from a Lua worker thread;
- the working directory is an existing dumper/project directory, independent of the rebind output directory;
- only one automatic rebind launch attempt is allowed per stale loaded table;
- worker failure or timeout remains fail-closed;
- no failed-launch retry storm is possible;
- the canonical regenerated table path is always `<rebind_dir>/table.ct`, independent of the original stale table filename.

An isolated installed-CE diagnostic independently proved `createThread + runCommand` with exit code `0` before the full rebind path was accepted.

## Current boundary

| Capability | Verdict |
| --- | --- |
| semantic CE manifest generation | PASS |
| generated read-only `.CT` | PASS |
| real Cheat Engine table load | PASS |
| current-epoch soft pointer healing | PASS |
| typed combat chain in CE | PASS |
| fail-closed build/root validation | PASS |
| dumper-side fresh epoch rebind | PASS |
| CE-triggered automatic same-build epoch rebind | PASS |
| stale table -> fresh table automatic replacement | PASS |
| launch retry/fan-out hardening | PASS |
| non-null active PowerID live capture | PENDING USER ATTACK SAMPLE |

**PHASE 4D SELF-HEALING CLOSED FOR THE CURRENT PINNED BUILD.**

Next semantic work should continue to expand read-only current-build fields (PowerID live capture, state/animation, facing, velocity, grounded/airborne, dodge, jumps/air options) before any broader table surface is considered complete.
