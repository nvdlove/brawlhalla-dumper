use crate::static_analysis::abc::RawAbcDumpReport;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SemanticTraitsBridgeEntry {
    pub semantic_name: String,
    pub runtime_qname: String,
    pub status: String,
    pub traits_address: String,
    pub base_traits_address: Option<String>,
    pub pool_address: String,
    pub instance_size: u64,
    pub instance_size_hex: String,
    pub runtime_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SemanticTraitsBridgeReport {
    pub schema_version: String,
    pub abc_sha256: String,
    pub runtime_class_count: u64,
    pub gameplay_pool_address: String,
    pub mappings: Vec<SemanticTraitsBridgeEntry>,
}

pub fn build_semantic_traits_bridge(
    runtime: &Value,
    abc: &RawAbcDumpReport,
) -> Result<SemanticTraitsBridgeReport, String> {
    if runtime.get("gated").and_then(Value::as_bool) != Some(false) {
        return Err("runtime class catalog is gated or missing gated=false".to_string());
    }
    let runtime_classes = runtime
        .get("classes")
        .and_then(Value::as_array)
        .ok_or_else(|| "runtime class catalog missing classes array".to_string())?;
    if abc.confirmed_mappings.is_empty() {
        return Err("ABC analysis contains no confirmed build-scoped mappings".to_string());
    }

    let mut entries = Vec::with_capacity(abc.confirmed_mappings.len());
    let mut shared_pool: Option<String> = None;

    for mapping in &abc.confirmed_mappings {
        if mapping.status != "confirmed_for_build" {
            return Err(format!(
                "mapping {} is not confirmed_for_build",
                mapping.semantic_name
            ));
        }
        let abc_class = abc
            .classes
            .iter()
            .find(|c| c.qname == mapping.runtime_qname)
            .ok_or_else(|| format!("ABC class {} is missing", mapping.runtime_qname))?;

        let matches = runtime_classes
            .iter()
            .filter(|c| {
                c.get("qname")
                    .and_then(|q| q.get("local_name"))
                    .and_then(Value::as_str)
                    == Some(mapping.runtime_qname.as_str())
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(format!(
                "runtime qname {} resolved {} times; expected exactly 1",
                mapping.runtime_qname,
                matches.len()
            ));
        }
        let class = matches[0];
        let runtime_status = required_str(class, "status")?;
        if runtime_status != "validated" {
            return Err(format!(
                "runtime class {} has status {}; expected validated",
                mapping.runtime_qname, runtime_status
            ));
        }
        let runtime_size = class
            .get("instance_size")
            .and_then(Value::as_u64)
            .ok_or_else(|| {
                format!(
                    "runtime class {} missing instance_size",
                    mapping.runtime_qname
                )
            })?;
        if runtime_size != abc_class.instance_size as u64 {
            return Err(format!(
                "instance size mismatch for {}: runtime=0x{:X}, abc=0x{:X}",
                mapping.runtime_qname, runtime_size, abc_class.instance_size
            ));
        }

        let traits_address = required_nonzero_hex(class, "traits_address")?;
        let pool_address = required_nonzero_hex(class, "pool_address")?;
        if let Some(expected) = &shared_pool {
            if expected != &pool_address {
                return Err(format!(
                    "mapped class {} belongs to pool {}, expected shared pool {}",
                    mapping.runtime_qname, pool_address, expected
                ));
            }
        } else {
            shared_pool = Some(pool_address.clone());
        }

        let base_traits_address = class
            .get("base_traits_address")
            .and_then(Value::as_str)
            .map(str::to_string);
        let instance_size_hex = class
            .get("instance_size_hex")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("0x{runtime_size:X}"));

        entries.push(SemanticTraitsBridgeEntry {
            semantic_name: mapping.semantic_name.clone(),
            runtime_qname: mapping.runtime_qname.clone(),
            status: mapping.status.clone(),
            traits_address,
            base_traits_address,
            pool_address,
            instance_size: runtime_size,
            instance_size_hex,
            runtime_status: runtime_status.to_string(),
        });
    }

    Ok(SemanticTraitsBridgeReport {
        schema_version: "1".to_string(),
        abc_sha256: abc.input_sha256.clone(),
        runtime_class_count: runtime
            .get("class_count")
            .and_then(Value::as_u64)
            .unwrap_or(runtime_classes.len() as u64),
        gameplay_pool_address: shared_pool.expect("confirmed mappings are non-empty"),
        mappings: entries,
    })
}

fn required_str<'a>(value: &'a Value, field: &str) -> Result<&'a str, String> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {field}"))
}

fn required_nonzero_hex(value: &Value, field: &str) -> Result<String, String> {
    let raw = required_str(value, field)?;
    let digits = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .ok_or_else(|| format!("{field} is not hex: {raw}"))?;
    let parsed =
        u64::from_str_radix(digits, 16).map_err(|_| format!("{field} is not valid hex: {raw}"))?;
    if parsed == 0 {
        return Err(format!("{field} must be nonzero"));
    }
    Ok(raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::abc::build_scoped::ConfirmedClassMapping;
    use crate::static_analysis::abc::layout::AbcClassLayout;

    fn abc_class(qname: &str, size: usize) -> AbcClassLayout {
        AbcClassLayout {
            qname: qname.to_string(),
            super_qname: Some("Object".to_string()),
            interfaces: Vec::new(),
            instance_flags: 0,
            protected_namespace: None,
            instance_initializer: 0,
            class_initializer: 0,
            abc_block_index: 0,
            class_index: 0,
            fields: Vec::new(),
            u32_count: 0,
            atom_count: 0,
            double_count: 0,
            u32_start: "0x20".to_string(),
            atom_start: "0x20".to_string(),
            double_start: "0x20".to_string(),
            instance_size: size,
            instance_size_hex: format!("0x{size:X}"),
            size_confidence: "computed".to_string(),
            warnings: Vec::new(),
        }
    }

    fn abc_report() -> RawAbcDumpReport {
        RawAbcDumpReport {
            schema_version: "1".to_string(),
            source_kind: "raw_abc".to_string(),
            input_sha256: "a".repeat(64),
            byte_length: 1,
            minor_version: 16,
            major_version: 46,
            confirmed_mappings: vec![ConfirmedClassMapping {
                semantic_name: "Entity".to_string(),
                runtime_qname: "_-C1c".to_string(),
                status: "confirmed_for_build".to_string(),
                abc_sha256: "a".repeat(64),
                evidence: vec!["test".to_string()],
            }],
            classes: vec![abc_class("_-C1c", 0x638)],
            interfaces: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn runtime(size: u64, pool: &str, status: &str) -> Value {
        serde_json::json!({
            "gated": false,
            "class_count": 1,
            "classes": [{
                "qname": {"local_name": "_-C1c"},
                "status": status,
                "traits_address": "0x0000000000001234",
                "base_traits_address": "0x0000000000001111",
                "pool_address": pool,
                "instance_size": size,
                "instance_size_hex": format!("0x{size:X}")
            }]
        })
    }

    #[test]
    fn bridge_requires_matching_validated_runtime_class() {
        let report = build_semantic_traits_bridge(
            &runtime(0x638, "0x0000000000005000", "validated"),
            &abc_report(),
        )
        .unwrap();
        assert_eq!(report.mappings.len(), 1);
        assert_eq!(report.mappings[0].semantic_name, "Entity");
        assert_eq!(report.mappings[0].traits_address, "0x0000000000001234");
        assert_eq!(report.gameplay_pool_address, "0x0000000000005000");
    }

    #[test]
    fn bridge_rejects_size_mismatch() {
        let err = build_semantic_traits_bridge(
            &runtime(0x640, "0x0000000000005000", "validated"),
            &abc_report(),
        )
        .unwrap_err();
        assert!(err.contains("instance size mismatch"));
    }

    #[test]
    fn bridge_rejects_unvalidated_runtime_class() {
        let err = build_semantic_traits_bridge(
            &runtime(0x638, "0x0000000000005000", "candidate"),
            &abc_report(),
        )
        .unwrap_err();
        assert!(err.contains("expected validated"));
    }
}
