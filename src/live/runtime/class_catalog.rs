//! Gated runtime class-catalog walker (Phase 3C.2).
//!
//! Walks a validated `MultinameTraitsHashtable` reached from the current-build
//! `PoolObject::m_loadedTraits` field (historical artifact name: `namedTraits`).
//! The table resolver normalizes current wrapped storage and historical direct
//! storage to an effective Quad base, which this walker then iterates:
//!
//! ```text
//! for each direct Quad (stride 0x20):
//!   name == 0            -> empty slot, skip
//!   name Stringp         -> read_runtime_string directly (NOT a Multiname)
//!   value = Traits*      -> resolve_traits_metadata directly (NOT a guess)
//!   require Quad.name == Traits qname local name for a validated class
//!   optionally follow Traits -> ClassClosure (bidirectional backref)
//! ```
//!
//! No generic `entries_buffer + 0x10` bucket header is used. No
//! ClassClosure-or-Traits guessing. No heap scan. No instance reads.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeStringAddress;
use crate::live::runtime::anchors::AnchorSet;
use crate::live::runtime::mnht::{read_quad, MultinameTraitsTable, MAX_MNHT_QUADS};
use crate::live::runtime::names::namespace_uri;
use crate::live::runtime::probe::{Check, ModuleBounds};
use crate::live::runtime::strings::read_runtime_string;
use crate::live::runtime::traits::{resolve_traits_metadata, ClassMetadata};

/// Hard safety ceiling for classes recorded per walk.
pub const MAX_CLASSES_HARD: usize = 2048;
/// Maximum audit entries kept (bounded; the full count is still tracked).
pub const MAX_AUDIT_ENTRIES: u64 = 256;

/// The variable parts of an audit entry (kept in one struct so the push
/// helper stays under the clippy argument budget).
struct AuditParts {
    name: String,
    namespace_uri: Option<String>,
    traits_name: String,
    name_matches: bool,
    status: String,
    checks: Vec<Check>,
}

/// One audited Quad from the namedTraits table.
#[derive(Debug, Clone)]
pub struct QuadAuditEntry {
    pub index: u64,
    pub quad_address: u64,
    pub name_address: u64,
    pub name: String,
    pub namespace_address: u64,
    pub namespace_uri: Option<String>,
    pub traits_address: u64,
    pub traits_name: String,
    pub name_matches_traits: bool,
    pub status: String, // empty | validated | candidate | rejected
    pub checks: Vec<Check>,
}

impl QuadAuditEntry {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "index": self.index,
            "quad_address": hex64(self.quad_address),
            "name_address": hex64(self.name_address),
            "name": self.name,
            "namespace_address": hex64(self.namespace_address),
            "namespace_uri": self.namespace_uri,
            "traits_address": hex64(self.traits_address),
            "traits_name": self.traits_name,
            "name_matches_traits": self.name_matches_traits,
            "status": self.status,
            "checks": self.checks.iter().map(|c| serde_json::json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
        })
    }
}

/// Result of a class walk.
#[derive(Debug, Clone)]
pub struct ClassWalkResult {
    /// The validated namedTraits table address this walk consumed.
    pub table_address: u64,
    pub gates: Vec<Check>,
    pub gated: bool,
    pub gate_reason: String,
    pub classes: Vec<ClassMetadata>,
    pub quads_scanned: u64,
    pub occupied: u64,
    pub empty: u64,
    pub invalid: u64,
    pub quad_audit: Vec<QuadAuditEntry>,
    pub found: std::collections::BTreeMap<String, u64>, // name -> traits addr
}

/// Evaluate the walker gates.
pub fn evaluate_gates(
    _mem: &mut dyn LiveMemory,
    _bounds: &ModuleBounds,
    pool_ok: bool,
    table: &MultinameTraitsTable,
    anchors: &AnchorSet,
) -> (Vec<Check>, bool, String) {
    let mut gates = Vec::new();
    gates.push(Check::new(
        "pool_validated",
        pool_ok,
        "two independent pool routes must agree".to_string(),
    ));
    let layout_ok = table.status == "strong_candidate" || table.status == "confirmed_for_build";
    gates.push(Check::new(
        "named_traits_layout_confirmed",
        layout_ok,
        format!("MultinameTraitsHashtable status '{}'", table.status),
    ));
    let string_pinned = anchors.offset("string", "LENGTH_OFFSET").is_ok()
        && anchors.offset("string", "DATA_OFFSET").is_ok()
        && anchors.offset("string", "FLAGS_OFFSET").is_ok();
    gates.push(Check::new(
        "string_layout_pinned",
        string_pinned,
        "LENGTH/DATA/FLAGS usable in the anchor subset".to_string(),
    ));
    let qname_ok = anchors.offset("traits_v3", "QNAME_OFFSET").is_ok();
    gates.push(Check::new(
        "traits_qname_anchor",
        qname_ok,
        "traits_v3::QNAME_OFFSET usable".to_string(),
    ));
    let gated = !(pool_ok && layout_ok && string_pinned && qname_ok);
    let reason = if gated {
        vec![
            (pool_ok, "pool not validated"),
            (
                layout_ok,
                "namedTraits MultinameTraitsHashtable layout not confirmed",
            ),
            (string_pinned, "string layout not pinned"),
            (qname_ok, "traits qname anchor missing"),
        ]
        .into_iter()
        .filter(|(ok, _)| !*ok)
        .map(|(_, s)| s.to_string())
        .collect::<Vec<_>>()
        .join("; ")
    } else {
        String::new()
    };
    (gates, gated, reason)
}

/// Walk the namedTraits table (gated on pool + confirmed layout + pins).
pub fn walk_classes(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    pool_ok: bool,
    table: &MultinameTraitsTable,
    anchors: &AnchorSet,
    wanted: &[&str],
    max_classes: usize,
) -> Result<ClassWalkResult, LiveError> {
    let class_limit = max_classes.clamp(1, MAX_CLASSES_HARD);
    let (gates, gated, reason) = evaluate_gates(mem, bounds, pool_ok, table, anchors);
    if gated {
        return Ok(ClassWalkResult {
            table_address: table.table_address,
            gates,
            gated: true,
            gate_reason: reason,
            classes: Vec::new(),
            quads_scanned: 0,
            occupied: 0,
            empty: 0,
            invalid: 0,
            quad_audit: Vec::new(),
            found: Default::default(),
        });
    }
    let mut classes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut found: std::collections::BTreeMap<String, u64> = Default::default();
    let mut quad_audit: Vec<QuadAuditEntry> = Vec::new();
    let mut scanned = 0u64;
    let mut occupied = 0u64;
    let mut empty = 0u64;
    let mut invalid = 0u64;
    let end = table.num_quads.min(MAX_MNHT_QUADS);
    for i in 0..end {
        scanned += 1;
        let Ok(quad) = read_quad(mem, table.m_quads, i) else {
            invalid += 1;
            continue;
        };
        if quad.name == 0 {
            empty += 1;
            if quad_audit.len() < MAX_AUDIT_ENTRIES as usize {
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
                        status: "empty".to_string(),
                        checks: Vec::new(),
                    },
                );
            }
            continue;
        }
        occupied += 1;
        let mut checks = Vec::new();
        let name_str = match read_runtime_string(mem, RuntimeStringAddress::new(quad.name)) {
            Ok(s) => {
                checks.push(Check::new(
                    "name_string_readable",
                    true,
                    format!("'{}'", s.string),
                ));
                s.string
            }
            Err(e) => {
                invalid += 1;
                checks.push(Check::new("name_string_readable", false, e.to_string()));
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
            }
        };
        if name_str.is_empty() {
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
        }
        let meta = match resolve_traits_metadata(mem, bounds, quad.traits) {
            Ok(m) => m,
            Err(e) => {
                invalid += 1;
                checks.push(Check::new("traits_resolved", false, e.to_string()));
                push_audit(
                    &mut quad_audit,
                    i,
                    table,
                    &quad,
                    AuditParts {
                        name: name_str,
                        namespace_uri: None,
                        traits_name: String::new(),
                        name_matches: false,
                        status: "invalid_traits".to_string(),
                        checks,
                    },
                );
                continue;
            }
        };
        let matches = meta.qname.local_name == name_str;
        let ns_uri = if quad.namespace != 0 {
            namespace_uri(mem, quad.namespace).ok()
        } else {
            None
        };
        checks.push(Check::new(
            "traits_resolved",
            true,
            format!("'{}'", meta.qname.local_name),
        ));
        checks.push(Check::new(
            "quad_name_matches_traits_qname",
            matches,
            format!("quad '{}' vs traits '{}'", name_str, meta.qname.local_name),
        ));
        let entry_status = if matches && meta.status == "validated" {
            "validated"
        } else if matches {
            "candidate"
        } else {
            "rejected"
        };
        push_audit(
            &mut quad_audit,
            i,
            table,
            &quad,
            AuditParts {
                name: name_str.clone(),
                namespace_uri: ns_uri,
                traits_name: meta.qname.local_name.clone(),
                name_matches: matches,
                status: entry_status.to_string(),
                checks,
            },
        );
        if matches && seen.insert(meta.traits_address) {
            found.entry(name_str.clone()).or_insert(meta.traits_address);
            classes.push(meta);
            if classes.len() >= class_limit {
                break;
            }
        }
    }
    classes.sort_by(|a, b| a.qname.local_name.cmp(&b.qname.local_name));

    let _ = wanted; // wanted names are resolved via `found` by the caller

    Ok(ClassWalkResult {
        table_address: table.table_address,
        gates,
        gated: false,
        gate_reason: String::new(),
        classes,
        quads_scanned: scanned,
        occupied,
        empty,
        invalid,
        quad_audit,
        found,
    })
}

fn push_audit(
    audit: &mut Vec<QuadAuditEntry>,
    index: u64,
    table: &MultinameTraitsTable,
    quad: &crate::live::runtime::mnht::Quad,
    parts: AuditParts,
) {
    if audit.len() >= MAX_AUDIT_ENTRIES as usize {
        return;
    }
    audit.push(QuadAuditEntry {
        index,
        quad_address: table.m_quads + index * table.quad_stride,
        name_address: quad.name,
        name: parts.name,
        namespace_address: quad.namespace,
        namespace_uri: parts.namespace_uri,
        traits_address: quad.traits,
        traits_name: parts.traits_name,
        name_matches_traits: parts.name_matches,
        status: parts.status,
        checks: parts.checks,
    });
}

impl ClassWalkResult {
    pub fn to_json(&self) -> serde_json::Value {
        let wanted_hits: Vec<serde_json::Value> =
            ["Object", "Entity", "GameType", "CameraController"]
                .iter()
                .map(|w| {
                    let addr = self.found.get(*w).copied();
                    serde_json::json!({
                        "name": w,
                        "resolved": addr.is_some(),
                        "traits_address": addr.map(hex64),
                    })
                })
                .collect();
        serde_json::json!({
            "gated": self.gated,
            "table_address": hex64(self.table_address),
            "gate_reason": self.gate_reason,
            "gates": self.gates.iter().map(|c| serde_json::json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
            "quads_scanned": self.quads_scanned,
            "occupied": self.occupied,
            "empty": self.empty,
            "invalid": self.invalid,
            "class_count": self.classes.len(),
            "classes": self.classes.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
            "quad_audit": self.quad_audit.iter().map(|q| q.to_json()).collect::<Vec<_>>(),
            "wanted": wanted_hits,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::anchors::ScopedAnchor;
    use crate::live::runtime::mnht::{
        MultinameTraitsTable, QUAD_METADATA_OFFSET, QUAD_NAMESPACE_OFFSET, QUAD_NAME_OFFSET,
        QUAD_STRIDE, QUAD_TRAITS_OFFSET,
    };
    use crate::live::runtime::strings::{STR_BUFFER_OFFSET, STR_FLAGS_OFFSET, STR_LENGTH_OFFSET};

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;
    const QUADS: u64 = 0x0000_7000_0000_5000;
    const STR_BASE: u64 = 0x0000_7000_0001_0000;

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
        m.add_rw(0x0000_7000_0000_0000, 0x20000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    fn anchors() -> AnchorSet {
        fn rec(q: &str, s: &str, v: i64, st: &str) -> ScopedAnchor {
            ScopedAnchor {
                qualified_symbol: q.to_string(),
                symbol: s.to_string(),
                value: v,
                hex: format!("0x{v:X}"),
                category: "field_offset".to_string(),
                source_line: 0,
                comment: String::new(),
                status: st.to_string(),
                conflicts: Vec::new(),
            }
        }
        AnchorSet::from_records(vec![
            rec(
                "…::string::LENGTH_OFFSET",
                "LENGTH_OFFSET",
                0x20,
                "pinned_reference",
            ),
            rec(
                "…::string::DATA_OFFSET",
                "DATA_OFFSET",
                0x10,
                "pinned_reference",
            ),
            rec(
                "…::string::FLAGS_OFFSET",
                "FLAGS_OFFSET",
                0x24,
                "pinned_reference",
            ),
            rec(
                "…::traits_v3::QNAME_OFFSET",
                "QNAME_OFFSET",
                0x88,
                "reference_only",
            ),
        ])
    }

    /// Build a validated MNHT table + one Traits object per name whose qname
    /// agrees with the Quad name.
    fn build_table(m: &mut FakeLiveMemory, names: &[&str]) -> MultinameTraitsTable {
        for (i, name) in names.iter().enumerate() {
            let strp = STR_BASE + (i as u64) * 0x40;
            put_str(m, strp, name);
            let slot = QUADS + (i as u64) * QUAD_STRIDE;
            m.write_u64(slot + QUAD_NAME_OFFSET, strp);
            m.write_u64(slot + QUAD_NAMESPACE_OFFSET, 0);
            let traits = 0x0000_7000_0000_9000 + (i as u64) * 0x100;
            m.write_u64(slot + QUAD_TRAITS_OFFSET, traits);
            m.write_u64(slot + QUAD_METADATA_OFFSET, 0);
            // Traits qname -> a Multiname whose name string is the same
            // String. The Multiname lives at traits + 0x40 (no overlap with
            // the 0x88 qname slot or any traits field).
            let mn = traits + 0x40;
            m.write_u64(traits + 0x88, mn);
            m.write_u64(mn + 0x8, strp);
            m.write_u64(traits + 0xFD, 3);
            m.write_u64(traits + 0xF0, 8);
        }
        // numQuads = next power of two >= names.len()
        let num_quads = names.len().max(1).next_power_of_two() as u64;
        MultinameTraitsTable {
            table_address: 0x0000_7000_0000_4000,
            m_quads: QUADS,
            size: names.len() as u64,
            num_quads,
            m_quads_offset: 0x10,
            size_offset: 0x18,
            num_quads_offset: 0x1C,
            quad_stride: QUAD_STRIDE,
            status: "confirmed_for_build".to_string(),
            checks: Vec::new(),
        }
    }

    #[test]
    fn walker_resolves_object_entity_gametype() {
        let (mut m, b) = world();
        let table = build_table(&mut m, &["Object", "Entity", "GameType"]);
        let a = anchors();
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        assert!(!r.gated, "gates: {:?} reason: {}", r.gates, r.gate_reason);
        assert!(r.found.contains_key("Entity"));
        assert!(r.found.contains_key("GameType"));
        assert!(r.found.contains_key("Object"));
        assert_eq!(r.classes.len(), 3);
        assert_eq!(r.occupied, 3);
        assert_eq!(r.empty, 1); // numQuads 4, 3 occupied
    }

    #[test]
    fn walker_refuses_when_layout_not_confirmed() {
        let (mut m, b) = world();
        let mut table = build_table(&mut m, &["Entity"]);
        table.status = "candidate".to_string();
        let a = anchors();
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        assert!(r.gated);
        assert!(r.classes.is_empty());
    }

    #[test]
    fn walker_refuses_when_pool_not_validated() {
        let (mut m, b) = world();
        let table = build_table(&mut m, &["Entity"]);
        let a = anchors();
        let r = walk_classes(&mut m, &b, false, &table, &a, &["Entity"], 256).unwrap();
        assert!(r.gated);
    }

    #[test]
    fn walker_refuses_without_string_pins() {
        let (mut m, b) = world();
        let table = build_table(&mut m, &["Entity"]);
        let a = AnchorSet::from_records(vec![]);
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        assert!(r.gated);
    }

    #[test]
    fn quad_name_qname_mismatch_rejected() {
        let (mut m, b) = world();
        let mut table = build_table(&mut m, &["Entity"]);
        // Point the Traits qname at a different string.
        let other = put_str(&mut m, STR_BASE + 0x4000, "OtherThing");
        let traits = 0x0000_7000_0000_9000;
        let mn = traits + 0x40;
        m.write_u64(mn + 0x8, other);
        let a = anchors();
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        assert!(r.found.is_empty());
        assert!(r.classes.is_empty());
        assert_eq!(r.occupied, 1);
        let audit = r.quad_audit.iter().find(|q| q.index == 0).unwrap();
        assert_eq!(audit.status, "rejected");
        assert!(!audit.name_matches_traits);
        table.checks = Vec::new();
    }

    #[test]
    fn empty_quad_skipped() {
        let (mut m, b) = world();
        // 3 names -> numQuads 4, so quad 3 is a genuine empty slot.
        let table = build_table(&mut m, &["Entity", "GameType", "Object"]);
        let a = anchors();
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        assert_eq!(r.empty, 1);
        assert!(r.found.contains_key("Entity"));
    }

    #[test]
    fn walker_does_not_infer_classclosure_from_stale_traits_plus_28() {
        let (mut m, b) = world();
        let table = build_table(&mut m, &["Entity"]);
        let traits = 0x0000_7000_0000_9000;
        let closure = 0x0000_7000_0000_8000;
        // Historical donor evidence once treated Traits+0x28 as a ClassClosure
        // link. The current build does not: even a structurally plausible
        // closure/backref pair at that stale offset must not be promoted.
        m.write_u64(traits + 0x28, closure);
        m.write_u64(closure, AIR_BASE + 0x1000);
        m.write_u64(closure + 0x8, traits);
        let a = anchors();
        let r = walk_classes(&mut m, &b, true, &table, &a, &["Entity"], 256).unwrap();
        let meta = r
            .classes
            .iter()
            .find(|c| c.qname.local_name == "Entity")
            .unwrap();
        assert_eq!(meta.class_closure_address, None);
    }
}
