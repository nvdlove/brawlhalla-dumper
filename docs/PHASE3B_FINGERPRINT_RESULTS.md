# Phase 3B — Live Runtime Fingerprint Results

Command:

```text
cargo run -- live fingerprint --out output/live/runtime_fingerprint.json --modules-out output/live/modules.json
```

Exit code `0`. Captured `2026-08-07T02:29:05Z` (UTC).

## Process

```text
pid              17208
start_time       2026-08-07T01:06:49Z
architecture     x86_64 | pointer width 64
machine_raw      0 (IMAGE_FILE_MACHINE_UNKNOWN; native process)
native_machine   34404 (0x8664 IMAGE_FILE_MACHINE_AMD64)
executable       C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla\Brawlhalla.exe
basename         Brawlhalla.exe
file_size        188952
exe_sha256       da49db54087afa5de255db1dd8526816d050f44dd65dd7f294022c97fefbf09f
pe_timestamp     0x66D58989
size_of_image    192512
loaded PE        mz_ok/pe_ok/machine/size_of_image/timestamp all match; no discrepancies
```

## Adobe AIR module

```text
module_name     Adobe AIR.dll
module_path     C:\Program Files (x86)\Steam\steamapps\common\Brawlhalla\Adobe AIR\Versions\1.0\Adobe AIR.dll
module_base     0x00007FFD3AF70000
module_size     20910080 (0x13F1000)
size cross-check  toolhelp modBaseSize == PE SizeOfImage == 20910080 → match: true
sha256          714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4
pe_timestamp    0x66D58B62
pe_machine      34404 (AMD64)
```

## Anchor profile

The running `Adobe AIR.dll` SHA-256 **exactly equals** the historical hash pinned
in the donor corpus (`AIR_DLL_HASH_PINNED_AGAINST`, dated 2026-05-11):

```text
714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4
```

Therefore the fingerprint's profile status is:

```text
anchor_profile        = 714be535...66E4
anchor_profile_status = exact_known_build
```

Historical RVAs are trusted in strict mode for this build.

## Other modules

141 additional loaded modules recorded (name/base/size only) in
`output/live/modules.json` (142 total incl. AIR).

## Machine correction (Phase 3C Gate A)

The live fingerprint originally serialized `pe_machine` from a 4-byte read that
folded `NumberOfSections` into the machine (impossible values). After the PE
parser fix (committed `379ecfb`), the clean rerun reports:

```text
process.pe_machine = 34404 (0x8664 IMAGE_FILE_MACHINE_AMD64)
air.pe_machine     = 34404 (0x8664 IMAGE_FILE_MACHINE_AMD64)
loaded-vs-disk machine comparison: true
```

## Read budget

```json
"read_budget": { "limit_bytes": 1048576, "actual_bytes_read": 4096 }
```

The only target-memory read is the loaded executable PE header (one 4 KiB read).
File hashing does not count toward the budget.

Outputs: `output/live/runtime_fingerprint.json`, `output/live/modules.json`
(both validated against `schemas/runtime_fingerprint.schema.json` and
`schemas/live_modules.schema.json` at runtime and by the committed schema tests).
Evidence: `evidence/phase3b/live_runs/fingerprint/`.
