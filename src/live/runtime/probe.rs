//! Object probing and bounded pointer-aligned field scanning.
//!
//! Phase 3C may scan *inside validated runtime objects* (never the heap).
//! Rules enforced here:
//!   1. only pointer-aligned offsets are tested,
//!   2. the scan window is bounded by an explicit cap (default 0x1000),
//!   3. the window never crosses the containing readable region,
//!   4. every tested offset is recorded,
//!   5. a readable pointer is never called a match without a predicate.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeAddress;

/// Maximum object scan window (absolute fallback cap per the Phase 3C spec).
pub const MAX_OBJECT_SCAN_SPAN: u64 = 0x1000;

/// A recorded check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

impl Check {
    pub fn new(name: &str, passed: bool, detail: String) -> Self {
        Check {
            name: name.to_string(),
            passed,
            detail,
        }
    }
}

/// Bounds of the AIR module (validated at attach time).
#[derive(Debug, Clone, Copy)]
pub struct ModuleBounds {
    pub base: u64,
    pub size: u64,
}

impl ModuleBounds {
    pub fn contains(&self, addr: u64, len: u64) -> bool {
        match (addr.checked_add(len), self.base.checked_add(self.size)) {
            (Some(end), Some(module_end)) => addr >= self.base && end <= module_end,
            _ => false,
        }
    }
}

/// Validate a candidate object pointer: canonical, aligned, readable, and its
/// vtable pointer readable (+ inside the module when `require_vtable_in_module`).
pub fn validate_object(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    obj: RuntimeAddress,
    require_vtable_in_module: bool,
) -> (Vec<Check>, bool) {
    let obj = obj.get();
    let mut checks = Vec::new();
    let canonical = obj != 0 && obj <= 0x7FFF_FFFF_FFFF;
    checks.push(Check::new("canonical_x64_user", canonical, hex64(obj)));
    let aligned = obj.is_multiple_of(8);
    checks.push(Check::new("pointer_aligned", aligned, hex64(obj)));
    let readable = canonical && aligned && mem.is_readable_span(obj, 8);
    checks.push(Check::new(
        "object_readable",
        readable,
        format!("{}..+8", hex64(obj)),
    ));
    if !(canonical && aligned && readable) {
        return (checks, false);
    }
    let vt = match mem.read_u64(obj) {
        Ok(v) => v,
        Err(e) => {
            checks.push(Check::new("read_vtable", false, e.to_string()));
            return (checks, false);
        }
    };
    checks.push(Check::new("vtable_non_null", vt != 0, hex64(vt)));
    let vt_canonical = vt != 0 && vt <= 0x7FFF_FFFF_FFFF;
    checks.push(Check::new("vtable_canonical", vt_canonical, hex64(vt)));
    let vt_readable = vt_canonical && mem.is_readable_span(vt, 8);
    checks.push(Check::new(
        "vtable_page_readable",
        vt_readable,
        format!("{}..+8", hex64(vt)),
    ));
    let in_module = bounds.contains(vt, 8);
    if require_vtable_in_module {
        checks.push(Check::new(
            "vtable_in_module",
            in_module,
            format!(
                "{} in [{}, +0x{:X})",
                hex64(vt),
                hex64(bounds.base),
                bounds.size
            ),
        ));
    }
    let ok = canonical
        && aligned
        && readable
        && vt != 0
        && vt_canonical
        && vt_readable
        && (!require_vtable_in_module || in_module);
    (checks, ok)
}

/// A result of a bounded pointer-aligned scan over a validated object window.
#[derive(Debug, Clone)]
pub struct ScanHit {
    pub offset: u64,
    pub observed: u64,
}

/// Scan `[obj, obj + span_cap)` (clamped to the readable region) for
/// pointer-aligned values matching `pred`. Every tested offset is recorded in
/// `tested_offsets`. Never scans outside a readable region.
pub fn bounded_scan_fields(
    mem: &mut dyn LiveMemory,
    obj: RuntimeAddress,
    span_cap: u64,
    pred: &mut dyn FnMut(u64) -> bool,
) -> (Vec<ScanHit>, Vec<u64>) {
    let obj = obj.get();
    let mut hits = Vec::new();
    let mut tested = Vec::new();
    let cap = span_cap.min(MAX_OBJECT_SCAN_SPAN);
    // Clamp to the readable region containing `obj`.
    let Some(region) = mem.region_at(obj) else {
        return (hits, tested);
    };
    if !region.readable || region.guard {
        return (hits, tested);
    }
    let region_end = region.base.saturating_add(region.size);
    let window_end = obj.saturating_add(cap).min(region_end);
    let mut off = 0u64;
    while off + 8 <= window_end - obj {
        let addr = obj + off;
        if let Ok(v) = mem.read_u64(addr) {
            tested.push(off);
            if pred(v) {
                hits.push(ScanHit {
                    offset: off,
                    observed: v,
                });
            }
        }
        off += 8;
    }
    (hits, tested)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;

    fn world() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(8 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x4000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn validate_object_accepts_wellformed() {
        let (mut m, b) = world();
        // Object at 0x7000_0000_0000 with vtable inside AIR.
        m.write_u64(0x0000_7000_0000_0000, AIR_BASE + 0x1000);
        let (checks, ok) =
            validate_object(&mut m, &b, RuntimeAddress::new(0x0000_7000_0000_0000), true);
        assert!(ok, "{checks:?}");
    }

    #[test]
    fn validate_object_rejects_garbage() {
        let (mut m, b) = world();
        m.write_u64(0x0000_7000_0000_1000, 0x4141_4141_4141_4141); // non-canonical vtable
        let (checks, ok) =
            validate_object(&mut m, &b, RuntimeAddress::new(0x0000_7000_0000_1000), true);
        assert!(!ok);
        assert!(checks
            .iter()
            .any(|c| c.name == "vtable_canonical" && !c.passed));
    }

    #[test]
    fn bounded_scan_finds_pointer_values_only_aligned() {
        let (mut m, _) = world();
        let base = 0x0000_7000_0000_2000;
        m.write_u64(base, 0xDEAD_BEEF_0000_0001);
        m.write_u64(base + 0x08, 0x1234_5678_9ABC_DEF0); // unaligned value, still aligned slot
        m.write_u64(base + 0x10, 0x0000_0000_0000_0055); // small -> predicate
        m.write_u64(base + 0x18, 0x0000_0000_0000_0055);
        m.write_u64(base + 0x20, 0xFFFF_FFFF_FFFF_FFFF);
        let (hits, tested) =
            bounded_scan_fields(&mut m, RuntimeAddress::new(base), 0x100, &mut |v| v == 0x55);
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|h| h.offset % 8 == 0));
        assert!(tested.len() >= 8);
    }

    #[test]
    fn bounded_scan_clamps_to_region() {
        let (mut m, _) = world();
        // Region is 0x4000 bytes; a 0x1000 window starting at base+0x3000 would
        // cross the end -> window clamps to region end.
        let base = 0x0000_7000_0000_0000 + 0x3000;
        let (hits, tested) =
            bounded_scan_fields(&mut m, RuntimeAddress::new(base), 0x1000, &mut |_| true);
        let _ = hits;
        assert!(tested.len() <= 0x1000 / 8);
    }

    #[test]
    fn zero_span_is_safe() {
        let (mut m, _) = world();
        let (hits, tested) = bounded_scan_fields(
            &mut m,
            RuntimeAddress::new(0x0000_7000_0000_3000),
            0,
            &mut |_| true,
        );
        assert!(hits.is_empty());
        assert!(tested.is_empty());
    }
}
