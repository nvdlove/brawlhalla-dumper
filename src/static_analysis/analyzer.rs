//! Orchestrate AS3 parser + classifier + slot decoder to produce a DumpReport.
//!
//! Ported from `stratum-main/src/bot/dumper/swf_source/analyzer.rs`.
//! Adapted: removed Stratum coupling, standalone `model`/`slot_layout` paths.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use crate::model::*;
use crate::slot_layout::{
    compute_pool_layout, instance_size, slot_offset, SCRIPT_OBJECT_HEADER_SIZE,
};
use crate::static_analysis::as3_parser::{parse_as3_source, ClassSource};
use crate::static_analysis::classifier::classify_type;

const MAX_INHERITANCE_DEPTH: u32 = 32;

#[derive(Debug)]
pub enum SwfAnalyzeError {
    Io(std::io::Error),
    NotDirectory(std::path::PathBuf),
}

impl std::fmt::Display for SwfAnalyzeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SwfAnalyzeError::Io(e) => write!(f, "io error: {e}"),
            SwfAnalyzeError::NotDirectory(p) => write!(f, "not a directory: {}", p.display()),
        }
    }
}
impl std::error::Error for SwfAnalyzeError {}

fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace("\\", "/")
}

/// Detect a valid ActionScript interface declaration (`public interface Name`).
fn is_interface_source(body: &str) -> bool {
    let re = regex::Regex::new(r"(?m)public\s+interface\s+\w+").unwrap();
    re.is_match(body)
}

pub fn analyze_swf_scripts(scripts_dir: &Path) -> Result<DumpReport, SwfAnalyzeError> {
    if !scripts_dir.is_dir() {
        return Err(SwfAnalyzeError::NotDirectory(scripts_dir.to_path_buf()));
    }
    let mut warnings = Vec::new();
    let mut registry: BTreeMap<String, ClassSource> = BTreeMap::new();
    let mut interface_qnames: BTreeMap<String, String> = BTreeMap::new();
    let iface_re = regex::Regex::new(r"public\s+interface\s+(\w+)").unwrap();
    let entries = fs::read_dir(scripts_dir).map_err(SwfAnalyzeError::Io)?;
    for entry in entries {
        let entry = entry.map_err(SwfAnalyzeError::Io)?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("as") {
            continue;
        }
        let body = match fs::read_to_string(&path) {
            Ok(b) => b,
            Err(e) => {
                warnings.push(format!(
                    "read failed for {}: {}",
                    rel_path(scripts_dir, &path),
                    e
                ));
                continue;
            }
        };
        // Valid interfaces are not class-parse failures.
        if is_interface_source(&body) {
            if let Some(cap) = iface_re.captures(&body) {
                let qname = cap.get(1).unwrap().as_str().to_string();
                interface_qnames.insert(qname.clone(), rel_path(scripts_dir, &path));
            }
            continue;
        }
        match parse_as3_source(&body) {
            Ok(cs) => {
                let qname = cs.qname.clone();
                if registry.insert(qname.clone(), cs).is_some() {
                    warnings.push(format!("duplicate class qname: {qname} (last-write wins)"));
                }
            }
            Err(e) => {
                warnings.push(format!(
                    "parse failed for {}: {}",
                    rel_path(scripts_dir, &path),
                    e
                ));
            }
        }
    }
    if !interface_qnames.is_empty() {
        warnings.push(format!(
            "{} interface file(s) excluded from class layout (no instance layout)",
            interface_qnames.len()
        ));
    }
    Ok(analyze_class_sources(
        registry,
        SourceKind::DecompiledAs3,
        warnings,
    ))
}

pub fn analyze_class_sources(
    registry: BTreeMap<String, ClassSource>,
    source_kind: SourceKind,
    mut warnings: Vec<String>,
) -> DumpReport {
    let mut parent_size_cache: HashMap<String, usize> = HashMap::new();
    let mut classes: BTreeMap<String, ClassEntry> = BTreeMap::new();
    for (qname, source) in &registry {
        let parent_size =
            resolve_parent_size(source, &registry, &mut parent_size_cache, 0, &mut warnings);
        let entry = build_class_entry(source, parent_size, &mut warnings);
        classes.insert(qname.clone(), entry);
    }
    DumpReport {
        schema_version: "1".into(),
        source_kind,
        classes,
        warnings,
    }
}

fn resolve_parent_size(
    source: &ClassSource,
    registry: &BTreeMap<String, ClassSource>,
    cache: &mut HashMap<String, usize>,
    depth: u32,
    warnings: &mut Vec<String>,
) -> usize {
    if depth >= MAX_INHERITANCE_DEPTH {
        warnings.push(format!(
            "inheritance depth exceeded {} at {}; assuming Object base",
            MAX_INHERITANCE_DEPTH, source.qname
        ));
        return SCRIPT_OBJECT_HEADER_SIZE;
    }
    let super_qname = match source.super_qname.as_deref() {
        None | Some("Object") => return SCRIPT_OBJECT_HEADER_SIZE,
        Some(s) => s,
    };
    if let Some(&cached) = cache.get(super_qname) {
        return cached;
    }
    let parent_source = match registry.get(super_qname) {
        Some(s) => s,
        None => {
            warnings.push(format!(
                "{}: super class {} not found; assuming Object base",
                source.qname, super_qname
            ));
            return SCRIPT_OBJECT_HEADER_SIZE;
        }
    };
    let grandparent_size = resolve_parent_size(parent_source, registry, cache, depth + 1, warnings);
    let (u32_count, atom_count, double_count) = count_fields_by_pool(parent_source);
    let parent_pool_layout =
        compute_pool_layout(grandparent_size, u32_count, atom_count, double_count);
    let parent_inst_size = instance_size(&parent_pool_layout);
    cache.insert(super_qname.to_string(), parent_inst_size);
    parent_inst_size
}

fn count_fields_by_pool(source: &ClassSource) -> (u32, u32, u32) {
    let mut u = 0u32;
    let mut a = 0u32;
    let mut d = 0u32;
    for f in &source.fields {
        match classify_type(&f.type_name) {
            SlotKind::U32 => u += 1,
            SlotKind::Atom => a += 1,
            SlotKind::Double => d += 1,
        }
    }
    (u, a, d)
}

fn build_class_entry(
    source: &ClassSource,
    parent_size: usize,
    _warnings: &mut Vec<String>,
) -> ClassEntry {
    let (u32_count, atom_count, double_count) = count_fields_by_pool(source);
    let pools = compute_pool_layout(parent_size, u32_count, atom_count, double_count);
    let inst_size = instance_size(&pools);
    let mut u_idx = 0u32;
    let mut a_idx = 0u32;
    let mut d_idx = 0u32;
    let mut slots = Vec::with_capacity(source.fields.len());
    for f in &source.fields {
        let kind = classify_type(&f.type_name);
        let idx = match kind {
            SlotKind::U32 => {
                let i = u_idx;
                u_idx += 1;
                i
            }
            SlotKind::Atom => {
                let i = a_idx;
                a_idx += 1;
                i
            }
            SlotKind::Double => {
                let i = d_idx;
                d_idx += 1;
                i
            }
        };
        let off_value = slot_offset(&pools, kind, idx);
        slots.push(SlotEntry {
            name: f.name.clone(),
            r#type: f.type_name.clone(),
            slot: idx,
            offset: SlotOffset {
                value: off_value,
                hex: fmt_hex(off_value),
                category: "object_field_offset".into(),
            },
            kind,
        });
    }
    let methods = source
        .methods
        .iter()
        .map(|m| MethodEntry {
            name: m.name.clone(),
            jit_addr: None,
            abc_offset: None,
        })
        .collect();
    let super_qname = source
        .super_qname
        .clone()
        .or_else(|| Some("Object".to_string()));
    ClassEntry {
        qname: source.qname.clone(),
        super_qname,
        instance_size: InstanceSize {
            value: inst_size,
            hex: fmt_hex(inst_size),
            category: "structure_size".into(),
            confidence: "computed".into(),
        },
        pools,
        slots,
        interfaces: source.implements.clone(),
        methods,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::as3_parser::FieldSource;

    fn cs(qname: &str, super_qname: Option<&str>, fields: Vec<(&str, &str)>) -> ClassSource {
        ClassSource {
            qname: qname.to_string(),
            super_qname: super_qname.map(|s| s.to_string()),
            implements: vec![],
            class_line: 1,
            fields: fields
                .into_iter()
                .enumerate()
                .map(|(i, (n, t))| FieldSource {
                    name: n.to_string(),
                    type_name: t.to_string(),
                    line: 10 + i,
                })
                .collect(),
            methods: vec![],
        }
    }

    #[test]
    fn empty_class_has_object_header_size() {
        let entry = build_class_entry(
            &cs("Empty", None, vec![]),
            SCRIPT_OBJECT_HEADER_SIZE,
            &mut vec![],
        );
        assert_eq!(entry.instance_size.hex, fmt_hex(SCRIPT_OBJECT_HEADER_SIZE));
    }

    #[test]
    fn gamesession_anchor_test() {
        let mut fields = vec![];
        for i in 0..11 {
            fields.push((format!("a{i}"), "ByteArray".to_string()));
        }
        for i in 0..58 {
            fields.push((format!("b{i}"), "Boolean".to_string()));
        }
        for i in 0..83 {
            fields.push((format!("c{i}"), "Object".to_string()));
        }
        fields.push(("c5o".to_string(), "Vector.<a3a>".to_string()));
        for i in 0..43 {
            fields.push((format!("d{i}"), "Array".to_string()));
        }
        for i in 0..93 {
            fields.push((format!("e{i}"), "Boolean".to_string()));
        }
        for i in 0..2 {
            fields.push((format!("f{i}"), "Number".to_string()));
        }
        let pair_fields: Vec<(&str, &str)> = fields
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        let entry = build_class_entry(
            &cs("\u{00a7}_-6N\u{00a7}", None, pair_fields),
            SCRIPT_OBJECT_HEADER_SIZE,
            &mut vec![],
        );
        assert_eq!(entry.pools.u32_count, 151);
        assert_eq!(entry.pools.atom_count, 138);
        assert_eq!(entry.pools.double_count, 2);
        assert_eq!(entry.instance_size.hex, "0x6E0");
        let c5o = entry
            .slots
            .iter()
            .find(|s| s.name == "c5o")
            .expect("c5o found");
        assert_eq!(c5o.offset.hex, "0x570");
    }

    #[test]
    fn cycle_in_super_chain_is_caught() {
        let mut registry = BTreeMap::new();
        registry.insert("A".into(), cs("A", Some("B"), vec![]));
        registry.insert("B".into(), cs("B", Some("A"), vec![]));
        let mut cache = HashMap::new();
        let mut warnings = vec![];
        let a = registry.get("A").unwrap().clone();
        let size = resolve_parent_size(&a, &registry, &mut cache, 0, &mut warnings);
        assert_eq!(size, SCRIPT_OBJECT_HEADER_SIZE);
        assert!(warnings
            .iter()
            .any(|w| w.contains("inheritance depth exceeded")));
    }

    #[test]
    fn analyze_nonexistent_dir_returns_error() {
        let result = analyze_swf_scripts(Path::new("Z:/nonexistent/zzzqqxyz"));
        assert!(matches!(result, Err(SwfAnalyzeError::NotDirectory(_))));
    }
}
