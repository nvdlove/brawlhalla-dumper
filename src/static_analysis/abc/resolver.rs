//! Name resolution: converts pool indices into canonical, typed names.
//!
//! Canonical rendering rules:
//! - empty namespace -> bare name (`Entity`)
//! - non-empty namespace -> `ns::name` (`game::Entity`)
//! - `TypeName` -> `Vector.<T>` style generics
//! - unresolvable references -> `<unresolved-multiname:INDEX>` plus a warning

use super::model::{AbcFile, ConstantPool, Multiname};

/// Namespace kinds per the ABC spec.
pub const NS_NAMESPACE: u8 = 0x08;
pub const NS_PACKAGE: u8 = 0x16;
pub const NS_PACKAGE_INTERNAL: u8 = 0x17;
pub const NS_PROTECTED: u8 = 0x18;
pub const NS_EXPLICIT: u8 = 0x19;
pub const NS_STATIC_PROTECTED: u8 = 0x1A;
pub const NS_PRIVATE: u8 = 0x05;

/// Canonical string for a namespace index.
pub fn namespace_name(pool: &ConstantPool, index: u32, warnings: &mut Vec<String>) -> String {
    match pool.namespace(index) {
        Some(ns) => match ns.kind {
            NS_NAMESPACE | NS_PACKAGE | NS_PACKAGE_INTERNAL | NS_EXPLICIT | NS_PRIVATE => {
                pool.string(ns.name_index).unwrap_or("").to_string()
            }
            NS_PROTECTED | NS_STATIC_PROTECTED => {
                let base = pool.string(ns.name_index).unwrap_or("");
                if base.is_empty() {
                    "protected".to_string()
                } else {
                    format!("protected::{base}")
                }
            }
            other => {
                warnings.push(format!("unknown namespace kind {other} at index {index}"));
                format!("<ns-kind-{other}:{index}>")
            }
        },
        None => {
            warnings.push(format!("unresolved namespace index {index}"));
            format!("<unresolved-namespace:{index}>")
        }
    }
}

/// Canonical string for a multiname index (0 -> `*`).
pub fn multiname_name(pool: &ConstantPool, index: u32, warnings: &mut Vec<String>) -> String {
    resolve_multiname(pool, index, warnings)
}

fn resolve_multiname(pool: &ConstantPool, index: u32, warnings: &mut Vec<String>) -> String {
    let Some(mn) = pool.multiname(index) else {
        warnings.push(format!("unresolved multiname index {index}"));
        return format!("<unresolved-multiname:{index}>");
    };
    match mn {
        Multiname::Any => "*".to_string(),
        Multiname::QName { ns, name } | Multiname::QNameA { ns, name } => {
            render_qname(pool, *ns, *name, warnings)
        }
        Multiname::RTQName { name } | Multiname::RTQNameA { name } => {
            let n = pool.string(*name).unwrap_or("");
            format!("@::{n}")
        }
        Multiname::RTQNameL | Multiname::RTQNameLA => "@".to_string(),
        Multiname::MultinameN { name, ns_set } | Multiname::MultinameNA { name, ns_set } => {
            let n = pool.string(*name).unwrap_or("");
            let ns = namespace_set_name(pool, *ns_set, warnings);
            format!("{ns}::{n}")
        }
        Multiname::MultinameL { ns_set } | Multiname::MultinameLA { ns_set } => {
            let ns = namespace_set_name(pool, *ns_set, warnings);
            format!("{ns}::*")
        }
        Multiname::TypeName { qname, params } => {
            let base = resolve_multiname(pool, *qname, warnings);
            let inner: Vec<String> = params
                .iter()
                .map(|p| resolve_multiname(pool, *p, warnings))
                .collect();
            format!("{base}.<{}>", inner.join(","))
        }
    }
}

fn namespace_set_name(pool: &ConstantPool, index: u32, warnings: &mut Vec<String>) -> String {
    match pool.namespace_sets.get(index as usize) {
        Some(set) if set.is_empty() => String::new(),
        Some(set) => {
            let names: Vec<String> = set
                .iter()
                .map(|ns| namespace_name(pool, *ns, warnings))
                .collect();
            names.join("|")
        }
        None => {
            warnings.push(format!("unresolved namespace set index {index}"));
            "<unresolved-ns-set>".to_string()
        }
    }
}

fn render_qname(
    pool: &ConstantPool,
    ns_index: u32,
    name_index: u32,
    warnings: &mut Vec<String>,
) -> String {
    let name = pool.string(name_index).unwrap_or("");
    let ns = namespace_name(pool, ns_index, warnings);
    if ns.is_empty() {
        name.to_string()
    } else {
        format!("{ns}::{name}")
    }
}

/// Resolve a class QName for an instance, plus a superclass QName.
pub fn instance_names(
    abc: &AbcFile,
    instance_index: usize,
    warnings: &mut Vec<String>,
) -> (String, Option<String>) {
    let inst = &abc.instances[instance_index];
    let qname = multiname_name(&abc.constant_pool, inst.name, warnings);
    let super_qname = if inst.super_name == 0 {
        None
    } else {
        Some(multiname_name(
            &abc.constant_pool,
            inst.super_name,
            warnings,
        ))
    };
    (qname, super_qname)
}

/// Resolve an interface list to canonical names.
pub fn interface_names(
    abc: &AbcFile,
    interfaces: &[u32],
    warnings: &mut Vec<String>,
) -> Vec<String> {
    interfaces
        .iter()
        .map(|i| multiname_name(&abc.constant_pool, *i, warnings))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::abc::parser::parse_abc;

    #[test]
    fn resolves_synthetic_fixture_qnames() {
        let raw = std::fs::read("tests/fixtures/synthetic_entity.swf").unwrap();
        let swf = crate::static_analysis::swf::SwfFile::parse(&raw).unwrap();
        let blocks = crate::static_analysis::swf::extract_abc_blocks(&swf).unwrap();
        let abc = parse_abc(&blocks[0].data, 0).unwrap();
        let mut warnings = Vec::new();
        let (qname, super_qname) = instance_names(&abc, 0, &mut warnings);
        assert_eq!(qname, "SyntheticEntity");
        assert_eq!(super_qname.as_deref(), Some("Object"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn typename_renders_as_generic() {
        let pool = ConstantPool {
            strings: vec![
                String::new(),
                "Vector".into(),
                "Entity".into(),
                "uint".into(),
            ],
            namespaces: vec![
                Default::default(),
                super::super::model::NamespaceInfo {
                    kind: 0x08,
                    name_index: 0,
                },
            ],
            namespace_sets: vec![Vec::<u32>::new()],
            multinames: vec![
                Multiname::Any,
                Multiname::QName { ns: 1, name: 1 }, // Vector
                Multiname::QName { ns: 1, name: 2 }, // Entity
                Multiname::QName { ns: 1, name: 3 }, // uint
                Multiname::TypeName {
                    qname: 1,
                    params: vec![2],
                },
            ],
            ..Default::default()
        };
        let mut warnings = Vec::new();
        assert_eq!(multiname_name(&pool, 4, &mut warnings), "Vector.<Entity>");
        assert_eq!(multiname_name(&pool, 3, &mut warnings), "uint");
        assert_eq!(multiname_name(&pool, 0, &mut warnings), "*");
    }

    #[test]
    fn unresolved_index_emits_placeholder_and_warning() {
        let pool = ConstantPool::default();
        let mut warnings = Vec::new();
        assert_eq!(
            multiname_name(&pool, 123, &mut warnings),
            "<unresolved-multiname:123>"
        );
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn namespaced_qname_renders_with_prefix() {
        let pool = ConstantPool {
            strings: vec![String::new(), "game".into(), "Entity".into()],
            namespaces: vec![
                Default::default(),
                super::super::model::NamespaceInfo {
                    kind: 0x08,
                    name_index: 1,
                },
            ],
            multinames: vec![Multiname::Any, Multiname::QName { ns: 1, name: 2 }],
            ..Default::default()
        };
        let mut warnings = Vec::new();
        assert_eq!(multiname_name(&pool, 1, &mut warnings), "game::Entity");
    }
}
