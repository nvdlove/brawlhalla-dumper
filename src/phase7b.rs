//! Phase 7B complete PowerType propagation/facing catalog.
//!
//! Phase 4N proved that `nondefault_power_catalog.json` was produced by an
//! exhaustive pass over all 3,709 authenticated PowerType instances.  Phase 7A
//! independently recovered a stable PowerID/name identity for all 3,709.  This
//! module joins those two frozen evidence sets without publishing epoch-local
//! addresses.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BuildArgs {
    pub identity_catalog: PathBuf,
    pub nondefault_catalog: PathBuf,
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

fn default_properties() -> Value {
    serde_json::json!({
        "use_collision_as_target_pos": false,
        "mirror_impulse_offset": false,
        "combo_use_target_as_source": false,
        "combo_use_same_source_pos": false,
        "combo_use_same_target_pos_mode": 0,
        "mirror_offset_center": 0,
        "force_power_facing": 0
    })
}

fn normalized_overlay(raw: &Value) -> Result<Value, Box<dyn std::error::Error>> {
    let id = raw
        .get("power_id")
        .and_then(Value::as_u64)
        .ok_or("Phase 4N overlay record missing power_id")?;
    let name = raw
        .get("name")
        .and_then(Value::as_str)
        .ok_or("Phase 4N overlay record missing name")?;
    if id == 0 || name.is_empty() {
        return Err("Phase 4N overlay record has invalid identity".into());
    }
    Ok(serde_json::json!({
        "power_id": id,
        "name": name,
        "properties": {
            "use_collision_as_target_pos": raw.get("use_collision").and_then(Value::as_bool).unwrap_or(false),
            "mirror_impulse_offset": raw.get("mirror_impulse").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_target_as_source": raw.get("target_as_source").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_same_source_pos": raw.get("same_source").and_then(Value::as_bool).unwrap_or(false),
            "combo_use_same_target_pos_mode": raw.get("same_target_mode").and_then(Value::as_u64).unwrap_or(0),
            "mirror_offset_center": raw.get("mirror_center").and_then(Value::as_i64).unwrap_or(0),
            "force_power_facing": raw.get("force_facing").and_then(Value::as_i64).unwrap_or(0)
        }
    }))
}

fn any_nondefault(properties: &Value) -> bool {
    properties["use_collision_as_target_pos"].as_bool() == Some(true)
        || properties["mirror_impulse_offset"].as_bool() == Some(true)
        || properties["combo_use_target_as_source"].as_bool() == Some(true)
        || properties["combo_use_same_source_pos"].as_bool() == Some(true)
        || properties["combo_use_same_target_pos_mode"]
            .as_u64()
            .unwrap_or(0)
            != 0
        || properties["mirror_offset_center"].as_i64().unwrap_or(0) != 0
        || properties["force_power_facing"].as_i64().unwrap_or(0) != 0
}

pub fn build(args: &BuildArgs) -> Result<(), Box<dyn std::error::Error>> {
    let identities = read_json(&args.identity_catalog)?;
    if identities.get("kind").and_then(Value::as_str) != Some("phase7a_power_identity_catalog")
        || identities.get("read_only").and_then(Value::as_bool) != Some(true)
        || identities
            .get("epoch_local_addresses_included")
            .and_then(Value::as_bool)
            != Some(false)
    {
        return Err("identity input is not a safe Phase 7A catalog".into());
    }
    let identity_records = identities
        .get("records")
        .and_then(Value::as_array)
        .ok_or("Phase 7A catalog missing records")?;
    if identity_records.len() != 3709 {
        return Err(format!(
            "pinned-build Phase 7A identity count must be 3709, got {}",
            identity_records.len()
        )
        .into());
    }

    let overlay_raw = read_json(&args.nondefault_catalog)?;
    let overlay_array = overlay_raw
        .as_array()
        .ok_or("Phase 4N nondefault catalog must be an array")?;
    if overlay_array.len() != 520 {
        return Err(format!(
            "pinned-build Phase 4N nondefault count must be 520, got {}",
            overlay_array.len()
        )
        .into());
    }

    let mut overlay = BTreeMap::<u64, Value>::new();
    for raw in overlay_array {
        let normalized = normalized_overlay(raw)?;
        let id = normalized["power_id"].as_u64().unwrap();
        if !any_nondefault(&normalized["properties"]) {
            return Err(
                format!("Phase 4N overlay PowerID {id} has no non-default property").into(),
            );
        }
        if overlay.insert(id, normalized).is_some() {
            return Err(format!("duplicate Phase 4N PowerID {id}").into());
        }
    }

    let mut seen_ids = BTreeSet::new();
    let mut seen_names = BTreeSet::new();
    let mut records = Vec::with_capacity(identity_records.len());
    let mut explicit_nondefault = 0usize;
    let mut exhaustive_default = 0usize;
    for identity in identity_records {
        let id = identity
            .get("power_id")
            .and_then(Value::as_u64)
            .ok_or("Phase 7A identity record missing power_id")?;
        let name = identity
            .get("name")
            .and_then(Value::as_str)
            .ok_or("Phase 7A identity record missing name")?;
        if !seen_ids.insert(id) || !seen_names.insert(name.to_string()) {
            return Err(format!("duplicate Phase 7A identity for PowerID {id} / {name}").into());
        }
        if let Some(special) = overlay.remove(&id) {
            if special["name"].as_str() != Some(name) {
                return Err(format!(
                    "Phase 4N/7A identity mismatch for PowerID {id}: '{}' vs '{}'",
                    special["name"].as_str().unwrap_or(""),
                    name
                )
                .into());
            }
            explicit_nondefault += 1;
            records.push(serde_json::json!({
                "power_id": id,
                "name": name,
                "properties": special["properties"],
                "property_provenance": "phase4n_exhaustive_nondefault_observation"
            }));
        } else {
            exhaustive_default += 1;
            records.push(serde_json::json!({
                "power_id": id,
                "name": name,
                "properties": default_properties(),
                "property_provenance": "phase4n_exhaustive_default_by_absence"
            }));
        }
    }
    if !overlay.is_empty() {
        return Err(format!(
            "{} Phase 4N overlay records were absent from Phase 7A identities",
            overlay.len()
        )
        .into());
    }
    records.sort_by_key(|record| record["power_id"].as_u64().unwrap_or(0));

    let doc = serde_json::json!({
        "schema_version": "1",
        "kind": "phase7b_complete_power_property_catalog",
        "status": "pass",
        "read_only": true,
        "epoch_local_addresses_included": false,
        "scope": "pinned_build_phase4n_propagation_and_facing",
        "counts": {
            "records": records.len(),
            "explicit_nondefault_records": explicit_nondefault,
            "exhaustive_default_records": exhaustive_default,
            "identity_records": identity_records.len()
        },
        "property_defaults": default_properties(),
        "properties": [
            "UseCollisionAsTargetPos",
            "MirrorImpulseOffset",
            "ComboUseTargetAsSource",
            "ComboUseSameSourcePos",
            "ComboUseSameTargetPos",
            "MirrorOffsetCenter",
            "ForcePowerFacing"
        ],
        "sources": {
            "identity_catalog": args.identity_catalog,
            "nondefault_catalog": args.nondefault_catalog,
            "phase4n_exhaustive_population": 3709,
            "phase4n_nondefault_count": 520
        },
        "records": records
    });
    write_json(&args.out, &doc, args.pretty)?;
    println!(
        "power-catalog build: records={} nondefault={} defaults={} -> {}",
        doc["counts"]["records"].as_u64().unwrap_or(0),
        explicit_nondefault,
        exhaustive_default,
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{any_nondefault, default_properties, normalized_overlay};
    use serde_json::json;

    #[test]
    fn default_property_set_is_default() {
        assert!(!any_nondefault(&default_properties()));
    }

    #[test]
    fn overlay_normalizes_phase4n_field_names() {
        let value = normalized_overlay(&json!({
            "power_id": 7,
            "name": "Seven",
            "use_collision": true,
            "mirror_impulse": false,
            "target_as_source": false,
            "same_source": false,
            "same_target_mode": 0,
            "mirror_center": 0,
            "force_facing": 0
        }))
        .unwrap();
        assert_eq!(value["power_id"], 7);
        assert_eq!(value["properties"]["use_collision_as_target_pos"], true);
        assert!(any_nondefault(&value["properties"]));
    }
}
