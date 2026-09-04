//! Phase 6B normalized build history and semantic diff engine.
//!
//! Epoch-local addresses are intentionally excluded. Build history compares
//! stable identities: build hashes, class QName/size, ABC fields, and semantic
//! name -> runtime QName/size/status mappings.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CaptureArgs {
    pub input_dir: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

#[derive(Debug, Clone)]
pub struct DiffArgs {
    pub old: PathBuf,
    pub new: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

fn read_json(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn sha256_file(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut h = Sha256::new();
    h.update(fs::read(path)?);
    Ok(format!("{:x}", h.finalize()))
}

fn required(dir: &Path, name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let p = dir.join(name);
    if !p.is_file() {
        return Err(format!("required sealed artifact missing: {}", p.display()).into());
    }
    Ok(p)
}

fn class_qname(v: &Value) -> Option<&str> {
    v.pointer("/qname/qualified")
        .and_then(Value::as_str)
        .or_else(|| v.get("qname").and_then(Value::as_str))
}

fn normalize_record(
    fingerprint: &Value,
    runtime: &Value,
    abc: &Value,
    bridge: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let mut runtime_sizes = BTreeMap::<String, u64>::new();
    for c in runtime
        .get("classes")
        .and_then(Value::as_array)
        .ok_or("runtime catalog missing classes")?
    {
        if let Some(name) = class_qname(c) {
            runtime_sizes.insert(
                name.to_string(),
                c.get("instance_size").and_then(Value::as_u64).unwrap_or(0),
            );
        }
    }

    let mut abc_classes = Vec::new();
    for c in abc
        .get("classes")
        .and_then(Value::as_array)
        .ok_or("ABC analysis missing classes")?
    {
        let Some(qname) = c.get("qname").and_then(Value::as_str) else {
            continue;
        };
        let mut fields = Vec::new();
        if let Some(items) = c.get("fields").and_then(Value::as_array) {
            for f in items {
                let Some(fq) = f.get("qname").and_then(Value::as_str) else {
                    continue;
                };
                fields.push(serde_json::json!({
                    "qname": fq,
                    "name": f.get("name").and_then(Value::as_str).unwrap_or(""),
                    "declared_type": f.get("declared_type").and_then(Value::as_str).unwrap_or("*"),
                    "byte_offset": f.get("byte_offset").and_then(Value::as_u64).unwrap_or(0),
                    "trait_kind": f.get("trait_kind").and_then(Value::as_str).unwrap_or("unknown"),
                }));
            }
        }
        fields.sort_by(|a, b| a["qname"].as_str().cmp(&b["qname"].as_str()));
        abc_classes.push(serde_json::json!({
            "qname": qname,
            "super_qname": c.get("super_qname").and_then(Value::as_str),
            "abc_instance_size": c.get("instance_size").and_then(Value::as_u64).unwrap_or(0),
            "runtime_instance_size": runtime_sizes.get(qname).copied(),
            "fields": fields,
        }));
    }
    abc_classes.sort_by(|a, b| a["qname"].as_str().cmp(&b["qname"].as_str()));

    let mut semantics = Vec::new();
    for m in bridge
        .get("mappings")
        .and_then(Value::as_array)
        .ok_or("semantic bridge missing mappings")?
    {
        semantics.push(serde_json::json!({
            "semantic_name": m.get("semantic_name").and_then(Value::as_str).unwrap_or(""),
            "runtime_qname": m.get("runtime_qname").and_then(Value::as_str).unwrap_or(""),
            "instance_size": m.get("instance_size").and_then(Value::as_u64).unwrap_or(0),
            "status": m.get("status").and_then(Value::as_str).unwrap_or("unknown"),
            "runtime_status": m.get("runtime_status").and_then(Value::as_str).unwrap_or("unknown"),
        }));
    }
    semantics.sort_by(|a, b| {
        a["semantic_name"]
            .as_str()
            .cmp(&b["semantic_name"].as_str())
    });

    Ok(serde_json::json!({
        "schema_version": "1",
        "kind": "phase6b_build_history_record",
        "normalized": true,
        "epoch_local_addresses_included": false,
        "build": {
            "anchor_profile_status": fingerprint.get("anchor_profile_status").and_then(Value::as_str),
            "exe_sha256": fingerprint.pointer("/process/exe_sha256").and_then(Value::as_str),
            "air_sha256": fingerprint.pointer("/air/sha256").and_then(Value::as_str),
            "abc_sha256": abc.get("sha256").and_then(Value::as_str).or_else(|| bridge.get("abc_sha256").and_then(Value::as_str)),
        },
        "counts": {
            "runtime_classes": runtime.get("classes").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
            "abc_classes": abc_classes.len(),
            "semantic_mappings": semantics.len(),
        },
        "classes": abc_classes,
        "semantic_mappings": semantics,
    }))
}

pub fn capture(args: &CaptureArgs) -> Result<(), Box<dyn std::error::Error>> {
    let fp_path = required(&args.input_dir, "fingerprint.json")?;
    let runtime_path = required(&args.input_dir, "runtime_classes.json")?;
    let abc_path = required(&args.input_dir, "abc_analysis.json")?;
    let bridge_path = required(&args.input_dir, "bridge.json")?;
    let mut record = normalize_record(
        &read_json(&fp_path)?,
        &read_json(&runtime_path)?,
        &read_json(&abc_path)?,
        &read_json(&bridge_path)?,
    )?;
    record["source_artifacts"] = serde_json::json!({
        "fingerprint_sha256": sha256_file(&fp_path)?,
        "runtime_classes_sha256": sha256_file(&runtime_path)?,
        "abc_analysis_sha256": sha256_file(&abc_path)?,
        "bridge_sha256": sha256_file(&bridge_path)?,
    });
    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = if args.pretty {
        serde_json::to_vec_pretty(&record)?
    } else {
        serde_json::to_vec(&record)?
    };
    fs::write(&args.out, bytes)?;
    println!(
        "history capture: classes={} semantics={} normalized=true -> {}",
        record
            .pointer("/counts/abc_classes")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        record
            .pointer("/counts/semantic_mappings")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        args.out.display()
    );
    Ok(())
}

fn index<'a>(items: &'a [Value], key: &str) -> BTreeMap<String, &'a Value> {
    items
        .iter()
        .filter_map(|v| {
            v.get(key)
                .and_then(Value::as_str)
                .map(|s| (s.to_string(), v))
        })
        .collect()
}

fn semantic_diff(old: &Value, new: &Value) -> Value {
    let old_classes = old
        .get("classes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let new_classes = new
        .get("classes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let oi = index(&old_classes, "qname");
    let ni = index(&new_classes, "qname");
    let names: BTreeSet<String> = oi.keys().chain(ni.keys()).cloned().collect();
    let mut class_changes = Vec::new();
    let mut field_changes = Vec::new();

    for name in names {
        match (oi.get(&name), ni.get(&name)) {
            (None, Some(n)) => class_changes.push(serde_json::json!({"qname":name,"change":"added","new_size":n.get("abc_instance_size")})),
            (Some(o), None) => class_changes.push(serde_json::json!({"qname":name,"change":"removed","old_size":o.get("abc_instance_size")})),
            (Some(o), Some(n)) => {
                let os = o.get("abc_instance_size").and_then(Value::as_u64);
                let ns = n.get("abc_instance_size").and_then(Value::as_u64);
                if os != ns {
                    class_changes.push(serde_json::json!({"qname":name,"change":"size_changed","old_size":os,"new_size":ns}));
                }
                let of = o.get("fields").and_then(Value::as_array).cloned().unwrap_or_default();
                let nf = n.get("fields").and_then(Value::as_array).cloned().unwrap_or_default();
                let ofi = index(&of, "qname");
                let nfi = index(&nf, "qname");
                let fnames: BTreeSet<String> = ofi.keys().chain(nfi.keys()).cloned().collect();
                for fq in fnames {
                    match (ofi.get(&fq), nfi.get(&fq)) {
                        (None, Some(v)) => field_changes.push(serde_json::json!({"class":name,"field":fq,"change":"added","new_offset":v.get("byte_offset"),"new_type":v.get("declared_type")})),
                        (Some(v), None) => field_changes.push(serde_json::json!({"class":name,"field":fq,"change":"removed","old_offset":v.get("byte_offset"),"old_type":v.get("declared_type")})),
                        (Some(a), Some(b)) => {
                            let ao=a.get("byte_offset"); let bo=b.get("byte_offset");
                            let at=a.get("declared_type"); let bt=b.get("declared_type");
                            if ao != bo || at != bt {
                                field_changes.push(serde_json::json!({"class":name,"field":fq,"change": if ao != bo {"moved_or_changed"} else {"type_changed"},"old_offset":ao,"new_offset":bo,"old_type":at,"new_type":bt}));
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    let os = old
        .get("semantic_mappings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let ns = new
        .get("semantic_mappings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let osi = index(&os, "semantic_name");
    let nsi = index(&ns, "semantic_name");
    let snames: BTreeSet<String> = osi.keys().chain(nsi.keys()).cloned().collect();
    let mut semantic_changes = Vec::new();
    for name in snames {
        match (osi.get(&name), nsi.get(&name)) {
            (None, Some(n)) => semantic_changes
                .push(serde_json::json!({"semantic_name":name,"change":"added","new":n})),
            (Some(o), None) => semantic_changes
                .push(serde_json::json!({"semantic_name":name,"change":"removed","old":o})),
            (Some(o), Some(n)) if *o != *n => semantic_changes
                .push(serde_json::json!({"semantic_name":name,"change":"changed","old":o,"new":n})),
            _ => {}
        }
    }

    serde_json::json!({
        "class_changes": class_changes,
        "field_changes": field_changes,
        "semantic_changes": semantic_changes,
    })
}

pub fn diff(args: &DiffArgs) -> Result<(), Box<dyn std::error::Error>> {
    let old = read_json(&args.old)?;
    let new = read_json(&args.new)?;
    let changes = semantic_diff(&old, &new);
    let cc = changes["class_changes"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let fc = changes["field_changes"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let sc = changes["semantic_changes"]
        .as_array()
        .map(Vec::len)
        .unwrap_or(0);
    let old_abc = old.pointer("/build/abc_sha256").and_then(Value::as_str);
    let new_abc = new.pointer("/build/abc_sha256").and_then(Value::as_str);
    let doc = serde_json::json!({
        "schema_version": "1",
        "kind": "phase6b_build_diff",
        "status": "pass",
        "old_build": old.get("build"),
        "new_build": new.get("build"),
        "same_gameplay_abc": old_abc.is_some() && old_abc == new_abc,
        "summary": {
            "class_changes": cc,
            "field_changes": fc,
            "semantic_changes": sc,
            "total_changes": cc + fc + sc,
        },
        "changes": changes,
    });
    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = if args.pretty {
        serde_json::to_vec_pretty(&doc)?
    } else {
        serde_json::to_vec(&doc)?
    };
    fs::write(&args.out, bytes)?;
    println!(
        "history diff: class_changes={cc} field_changes={fc} semantic_changes={sc} -> {}",
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::semantic_diff;
    use serde_json::json;

    #[test]
    fn diff_ignores_epoch_addresses_by_construction_and_detects_semantic_moves() {
        let old = json!({
            "classes":[{"qname":"Entity","runtime_instance_size":100,"abc_instance_size":100,"fields":[{"qname":"Entity.x","declared_type":"Number","byte_offset":32}]}],
            "semantic_mappings":[{"semantic_name":"Entity","runtime_qname":"_-A","instance_size":100,"status":"confirmed_for_build","runtime_status":"validated"}]
        });
        let new = json!({
            "classes":[{"qname":"Entity","runtime_instance_size":108,"abc_instance_size":108,"fields":[{"qname":"Entity.x","declared_type":"Number","byte_offset":40}]}],
            "semantic_mappings":[{"semantic_name":"Entity","runtime_qname":"_-B","instance_size":108,"status":"confirmed_for_build","runtime_status":"validated"}]
        });
        let d = semantic_diff(&old, &new);
        assert_eq!(d["class_changes"].as_array().unwrap().len(), 1);
        assert_eq!(d["field_changes"].as_array().unwrap().len(), 1);
        assert_eq!(d["semantic_changes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn identical_normalized_records_have_zero_changes() {
        let v = json!({"classes":[],"semantic_mappings":[]});
        let d = semantic_diff(&v, &v);
        assert_eq!(d["class_changes"].as_array().unwrap().len(), 0);
        assert_eq!(d["field_changes"].as_array().unwrap().len(), 0);
        assert_eq!(d["semantic_changes"].as_array().unwrap().len(), 0);
    }
}
