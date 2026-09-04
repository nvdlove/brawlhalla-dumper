# Phase 3C — Preflight Corrections (Gate A)

Status: **COMPLETE** — committed `379ecfb` (fixes) and `68e3ca1` (clean live rerun +
docs/manifest reconciliation).

## 1. PE `Machine` parsing was wrong (16-bit field read as 32-bit)

Old code read a `u32` at `e_lfanew + 4`, folding `NumberOfSections` into the
machine word. Live evidence contained impossible values:

```text
Brawlhalla pe_machine = 427620  = 0x68664
Adobe AIR  pe_machine = 558692  = 0x88664
```

Repair (`src/live/pe.rs`):

```rust
pub struct PeHeader {
    pub mz_ok: bool,
    pub pe_ok: bool,
    pub machine: u16,             // IMAGE_FILE_HEADER.Machine @ PE+0x04
    pub number_of_sections: u16,  // IMAGE_FILE_HEADER.NumberOfSections @ PE+0x06
    pub timestamp: u32,
    pub size_of_image: u32,
}
```

Regression tests assert `machine == 0x8664` with a **nonzero**
`NumberOfSections` (the old four-byte read would have produced `0x00058664`).

Live result after the clean rerun:

```text
process.pe_machine == 0x8664
air.pe_machine    == 0x8664
loaded-vs-disk machine comparison true
```

## 2. ARM64 pointer width was wrong (32)

Old model mapped `ARM64 => 32`. Repair (`src/live/process.rs`):

```text
X86_64 -> 64
ARM64  -> 64
X86    -> 32
```

Regression test: `Arch::Arm64.pointer_width() == 64`.

## 3. Live evidence was tied to an uncommitted tree

The old `output/live/phase3b_run_manifest.json` claimed `git_commit =
79121bd` while the Phase 3B implementation was uncommitted.

Workflow enforced:

1. apply fixes,
2. run the strict build matrix,
3. commit (`379ecfb`),
4. verify `git status --short` is empty,
5. record `git rev-parse HEAD` as `live_source_commit`,
6. only then run the live fingerprint + anchor commands,
7. record that hash in every live evidence directory and the manifest.

The manifest may additionally carry `evidence_commit` / `final_commit`, but
`live_source_commit` always names the exact clean source used for the reads.

## 4. Phase 3B documentation drift

`docs/PHASE3B_VERDICT.md`, `docs/PHASE3B_WORK_LOG.md`, and
`output/live/phase3b_run_manifest.json` were recomputed from the actual test
run (no manual counts).

## Clean rerun outcome (Gate A)

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4` (revalidated, exact known build)
- Route B `*(P + 0xAC0) == H`: stable 5/5
- Route C `*(T + 0x120) == C`: stable 5/5
- Route A `*(T + 0x20) == P`: still fails — carried into Phase 3C as the Route-A repin input
- Live run executed from committed source `379ecfbe…` with a clean tree

See `output/live/phase3b_run_manifest.json` and `evidence/phase3c/preflight/`.
