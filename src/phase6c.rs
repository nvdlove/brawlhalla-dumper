//! Phase 6C semantic confidence and provenance engine.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AssessArgs {
    pub history: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

#[derive(Debug, Clone)]
pub struct CompareArgs {
    pub old: PathBuf,
    pub new: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

fn read_json(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn write_json(path: &Path, value: &Value, pretty: bool) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = if pretty {
        serde_json::to_vec_pretty(value)?
    } else {
        serde_json::to_vec(value)?
    };
    fs::write(path, bytes)?;
    Ok(())
}

fn base_confidence(mapping: &Value, build_profile: Option<&str>) -> &'static str {
    let semantic = mapping
        .get("semantic_name")
        .and_then(Value::as_str)
        .unwrap_or("");
    let qname = mapping
        .get("runtime_qname")
        .and_then(Value::as_str)
        .unwrap_or("");
    if semantic.is_empty() || qname.is_empty() {
        return "UNRESOLVED";
    }
    let status = mapping
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let runtime = mapping
        .get("runtime_status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    if status == "confirmed_for_build"
        && runtime == "validated"
        && build_profile == Some("exact_known_build")
    {
        "CONFIRMED_CURRENT_BUILD"
    } else if runtime == "validated" {
        "STRUCTURALLY_MATCHED"
    } else {
        "PROVISIONAL"
    }
}

fn evidence(mapping: &Value, profile: Option<&str>) -> Value {
    serde_json::json!([
        {"kind":"semantic_identity_present","passed": mapping.get("semantic_name").and_then(Value::as_str).is_some_and(|s| !s.is_empty())},
        {"kind":"runtime_qname_present","passed": mapping.get("runtime_qname").and_then(Value::as_str).is_some_and(|s| !s.is_empty())},
        {"kind":"bridge_confirmed_for_build","passed": mapping.get("status").and_then(Value::as_str) == Some("confirmed_for_build")},
        {"kind":"runtime_class_validated","passed": mapping.get("runtime_status").and_then(Value::as_str) == Some("validated")},
        {"kind":"exact_known_build","passed": profile == Some("exact_known_build")},
        {"kind":"epoch_local_addresses_excluded","passed": true}
    ])
}

fn assess_doc(history: &Value) -> Value {
    let profile = history
        .pointer("/build/anchor_profile_status")
        .and_then(Value::as_str);
    let mut entries = Vec::new();
    if let Some(mappings) = history.get("semantic_mappings").and_then(Value::as_array) {
        for m in mappings {
            entries.push(serde_json::json!({
                "semantic_name": m.get("semantic_name"),
                "runtime_qname": m.get("runtime_qname"),
                "confidence": base_confidence(m, profile),
                "evidence": evidence(m, profile),
                "source_status": m.get("status"),
                "runtime_status": m.get("runtime_status"),
                "instance_size": m.get("instance_size"),
            }));
        }
    }
    entries.sort_by(|a, b| {
        a["semantic_name"]
            .as_str()
            .cmp(&b["semantic_name"].as_str())
    });
    let mut counts = BTreeMap::<String, u64>::new();
    for e in &entries {
        if let Some(c) = e.get("confidence").and_then(Value::as_str) {
            *counts.entry(c.to_string()).or_default() += 1;
        }
    }
    serde_json::json!({
        "schema_version":"1",
        "kind":"phase6c_semantic_confidence",
        "status":"pass",
        "build": history.get("build"),
        "summary": {"semantic_count": entries.len(), "confidence_counts": counts},
        "semantics": entries,
    })
}

pub fn assess(args: &AssessArgs) -> Result<(), Box<dyn std::error::Error>> {
    let history = read_json(&args.history)?;
    let doc = assess_doc(&history);
    write_json(&args.out, &doc, args.pretty)?;
    println!(
        "confidence assess: semantics={} -> {}",
        doc.pointer("/summary/semantic_count")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        args.out.display()
    );
    Ok(())
}

fn map_by_semantic(v: &Value) -> BTreeMap<String, &Value> {
    v.get("semantic_mappings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| {
            m.get("semantic_name")
                .and_then(Value::as_str)
                .map(|s| (s.to_string(), m))
        })
        .collect()
}

pub fn compare(args: &CompareArgs) -> Result<(), Box<dyn std::error::Error>> {
    let old = read_json(&args.old)?;
    let new = read_json(&args.new)?;
    let oi = map_by_semantic(&old);
    let ni = map_by_semantic(&new);
    let names: BTreeSet<String> = oi.keys().chain(ni.keys()).cloned().collect();
    let old_abc = old.pointer("/build/abc_sha256").and_then(Value::as_str);
    let new_abc = new.pointer("/build/abc_sha256").and_then(Value::as_str);
    let changed_build = old_abc.is_some() && new_abc.is_some() && old_abc != new_abc;
    let new_profile = new
        .pointer("/build/anchor_profile_status")
        .and_then(Value::as_str);
    let mut transitions = Vec::new();
    for name in names {
        match (oi.get(&name),ni.get(&name)) {
            (Some(o),Some(n)) => {
                let same_identity=o.get("runtime_qname")==n.get("runtime_qname") && o.get("instance_size")==n.get("instance_size");
                let old_conf=base_confidence(o,old.pointer("/build/anchor_profile_status").and_then(Value::as_str));
                let mut new_conf=base_confidence(n,new_profile);
                let transition;
                if changed_build && same_identity && new_conf == "CONFIRMED_CURRENT_BUILD" {
                    new_conf="CONFIRMED";
                    transition="cross_build_confirmed_stable";
                } else if changed_build && !same_identity {
                    new_conf="PROVISIONAL";
                    transition="build_changed_semantic_changed_revalidation_required";
                } else {
                    transition=if same_identity {"stable_same_build"} else {"changed_same_build"};
                }
                transitions.push(serde_json::json!({
                    "semantic_name":name,
                    "old_runtime_qname":o.get("runtime_qname"),
                    "new_runtime_qname":n.get("runtime_qname"),
                    "old_confidence":old_conf,
                    "new_confidence":new_conf,
                    "old_is_stale": changed_build && !same_identity,
                    "transition":transition,
                    "evidence":{"gameplay_abc_changed":changed_build,"semantic_identity_stable":same_identity}
                }));
            }
            (Some(o),None) => transitions.push(serde_json::json!({"semantic_name":name,"old_runtime_qname":o.get("runtime_qname"),"new_runtime_qname":null,"old_confidence":"STALE","new_confidence":"UNRESOLVED","old_is_stale":true,"transition":"removed_or_unresolved"})),
            (None,Some(n)) => transitions.push(serde_json::json!({"semantic_name":name,"old_runtime_qname":null,"new_runtime_qname":n.get("runtime_qname"),"old_confidence":"UNRESOLVED","new_confidence":"PROVISIONAL","old_is_stale":false,"transition":"new_semantic_requires_validation"})),
            _=>{}
        }
    }
    let doc = serde_json::json!({
        "schema_version":"1",
        "kind":"phase6c_confidence_transition",
        "status":"pass",
        "old_build":old.get("build"),
        "new_build":new.get("build"),
        "gameplay_abc_changed":changed_build,
        "summary":{"semantic_count":transitions.len()},
        "transitions":transitions
    });
    write_json(&args.out, &doc, args.pretty)?;
    println!(
        "confidence compare: semantics={} abc_changed={} -> {}",
        doc.pointer("/summary/semantic_count")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        changed_build,
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::base_confidence;
    use serde_json::json;

    #[test]
    fn confidence_rules_are_fail_closed() {
        let confirmed = json!({"semantic_name":"Entity","runtime_qname":"_-C1c","status":"confirmed_for_build","runtime_status":"validated"});
        assert_eq!(
            base_confidence(&confirmed, Some("exact_known_build")),
            "CONFIRMED_CURRENT_BUILD"
        );
        assert_eq!(
            base_confidence(&confirmed, Some("unknown_build")),
            "STRUCTURALLY_MATCHED"
        );
        let unresolved = json!({"semantic_name":"Entity","runtime_qname":"","status":"confirmed_for_build","runtime_status":"validated"});
        assert_eq!(
            base_confidence(&unresolved, Some("exact_known_build")),
            "UNRESOLVED"
        );
        let provisional = json!({"semantic_name":"Entity","runtime_qname":"_-C1c","status":"candidate","runtime_status":"unvalidated"});
        assert_eq!(
            base_confidence(&provisional, Some("exact_known_build")),
            "PROVISIONAL"
        );
    }
}
