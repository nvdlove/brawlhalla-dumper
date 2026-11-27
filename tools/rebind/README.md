# Rebind pipeline

Regenerates build-scoped semantic offsets for the currently installed Brawlhalla
build. This is the step that used to be manual archaeology every patch.

## Why it works

Brawlhalla's native layer and its ActionScript layer rotate independently:

- **`Adobe AIR.dll` / `Brawlhalla.exe`** were byte-identical across the builds we
  cover, so every native RVA (Object/NumberVector vtables, the vector smash
  secret, ScriptObject vtable) is stable. No rebind needed.
- **The gameplay ABC** changes every patch. BMG scrambles class and field names
  (`§_-T13§`) *and* reorders fields inside each typed pool, so raw offsets always
  rot.
- The **decompiled source is otherwise near-identical** between two builds. Line
  alignment therefore recovers the rename map by voting, and the ABC's pool
  packing then yields the new byte offsets deterministically.

Two independent alignment chains (previous build -> current, and the legacy build
-> current) are compared. 37/38 Entity semantics agree; the odd one out is
reported for manual review.

## Getting the ABC

`Game.swz` is not involved. The gameplay ABC sits **unencrypted** in
`BrawlhallaAir.swf` as a custom tag-72 payload, so no game process and no SWZ key
are required.

## Run it

```powershell
.\run_rebind.ps1                # discover game, do everything
```

Cached run (skips the ~6 minute FFDec step):

```powershell
.\run_rebind.ps1 -AbcPath    ..\..\work\current\gameplay_current.abc `
                 -AnalysisPath ..\..\work\current\abc_analysis_current.json `
                 -As3Dir      ..\..\work\current\as3\scripts `
                 -OutDir      ..\..\output\rebind_20261019 `
                 -BuildId     25942757
```

Output: `entity_layout_profile.json` — Entity field offsets, GameType roster and
local-entity offsets, plus carried `herotype` and `input_controller` sections.
Carry the offsets into `src/live/runtime/entity_layout.rs` for the new gameplay
ABC hash, then confirm them with a live `ce-rebind` from Training Room.

## Carried sections

HeroType and InputController are not realigned field-by-field. Instead the tool
compares each class's **layout fingerprint** — the ordered `(pool_kind, type)`
sequence, with build-local class names collapsed to `#` — between the previous
and current build:

- identical → offsets are carried and marked `layout_unchanged: true`
- different → offsets are omitted so consumers read `None` instead of garbage

On build 25942757 both are unchanged: HeroType keeps `mHeroName` at `0x120`, and
the InputController keeps `cooked_mask` at `0x54` with backrefs at `0x60`/`0xA0`.

## Steps, and what each needs

| Step | Tool | Notes |
|---|---|---|
| extract ABC | `rebind.py extract` | reads `BrawlhallaAir.swf`; also emits a minimal SWF for FFDec |
| analyze | `brawlhalla-dumper analyze-abc` | release binary; 854 classes, ~1 min |
| decompile | `audit/ffdec-26.2.1/ffdec-cli.exe` | ~6 min for 854 classes |
| align + emit | `rebind.py emit` | seconds |

`emit` also takes `--prev-abc-analysis`; without it the HeroType and
InputController sections are simply omitted.

## Assumptions

- The previous rebind profile is the source of semantic names (`old_name`,
  `new_name`). Regenerating requires the previous profile plus that build's
  decompiled `Entity` class.
- `Entity+0x518` is still the GameType backref, and GameType exposes exactly one
  `Vector.<Entity>` and one bare `Entity` field. If that stops holding, the emit
  step fails loudly rather than guessing.

## Not covered

Offsets are **static**. They are not live-validated; the profile records
`live_validated: false` and `status: static_only_pending_live_validation` until a
run against a real process confirms them.
