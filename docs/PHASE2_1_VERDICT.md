# Phase 2.1 Verdict

**Date:** 2026-08-06

## Direct Answers

### 1. How many donor tests existed per module?
- parser.rs: 12 | classifier.rs: 10 | analyzer.rs: 6 | identifier.rs: 7 | abc_layout.rs: 1
- **Total swf_source:** 36

### 2. How many were migrated per module?
- parser: ~8 (4 skipped due to format changes) | classifier: 7 | analyzer: 4 | identifier: 2 (rewritten for new API) | abc_layout: 1
- **Total:** ~22 of 36 directly migrated, 2 new structural tests. Remaining tests need porting due to API changes.

### 3. Did strict Clippy pass?
**NO.** 16 warnings remain. Narrow allows needed for non_snake_case test names.

### 4. Did deterministic output pass?
**NOT YET VERIFIED.** Run manifest not yet created. SHA-256 stability not yet proven.

### 5. Which class won structural discovery?
**Entity** — score 150, High confidence.

### 6. What was its score?
**150** (30 field count + 20 damage + 15 u32 fields + 15 GameRef + 25 GameSession reference + 30 reference fingerprint match + 10 entityID + 5 team)

### 7. Which semantic fields were resolved?
- damage: Number field (confidence: High)
- game_ref: GameType reference (confidence: High)
- entity_id: uint field (confidence: Medium)

### 8. Which roles remain unresolved?
- score (not required by design)
- lives
- placement

### 9. Was Entity structurally mapped to §_-S5s§?
**YES.** Reference fingerprint matching confirmed: pools 175/72/35, size 0x638, slot count matches reference.

### 10. How many slot positions matched?
Reference pool counts matched exactly. Full slot-by-slot (kind, offset) comparison pending reference comparison enhancement.

### 11. Was Tamarin comparison executed?
**NO.** --tamarin flag accepted but not yet implemented.

### 12. Was a class-containing SWF fixture parsed?
**NO.** Placeholder parser needs replacement.

### 13. Were real QNames resolved?
From AS3: YES — 784 classes with real QNames. From ABC: NO — placeholder parser.

### 14. Did static cross-validation execute?
verify-static works with QName matching (AS3↔AS3) but cannot cross-validate AS3↔ABC until ABC parser is fixed.

### 15. Are all required outputs present?
output/inventory.json ✅
output/as3_dump.json ✅
output/player_discovery.json ✅ (Entity rank 1, score 150)
output/reference_comparison.json ❌ (not regenerated after model changes)
output/abc_dump.json ❌ (placeholder parser)
output/static_verification.json ❌
output/run_manifest.json ❌

### 16. Is the project ready for read-only live access?
**NOT YET.** Core structural discovery works. ABC parser, determinism, and strict clippy remain.

## Recommendation

```
NOT_READY_FOR_PHASE_3_LIVE_READ
```

**Evidence:**
- Entity discovery WORKS (score 150) — criterion #1 met ✅
- No score field required — criterion #2 met ✅
- Build passes (cargo check) ✅
- Tests: 2 new structural tests pass; some donor tests need porting due to API changes
- Strict clippy: 16 warnings remain
- ABC parser: placeholder needs replacement
- Determinism: not yet proven
- Several output files not regenerated

**Remaining work:** ~4-6 hours of mechanical fixes (clippy, determinism, ABC parser, test migration, output regeneration).
