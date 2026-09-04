# Phase 3C — Route-A Repin Results

## Question

Historical `playertoplevel::AVMCORE_BACKREF_OFFSET = 0x20` reads `*(T+0x20)
!= P` on the live build. Where does T actually store the back-reference to P
(PlayerAvmCore)?

## Method (Phase 3C §15)

- Bounded pointer-aligned scan of the **validated T object only** (`0x1000`
  window, region-clamped), predicate `value == freshly derived P`.
- 5 samples @ 100 ms, same process epoch (PID 17208, start
  `2026-08-07T01:06:49Z`), AIR SHA-256
  `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`.
- Promotion: 0 matches → unresolved; 1 stable match → strong_candidate;
  >1 stable matches → **ambiguous (never auto-selected)**.

## Live result

Command: `live repin-runtime` → `output/live/runtime_repin_profile.json`
(exit code **24** = `EXIT_REPIN_AMBIGUOUS`).

```text
status          = ambiguous
stable_offsets  = [0x718, 0xE98, 0xFB0]   (present in every captured sample)
observed_offsets= [0x718, 0xE98, 0xFB0]
samples         = 5/5 with matches
bytes_read      = 21400  (budget 8 MiB)
```

## Interpretation

Three distinct T fields equal P across all five samples:

- `T + 0x718`, `T + 0xE98`, `T + 0xFB0`

A unique pointer-equality alone is not enough to confirm which field is the
AvmCore back-reference, and the scoped catalog does not carry a comment/type
that identifies any of them as an AvmCore relation. Per the promotion rules
the result stays **ambiguous**; no offset was selected.

The historical constant `0x20` was **not modified**. The observed profile is
a build-scoped overlay keyed to the exact AIR SHA-256 (never merged into
`runtime_anchor_catalog.json`).

## Blockers for confirmation

- Scoped `playertoplevel` fields identifying an AvmCore back-reference
  (beyond the failed `AVMCORE_BACKREF_OFFSET = 0x20`) — none available.
- Independent structural evidence (e.g. a vtable or field-comment match) —
  none available.

Any future selection of `0x718 / 0xE98 / 0xFB0` requires additional
relationship evidence, e.g. cross-checking against the CodeContext or
AbcEnv back-reference chains.
