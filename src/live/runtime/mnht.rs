//! Phase 3C.2: current-build MultinameTraitsHashtable model and bounded validation.
//!
//! Static analysis of the installed Adobe AIR build repins PoolObject's primary
//! class registry to `m_loadedTraits = *[Q + 0xF8]`. Its constructor at AIR RVA
//! 0x0013C148 establishes a wrapped layout:
//!
//! ```text
//! MultinameTraitsHashtable object:
//!   +0x00 vtable
//!   +0x08 backing Quad-container pointer
//!   +0x10 size (u32 occupied-entry count)
//!   +0x14 numQuads (u32 power-of-two capacity)
//!
//! backing Quad-container:
//!   +0x00 vtable
//!   +0x08 numQuads/capacity
//!   +0x10 first Quad<Traits*>
//!
//! Quad<Traits*> on x64 (stride 0x20):
//!   +0x00 name Stringp          (NULL => empty slot)
//!   +0x08 Namespacep            (may be NULL)
//!   +0x10 Traits* value
//!   +0x18 apisAndMultiNS        (API-version / multi-namespace metadata)
//! ```
//!
//! The current-layout path is preferred and independently checks the backing
//! capacity mirror. Historical direct-m_quads layouts remain available only as
//! bounded fallback/provenance support. `occupied == size` remains mandatory
//! for promotion to a strong candidate.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeStringAddress;
use crate::live::runtime::probe::Check;
use crate::live::runtime::strings::read_runtime_string;

/// x64 `Quad<Traits*>` stride.
pub const QUAD_STRIDE: u64 = 0x20;
/// Quad word offsets (historical candidate semantics until live validation).
pub const QUAD_NAME_OFFSET: u64 = 0x00;
pub const QUAD_NAMESPACE_OFFSET: u64 = 0x08;
pub const QUAD_TRAITS_OFFSET: u64 = 0x10;
pub const QUAD_METADATA_OFFSET: u64 = 0x18;

/// Hard safety cap for `numQuads` (checked multiplication before allocation
/// or traversal).
pub const MAX_MNHT_QUADS: u64 = 16384;
/// Maximum bounded header probe window (bytes).
pub const MAX_HEADER_PROBE: u64 = 0x80;
/// Maximum Quad entries sampled during candidate scoring.
pub const MAX_SAMPLE_QUADS: u64 = 32;
/// Current-build MultinameTraitsHashtable object layout.
pub const CURRENT_STORAGE_PTR_OFFSET: u64 = 0x08;
pub const CURRENT_SIZE_OFFSET: u64 = 0x10;
pub const CURRENT_NUM_QUADS_OFFSET: u64 = 0x14;
pub const CURRENT_STORAGE_CAPACITY_OFFSET: u64 = 0x08;
pub const CURRENT_STORAGE_QUADS_OFFSET: u64 = 0x10;

/// Historical direct-`m_quads` offsets retained as a bounded fallback.
pub const CANDIDATE_M_QUADS_OFFSETS: [u64; 7] = [0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30];

/// Maximum distance (bytes) of a `size`/`numQuads` u32 pair from the tested
/// `m_quads` offset.
pub const PAIR_WINDOW: u64 = 0x20;

// ── Generic HeapHashtable diagnostic (NOT the namedTraits container) ────────

/// Generic `HeapHashtable` model, retained *only* for the probe command's
/// old-model diagnostic (Phase 3C.1 §2/§5). It must never be used to decode
/// `PoolObject::namedTraits`.
#[derive(Debug, Clone)]
pub struct GenericHeapHashtable {
    pub entries_buffer: u64,
    pub size: u64,
    pub capacity: u64,
}

impl GenericHeapHashtable {
    /// Interpretation sanity: entries non-null, size/capacity bounded. Used
    /// to show *why* the old generic reading is rejected for namedTraits.
    pub fn sane(&self) -> (bool, String) {
        let entries_ok = self.entries_buffer != 0 && self.entries_buffer <= 0x7FFF_FFFF_FFFF;
        let size_ok = self.size <= MAX_MNHT_QUADS;
        let capacity_ok = self.capacity <= MAX_MNHT_QUADS;
        if !entries_ok {
            return (
                false,
                format!(
                    "entries 0x{:X} is not a canonical pointer",
                    self.entries_buffer
                ),
            );
        }
        if !size_ok {
            return (
                false,
                format!(
                    "size {size} exceeds the plausible cap {MAX_MNHT_QUADS}",
                    size = self.size
                ),
            );
        }
        if !capacity_ok {
            return (
                false,
                format!(
                    "capacity {} exceeds the plausible cap {MAX_MNHT_QUADS}",
                    self.capacity
                ),
            );
        }
        (true, String::new())
    }
}

/// Read the generic HeapHashtable header layout (`+0x8` entries, `+0x10`
/// low u32 size, `+0x14` low u32 capacity) — the *old* Phase 3C model.
pub fn read_generic_heap_hashtable(
    mem: &mut dyn LiveMemory,
    table: u64,
) -> Result<GenericHeapHashtable, LiveError> {
    if !mem.is_readable_span(table, 0x18) {
        return Err(LiveError::Other(format!(
            "generic hashtable header 0x{table:x}+0x18 not readable"
        )));
    }
    let entries = mem.read_u64(table + 0x08)?;
    let size = mem.read_u64(table + 0x10)? & 0xFFFF_FFFF;
    let capacity = mem.read_u64(table + 0x14)? & 0xFFFF_FFFF;
    Ok(GenericHeapHashtable {
        entries_buffer: entries,
        size,
        capacity,
    })
}

// ── Header window ────────────────────────────────────────────────────────────

/// One header word with both the full qword and its two u32 halves (the probe
/// must record full qwords before interpreting overlapping u32 fields).
#[derive(Debug, Clone)]
pub struct HeaderWord {
    pub offset: u64,
    pub qword: u64,
    pub low32: u32,
    pub high32: u32,
}

/// Read the bounded `MAX_HEADER_PROBE` (0x80) window at `addr`, aligned qword
/// by qword. Refuses to dump anything outside the window.
pub fn read_header_window(
    mem: &mut dyn LiveMemory,
    addr: u64,
) -> Result<Vec<HeaderWord>, LiveError> {
    if addr == 0 || !addr.is_multiple_of(8) {
        return Err(LiveError::Other(format!(
            "header address 0x{addr:x} not 8-aligned"
        )));
    }
    if !mem.is_readable_span(addr, MAX_HEADER_PROBE as usize) {
        return Err(LiveError::Other(format!(
            "header window 0x{addr:x}+0x{MAX_HEADER_PROBE:X} not fully readable"
        )));
    }
    let mut out = Vec::with_capacity((MAX_HEADER_PROBE / 8) as usize);
    for off in (0..MAX_HEADER_PROBE).step_by(8) {
        let q = mem.read_u64(addr + off)?;
        out.push(HeaderWord {
            offset: off,
            qword: q,
            low32: (q & 0xFFFF_FFFF) as u32,
            high32: (q >> 32) as u32,
        });
    }
    Ok(out)
}

// ── Quad model ───────────────────────────────────────────────────────────────

/// One direct `Quad<Traits*>` record (four machine words on x64).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quad {
    /// Stringp key; `0` marks an empty slot.
    pub name: u64,
    /// Namespacep (may be null).
    pub namespace: u64,
    /// Traits* value.
    pub traits: u64,
    /// API-version / multi-namespace metadata (never called collision flags).
    pub apis_and_multi_ns: u64,
}

/// Read Quad `index` from the direct `m_quads` array (checked arithmetic).
pub fn read_quad(mem: &mut dyn LiveMemory, quads_base: u64, index: u64) -> Result<Quad, LiveError> {
    let slot = quads_base
        .checked_add(
            index
                .checked_mul(QUAD_STRIDE)
                .ok_or_else(|| LiveError::Other("quad index overflow".into()))?,
        )
        .ok_or_else(|| LiveError::Other("quad slot address overflow".into()))?;
    if !mem.is_readable_span(slot, QUAD_STRIDE as usize) {
        return Err(LiveError::Other(format!(
            "quad slot 0x{slot:x}+0x{QUAD_STRIDE:X} not readable"
        )));
    }
    Ok(Quad {
        name: mem.read_u64(slot + QUAD_NAME_OFFSET)?,
        namespace: mem.read_u64(slot + QUAD_NAMESPACE_OFFSET)?,
        traits: mem.read_u64(slot + QUAD_TRAITS_OFFSET)?,
        apis_and_multi_ns: mem.read_u64(slot + QUAD_METADATA_OFFSET)?,
    })
}

/// Whether a pointer is a canonical x64 user-mode pointer (8-aligned).
pub fn is_canonical_ptr(v: u64) -> bool {
    v != 0 && v <= 0x7FFF_FFFF_FFFF && v.is_multiple_of(8)
}

// ── Layout candidates ────────────────────────────────────────────────────────

/// A tested `(m_quads_offset, size_offset, num_quads_offset)` combination.
#[derive(Debug, Clone)]
pub struct LayoutCandidate {
    pub m_quads_offset: u64,
    pub size_offset: u64,
    pub num_quads_offset: u64,
    pub m_quads: u64,
    pub size: u64,
    pub num_quads: u64,
    /// Number of passed checks (accepted candidates only).
    pub score: usize,
    /// `true` when the header arithmetic invariants all hold.
    pub accepted: bool,
    pub checks: Vec<Check>,
    /// Reasons this combination was rejected (accepted candidates list these
    /// only for the non-mandatory sample checks).
    pub rejection_reasons: Vec<String>,
}

impl LayoutCandidate {
    /// Mandatory header invariants per Phase 3C.1 §9.
    pub fn header_invariants_pass(&self) -> bool {
        self.checks
            .iter()
            .filter(|c| {
                matches!(
                    c.name.as_str(),
                    "num_quads_power_of_two"
                        | "num_quads_bounded"
                        | "size_lte_num_quads"
                        | "quad_span_no_overflow"
                        | "quad_array_readable"
                )
            })
            .all(|c| c.passed)
    }
}

/// Enumerate and score plausible MultinameHashtable layouts for `table`.
///
/// The current AIR build's wrapped layout is evaluated first. Its `+0x08`
/// field points to a GC backing container and the actual Quad array begins at
/// `backing + 0x10`. Historical direct-pointer layouts are then evaluated as a
/// bounded fallback so older evidence remains reproducible.
pub fn score_candidate_layouts(mem: &mut dyn LiveMemory, table: u64) -> Vec<LayoutCandidate> {
    let mut out = Vec::new();
    if table == 0 || !mem.is_readable_span(table, MAX_HEADER_PROBE as usize) {
        return out;
    }

    // Phase 3C.2 current-build layout recovered from AIR code:
    //   table+08 -> backing object
    //   table+10 -> size u32
    //   table+14 -> numQuads u32
    //   backing+08 -> mirrored capacity
    //   backing+10 -> first 0x20-byte Quad
    if let Ok(storage) = mem.read_u64(table + CURRENT_STORAGE_PTR_OFFSET) {
        if is_canonical_ptr(storage) && mem.is_readable_span(storage, 0x10) {
            let size = mem
                .read_u64(table + CURRENT_SIZE_OFFSET)
                .map(|q| q & 0xFFFF_FFFF)
                .unwrap_or(u64::MAX);
            let num_quads = mem
                .read_u64(table + CURRENT_NUM_QUADS_OFFSET)
                .map(|q| q & 0xFFFF_FFFF)
                .unwrap_or(u64::MAX);
            if size != u64::MAX && num_quads != u64::MAX {
                if let Some(quads) = storage.checked_add(CURRENT_STORAGE_QUADS_OFFSET) {
                    let mut cand = evaluate_candidate(
                        mem,
                        CURRENT_STORAGE_PTR_OFFSET,
                        CURRENT_SIZE_OFFSET,
                        quads,
                        size,
                        num_quads,
                    );
                    cand.checks.push(Check::new(
                        "current_wrapped_storage",
                        true,
                        format!(
                            "table+0x{CURRENT_STORAGE_PTR_OFFSET:X}={} -> quads at +0x{CURRENT_STORAGE_QUADS_OFFSET:X} ({})",
                            hex64(storage),
                            hex64(quads)
                        ),
                    ));
                    let storage_capacity = mem
                        .read_u64(storage + CURRENT_STORAGE_CAPACITY_OFFSET)
                        .map(|q| q & 0xFFFF_FFFF)
                        .unwrap_or(u64::MAX);
                    let capacity_match = storage_capacity == num_quads;
                    cand.checks.push(Check::new(
                        "backing_capacity_matches",
                        capacity_match,
                        format!(
                            "backing+0x{CURRENT_STORAGE_CAPACITY_OFFSET:X}={storage_capacity} vs table numQuads={num_quads}"
                        ),
                    ));
                    if !capacity_match {
                        cand.accepted = false;
                        cand.rejection_reasons.push(format!(
                            "backing_capacity_matches: {storage_capacity} != {num_quads}"
                        ));
                    }
                    cand.score = cand.checks.iter().filter(|c| c.passed).count();
                    out.push(cand);
                }
            }
        }
    }

    // Historical direct-m_quads candidate sweep.
    for &mo in &CANDIDATE_M_QUADS_OFFSETS {
        let Ok(m_quads) = mem.read_u64(table + mo) else {
            continue;
        };
        if !is_canonical_ptr(m_quads) || !mem.is_readable_span(m_quads, 8) {
            continue;
        }
        let lo = mo.saturating_sub(PAIR_WINDOW);
        let hi = (mo + PAIR_WINDOW).min(MAX_HEADER_PROBE.saturating_sub(8));
        let mut po = lo - (lo % 4);
        while po + 8 <= MAX_HEADER_PROBE && po <= hi {
            if po < mo + 8 && po + 12 > mo {
                po += 4;
                continue;
            }
            let size = mem
                .read_u64(table + po)
                .map(|q| q & 0xFFFF_FFFF)
                .unwrap_or(u64::MAX);
            let num_quads = mem
                .read_u64(table + po + 4)
                .map(|q| q & 0xFFFF_FFFF)
                .unwrap_or(u64::MAX);
            if size == u64::MAX || num_quads == u64::MAX {
                po += 4;
                continue;
            }
            out.push(evaluate_candidate(mem, mo, po, m_quads, size, num_quads));
            po += 4;
        }
    }
    out
}

fn evaluate_candidate(
    mem: &mut dyn LiveMemory,
    mo: u64,
    po: u64,
    m_quads: u64,
    size: u64,
    num_quads: u64,
) -> LayoutCandidate {
    let mut checks = Vec::new();
    let mut reasons = Vec::new();

    let pow2 = num_quads > 0 && num_quads.is_power_of_two();
    checks.push(Check::new(
        "num_quads_power_of_two",
        pow2,
        format!("numQuads={num_quads} (u32 at +0x{:X})", po + 4),
    ));
    let bounded = num_quads <= MAX_MNHT_QUADS;
    checks.push(Check::new(
        "num_quads_bounded",
        bounded,
        format!("{num_quads} <= {MAX_MNHT_QUADS}"),
    ));
    let lte = size <= num_quads;
    checks.push(Check::new(
        "size_lte_num_quads",
        lte,
        format!("size={size} <= numQuads={num_quads}"),
    ));
    let span = num_quads
        .checked_mul(QUAD_STRIDE)
        .and_then(|b| m_quads.checked_add(b));
    checks.push(Check::new(
        "quad_span_no_overflow",
        span.is_some(),
        format!("{} + {}*0x{QUAD_STRIDE:X}", hex64(m_quads), num_quads),
    ));
    let readable = span.is_some()
        && span
            .map(|end| mem.is_readable_span(m_quads, (end - m_quads) as usize))
            .unwrap_or(false);
    checks.push(Check::new(
        "quad_array_readable",
        readable,
        format!("span [{}..{}]", hex64(m_quads), hex64(span.unwrap_or(0))),
    ));

    let accepted = pow2 && bounded && lte && span.is_some() && readable;
    if !accepted {
        for c in &checks {
            if !c.passed {
                reasons.push(format!("{}: {}", c.name, c.detail));
            }
        }
    } else {
        // Sample-based checks for accepted candidates.
        let mut names_resolved = 0u64;
        let mut traits_readable = 0u64;
        let mut sampled_occupied = 0u64;
        let sample_end = num_quads.min(MAX_SAMPLE_QUADS);
        for i in 0..sample_end {
            let Ok(quad) = read_quad(mem, m_quads, i) else {
                continue;
            };
            if quad.name == 0 {
                continue;
            }
            sampled_occupied += 1;
            if read_runtime_string(mem, RuntimeStringAddress::new(quad.name))
                .map(|s| !s.string.is_empty())
                .unwrap_or(false)
            {
                names_resolved += 1;
            }
            if quad.traits != 0 && mem.is_readable_span(quad.traits, 0x10) {
                traits_readable += 1;
            }
        }
        let name_ok = sampled_occupied == 0 || names_resolved > 0;
        checks.push(Check::new(
            "sample_name_strings",
            name_ok,
            format!("{names_resolved}/{sampled_occupied} sampled occupied names resolved"),
        ));
        let traits_ok = sampled_occupied == 0 || traits_readable > 0;
        checks.push(Check::new(
            "sample_traits_values",
            traits_ok,
            format!("{traits_readable}/{sampled_occupied} sampled Traits pointers readable"),
        ));
        if !name_ok {
            reasons.push("no sampled occupied name resolved as a runtime Stringp".into());
        }
        if !traits_ok {
            reasons.push("no sampled Traits value pointer was readable".into());
        }
    }

    let score = checks.iter().filter(|c| c.passed).count();
    LayoutCandidate {
        m_quads_offset: mo,
        size_offset: po,
        num_quads_offset: po + 4,
        m_quads,
        size,
        num_quads,
        score,
        accepted,
        checks,
        rejection_reasons: reasons,
    }
}

/// Pick the best accepted candidate by score (ties broken by smaller offsets
/// for determinism).
pub fn best_candidate(candidates: &[LayoutCandidate]) -> Option<LayoutCandidate> {
    candidates
        .iter()
        .filter(|c| c.accepted)
        .max_by(|a, b| {
            a.score
                .cmp(&b.score)
                // On equal scores prefer smaller offsets deterministically.
                .then(b.m_quads_offset.cmp(&a.m_quads_offset))
                .then(b.size_offset.cmp(&a.size_offset))
        })
        .cloned()
}

// ── Validated table ──────────────────────────────────────────────────────────

/// A validated MultinameTraitsHashtable for the current process epoch.
#[derive(Debug, Clone)]
pub struct MultinameTraitsTable {
    pub table_address: u64,
    pub m_quads: u64,
    pub size: u64,
    pub num_quads: u64,
    pub m_quads_offset: u64,
    pub size_offset: u64,
    pub num_quads_offset: u64,
    pub quad_stride: u64,
    /// `candidate | strong_candidate`; `confirmed_for_build` is an
    /// aggregate-level status assigned by the probe command after repeated
    /// samples + cross-registry agreement.
    pub status: String,
    pub checks: Vec<Check>,
}

/// Counts over the direct quad array.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuadStats {
    pub scanned: u64,
    pub occupied: u64,
    pub empty: u64,
    pub invalid: u64,
}

/// Bounded scan of the direct quad array counting occupied/empty/invalid
/// slots. `cap` bounds the number of quads examined (e.g. `num_quads`).
pub fn quad_stats(mem: &mut dyn LiveMemory, m_quads: u64, num_quads: u64, cap: u64) -> QuadStats {
    let mut stats = QuadStats::default();
    let end = num_quads.min(cap).min(MAX_MNHT_QUADS);
    for i in 0..end {
        let Ok(quad) = read_quad(mem, m_quads, i) else {
            stats.invalid += 1;
            continue;
        };
        stats.scanned += 1;
        if quad.name == 0 {
            stats.empty += 1;
            continue;
        }
        let name_ok = read_runtime_string(mem, RuntimeStringAddress::new(quad.name))
            .map(|s| !s.string.is_empty())
            .unwrap_or(false);
        if name_ok {
            stats.occupied += 1;
        } else {
            stats.invalid += 1;
        }
    }
    stats
}

/// Turn a best candidate into a validated table. The `occupied == size`
/// invariant (§14) is the strongest live test of the header layout, so it is
/// mandatory for `strong_candidate`.
pub fn validate_table(
    mem: &mut dyn LiveMemory,
    table: u64,
    cand: &LayoutCandidate,
) -> Result<MultinameTraitsTable, LiveError> {
    if !cand.header_invariants_pass() {
        return Err(LiveError::Other(format!(
            "layout candidate (m_quads=0x{:X}, size=+0x{:X}, numQuads=+0x{:X}) failed header invariants",
            cand.m_quads_offset, cand.size_offset, cand.num_quads_offset
        )));
    }
    let mut checks = cand.checks.clone();
    let stats = quad_stats(mem, cand.m_quads, cand.num_quads, cand.num_quads);
    let occupied_eq = stats.occupied == cand.size;
    checks.push(Check::new(
        "occupied_equals_size",
        occupied_eq,
        format!("occupied={} vs header size={}", stats.occupied, cand.size),
    ));
    let strong = occupied_eq
        && stats.invalid == 0
        && checks
            .iter()
            .any(|c| c.name == "sample_name_strings" && c.passed)
        && checks
            .iter()
            .any(|c| c.name == "sample_traits_values" && c.passed);
    Ok(MultinameTraitsTable {
        table_address: table,
        m_quads: cand.m_quads,
        size: cand.size,
        num_quads: cand.num_quads,
        m_quads_offset: cand.m_quads_offset,
        size_offset: cand.size_offset,
        num_quads_offset: cand.num_quads_offset,
        quad_stride: QUAD_STRIDE,
        status: if strong {
            "strong_candidate"
        } else {
            "candidate"
        }
        .to_string(),
        checks,
    })
}

/// Full validation pipeline used by the walker command: score, pick, validate.
pub fn resolve_named_traits(
    mem: &mut dyn LiveMemory,
    named_traits: u64,
) -> Result<MultinameTraitsTable, LiveError> {
    let candidates = score_candidate_layouts(mem, named_traits);
    let best = best_candidate(&candidates).ok_or_else(|| {
        LiveError::Other("no MultinameTraitsHashtable header candidate validated".into())
    })?;
    let table = validate_table(mem, named_traits, &best)?;
    if table.status != "strong_candidate" {
        return Err(LiveError::Other(format!(
            "namedTraits layout only '{status}' (occupied != size or sample checks failed)",
            status = table.status
        )));
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::strings::{STR_BUFFER_OFFSET, STR_FLAGS_OFFSET, STR_LENGTH_OFFSET};

    const NT: u64 = 0x0000_7000_0000_4000;
    const QUADS: u64 = 0x0000_7000_0000_5000;
    const STORAGE: u64 = 0x0000_7000_0000_6000;
    const STR_BASE: u64 = 0x0000_7000_0001_0000;

    fn put_str(m: &mut FakeLiveMemory, base: u64, s: &str) -> u64 {
        let data = base + 0x200;
        m.write_u64(base + STR_LENGTH_OFFSET, s.chars().count() as u64);
        m.write_u64(base + STR_FLAGS_OFFSET, 0);
        m.write_u64(base + STR_BUFFER_OFFSET, data);
        m.write(data, s.as_bytes());
        base
    }

    fn world() -> FakeLiveMemory {
        let mut m = FakeLiveMemory::new(8 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x20000);
        m
    }

    /// Build a canonical MNHT: m_quads at +0x10 (full qword), size u32 at
    /// +0x18, numQuads u32 at +0x1C. `entries` names are placed at
    /// STR_BASE + i*0x40 and their quads at QUADS + i*0x20.
    fn build_mnht(m: &mut FakeLiveMemory, names: &[&str], num_quads: u64) {
        m.write_u64(NT + 0x10, QUADS);
        m.write_u32(NT + 0x18, names.len() as u32);
        m.write_u32(NT + 0x1C, num_quads as u32);
        for (i, name) in names.iter().enumerate() {
            let strp = STR_BASE + (i as u64) * 0x40;
            put_str(m, strp, name);
            let slot = QUADS + (i as u64) * QUAD_STRIDE;
            m.write_u64(slot + QUAD_NAME_OFFSET, strp);
            m.write_u64(slot + QUAD_NAMESPACE_OFFSET, 0);
            m.write_u64(
                slot + QUAD_TRAITS_OFFSET,
                0x0000_7000_0000_9000 + (i as u64) * 0x100,
            );
            m.write_u64(slot + QUAD_METADATA_OFFSET, 0);
        }
    }

    /// Build the current AIR layout recovered from static disassembly:
    /// table+0x08 -> backing, table+0x10 size, table+0x14 capacity,
    /// backing+0x08 capacity mirror, backing+0x10 first Quad.
    fn build_wrapped_mnht(m: &mut FakeLiveMemory, names: &[&str], num_quads: u64) {
        m.write_u64(NT, 0x0000_7000_0000_7000); // table vtable placeholder
        m.write_u64(NT + CURRENT_STORAGE_PTR_OFFSET, STORAGE);
        m.write_u32(NT + CURRENT_SIZE_OFFSET, names.len() as u32);
        m.write_u32(NT + CURRENT_NUM_QUADS_OFFSET, num_quads as u32);
        m.write_u64(STORAGE, 0x0000_7000_0000_7100); // backing vtable placeholder
        m.write_u32(STORAGE + CURRENT_STORAGE_CAPACITY_OFFSET, num_quads as u32);
        for (i, name) in names.iter().enumerate() {
            let strp = STR_BASE + (i as u64) * 0x40;
            put_str(m, strp, name);
            let slot = STORAGE + CURRENT_STORAGE_QUADS_OFFSET + (i as u64) * QUAD_STRIDE;
            m.write_u64(slot + QUAD_NAME_OFFSET, strp);
            m.write_u64(slot + QUAD_NAMESPACE_OFFSET, 0);
            m.write_u64(
                slot + QUAD_TRAITS_OFFSET,
                0x0000_7000_0000_9000 + (i as u64) * 0x100,
            );
            m.write_u64(slot + QUAD_METADATA_OFFSET, 0);
        }
    }

    #[test]
    fn current_wrapped_layout_recognized_and_resolves() {
        let mut m = world();
        build_wrapped_mnht(&mut m, &["Entity", "GameType", "Object"], 4);
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).expect("current wrapped candidate");
        assert_eq!(best.m_quads_offset, CURRENT_STORAGE_PTR_OFFSET);
        assert_eq!(best.size_offset, CURRENT_SIZE_OFFSET);
        assert_eq!(best.num_quads_offset, CURRENT_NUM_QUADS_OFFSET);
        assert_eq!(best.m_quads, STORAGE + CURRENT_STORAGE_QUADS_OFFSET);
        assert!(best.accepted);
        assert!(best
            .checks
            .iter()
            .any(|c| c.name == "current_wrapped_storage" && c.passed));
        assert!(best
            .checks
            .iter()
            .any(|c| c.name == "backing_capacity_matches" && c.passed));

        let table = resolve_named_traits(&mut m, NT).expect("wrapped layout resolves");
        assert_eq!(table.status, "strong_candidate");
        assert_eq!(table.size, 3);
        assert_eq!(table.num_quads, 4);
        assert_eq!(table.m_quads, STORAGE + CURRENT_STORAGE_QUADS_OFFSET);
    }

    #[test]
    fn current_wrapped_layout_rejects_capacity_mismatch() {
        let mut m = world();
        build_wrapped_mnht(&mut m, &["Entity", "Object"], 4);
        m.write_u32(STORAGE + CURRENT_STORAGE_CAPACITY_OFFSET, 8);
        let cands = score_candidate_layouts(&mut m, NT);
        let current = cands
            .iter()
            .find(|c| c.m_quads == STORAGE + CURRENT_STORAGE_QUADS_OFFSET)
            .expect("current wrapped candidate must be recorded");
        assert!(!current.accepted);
        assert!(current
            .checks
            .iter()
            .any(|c| c.name == "backing_capacity_matches" && !c.passed));
    }

    #[test]
    fn historical_direct_layout_recognized() {
        let mut m = world();
        build_mnht(&mut m, &["Entity", "GameType"], 4);
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).expect("best candidate");
        assert_eq!(best.m_quads_offset, 0x10);
        assert_eq!(best.size_offset, 0x18);
        assert_eq!(best.num_quads_offset, 0x1C);
        assert!(best.header_invariants_pass());
    }

    #[test]
    fn header_prefix_at_zero() {
        let mut m = world();
        build_mnht(&mut m, &["Object"], 2);
        // Rewrite: m_quads at +0x00.
        m.write_u64(NT, QUADS);
        m.write_u32(NT + 0x08, 1);
        m.write_u32(NT + 0x0C, 2);
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).expect("best candidate");
        assert_eq!(best.m_quads_offset, 0x00);
        assert_eq!(best.size_offset, 0x08);
        assert_eq!(best.num_quads_offset, 0x0C);
    }

    #[test]
    fn header_prefix_at_eight() {
        let mut m = world();
        build_mnht(&mut m, &["Object"], 2);
        m.write_u64(NT + 0x08, QUADS);
        m.write_u32(NT + 0x10, 1);
        m.write_u32(NT + 0x14, 2);
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).expect("best candidate");
        assert_eq!(best.m_quads_offset, 0x08);
    }

    #[test]
    fn overlapping_u32_halves_not_read_as_size_capacity() {
        // Regression for the live failure shape (Phase 3C.1 §4/§32):
        //   +0x10 low32 = 0x91B75040  (would look like a huge "size")
        //   +0x14 low32 = 0x00000590  (would look like a small "capacity")
        // The full qword at +0x10 is a canonical pointer, so the pair at
        // +0x10/+0x14 must be REJECTED (0x590 is not a power of two and the
        // low half is part of the pointer), and the correct layout (m_quads
        // at +0x10, pair at +0x18/+0x1C) must win.
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        // The full qword at +0x10 is already QUADS (canonical); simulate the
        // observed low32/high32 halves explicitly.
        assert_eq!(m.read_u64(NT + 0x10).unwrap(), QUADS);
        let low32 = (QUADS & 0xFFFF_FFFF) as u32;
        let high32 = (QUADS >> 32) as u32;
        assert_eq!((high32 as u64) << 32 | low32 as u64, QUADS);

        let cands = score_candidate_layouts(&mut m, NT);
        // No accepted candidate may use +0x10/+0x14 as its pair.
        assert!(
            cands
                .iter()
                .filter(|c| c.accepted)
                .all(|c| c.size_offset != 0x10 && c.num_quads_offset != 0x14),
            "overlapping-halves pair must be rejected"
        );
        let best = best_candidate(&cands).expect("best candidate");
        assert_eq!(best.m_quads_offset, 0x10);
        assert_eq!(best.size_offset, 0x18);
        assert_eq!(best.num_quads_offset, 0x1C);
    }

    #[test]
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
    fn wrong_generic_heap_hashtable_interpretation_rejected() {
        // §32: the generic HeapHashtable reader must fail the sanity checks on
        // an MNHT-shaped header (+0x10 full qword pointer, +0x18/+0x1C pair).
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        let generic = read_generic_heap_hashtable(&mut m, NT).unwrap();
        // +0x8 of the MNHT header is never written, so the generic "entries"
        // slot reads 0 -- not a canonical pointer => not sane.
        assert_eq!(generic.entries_buffer, 0);
        let (sane, reason) = generic.sane();
        assert!(!sane);
        assert!(!reason.is_empty());
    }

    #[test]
    fn multiple_candidate_layouts_ambiguous() {
        let mut m = world();
        // A second readable pointer at +0x00 and a coherent pair near it
        // produces two accepted candidates.
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u64(NT, QUADS);
        m.write_u32(NT + 0x08, 1);
        m.write_u32(NT + 0x0C, 4);
        let cands = score_candidate_layouts(&mut m, NT);
        let accepted: Vec<_> = cands.iter().filter(|c| c.accepted).collect();
        assert!(accepted.len() >= 2, "expected multiple accepted candidates");
    }

    #[test]
    fn unique_layout_validates_to_table() {
        let mut m = world();
        build_mnht(&mut m, &["Entity", "GameType", "Object"], 4);
        let table = resolve_named_traits(&mut m, NT).unwrap();
        assert_eq!(table.status, "strong_candidate");
        assert_eq!(table.size, 3);
        assert_eq!(table.num_quads, 4);
        assert_eq!(table.m_quads_offset, 0x10);
    }

    #[test]
    fn size_gt_num_quads_rejected() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u32(NT + 0x18, 8); // size 8 > numQuads 4
        let cands = score_candidate_layouts(&mut m, NT);
        assert!(best_candidate(&cands).is_none());
    }

    #[test]
    fn num_quads_non_power_of_two_rejected() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u32(NT + 0x1C, 6); // 6 is not a power of two
        let cands = score_candidate_layouts(&mut m, NT);
        assert!(best_candidate(&cands).is_none());
    }

    #[test]
    fn num_quads_exceeds_cap_rejected() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u32(NT + 0x1C, (MAX_MNHT_QUADS + 1) as u32);
        let cands = score_candidate_layouts(&mut m, NT);
        assert!(best_candidate(&cands).is_none());
    }

    #[test]
    fn array_span_overflow_rejected() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u64(NT + 0x10, u64::MAX - 8); // m_quads near the address ceiling
        let cands = score_candidate_layouts(&mut m, NT);
        assert!(best_candidate(&cands).is_none());
    }

    #[test]
    fn array_unreadable_rejected() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        m.write_u64(NT + 0x10, 0x0000_7000_00FF_0000); // unmapped
        let cands = score_candidate_layouts(&mut m, NT);
        assert!(best_candidate(&cands).is_none());
    }

    #[test]
    fn empty_quad_name_skipped_in_stats() {
        let mut m = world();
        build_mnht(&mut m, &["Entity", "GameType", "Object", "Player"], 4);
        // Leave quad index 1 empty (name = 0); quads 0,2,3 stay occupied.
        m.write_u64(QUADS + QUAD_STRIDE + QUAD_NAME_OFFSET, 0);
        let stats = quad_stats(&mut m, QUADS, 4, 4);
        assert_eq!(stats.occupied, 3);
        assert_eq!(stats.empty, 1);
        // occupied (3) != header size (4) => not strong.
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).unwrap();
        let table = validate_table(&mut m, NT, &best).unwrap();
        assert_eq!(table.status, "candidate");
    }

    #[test]
    fn occupied_count_equals_size() {
        let mut m = world();
        build_mnht(&mut m, &["Entity", "GameType", "Object"], 4);
        let cands = score_candidate_layouts(&mut m, NT);
        let best = best_candidate(&cands).unwrap();
        let table = validate_table(&mut m, NT, &best).unwrap();
        assert_eq!(table.status, "strong_candidate");
    }

    #[test]
    fn direct_stringp_key_resolved_in_quads() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 2);
        let q = read_quad(&mut m, QUADS, 0).unwrap();
        assert!(q.name != 0);
        let s = read_runtime_string(&mut m, RuntimeStringAddress::new(q.name)).unwrap();
        assert_eq!(s.string, "Entity");
    }

    #[test]
    fn header_probe_records_qword_and_u32_views() {
        let mut m = world();
        build_mnht(&mut m, &["Entity"], 4);
        let words = read_header_window(&mut m, NT).unwrap();
        assert_eq!(words.len() as u64, MAX_HEADER_PROBE / 8);
        let w10 = words.iter().find(|w| w.offset == 0x10).unwrap();
        assert_eq!(w10.qword, QUADS);
        assert_eq!((w10.high32 as u64) << 32 | w10.low32 as u64, QUADS);
    }

    #[test]
    fn rejects_unreadable_header_window() {
        let mut m = world();
        assert!(read_header_window(&mut m, 0x0000_7000_00FF_0000).is_err());
    }

    #[test]
    fn budget_exhaustion_surfaces_error() {
        let mut m = FakeLiveMemory::new(64);
        m.add_rw(NT, 0x80);
        // Reads beyond the 64-byte budget fail; scoring must not panic.
        let cands = score_candidate_layouts(&mut m, NT);
        // May or may not find candidates, but must terminate cleanly.
        let _ = cands;
    }
}
