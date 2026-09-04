//! Genuine AS3-versus-ABC static verification.
//!
//! Compares a decompiled-AS3 class dump against an ABC-derived class dump by
//! class QName, field by field: names, declared types, pool kind, pool index,
//! byte offset, trait/declaration order, pool counts, instance size, and
//! implemented interfaces.
//!
//! Result categories:
//! `exact_match`, `structural_match`, `semantic_name_mismatch`,
//! `declared_type_mismatch`, `interface_mismatch`, `field_order_mismatch`,
//! `layout_mismatch`, `missing_from_as3`, `missing_from_abc`, `unresolved`.
//!
//! Interface comparison policy (also documented in docs/STATIC_VERIFICATION.md):
//! - `interface_match` is **set equality**, order-insensitive: the semantic
//!   interface set must be identical.
//! - declaration **order** is tracked separately as a note; an order-only
//!   difference never fails the class.
//! - a differing set produces an `interface_mismatch` field diff and the
//!   `interface_mismatch` status when nothing else differs.

use crate::model::{DumpReport, SlotKind};
use crate::static_analysis::abc::layout::{AbcClassLayout, AbcFieldLayout};
use crate::static_analysis::abc::AbcDumpReport;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticVerificationReport {
    pub schema_version: String,
    pub as3_source: String,
    pub abc_source: String,
    pub class_results: Vec<ClassVerification>,
    pub summary: VerificationSummary,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassVerification {
    pub qname: String,
    pub status: String,
    pub as3_fields: usize,
    pub abc_fields: usize,
    pub as3_instance_size: Option<String>,
    pub abc_instance_size: Option<String>,
    pub super_match: bool,
    pub interface_match: bool,
    pub pool_diffs: Vec<String>,
    pub field_diffs: Vec<FieldDiff>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDiff {
    pub field: String,
    pub kind: String,
    pub as3_value: Option<String>,
    pub abc_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationSummary {
    pub total_classes: usize,
    pub exact_matches: usize,
    pub structural_matches: usize,
    pub field_order_mismatches: usize,
    pub mismatches: usize,
    pub missing_from_as3: usize,
    pub missing_from_abc: usize,
}

/// Verify an AS3 dump against an ABC dump.
pub fn verify_static(
    as3: &DumpReport,
    abc: &AbcDumpReport,
    as3_source: &str,
    abc_source: &str,
) -> StaticVerificationReport {
    let mut class_results = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_as3 = std::collections::BTreeSet::new();

    for layout in &abc.classes {
        seen_as3.insert(layout.qname.clone());
        match as3.classes.get(&layout.qname) {
            Some(entry) => {
                class_results.push(verify_class(layout, entry));
            }
            None => {
                class_results.push(ClassVerification {
                    qname: layout.qname.clone(),
                    status: "missing_from_as3".into(),
                    as3_fields: 0,
                    abc_fields: layout.fields.len(),
                    as3_instance_size: None,
                    abc_instance_size: Some(layout.instance_size_hex.clone()),
                    super_match: false,
                    interface_match: false,
                    pool_diffs: Vec::new(),
                    field_diffs: Vec::new(),
                    notes: vec!["class present in ABC dump but absent from AS3 dump".into()],
                });
            }
        }
    }
    // Classes present only in AS3.
    for qname in as3.classes.keys() {
        if !seen_as3.contains(qname) {
            class_results.push(ClassVerification {
                qname: qname.clone(),
                status: "missing_from_abc".into(),
                as3_fields: as3.classes[qname].slots.len(),
                abc_fields: 0,
                as3_instance_size: Some(as3.classes[qname].instance_size.hex.clone()),
                abc_instance_size: None,
                super_match: false,
                interface_match: false,
                pool_diffs: Vec::new(),
                field_diffs: Vec::new(),
                notes: vec!["class present in AS3 dump but absent from ABC dump".into()],
            });
        }
    }

    let mut summary = VerificationSummary {
        total_classes: class_results.len(),
        exact_matches: 0,
        structural_matches: 0,
        field_order_mismatches: 0,
        mismatches: 0,
        missing_from_as3: 0,
        missing_from_abc: 0,
    };
    for cr in &class_results {
        match cr.status.as_str() {
            "exact_match" => summary.exact_matches += 1,
            "structural_match" => summary.structural_matches += 1,
            "field_order_mismatch" => summary.field_order_mismatches += 1,
            "missing_from_as3" => summary.missing_from_as3 += 1,
            "missing_from_abc" => summary.missing_from_abc += 1,
            _ => summary.mismatches += 1,
        }
    }
    if abc.warnings.iter().any(|w| w.contains("unresolved")) {
        warnings.push("abc dump contains unresolved references".into());
    }

    StaticVerificationReport {
        schema_version: "1".into(),
        as3_source: as3_source.to_string(),
        abc_source: abc_source.to_string(),
        class_results,
        summary,
        warnings,
    }
}

fn verify_class(layout: &AbcClassLayout, entry: &crate::model::ClassEntry) -> ClassVerification {
    let mut field_diffs = Vec::new();
    let mut notes = Vec::new();

    let as3_super = entry.super_qname.as_deref().unwrap_or("Object").to_string();
    let abc_super = layout
        .super_qname
        .clone()
        .unwrap_or_else(|| "Object".into());
    let super_match = normalize_super(&as3_super) == normalize_super(&abc_super);
    if !super_match {
        notes.push(format!(
            "superclass differs: AS3={as3_super} ABC={abc_super}"
        ));
    }

    // Interface comparison (documented policy in the module docs):
    // set equality decides `interface_match`; order is tracked separately.
    let as3_interfaces = &entry.interfaces;
    let abc_interfaces = &layout.interfaces;
    let interface_set_match = {
        let mut a: Vec<&str> = as3_interfaces.iter().map(|s| s.as_str()).collect();
        let mut b: Vec<&str> = abc_interfaces.iter().map(|s| s.as_str()).collect();
        a.sort_unstable();
        b.sort_unstable();
        a == b
    };
    let interface_order_match = as3_interfaces == abc_interfaces;
    if !interface_set_match {
        field_diffs.push(FieldDiff {
            field: "<interfaces>".into(),
            kind: "interface_mismatch".into(),
            as3_value: Some(as3_interfaces.join(",")),
            abc_value: Some(abc_interfaces.join(",")),
        });
    } else if !interface_order_match {
        notes.push(format!(
            "interface declaration order differs: AS3=[{}] ABC=[{}] (order-insensitive set match)",
            as3_interfaces.join(", "),
            abc_interfaces.join(", ")
        ));
    }
    let interface_match = interface_set_match;

    // Pool counts and instance size.
    let mut pool_diffs = Vec::new();
    let as3_pools = &entry.pools;
    let (au, aa, ad) = (
        as3_pools.u32_count,
        as3_pools.atom_count,
        as3_pools.double_count,
    );
    let (bu, ba, bd) = (layout.u32_count, layout.atom_count, layout.double_count);
    if (au, aa, ad) != (bu, ba, bd) {
        pool_diffs.push(format!("pools AS3=({au},{aa},{ad}) ABC=({bu},{ba},{bd})"));
    }
    if entry.instance_size.value != layout.instance_size {
        pool_diffs.push(format!(
            "instance size AS3=0x{:X} ABC=0x{:X}",
            entry.instance_size.value, layout.instance_size
        ));
    }

    // Declaration order is a separate concept from identity: compare the
    // field-name sequences without conflating renames with reordering.
    let as3_names: Vec<&str> = entry.slots.iter().map(|s| s.name.as_str()).collect();
    let abc_names: Vec<&str> = layout.fields.iter().map(|f| f.name.as_str()).collect();
    let order_differs = as3_names != abc_names;
    if order_differs {
        notes.push("field declaration order differs".into());
    }

    // Field-by-field comparison keyed by name.
    for a in &entry.slots {
        match layout.fields.iter().find(|b| b.name == a.name) {
            Some(b) => push_field_diffs(&mut field_diffs, a, b),
            None => field_diffs.push(FieldDiff {
                field: a.name.clone(),
                kind: "missing_from_abc".into(),
                as3_value: Some(a.r#type.clone()),
                abc_value: None,
            }),
        }
    }
    for b in &layout.fields {
        if !entry.slots.iter().any(|a| a.name == b.name) {
            field_diffs.push(FieldDiff {
                field: b.name.clone(),
                kind: "missing_from_as3".into(),
                as3_value: None,
                abc_value: Some(b.declared_type.clone()),
            });
        }
    }

    let status = classify_status(
        layout,
        &pool_diffs,
        &field_diffs,
        super_match,
        order_differs,
    );

    ClassVerification {
        qname: layout.qname.clone(),
        status: status.into(),
        as3_fields: entry.slots.len(),
        abc_fields: layout.fields.len(),
        as3_instance_size: Some(entry.instance_size.hex.clone()),
        abc_instance_size: Some(layout.instance_size_hex.clone()),
        super_match,
        interface_match,
        pool_diffs,
        field_diffs,
        notes,
    }
}

fn push_field_diffs(out: &mut Vec<FieldDiff>, a: &crate::model::SlotEntry, b: &AbcFieldLayout) {
    if a.r#type != b.declared_type {
        out.push(FieldDiff {
            field: b.name.clone(),
            kind: "declared_type_mismatch".into(),
            as3_value: Some(a.r#type.clone()),
            abc_value: Some(b.declared_type.clone()),
        });
    }
    if as3_slot_kind(&a.kind) != b.pool_kind.as_str() {
        out.push(FieldDiff {
            field: b.name.clone(),
            kind: "pool_kind_mismatch".into(),
            as3_value: Some(as3_slot_kind(&a.kind).into()),
            abc_value: Some(b.pool_kind.as_str().into()),
        });
    }
    if a.slot != b.pool_index {
        out.push(FieldDiff {
            field: b.name.clone(),
            kind: "pool_index_mismatch".into(),
            as3_value: Some(a.slot.to_string()),
            abc_value: Some(b.pool_index.to_string()),
        });
    }
    if a.offset.value != b.byte_offset {
        out.push(FieldDiff {
            field: b.name.clone(),
            kind: "byte_offset_mismatch".into(),
            as3_value: Some(format!("0x{:X}", a.offset.value)),
            abc_value: Some(format!("0x{:X}", b.byte_offset)),
        });
    }
}

/// Deterministic status decision over the collected diffs.
///
/// Priority (documented): unresolved > name diffs > declared-type diffs >
/// interface diffs > layout diffs > field-order > superclass > exact.
/// Declared-type and interface diffs dominate layout diffs because a type
/// change legitimately cascades into a pool-kind change.
fn classify_status(
    layout: &AbcClassLayout,
    pool_diffs: &[String],
    field_diffs: &[FieldDiff],
    super_match: bool,
    order_differs: bool,
) -> &'static str {
    if layout.size_confidence == "unresolved" {
        return "unresolved";
    }
    let mut kinds: Vec<&str> = field_diffs.iter().map(|d| d.kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let has_name = kinds.contains(&"missing_from_abc") || kinds.contains(&"missing_from_as3");
    let has_type = kinds.contains(&"declared_type_mismatch");
    let has_iface = kinds.contains(&"interface_mismatch");
    let has_layout = kinds.contains(&"pool_kind_mismatch")
        || kinds.contains(&"pool_index_mismatch")
        || kinds.contains(&"byte_offset_mismatch");
    let only_abc_missing = kinds.len() == 1 && kinds[0] == "missing_from_abc";
    let only_as3_missing = kinds.len() == 1 && kinds[0] == "missing_from_as3";

    if field_diffs.is_empty() && pool_diffs.is_empty() {
        if order_differs {
            "field_order_mismatch"
        } else if super_match {
            "exact_match"
        } else {
            "structural_match"
        }
    } else if has_name && !has_type && !has_layout && !has_iface {
        if only_abc_missing {
            "missing_from_abc"
        } else if only_as3_missing {
            "missing_from_as3"
        } else {
            "semantic_name_mismatch"
        }
    } else if has_type && !has_name && !has_iface {
        "declared_type_mismatch"
    } else if has_iface && !has_name && !has_type {
        "interface_mismatch"
    } else {
        "layout_mismatch"
    }
}

fn as3_slot_kind(k: &SlotKind) -> &'static str {
    match k {
        SlotKind::U32 => "u32",
        SlotKind::Atom => "atom",
        SlotKind::Double => "double",
    }
}

fn normalize_super(s: &str) -> String {
    if s == "Object" || s.is_empty() {
        String::new()
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        ClassEntry, DumpReport, InstanceSize, PoolLayout, SlotEntry, SlotKind, SlotOffset,
        SourceKind,
    };
    use crate::static_analysis::abc::layout::PoolKind;
    use std::collections::BTreeMap;

    fn field(
        name: &str,
        ty: &str,
        kind: PoolKind,
        pool_index: u32,
        slot_id: u32,
        off: usize,
    ) -> AbcFieldLayout {
        AbcFieldLayout {
            name: name.into(),
            qname: format!("SyntheticEntity.{name}"),
            declared_type: ty.into(),
            trait_index: 0,
            abc_slot_id: slot_id,
            pool_kind: kind,
            pool_index,
            byte_offset: off,
            byte_offset_hex: crate::model::fmt_hex(off),
            byte_offset_category: "object_field_offset".into(),
            trait_kind: "slot".into(),
            abc_block_index: 0,
            class_index: 0,
        }
    }

    fn slot(name: &str, ty: &str, kind: SlotKind, pool_index: u32, off: usize) -> SlotEntry {
        SlotEntry {
            name: name.into(),
            r#type: ty.into(),
            slot: pool_index,
            offset: SlotOffset {
                value: off,
                hex: crate::model::fmt_hex(off),
                category: "object_field_offset".into(),
            },
            kind,
        }
    }

    fn syn_layout() -> AbcClassLayout {
        AbcClassLayout {
            qname: "SyntheticEntity".into(),
            super_qname: Some("Object".into()),
            interfaces: vec!["IDamageable".into(), "IEntity".into()],
            instance_flags: 0,
            protected_namespace: None,
            instance_initializer: 0,
            class_initializer: 0,
            abc_block_index: 0,
            class_index: 0,
            fields: vec![
                field("entityID", "uint", PoolKind::U32, 0, 1, 0x20),
                field("damage", "Number", PoolKind::Double, 0, 2, 0x38),
                field("owner", "Object", PoolKind::Atom, 0, 3, 0x28),
                field("enabled", "Boolean", PoolKind::U32, 1, 4, 0x24),
                field("target", "SyntheticEntity", PoolKind::Atom, 1, 5, 0x30),
            ],
            u32_count: 2,
            atom_count: 2,
            double_count: 1,
            u32_start: "0x20".into(),
            atom_start: "0x28".into(),
            double_start: "0x38".into(),
            instance_size: 0x40,
            instance_size_hex: "0x40".into(),
            size_confidence: "computed".into(),
            warnings: vec![],
        }
    }

    fn syn_entry() -> ClassEntry {
        ClassEntry {
            qname: "SyntheticEntity".into(),
            super_qname: Some("Object".into()),
            instance_size: InstanceSize {
                value: 0x40,
                hex: "0x40".into(),
                category: "object_instance_size".into(),
                confidence: "computed".into(),
            },
            pools: PoolLayout {
                u32_count: 2,
                atom_count: 2,
                double_count: 1,
                u32_start: "0x20".into(),
                atom_start: "0x28".into(),
                double_start: "0x38".into(),
            },
            slots: vec![
                slot("entityID", "uint", SlotKind::U32, 0, 0x20),
                slot("damage", "Number", SlotKind::Double, 0, 0x38),
                slot("owner", "Object", SlotKind::Atom, 0, 0x28),
                slot("enabled", "Boolean", SlotKind::U32, 1, 0x24),
                slot("target", "SyntheticEntity", SlotKind::Atom, 1, 0x30),
            ],
            interfaces: vec!["IDamageable".into(), "IEntity".into()],
            methods: vec![],
        }
    }

    fn abc_report(layout: AbcClassLayout) -> AbcDumpReport {
        AbcDumpReport {
            schema_version: "1".into(),
            source_kind: "direct_abc".into(),
            swf: crate::static_analysis::abc::SwfSummary {
                signature: "FWS".into(),
                version: 14,
                compression: "none".into(),
                declared_length: 0,
                actual_input_length: 0,
                decompressed_body_length: 0,
                frame_rate_raw: 0,
                frame_rate: 0.0,
                frame_count: 0,
                frame_size: serde_json::json!({"xmin":0,"xmax":0,"ymin":0,"ymax":0}),
                tag_count: 0,
                tag_stream_offset: 0,
            },
            abc_blocks: vec![],
            classes: vec![layout],
            interfaces: vec![],
            warnings: vec![],
        }
    }

    fn status_of(layout: &AbcClassLayout, entry: &ClassEntry) -> String {
        let mut classes = BTreeMap::new();
        classes.insert(entry.qname.clone(), entry.clone());
        let as3 = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes,
            warnings: vec![],
        };
        let abc = abc_report(layout.clone());
        let report = verify_static(&as3, &abc, "synthetic_as3.json", "synthetic_abc.json");
        report.class_results[0].status.clone()
    }

    fn iface_layout(interfaces: Vec<&str>) -> AbcClassLayout {
        let mut l = syn_layout();
        l.interfaces = interfaces.into_iter().map(|s| s.to_string()).collect();
        l
    }

    fn iface_entry(interfaces: Vec<&str>) -> ClassEntry {
        let mut e = syn_entry();
        e.interfaces = interfaces.into_iter().map(|s| s.to_string()).collect();
        e
    }

    #[test]
    fn identical_layouts_are_exact_match() {
        assert_eq!(status_of(&syn_layout(), &syn_entry()), "exact_match");
    }

    #[test]
    fn detects_changed_field_name() {
        let mut l = syn_layout();
        l.fields[0].name = "id".into();
        l.fields[0].qname = "SyntheticEntity.id".into();
        assert_eq!(status_of(&l, &syn_entry()), "semantic_name_mismatch");
    }

    #[test]
    fn detects_changed_field_type() {
        let mut l = syn_layout();
        l.fields[1].declared_type = "int".into();
        l.fields[1].pool_kind = PoolKind::U32;
        assert_eq!(status_of(&l, &syn_entry()), "declared_type_mismatch");
    }

    #[test]
    fn detects_changed_field_order() {
        let mut l = syn_layout();
        l.fields.swap(0, 1); // entityID and damage swap declaration order
        assert_eq!(status_of(&l, &syn_entry()), "field_order_mismatch");
    }

    #[test]
    fn detects_changed_superclass() {
        let mut l = syn_layout();
        l.super_qname = Some("OtherBase".into());
        assert_eq!(status_of(&l, &syn_entry()), "structural_match");
        assert!(l.warnings.is_empty());
    }

    #[test]
    fn detects_missing_field() {
        let mut e = syn_entry();
        e.slots.push(slot("extra", "int", SlotKind::U32, 2, 0x3C));
        assert_eq!(status_of(&syn_layout(), &e), "missing_from_abc");
    }

    #[test]
    fn detects_different_pool_index() {
        let mut l = syn_layout();
        l.fields[0].pool_index = 1;
        assert_eq!(status_of(&l, &syn_entry()), "layout_mismatch");
    }

    #[test]
    fn detects_different_byte_offset() {
        let mut l = syn_layout();
        l.fields[3].byte_offset = 0x2C;
        l.fields[3].byte_offset_hex = "0x2C".into();
        assert_eq!(status_of(&l, &syn_entry()), "layout_mismatch");
    }

    #[test]
    fn unresolved_size_confidence_is_unresolved() {
        let mut l = syn_layout();
        l.size_confidence = "unresolved".into();
        assert_eq!(status_of(&l, &syn_entry()), "unresolved");
    }

    #[test]
    fn missing_class_in_as3_is_reported() {
        let mut classes = BTreeMap::new();
        classes.insert("Other".into(), syn_entry());
        let as3 = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes,
            warnings: vec![],
        };
        let abc = abc_report(syn_layout());
        let report = verify_static(&as3, &abc, "a.json", "b.json");
        let statuses: Vec<&str> = report
            .class_results
            .iter()
            .map(|c| c.status.as_str())
            .collect();
        assert!(statuses.contains(&"missing_from_as3"));
        assert!(statuses.contains(&"missing_from_abc"));
    }

    // ── Interface verification tests ──

    #[test]
    fn identical_multiple_interfaces_are_exact_match() {
        assert_eq!(
            status_of(
                &iface_layout(vec!["IDamageable", "IEntity"]),
                &iface_entry(vec!["IDamageable", "IEntity"])
            ),
            "exact_match"
        );
    }

    #[test]
    fn detects_missing_interface() {
        assert_eq!(
            status_of(
                &iface_layout(vec!["IDamageable", "IEntity"]),
                &iface_entry(vec!["IDamageable"])
            ),
            "interface_mismatch"
        );
    }

    #[test]
    fn detects_extra_interface() {
        assert_eq!(
            status_of(
                &iface_layout(vec!["IDamageable"]),
                &iface_entry(vec!["IDamageable", "IEntity"])
            ),
            "interface_mismatch"
        );
    }

    #[test]
    fn detects_different_interface() {
        assert_eq!(
            status_of(
                &iface_layout(vec!["IDamageable", "IOther"]),
                &iface_entry(vec!["IDamageable", "IEntity"])
            ),
            "interface_mismatch"
        );
    }

    #[test]
    fn interface_order_difference_is_set_match_with_note() {
        // Policy: order-insensitive set match keeps `interface_match` true and
        // records an order note instead of failing the class.
        let mut classes = BTreeMap::new();
        let entry = iface_entry(vec!["IEntity", "IDamageable"]);
        classes.insert(entry.qname.clone(), entry);
        let as3 = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes,
            warnings: vec![],
        };
        let abc = abc_report(iface_layout(vec!["IDamageable", "IEntity"]));
        let report = verify_static(&as3, &abc, "a.json", "b.json");
        let cr = &report.class_results[0];
        assert_eq!(cr.status, "exact_match");
        assert!(cr.interface_match);
        assert!(cr
            .notes
            .iter()
            .any(|n| n.contains("interface declaration order differs")));
    }
}
