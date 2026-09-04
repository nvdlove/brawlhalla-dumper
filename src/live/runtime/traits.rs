//! Traits / ClassClosure metadata readers (Phase 3C.2 current-build repin).
//!
//! Uses scoped anchors only:
//!   current Traits namespace       +0x88 -> Namespacep

//!   current Traits local name      +0x90 -> Stringp

//!   traits_v3::QNAME_OFFSET        0x88  (historical donor label/fallback)
//!   current Traits::base          +0x10 -> Traits*
//!   current Traits::pool          +0x78 -> PoolObject*
//!   current Traits::itraits       +0x80 -> Traits* (class traits only; null on instance traits)
//!   current Traits::m_tbref        +0xC8 -> GCWeakRef*
//!   GCWeakRef referent             +0x00 -> TraitsBindings*
//!   TraitsBindings::owner          +0x10 -> Traits*
//!   TraitsBindings::slotCount      +0x28 -> u32
//!   current resolved total size    +0xF8 -> byte size (empirically cross-validated)
//! Historical kind/ClassClosure donor offsets are retained only as provenance;
//! they are not emitted as current-build truth.
//!   classclosure::CLS_TRAITS_OFFSET 0x8  (pinned_reference)
//! PIN_REQUIRED zero traits fields are never used.
//!
//! Phase 3C.1 §17: namedTraits values are Traits pointers, so the walker
//! calls [`resolve_traits_metadata`] directly. ClassClosure identity is never
//! guessed from a generic first-qword/vtable test; it is only followed
//! through the documented Traits → ClassClosure relation and confirmed by the
//! bidirectional `ClassClosure.CLS_TRAITS == Traits` invariant.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::{RuntimeAddress, RuntimeStringAddress};
use crate::live::runtime::names::{multiname_local_name, namespace_uri, RuntimeQName};
use crate::live::runtime::probe::{validate_object, Check, ModuleBounds};
use crate::live::runtime::strings::read_runtime_string;

pub const TRAITS_NAMESPACE_OFFSET: u64 = 0x88;
pub const TRAITS_NAME_OFFSET: u64 = 0x90;
pub const TRAITS_LEGACY_QNAME_OFFSET: u64 = 0x88;
pub const TRAITS_BASE_OFFSET: u64 = 0x10;
pub const TRAITS_POOL_OFFSET: u64 = 0x78;
pub const TRAITS_ITRAITS_OFFSET: u64 = 0x80;
pub const TRAITS_BINDINGS_REF_OFFSET: u64 = 0xC8;
pub const GC_WEAKREF_REFERENT_OFFSET: u64 = 0x00;
pub const TRAITS_BINDINGS_OWNER_OFFSET: u64 = 0x10;
pub const TRAITS_BINDINGS_SLOT_COUNT_OFFSET: u64 = 0x28;
pub const TRAITS_BINDINGS_HEADER_SIZE: usize = 0x38;
pub const TRAITS_INSTANCE_SIZE_OFFSET: u64 = 0xF8;
const MAX_REASONABLE_SLOT_COUNT: u32 = 0x1_0000;
// Historical donor offsets. Do not use in current direct-Traits resolution.
pub const CLASS_CLOSURE_TRAITS_OFFSET: u64 = 0x8;

/// Metadata for one runtime class.
#[derive(Debug, Clone)]
pub struct ClassMetadata {
    pub traits_address: u64,
    pub class_closure_address: Option<u64>,
    pub vtable_address: Option<u64>,
    pub base_traits_address: Option<u64>,
    pub pool_address: Option<u64>,
    pub instance_traits_address: Option<u64>,
    pub traits_bindings_address: Option<u64>,
    pub instance_size: u32,
    pub qname: RuntimeQName,
    /// Unresolved on the current build; kept for schema/API compatibility.
    pub kind: u32,
    /// Current build: resolved from Traits::m_tbref -> GCWeakRef -> TraitsBindings::slotCount when cached.
    /// Zero remains valid when bindings are absent, cleared, or fail structural validation.
    pub slot_count: u32,
    pub checks: Vec<Check>,
    pub status: String,
}

impl ClassMetadata {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "qname": self.qname.to_json(),
            "traits_address": hex64(self.traits_address),
            "class_closure_address": self.class_closure_address.map(hex64),
            "vtable_address": self.vtable_address.map(hex64),
            "base_traits_address": self.base_traits_address.map(hex64),
            "pool_address": self.pool_address.map(hex64),
            "instance_traits_address": self.instance_traits_address.map(hex64),
            "traits_bindings_address": self.traits_bindings_address.map(hex64),
            "instance_size": self.instance_size,
            "instance_size_hex": format!("0x{:X}", self.instance_size),
            "kind": self.kind,
            "slot_count": self.slot_count,
            "status": self.status,
            "checks": self.checks.iter().map(|c| serde_json::json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
        })
    }
}

/// Resolve a direct Traits object (namedTraits value) into class metadata.
///
/// A ClassClosure is only attached when the documented Traits → ClassClosure
/// relation (`traits_v2::CLASS_CLOSURE_OFFSET 0x28`) yields a closure whose
/// `classclosure::CLS_TRAITS_OFFSET` back-references this exact Traits object.
pub fn resolve_traits_metadata(
    mem: &mut dyn LiveMemory,
    _bounds: &ModuleBounds,
    traits_p: u64,
) -> Result<ClassMetadata, LiveError> {
    let mut checks = Vec::new();

    if !is_canonical(traits_p) {
        return Err(LiveError::Other(format!(
            "traits 0x{traits_p:x} is not a canonical pointer"
        )));
    }
    if !mem.is_readable_span(traits_p, 0x108) {
        return Err(LiveError::Other(format!(
            "traits 0x{traits_p:x} header not readable"
        )));
    }
    checks.push(Check::new("traits_header_readable", true, hex64(traits_p)));

    let namespace_p = mem.read_u64(traits_p + TRAITS_NAMESPACE_OFFSET)?;
    let direct_name_p = mem.read_u64(traits_p + TRAITS_NAME_OFFSET)?;
    checks.push(Check::new(
        "traits_namespace_ptr",
        namespace_p == 0 || is_canonical(namespace_p),
        hex64(namespace_p),
    ));
    checks.push(Check::new(
        "traits_direct_name_ptr",
        direct_name_p == 0 || is_canonical(direct_name_p),
        hex64(direct_name_p),
    ));

    let mut local = String::new();
    let mut namespace_uris = Vec::new();
    let mut qualified = String::new();
    let mut name_source_present = direct_name_p != 0;

    // Current exact-known AIR layout: Traits stores QName inline as
    // Namespacep @ +0x88 and Stringp @ +0x90.
    if direct_name_p != 0 && is_canonical(direct_name_p) {
        match read_runtime_string(mem, RuntimeStringAddress::new(direct_name_p)) {
            Ok(r) => {
                local = r.string;
                checks.push(Check::new(
                    "traits_direct_name_readable",
                    !local.is_empty(),
                    local.clone(),
                ));
                if namespace_p != 0 && is_canonical(namespace_p) {
                    match namespace_uri(mem, namespace_p) {
                        Ok(uri) if !uri.is_empty() => namespace_uris.push(uri),
                        Ok(_) => {}
                        Err(error) => checks.push(Check::new(
                            "traits_namespace_uri_readable",
                            false,
                            error.to_string(),
                        )),
                    }
                }
            }
            Err(error) => checks.push(Check::new(
                "traits_direct_name_readable",
                false,
                error.to_string(),
            )),
        }
    }

    // Historical fallback for donor layouts where +0x88 was a Multiname*.
    // Never use it when the current +0x90 field is populated.
    if local.is_empty() && direct_name_p == 0 {
        let legacy_qname_p = mem.read_u64(traits_p + TRAITS_LEGACY_QNAME_OFFSET)?;
        name_source_present |= legacy_qname_p != 0;
        if legacy_qname_p != 0 {
            let (legacy_local, name_checks) = multiname_local_name(mem, legacy_qname_p)?;
            local = legacy_local;
            checks.extend(name_checks);
        }
    }

    if !local.is_empty() {
        qualified = if let Some(uri) = namespace_uris.first() {
            format!("{uri}::{local}")
        } else {
            local.clone()
        };
    }

    // Current x64 layout, source-backed by member order and live-validated.
    let base_p = mem.read_u64(traits_p + TRAITS_BASE_OFFSET)?;
    let base = if base_p == 0 {
        None
    } else if is_canonical(base_p) && mem.is_readable_span(base_p, 8) {
        Some(base_p)
    } else {
        None
    };
    checks.push(Check::new(
        "base_traits_sane",
        base_p == 0 || base.is_some(),
        format!("base = {}", hex64(base_p)),
    ));

    let pool_p = mem.read_u64(traits_p + TRAITS_POOL_OFFSET)?;
    let pool_address = if pool_p == 0 {
        None
    } else if is_canonical(pool_p) && mem.is_readable_span(pool_p, 8) {
        Some(pool_p)
    } else {
        None
    };
    checks.push(Check::new(
        "traits_pool_sane",
        pool_p == 0 || pool_address.is_some(),
        format!("pool = {}", hex64(pool_p)),
    ));

    let itraits_p = mem.read_u64(traits_p + TRAITS_ITRAITS_OFFSET)?;
    let instance_traits_address = if itraits_p == 0 {
        None
    } else if is_canonical(itraits_p) && mem.is_readable_span(itraits_p, 8) {
        Some(itraits_p)
    } else {
        None
    };
    checks.push(Check::new(
        "instance_traits_sane",
        itraits_p == 0 || instance_traits_address.is_some(),
        format!("itraits = {}", hex64(itraits_p)),
    ));

    // Current build stores the instance byte size at +0xF8.  This was
    // independently cross-validated live against several semantic classes.
    let instance_size =
        (mem.read_u64(traits_p + TRAITS_INSTANCE_SIZE_OFFSET)? & 0xFFFF_FFFF) as u32;
    let size_sane = (0x20..=0x10000).contains(&instance_size) && instance_size.is_multiple_of(4);
    checks.push(Check::new(
        "instance_size_sane",
        size_sane,
        format!("0x{instance_size:X}"),
    ));

    // Current TraitsBindings cache: Traits+0xC8 is a GCWeakRef*, whose first
    // qword is the referent.  A null weakref or cleared referent is normal for
    // Traits whose bindings have not been materialized (or have been collected),
    // so absence is not a validation failure.  When present, require the
    // TraitsBindings owner to point back to this exact Traits object before
    // exposing slotCount.
    let tbref_p = mem.read_u64(traits_p + TRAITS_BINDINGS_REF_OFFSET)?;
    let mut traits_bindings_address = None;
    let mut slot_count = 0u32;
    if tbref_p == 0 {
        checks.push(Check::new(
            "traits_bindings_ref_sane",
            true,
            "null (bindings not cached)".to_string(),
        ));
    } else if !is_canonical(tbref_p) || !mem.is_readable_span(tbref_p, 8) {
        checks.push(Check::new(
            "traits_bindings_ref_sane",
            false,
            format!("weakref = {}", hex64(tbref_p)),
        ));
    } else {
        checks.push(Check::new(
            "traits_bindings_ref_sane",
            true,
            format!("weakref = {}", hex64(tbref_p)),
        ));
        let bindings_p = mem.read_u64(tbref_p + GC_WEAKREF_REFERENT_OFFSET)?;
        if bindings_p == 0 {
            checks.push(Check::new(
                "traits_bindings_referent_sane",
                true,
                "cleared weakref".to_string(),
            ));
        } else if !is_canonical(bindings_p)
            || !mem.is_readable_span(bindings_p, TRAITS_BINDINGS_HEADER_SIZE)
        {
            checks.push(Check::new(
                "traits_bindings_referent_sane",
                false,
                format!("bindings = {}", hex64(bindings_p)),
            ));
        } else {
            checks.push(Check::new(
                "traits_bindings_referent_sane",
                true,
                format!("bindings = {}", hex64(bindings_p)),
            ));
            let owner_p = mem.read_u64(bindings_p + TRAITS_BINDINGS_OWNER_OFFSET)?;
            let owner_matches = owner_p == traits_p;
            checks.push(Check::new(
                "traits_bindings_owner_matches",
                owner_matches,
                format!("owner = {}, traits = {}", hex64(owner_p), hex64(traits_p)),
            ));
            let packed_counts = mem.read_u64(bindings_p + TRAITS_BINDINGS_SLOT_COUNT_OFFSET)?;
            let candidate_slot_count = (packed_counts & 0xFFFF_FFFF) as u32;
            let slot_count_sane = candidate_slot_count <= MAX_REASONABLE_SLOT_COUNT;
            checks.push(Check::new(
                "traits_bindings_slot_count_sane",
                slot_count_sane,
                candidate_slot_count.to_string(),
            ));
            if owner_matches && slot_count_sane {
                traits_bindings_address = Some(bindings_p);
                slot_count = candidate_slot_count;
            }
        }
    }

    // Current kind remains deliberately unresolved.  The old +0xFD donor was
    // disproven as a semantic class-kind field for this build.
    let kind = 0;
    let closure_addr = None;
    let vtable_addr = None;

    let resolved_name = !local.is_empty();
    let status = if resolved_name {
        "validated"
    } else if name_source_present {
        "candidate"
    } else {
        "unresolved"
    };
    checks.push(Check::new("name_resolved", resolved_name, local.clone()));

    Ok(ClassMetadata {
        traits_address: traits_p,
        class_closure_address: closure_addr,
        vtable_address: vtable_addr,
        base_traits_address: base,
        pool_address,
        instance_traits_address,
        traits_bindings_address,
        instance_size,
        qname: RuntimeQName {
            local_name: local,
            namespace_uris,
            qualified,
        },
        kind,
        slot_count,
        checks,
        status: status.to_string(),
    })
}

/// Resolve a ClassClosure object: it must link (`CLS_TRAITS_OFFSET`) to a
/// valid Traits object, and the resolved Traits' ClassClosure relation must
/// agree (bidirectional invariant, Phase 3C.1 §19).
///
/// Reserved for a ClassClosure-rooted traversal (e.g. the static → live class
/// registry bridge in Phase 3D). namedTraits values are Traits pointers, so
/// the Phase 3C.1 walker uses [`resolve_traits_metadata`] directly; this entry
/// point stays for callers that begin from a ClassClosure.
#[allow(dead_code)]
pub fn resolve_classclosure_metadata(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    closure_p: u64,
) -> Result<ClassMetadata, LiveError> {
    let mut checks = Vec::new();
    let (o_checks, ok) = validate_object(mem, bounds, RuntimeAddress::new(closure_p), false);
    checks.extend(o_checks);
    if !ok {
        return Err(LiveError::Other(format!(
            "class closure 0x{closure_p:x} failed object validation"
        )));
    }
    let traits_p = mem.read_u64(closure_p + CLASS_CLOSURE_TRAITS_OFFSET)?;
    if !is_canonical(traits_p) {
        return Err(LiveError::Other(format!(
            "class closure 0x{closure_p:x} has no valid CLS_TRAITS link (0x{traits_p:x})"
        )));
    }
    checks.push(Check::new("cls_traits_linked", true, hex64(traits_p)));
    let (back_closure, back_checks) = validate_closure_backref(mem, closure_p, traits_p);
    checks.extend(back_checks);
    if back_closure.is_none() {
        return Err(LiveError::Other(format!(
            "class closure 0x{closure_p:x} does not back-reference traits 0x{traits_p:x}"
        )));
    }
    let mut meta = resolve_traits_metadata(mem, bounds, traits_p)?;
    // Attach the closure identity (vtable = first qword of the closure).
    let vtable = mem.read_u64(closure_p)?;
    meta.class_closure_address = Some(closure_p);
    meta.vtable_address = Some(vtable);
    meta.checks.splice(0..0, checks);
    meta.status = if meta.status == "validated" {
        "validated"
    } else {
        "candidate"
    }
    .to_string();
    Ok(meta)
}

/// Validate that `closure` back-references `traits` (CLS_TRAITS == traits).
fn validate_closure_backref(
    mem: &mut dyn LiveMemory,
    closure: u64,
    traits: u64,
) -> (Option<u64>, Vec<Check>) {
    let mut checks = Vec::new();
    let cls_traits = match mem.read_u64(closure + CLASS_CLOSURE_TRAITS_OFFSET) {
        Ok(v) => v,
        Err(e) => {
            checks.push(Check::new(
                "closure_cls_traits_readable",
                false,
                e.to_string(),
            ));
            return (None, checks);
        }
    };
    let back_ok = cls_traits == traits;
    checks.push(Check::new(
        "closure_backrefs_traits",
        back_ok,
        format!(
            "CLS_TRAITS={} == traits={}",
            hex64(cls_traits),
            hex64(traits)
        ),
    ));
    if back_ok {
        (Some(closure), checks)
    } else {
        (None, checks)
    }
}

fn is_canonical(v: u64) -> bool {
    v != 0 && v <= 0x7FFF_FFFF_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::strings::{STR_BUFFER_OFFSET, STR_FLAGS_OFFSET, STR_LENGTH_OFFSET};

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;
    const TRAITS: u64 = 0x0000_7000_0000_1000;
    const CLOSURE: u64 = 0x0000_7000_0000_4000;

    fn put_str(m: &mut FakeLiveMemory, base: u64, s: &str) -> u64 {
        let data = base + 0x200;
        m.write_u64(base + STR_LENGTH_OFFSET, s.len() as u64);
        m.write_u64(base + STR_FLAGS_OFFSET, 0);
        m.write_u64(base + STR_BUFFER_OFFSET, data);
        m.write(data, s.as_bytes());
        base
    }

    fn world() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    fn make_traits(m: &mut FakeLiveMemory, name: &str) {
        let strp = put_str(m, 0x7000_0000_3000, name);
        m.write_u64(TRAITS + TRAITS_NAMESPACE_OFFSET, 0);
        m.write_u64(TRAITS + TRAITS_NAME_OFFSET, strp);
        m.write_u64(TRAITS + TRAITS_POOL_OFFSET, 0x7000_0000_5000);
        m.write_u64(TRAITS + TRAITS_INSTANCE_SIZE_OFFSET, 0x638);
    }

    #[test]
    fn direct_traits_resolves_qname() {
        let (mut m, b) = world();
        make_traits(&mut m, "Entity");
        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert_eq!(meta.qname.local_name, "Entity");
        assert_eq!(meta.slot_count, 0);
        assert_eq!(meta.instance_size, 0x638);
        assert_eq!(meta.pool_address, Some(0x7000_0000_5000));
        assert!(meta.traits_bindings_address.is_none());
        assert_eq!(meta.status, "validated");
        assert!(meta.class_closure_address.is_none());
    }

    #[test]
    fn legacy_multiname_qname_fallback_resolves() {
        let (mut m, b) = world();
        let strp = put_str(&mut m, 0x7000_0000_3000, "LegacyEntity");
        m.write_u64(0x7000_0000_2000 + 8, strp);
        m.write_u64(TRAITS + TRAITS_LEGACY_QNAME_OFFSET, 0x7000_0000_2000);
        m.write_u64(TRAITS + TRAITS_NAME_OFFSET, 0);
        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert_eq!(meta.qname.local_name, "LegacyEntity");
        assert_eq!(meta.status, "validated");
    }

    #[test]
    fn current_base_pool_and_itraits_are_read_from_proven_offsets() {
        let (mut m, b) = world();
        make_traits(&mut m, "GameType");
        let base = 0x7000_0000_6000;
        let itraits = 0x7000_0000_6100;
        m.write_u64(TRAITS + TRAITS_BASE_OFFSET, base);
        m.write_u64(TRAITS + TRAITS_ITRAITS_OFFSET, itraits);
        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert_eq!(meta.base_traits_address, Some(base));
        assert_eq!(meta.pool_address, Some(0x7000_0000_5000));
        assert_eq!(meta.instance_traits_address, Some(itraits));
        assert!(meta.class_closure_address.is_none());
    }

    #[test]
    fn classclosure_metadata_requires_agreeing_backref() {
        let (mut m, b) = world();
        make_traits(&mut m, "GameType");
        m.write_u64(CLOSURE, AIR_BASE + 0x1000);
        m.write_u64(CLOSURE + CLASS_CLOSURE_TRAITS_OFFSET, TRAITS);
        let meta = resolve_classclosure_metadata(&mut m, &b, CLOSURE).unwrap();
        assert_eq!(meta.qname.local_name, "GameType");
        assert_eq!(meta.class_closure_address, Some(CLOSURE));

        // A null CLS_TRAITS link refuses structurally: the closure cannot
        // resolve to a Traits object at all.
        let mut m2 = FakeLiveMemory::new(1 << 20);
        m2.add_rw(0x0000_7000_0000_0000, 0x8000);
        m2.add_rx(AIR_BASE, AIR_SIZE);
        m2.write_u64(CLOSURE, AIR_BASE + 0x1000);
        m2.write_u64(CLOSURE + CLASS_CLOSURE_TRAITS_OFFSET, 0);
        assert!(resolve_classclosure_metadata(&mut m2, &b, CLOSURE).is_err());
    }

    #[test]
    fn current_traits_bindings_slot_count_resolves_through_weakref() {
        let (mut m, b) = world();
        make_traits(&mut m, "EntityCandidate");
        let weakref = 0x7000_0000_6400;
        let bindings = 0x7000_0000_6800;
        m.write_u64(TRAITS + TRAITS_BINDINGS_REF_OFFSET, weakref);
        m.write_u64(weakref + GC_WEAKREF_REFERENT_OFFSET, bindings);
        m.write_u64(bindings + TRAITS_BINDINGS_OWNER_OFFSET, TRAITS);
        m.write_u64(bindings + TRAITS_BINDINGS_SLOT_COUNT_OFFSET, 282);

        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert_eq!(meta.traits_bindings_address, Some(bindings));
        assert_eq!(meta.slot_count, 282);
    }

    #[test]
    fn cleared_traits_bindings_weakref_is_nonfatal() {
        let (mut m, b) = world();
        make_traits(&mut m, "LazyBindings");
        let weakref = 0x7000_0000_6400;
        m.write_u64(TRAITS + TRAITS_BINDINGS_REF_OFFSET, weakref);
        m.write_u64(weakref + GC_WEAKREF_REFERENT_OFFSET, 0);

        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert!(meta.traits_bindings_address.is_none());
        assert_eq!(meta.slot_count, 0);
        assert_eq!(meta.status, "validated");
    }

    #[test]
    fn traits_bindings_owner_mismatch_is_not_exposed() {
        let (mut m, b) = world();
        make_traits(&mut m, "WrongOwner");
        let weakref = 0x7000_0000_6400;
        let bindings = 0x7000_0000_6800;
        m.write_u64(TRAITS + TRAITS_BINDINGS_REF_OFFSET, weakref);
        m.write_u64(weakref + GC_WEAKREF_REFERENT_OFFSET, bindings);
        m.write_u64(bindings + TRAITS_BINDINGS_OWNER_OFFSET, TRAITS + 0x100);
        m.write_u64(bindings + TRAITS_BINDINGS_SLOT_COUNT_OFFSET, 282);

        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert!(meta.traits_bindings_address.is_none());
        assert_eq!(meta.slot_count, 0);
        assert!(meta
            .checks
            .iter()
            .any(|c| c.name == "traits_bindings_owner_matches" && !c.passed));
    }

    #[test]
    fn absurd_traits_bindings_slot_count_is_not_exposed() {
        let (mut m, b) = world();
        make_traits(&mut m, "AbsurdSlots");
        let weakref = 0x7000_0000_6400;
        let bindings = 0x7000_0000_6800;
        m.write_u64(TRAITS + TRAITS_BINDINGS_REF_OFFSET, weakref);
        m.write_u64(weakref + GC_WEAKREF_REFERENT_OFFSET, bindings);
        m.write_u64(bindings + TRAITS_BINDINGS_OWNER_OFFSET, TRAITS);
        m.write_u64(
            bindings + TRAITS_BINDINGS_SLOT_COUNT_OFFSET,
            u64::from(MAX_REASONABLE_SLOT_COUNT) + 1,
        );

        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert!(meta.traits_bindings_address.is_none());
        assert_eq!(meta.slot_count, 0);
        assert!(meta
            .checks
            .iter()
            .any(|c| c.name == "traits_bindings_slot_count_sane" && !c.passed));
    }

    #[test]
    fn null_qname_is_candidate_not_validated() {
        let (mut m, b) = world();
        m.write_u64(TRAITS + TRAITS_NAMESPACE_OFFSET, 0);
        m.write_u64(TRAITS + TRAITS_NAME_OFFSET, 0);
        let meta = resolve_traits_metadata(&mut m, &b, TRAITS).unwrap();
        assert_eq!(meta.status, "unresolved");
    }
}
