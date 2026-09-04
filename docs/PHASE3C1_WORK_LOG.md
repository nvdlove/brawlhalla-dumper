# Phase 3C.1 Work Log

## Scope

Repin `PoolObject::namedTraits` as a `MultinameTraitsHashtable` and unblock
the runtime class catalog — or stop honestly if the layout cannot be
confirmed. Read-only. No game-object instance reads. No heap scans.

## Commits

```text
dd5dfc5  Phase 3C.1: MultinameTraitsHashtable model, direct-Quad class
         walker, probe-named-traits command, schemas and tests
7f3ccf5  Phase 3C.1: walk-runtime-classes prints gated summary with
         bytes_read when MNHT layout is unresolved
```

## Implementation

- `src/live/runtime/mnht.rs` — dedicated MultinameTraitsHashtable model:
  bounded header window, full-qword-first reading, candidate scoring with
  mandatory invariants, structural overlap rejection for pairs that overlap
  the m_quads qword, direct-Quad sampling, `occupied == size` strong
  invariant, generic-HeapHashtable diagnostic (separate type).
- `src/live/runtime/pool.rs` — PoolObject validation decoupled from
  namedTraits interpretation (`named_traits_address: Option<u64>`);
  registry fields +0x108 / +0x110 / +0x188 exposed for cross-registry probes.
- `src/live/runtime/traits.rs` — split `resolve_traits_metadata` /
  `resolve_classclosure_metadata`; ClassClosure attached only through the
  documented Traits → ClassClosure relation with the bidirectional
  `CLS_TRAITS == Traits` back-reference.
- `src/live/runtime/class_catalog.rs` — direct-Quad walker consuming a
  validated table; key↔qname agreement; per-slot audit; gated summary.
- `src/live/cmds.rs` — `probe-named-traits` (header probe + layout repin +
  cross-registry), walk command now resolves the MNHT and emits a gated
  summary line with `bytes_read` on refusal.
- CLI/exit codes: `ProbeNamedTraits` subcommand; `EXIT_MNHT_LAYOUT_UNRESOLVED`
  (34); `PROBE_NT_BUDGET` 8 MiB.
- Schemas: `named_traits_layout_probe.schema.json`,
  `multiname_traits_layout_profile.schema.json`,
  `phase3c1_run_manifest.schema.json`; `runtime_class_catalog.schema.json`
  rewritten for the direct-Quad contract; budget schema gained the
  `candidate` status. Positive + negative schema tests added (78 schema
  tests total).
- Anchor subset/budget regenerated: `multiname_traits_hashtable` and
  `multiname_traits_quad` scopes; `heap_hashtable` no longer the namedTraits
  container.
- Committed Phase 3C `runtime_class_catalog.json` migrated deterministically
  to the new contract.

## Build discipline

Before the live run: `cargo fmt --check` (0), `cargo check` (0),
`cargo test --all-targets` (272 unit + 78 schema = 350), strict Clippy (0
warnings). Same matrix repeated post-run before the final commit.

## Live run (from clean `7f3ccf5`)

| Command | Exit | Bytes | Result |
|---|---|---|---|
| fingerprint | 0 | — | exact_known_build, AIR `714be535…` |
| probe-named-traits | 0 | 95,870 | status=unresolved, 16 candidates rejected |
| walk-runtime-classes | 34 | 1,224 | gated: mnht_layout_unresolved |
| compare-runtime-static | 30 | 0 | refused: catalog gated/absent |

## Review

A code review flagged two honesty gaps, both fixed before the live run:
(1) aggregate status promotion now requires validated strong tables
(`any_strong` / `all_strong`) before `strong_candidate` /
`confirmed_for_build`; (2) overlapping u32 halves are rejected
structurally, not by numeric coincidence, with a regression test.
