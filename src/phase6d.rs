//! Phase 6D canonical semantic database.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BuildArgs {
    pub history: PathBuf,
    pub confidence: PathBuf,
    pub manifest: Option<PathBuf>,
    pub out: PathBuf,
    pub pretty: bool,
}

#[derive(Debug, Clone)]
pub struct QueryArgs {
    pub database: PathBuf,
    pub term: String,
    pub out: Option<PathBuf>,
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

fn confidence_index(v: &Value) -> BTreeMap<String, &Value> {
    v.get("semantics")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            e.get("semantic_name")
                .and_then(Value::as_str)
                .map(|s| (s.to_string(), e))
        })
        .collect()
}

pub fn build(args: &BuildArgs) -> Result<(), Box<dyn std::error::Error>> {
    let history = read_json(&args.history)?;
    let confidence = read_json(&args.confidence)?;
    if history.get("kind").and_then(Value::as_str) != Some("phase6b_build_history_record") {
        return Err("history input is not a Phase 6B normalized record".into());
    }
    if confidence.get("kind").and_then(Value::as_str) != Some("phase6c_semantic_confidence") {
        return Err("confidence input is not a Phase 6C assessment".into());
    }
    if history.get("build") != confidence.get("build") {
        return Err("history/confidence build identity mismatch".into());
    }
    let ci = confidence_index(&confidence);
    let mut semantic_types = Vec::new();
    for m in history
        .get("semantic_mappings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let name = m.get("semantic_name").and_then(Value::as_str).unwrap_or("");
        let c = ci.get(name);
        semantic_types.push(serde_json::json!({
            "semantic_name":name,
            "runtime_qname":m.get("runtime_qname"),
            "instance_size":m.get("instance_size"),
            "source_status":m.get("status"),
            "runtime_status":m.get("runtime_status"),
            "confidence":c.and_then(|v|v.get("confidence")),
            "evidence":c.and_then(|v|v.get("evidence")),
        }));
    }
    semantic_types.sort_by(|a, b| {
        a["semantic_name"]
            .as_str()
            .cmp(&b["semantic_name"].as_str())
    });

    let mut symbols = Vec::new();
    let mut manifest_meta = Value::Null;
    if let Some(path) = &args.manifest {
        let manifest = read_json(path)?;
        if manifest.get("access_mode").and_then(Value::as_str) != Some("read_only") {
            return Err("semantic manifest is not read_only".into());
        }
        if manifest.get("air_sha256") != history.pointer("/build/air_sha256") {
            return Err("semantic manifest AIR hash does not match history build".into());
        }
        for s in manifest
            .get("symbols")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if s.get("access").and_then(Value::as_str) != Some("read_only") {
                return Err("manifest contains non-read-only symbol".into());
            }
            symbols.push(serde_json::json!({
                "id":s.get("id"),
                "group":s.get("group"),
                "root":s.get("root"),
                "value_type":s.get("value_type"),
                "access":"read_only",
                "live_proof":s.get("live_proof"),
                "steps":s.get("steps"),
                "validation":s.get("validation"),
            }));
        }
        symbols.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        manifest_meta = serde_json::json!({"kind":manifest.get("kind"),"air_sha256":manifest.get("air_sha256"),"symbol_count":symbols.len(),"epoch_evidence_included":false});
    }

    let classes = history
        .get("classes")
        .cloned()
        .unwrap_or_else(|| Value::Array(vec![]));
    let class_count = classes.as_array().map(Vec::len).unwrap_or(0);
    let field_count = classes
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            c.get("fields")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0)
        })
        .sum::<usize>();
    let doc = serde_json::json!({
        "schema_version":"1",
        "kind":"phase6d_canonical_semantic_database",
        "status":"pass",
        "read_only":true,
        "epoch_local_addresses_included":false,
        "build":history.get("build"),
        "summary":{"classes":class_count,"fields":field_count,"semantic_types":semantic_types.len(),"symbols":symbols.len()},
        "classes":classes,
        "semantic_types":semantic_types,
        "symbols":symbols,
        "sources":{"history":args.history,"confidence":args.confidence,"manifest":args.manifest},
        "manifest":manifest_meta
    });
    write_json(&args.out, &doc, args.pretty)?;
    println!("database build: classes={class_count} fields={field_count} semantic_types={} symbols={} -> {}", doc.pointer("/summary/semantic_types").and_then(Value::as_u64).unwrap_or(0), doc.pointer("/summary/symbols").and_then(Value::as_u64).unwrap_or(0), args.out.display());
    Ok(())
}

fn contains_ci(v: Option<&str>, term: &str) -> bool {
    v.is_some_and(|s| s.to_lowercase().contains(term))
}

pub fn query(args: &QueryArgs) -> Result<(), Box<dyn std::error::Error>> {
    let db = read_json(&args.database)?;
    if db.get("kind").and_then(Value::as_str) != Some("phase6d_canonical_semantic_database") {
        return Err("input is not a Phase 6D canonical database".into());
    }
    let term = args.term.to_lowercase();
    let mut classes = Vec::new();
    let mut fields = Vec::new();
    let mut semantics = Vec::new();
    let mut symbols = Vec::new();
    for c in db
        .get("classes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if contains_ci(c.get("qname").and_then(Value::as_str), &term) {
            classes.push(c.clone());
        }
        for f in c
            .get("fields")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if contains_ci(f.get("qname").and_then(Value::as_str), &term)
                || contains_ci(f.get("name").and_then(Value::as_str), &term)
                || contains_ci(f.get("declared_type").and_then(Value::as_str), &term)
            {
                fields.push(f.clone());
            }
        }
    }
    for s in db
        .get("semantic_types")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if contains_ci(s.get("semantic_name").and_then(Value::as_str), &term)
            || contains_ci(s.get("runtime_qname").and_then(Value::as_str), &term)
        {
            semantics.push(s.clone());
        }
    }
    for s in db
        .get("symbols")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if contains_ci(s.get("id").and_then(Value::as_str), &term)
            || contains_ci(s.get("group").and_then(Value::as_str), &term)
            || contains_ci(s.get("root").and_then(Value::as_str), &term)
        {
            symbols.push(s.clone());
        }
    }
    let result = serde_json::json!({"schema_version":"1","kind":"phase6d_database_query","term":args.term,"summary":{"classes":classes.len(),"fields":fields.len(),"semantic_types":semantics.len(),"symbols":symbols.len(),"total":classes.len()+fields.len()+semantics.len()+symbols.len()},"results":{"classes":classes,"fields":fields,"semantic_types":semantics,"symbols":symbols}});
    if let Some(out) = &args.out {
        write_json(out, &result, args.pretty)?;
    } else if args.pretty {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        println!("{}", serde_json::to_string(&result)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::contains_ci;
    #[test]
    fn query_matching_is_case_insensitive() {
        assert!(contains_ci(Some("CameraController"), "camera"));
        assert!(!contains_ci(Some("Entity"), "camera"));
    }
}
