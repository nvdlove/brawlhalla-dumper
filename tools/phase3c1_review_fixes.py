#!/usr/bin/env python3
"""Phase 3C.1 review fixes (code-reviewer-deepseek-flash findings).

1. mnht.rs: structurally skip u32 pair windows that overlap the m_quads qword
   (a canonical pointer's halves must never form an accepted pair just because
   the high32 is a power of two).
2. mnht.rs: add a structural regression test for that overlap.
3. cmds.rs: probe aggregate status may only be strong_candidate /
   confirmed_for_build when at least one (respectively: every) sample
   validated a strong table (occupied == size + sample checks).
4. class_catalog.rs: empty-string-name quads now push an audit entry
   (status invalid_name), consistent with the unreadable-name path.
"""
import io

def patch(p, old, new, label):
    s = io.open(p, encoding='utf-8', newline='').read()
    assert s.count(old) == 1, f'{label}: pattern not found exactly once'
    s = s.replace(old, new, 1)
    io.open(p, 'w', encoding='utf-8', newline='').write(s)
    print(f'{label}: patched')

# ── 1. mnht.rs structural overlap skip ──────────────────────────────────────
patch(
    'src/live/runtime/mnht.rs',
    '''        while po + 8 <= MAX_HEADER_PROBE && po <= hi {
            let size = mem''',
    '''        while po + 8 <= MAX_HEADER_PROBE && po <= hi {
            // Phase 3C.1 §8/§32: never interpret a u32 pair whose qword
            // windows overlap the m_quads pointer qword as size/numQuads.
            // A canonical pointer's halves must not form an accepted pair
            // merely because the high32 happens to be a power of two.
            if po < mo + 8 && po + 12 > mo {
                po += 4;
                continue;
            }
            let size = mem''',
    'mnht overlap skip',
)

# ── 2. mnht.rs structural regression test ───────────────────────────────────
patch(
    'src/live/runtime/mnht.rs',
    '''    #[test]
    fn wrong_generic_heap_hashtable_interpretation_rejected() {''',
    '''    #[test]
    fn pair_overlapping_m_quads_qword_never_accepted() {
        // Regression: a canonical m_quads pointer whose high32 IS a power of
        // two (0x4000 = 2^14) would satisfy size<=numQuads and the power-of-two
        // checks if its halves were wrongly read as adjacent u32 fields. The
        // structural overlap skip must reject that pair regardless of the
        // numeric coincidence.
        let mut m = world();
        m.add_rw(0x0000_4000_0000_0000, 0x100000);
        m.write_u64(NT + 0x10, 0x0000_4000_0000_1000);
        m.write_u32(NT + 0x18, 1);
        m.write_u32(NT + 0x1C, 2);
        let cands = score_candidate_layouts(&mut m, NT);
        for c in cands.iter().filter(|c| c.accepted) {
            let size_overlaps = c.size_offset < 0x18 && c.size_offset + 8 > 0x10;
            let num_overlaps = c.size_offset + 4 < 0x18 && c.size_offset + 12 > 0x10;
            assert!(
                !size_overlaps && !num_overlaps,
                "accepted pair overlaps the m_quads qword: {c:?}"
            );
        }
        // The genuine pair (+0x18/+0x1C) must still be findable.
        let best = best_candidate(&cands).expect("genuine pair must remain a candidate");
        assert_eq!(best.size_offset, 0x18);
        assert_eq!(best.num_quads_offset, 0x1C);
    }

    #[test]
    fn wrong_generic_heap_hashtable_interpretation_rejected() {''',
    'mnht overlap regression test',
)

# ── 3. cmds.rs probe status promotion ───────────────────────────────────────
patch(
    'src/live/cmds.rs',
    '''        let any_selected = !signatures.is_empty();
        let stable = any_selected
            && signatures.len() == probes.len()
            && signatures.iter().all(|s| *s == signatures[0]);
        let selected = signatures.first().copied();''',
    '''        let any_selected = !signatures.is_empty();
        let stable = any_selected
            && signatures.len() == probes.len()
            && signatures.iter().all(|s| *s == signatures[0]);
        let selected = signatures.first().copied();

        // Phase 3C.1 §11 promotion: header arithmetic alone is at most a
        // candidate. strong_candidate requires a sample whose table validated
        // (occupied == size + sample checks); confirmed_for_build additionally
        // requires every sample to validate a strong table, stable offsets,
        // and cross-registry agreement.
        let strong_table = |p: &ProbeSampleOut| -> bool {
            p.doc["table"]
                .as_object()
                .map(|t| t["status"] == "strong_candidate")
                .unwrap_or(false)
        };
        let any_strong = probes.iter().any(strong_table);
        let all_strong = !probes.is_empty() && probes.iter().all(strong_table);''',
    'cmds strong-table gate',
)

patch(
    'src/live/cmds.rs',
    '''        let status = if any_selected && stable && cross_registry_agreement {
            "confirmed_for_build"
        } else if any_selected && stable {
            "strong_candidate"
        } else if any_selected {
            "ambiguous"
        } else {
            "unresolved"
        };''',
    '''        let status = if any_selected && all_strong && stable && cross_registry_agreement {
            "confirmed_for_build"
        } else if any_selected && any_strong && stable {
            "strong_candidate"
        } else if any_selected {
            "ambiguous"
        } else {
            "unresolved"
        };''',
    'cmds status promotion',
)

# ── 4. class_catalog.rs empty-string-name audit ─────────────────────────────
patch(
    'src/live/runtime/class_catalog.rs',
    '''        if name_str.is_empty() {
            invalid += 1;
            continue;
        }''',
    '''        if name_str.is_empty() {
            invalid += 1;
            checks.push(Check::new(
                "name_string_empty",
                false,
                "string read but empty for an occupied slot".into(),
            ));
            push_audit(
                &mut quad_audit,
                i,
                table,
                &quad,
                AuditParts {
                    name: String::new(),
                    namespace_uri: None,
                    traits_name: String::new(),
                    name_matches: false,
                    status: "invalid_name".to_string(),
                    checks,
                },
            );
            continue;
        }''',
    'class_catalog empty-name audit',
)

print('ALL REVIEW FIXES APPLIED')
