//! Route-A repin: locate the PlayerToplevel → PlayerAvmCore field.
//!
//! Historical `playertoplevel::AVMCORE_BACKREF_OFFSET = 0x20` does not equal P
//! on the live build. This engine scans *only the bounded validated T object*
//! for pointer-aligned fields whose value equals the freshly derived P, across
//! repeated samples, and applies the promotion rules:
//!   0 matches → unresolved; 1 stable match → strong_candidate;
//!   >1 stable matches → ambiguous (never auto-selected).

use crate::live::memory::LiveMemory;
use crate::live::runtime::address::{RuntimeAddress, RuntimeFieldOffset};
use crate::live::runtime::probe::{bounded_scan_fields, validate_object, Check, ModuleBounds};

/// Default repin window (bounded T object scan).
pub const REPIN_SCAN_CAP: u64 = 0x1000;

/// A single observed T→P match in one sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepinSampleMatch {
    pub offset: RuntimeFieldOffset,
    pub observed: u64,
}

/// Repin outcome.
#[derive(Debug, Clone)]
pub struct RepinResult {
    pub sample_count: usize,
    pub samples_with_matches: usize,
    /// Offsets that matched in every captured sample.
    pub stable_offsets: Vec<u64>,
    /// All distinct offsets ever observed (any sample).
    pub observed_offsets: Vec<u64>,
    pub status: String, // unresolved | strong_candidate | ambiguous
    pub checks: Vec<Check>,
}

/// Run one T→P sample scan.
pub fn sample_t_to_p(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    t: u64,
    p: u64,
) -> (Vec<RepinSampleMatch>, Vec<Check>) {
    let (checks, ok) = validate_object(mem, bounds, RuntimeAddress::new(t), false);
    if !ok {
        return (Vec::new(), checks);
    }
    let (hits, _tested) =
        bounded_scan_fields(mem, RuntimeAddress::new(t), REPIN_SCAN_CAP, &mut |v| v == p);
    let matches = hits
        .into_iter()
        .map(|h| RepinSampleMatch {
            offset: RuntimeFieldOffset::new(h.offset),
            observed: h.observed,
        })
        .collect();
    (matches, checks)
}

/// Aggregate per-sample results across the requested sample count.
///
/// `sample_fn` re-derives the root each call so the caller controls freshness;
/// the engine only records equality hits.
pub fn aggregate_repin(samples: &[Vec<RepinSampleMatch>]) -> RepinResult {
    let mut per_offset: std::collections::BTreeMap<u64, usize> = Default::default();
    let mut all_offsets = Vec::new();
    for s in samples {
        for m in s {
            let o = m.offset.get();
            *per_offset.entry(o).or_insert(0) += 1;
            if !all_offsets.contains(&o) {
                all_offsets.push(o);
            }
        }
    }
    all_offsets.sort_unstable();
    let captured = samples.len().max(1);
    let stable: Vec<u64> = per_offset
        .iter()
        .filter(|(_, n)| **n == captured)
        .map(|(o, _)| *o)
        .collect();
    let samples_with_matches = samples.iter().filter(|s| !s.is_empty()).count();
    let status = if stable.is_empty() {
        "unresolved"
    } else if stable.len() == 1 {
        "strong_candidate"
    } else {
        "ambiguous"
    };
    let checks = vec![Check::new(
        "matches_every_sample",
        !stable.is_empty(),
        format!(
            "{} stable offset(s) across {captured} sample(s)",
            stable.len()
        ),
    )];
    RepinResult {
        sample_count: samples.len(),
        samples_with_matches,
        stable_offsets: stable,
        observed_offsets: all_offsets,
        status: status.to_string(),
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;
    const T: u64 = 0x0000_7000_0000_1000;
    const P: u64 = 0x0000_7000_0000_5000;

    fn world() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x4000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.write_u64(T, AIR_BASE + 0x1000); // T vtable
        m.write_u64(P, AIR_BASE + 0x2000); // P vtable
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn unique_stable_match_is_strong_candidate() {
        let (mut m, b) = world();
        m.write_u64(T + 0x120, P); // stable route-A field
        let mut result = None;
        for i in 0..5 {
            let (matches, _) = sample_t_to_p(&mut m, &b, T, P);
            let r = aggregate_repin(&vec![matches; i + 1]);
            result = Some(r);
        }
        let r = result.unwrap();
        assert_eq!(r.status, "strong_candidate");
        assert_eq!(r.stable_offsets, vec![0x120]);
    }

    #[test]
    fn two_stable_matches_are_ambiguous() {
        let (mut m, b) = world();
        m.write_u64(T + 0x40, P);
        m.write_u64(T + 0x80, P);
        let (matches, _) = sample_t_to_p(&mut m, &b, T, P);
        let r = aggregate_repin(&vec![matches; 5]);
        assert_eq!(r.status, "ambiguous");
    }

    #[test]
    fn no_match_is_unresolved() {
        let (mut m, b) = world();
        let (matches, _) = sample_t_to_p(&mut m, &b, T, P);
        let r = aggregate_repin(&vec![matches; 5]);
        assert_eq!(r.status, "unresolved");
        assert!(r.stable_offsets.is_empty());
    }

    #[test]
    fn unstable_across_samples_is_not_promoted() {
        let (mut m, b) = world();
        // Only present in the first sample.
        m.write_u64(T + 0x60, P);
        let mut samples = Vec::new();
        for i in 0..5 {
            if i == 0 {
                m.write_u64(T + 0x60, P);
            } else {
                m.write_u64(T + 0x60, 0);
            }
            let (matches, _) = sample_t_to_p(&mut m, &b, T, P);
            samples.push(matches);
        }
        let r = aggregate_repin(&samples);
        assert_ne!(r.status, "strong_candidate");
        assert!(r.stable_offsets.is_empty());
    }
}
