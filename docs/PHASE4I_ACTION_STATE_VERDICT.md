# Phase 4I Action / Combat State Verdict

**Verdict:** PHASE 4I ACTION / COMBAT STATE IS 100% EVIDENCE-COMPLETE AND CLOSED FOR THE CURRENT PINNED BUILD.

## Build pin

- AIR SHA-256: `714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4`
- Gameplay ABC SHA-256: `ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e`

## Current-build semantic provenance

The action fields are taken from the current gameplay ABC's own telemetry export path rather than inferred names:

- `Entity._-a1o @ +0x104` -> Dashing
- `Entity._-12k @ +0x0B0` -> PostDash
- `Entity._-R5b @ +0x10C` -> DashJumping
- `Entity._-H4c @ +0x108` -> DashRunning
- `Entity._-S4n @ +0x2A0` -> DashID
- `Entity._-XO @ +0x050` -> IsDodgeLocked, decoded with the current randomized Boolean ABI
- `Entity._-V5q @ +0x16C` -> WallSliding (`!= 0`)
- `Entity._-633 @ +0x03C` -> FastFalling, decoded with the current randomized Boolean ABI
- active `_-P17._-ME @ +0xB4` -> ActivePowerCastIdx
- active `_-P17._-m3H @ +0x8C`, bit `0x2` -> ActivePowerGCd

## Live completion evidence

Authoritative aggregate: `output/live/phase4i/action_transition_evidence.json`

- capture files: 8
- valid samples: 960 / 960
- invalid samples: 0
- Dashing=true: 4 samples
- PostDash=true: 59 samples
- DashJumping=true: 4 samples
- DashRunning=true: 16 samples
- DodgeLocked=true: 261 samples
- WallSliding=true: 10 samples
- FastFalling=true: 66 samples
- DashID observed: 0, 1
- active-Power samples: 444
- ActivePowerCastIdx observed: 0 through 21
- ActivePowerGCd=true: 41 samples
- 25 distinct active PowerIDs were observed in the aggregate.

Evidence SHA-256: `3351110a0362a919dd1f60fa5ae5ccd4419dd4067f60fd17fac57029421de196`

## Runtime / CE contract

The generated CE table remains read-only. Phase 4I adds action observation only; it does not add writes, freezes, debugger control, Auto Assembler, injection, or process-memory mutation.

The table publishes the action fields only while the current build, roots, roster, local Entity, and typed combat chains validate. Invalid state fails closed.

## Closure

All Phase 4I fields have both current-build semantic provenance and real live-transition evidence. There are no remaining Phase 4I live-transition proof gaps for the pinned build.