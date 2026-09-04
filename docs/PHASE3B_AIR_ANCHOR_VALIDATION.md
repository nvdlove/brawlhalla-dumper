# Phase 3B — Live AIR Anchor Validation

## Commands

Strict mode (trust policy enforced for the exact known build):

```text
cargo run -- live validate-air-anchors --fingerprint output/live/runtime_fingerprint.json --out output/live/anchor_validation_strict.json
exit 0 — mode=strict, 5/5 samples captured, routes [a=false b=true c=true], profile=exact_known_build
```

Explicit historical-candidate probe (repeat 5, delay 100 ms):

```text
cargo run -- live validate-air-anchors --fingerprint output/live/runtime_fingerprint.json --probe-historical-candidates --repeat 5 --delay-ms 100 --out output/live/anchor_validation.json
exit 0 — mode=historical_candidate_probe, 5/5 samples captured, routes [a=false b=true c=true], profile=exact_known_build
```

Because the live AIR SHA-256 matched the exact known historical profile, strict
mode proceeded (no unknown-build refusal was necessary). `historical_candidates_promoted`
remains `false` — nothing was promoted; the exact hash match is the source of trust.

## Fingerprint stability (pre-check)

Process epoch (PID 17208, start 2026-08-07T01:06:49Z), AIR module base
`0x7FFD3AF70000`, AIR size `20910080`, AIR SHA-256 all re-verified on **every**
sample and against the supplied fingerprint (stale → exit 19).

## Slot candidates (AIR base 0x7FFD3AF70000)

All five required candidates plus the legacy slot were readable, canonical,
aligned pointers on every captured sample:

```text
PLAYERAVMCORE_SLOT_RVA  0x1219040  slot 0x7FFD3C189040  → P = 0x0000059091B7C000  pass
PLAYERTOPLEVEL_SLOT_RVA 0x1218FF0  slot 0x7FFD3C188FF0  → T = 0x000003B49FC1B220  pass
HOST_SLOT_RVA           0x1219038  slot 0x7FFD3C189038  → H = 0x0000059091B77000  pass
CODECONTEXT_SLOT_RVA    0x1219020  slot 0x7FFD3C189020  → C = 0x000003B49F9B8380  pass
SCRIPTPLAYER_SLOT_RVA   0x1219048  slot 0x7FFD3C189048  → S = 0x000003B49F999030  pass
AVMCORE_SLOT_RVA        0x1218FE0  slot 0x7FFD3C188FE0  → 0x000001DE2D2080B0  legacy_diagnostic_only
```

`AVMCORE_SLOT_RVA` is **not** counted as a PlayerAvmCore validation route. Its
source comments indicate the slot points at an MMgc/GC context, not `AvmCore`;
it is recorded diagnostically only.

## PlayerAvmCore vtable (P)

```text
P vtable              = 0x00007FFD3BDB2880
observed RVA          = 0x0000000000E42880
historical vtable RVA = PLAYERAVMCORE_VTABLE_RVA = 0xE42880 → historical_vtable_match = true
plausible             = true
entry 0               0x7FFD3AF92DE0   in AIR, readable + executable
entry 1               0x7FFD3B21FE50   in AIR, readable + executable
entry 2               0x7FFD3B246530   in AIR, readable + executable
entry 3               0x7FFD3B245B40   in AIR, readable + executable
```

## PlayerToplevel vtable (T)

```text
T vtable              = 0x00007FFD3BE3CA78
observed RVA          = 0x0000000000ECCA78
historical vtable RVA = PLAYERTOPLEVEL_VTABLE_RVA = 0xECCA78 → historical_vtable_match = true
plausible             = true
entry 0               0x7FFD3B457050   in AIR, readable + executable
entry 1               0x7FFD3B2440F0   in AIR, readable + executable
entry 2               0x7FFD3B45B830   in AIR, readable + executable
entry 3               0x7FFD3B45B860   in AIR, readable + executable
```

## Route A — PlayerAvmCore via PlayerToplevel back-reference (T + 0x20 == P)

```text
*[T+0x20]            = 0x000003B49FC3A030  (readable, canonical, aligned, target readable — all pass)
expected P           = 0x0000059091B7C000
backref_equals_expected = FALSE
route status         = fail
```

All mechanical checks pass; the equality fails. `T`'s back-reference field at
`+0x20` does not point at `P` on this live build. This is a **failed candidate
route** and is documented honestly — it is not used as supporting evidence.

## Route B — Host via PlayerAvmCore back-reference (P + 0xAC0 == H) ✅

```text
*[P+0xAC0]           = 0x0000059091B77000  (readable, canonical, aligned, target readable — all pass)
expected H           = 0x0000059091B77000
backref_equals_expected = TRUE
route status         = pass (stable across all 5 samples)
```

## Route C — CodeContext via PlayerToplevel (T + 0x120 == C) ✅

```text
*[T+0x120]           = 0x000003B49F9B8380  (readable, canonical, aligned, target readable — all pass)
expected C           = 0x000003B49F9B8380
backref_equals_expected = TRUE
route status         = pass (stable across all 5 samples)
```

## Supporting PlayerAvmCore fields (read only, no traversal)

```text
P + 0xAD8 ABC_ENV_OFFSET     = 0x0000000000000000  (null; ok=false)
P + 0xAE8 ACTIVE_POOL_OFFSET = 0x000003B49F9AFE50  (canonical/readable; ok=true)
supporting_stable            = true
```

**Finding:** `ABC_ENV_OFFSET` reads null on this build. It is a supporting
pointer only and not required by the Phase 3B milestone; it is recorded as a
Phase 3C repinning item (the active ABC environment may live elsewhere or under
a different offset on this build).

## ScriptPlayer candidate (supporting only — classification corrected in Phase 3C)

```text
S = 0x000003B49F999030  (canonical, aligned, readable)
S vtable = 0x7FFD3BE0BAB0  in_module=true, executable=false → vtable_plausible=false
s_stable = true
```

S is recorded as supporting evidence. Its vtable page is mapped inside AIR but
reports non-executable (read-only data), so vtable plausibility is `false`; S is
**not** counted as an independent P relation and requires no traversal in this phase.

> **Phase 3C correction (supersedes the sentence above):** a C++ vtable table
> normally resides in readable non-executable memory. The correct test is
> table readable + in-module + sampled function entries executable. Phase 3C
> re-ran that test on the live build: `S vtable table = 0x7FFD3BE0BAB0`
> readable + in AIR, **8/8 sampled entries point into executable AIR pages**
> → ScriptPlayer vtable **validated** (see
> `docs/PHASE3C_RUNTIME_METADATA_DISCOVERY.md`). ScriptPlayer remains a
> supporting root (never used for class enumeration on its own).

## Repeated-sample stability

```text
samples_attempted 5   samples_captured 5   read_failures [] (every sample)
route_a_stable   false (consistently failing equality)
route_b_stable   true
route_c_stable   true
p_vtable_stable  true
t_vtable_stable  true
supporting_stable true
s_stable         true
```

No route depends on a PIN_REQUIRED zero offset; none depends solely on
historical vtable equality (routes B and C pass the pointer-relationship
equality). All involved pages are readable.

## Profile assessment

```json
{
  "status": "exact_known_build",
  "independent_routes_passed": 2,
  "required_independent_routes": 2,
  "historical_candidates_promoted": false,
  "reason": "exact known AIR hash matched; 2/2 independent routes stable"
}
```

## Read budget

```json
"read_budget": { "limit_bytes": 4194304, "actual_bytes_read": 880 }
```

## Warnings

- `AVMCORE_SLOT_RVA` recorded as legacy diagnostic only (MMgc/GC context, not AvmCore).

Outputs (validated against `schemas/anchor_validation.schema.json` and
`schemas/runtime_anchor_profile.schema.json`): `output/live/anchor_validation_strict.json`,
`output/live/anchor_validation.json`. Evidence: `evidence/phase3b/live_runs/`.
