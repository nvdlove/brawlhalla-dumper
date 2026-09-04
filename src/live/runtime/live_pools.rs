//! Phase 3C.2: bounded AvmCore live-pool enumeration.
//!
//! Current exact-known AIR static disassembly proves:
//! - PoolObject ctor RVA 0xFCCBC ends by calling RVA 0xB6290 with
//!   `rcx = AvmCore*`, `rdx = PoolObject*`.
//! - RVA 0xB6290 inserts a node at `AvmCore + 0x78`.
//! - LivePoolNode +0x38 is `next` and +0x40 is a GCWeakRef*.
//! - The weak-ref accessor RVA 0x1A6A64 stores the referent at weak-ref +0x00.
//!
//! The walker is read-only, cycle-bounded, and validates each PoolObject before
//! interpreting its current-build `m_loadedTraits` registry.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::runtime::address::{RuntimeAddress, RuntimeStringAddress};
use crate::live::runtime::mnht::{
    is_canonical_ptr, read_quad, resolve_named_traits, MultinameTraitsTable,
    CURRENT_NUM_QUADS_OFFSET, CURRENT_SIZE_OFFSET, CURRENT_STORAGE_CAPACITY_OFFSET,
    CURRENT_STORAGE_PTR_OFFSET, CURRENT_STORAGE_QUADS_OFFSET, MAX_MNHT_QUADS, QUAD_STRIDE,
};
use crate::live::runtime::pool::{
    pool_registry_field, Q_CACHED_TRAITS_OFFSET, Q_LOADED_TRAITS_OFFSET,
};
use crate::live::runtime::probe::{validate_object, ModuleBounds};
use crate::live::runtime::strings::read_runtime_string;
use std::collections::{BTreeSet, HashSet};

pub const AVMCORE_LIVE_POOLS_OFFSET: u64 = 0x78;
pub const LIVE_POOL_NODE_NEXT_OFFSET: u64 = 0x38;
pub const LIVE_POOL_NODE_WEAKREF_OFFSET: u64 = 0x40;
pub const WEAKREF_REFERENT_OFFSET: u64 = 0x00;
pub const LIVE_POOL_NODE_MIN_SIZE: usize = 0x48;
pub const MAX_LIVE_POOLS: usize = 1024;
pub const MAX_POOL_NAME_SAMPLE: usize = 24;

fn resolve_current_wrapped_fast(
    mem: &mut dyn LiveMemory,
    table_p: u64,
) -> Option<MultinameTraitsTable> {
    if !is_canonical_ptr(table_p) || !mem.is_readable_span(table_p, 0x18) {
        return None;
    }
    let storage = mem.read_u64(table_p + CURRENT_STORAGE_PTR_OFFSET).ok()?;
    let packed = mem.read_u64(table_p + CURRENT_SIZE_OFFSET).ok()?;
    let size = packed & 0xFFFF_FFFF;
    let num_quads = (packed >> 32) & 0xFFFF_FFFF;
    if !is_canonical_ptr(storage)
        || num_quads == 0
        || !num_quads.is_power_of_two()
        || size > num_quads
        || num_quads > MAX_MNHT_QUADS
        || !mem.is_readable_span(storage, 0x10)
    {
        return None;
    }
    let backing_capacity = mem
        .read_u64(storage + CURRENT_STORAGE_CAPACITY_OFFSET)
        .ok()?
        & 0xFFFF_FFFF;
    if backing_capacity != num_quads {
        return None;
    }
    let m_quads = storage.checked_add(CURRENT_STORAGE_QUADS_OFFSET)?;
    if !is_canonical_ptr(m_quads) {
        return None;
    }
    Some(MultinameTraitsTable {
        table_address: table_p,
        m_quads,
        size,
        num_quads,
        m_quads_offset: CURRENT_STORAGE_PTR_OFFSET,
        size_offset: CURRENT_SIZE_OFFSET,
        num_quads_offset: CURRENT_NUM_QUADS_OFFSET,
        quad_stride: QUAD_STRIDE,
        status: "strong_candidate".to_string(),
        checks: Vec::new(),
    })
}

#[derive(Debug, Clone)]
pub struct LivePoolEntry {
    pub index: usize,
    pub node: u64,
    pub next: u64,
    pub weak_ref: u64,
    pub pool: u64,
    pub pool_valid: bool,
    pub loaded_traits: Option<u64>,
    pub table_status: Option<String>,
    pub size: Option<u64>,
    pub num_quads: Option<u64>,
    pub valid_names: usize,
    pub invalid_names: usize,
    pub name_sample: Vec<String>,
    pub loaded_target_hits: Vec<String>,
    pub cached_traits: Option<u64>,
    pub cached_table_status: Option<String>,
    pub cached_size: Option<u64>,
    pub cached_num_quads: Option<u64>,
    pub cached_valid_names: usize,
    pub cached_invalid_names: usize,
    pub cached_name_sample: Vec<String>,
    pub cached_target_hits: Vec<String>,
    pub target_hits: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LivePoolWalk {
    pub head: u64,
    pub entries: Vec<LivePoolEntry>,
    pub cycle_detected: bool,
    pub truncated: bool,
}

pub fn walk_live_pools(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    avmcore: u64,
    max_nodes: usize,
    targets: &[&str],
) -> Result<LivePoolWalk, LiveError> {
    if avmcore == 0 || !is_canonical_ptr(avmcore) {
        return Err(LiveError::Other("AvmCore pointer is not canonical".into()));
    }
    let limit = max_nodes.clamp(1, MAX_LIVE_POOLS);
    let head = mem.read_u64(avmcore + AVMCORE_LIVE_POOLS_OFFSET)?;
    if head == 0 {
        return Ok(LivePoolWalk {
            head,
            entries: Vec::new(),
            cycle_detected: false,
            truncated: false,
        });
    }

    let wanted: BTreeSet<&str> = targets.iter().copied().collect();
    let mut seen_nodes = HashSet::new();
    let mut entries = Vec::new();
    let mut node = head;
    let mut cycle_detected = false;

    while node != 0 && entries.len() < limit {
        if !is_canonical_ptr(node) || !mem.is_readable_span(node, LIVE_POOL_NODE_MIN_SIZE) {
            break;
        }
        if !seen_nodes.insert(node) {
            cycle_detected = true;
            break;
        }

        let next = mem.read_u64(node + LIVE_POOL_NODE_NEXT_OFFSET)?;
        let weak_ref = mem.read_u64(node + LIVE_POOL_NODE_WEAKREF_OFFSET)?;
        let pool = if is_canonical_ptr(weak_ref) && mem.is_readable_span(weak_ref, 8) {
            mem.read_u64(weak_ref + WEAKREF_REFERENT_OFFSET)
                .unwrap_or(0)
        } else {
            0
        };

        let mut entry = LivePoolEntry {
            index: entries.len(),
            node,
            next,
            weak_ref,
            pool,
            pool_valid: false,
            loaded_traits: None,
            table_status: None,
            size: None,
            num_quads: None,
            valid_names: 0,
            invalid_names: 0,
            name_sample: Vec::new(),
            loaded_target_hits: Vec::new(),
            cached_traits: None,
            cached_table_status: None,
            cached_size: None,
            cached_num_quads: None,
            cached_valid_names: 0,
            cached_invalid_names: 0,
            cached_name_sample: Vec::new(),
            cached_target_hits: Vec::new(),
            target_hits: Vec::new(),
        };

        if is_canonical_ptr(pool) && mem.is_readable_span(pool, 0x1A0) {
            let (_, pool_valid) = validate_object(mem, bounds, RuntimeAddress::new(pool), true);
            entry.pool_valid = pool_valid;
            if pool_valid {
                if let Ok(Some(table_p)) = pool_registry_field(mem, pool, Q_LOADED_TRAITS_OFFSET) {
                    entry.loaded_traits = Some(table_p);
                    let table = if let Some(table) = resolve_current_wrapped_fast(mem, table_p) {
                        Some(table)
                    } else {
                        resolve_named_traits(mem, table_p).ok()
                    };
                    if let Some(table) = table {
                        entry.table_status = Some(table.status.to_string());
                        entry.size = Some(table.size);
                        entry.num_quads = Some(table.num_quads);
                        let end = table.num_quads.min(MAX_MNHT_QUADS);
                        let mut hits = BTreeSet::new();
                        for i in 0..end {
                            let Ok(quad) = read_quad(mem, table.m_quads, i) else {
                                entry.invalid_names += 1;
                                continue;
                            };
                            if quad.name == 0 {
                                continue;
                            }
                            match read_runtime_string(mem, RuntimeStringAddress::new(quad.name)) {
                                Ok(s) if !s.string.is_empty() => {
                                    entry.valid_names += 1;
                                    if entry.name_sample.len() < MAX_POOL_NAME_SAMPLE {
                                        entry.name_sample.push(s.string.clone());
                                    }
                                    if wanted.contains(s.string.as_str()) {
                                        hits.insert(s.string);
                                    }
                                }
                                _ => entry.invalid_names += 1,
                            }
                        }
                        entry.loaded_target_hits = hits.into_iter().collect();
                    }
                }
                if let Ok(Some(table_p)) = pool_registry_field(mem, pool, Q_CACHED_TRAITS_OFFSET) {
                    entry.cached_traits = Some(table_p);
                    let table = if let Some(table) = resolve_current_wrapped_fast(mem, table_p) {
                        Some(table)
                    } else {
                        resolve_named_traits(mem, table_p).ok()
                    };
                    if let Some(table) = table {
                        entry.cached_table_status = Some(table.status.to_string());
                        entry.cached_size = Some(table.size);
                        entry.cached_num_quads = Some(table.num_quads);
                        let end = table.num_quads.min(MAX_MNHT_QUADS);
                        let mut hits = BTreeSet::new();
                        for i in 0..end {
                            let Ok(quad) = read_quad(mem, table.m_quads, i) else {
                                entry.cached_invalid_names += 1;
                                continue;
                            };
                            if quad.name == 0 {
                                continue;
                            }
                            match read_runtime_string(mem, RuntimeStringAddress::new(quad.name)) {
                                Ok(s) if !s.string.is_empty() => {
                                    entry.cached_valid_names += 1;
                                    if entry.cached_name_sample.len() < MAX_POOL_NAME_SAMPLE {
                                        entry.cached_name_sample.push(s.string.clone());
                                    }
                                    if wanted.contains(s.string.as_str()) {
                                        hits.insert(s.string);
                                    }
                                }
                                _ => entry.cached_invalid_names += 1,
                            }
                        }
                        entry.cached_target_hits = hits.into_iter().collect();
                    }
                }
                let mut combined = BTreeSet::new();
                combined.extend(entry.loaded_target_hits.iter().cloned());
                combined.extend(entry.cached_target_hits.iter().cloned());
                entry.target_hits = combined.into_iter().collect();
            }
        }

        entries.push(entry);
        node = next;
    }

    let truncated = node != 0 && !cycle_detected && entries.len() >= limit;
    Ok(LivePoolWalk {
        head,
        entries,
        cycle_detected,
        truncated,
    })
}

/// Resolve one PoolObject by its current `AvmCore::livePools` list index without
/// decoding every preceding registry. This is epoch-local and read-only.
pub fn pool_object_at_index(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    avmcore: u64,
    index: usize,
) -> Result<u64, LiveError> {
    if avmcore == 0 || !is_canonical_ptr(avmcore) {
        return Err(LiveError::Other("AvmCore pointer is not canonical".into()));
    }
    if index >= MAX_LIVE_POOLS {
        return Err(LiveError::Other(format!(
            "live-pool index {index} exceeds hard ceiling {}",
            MAX_LIVE_POOLS - 1
        )));
    }
    let mut node = mem.read_u64(avmcore + AVMCORE_LIVE_POOLS_OFFSET)?;
    let mut seen = HashSet::new();
    for current in 0..=index {
        if node == 0 {
            return Err(LiveError::Other(format!(
                "live-pool index {index} is past end of list at index {current}"
            )));
        }
        if !is_canonical_ptr(node) || !mem.is_readable_span(node, LIVE_POOL_NODE_MIN_SIZE) {
            return Err(LiveError::Other(format!(
                "live-pool node {current} is unreadable/non-canonical"
            )));
        }
        if !seen.insert(node) {
            return Err(LiveError::Other(format!(
                "live-pool cycle detected before index {index}"
            )));
        }
        let next = mem.read_u64(node + LIVE_POOL_NODE_NEXT_OFFSET)?;
        if current == index {
            let weak_ref = mem.read_u64(node + LIVE_POOL_NODE_WEAKREF_OFFSET)?;
            if !is_canonical_ptr(weak_ref) || !mem.is_readable_span(weak_ref, 8) {
                return Err(LiveError::Other(format!(
                    "live-pool index {index} weak reference is unreadable/non-canonical"
                )));
            }
            let pool = mem.read_u64(weak_ref + WEAKREF_REFERENT_OFFSET)?;
            if !is_canonical_ptr(pool) || !mem.is_readable_span(pool, 0x1A0) {
                return Err(LiveError::Other(format!(
                    "live-pool index {index} PoolObject is unreadable/non-canonical"
                )));
            }
            let (_, valid) = validate_object(mem, bounds, RuntimeAddress::new(pool), true);
            if !valid {
                return Err(LiveError::Other(format!(
                    "live-pool index {index} failed PoolObject validation"
                )));
            }
            return Ok(pool);
        }
        node = next;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR: u64 = 0x0000_7FF0_0000_0000;
    const P: u64 = 0x0000_7000_0000_1000;
    const NODE1: u64 = 0x0000_7000_0000_2000;
    const NODE2: u64 = 0x0000_7000_0000_2100;
    const WR1: u64 = 0x0000_7000_0000_3000;
    const WR2: u64 = 0x0000_7000_0000_3010;
    const POOL1: u64 = 0x0000_7000_0000_4000;
    const POOL2: u64 = 0x0000_7000_0000_5000;

    fn world() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x10000);
        m.add_rx(AIR, 0x100000);
        for pool in [POOL1, POOL2] {
            m.write_u64(pool, AIR + 0x1000);
        }
        (
            m,
            ModuleBounds {
                base: AIR,
                size: 0x100000,
            },
        )
    }

    #[test]
    fn walks_proven_node_links_and_weakrefs() {
        let (mut m, b) = world();
        m.write_u64(P + AVMCORE_LIVE_POOLS_OFFSET, NODE1);
        m.write_u64(NODE1 + LIVE_POOL_NODE_NEXT_OFFSET, NODE2);
        m.write_u64(NODE1 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR1);
        m.write_u64(WR1, POOL1);
        m.write_u64(NODE2 + LIVE_POOL_NODE_NEXT_OFFSET, 0);
        m.write_u64(NODE2 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR2);
        m.write_u64(WR2, POOL2);

        let walk = walk_live_pools(&mut m, &b, P, 16, &["Entity"]).unwrap();
        assert_eq!(walk.head, NODE1);
        assert_eq!(walk.entries.len(), 2);
        assert_eq!(walk.entries[0].pool, POOL1);
        assert_eq!(walk.entries[1].pool, POOL2);
        assert!(walk.entries.iter().all(|e| e.pool_valid));
        assert!(!walk.cycle_detected);
        assert!(!walk.truncated);
    }

    #[test]
    fn cycle_is_detected_and_bounded() {
        let (mut m, b) = world();
        m.write_u64(P + AVMCORE_LIVE_POOLS_OFFSET, NODE1);
        m.write_u64(NODE1 + LIVE_POOL_NODE_NEXT_OFFSET, NODE2);
        m.write_u64(NODE1 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR1);
        m.write_u64(WR1, POOL1);
        m.write_u64(NODE2 + LIVE_POOL_NODE_NEXT_OFFSET, NODE1);
        m.write_u64(NODE2 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR2);
        m.write_u64(WR2, POOL2);

        let walk = walk_live_pools(&mut m, &b, P, 16, &[]).unwrap();
        assert_eq!(walk.entries.len(), 2);
        assert!(walk.cycle_detected);
    }

    #[test]
    fn resolves_pool_by_index_without_registry_walk() {
        let (mut m, b) = world();
        m.write_u64(P + AVMCORE_LIVE_POOLS_OFFSET, NODE1);
        m.write_u64(NODE1 + LIVE_POOL_NODE_NEXT_OFFSET, NODE2);
        m.write_u64(NODE1 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR1);
        m.write_u64(WR1, POOL1);
        m.write_u64(NODE2 + LIVE_POOL_NODE_NEXT_OFFSET, 0);
        m.write_u64(NODE2 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR2);
        m.write_u64(WR2, POOL2);
        assert_eq!(pool_object_at_index(&mut m, &b, P, 0).unwrap(), POOL1);
        assert_eq!(pool_object_at_index(&mut m, &b, P, 1).unwrap(), POOL2);
    }

    #[test]
    fn pool_index_past_end_is_rejected() {
        let (mut m, b) = world();
        m.write_u64(P + AVMCORE_LIVE_POOLS_OFFSET, NODE1);
        m.write_u64(NODE1 + LIVE_POOL_NODE_NEXT_OFFSET, 0);
        m.write_u64(NODE1 + LIVE_POOL_NODE_WEAKREF_OFFSET, WR1);
        m.write_u64(WR1, POOL1);
        assert!(pool_object_at_index(&mut m, &b, P, 1).is_err());
    }
}
