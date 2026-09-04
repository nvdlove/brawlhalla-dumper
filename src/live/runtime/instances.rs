//! Phase 3D read-only AVM instance discovery.
//!
//! Exact current-build object identity chain:
//!   ScriptObject + 0x10 -> avmplus::VTable*
//!   VTable      + 0x28 -> avmplus::Traits*
//!
//! `ScriptObject` inherits `MMgc::RCObject`; on x64 the native C++ vptr is at
//! +0x00 and RCObject::composite occupies the second machine word at +0x08.
//! Current AIR constructor/accessor families independently show adjacent qword
//! fields at +0x10/+0x18, matching Tamarin's ScriptObject::{vtable,delegate}.
//! Discovery is deliberately two-stage and fail-closed: locate structurally
//! valid AVM VTables by Traits*, then locate ScriptObjects whose +0x10 field
//! points at one of those VTables.

use crate::live::error::LiveError;
use crate::live::memory::{LiveMemory, RegionInfo, MAX_SINGLE_READ};
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeAddress;
use crate::live::runtime::probe::{validate_object, Check, ModuleBounds};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCRIPT_OBJECT_AVM_VTABLE_OFFSET: u64 = 0x10;
pub const SCRIPT_OBJECT_DELEGATE_OFFSET: u64 = 0x18;
/// Exact current-build native C++ vtable RVA written by the generic
/// ScriptObject constructor at AIR RVA 0xBF50C.
pub const CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA: u64 = 0xD43BE0;
pub const AVM_VTABLE_TRAITS_OFFSET: u64 = 0x28;
/// Maximum second-stage ScriptObject scan coverage. Stage 2 is constrained to
/// the proven AVM/GC address family before this cap is applied.
pub const MAX_INSTANCE_SCAN_BYTES: u64 = 1024 << 20;
/// VTable discovery is already proven to succeed within 512 MiB on the current
/// build; do not make stage 1 scale with the larger instance-family cap.
pub const MAX_VTABLE_SCAN_BYTES: u64 = 512 << 20;
pub const MAX_VTABLES_PER_TARGET: usize = 64;
pub const MAX_INSTANCES_PER_TARGET: usize = 4096;

type QwordScanResult = (Vec<(u64, u64)>, u64, bool);

/// Decode a Tamarin object Atom into its underlying ScriptObject pointer.
///
/// Current Tamarin uses the low three bits as the Atom tag. `kObjectType == 1`,
/// and `atomObj(a)` is defined as `a - kObjectType`. Typed null (`1`) is not a
/// concrete object and is therefore rejected. The decoded ScriptObject must be
/// naturally 8-byte aligned.
pub fn decode_object_atom(atom: u64) -> Option<u64> {
    const ATOM_TAG_MASK: u64 = 0x7;
    const OBJECT_TAG: u64 = 0x1;
    if atom <= OBJECT_TAG || (atom & ATOM_TAG_MASK) != OBJECT_TAG {
        return None;
    }
    let object = atom.checked_sub(OBJECT_TAG)?;
    if object == 0 || !object.is_multiple_of(8) || object > 0x7FFF_FFFF_FFFF {
        return None;
    }
    Some(object)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceTarget {
    pub semantic_name: String,
    pub runtime_qname: String,
    pub traits_address: u64,
    pub instance_size: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct VTableCandidate {
    pub semantic_name: String,
    pub runtime_qname: String,
    pub traits_address: String,
    pub vtable_address: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstanceCandidate {
    pub semantic_name: String,
    pub runtime_qname: String,
    pub traits_address: String,
    pub vtable_address: String,
    pub object_address: String,
    pub instance_size: u32,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckJson {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

impl From<Check> for CheckJson {
    fn from(c: Check) -> Self {
        Self {
            name: c.name,
            passed: c.passed,
            detail: c.detail,
        }
    }
}

/// Validate the native C++ identity of a GC-managed object.
///
/// `validate_object()` proves the object and its native vptr are readable and
/// that the vptr itself lies inside AIR. This adds the stronger MSVC-vtable
/// invariant: the first virtual slot must resolve to executable code in AIR.
/// Random AIR code/data pointers therefore cannot pass as native vtables.
fn validate_native_cpp_identity(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object_address: u64,
) -> (Vec<Check>, bool) {
    let (mut checks, base_ok) =
        validate_object(mem, air, RuntimeAddress::new(object_address), true);
    if !base_ok {
        return (checks, false);
    }

    let native_vptr = mem.read_u64(object_address).ok();
    let first_virtual = native_vptr.and_then(|p| mem.read_u64(p).ok());
    let first_virtual_in_air = first_virtual.map(|p| air.contains(p, 1)).unwrap_or(false);
    let first_virtual_executable = first_virtual
        .and_then(|p| mem.region_at(p))
        .map(|r| r.executable && !r.guard)
        .unwrap_or(false);
    checks.push(Check::new(
        "native_vptr_first_virtual_in_air",
        first_virtual_in_air,
        first_virtual
            .map(hex64)
            .unwrap_or_else(|| "unreadable".into()),
    ));
    checks.push(Check::new(
        "native_vptr_first_virtual_executable",
        first_virtual_executable,
        first_virtual
            .map(hex64)
            .unwrap_or_else(|| "unreadable".into()),
    ));

    (
        checks,
        base_ok && first_virtual_in_air && first_virtual_executable,
    )
}

/// Validate one exact current-build ScriptObject instance without scanning.
///
/// This is the shared promotion gate for both heap-discovered candidates and
/// epoch-local roots reused by the lightweight gameplay snapshot path.
pub fn validate_current_scriptobject_instance(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object_address: u64,
    expected_vtable: u64,
    expected_traits: u64,
    instance_size: u32,
) -> (Vec<Check>, bool) {
    let (mut checks, valid_native_object) = validate_native_cpp_identity(mem, air, object_address);
    let expected_native_vptr = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native_vptr = mem.read_u64(object_address).ok();
    let exact_current_build_native_vptr = expected_native_vptr
        .zip(observed_native_vptr)
        .map(|(expected, observed)| air.contains(expected, 8) && observed == expected)
        .unwrap_or(false);
    checks.push(Check::new(
        "scriptobject_native_cpp_vptr_exact_current_build",
        exact_current_build_native_vptr,
        format!(
            "observed={} expected={}",
            observed_native_vptr
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_native_vptr
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let avm_vtable_match = mem
        .read_u64(object_address + SCRIPT_OBJECT_AVM_VTABLE_OFFSET)
        .map(|v| v == expected_vtable)
        .unwrap_or(false);
    checks.push(Check::new(
        "scriptobject_avm_vtable_match",
        avm_vtable_match,
        format!(
            "{} -> {}",
            hex64(object_address + SCRIPT_OBJECT_AVM_VTABLE_OFFSET),
            hex64(expected_vtable)
        ),
    ));

    let delegate = mem
        .read_u64(object_address + SCRIPT_OBJECT_DELEGATE_OFFSET)
        .ok();
    let delegate_sane = delegate
        .map(|d| {
            d == 0
                || (d <= 0x7FFF_FFFF_FFFF
                    && d.is_multiple_of(8)
                    && !air.contains(d, 1)
                    && mem.is_readable_span(d, 0x20))
        })
        .unwrap_or(false);
    checks.push(Check::new(
        "scriptobject_delegate_sane",
        delegate_sane,
        delegate.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let traits_match = mem
        .read_u64(expected_vtable + AVM_VTABLE_TRAITS_OFFSET)
        .map(|v| v == expected_traits)
        .unwrap_or(false);
    checks.push(Check::new(
        "scriptobject_traits_match",
        traits_match,
        hex64(expected_traits),
    ));

    let span_ok = mem.is_readable_span(object_address, instance_size as usize);
    checks.push(Check::new(
        "instance_span_readable",
        span_ok,
        format!("{}..+0x{:X}", hex64(object_address), instance_size),
    ));

    (
        checks,
        valid_native_object
            && exact_current_build_native_vptr
            && avm_vtable_match
            && delegate_sane
            && traits_match
            && span_ok,
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct InstanceScanResult {
    pub scan_limit_bytes: u64,
    pub stage1_bytes_scanned: u64,
    pub stage2_bytes_scanned: u64,
    pub eligible_region_count: usize,
    pub stage2_region_count: usize,
    pub stage2_region_bytes: u64,
    pub stage2_address_families: Vec<String>,
    pub stage1_truncated: bool,
    pub stage2_truncated: bool,
    pub vtables: Vec<VTableCandidate>,
    pub instances: Vec<InstanceCandidate>,
}

fn eligible_regions(mem: &mut dyn LiveMemory) -> Vec<RegionInfo> {
    mem.regions()
        .into_iter()
        .filter(|r| r.readable && r.writable && !r.executable && !r.guard && r.size >= 8)
        .collect()
}

fn scan_qwords(
    mem: &mut dyn LiveMemory,
    regions: &[RegionInfo],
    wanted: &BTreeSet<u64>,
    max_scan_bytes: u64,
) -> Result<QwordScanResult, LiveError> {
    let limit = max_scan_bytes.min(MAX_INSTANCE_SCAN_BYTES);
    let mut hits = Vec::new();
    let mut scanned = 0u64;
    let mut truncated = false;

    'regions: for region in regions {
        let mut cur = region.base;
        let region_end = region.base.saturating_add(region.size);
        while cur < region_end {
            if scanned >= limit {
                truncated = true;
                break 'regions;
            }
            let remain_region = region_end - cur;
            let remain_budget = limit - scanned;
            let len = remain_region.min(remain_budget).min(MAX_SINGLE_READ as u64) as usize;
            if len < 8 {
                scanned = scanned.saturating_add(len as u64);
                break;
            }
            let mut buf = vec![0u8; len];
            match mem.read_exact(cur, &mut buf) {
                Ok(()) => {
                    let align = ((8 - (cur & 7)) & 7) as usize;
                    let mut i = align;
                    while i + 8 <= buf.len() {
                        let value = u64::from_le_bytes(buf[i..i + 8].try_into().unwrap());
                        if wanted.contains(&value) {
                            hits.push((cur + i as u64, value));
                        }
                        i += 8;
                    }
                }
                Err(LiveError::BudgetExceeded { .. }) => {
                    truncated = true;
                    break 'regions;
                }
                // Virtual mappings can change between enumeration and read.
                // A failed region chunk is skipped, never treated as zero data.
                Err(_) => {}
            }
            cur = cur.saturating_add(len as u64);
            scanned = scanned.saturating_add(len as u64);
        }
    }
    Ok((hits, scanned, truncated))
}

/// Resolve a small set of already-known qword needles without a bulk heap scan.
///
/// This is used by the lightweight Phase 3D snapshot path to refresh semantic
/// VTable addresses when a class VTable is recreated inside the same process
/// epoch. Candidates still pass the exact native-VTable / Traits / create-proc
/// gates before they are returned.
pub fn discover_vtables_for_targets(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    targets: &[InstanceTarget],
    max_scan_bytes: u64,
) -> Result<Vec<VTableCandidate>, LiveError> {
    let mut regions = eligible_regions(mem);
    if regions.is_empty() {
        return Err(LiveError::Other(
            "no readable+writable committed regions available for Phase 3D VTable refresh".into(),
        ));
    }
    regions.sort_by_key(|r| {
        let end = r.base.saturating_add(r.size);
        targets
            .iter()
            .map(|t| {
                if t.traits_address >= r.base && t.traits_address < end {
                    0
                } else {
                    t.traits_address
                        .abs_diff(r.base)
                        .min(t.traits_address.abs_diff(end))
                }
            })
            .min()
            .unwrap_or(u64::MAX)
    });

    let traits_to_target: BTreeMap<u64, &InstanceTarget> = targets
        .iter()
        .filter(|t| t.traits_address != 0)
        .map(|t| (t.traits_address, t))
        .collect();
    let wanted_traits: BTreeSet<u64> = traits_to_target.keys().copied().collect();
    let (trait_hits, _, _) = scan_qwords(
        mem,
        &regions,
        &wanted_traits,
        max_scan_bytes.min(MAX_VTABLE_SCAN_BYTES),
    )?;

    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (hit_address, traits_address) in trait_hits {
        let Some(vtable_address) = hit_address.checked_sub(AVM_VTABLE_TRAITS_OFFSET) else {
            continue;
        };
        if !seen.insert(vtable_address) {
            continue;
        }
        let (mut checks, native_identity_ok) =
            validate_native_cpp_identity(mem, air, vtable_address);
        let span_readable = native_identity_ok && mem.is_readable_span(vtable_address, 0x38);
        checks.push(Check::new(
            "avm_vtable_span_readable",
            span_readable,
            format!("{}..+0x38", hex64(vtable_address)),
        ));
        let traits_match = span_readable
            && mem
                .read_u64(vtable_address + AVM_VTABLE_TRAITS_OFFSET)
                .map(|v| v == traits_address)
                .unwrap_or(false);
        checks.push(Check::new(
            "avm_vtable_traits_match",
            traits_match,
            format!(
                "{} -> {}",
                hex64(vtable_address + AVM_VTABLE_TRAITS_OFFSET),
                hex64(traits_address)
            ),
        ));
        let create_proc = if span_readable {
            mem.read_u64(vtable_address + 0x30).ok()
        } else {
            None
        };
        let create_proc_in_air = create_proc.map(|p| air.contains(p, 1)).unwrap_or(false);
        let create_proc_executable = create_proc
            .and_then(|p| mem.region_at(p))
            .map(|r| r.executable && !r.guard)
            .unwrap_or(false);
        checks.push(Check::new(
            "avm_vtable_create_proc_in_air",
            create_proc_in_air,
            create_proc
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
        ));
        checks.push(Check::new(
            "avm_vtable_create_proc_executable",
            create_proc_executable,
            create_proc
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
        ));
        if !(native_identity_ok
            && span_readable
            && traits_match
            && create_proc_in_air
            && create_proc_executable)
        {
            continue;
        }
        let target = traits_to_target[&traits_address];
        out.push(VTableCandidate {
            semantic_name: target.semantic_name.clone(),
            runtime_qname: target.runtime_qname.clone(),
            traits_address: hex64(traits_address),
            vtable_address: hex64(vtable_address),
            checks: checks.into_iter().map(Into::into).collect(),
        });
    }
    Ok(out)
}

pub fn discover_instances(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    targets: &[InstanceTarget],
    max_scan_bytes: u64,
) -> Result<InstanceScanResult, LiveError> {
    let mut regions = eligible_regions(mem);
    if regions.is_empty() {
        return Err(LiveError::Other(
            "no readable+writable committed regions available for Phase 3D scan".into(),
        ));
    }
    // GC metadata and ScriptObjects are commonly allocated in nearby arenas.
    // Prioritize regions nearest the confirmed Traits objects so a bounded scan
    // reaches the relevant GC heaps before unrelated low-address writable maps.
    regions.sort_by_key(|r| {
        let end = r.base.saturating_add(r.size);
        targets
            .iter()
            .map(|t| {
                if t.traits_address >= r.base && t.traits_address < end {
                    0
                } else {
                    t.traits_address
                        .abs_diff(r.base)
                        .min(t.traits_address.abs_diff(end))
                }
            })
            .min()
            .unwrap_or(u64::MAX)
    });

    let traits_to_target: BTreeMap<u64, &InstanceTarget> = targets
        .iter()
        .filter(|t| t.traits_address != 0)
        .map(|t| (t.traits_address, t))
        .collect();
    let wanted_traits: BTreeSet<u64> = traits_to_target.keys().copied().collect();
    let stage1_limit = max_scan_bytes.min(MAX_VTABLE_SCAN_BYTES);
    let (trait_hits, stage1_bytes_scanned, stage1_truncated) =
        scan_qwords(mem, &regions, &wanted_traits, stage1_limit)?;

    let mut vtables = Vec::new();
    let mut seen_vtables = BTreeSet::new();
    let mut per_target_vtables: BTreeMap<u64, usize> = BTreeMap::new();
    for (hit_address, traits_address) in trait_hits {
        let Some(vtable_address) = hit_address.checked_sub(AVM_VTABLE_TRAITS_OFFSET) else {
            continue;
        };
        if !seen_vtables.insert(vtable_address) {
            continue;
        }
        let count = per_target_vtables.entry(traits_address).or_default();
        if *count >= MAX_VTABLES_PER_TARGET {
            continue;
        }
        // avmplus::VTable derives from MMgc::GCTraceableObject, so the address
        // recovered from Traits+0x28 is the native C++ object base. Require both
        // its native vptr and first virtual function to resolve through AIR.
        let (mut checks, native_identity_ok) =
            validate_native_cpp_identity(mem, air, vtable_address);
        let span_readable = native_identity_ok && mem.is_readable_span(vtable_address, 0x38);
        checks.push(Check::new(
            "avm_vtable_span_readable",
            span_readable,
            format!("{}..+0x38", hex64(vtable_address)),
        ));
        let traits_match = span_readable
            && mem
                .read_u64(vtable_address + AVM_VTABLE_TRAITS_OFFSET)
                .map(|v| v == traits_address)
                .unwrap_or(false);
        checks.push(Check::new(
            "avm_vtable_traits_match",
            traits_match,
            format!(
                "{} -> {}",
                hex64(vtable_address + AVM_VTABLE_TRAITS_OFFSET),
                hex64(traits_address)
            ),
        ));
        let create_proc = if span_readable {
            mem.read_u64(vtable_address + 0x30).ok()
        } else {
            None
        };
        let create_proc_in_air = create_proc.map(|p| air.contains(p, 1)).unwrap_or(false);
        let create_proc_executable = create_proc
            .and_then(|p| mem.region_at(p))
            .map(|r| r.executable && !r.guard)
            .unwrap_or(false);
        checks.push(Check::new(
            "avm_vtable_create_proc_in_air",
            create_proc_in_air,
            create_proc
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
        ));
        checks.push(Check::new(
            "avm_vtable_create_proc_executable",
            create_proc_executable,
            create_proc
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
        ));
        if !(native_identity_ok
            && span_readable
            && traits_match
            && create_proc_in_air
            && create_proc_executable)
        {
            continue;
        }
        *count += 1;
        let target = traits_to_target[&traits_address];
        vtables.push(VTableCandidate {
            semantic_name: target.semantic_name.clone(),
            runtime_qname: target.runtime_qname.clone(),
            traits_address: hex64(traits_address),
            vtable_address: hex64(vtable_address),
            checks: checks.into_iter().map(Into::into).collect(),
        });
    }

    let vtable_to_target: BTreeMap<u64, &InstanceTarget> = vtables
        .iter()
        .filter_map(|v| {
            let addr = u64::from_str_radix(v.vtable_address.trim_start_matches("0x"), 16).ok()?;
            let target = targets
                .iter()
                .find(|t| t.semantic_name == v.semantic_name)?;
            Some((addr, target))
        })
        .collect();
    let wanted_vtables: BTreeSet<u64> = vtable_to_target.keys().copied().collect();

    // Stage 1 only needs to locate the semantic VTables and therefore remains
    // Traits-nearest. For stage 2, constrain coverage to the 4-GiB virtual
    // address families that actually contain those proven AVM VTables. This
    // avoids spending the bounded scan budget on unrelated writable mappings
    // while still reporting whether the selected family was fully covered.
    let stage2_families: BTreeSet<u32> = wanted_vtables.iter().map(|a| (a >> 32) as u32).collect();
    let mut stage2_regions: Vec<RegionInfo> = regions
        .iter()
        .filter(|r| {
            if stage2_families.is_empty() || r.size == 0 {
                return false;
            }
            let start_family = (r.base >> 32) as u32;
            let end_family = (r.base.saturating_add(r.size - 1) >> 32) as u32;
            stage2_families
                .iter()
                .any(|family| *family >= start_family && *family <= end_family)
        })
        .cloned()
        .collect();
    stage2_regions.sort_by_key(|r| {
        let end = r.base.saturating_add(r.size);
        wanted_vtables
            .iter()
            .map(|v| {
                if *v >= r.base && *v < end {
                    0
                } else {
                    v.abs_diff(r.base).min(v.abs_diff(end))
                }
            })
            .min()
            .unwrap_or(u64::MAX)
    });
    let stage2_region_bytes = stage2_regions
        .iter()
        .fold(0u64, |acc, r| acc.saturating_add(r.size));
    let stage2_address_families = stage2_families
        .iter()
        .map(|f| format!("0x{f:08X}xxxxxxxx"))
        .collect::<Vec<_>>();

    let (vtable_hits, stage2_bytes_scanned, stage2_truncated) = if wanted_vtables.is_empty() {
        (Vec::new(), 0, false)
    } else {
        scan_qwords(mem, &stage2_regions, &wanted_vtables, max_scan_bytes)?
    };

    let mut instances = Vec::new();
    let mut seen_objects = BTreeSet::new();
    let mut per_target_instances: BTreeMap<u64, usize> = BTreeMap::new();
    for (hit_address, vtable_address) in vtable_hits {
        let Some(object_address) = hit_address.checked_sub(SCRIPT_OBJECT_AVM_VTABLE_OFFSET) else {
            continue;
        };
        if !seen_objects.insert(object_address) {
            continue;
        }
        let Some(target) = vtable_to_target.get(&vtable_address).copied() else {
            continue;
        };
        let count = per_target_instances
            .entry(target.traits_address)
            .or_default();
        if *count >= MAX_INSTANCES_PER_TARGET {
            continue;
        }
        let (checks, valid_instance) = validate_current_scriptobject_instance(
            mem,
            air,
            object_address,
            vtable_address,
            target.traits_address,
            target.instance_size,
        );
        if !valid_instance {
            continue;
        }
        *count += 1;
        instances.push(InstanceCandidate {
            semantic_name: target.semantic_name.clone(),
            runtime_qname: target.runtime_qname.clone(),
            traits_address: hex64(target.traits_address),
            vtable_address: hex64(vtable_address),
            object_address: hex64(object_address),
            instance_size: target.instance_size,
            checks: checks.into_iter().map(Into::into).collect(),
        });
    }

    Ok(InstanceScanResult {
        scan_limit_bytes: max_scan_bytes.min(MAX_INSTANCE_SCAN_BYTES),
        stage1_bytes_scanned,
        stage2_bytes_scanned,
        eligible_region_count: regions.len(),
        stage2_region_count: stage2_regions.len(),
        stage2_region_bytes,
        stage2_address_families,
        stage1_truncated,
        stage2_truncated,
        vtables,
        instances,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0xE0_0000;
    const SCRIPTOBJECT_CPP_VTABLE: u64 = AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA;
    const AVM_VTABLE_CPP_VTABLE: u64 = AIR_BASE + 0x1100;
    const SCRIPTOBJECT_FIRST_VIRTUAL: u64 = AIR_BASE + 0x2000;
    const AVM_VTABLE_FIRST_VIRTUAL: u64 = AIR_BASE + 0x2100;
    const CREATE_INSTANCE_PROC: u64 = AIR_BASE + 0x2200;
    const TRAITS: u64 = 0x0000_4000_0010_0000;
    const AVM_VTABLE: u64 = 0x0000_4000_0020_0000;
    const OBJECT: u64 = 0x0000_4000_0030_0000;

    fn world() -> (FakeLiveMemory, ModuleBounds, InstanceTarget) {
        let mut m = FakeLiveMemory::new(32 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(0x0000_4000_0000_0000, 0x0040_0000);
        // Native C++ vtables live in AIR and their first virtual slots resolve
        // back to executable AIR code.
        m.write_u64(SCRIPTOBJECT_CPP_VTABLE, SCRIPTOBJECT_FIRST_VIRTUAL);
        m.write_u64(AVM_VTABLE_CPP_VTABLE, AVM_VTABLE_FIRST_VIRTUAL);

        // avmplus::VTable is itself a GCTraceableObject with a native C++ vptr.
        m.write_u64(AVM_VTABLE, AVM_VTABLE_CPP_VTABLE);
        m.write_u64(AVM_VTABLE + AVM_VTABLE_TRAITS_OFFSET, TRAITS);
        m.write_u64(AVM_VTABLE + 0x30, CREATE_INSTANCE_PROC);

        // ScriptObject: native vptr, RCObject::composite word, then AVM VTable*.
        m.write_u64(OBJECT, SCRIPTOBJECT_CPP_VTABLE);
        m.write_u64(OBJECT + 0x08, 1);
        m.write_u64(OBJECT + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, AVM_VTABLE);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
            InstanceTarget {
                semantic_name: "Entity".into(),
                runtime_qname: "_-C1c".into(),
                traits_address: TRAITS,
                instance_size: 0x638,
            },
        )
    }

    #[test]
    fn finds_vtable_then_scriptobject() {
        let (mut m, air, target) = world();
        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert_eq!(result.instances.len(), 1);
        assert_eq!(result.instances[0].object_address, hex64(OBJECT));
        assert!(!result.stage1_truncated);
        assert!(!result.stage2_truncated);
    }

    #[test]
    fn vtable_refresh_finds_valid_semantic_vtable_without_instance_scan() {
        let (mut m, air, target) = world();
        let result = discover_vtables_for_targets(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].vtable_address, hex64(AVM_VTABLE));
        assert_eq!(result[0].semantic_name, "Entity");
    }

    #[test]
    fn decodes_object_atom_tag_one() {
        assert_eq!(decode_object_atom(OBJECT | 1), Some(OBJECT));
        assert_eq!(decode_object_atom(1), None); // typed null
        assert_eq!(decode_object_atom(OBJECT | 2), None); // String tag
        assert_eq!(decode_object_atom(OBJECT | 5), None); // Boolean tag
    }

    #[test]
    fn cache_like_traits_reference_is_not_a_vtable() {
        let (mut m, air, target) = world();
        let fake = 0x0000_4000_0038_0000;
        m.write_u64(fake, 0x0000_4000_0001_0000); // native vptr not in AIR
        m.write_u64(fake + AVM_VTABLE_TRAITS_OFFSET, TRAITS);
        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert_eq!(result.vtables[0].vtable_address, hex64(AVM_VTABLE));
    }

    #[test]
    fn rcobject_composite_word_cannot_masquerade_as_avm_vtable() {
        let (mut m, air, target) = world();
        let decoy = 0x0000_4000_0038_1000;
        m.write_u64(decoy, SCRIPTOBJECT_CPP_VTABLE);
        // This is exactly the stale Phase 3D assumption: +0x08 contains a value
        // that looks like the target AVM VTable, while the real +0x10 does not.
        m.write_u64(decoy + 0x08, AVM_VTABLE);
        m.write_u64(decoy + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, 0);

        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.instances.len(), 1);
        assert_eq!(result.instances[0].object_address, hex64(OBJECT));
    }

    #[test]
    fn air_pointer_cannot_masquerade_as_scriptobject_delegate() {
        let (mut m, air, target) = world();
        m.write_u64(
            OBJECT + SCRIPT_OBJECT_DELEGATE_OFFSET,
            SCRIPTOBJECT_FIRST_VIRTUAL,
        );

        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert!(result.instances.is_empty());
    }

    #[test]
    fn arbitrary_valid_air_vptr_cannot_masquerade_as_current_scriptobject() {
        let (mut m, air, target) = world();
        // This alternate native vtable is structurally valid: it is in AIR and
        // its first virtual slot points to executable AIR code. It must still be
        // rejected because the current generic ScriptObject constructor writes
        // exactly AIR + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA.
        m.write_u64(OBJECT, AVM_VTABLE_CPP_VTABLE);

        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert!(result.instances.is_empty());
    }

    #[test]
    fn invalid_scriptobject_native_vptr_is_rejected() {
        let (mut m, air, target) = world();
        m.write_u64(OBJECT, 0x0000_4000_0001_0000); // heap, not AIR native vtable

        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert!(result.instances.is_empty());
    }

    #[test]
    fn native_vptr_first_virtual_must_be_executable_air_code() {
        let (mut m, air, target) = world();
        m.write_u64(SCRIPTOBJECT_CPP_VTABLE, 0x0000_4000_0001_0000);

        let result = discover_instances(&mut m, &air, &[target], 8 << 20).unwrap();
        assert_eq!(result.vtables.len(), 1);
        assert!(result.instances.is_empty());
    }
}
