//! ABC-derived class layout computation.
//!
//! Mirrors the AS3 side (classifier + slot_layout) so AS3/ABC layouts are
//! directly comparable. `trait_index`, `abc_slot_id`, `pool_index`, and
//! `byte_offset` are distinct concepts and are preserved separately.

use super::model::{AbcFile, TraitKind};
use super::resolver::{instance_names, interface_names, multiname_name};
use crate::model::fmt_hex;
use crate::slot_layout::{
    compute_pool_layout, instance_size, slot_offset, SCRIPT_OBJECT_HEADER_SIZE,
};

/// Tamarin pool classification driven by resolved ABC type names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoolKind {
    U32,
    Atom,
    Double,
}

impl PoolKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PoolKind::U32 => "u32",
            PoolKind::Atom => "atom",
            PoolKind::Double => "double",
        }
    }
}

/// Classify a resolved ABC type name into a Tamarin pool kind.
pub fn classify_pool_kind(declared_type: &str) -> PoolKind {
    match declared_type {
        "uint" | "int" | "Boolean" => PoolKind::U32,
        "Number" => PoolKind::Double,
        _ => PoolKind::Atom,
    }
}

/// One ABC instance field with its distinct indices and computed offset.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AbcFieldLayout {
    pub name: String,
    pub qname: String,
    pub declared_type: String,
    pub trait_index: usize,
    pub abc_slot_id: u32,
    pub pool_kind: PoolKind,
    pub pool_index: u32,
    pub byte_offset: usize,
    pub byte_offset_hex: String,
    pub byte_offset_category: String,
    pub trait_kind: String,
    pub abc_block_index: usize,
    pub class_index: usize,
}

/// One resolved ABC class layout.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AbcClassLayout {
    pub qname: String,
    pub super_qname: Option<String>,
    pub interfaces: Vec<String>,
    pub instance_flags: u8,
    pub protected_namespace: Option<String>,
    pub instance_initializer: u32,
    pub class_initializer: u32,
    pub abc_block_index: usize,
    pub class_index: usize,
    pub fields: Vec<AbcFieldLayout>,
    pub u32_count: u32,
    pub atom_count: u32,
    pub double_count: u32,
    pub u32_start: String,
    pub atom_start: String,
    pub double_start: String,
    pub instance_size: usize,
    pub instance_size_hex: String,
    pub size_confidence: String,
    pub warnings: Vec<String>,
}

/// Maximum inheritance depth before the fallback policy kicks in.
pub const MAX_INHERITANCE_DEPTH: usize = 32;

/// Built-in types whose instance size is not statically known.
const UNRESOLVED_BUILTINS: &[&str] = &[
    "Number", "String", "Boolean", "int", "uint", "Array", "Vector", "Class", "Function", "Date",
    "RegExp", "XML", "XMLList",
];

/// Compute layouts for every class in one ABC file, resolving parents across
/// `all_blocks` (same-SWF blocks) plus documented built-ins.
pub fn compute_layouts(
    abc: &AbcFile,
    block_index: usize,
    all_blocks: &[AbcFile],
) -> (Vec<AbcClassLayout>, Vec<String>) {
    let mut global_warnings = Vec::new();
    let mut layouts = Vec::new();
    for (class_index, inst) in abc.instances.iter().enumerate() {
        let mut warnings = Vec::new();
        let (qname, super_qname) = instance_names(abc, class_index, &mut warnings);
        let interfaces = interface_names(abc, &inst.interfaces, &mut warnings);

        let mut fields = Vec::new();
        let mut u_idx = 0u32;
        let mut a_idx = 0u32;
        let mut d_idx = 0u32;
        for tr in &inst.traits {
            if !tr.is_field_trait() {
                continue;
            }
            let name = multiname_name(&abc.constant_pool, tr.name, &mut warnings);
            let declared_type = multiname_name(&abc.constant_pool, tr.type_index, &mut warnings);
            let kind = classify_pool_kind(&declared_type);
            let pool_index = match kind {
                PoolKind::U32 => {
                    let i = u_idx;
                    u_idx += 1;
                    i
                }
                PoolKind::Atom => {
                    let i = a_idx;
                    a_idx += 1;
                    i
                }
                PoolKind::Double => {
                    let i = d_idx;
                    d_idx += 1;
                    i
                }
            };
            fields.push(AbcFieldLayout {
                qname: format!("{qname}.{name}"),
                name,
                declared_type,
                trait_index: tr.trait_index,
                abc_slot_id: tr.slot_id,
                pool_kind: kind,
                pool_index,
                byte_offset: 0, // filled after parent size is known
                byte_offset_hex: String::new(),
                byte_offset_category: "object_field_offset".to_string(),
                trait_kind: match tr.kind {
                    TraitKind::Slot => "slot",
                    TraitKind::Const => "const",
                    _ => "other",
                }
                .to_string(),
                abc_block_index: block_index,
                class_index,
            });
        }

        let (parent_size, confidence) = resolve_parent_size(
            all_blocks,
            block_index,
            qname.as_str(),
            super_qname.as_deref(),
            &mut warnings,
        );
        let u32_count = u_idx;
        let atom_count = a_idx;
        let double_count = d_idx;
        let pools = compute_pool_layout(parent_size, u32_count, atom_count, double_count);
        let size = instance_size(&pools);

        // Assign byte offsets once the pool layout is known.
        for f in &mut fields {
            let off = slot_offset(&pools, to_slot_kind(f.pool_kind), f.pool_index);
            f.byte_offset = off;
            f.byte_offset_hex = fmt_hex(off);
        }

        let class = &abc.classes[class_index];
        layouts.push(AbcClassLayout {
            qname,
            super_qname,
            interfaces,
            instance_flags: inst.flags,
            protected_namespace: inst
                .protected_ns
                .map(|p| multiname_name(&abc.constant_pool, p, &mut warnings)),
            instance_initializer: inst.iinit,
            class_initializer: class.cinit,
            abc_block_index: block_index,
            class_index,
            fields,
            u32_count,
            atom_count,
            double_count,
            u32_start: pools.u32_start.clone(),
            atom_start: pools.atom_start.clone(),
            double_start: pools.double_start.clone(),
            instance_size: size,
            instance_size_hex: fmt_hex(size),
            size_confidence: confidence.to_string(),
            warnings: warnings.clone(),
        });
        global_warnings.extend(warnings);
    }
    (layouts, global_warnings)
}

fn to_slot_kind(k: PoolKind) -> crate::model::SlotKind {
    match k {
        PoolKind::U32 => crate::model::SlotKind::U32,
        PoolKind::Atom => crate::model::SlotKind::Atom,
        PoolKind::Double => crate::model::SlotKind::Double,
    }
}

/// Explicit size-confidence model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeConfidence {
    Computed,
    ReferenceOnly,
    Unresolved,
}

impl std::fmt::Display for SizeConfidence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SizeConfidence::Computed => write!(f, "computed"),
            SizeConfidence::ReferenceOnly => write!(f, "reference_only"),
            SizeConfidence::Unresolved => write!(f, "unresolved"),
        }
    }
}

/// Resolve the parent instance size for `qname` with superclass `super_qname`.
pub fn resolve_parent_size(
    all_blocks: &[AbcFile],
    _block_index: usize,
    qname: &str,
    super_qname: Option<&str>,
    warnings: &mut Vec<String>,
) -> (usize, SizeConfidence) {
    let mut chain: Vec<String> = vec![qname.to_string()];
    resolve_parent_size_inner(all_blocks, _block_index, super_qname, &mut chain, warnings)
}

fn resolve_parent_size_inner(
    all_blocks: &[AbcFile],
    _block_index: usize,
    super_qname: Option<&str>,
    chain: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> (usize, SizeConfidence) {
    let super_qname = match super_qname {
        None | Some("Object") => return (SCRIPT_OBJECT_HEADER_SIZE, SizeConfidence::Computed),
        Some(s) => s,
    };
    if UNRESOLVED_BUILTINS.contains(&super_qname) {
        warnings.push(format!(
            "{}: built-in super class {super_qname} has no static layout; assuming Object base",
            chain.first().map(|s| s.as_str()).unwrap_or("?")
        ));
        return (SCRIPT_OBJECT_HEADER_SIZE, SizeConfidence::Unresolved);
    }
    if chain.len() > MAX_INHERITANCE_DEPTH {
        warnings.push(format!(
            "inheritance depth exceeded at {}; assuming Object base",
            super_qname
        ));
        return (SCRIPT_OBJECT_HEADER_SIZE, SizeConfidence::Unresolved);
    }
    if chain.iter().any(|c| c == super_qname) {
        warnings.push(format!(
            "inheritance cycle detected involving {super_qname}; assuming Object base"
        ));
        return (SCRIPT_OBJECT_HEADER_SIZE, SizeConfidence::Unresolved);
    }
    // Search all ABC blocks for the parent class.
    for (bi, abc) in all_blocks.iter().enumerate() {
        for (ci, inst) in abc.instances.iter().enumerate() {
            let mut w = Vec::new();
            let (parent_qname, grandparent) = instance_names(abc, ci, &mut w);
            if parent_qname == super_qname {
                // Parent size = its own pools on top of the grandparent size.
                let gp = {
                    let mut inner_warnings = Vec::new();
                    chain.push(super_qname.to_string());
                    let r = resolve_parent_size_inner(
                        all_blocks,
                        bi,
                        grandparent.as_deref(),
                        chain,
                        &mut inner_warnings,
                    );
                    chain.pop();
                    warnings.extend(inner_warnings);
                    r
                };
                let mut u = 0u32;
                let mut a = 0u32;
                let mut d = 0u32;
                for tr in &inst.traits {
                    if !tr.is_field_trait() {
                        continue;
                    }
                    let mut tw = Vec::new();
                    let ty = multiname_name(&abc.constant_pool, tr.type_index, &mut tw);
                    let _ = &tw;
                    match classify_pool_kind(&ty) {
                        PoolKind::U32 => u += 1,
                        PoolKind::Atom => a += 1,
                        PoolKind::Double => d += 1,
                    }
                }
                let pools = compute_pool_layout(gp.0, u, a, d);
                let size = instance_size(&pools);
                return (size, gp.1);
            }
        }
    }
    warnings.push(format!(
        "{}: super class {super_qname} not found in any ABC block; assuming Object base",
        chain.first().map(|s| s.as_str()).unwrap_or("?")
    ));
    (SCRIPT_OBJECT_HEADER_SIZE, SizeConfidence::Unresolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::abc::parser::parse_abc;

    fn parse_fixture(path: &str) -> AbcFile {
        let raw = std::fs::read(path).unwrap();
        let swf = crate::static_analysis::swf::SwfFile::parse(&raw).unwrap();
        let blocks = crate::static_analysis::swf::extract_abc_blocks(&swf).unwrap();
        parse_abc(&blocks[0].data, 0).unwrap()
    }

    #[test]
    fn classify_primitive_pool_kinds() {
        assert_eq!(classify_pool_kind("uint"), PoolKind::U32);
        assert_eq!(classify_pool_kind("int"), PoolKind::U32);
        assert_eq!(classify_pool_kind("Boolean"), PoolKind::U32);
        assert_eq!(classify_pool_kind("Number"), PoolKind::Double);
        assert_eq!(classify_pool_kind("*"), PoolKind::Atom);
        assert_eq!(classify_pool_kind("String"), PoolKind::Atom);
        assert_eq!(classify_pool_kind("Object"), PoolKind::Atom);
        assert_eq!(classify_pool_kind("Vector.<Entity>"), PoolKind::Atom);
    }

    /// Deferred donor test (abc_layout.rs): pool classification driven by
    /// traits parsed by the new ABC reader, not by calling the AS3 classifier.
    #[test]
    fn abc_pools_classify_any_and_class_refs_as_atoms() {
        let abc = parse_fixture("tests/fixtures/synthetic_types.swf");
        let (layouts, warnings) = compute_layouts(&abc, 0, std::slice::from_ref(&abc));
        assert_eq!(layouts.len(), 1);
        let layout = &layouts[0];
        assert_eq!(layout.qname, "SyntheticTypes");
        let kind_of = |name: &str| {
            layout
                .fields
                .iter()
                .find(|f| f.name == name)
                .map(|f| (f.pool_kind, f.declared_type.as_str()))
                .unwrap()
        };
        assert_eq!(kind_of("anyVal"), (PoolKind::Atom, "*"));
        assert_eq!(kind_of("selfRef"), (PoolKind::Atom, "SyntheticTypes"));
        assert_eq!(kind_of("intVal"), (PoolKind::U32, "int"));
        assert_eq!(kind_of("uintVal"), (PoolKind::U32, "uint"));
        assert_eq!(kind_of("boolVal"), (PoolKind::U32, "Boolean"));
        assert_eq!(kind_of("numVal"), (PoolKind::Double, "Number"));
        // Pools: u32 = intVal,uintVal,boolVal (3); atom = anyVal,selfRef (2); double = numVal (1)
        assert_eq!(layout.u32_count, 3);
        assert_eq!(layout.atom_count, 2);
        assert_eq!(layout.double_count, 1);
        // Instance size: 0x20 + 3*4 = 0x2C -> atom @ 0x30 -> double @ 0x40 -> size 0x48
        assert_eq!(layout.instance_size_hex, "0x48");
        assert_eq!(layout.size_confidence, "computed");
        assert!(warnings.is_empty(), "unexpected warnings {warnings:?}");
    }

    #[test]
    fn synthetic_entity_layout_is_deterministic_and_grounded() {
        let abc = parse_fixture("tests/fixtures/synthetic_entity.swf");
        let (layouts, _) = compute_layouts(&abc, 0, std::slice::from_ref(&abc));
        assert_eq!(layouts.len(), 1);
        let l = &layouts[0];
        assert_eq!(l.qname, "SyntheticEntity");
        assert_eq!(l.super_qname.as_deref(), Some("Object"));
        assert_eq!(
            l.interfaces,
            vec!["IDamageable".to_string(), "IEntity".to_string()]
        );
        assert_eq!(l.u32_count, 2); // entityID, enabled
        assert_eq!(l.atom_count, 2); // owner, target
        assert_eq!(l.double_count, 1); // damage
        assert_eq!(l.instance_size_hex, "0x40");
        let f = |n: &str| l.fields.iter().find(|x| x.name == n).unwrap();
        assert_eq!(f("entityID").byte_offset_hex, "0x20");
        assert_eq!(f("entityID").pool_index, 0);
        assert_eq!(f("entityID").abc_slot_id, 1);
        assert_eq!(f("enabled").byte_offset_hex, "0x24");
        assert_eq!(f("owner").byte_offset_hex, "0x28");
        assert_eq!(f("target").byte_offset_hex, "0x30");
        assert_eq!(f("damage").byte_offset_hex, "0x38");
        // trait_index vs abc_slot_id vs pool_index are distinct
        assert_eq!(f("damage").trait_index, 1);
        assert_eq!(f("damage").abc_slot_id, 2);
        assert_eq!(f("damage").pool_index, 0);
    }

    #[test]
    fn parent_chain_resolves_across_blocks() {
        // Two blocks: entity block + types block; neither inherits from the other,
        // so this just proves cross-block lookup does not panic and Object base holds.
        let a = parse_fixture("tests/fixtures/synthetic_entity.swf");
        let b = parse_fixture("tests/fixtures/synthetic_types.swf");
        let (layouts, _) = compute_layouts(&a, 0, &[a.clone(), b.clone()]);
        assert_eq!(layouts[0].instance_size_hex, "0x40");
    }

    #[test]
    fn unresolved_super_marks_confidence() {
        let abc = parse_fixture("tests/fixtures/synthetic_entity.swf");
        let mut warnings = Vec::new();
        let (size, conf) = resolve_parent_size(
            std::slice::from_ref(&abc),
            0,
            "X",
            Some("UnknownExternal"),
            &mut warnings,
        );
        assert_eq!(size, SCRIPT_OBJECT_HEADER_SIZE);
        assert_eq!(conf, SizeConfidence::Unresolved);
        assert!(warnings.iter().any(|w| w.contains("not found")));
    }
}
