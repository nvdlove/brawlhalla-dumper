# Phase 3B — Process Discovery

## 1. Selection logic

CLI precedence:

```text
--pid <PID>               explicit (verified via OpenProcess probe)
--process-name <NAME>     case-insensitive substring match
(automatic)               Brawlhalla candidate discovery
```

Automatic discovery:

1. Enumerate processes via `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)`.
2. Keep candidates whose executable basename matches Brawlhalla
   case-insensitively (`is_brawlhalla_name`; also covers e.g. `BrawlhallaLauncher.exe`
   if the basename contains `brawlhalla`).
3. For each candidate, with `PROCESS_QUERY_LIMITED_INFORMATION` only:
   - query architecture via `IsWow64Process2`,
   - enumerate loaded modules and check for a module whose basename is exactly
     `Adobe AIR.dll` (case-insensitive),
   - query the full image path.
4. Rank (`select_candidate`, pure + unit-tested):
   - prefer candidates with a loaded `Adobe AIR.dll` module,
   - prefer x64 candidates,
   - if exactly one valid candidate remains → selected,
   - zero → `exit 10`,
   - several indistinguishable → `exit 2` with the PID + basename list.

Only minimal metadata is inspected for non-candidates.

## 2. Architecture resolution

`IsWow64Process2` reports `IMAGE_FILE_MACHINE_UNKNOWN` (0) for **native**
(non-WOW64) processes; `effective_machine` resolves this case to the native
machine, which is authoritative. Only `x86_64` (64-bit pointers) is supported;
anything else → `exit 11` (no silent 32-bit reinterpretation).

## 3. Live selection result

```text
enumerated:   process table snapshot (Toolhelp)
selected PID: 17208
exe basename: Brawlhalla.exe
exe path:     C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla\Brawlhalla.exe
architecture: x86_64 (process machine 0x0 native, native machine 0x8664 AMD64)
AIR module:   Adobe AIR.dll present in the loaded module list
```

Evidence: `evidence/phase3b/process_discovery/selected_process.json`
(selected PID + criteria), `output/live/modules.json` (all 142 loaded modules,
name/base/size).

## 4. Process identity (epoch)

The process epoch is `PID + process start time`, never PID alone:

```text
pid:         17208
start time:  2026-08-07T01:06:49Z   (GetProcessTimes creation time)
exe SHA-256: da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f
PE timestamp: 0x66D58989
PE SizeOfImage: 192512        (on-disk file size 188952)
```

Loaded executable PE cross-check (`compare_pe`): MZ ok, PE ok, machine match,
SizeOfImage match, timestamp match, **no discrepancies**.
