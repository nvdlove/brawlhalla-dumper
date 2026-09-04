//! Phase 6E offline PowerType knowledge base.
//!
//! The knowledge base is deliberately honest about identity coverage: the sealed
//! runtime population authenticates 3,709 PowerType instances, while the sealed
//! Phase 4N non-default catalog currently identifies 520 of them by PowerID/name.
//! Epoch-local object addresses are never published.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BuildArgs {
    pub database: PathBuf,
    pub population: PathBuf,
    pub identified_catalog: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

#[derive(Debug, Clone)]
pub struct QueryArgs {
    pub knowledge: PathBuf,
    pub term: String,
    pub out: Option<PathBuf>,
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
    let bytes = fs::read(path)?;
    let slice = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    Ok(serde_json::from_slice(slice)?)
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

fn power_population_count(v: &Value) -> usize {
    v.pointer("/scan/instances")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter(|x| x.get("runtime_qname").and_then(Value::as_str) == Some("PowerType"))
                .count()
        })
        .unwrap_or(0)
}

fn power_semantic_definitions(db: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = db
        .get("symbols")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|s| {
            let id = s.get("id").and_then(Value::as_str).unwrap_or("");
            let group = s.get("group").and_then(Value::as_str).unwrap_or("");
            id.contains("power")
                || matches!(group, "Hit" | "Collision" | "Power Propagation" | "Timing")
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    out
}

fn stable_record(raw: &Value) -> Result<Value, Box<dyn std::error::Error>> {
    let id = raw
        .get("power_id")
        .and_then(Value::as_u64)
        .ok_or("identified PowerType missing power_id")?;
    if id == 0 {
        return Err("identified PowerType has zero power_id".into());
    }
    let name = raw
        .get("name")
        .and_then(Value::as_str)
        .ok_or("identified PowerType missing name")?;
    if name.is_empty() {
        return Err("identified PowerType has empty name".into());
    }
    Ok(serde_json::json!({
        "power_id":id,
        "name":name,
        "identity_status":"IDENTIFIED_CURRENT_BUILD",
        "propagation":{
            "use_collision_as_target_pos":raw.get("use_collision").and_then(Value::as_bool).unwrap_or(false),
            "mirror_impulse_offset":raw.get("mirror_impulse").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_target_as_source":raw.get("target_as_source").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_same_source_pos":raw.get("same_source").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_same_target_pos_mode":raw.get("same_target_mode").and_then(Value::as_u64).unwrap_or(0),
            "mirror_offset_center":raw.get("mirror_center").and_then(Value::as_i64).unwrap_or(0),
            "force_power_facing":raw.get("force_facing").and_then(Value::as_i64).unwrap_or(0)
        }
    }))
}

pub fn build(args: &BuildArgs) -> Result<(), Box<dyn std::error::Error>> {
    let db = read_json(&args.database)?;
    if db.get("kind").and_then(Value::as_str) != Some("phase6d_canonical_semantic_database") {
        return Err("database input is not Phase 6D canonical DB".into());
    }
    if db.get("read_only").and_then(Value::as_bool) != Some(true)
        || db
            .get("epoch_local_addresses_included")
            .and_then(Value::as_bool)
            != Some(false)
    {
        return Err("canonical DB safety contract invalid".into());
    }
    let population = read_json(&args.population)?;
    if population.get("air_sha256") != db.pointer("/build/air_sha256") {
        return Err("PowerType population AIR hash does not match canonical DB".into());
    }
    let authenticated = power_population_count(&population);
    if authenticated == 0 {
        return Err("no authenticated PowerType population found".into());
    }
    let raw = read_json(&args.identified_catalog)?;
    let arr = raw
        .as_array()
        .ok_or("identified PowerType catalog must be an array")?;
    let mut powers = Vec::with_capacity(arr.len());
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    for r in arr {
        let rec = stable_record(r)?;
        let id = rec["power_id"].as_u64().unwrap();
        let name = rec["name"].as_str().unwrap().to_string();
        if !ids.insert(id) {
            return Err(format!("duplicate PowerID in identified catalog: {id}").into());
        }
        if !names.insert(name.clone()) {
            return Err(format!("duplicate Power name in identified catalog: {name}").into());
        }
        powers.push(rec);
    }
    powers.sort_by_key(|v| v["power_id"].as_u64().unwrap_or(0));
    if powers.len() > authenticated {
        return Err("identified PowerType count exceeds authenticated population".into());
    }
    let defs = power_semantic_definitions(&db);
    let doc = serde_json::json!({
        "schema_version":"1",
        "kind":"phase6e_power_knowledge_base",
        "status":"pass",
        "read_only":true,
        "epoch_local_addresses_included":false,
        "build":db.get("build"),
        "coverage":{
            "authenticated_population_count":authenticated,
            "identified_catalog_count":powers.len(),
            "unidentified_authenticated_count":authenticated-powers.len(),
            "identity_coverage_complete":powers.len()==authenticated,
            "identified_catalog_scope":"nondefault_phase4n_properties"
        },
        "property_model":{
            "record_properties":["PowerID","PowerName","UseCollisionAsTargetPos","MirrorImpulseOffset","ComboUseTargetAsSource","ComboUseSameSourcePos","ComboUseSameTargetPos","MirrorOffsetCenter","ForcePowerFacing"],
            "semantic_definitions":defs
        },
        "powers":powers,
        "sources":{"canonical_database":args.database,"authenticated_population":args.population,"identified_catalog":args.identified_catalog}
    });
    write_json(&args.out, &doc, args.pretty)?;
    println!(
        "power knowledge build: authenticated={authenticated} identified={} semantic_defs={} -> {}",
        doc.pointer("/coverage/identified_catalog_count")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        doc.pointer("/property_model/semantic_definitions")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        args.out.display()
    );
    Ok(())
}

pub fn query(args: &QueryArgs) -> Result<(), Box<dyn std::error::Error>> {
    let kb = read_json(&args.knowledge)?;
    if kb.get("kind").and_then(Value::as_str) != Some("phase6e_power_knowledge_base") {
        return Err("input is not Phase 6E PowerType knowledge base".into());
    }
    if args.term.trim().is_empty() {
        return Err("PowerType query term must not be empty".into());
    }
    let needle = args.term.to_lowercase();
    let numeric = args.term.parse::<u64>().ok();
    let mut matches = Vec::new();
    for p in kb
        .get("powers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = p.get("power_id").and_then(Value::as_u64);
        let name = p.get("name").and_then(Value::as_str).unwrap_or("");
        if numeric.is_some_and(|n| id == Some(n)) || name.to_lowercase().contains(&needle) {
            matches.push(p.clone());
        }
    }
    let result = serde_json::json!({"schema_version":"1","kind":"phase6e_power_query","term":args.term,"matched":matches.len(),"results":matches});
    if let Some(out) = &args.out {
        write_json(out, &result, args.pretty)?;
    } else if args.pretty {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        println!("{}", serde_json::to_string(&result)?);
    }
    Ok(())
}

fn index_powers(v: &Value) -> BTreeMap<u64, &Value> {
    v.get("powers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| p.get("power_id").and_then(Value::as_u64).map(|id| (id, p)))
        .collect()
}

pub fn diff(args: &DiffArgs) -> Result<(), Box<dyn std::error::Error>> {
    let old = read_json(&args.old)?;
    let new = read_json(&args.new)?;
    if old.get("kind").and_then(Value::as_str) != Some("phase6e_power_knowledge_base")
        || new.get("kind").and_then(Value::as_str) != Some("phase6e_power_knowledge_base")
    {
        return Err("both diff inputs must be Phase 6E knowledge bases".into());
    }
    let oi = index_powers(&old);
    let ni = index_powers(&new);
    let ids: BTreeSet<u64> = oi.keys().chain(ni.keys()).copied().collect();
    let mut changes = Vec::new();
    for id in ids {
        match (oi.get(&id), ni.get(&id)) {
            (None, Some(n)) => {
                changes.push(serde_json::json!({"power_id":id,"change":"added","new":n}))
            }
            (Some(o), None) => {
                changes.push(serde_json::json!({"power_id":id,"change":"removed","old":o}))
            }
            (Some(o), Some(n)) if *o != *n => {
                changes.push(serde_json::json!({"power_id":id,"change":"changed","old":o,"new":n}))
            }
            _ => {}
        }
    }
    let old_abc = old.pointer("/build/abc_sha256").and_then(Value::as_str);
    let new_abc = new.pointer("/build/abc_sha256").and_then(Value::as_str);
    let doc = serde_json::json!({"schema_version":"1","kind":"phase6e_power_diff","status":"pass","gameplay_abc_changed":old_abc.is_some()&&new_abc.is_some()&&old_abc!=new_abc,"summary":{"changes":changes.len()},"changes":changes});
    write_json(&args.out, &doc, args.pretty)?;
    println!(
        "power knowledge diff: changes={} -> {}",
        doc.pointer("/summary/changes")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{power_population_count, stable_record};
    use serde_json::json;
    #[test]
    fn population_count_filters_only_powertype() {
        let v = json!({"scan":{"instances":[{"runtime_qname":"PowerType"},{"runtime_qname":"Entity"},{"runtime_qname":"PowerType"}]}});
        assert_eq!(power_population_count(&v), 2);
    }
    #[test]
    fn stable_record_drops_epoch_address() {
        let r = json!({"address":"0xDEADBEEF","power_id":7,"name":"Seven","use_collision":true,"mirror_impulse":false,"target_as_source":false,"same_source":false,"same_target_mode":0,"mirror_center":0,"force_facing":0});
        let s = stable_record(&r).unwrap();
        assert!(s.get("address").is_none());
        assert_eq!(s["power_id"], 7);
    }
}
