//! Active PoolObject validation + Multiname registry pointer discovery.
//!
//! Routes (scoped anchors):
//!   Q1 = *[P + playeravmcore::ACTIVE_POOL_OFFSET (0xAE8)]
//!   Q2 = *[T + playertoplevel::POOL_OBJECT_OFFSET (0x100)]
//!   promoted only when Q1 == Q2 (or a single route plus a strong vtable
//!   fingerprint).
//!
//! Phase 3C.2 static repin (current Adobe AIR build): the PoolObject constructor
//! at AIR RVA 0x000FCCBC constructs the four Multiname registry objects in the
//! same order as public avmplus PoolObject source:
//!   +0x0F8 m_loadedTraits
//!   +0x100 m_cachedTraits
//!   +0x108 m_loadedScripts
//!   +0x110 m_cachedScripts
//!
//! The former Phase 3C.1 donor anchor `Q+0x188` is NOT namedTraits on this
//! build. It is the GC/context word inside the embedded `_method_name_indices`
//! DataList that starts at `Q+0x180`. The observed `*[Q+0x188]` aliases the
//! already-known MMgc/GC context, which is why the old probe could never
//! validate a MultinameTraitsHashtable there.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeAddress;
use crate::live::runtime::mnht::is_canonical_ptr;
use crate::live::runtime::probe::{validate_object, Check, ModuleBounds};

pub const P_ACTIVE_POOL_OFFSET: u64 = 0xAE8;
pub const T_POOL_OBJECT_OFFSET: u64 = 0x100;

/// Current-build PoolObject Multiname registry fields, statically repinned from
/// the constructor and cross-checked against public avmplus PoolObject source.
pub const Q_LOADED_TRAITS_OFFSET: u64 = 0x0F8;
pub const Q_CACHED_TRAITS_OFFSET: u64 = 0x100;
pub const Q_LOADED_SCRIPTS_OFFSET: u64 = 0x108;
pub const Q_CACHED_SCRIPTS_OFFSET: u64 = 0x110;

/// PoolObject validation outcome. `named_traits_address` is the freshly
/// derived current-build `m_loadedTraits` pointer (`*[Q + 0xF8]`). Its
/// container layout is validated separately by [`crate::live::runtime::mnht`].
#[derive(Debug, Clone)]
pub struct PoolValidation {
    pub q: u64,
    pub q2: u64,
    pub routes_agree: bool,
    pub pool_ok: bool,
    pub named_traits_address: Option<u64>,
    pub checks: Vec<Check>,
}

impl PoolValidation {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "pool_candidate_q": hex64(self.q),
            "pool_candidate_q2": hex64(self.q2),
            "routes_agree": self.routes_agree,
            "pool_validated": self.pool_ok,
            "named_traits_address": self.named_traits_address.map(hex64),
            "checks": self.checks.iter().map(|c| serde_json::json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
        })
    }
}

/// Validate the active PoolObject from P and T. Does **not** interpret the
/// child MultinameTraitsHashtable layout.
pub fn validate_pool(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    p: u64,
    t: u64,
) -> Result<PoolValidation, LiveError> {
    let mut checks = Vec::new();

    let q1_raw = mem
        .read_u64(p + P_ACTIVE_POOL_OFFSET)
        .map_err(|e| LiveError::Other(format!("P+0xAE8 unreadable: {e}")))?;
    let q2_raw = mem
        .read_u64(t + T_POOL_OBJECT_OFFSET)
        .map_err(|e| LiveError::Other(format!("T+0x100 unreadable: {e}")))?;
    checks.push(Check::new(
        "p_active_pool_readable",
        is_canonical_ptr(q1_raw),
        format!("*[P+0xAE8] = {}", hex64(q1_raw)),
    ));
    checks.push(Check::new(
        "t_pool_object_readable",
        is_canonical_ptr(q2_raw),
        format!("*[T+0x100] = {}", hex64(q2_raw)),
    ));
    let routes_agree = q1_raw == q2_raw && q1_raw != 0;
    checks.push(Check::new(
        "pool_routes_agree",
        routes_agree,
        format!("{} vs {}", hex64(q1_raw), hex64(q2_raw)),
    ));

    let mut pool_ok = false;
    if routes_agree {
        let (o_checks, ok) = validate_object(mem, bounds, RuntimeAddress::new(q1_raw), true);
        checks.extend(o_checks);
        pool_ok = ok;
    } else {
        checks.push(Check::new(
            "pool_promotion",
            false,
            "routes disagree; pool remains a candidate only".to_string(),
        ));
    }

    let named_traits_address = if pool_ok {
        match discover_named_traits(mem, q1_raw) {
            Some(nt) => {
                checks.push(Check::new(
                    "loaded_traits_pointer_discovered",
                    true,
                    format!("*[Q+0xF8] = {}", hex64(nt)),
                ));
                Some(nt)
            }
            None => {
                checks.push(Check::new(
                    "loaded_traits_pointer_discovered",
                    false,
                    "*[Q+0xF8] null/unreadable".to_string(),
                ));
                None
            }
        }
    } else {
        None
    };

    Ok(PoolValidation {
        q: q1_raw,
        q2: q2_raw,
        routes_agree,
        pool_ok,
        named_traits_address,
        checks,
    })
}

/// Read one PoolObject registry field as a canonical readable pointer.
pub fn pool_registry_field(
    mem: &mut dyn LiveMemory,
    q: u64,
    offset: u64,
) -> Result<Option<u64>, LiveError> {
    let raw = mem.read_u64(q + offset)?;
    Ok(if is_canonical_ptr(raw) && mem.is_readable_span(raw, 8) {
        Some(raw)
    } else {
        None
    })
}

/// Discover the primary class registry: `m_loadedTraits = *[Q + 0xF8]`.
pub fn discover_named_traits(mem: &mut dyn LiveMemory, q: u64) -> Option<u64> {
    pool_registry_field(mem, q, Q_LOADED_TRAITS_OFFSET)
        .ok()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;
    const P: u64 = 0x0000_7000_0000_1000;
    const T: u64 = 0x0000_7000_0000_2000;
    const Q: u64 = 0x0000_7000_0000_3000;
    const NT: u64 = 0x0000_7000_0000_4000;

    fn world() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        for o in [P, T, Q] {
            m.write_u64(o, AIR_BASE + 0x1000);
        }
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn pool_validates_when_routes_agree() {
        let (mut m, b) = world();
        m.write_u64(P + P_ACTIVE_POOL_OFFSET, Q);
        m.write_u64(T + T_POOL_OBJECT_OFFSET, Q);
        m.write_u64(Q + Q_LOADED_TRAITS_OFFSET, NT);
        let r = validate_pool(&mut m, &b, P, T).unwrap();
        assert!(r.routes_agree);
        assert!(r.pool_ok);
        assert_eq!(r.named_traits_address, Some(NT));
    }

    #[test]
    fn pool_route_disagreement_is_candidate_only() {
        let (mut m, b) = world();
        m.write_u64(P + P_ACTIVE_POOL_OFFSET, Q);
        m.write_u64(T + T_POOL_OBJECT_OFFSET, Q + 0x100);
        let r = validate_pool(&mut m, &b, P, T).unwrap();
        assert!(!r.routes_agree);
        assert!(!r.pool_ok);
        assert!(r.named_traits_address.is_none());
    }

    #[test]
    fn pool_stays_valid_when_loaded_traits_null() {
        let (mut m, b) = world();
        m.write_u64(P + P_ACTIVE_POOL_OFFSET, Q);
        m.write_u64(T + T_POOL_OBJECT_OFFSET, Q);
        m.write_u64(Q + Q_LOADED_TRAITS_OFFSET, 0);
        let r = validate_pool(&mut m, &b, P, T).unwrap();
        assert!(r.pool_ok);
        assert!(r.named_traits_address.is_none());
    }

    #[test]
    fn current_registry_fields_probed_independently() {
        let (mut m, _) = world();
        m.write_u64(Q + Q_LOADED_TRAITS_OFFSET, NT);
        m.write_u64(Q + Q_CACHED_TRAITS_OFFSET, NT + 0x80);
        m.write_u64(Q + Q_LOADED_SCRIPTS_OFFSET, NT + 0x100);
        m.write_u64(Q + Q_CACHED_SCRIPTS_OFFSET, NT + 0x180);
        assert_eq!(
            pool_registry_field(&mut m, Q, Q_LOADED_TRAITS_OFFSET).unwrap(),
            Some(NT)
        );
        assert_eq!(
            pool_registry_field(&mut m, Q, Q_CACHED_TRAITS_OFFSET).unwrap(),
            Some(NT + 0x80)
        );
        assert_eq!(
            pool_registry_field(&mut m, Q, Q_LOADED_SCRIPTS_OFFSET).unwrap(),
            Some(NT + 0x100)
        );
        assert_eq!(
            pool_registry_field(&mut m, Q, Q_CACHED_SCRIPTS_OFFSET).unwrap(),
            Some(NT + 0x180)
        );
    }

    #[test]
    fn phase3c1_false_offset_is_not_used_for_discovery() {
        let (mut m, b) = world();
        m.write_u64(P + P_ACTIVE_POOL_OFFSET, Q);
        m.write_u64(T + T_POOL_OBJECT_OFFSET, Q);
        m.write_u64(Q + Q_LOADED_TRAITS_OFFSET, NT);
        m.write_u64(Q + 0x188, NT + 0x200);
        let r = validate_pool(&mut m, &b, P, T).unwrap();
        assert_eq!(r.named_traits_address, Some(NT));
        assert_ne!(r.named_traits_address, Some(NT + 0x200));
    }

    #[test]
    fn non_canonical_pool_pointers_rejected() {
        let (mut m, b) = world();
        m.write_u64(P + P_ACTIVE_POOL_OFFSET, 0xDEAD_BEEF_DEAD_BEEF);
        m.write_u64(T + T_POOL_OBJECT_OFFSET, 0xDEAD_BEEF_DEAD_BEEF);
        let r = validate_pool(&mut m, &b, P, T).unwrap();
        assert!(r.routes_agree);
        assert!(!r.pool_ok);
        assert!(r.named_traits_address.is_none());
    }
}
