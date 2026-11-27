//! Build-scoped read-only Cheat Engine semantic manifest generation.
//!
//! The manifest intentionally stores recovery recipes and semantic type pins,
//! not epoch-local heap addresses. Current addresses are emitted only under
//! `epoch_evidence` so consumers cannot mistake them for stable offsets.

use crate::live::runtime::entity_layout::{
    entity_layout_for_abc_sha256, EntityLayout, BUILD_25942757_GAMEPLAY_ABC_SHA256,
    LEGACY_GAMEPLAY_ABC_SHA256, SCRAMBLED_GAMEPLAY_ABC_SHA256,
};
use jsonschema::JSONSchema;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

const CURRENT_AIR_SHA256: &str = "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4";
// Build-scoped live evidence: docs/PHASE4A_POWERID_LIVE_VERDICT.md records
// 409 authenticated active-Power samples and 20 distinct non-null PowerIDs.
// This constant is safe only because manifest generation hard-gates the exact AIR hash above.
const CURRENT_BUILD_POWER_ID_LIVE_NONNULL_PROVEN: bool = true;
// Phase 4H live evidence on the exact AIR hash proves dependent-string decoding for
// ScoringType (TRAINING), ItemType (Sword), and multiple live PowerType names.
const CURRENT_BUILD_SCORING_NAME_LIVE_PROVEN: bool = true;
const CURRENT_BUILD_ITEM_NAME_LIVE_PROVEN: bool = true;
const CURRENT_BUILD_POWER_NAME_LIVE_PROVEN: bool = true;

#[derive(Debug, Clone, Copy)]
struct CeBuildProfile {
    gameplay_abc_sha256: &'static str,
    entity_qname: &'static str,
    game_type_qname: &'static str,
    camera_qname: &'static str,
    power_object_qname: &'static str,
    /// The PowerHandler class. Recipes are authored against the legacy name
    /// `_-F5q`, so this is substituted the same way `_-P17` already was.
    power_handler_qname: &'static str,
    /// Held item / weapon class. Recipes author it as the legacy `_-s2m`.
    /// GameSettings class. Recipes author it as the legacy `_-71N`.
    game_settings_qname: &'static str,
    held_item_qname: &'static str,
    input_controller_qname: &'static str,
    keyboard_qname: &'static str,
    entity_layout: &'static EntityLayout,
}

fn ce_build_profile(abc_sha256: &str) -> Option<CeBuildProfile> {
    let layout = entity_layout_for_abc_sha256(abc_sha256)?;
    if abc_sha256.eq_ignore_ascii_case(LEGACY_GAMEPLAY_ABC_SHA256) {
        Some(CeBuildProfile {
            gameplay_abc_sha256: LEGACY_GAMEPLAY_ABC_SHA256,
            entity_qname: "_-C1c",
            game_type_qname: "_-76G",
            camera_qname: "_-W1X",
            power_object_qname: "_-P17",
            power_handler_qname: "_-F5q",
            game_settings_qname: "_-71N",
            held_item_qname: "_-s2m",
            input_controller_qname: "_-c1J",
            keyboard_qname: "_-t3B",
            entity_layout: layout,
        })
    } else if abc_sha256.eq_ignore_ascii_case(SCRAMBLED_GAMEPLAY_ABC_SHA256) {
        Some(CeBuildProfile {
            gameplay_abc_sha256: SCRAMBLED_GAMEPLAY_ABC_SHA256,
            entity_qname: "_-T13",
            game_type_qname: "_-P1t",
            camera_qname: "_-H66",
            power_object_qname: "_-g4O",
            power_handler_qname: "_-F5q",
            game_settings_qname: "_-71N",
            held_item_qname: "_-s2m",
            input_controller_qname: "_-X2Z",
            keyboard_qname: "_-t3B",
            entity_layout: layout,
        })
    } else if abc_sha256.eq_ignore_ascii_case(BUILD_25942757_GAMEPLAY_ABC_SHA256) {
        Some(CeBuildProfile {
            gameplay_abc_sha256: BUILD_25942757_GAMEPLAY_ABC_SHA256,
            entity_qname: "Entity",
            game_type_qname: "_-h3U",
            camera_qname: "_-Ky",
            power_object_qname: "_-l4X",
            power_handler_qname: "_-F5N",
            game_settings_qname: "_-I3W",
            held_item_qname: "_-64Z",
            input_controller_qname: "_-i4Z",
            keyboard_qname: "_-h5a",
            entity_layout: layout,
        })
    } else if abc_sha256.eq_ignore_ascii_case(
        crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256,
    ) {
        Some(CeBuildProfile {
            gameplay_abc_sha256:
                crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256,
            entity_qname: "Entity",
            game_type_qname: "_-63d",
            camera_qname: "_-t4Q",
            power_object_qname: "_-O4h",
            power_handler_qname: "_-t2E",
            game_settings_qname: "_-r1M",
            held_item_qname: "_-U6E",
            // Entity +0x388 `_-02v` (0xA8); +0x380 is an unrelated 0x70 `_-I4k`.
            input_controller_qname: "_-02v",
            // InputController +0x70 `_-x3N` (0x78), backrefs typed `_-02v`/GameType.
            keyboard_qname: "_-x3N",
            entity_layout: layout,
        })
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct GenerateCeManifestArgs {
    pub snapshot: PathBuf,
    pub class_catalog: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}

fn class_pin(catalog: &Value, qname: &str, expected_size: u64) -> Result<Value, String> {
    let class = catalog
        .get("classes")
        .and_then(Value::as_array)
        .and_then(|classes| {
            classes.iter().find(|class| {
                class["qname"]["qualified"].as_str() == Some(qname)
                    && class.get("status").and_then(Value::as_str) == Some("validated")
                    && class.get("instance_size").and_then(Value::as_u64) == Some(expected_size)
            })
        })
        .ok_or_else(|| format!("validated class {qname} with expected size 0x{expected_size:X} missing from class catalog"))?;
    let size = class
        .get("instance_size")
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("class {qname} missing instance_size"))?;
    if size != expected_size {
        return Err(format!(
            "class {qname} instance_size mismatch: catalog=0x{size:X} expected=0x{expected_size:X}"
        ));
    }
    let traits = class
        .get("traits_address")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("class {qname} missing traits_address"))?;
    Ok(json!({
        "qname": qname,
        "instance_size": format!("0x{size:X}"),
        "epoch_traits_address": traits,
    }))
}

fn symbol(
    id: &str,
    group: &str,
    value_type: &str,
    root: &str,
    steps: &[(&str, &str)],
    validation: &[&str],
    proof: &str,
) -> Value {
    json!({
        "id": id,
        "group": group,
        "value_type": value_type,
        "access": "read_only",
        "root": root,
        "steps": steps.iter().map(|(op, value)| json!({"op": op, "value": value})).collect::<Vec<_>>(),
        "validation": validation,
        "live_proof": proof,
    })
}

fn set_symbol_step(symbol: &mut Value, index: usize, value: String) -> Result<(), String> {
    let id = symbol
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("<unknown>")
        .to_string();
    let steps = symbol
        .get_mut("steps")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| format!("symbol {id} missing steps array"))?;
    let step = steps
        .get_mut(index)
        .ok_or_else(|| format!("symbol {id} missing step {index}"))?;
    step["value"] = Value::String(value);
    Ok(())
}

fn apply_ce_build_profile_to_symbols(
    symbols: &mut [Value],
    profile: CeBuildProfile,
) -> Result<(), String> {
    let l = profile.entity_layout;
    for symbol in symbols.iter_mut() {
        let id = symbol
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let game = l.game_layout();
        if symbol.get("root").and_then(Value::as_str) == Some("GameType") {
            if let Some(steps) = symbol.get_mut("steps").and_then(Value::as_array_mut) {
                for step in steps {
                    if let Some(raw) = step["value"].as_str() {
                        let updated = if raw == "0x600" {
                            format!("0x{:X}", l.local_entity_offset)
                        } else if raw == "0x580" {
                            format!("0x{:X}", l.roster_offset)
                        } else if raw.starts_with("0x540:") {
                            raw.replacen("0x540:", &format!("0x{:X}:", game.settings), 1)
                        } else {
                            raw.to_string()
                        };
                        step["value"] = Value::String(updated);
                    }
                }
            }
        }
        match id.as_str() {
            "match.simulation_time_ms" => set_symbol_step(symbol, 0, format!("current clock: primary +0x{:X}, alternate +0x{:X}; state +0x{:X}, secondary +0x{:X}, mode +0x{:X}", game.primary_current_time, game.alt_current_time, game.state_flags, game.secondary_state_flags, game.clock_mode))?,
            "match.simulation_previous_time_ms" => set_symbol_step(symbol, 0, format!("previous clock: primary +0x{:X}, alternate +0x{:X}; same build-scoped branch selector", game.primary_previous_time, game.alt_previous_time))?,
            "match.remaining_seconds" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", game.remaining_match_seconds))?
            }
            "match.round_remaining_seconds" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", game.remaining_round_seconds))?
            }
            "local.item_id" => set_symbol_step(symbol, 3, format!("0x{:X}", l.item_id_offset()))?,
            "local.entity_id" => set_symbol_step(symbol, 0, format!("0x{:X}", l.entity_id))?,
            "local.team_id" => set_symbol_step(symbol, 0, format!("0x{:X}", l.team_id))?,
            "local.damage" => set_symbol_step(symbol, 0, format!("0x{:X}", l.damage))?,
            "local.world_x" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.position_store))?;
                set_symbol_step(symbol, 1, format!("Entity+0x{:X}", l.position_x_register))?;
            }
            "local.world_y" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.position_store))?;
                set_symbol_step(symbol, 1, format!("Entity+0x{:X}", l.position_y_register))?;
            }
            "local.velocity_x" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.position_store))?;
                set_symbol_step(symbol, 1, format!("Entity+0x{:X}", l.velocity_x_register))?;
            }
            "local.velocity_y" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.position_store))?;
                set_symbol_step(symbol, 1, format!("Entity+0x{:X}", l.velocity_y_register))?;
            }
            "local.facing_left" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.facing_left_encoded))?
            }
            "local.airborne" => set_symbol_step(symbol, 0, format!("0x{:X}", l.airborne_encoded))?,
            "local.air_jumps_used" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.air_jumps_encoded))?;
                set_symbol_step(symbol, 1, format!("0x{:X}", l.air_jump_xor_key))?;
            }
            "local.dodge_active" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.dodge_active_encoded))?
            }
            "local.dodge_direction_mask" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.dodge_direction_mask))?
            }
            "local.dodge_type_id" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.dodge_type_id))?
            }
            "local.dashing" => set_symbol_step(symbol, 0, format!("0x{:X}", l.dashing))?,
            "local.post_dash" => set_symbol_step(symbol, 0, format!("0x{:X}", l.post_dash))?,
            "local.dash_jumping" => set_symbol_step(symbol, 0, format!("0x{:X}", l.dash_jumping))?,
            "local.dash_running" => set_symbol_step(symbol, 0, format!("0x{:X}", l.dash_running))?,
            "local.dash_id" => set_symbol_step(symbol, 0, format!("0x{:X}", l.dash_id))?,
            "local.dodge_locked" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.dodge_locked_encoded))?
            }
            "local.wall_sliding" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.wall_slide_state))?
            }
            "local.fast_falling" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.fast_falling_encoded))?
            }
            "local.stun_start_ms" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.stun_start_ms))?
            }
            "local.stun_duration_ms" => {
                set_symbol_step(symbol, 0, format!("0x{:X}", l.stun_duration_ms))?
            }
            "local.entity_state_id" => set_symbol_step(symbol, 0, format!("0x{:X}", l.state_id))?,
            "local.stunned" => set_symbol_step(symbol, 0, format!("0x{:X}", l.stunned_encoded))?,
            "local.deaths" => {
                set_symbol_step(symbol, 0, format!("0x{:X}:GameStats", l.game_stats))?
            }
            id if id.starts_with("local.input_") => {
                set_symbol_step(
                    symbol,
                    0,
                    format!(
                        "0x{:X}:{}",
                        l.input_controller, profile.input_controller_qname
                    ),
                )?;
            }
            _ => {}
        }

        if let Some(steps) = symbol.get_mut("steps").and_then(Value::as_array_mut) {
            for step in steps {
                if let Some(value) = step.get_mut("value") {
                    if let Some(raw) = value.as_str() {
                        let updated = raw
                            .replace("_-C1c", profile.entity_qname)
                            .replace("_-76G", profile.game_type_qname)
                            .replace("_-W1X", profile.camera_qname)
                            .replace("_-P17", profile.power_object_qname)
                            .replace("_-F5q", profile.power_handler_qname)
                            .replace("_-c1J", profile.input_controller_qname)
                            .replace("_-s2m", profile.held_item_qname)
                            .replace("_-71N", profile.game_settings_qname)
                            .replace("_-t3B", profile.keyboard_qname);
                        *value = Value::String(updated);
                    }
                }
            }
        }
        for field in ["validation", "live_proof"] {
            if let Some(value) = symbol.get_mut(field) {
                rewrite_profile_text(value, profile);
            }
        }
    }
    Ok(())
}

fn rewrite_profile_text(value: &mut Value, profile: CeBuildProfile) {
    match value {
        Value::String(text) => {
            *text = text
                .replace("_-C1c", profile.entity_qname)
                .replace("_-76G", profile.game_type_qname)
                .replace("_-W1X", profile.camera_qname)
                .replace("_-P17", profile.power_object_qname)
                .replace("_-F5q", profile.power_handler_qname)
                .replace("_-c1J", profile.input_controller_qname)
                .replace("_-s2m", profile.held_item_qname)
                .replace("_-71N", profile.game_settings_qname)
                .replace("_-t3B", profile.keyboard_qname);
        }
        Value::Array(values) => {
            for value in values {
                rewrite_profile_text(value, profile);
            }
        }
        Value::Object(values) => {
            for value in values.values_mut() {
                rewrite_profile_text(value, profile);
            }
        }
        _ => {}
    }
}

/// Address-free recipe projection only. This never creates live acceptance.
pub fn static_offset_template(mut template: Value, hash: &str) -> Result<Value, String> {
    let profile =
        ce_build_profile(hash).ok_or_else(|| format!("no exact offset profile for {hash}"))?;
    // Templates are authored against the legacy recipe vocabulary. A scrambled
    // template would require reversing its class substitutions first.
    if template["gameplay_abc_sha256"].as_str() != Some(LEGACY_GAMEPLAY_ABC_SHA256) {
        return Err("static offset projection requires a legacy recipe template".into());
    }
    rewrite_profile_text(&mut template, profile);
    template["gameplay_abc_sha256"] = json!(profile.gameplay_abc_sha256);
    template["entity_layout_profile"] = json!(profile.entity_layout.profile_name);
    template["root_recovery"]["roster_offset"] =
        json!(format!("0x{:X}", profile.entity_layout.roster_offset));
    template["root_recovery"]["local_entity_offset"] =
        json!(format!("0x{:X}", profile.entity_layout.local_entity_offset));
    let symbols = template["symbols"]
        .as_array_mut()
        .ok_or("template missing symbols")?;
    apply_ce_build_profile_to_symbols(symbols, profile)?;
    for symbol in symbols {
        symbol["live_proof"] = json!("static_exact_build_profile_pending_live_validation");
        symbol["validation"] = json!([
            "Exact-build profile projection; run ce-rebind to validate the current process."
        ]);
    }
    if let Some(object) = template.as_object_mut() {
        object.remove("epoch_evidence");
        object.remove("sources");
    }
    Ok(template)
}

fn run_contains_validated_active_power(snapshot: &Value) -> bool {
    snapshot
        .get("samples")
        .and_then(Value::as_array)
        .map(|samples| {
            samples.iter().any(|sample| {
                sample
                    .pointer("/snapshot/local_controlled_combat/active_power/status")
                    .and_then(Value::as_str)
                    == Some("validated_current_build_active_power")
            })
        })
        .unwrap_or(false)
}

pub fn generate(args: &GenerateCeManifestArgs) -> Result<(), Box<dyn std::error::Error>> {
    let snapshot: Value = serde_json::from_str(&fs::read_to_string(&args.snapshot)?)?;
    let catalog: Value = serde_json::from_str(&fs::read_to_string(&args.class_catalog)?)?;

    let air_sha = snapshot
        .get("air_sha256")
        .and_then(Value::as_str)
        .ok_or("snapshot missing air_sha256")?;
    if !air_sha.eq_ignore_ascii_case(CURRENT_AIR_SHA256) {
        return Err(format!(
            "CE manifest generation is pinned to AIR {CURRENT_AIR_SHA256}; snapshot has {air_sha}"
        )
        .into());
    }
    if catalog
        .get("gated")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        return Err("class catalog is gated; refusing CE manifest generation".into());
    }

    let gameplay_abc_sha = snapshot
        .get("gameplay_abc_sha256")
        .and_then(Value::as_str)
        .ok_or("snapshot missing gameplay_abc_sha256")?;
    let profile = ce_build_profile(gameplay_abc_sha).ok_or_else(|| {
        format!("CE manifest generation has no exact gameplay-ABC profile for {gameplay_abc_sha}")
    })?;

    let final_snapshot = snapshot
        .pointer("/final_sample/snapshot")
        .ok_or("snapshot missing final_sample.snapshot")?;
    let phase3e = final_snapshot
        .get("phase3e_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase3f = final_snapshot
        .get("phase3f_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4a = final_snapshot
        .get("phase4a_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4o = final_snapshot
        .get("phase4o_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4e = final_snapshot
        .get("phase4e_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4f = final_snapshot
        .get("phase4f_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4i = final_snapshot
        .get("phase4i_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4j = final_snapshot
        .get("phase4j_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4p = final_snapshot
        .get("phase4p_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    let phase4p_validated = phase4p == "validated_current_build_input_state_snapshot";
    if phase3e != "validated_current_build_gameplay_snapshot"
        || phase3f != "validated_current_build_screen_projection"
        || phase4a != "validated_current_build_combat_snapshot"
        || phase4o != "validated_current_build_hit_parameters_snapshot"
        || phase4e != "validated_current_build_movement_state_snapshot"
        || phase4f != "validated_current_build_entity_status_snapshot"
        || phase4i != "validated_current_build_action_state_snapshot"
        || phase4j != "validated_current_build_recovery_snapshot"
    {
        return Err(format!(
            "snapshot is not fully validated for CE manifest generation: phase3e={phase3e} phase3f={phase3f} phase4a={phase4a} phase4o={phase4o} phase4e={phase4e} phase4f={phase4f} phase4i={phase4i} phase4j={phase4j}"
        )
        .into());
    }

    let type_specs = [
        (profile.entity_qname, 0x638u64),
        (
            profile.game_type_qname,
            profile.entity_layout.game_layout().instance_size,
        ),
        (profile.camera_qname, 0xD8u64),
        (profile.power_handler_qname, 0x150u64),
        (profile.power_object_qname, 0x178u64),
        ("PowerType", 0x5B8u64),
        (profile.held_item_qname, 0x68u64),
        ("ItemType", 0x280u64),
        (
            "GameStats",
            if profile.gameplay_abc_sha256
                == crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256
            {
                0x120u64
            } else {
                0x130u64
            },
        ),
        (profile.game_settings_qname, 0x68u64),
        ("ScoringType", 0x178u64),
    ];
    let mut semantic_types = Vec::new();
    let mut epoch_type_evidence = Vec::new();
    for (qname, size) in type_specs {
        let pin = class_pin(&catalog, qname, size)?;
        semantic_types.push(json!({
            "qname": qname,
            "instance_size": format!("0x{size:X}"),
            "resolve_by": "validated_runtime_qname",
        }));
        epoch_type_evidence.push(pin);
    }
    if phase4p_validated {
        for (qname, size) in [
            (profile.input_controller_qname, 0xA8u64),
            (profile.keyboard_qname, 0x78u64),
        ] {
            let pin = class_pin(&catalog, qname, size)?;
            semantic_types.push(json!({
                "qname": qname,
                "instance_size": format!("0x{size:X}"),
                "resolve_by": "validated_runtime_qname",
            }));
            epoch_type_evidence.push(pin);
        }
    }

    let local = final_snapshot
        .get("local_controlled_combat")
        .cloned()
        .unwrap_or(Value::Null);
    let local_entity = final_snapshot
        .get("local_controlled_entity")
        .cloned()
        .unwrap_or(Value::Null);
    let local_gameplay = final_snapshot
        .get("local_controlled_roster_index")
        .and_then(Value::as_u64)
        .and_then(|index| final_snapshot.get("entities")?.get(index as usize))
        .cloned()
        .unwrap_or(Value::Null);
    let local_projection = final_snapshot
        .get("local_controlled_projection")
        .cloned()
        .unwrap_or(Value::Null);
    let local_state = final_snapshot
        .get("local_controlled_state")
        .cloned()
        .unwrap_or(Value::Null);
    let local_status = final_snapshot
        .get("local_controlled_status")
        .cloned()
        .unwrap_or(Value::Null);
    let match_life_settings = final_snapshot
        .get("match_life_settings")
        .cloned()
        .unwrap_or(Value::Null);
    // The compile-time proof only covers the two historical builds it was captured
    // on; every newer build must carry its own validated active-power evidence.
    let historical_build = profile.gameplay_abc_sha256 == LEGACY_GAMEPLAY_ABC_SHA256
        || profile.gameplay_abc_sha256 == SCRAMBLED_GAMEPLAY_ABC_SHA256;
    let power_live_proven = (historical_build && CURRENT_BUILD_POWER_ID_LIVE_NONNULL_PROVEN)
        || local
            .pointer("/active_power/status")
            .and_then(Value::as_str)
            == Some("validated_current_build_active_power")
        || run_contains_validated_active_power(&snapshot);

    let mut symbols = vec![
        symbol(
            "local.entity_ptr",
            "Local Player",
            "pointer",
            "GameType",
            &[("field", "0x600")],
            &[
                "exact Entity ScriptObject identity",
                "member of validated GameType+0x580 roster",
            ],
            "confirmed_live",
        ),
        symbol(
            "local.entity_id",
            "Local Player",
            "u32",
            "LocalEntity",
            &[("field", "0x264")],
            &["Entity QName _-C1c", "current field _-z25"],
            "confirmed_live",
        ),
        symbol(
            "local.team_id",
            "Local Player",
            "u32",
            "LocalEntity",
            &[("field", "0x1C4")],
            &["Entity QName _-C1c", "current field _-G1h"],
            "confirmed_live",
        ),
        symbol(
            "local.damage",
            "Local Player",
            "f64",
            "LocalEntity",
            &[("field", "0x5D8")],
            &[
                "finite",
                "0 <= value <= 10000",
                "current field _-U4c:Number",
            ],
            "confirmed_live",
        ),
        symbol(
            "local.world_x",
            "Local Player",
            "f64_derived",
            "LocalEntity",
            &[
                ("field", "0x3E0"),
                ("position_register", "Entity+0x208"),
                ("vector_field", "0x20"),
            ],
            &[
                "position store exact ScriptObject",
                "Vector.<Number> length 32",
                "smash cookie valid",
                "finite",
            ],
            "confirmed_live",
        ),
        symbol(
            "local.world_y",
            "Local Player",
            "f64_derived",
            "LocalEntity",
            &[
                ("field", "0x3E0"),
                ("position_register", "Entity+0x80"),
                ("vector_field", "0x20"),
            ],
            &[
                "position store exact ScriptObject",
                "Vector.<Number> length 32",
                "smash cookie valid",
                "finite",
            ],
            "confirmed_live",
        ),
        symbol(
            "local.item_id",
            "Combat",
            "u32",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed", "0xD0:_-s2m"),
                ("field_typed", "0x48:ItemType"),
                ("field", "0xD8"),
            ],
            &[
                "exact _-F5q Traits",
                "exact _-s2m Traits",
                "exact ItemType Traits",
                "1 <= ItemID <= 4095",
            ],
            "confirmed_live",
        ),
        symbol(
            "local.item_name",
            "Combat",
            "string_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xD0:_-s2m"),
                ("field_typed", "0x48:ItemType"),
                ("field", "0x168"),
                ("formula", "read_tamarin_string"),
            ],
            &[
                "exact ItemType Traits",
                "Tamarin dynamic/static/dependent String ABI",
                "length <= 512",
                "dependent range bounded by master String",
            ],
            if CURRENT_BUILD_ITEM_NAME_LIVE_PROVEN {
                "confirmed_live_name_for_pinned_build"
            } else {
                "current_build_string_semantics_confirmed; live_name_pending"
            },
        ),
        symbol(
            "local.is_weapon",
            "Combat",
            "bool32",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed", "0xD0:_-s2m"),
                ("field_typed", "0x48:ItemType"),
                ("field", "0x24"),
            ],
            &["exact ItemType Traits", "value in {0,1}"],
            "confirmed_live",
        ),
        symbol(
            "local.power_id",
            "Combat",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x2C"),
            ],
            &[
                "null means idle",
                "exact _-P17 Traits when non-null",
                "exact PowerType Traits",
                "PowerID != 0",
            ],
            if power_live_proven {
                "confirmed_live_nonnull"
            } else {
                "current_build_semantic_chain_confirmed; live_nonnull_pending"
            },
        ),
        symbol(
            "local.power_name",
            "Combat",
            "string_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x340"),
                ("formula", "read_tamarin_string"),
            ],
            &[
                "null means idle",
                "exact PowerType Traits when non-null",
                "Tamarin dynamic/static/dependent String ABI",
                "length <= 512",
            ],
            if CURRENT_BUILD_POWER_NAME_LIVE_PROVEN {
                "confirmed_live_name_for_pinned_build"
            } else {
                "current_build_string_semantics_confirmed; live_name_pending"
            },
        ),
        symbol(
            "local.velocity_x",
            "Movement",
            "f64_derived",
            "LocalEntity",
            &[
                ("field", "0x3E0"),
                ("position_register", "Entity+0x58"),
                ("vector_field", "0x20"),
            ],
            &[
                "Phase 4E exact _-A5D register",
                "Vector.<Number> length 32",
                "smash cookie valid",
                "finite",
            ],
            "confirmed_live_transition_for_pinned_build",
        ),
        symbol(
            "local.velocity_y",
            "Movement",
            "f64_derived",
            "LocalEntity",
            &[
                ("field", "0x3E0"),
                ("position_register", "Entity+0x6C"),
                ("vector_field", "0x20"),
            ],
            &[
                "Phase 4E exact _-K1l register",
                "Vector.<Number> length 32",
                "smash cookie valid",
                "finite",
            ],
            "confirmed_live_transition_for_pinned_build",
        ),
        symbol(
            "local.facing_left",
            "Movement",
            "bool32",
            "LocalEntity",
            &[("field", "0x30"), ("formula", "decode_h3w_bool")],
            &["current _-f5j", "selector < 24", "_-V3F/_-j13 behavior"],
            "confirmed_live_bidirectional_facing_transition_for_pinned_build",
        ),
        symbol(
            "local.airborne",
            "Movement",
            "bool32",
            "LocalEntity",
            &[("field", "0x248"), ("formula", "decode_h3w_bool")],
            &[
                "current _-M1",
                "selector < 24",
                "_-X1n(N2F==null) provenance",
            ],
            "confirmed_live_transition_for_pinned_build",
        ),
        symbol(
            "local.grounded",
            "Movement",
            "bool32",
            "LocalEntity",
            &[("formula", "not(local.airborne)")],
            &["derived only from validated Phase 4E airborne state"],
            "confirmed_live_transition_for_pinned_build",
        ),
        symbol(
            "local.air_jumps_used",
            "Movement",
            "u32",
            "LocalEntity",
            &[
                ("field", "0x2A8"),
                ("field", "0x8C"),
                ("formula", "xor_u32"),
            ],
            &[
                "current _-p5P XOR _-c1",
                "0 <= value <= 2",
                "jump.Air increments counter",
            ],
            "confirmed_live_air_jump_0_1_2_transition_for_pinned_build",
        ),
        symbol(
            "local.dodge_active",
            "Movement",
            "bool32",
            "LocalEntity",
            &[("field", "0x184"), ("formula", "decode_h3w_bool")],
            &[
                "current _-J2N",
                "_-a48(true) on dodge start",
                "_-a48(false) on cleanup",
            ],
            "confirmed_live_idle_active_dodge_transition_for_pinned_build",
        ),
        symbol(
            "local.dodge_direction_mask",
            "Movement",
            "u32_optional",
            "LocalEntity",
            &[
                ("field", "0x27C"),
                ("formula", "publish_if(local.dodge_active)"),
            ],
            &[
                "current _-n2v",
                "valid direction mask",
                "null when dodge inactive",
            ],
            "confirmed_live_active_dodge_values_and_idle_null_suppression_for_pinned_build",
        ),
        symbol(
            "local.dodge_type_id",
            "Movement",
            "u32_optional",
            "LocalEntity",
            &[
                ("field", "0x270"),
                ("formula", "publish_if(local.dodge_active)"),
            ],
            &[
                "current _-d4O",
                "assigned selected dodge type _-Y59._-d3J",
                "null when dodge inactive",
            ],
            "confirmed_live_active_dodge_values_and_idle_null_suppression_for_pinned_build",
        ),
        symbol(
            "local.dashing",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x104")],
            &["current telemetry Target.Dashing <- Entity._-a1o", "direct AS Boolean slot in {0,1}"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.post_dash",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0xB0")],
            &["current telemetry Target.PostDash <- Entity._-12k", "direct AS Boolean slot in {0,1}"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.dash_jumping",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x10C")],
            &["current telemetry Target.DashJumping <- Entity._-R5b", "direct AS Boolean slot in {0,1}"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.dash_running",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x108")],
            &["current telemetry Target.DashRunning <- Entity._-H4c", "direct AS Boolean slot in {0,1}"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.dash_id",
            "Action",
            "u32",
            "LocalEntity",
            &[("field", "0x2A0")],
            &["current telemetry Target.DashID <- Entity._-S4n"],
            "confirmed_live_dash_id_transition_for_pinned_build",
        ),
        symbol(
            "local.dodge_locked",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x50"), ("formula", "decode_h3w_bool")],
            &["current telemetry Target.IsDodgeLocked <- Entity._-EX()", "current _-XO packed Boolean"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.wall_sliding",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x16C"), ("formula", "value != 0")],
            &["current telemetry Target.WallSliding <- Entity._-V5q != 0"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.fast_falling",
            "Action",
            "bool32",
            "LocalEntity",
            &[("field", "0x3C"), ("formula", "decode_h3w_bool")],
            &["current telemetry Target.FastFalling <- Entity._-R2T()", "current _-633 packed Boolean"],
            "confirmed_live_action_transition_for_pinned_build",
        ),
        symbol(
            "local.active_power_cast_index",
            "Action",
            "u32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field", "0xB4")],
            &["null means no active Power", "current telemetry ActivePowerCastIdx <- _-P17._-ME"],
            "confirmed_live_active_power_transition_for_pinned_build",
        ),
        symbol(
            "local.active_power_gcd",
            "Action",
            "bool_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field", "0x8C"), ("formula", "(flags & 2) != 0")],
            &["null means no active Power", "current telemetry ActivePowerGCd <- (_-P17._-m3H & 2) != 0"],
            "confirmed_live_active_power_transition_for_pinned_build",
        ),
        symbol(
            "local.active_source_power_id",
            "Recovery",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("formula", "_-F5q._-h53(PowerType).PowerID"),
            ],
            &[
                "null means no active Power",
                "current _-h53 source-Power semantics",
                "_-jr/+0x40 chooses handler _-O5T/+0x88 override when nonzero; otherwise typed _-n5X/+0x420 PowerType",
            ],
            "confirmed_live_active_source_power_id_for_pinned_build",
        ),
        symbol(
            "local.active_power_damages",
            "Recovery",
            "bool_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("formula", "current _-P17._-zJ() damage-capable predicate"),
            ],
            &[
                "null means no active Power",
                "checks PowerType +0x5A8/+0x5A0, cast-indexed Vector.<Number> +0x500, then +0x5B0 fallback",
                "Vector.<Number> native identity and smash cookie validated",
            ],
            "confirmed_live_true_and_false_active_power_damages_for_pinned_build",
        ),
        symbol(
            "local.active_power_base_damage",
            "Hit",
            "f64_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x500"),
                ("formula", "Vector.<Number>[ActivePowerCastIdx] with native identity and smash cookie"),
            ],
            &["null means no active Power", "current PowerType._-M5V cast value", "Phase 4O current-cast hit parameters validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_variable_impulse",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x338"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]"),
            ],
            &["current PowerType._-01P", "Vector.<int> native identity and smash cookie validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_fixed_impulse",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4E0"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]"),
            ],
            &["current PowerType._-A6Z", "Vector.<int> native identity and smash cookie validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_impulse_offset_x",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4D8"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]"),
            ],
            &["current PowerType._-f5X", "Phase 4O current-cast vector validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_impulse_offset_y",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4D0"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]"),
            ],
            &["current PowerType._-n1G", "Phase 4O current-cast vector validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_fixed_stun_frames",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("formula", "PowerType._-7g[cast] when present else PowerType._-DE/+0x298"),
            ],
            &["fixed stun must be non-negative", "milliseconds = frames * 16"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_minimum_impulse",
            "Hit",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x25C"),
            ],
            &["current PowerType._-q3 / MinimumImpulse", "null means no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_on_hit_cooldown_frames",
            "Hit",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x250"),
            ],
            &["current PowerType._-R65 / OnHitCooldownTime", "milliseconds = frames * 16"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_allow_hit_on_zero_damage",
            "Hit",
            "bool_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x204"),
            ],
            &["current PowerType._-H2h / AllowHitOnZeroDamage", "direct Boolean slot in {0,1}"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_can_damage_everyone",
            "Hit",
            "bool_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x32C"),
            ],
            &["current PowerType._-rk / CanDamageEveryone", "direct Boolean slot in {0,1}"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_fire_impulse_x",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4F8"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]; INT_MAX means unset"),
            ],
            &["current PowerType._-l3l / FireImpulseX", "null means absent vector, unset sentinel, or no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_fire_impulse_y",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4F0"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]; INT_MAX means unset"),
            ],
            &["current PowerType._-Y4R / FireImpulseY", "null means absent vector, unset sentinel, or no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_fire_impulse_max_x",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4E8"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]; INT_MAX means unset"),
            ],
            &["current PowerType._-V4G / FireImpulseMaxX", "unset sentinel must agree with FireImpulseX source semantics"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_impulse_offset_max_x",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x4C8"),
                ("formula", "Vector.<int>[ActivePowerCastIdx]; INT_MAX means unset"),
            ],
            &["current PowerType._-r5z", "Phase 4O current-cast vector validated"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_min_time_between_hits",
            "Hit",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x260"),
            ],
            &["current PowerType._-02e / MinTimeBetweenHits", "null means no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_cast_impulse_x",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x2EC"),
                ("formula", "INT_MAX means unset"),
            ],
            &["current PowerType._-E6F / CastImpulseX", "null means unset or no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_cast_impulse_y",
            "Hit",
            "i32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x2E8"),
                ("formula", "INT_MAX means unset"),
            ],
            &["current PowerType._-e34 / CastImpulseY", "null means unset or no active Power"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_post_hit_damage_multiplier",
            "Hit",
            "f64_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x538"),
                ("formula", "AS3 NaN means XML field not authored"),
            ],
            &["current PowerType._-H1u / PostHitDamageMultiplier", "NaN is preserved as null/unset; infinity is invalid"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_post_hit_impulse_multiplier",
            "Hit",
            "f64_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "0x530"),
                ("formula", "AS3 NaN means XML field not authored"),
            ],
            &["current PowerType._-WJ / PostHitImpulseMultiplier", "NaN is preserved as null/unset; infinity is invalid"],
            "confirmed_live_phase4o_current_cast_hit_parameters_for_pinned_build",
        ),
        symbol(
            "local.active_power_cast_fire_complete",
            "Collision",
            "bool_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field", "0x50"),
            ],
            &[
                "null means no active Power",
                "current _-P17._-J4P per-current-cast fire-complete gate; not a generic hitbox-active boolean",
            ],
            "confirmed_live_false_and_true_cast_fire_gate_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_geometry_first_slot",
            "Collision",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("formula", "PowerType._-M65(cast): p57 null ? cast : uint(p57[cast]) & 0xFFFF"),
            ],
            &["p57 ArrayObject dense Atom storage and kIntptrType tag are structurally validated"],
            "confirmed_live_remapped_collision_geometry_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_geometry_count",
            "Collision",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("formula", "PowerType._-p9(cast): p57 null ? 1 : uint(p57[cast]) >>> 16"),
            ],
            &["supports simultaneous/reused AoE geometry slots"],
            "confirmed_live_remapped_collision_geometry_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_geometry",
            "Collision",
            "string_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("vector_field", "AoERadiusX _-U6a/+0x358"),
                ("vector_field", "AoERadiusY _-H12/+0x350"),
                ("vector_field", "CenterOffsetX _-c2Y/+0x518"),
                ("vector_field", "CenterOffsetY _-d4b/+0x510"),
            ],
            &[
                "Vector.<int> current native vptr + length + backing + smash cookie validated",
                "each entry is local collision geometry: slot, center offset X/Y, radius X/Y",
            ],
            "confirmed_live_remapped_collision_geometry_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_target_method",
            "Collision",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed", "0xE8:PowerType"),
                ("field", "PowerType._-A3W/+0x20"),
            ],
            &[
                "current-build TargetMethod selector used by _-P17._-L28 collision placement",
                "entity-origin family 1/6/8/9/10/14; M5t family 3/5/13",
            ],
            "confirmed_live_entity_origin_and_ranged_aoe_target_method_for_pinned_build",
        ),
        symbol(
            "local.active_power_attack_facing_left",
            "Collision",
            "bool_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field", "_-b27/+0x28"),
            ],
            &[
                "attack-start facing latch captured from Entity.Y50(); distinct from later live-facing state",
                "used to mirror collision center-offset X",
            ],
            "confirmed_live_right_and_left_attack_facing_latch_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_origin_x",
            "Collision",
            "f64_derived",
            "LocalEntity",
            &[
                ("formula", "A3W entity family: Entity._-K2V register via _-N3m; A3W 3/5/13: _-P17._-M5t.x"),
            ],
            &[
                "Number-register Vector.<Number> identity/length/backing/smash-cookie validated",
                "M5t Point native identity AIR+0xEDF4D8 validated",
            ],
            "confirmed_live_entity_origin_path_ranged_aoe_and_collider_m5t_origin_for_pinned_build",
        ),
        symbol(
            "local.active_power_collision_origin_y",
            "Collision",
            "f64_derived",
            "LocalEntity",
            &[
                ("formula", "A3W entity family: Entity._-03N register via _-N3m; A3W 3/5/13: _-P17._-M5t.y"),
            ],
            &[
                "Number-register Vector.<Number> identity/length/backing/smash-cookie validated",
                "M5t Point native identity AIR+0xEDF4D8 validated",
            ],
            "confirmed_live_entity_origin_path_ranged_aoe_and_collider_m5t_origin_for_pinned_build",
        ),
        symbol(
            "local.active_power_world_collision_geometry",
            "Collision",
            "string_optional",
            "LocalEntity",
            &[
                ("formula", "_-P17._-L28 world-placement branch table over local remapped collision geometry"),
                ("formula", "A3W 1/6/8/9/10/14: Entity collision origin + b27-mirrored local center"),
                ("formula", "A3W 3: M5t; A3W 5: M5t + mirrored local center; A3W 13: M5t + current center - first center"),
            ],
            &[
                "entity-origin right/left placement plus A3W=3 Path, A3W=5 RangedAoE and A3W=13 Collider are live-proven",
                "Path/RangedAoE/Collider M5t placement matches current _-P17._-L28 source semantics and dedicated frozen-frame live acceptance",
                "unsupported/malformed anchors remain optional and do not invalidate core gameplay state",
            ],
            "confirmed_live_entity_origin_path_ranged_aoe_and_collider_world_collision_geometry_for_pinned_build",
        ),
        symbol(
            "local.active_power_initial_cast_origin_x",
            "Power Propagation",
            "f64_derived",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed_optional", "0xD8:flash.geom::Point"),
                ("field", "Point.x/+0x20"),
            ],
            &[
                "_-P17._-23R initial/source cast origin",
                "Point native identity AIR+0xEDF4D8 validated before reading x",
            ],
            "confirmed_live_phase4n_primary_and_background_source_target_propagation_for_pinned_build",
        ),
        symbol(
            "local.active_power_initial_cast_origin_y",
            "Power Propagation",
            "f64_derived",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("field_typed_optional", "0xD8:flash.geom::Point"),
                ("field", "Point.y/+0x28"),
            ],
            &[
                "_-P17._-23R initial/source cast origin",
                "Point native identity AIR+0xEDF4D8 validated before reading y",
            ],
            "confirmed_live_phase4n_primary_and_background_source_target_propagation_for_pinned_build",
        ),
        symbol(
            "local.active_power_use_collision_as_target_pos",
            "Power Propagation",
            "bool_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-22H/+0x68")],
            &["UseCollisionAsTargetPos; current _-P17 collision-result paths update M5t when enabled"],
            "confirmed_live_phase4n_thea_wallcheck_use_collision_as_target_pos_4of4",
        ),
        symbol(
            "local.active_power_combo_use_target_as_source",
            "Power Propagation",
            "bool_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-z4o/+0x1AC")],
            &["ComboUseTargetAsSource; child _-23R receives the prior target position"],
            "confirmed_live_phase4n_qinghua_background_target_as_source_4of4",
        ),
        symbol(
            "local.active_power_combo_use_same_source_pos",
            "Power Propagation",
            "bool_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-w7/+0x1B4")],
            &["ComboUseSameSourcePos; child _-23R receives the prior source position"],
            "confirmed_live_phase4n_orb_air_side_miss_same_source_4of4",
        ),
        symbol(
            "local.active_power_combo_use_same_target_pos_mode",
            "Power Propagation",
            "u32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-w37/+0x2B4")],
            &["ComboUseSameTargetPos modes: mode1 live-proven; modes3/4 current-build source+catalog proven; mode2 implemented in source but unused by all authenticated current-build PowerTypes"],
            "confirmed_live_mode1_and_source_catalog_modes3_4_phase4n_same_target",
        ),
        symbol(
            "local.active_power_mirror_impulse_offset",
            "Power Propagation",
            "bool_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-yf/+0xC4")],
            &["MirrorImpulseOffset; current F5q source selects impulse-offset X orientation using target/source relation"],
            "confirmed_live_phase4n_mirror_impulse_true_4of4",
        ),
        symbol(
            "local.active_power_mirror_offset_center",
            "Power Propagation",
            "i32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-p1V/+0x254")],
            &["MirrorOffsetCenter signed X reference used by MirrorImpulseOffset side-selection logic"],
            "confirmed_live_phase4n_thea_mirror_offset_center_negative_500_4of4",
        ),
        symbol(
            "local.active_power_force_power_facing",
            "Power Propagation",
            "i32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field_typed", "0xE8:PowerType"), ("field", "_-Y3Q/+0x294")],
            &["ForcePowerFacing signed render scaleX override; current catalog uses only -1/+1 on four Seven wall-helper Powers"],
            "source_and_exhaustive_current_build_catalog_proven_phase4n_force_power_facing",
        ),
        symbol(
            "local.active_power_source_target_propagation",
            "Power Propagation",
            "string_optional",
            "LocalEntity",
            &[
                ("formula", "validated _-P17._-23R/+0xD8 and _-M5t/+0xC8 Point coordinates"),
                ("formula", "PowerType _-22H/+0x68, _-yf/+0xC4, _-z4o/+0x1AC, _-w7/+0x1B4, _-p1V/+0x254, _-Y3Q/+0x294, _-w37/+0x2B4"),
                ("formula", "_-F5q._-T4J/+0xE0 background P17 vector is authenticated before publishing non-default child propagation"),
            ],
            &[
                "primary and background PowerType/P17 identities are exact current-build Traits matches",
                "background PowerID 3238 live-proves ComboUseTargetAsSource=true and ComboUseSameTargetPos mode=1",
            ],
            "confirmed_live_common_and_source_catalog_rare_phase4n_current_build",
        ),
        symbol(
            "local.active_power_current_frame",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[
                ("field_typed", "0x4C8:_-F5q"),
                ("field_typed_optional", "0xE8:_-P17"),
                ("formula", "floor(match.simulation_time_ms / 16)"),
            ],
            &[
                "null means no active Power or preinitialization",
                "current _-P17 update loop quantizes simulation time to 16 ms frames",
            ],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_execution_start_frame",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field", "0x74")],
            &["current _-P17._-45o", "initialized from floor(simulation_time_ms / 16)"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_elapsed_frames",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("formula", "current_frame - execution_start_frame")],
            &["published only after active-Power timing initialization"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_next_cast_frame",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field", "0xA0")],
            &["current _-P17._-K2K", "cast transition is evaluated at current_frame >= threshold"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_frames_until_next_cast_threshold",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("formula", "max(0, next_cast_frame - current_frame)")],
            &["threshold may already be satisfied after the final cast; value then remains zero"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_execution_end_frame",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("field_typed", "0x4C8:_-F5q"), ("field_typed_optional", "0xE8:_-P17"), ("field", "0x7C")],
            &["current _-P17._-A1h", "includes cast-duration and recover-time terms"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "local.active_power_frames_until_execution_end",
            "Timing",
            "u32_optional",
            "LocalEntity",
            &[("formula", "max(0, execution_end_frame - current_frame)")],
            &["null when active-Power timing is not initialized or end threshold is zero"],
            "confirmed_live_frame_threshold_progression_for_pinned_build",
        ),
        symbol(
            "match.simulation_time_ms",
            "Recovery",
            "u32",
            "GameType",
            &[("formula", "exact GameType._-PU() current-clock branch")],
            &[
                "current clock is +0x168 _-j3f or +0x124 _-on according to _-g1R/+0x214, _-za/+0x210, _-F4i/+0x1A4",
                "20/20 live baseline advanced monotonically on _-j3f/_-V3 branch",
            ],
            "confirmed_live_primary_clock_progression_for_pinned_build",
        ),
        symbol(
            "match.simulation_previous_time_ms",
            "Recovery",
            "u32",
            "GameType",
            &[("formula", "exact GameType._-PU() previous-clock branch")],
            &[
                "previous clock is +0x174 _-V3 or +0x134 _-A1g using the same branch selector",
                "paired with validated current simulation clock",
            ],
            "confirmed_live_primary_clock_progression_for_pinned_build",
        ),
        symbol(
            "local.stun_start_ms",
            "Recovery",
            "u32_optional",
            "LocalEntity",
            &[("field", "0x1CC"), ("formula", "publish_if(local.stunned)")],
            &["current Entity._-06I", "null while not stunned"],
            "confirmed_live_idle_null_and_stun_transition_for_pinned_build",
        ),
        symbol(
            "local.stun_duration_ms",
            "Recovery",
            "u32_optional",
            "LocalEntity",
            &[("field", "0x1D0"), ("formula", "publish_if(local.stunned)")],
            &["current Entity._-K4i", "null while not stunned"],
            "confirmed_live_idle_null_and_stun_transition_for_pinned_build",
        ),
        symbol(
            "local.stun_remaining_ms",
            "Recovery",
            "u32",
            "LocalEntity",
            &[("formula", "stunned ? max(0, stun_start_ms + stun_duration_ms - simulation_time_ms) : 0")],
            &[
                "uses exact current simulation clock branch",
                "20/20 live not-stunned baseline published 0 ms",
            ],
            "confirmed_live_zero_and_positive_stun_remaining_for_pinned_build",
        ),
        symbol(
            "local.move_locked",
            "Recovery",
            "bool32",
            "LocalEntity",
            &[("formula", "exact current Entity._-Y1S(simulation_time_ms)")],
            &[
                "reproduces state/U1z/dodge/stun/D4f/r3S/S61/dashing/post-dash branches",
                "active-Power _-7u slide-charge exception authenticated through typed combat chain",
                "20/20 live idle baseline false",
            ],
            "confirmed_live_true_and_false_move_lock_for_pinned_build",
        ),
        symbol(
            "local.entity_state_id",
            "Status",
            "u32",
            "LocalEntity",
            &[("field", "0x260")],
            &[
                "current Entity._-y25",
                "0 <= state ID <= 9",
                "current ABC explicitly diagnoses _-y25 as entity state",
            ],
            "confirmed_live_transition_for_pinned_build",
        ),
        symbol(
            "local.stunned",
            "Status",
            "bool32",
            "LocalEntity",
            &[("field", "0x154"), ("formula", "decode_h3w_bool")],
            &[
                "current Entity._-75s",
                "selector < 24",
                "Entity._-II() exported as Stunned/TargetStunned",
            ],
            "confirmed_live_true_and_false_stunned_for_pinned_build",
        ),
        symbol(
            "local.deaths",
            "Status",
            "u32",
            "LocalEntity",
            &[
                ("field_typed", "0x448:GameStats"),
                ("field", "0x8C"),
            ],
            &[
                "exact GameStats Traits",
                "current GameStats._-U1G",
                "incremented on death and serialized as Deaths",
            ],
            "confirmed_live",
        ),
        symbol(
            "match.configured_starting_lives",
            "Match",
            "u32",
            "GameType",
            &[
                ("field_typed", "0x540:_-71N"),
                ("field", "0x28"),
            ],
            &[
                "exact _-71N Traits",
                "current _-71N._-H50 StartingLives",
            ],
            "current_build_semantics_and_live_zero_training_value_confirmed; live_nonzero_stock_value_pending",
        ),
        symbol(
            "local.lives_remaining",
            "Status",
            "u32_optional",
            "LocalEntity",
            &[(
                "formula",
                "starting_lives-deaths if starting_lives>0 and deaths<=starting_lives; otherwise null",
            )],
            &[
                "game computes livesRemaining as StartingLives - Deaths",
                "training/non-stock zero StartingLives publishes null",
                "no unsigned underflow permitted",
            ],
            "current_build_semantics_and_live_training_null_confirmed; live_nonzero_stock_value_pending",
        ),
        symbol(
            "match.scoring_id",
            "Match",
            "u32",
            "GameType",
            &[
                ("field_typed", "0x540:_-71N"),
                ("field_typed", "0x58:ScoringType"),
                ("field", "0x8C"),
            ],
            &["exact _-71N Traits", "exact ScoringType Traits", "ScoringID < 128"],
            "confirmed_live",
        ),
        symbol(
            "match.scoring_name",
            "Match",
            "string_optional",
            "GameType",
            &[
                ("field_typed", "0x540:_-71N"),
                ("field_typed", "0x58:ScoringType"),
                ("field", "0xD8"),
                ("formula", "read_tamarin_string"),
            ],
            &[
                "exact ScoringType Traits",
                "Tamarin dynamic/static/dependent String ABI",
                "length <= 512",
                "dependent range bounded by master String",
            ],
            if CURRENT_BUILD_SCORING_NAME_LIVE_PROVEN {
                "confirmed_live_name_for_pinned_build"
            } else {
                "current_build_string_semantics_confirmed; live_name_pending"
            },
        ),
        symbol(
            "match.score_to_win",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x2C")],
            &["current _-71N._-B5h", "toString labels field ScoreToWin"],
            "current_build_semantics_and_live_training_zero_confirmed",
        ),
        symbol(
            "match.duration_seconds",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x4C")],
            &["current _-71N.mDuration", "configured match duration in seconds"],
            "current_build_semantics_and_live_training_zero_confirmed; live_nonzero_timed_match_pending",
        ),
        symbol(
            "match.remaining_seconds",
            "Match",
            "u32",
            "GameType",
            &[("field", "0x12C")],
            &["current GameType._-z2B", "computed as ceil(remaining configured match ms / 1000)"],
            "current_build_semantics_and_live_training_zero_confirmed; live_nonzero_timed_match_pending",
        ),
        symbol(
            "match.round_duration_seconds",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x30")],
            &["current _-71N._-13Q", "toString labels field RoundDuration"],
            "current_build_semantics_and_live_training_zero_confirmed; live_nonzero_round_pending",
        ),
        symbol(
            "match.round_remaining_seconds",
            "Match",
            "u32",
            "GameType",
            &[("field", "0x18C")],
            &["current GameType._-R2S", "derived from configured RoundDuration countdown"],
            "current_build_semantics_and_live_training_zero_confirmed; live_nonzero_round_pending",
        ),
        symbol(
            "match.max_players",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x34")],
            &["current _-71N._-z1F", "toString labels field mMaxPlayers"],
            "confirmed_live",
        ),
        symbol(
            "match.game_speed_percent",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x40")],
            &["current _-71N._-Z33", "toString labels field GameSpeed"],
            "confirmed_live",
        ),
        symbol(
            "match.damage_ratio_percent",
            "Match",
            "u32",
            "GameType",
            &[("field_typed", "0x540:_-71N"), ("field", "0x50")],
            &["current _-71N._-K1U", "toString labels field DamageRatio"],
            "confirmed_live",
        ),
        symbol(
            "local.screen_x",
            "Projection",
            "f64_derived",
            "LocalEntity",
            &[("formula", "(world_x-current_bounds.x)*scale+shake.x")],
            &["Phase 3F camera validated", "finite"],
            "confirmed_live",
        ),
        symbol(
            "local.screen_y",
            "Projection",
            "f64_derived",
            "LocalEntity",
            &[("formula", "(world_y-current_bounds.y)*scale+shake.y")],
            &["Phase 3F camera validated", "finite"],
            "confirmed_live",
        ),
    ];

    if phase4p_validated {
        symbols.extend([
            symbol(
                "local.input_controller_ptr",
                "Input",
                "pointer",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J")],
                &[
                    "current _-C1c._-l2N InputController field",
                    "_-c1J +0x60 exact LocalEntity backref",
                    "_-c1J +0xA0 exact GameType backref",
                ],
                "confirmed_live_phase4p_current_build_input_controller",
            ),
            symbol(
                "local.input_mask",
                "Input",
                "u32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x54")],
                &[
                    "current _-c1J._-36L cooked gameplay command mask",
                    "bounded to Commands low 14-bit gameplay mask 0x3FFF",
                    "direction bits: UP=1 DOWN=2 LEFT=4 RIGHT=8",
                ],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_last_committed_mask",
                "Input",
                "u32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x3C")],
                &[
                    "current _-c1J._-z3l committed merged-device mask",
                    "updated when q5J observes a changed generated mask",
                ],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_active_device",
                "Input",
                "u32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x40")],
                &[
                    "current _-c1J._-z2P source selector",
                    "bounded enum: 0 none, 1 keyboard, 2 gamepad, 3 raw_keyboard",
                ],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_source_changed",
                "Input",
                "bool32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x24")],
                &[
                    "current _-c1J._-aV Boolean latch",
                    "set when active source selector changes",
                ],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_direction_change_tick",
                "Input",
                "u32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x34")],
                &[
                    "current _-c1J._-oe",
                    "written when current and prior direction nibbles differ",
                ],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_last_action_tick",
                "Input",
                "u32",
                "LocalEntity",
                &[("field_typed", "0x380:_-c1J"), ("field", "0x38")],
                &["current _-c1J._-k4v action-input timestamp"],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_keyboard_ptr",
                "Input",
                "pointer",
                "LocalEntity",
                &[
                    ("field_typed", "0x380:_-c1J"),
                    ("field_typed_optional", "0x70:_-t3B"),
                ],
                &["current _-c1J._-b1G standard flash.events.KeyboardEvent input object"],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_keyboard_down_mask",
                "Input",
                "u32",
                "LocalEntity",
                &[
                    ("field_typed", "0x380:_-c1J"),
                    ("field_typed", "0x70:_-t3B"),
                    ("field", "0x48"),
                ],
                &[
                    "current _-t3B._-E50 standard-keyboard down-state command mask",
                    "_-t3B +0x58 exact InputController backref",
                    "_-t3B +0x70 exact GameType backref",
                ],
                "confirmed_live_phase4p_current_build_standard_keyboard",
            ),
            symbol(
                "local.input_keyboard_action_mask",
                "Input",
                "u32",
                "LocalEntity",
                &[
                    ("field_typed", "0x380:_-c1J"),
                    ("field_typed", "0x70:_-t3B"),
                    ("field", "0x4C"),
                ],
                &[
                    "current _-t3B._-Q4u action-this-frame mask",
                    "source assigns transient non-direction actions before InputController merge",
                ],
                "confirmed_live_phase4p_current_build_standard_keyboard",
            ),
            symbol(
                "local.input_gamepad_ptr",
                "Input",
                "pointer",
                "LocalEntity",
                &[
                    ("field_typed", "0x380:_-c1J"),
                    ("field_typed_optional", "0x88:_-q5D"),
                ],
                &["current _-c1J._-X6q gamepad wrapper"],
                "confirmed_live_phase4p_current_build_input_state",
            ),
            symbol(
                "local.input_raw_keyboard_ptr",
                "Input",
                "pointer",
                "LocalEntity",
                &[
                    ("field_typed", "0x380:_-c1J"),
                    ("field_typed_optional", "0x58:_-Z3O"),
                ],
                &["current _-c1J._-C5u raw-keyboard wrapper; nullable"],
                "confirmed_live_phase4p_current_build_input_state",
            ),
        ]);
    }

    apply_ce_build_profile_to_symbols(&mut symbols, profile)?;

    let manifest = json!({
        "schema_version": "1",
        "kind": "brawlhalla_ce_semantic_manifest",
        "access_mode": "read_only",
        "air_sha256": air_sha,
        "gameplay_abc_sha256": profile.gameplay_abc_sha256,
        "entity_layout_profile": profile.entity_layout.profile_name,
        "sources": {
            "snapshot": args.snapshot.display().to_string(),
            "class_catalog": args.class_catalog.display().to_string(),
        },
        "build_gate": {
            "process_name": "Brawlhalla.exe",
            "air_sha256_required": true,
            "unknown_build_policy": "fail_closed",
            "stale_pointer_policy": "invalidate_and_rebind",
        },
        "semantic_types": semantic_types,
        "root_recovery": {
            "strategy": "semantic_traits_to_vtable_to_scriptobject",
            "game_type_qname": profile.game_type_qname,
            "camera_qname": profile.camera_qname,
            "entity_qname": profile.entity_qname,
            "roster_offset": format!("0x{:X}", profile.entity_layout.roster_offset),
            "local_entity_offset": format!("0x{:X}", profile.entity_layout.local_entity_offset),
            "camera_game_backref_offset": "0x80",
            "entity_game_backref_offset": format!("0x{:X}", profile.entity_layout.game_backref),
        },
        "healing": {
            "soft_refresh": [
                "revalidate root ScriptObject native vptr",
                "revalidate AVM VTable->Traits binding",
                "revalidate roster vector cookie and Entity membership",
                "re-read local Entity and dynamic subobjects"
            ],
            "root_rebind": [
                "rediscover current Traits by validated runtime QName",
                "rediscover AVM VTables from Traits",
                "rediscover concrete GameType/CameraController ScriptObjects",
                "rebuild roster and local Entity"
            ],
            "hard_fail": [
                "AIR SHA-256 mismatch",
                "ambiguous semantic type",
                "root identity mismatch",
                "typed combat subobject Traits mismatch"
            ]
        },
        "symbols": symbols,
        "epoch_evidence": {
            "process_epoch": snapshot.get("process_epoch").cloned().unwrap_or(Value::Null),
            "root_addresses": snapshot.get("root_addresses").cloned().unwrap_or(Value::Null),
            "type_traits": epoch_type_evidence,
            "local_entity": local_entity,
            "local_gameplay": local_gameplay,
            "local_projection": local_projection,
            "local_combat": local,
            "local_movement_state": local_state,
            "local_status": local_status,
            "match_life_settings": match_life_settings,
            "note": "All addresses in epoch_evidence are diagnostic only and must never be reused across process epochs."
        }
    });

    let schema_value: Value = serde_json::from_str(&crate::embedded_schemas::read(
        std::path::Path::new("schemas/ce_semantic_manifest.schema.json"),
    )?)?;
    let compiled =
        JSONSchema::compile(&schema_value).map_err(|e| format!("schema compile: {e}"))?;
    if let Err(errors) = compiled.validate(&manifest) {
        let joined = errors.map(|e| e.to_string()).collect::<Vec<_>>().join("; ");
        return Err(format!("CE semantic manifest schema validation failed: {joined}").into());
    }

    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = if args.pretty {
        serde_json::to_string_pretty(&manifest)?
    } else {
        serde_json::to_string(&manifest)?
    };
    fs::write(&args.out, format!("{text}\n"))?;
    println!(
        "generate-ce-manifest: symbols={} power_live_nonnull={} -> {}",
        manifest["symbols"].as_array().map_or(0, Vec::len),
        power_live_proven,
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_is_read_only_and_recipe_ordered() {
        let s = symbol(
            "x",
            "g",
            "u32",
            "Root",
            &[("field", "0x10"), ("field", "0x20")],
            &["ok"],
            "confirmed_live",
        );
        assert_eq!(s["access"], "read_only");
        assert_eq!(s["steps"][0]["value"], "0x10");
        assert_eq!(s["steps"][1]["value"], "0x20");
    }

    #[test]
    fn active_power_proof_can_come_from_any_bounded_run_sample() {
        let run = json!({
            "samples": [
                {"snapshot": {"local_controlled_combat": {"active_power": null}}},
                {"snapshot": {"local_controlled_combat": {"active_power": {
                    "status": "validated_current_build_active_power",
                    "power_id": 37
                }}}},
                {"snapshot": {"local_controlled_combat": {"active_power": null}}}
            ]
        });
        assert!(run_contains_validated_active_power(&run));
    }
}

#[derive(Debug, Clone)]
pub struct GenerateCeTableArgs {
    pub manifest: PathBuf,
    pub out: PathBuf,
}

fn epoch_traits(manifest: &Value, qname: &str) -> Result<u64, String> {
    let raw = manifest
        .pointer("/epoch_evidence/type_traits")
        .and_then(Value::as_array)
        .and_then(|types| {
            types
                .iter()
                .find(|v| v.get("qname").and_then(Value::as_str) == Some(qname))
        })
        .and_then(|v| v.get("epoch_traits_address"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("manifest missing epoch Traits evidence for {qname}"))?;
    u64::from_str_radix(raw.trim_start_matches("0x"), 16)
        .map_err(|_| format!("invalid epoch Traits address for {qname}: {raw}"))
}

fn epoch_hex(manifest: &Value, pointer: &str) -> Result<u64, String> {
    let raw = manifest
        .pointer(pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("manifest missing {pointer}"))?;
    u64::from_str_radix(raw.trim_start_matches("0x"), 16)
        .map_err(|_| format!("invalid address at {pointer}: {raw}"))
}

fn lua_path_literal(path: &std::path::Path) -> String {
    let escaped = path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('\'', "\\'");
    format!("'{escaped}'")
}

fn enforce_read_only_ct(lua: &str, xml: &str) -> Result<(), String> {
    let lower = lua.to_ascii_lowercase();
    const FORBIDDEN_LUA: &[&str] = &[
        "writeinteger(",
        "writeqword(",
        "writefloat(",
        "writedouble(",
        "writebytes(",
        "writestring(",
        "autoassemble(",
        "debug_",
        "injectdll(",
        "createcode(",
    ];
    if let Some(api) = FORBIDDEN_LUA.iter().find(|api| lower.contains(**api)) {
        return Err(format!(
            "generated CE Lua contains forbidden mutation/debug API: {api}"
        ));
    }
    if xml.contains("<CheatEntry>") || xml.contains("<CheatEntry ") {
        return Err("generated Phase 4C table unexpectedly contains CheatEntry records".into());
    }
    Ok(())
}

/// Generate a Cheat Engine `.CT` containing only a read-only Lua dashboard.
///
/// Phase 4C intentionally implements soft healing inside one process epoch:
/// dynamic roster/local-player, position, held-item and active-power pointers
/// are re-read every tick. A changed process epoch fails closed and requests a
/// new dumper rebind instead of reusing stale Traits* addresses.
pub fn generate_ct(args: &GenerateCeTableArgs) -> Result<(), Box<dyn std::error::Error>> {
    let manifest: Value = serde_json::from_str(&fs::read_to_string(&args.manifest)?)?;
    if manifest.get("kind").and_then(Value::as_str) != Some("brawlhalla_ce_semantic_manifest")
        || manifest.get("access_mode").and_then(Value::as_str) != Some("read_only")
    {
        return Err("refusing to generate CT from a non-read-only semantic manifest".into());
    }
    let air_sha = manifest
        .get("air_sha256")
        .and_then(Value::as_str)
        .ok_or("manifest missing air_sha256")?;
    if !air_sha.eq_ignore_ascii_case(CURRENT_AIR_SHA256) {
        return Err("manifest AIR build is not the pinned current build".into());
    }

    let gameplay_abc_sha = manifest
        .get("gameplay_abc_sha256")
        .and_then(Value::as_str)
        .ok_or("manifest missing gameplay_abc_sha256")?;
    let profile = ce_build_profile(gameplay_abc_sha).ok_or_else(|| {
        format!("manifest gameplay ABC has no exact CE profile: {gameplay_abc_sha}")
    })?;
    if manifest
        .get("entity_layout_profile")
        .and_then(Value::as_str)
        != Some(profile.entity_layout.profile_name)
    {
        return Err("manifest Entity layout profile does not match gameplay ABC".into());
    }

    let expected_pid = manifest
        .pointer("/epoch_evidence/process_epoch/pid")
        .and_then(Value::as_u64)
        .ok_or("manifest missing epoch PID")?;
    let game = epoch_hex(&manifest, "/epoch_evidence/root_addresses/game")?;
    let camera = epoch_hex(&manifest, "/epoch_evidence/root_addresses/camera")?;
    let game_traits = epoch_traits(&manifest, profile.game_type_qname)?;
    let camera_traits = epoch_traits(&manifest, profile.camera_qname)?;
    let entity_traits = epoch_traits(&manifest, profile.entity_qname)?;
    let handler_traits = epoch_traits(&manifest, profile.power_handler_qname)?;
    let power_traits = epoch_traits(&manifest, profile.power_object_qname)?;
    let power_type_traits = epoch_traits(&manifest, "PowerType")?;
    let held_traits = epoch_traits(&manifest, profile.held_item_qname)?;
    let item_type_traits = epoch_traits(&manifest, "ItemType")?;
    let game_stats_traits = epoch_traits(&manifest, "GameStats")?;
    let game_settings_traits = epoch_traits(&manifest, profile.game_settings_qname)?;
    let scoring_type_traits = epoch_traits(&manifest, "ScoringType")?;
    let input_enabled = manifest
        .get("symbols")
        .and_then(Value::as_array)
        .map(|symbols| {
            symbols
                .iter()
                .any(|symbol| symbol.get("id").and_then(Value::as_str) == Some("local.input_mask"))
        })
        .unwrap_or(false);
    let input_traits = if input_enabled {
        epoch_traits(&manifest, profile.input_controller_qname)?
    } else {
        0
    };
    let keyboard_traits = if input_enabled {
        epoch_traits(&manifest, profile.keyboard_qname)?
    } else {
        0
    };
    let input_symbol_comment = if input_enabled {
        "-- Phase 4P semantic IDs: local.input_controller_ptr, local.input_mask, local.input_last_committed_mask, local.input_active_device, local.input_source_changed, local.input_direction_change_tick, local.input_last_action_tick, local.input_keyboard_ptr, local.input_keyboard_down_mask, local.input_keyboard_action_mask, local.input_gamepad_ptr, local.input_raw_keyboard_ptr"
    } else {
        "-- Phase 4P input semantics unavailable in this manifest"
    };

    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent)?;
    }
    let out_abs = if args.out.is_absolute() {
        args.out.clone()
    } else {
        std::env::current_dir()?.join(&args.out)
    };
    let rebind_dir = out_abs
        .parent()
        .ok_or("CE table output path has no parent directory")?
        .to_path_buf();
    let dumper_exe_lua = lua_path_literal(&std::env::current_exe()?);
    let dumper_workdir_lua = lua_path_literal(&std::env::current_dir()?);
    let rebind_dir_lua = lua_path_literal(&rebind_dir);
    let rebind_table_lua = lua_path_literal(&rebind_dir.join("table.ct"));
    let rebind_done_lua = lua_path_literal(&rebind_dir.join("rebind_run.json"));

    let l = profile.entity_layout;
    let e_team = l.team_id;
    let e_pos_x = l.position_x_register;
    let e_entity_id = l.entity_id;
    let e_pos_y = l.position_y_register;
    let e_pos_store = l.position_store;
    let e_damage = l.damage;
    let e_stunned = l.stunned_encoded;
    let e_state = l.state_id;
    let e_game_stats = l.game_stats;
    let e_stun_start = l.stun_start_ms;
    let e_stun_duration = l.stun_duration_ms;
    let e_power_handler = l.power_handler;
    let e_collision_x = l.collision_origin_x_register;
    let e_collision_y = l.collision_origin_y_register;
    let e_fast_fall = l.fast_falling_encoded;
    let e_dodge_locked = l.dodge_locked_encoded;
    let e_post_dash = l.post_dash;
    let e_dashing = l.dashing;
    let e_dash_running = l.dash_running;
    let e_dash_jumping = l.dash_jumping;
    let e_wall_slide = l.wall_slide_state;
    let e_dash_id = l.dash_id;
    let e_facing = l.facing_left_encoded;
    let e_vel_x = l.velocity_x_register;
    let e_vel_y = l.velocity_y_register;
    let e_air_jump_key = l.air_jump_xor_key;
    let e_dodge_active = l.dodge_active_encoded;
    let e_airborne = l.airborne_encoded;
    let e_dodge_type = l.dodge_type_id;
    let e_dodge_direction = l.dodge_direction_mask;
    let e_air_jumps = l.air_jumps_encoded;
    let e_move_lock_u1z = l.move_lock_u1z_encoded;
    let e_move_lock_s61 = l.move_lock_s61;
    let e_move_lock_r3s = l.move_lock_r3s;
    let e_post_dash_start = l.post_dash_start_ms;
    let e_input = l.input_controller;
    let e_game_backref = l.game_backref;

    let g = l.game_layout();
    let gameplay_pool_index = if l.gameplay_abc_sha256
        == crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256
    {
        // 668 is a BattlePass popup pool on this build; gameplay moved to 670.
        670
    } else if l.gameplay_abc_sha256 == BUILD_25942757_GAMEPLAY_ABC_SHA256 {
        668
    } else {
        646
    };
    let item_id_offset = l.item_id_offset();
    let g_settings = g.settings;
    let g_remaining_match_seconds = g.remaining_match_seconds;
    let g_remaining_round_seconds = g.remaining_round_seconds;
    let g_alt_current_time = g.alt_current_time;
    let g_alt_previous_time = g.alt_previous_time;
    let g_primary_current_time = g.primary_current_time;
    let g_primary_previous_time = g.primary_previous_time;
    let g_clock_mode = g.clock_mode;
    let g_secondary_state_flags = g.secondary_state_flags;
    let g_state_flags = g.state_flags;
    let g_roster = l.roster_offset;
    let g_local = l.local_entity_offset;
    let lua = format!(
        r#"-- Generated by brawlhalla-dumper. READ-ONLY Phase 4C prototype.
-- Build SHA-256: {air_sha}
-- No write*, Auto Assembler, debugger, injection, or freeze operations are used.
{input_symbol_comment}

local EXPECTED_PID = {expected_pid}
local DUMPER_EXE = {dumper_exe_lua}
local DUMPER_WORKDIR = {dumper_workdir_lua}
local REBIND_DIR = {rebind_dir_lua}
local REBIND_TABLE = {rebind_table_lua}
local REBIND_DONE = {rebind_done_lua}
local GAME = 0x{game:016X}
local CAMERA = 0x{camera:016X}
local TRAITS_GAME = 0x{game_traits:016X}
local TRAITS_CAMERA = 0x{camera_traits:016X}
local TRAITS_ENTITY = 0x{entity_traits:016X}
local TRAITS_HANDLER = 0x{handler_traits:016X}
local TRAITS_POWER = 0x{power_traits:016X}
local TRAITS_POWER_TYPE = 0x{power_type_traits:016X}
local TRAITS_HELD = 0x{held_traits:016X}
local TRAITS_ITEM_TYPE = 0x{item_type_traits:016X}
local TRAITS_GAME_STATS = 0x{game_stats_traits:016X}
local TRAITS_GAME_SETTINGS = 0x{game_settings_traits:016X}
local TRAITS_SCORING_TYPE = 0x{scoring_type_traits:016X}
local HAS_INPUT = {input_enabled}
local TRAITS_INPUT = 0x{input_traits:016X}
local TRAITS_KEYBOARD = 0x{keyboard_traits:016X}

local E_TEAM = 0x{e_team:X}
local E_POS_X = 0x{e_pos_x:X}
local E_ENTITY_ID = 0x{e_entity_id:X}
local E_POS_Y = 0x{e_pos_y:X}
local E_POS_STORE = 0x{e_pos_store:X}
local E_DAMAGE = 0x{e_damage:X}
local E_STUNNED = 0x{e_stunned:X}
local E_STATE = 0x{e_state:X}
local E_GAME_STATS = 0x{e_game_stats:X}
local E_STUN_START = 0x{e_stun_start:X}
local E_STUN_DURATION = 0x{e_stun_duration:X}
local E_POWER_HANDLER = 0x{e_power_handler:X}
local E_COLLISION_X = 0x{e_collision_x:X}
local E_COLLISION_Y = 0x{e_collision_y:X}
local E_FAST_FALL = 0x{e_fast_fall:X}
local E_DODGE_LOCKED = 0x{e_dodge_locked:X}
local E_POST_DASH = 0x{e_post_dash:X}
local E_DASHING = 0x{e_dashing:X}
local E_DASH_RUNNING = 0x{e_dash_running:X}
local E_DASH_JUMPING = 0x{e_dash_jumping:X}
local E_WALL_SLIDE = 0x{e_wall_slide:X}
local E_DASH_ID = 0x{e_dash_id:X}
local E_FACING = 0x{e_facing:X}
local E_VEL_X = 0x{e_vel_x:X}
local E_VEL_Y = 0x{e_vel_y:X}
local E_AIR_JUMP_KEY = 0x{e_air_jump_key:X}
local E_DODGE_ACTIVE = 0x{e_dodge_active:X}
local E_AIRBORNE = 0x{e_airborne:X}
local E_DODGE_TYPE = 0x{e_dodge_type:X}
local E_DODGE_DIRECTION = 0x{e_dodge_direction:X}
local E_AIR_JUMPS = 0x{e_air_jumps:X}
local E_MOVE_LOCK_U1Z = 0x{e_move_lock_u1z:X}
local E_MOVE_LOCK_S61 = 0x{e_move_lock_s61:X}
local E_MOVE_LOCK_R3S = 0x{e_move_lock_r3s:X}
local E_POST_DASH_START = 0x{e_post_dash_start:X}
local E_INPUT = 0x{e_input:X}
local E_GAME_BACKREF = 0x{e_game_backref:X}

local AIR_MODULE = 'Adobe AIR.dll'
local AIR_IMAGE_SIZE = 20910080
local AIR_PE_TIMESTAMP = 1725270882
local SCRIPT_OBJECT_VPTR_RVA = 0xD43BE0
local NUMBER_VECTOR_VPTR_RVA = 0xD657B0
local INT_VECTOR_VPTR_RVA = 0xD65270
local ARRAY_OBJECT_VPTR_RVA = 0xD62EB0
local OBJECT_VECTOR_VPTR_RVA = 0xD65CF0
local TRACED_ATOM_LIST_VPTR_RVA = 0xD442C8
local VECTOR_SECRET_RVA = 0x120B710
local RECTANGLE_VPTR_RVA = 0xED9D68
local POINT_VPTR_RVA = 0xEDF4D8

local function safe1(fn, a)
  local ok, value = pcall(fn, a)
  if not ok then return nil end
  return value
end
local function rq(a) return safe1(readQword, a) end
local function ri(a) return safe1(readInteger, a) end
local function rd(a) return safe1(readDouble, a) end
local function u32(v) if v == nil then return nil end if v < 0 then return v + 4294967296 end return v end
local function i32(v)
  v=u32(v); if v==nil then return nil end
  if v>=2147483648 then return v-4294967296 end
  return v
end
local function sane(p) return p ~= nil and p ~= 0 and p < 0x800000000000 and (p % 8) == 0 end
local function bxor32(a,b)
  a=u32(a); b=u32(b); if a==nil or b==nil then return nil end
  local r,p=0,1
  for _=1,32 do local aa=a%2; local bb=b%2; if aa~=bb then r=r+p end; a=math.floor(a/2); b=math.floor(b/2); p=p*2 end
  return r
end
local function int_vector_view(vec,air)
  if not sane(vec) or rq(vec)~=air+INT_VECTOR_VPTR_RVA then return nil,'Vector.<int> native identity invalid' end
  local len=u32(ri(vec+0x48)); if len==nil or len>4096 then return nil,'Vector.<int> length invalid' end
  local backing=rq(vec+0x38); if not sane(backing) then return nil,'Vector.<int> backing invalid' end
  local cookie=u32(ri(backing)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
  if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return nil,'Vector.<int> cookie mismatch' end
  return {{len=len,backing=backing}},nil
end
local function int_vector_at(v,index)
  if v==nil or index<0 or index>=v.len then return nil end
  return ri(v.backing+0x04+index*4)
end
local function collision_geometry(pt,cast,air)
  local first=cast; local count=1
  local remap=rq(pt+0x4A0); if remap==nil then return nil,'p57 pointer unreadable' end
  if remap~=0 then
    if not sane(remap) or rq(remap)~=air+ARRAY_OBJECT_VPTR_RVA then return nil,'p57 ArrayObject identity invalid' end
    local data=rq(remap+0x28); local denseLen=u32(ri(remap+0x30)); local denseStart=u32(ri(remap+0x38)); local denseUsed=u32(ri(remap+0x3C)); local logicalLen=u32(ri(remap+0x40))
    if not sane(data) or denseLen==nil or denseStart==nil or denseUsed==nil or logicalLen==nil or denseLen==0 or denseLen>4096 or denseUsed>denseLen or logicalLen<denseStart+denseLen or cast<denseStart or cast>=denseStart+denseLen then return nil,'p57 dense Array layout invalid' end
    local cookie=u32(ri(data+0x08)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
    if cookie==nil or secret==nil or bxor32(cookie,secret)~=denseLen then return nil,'p57 AtomList cookie mismatch' end
    local atom=rq(data+0x10+(cast-denseStart)*8)
    if atom==nil or atom<0 or (atom%8)~=6 then return nil,'p57 entry is not kIntptrType Atom' end
    local packed=math.floor(atom/8); if packed>4294967295 then return nil,'p57 packed value out of range' end
    first=packed%65536; count=math.floor(packed/65536)
    if count==0 or first+count>4096 then return nil,'p57 geometry span invalid' end
  end
  local ry,rerr=int_vector_view(rq(pt+0x350),air); if rerr then return nil,'AoERadiusY '..rerr end
  local rx,xerr=int_vector_view(rq(pt+0x358),air); if xerr then return nil,'AoERadiusX '..xerr end
  local cy,yerr=int_vector_view(rq(pt+0x510),air); if yerr then return nil,'CenterOffsetY '..yerr end
  local cx,cerr=int_vector_view(rq(pt+0x518),air); if cerr then return nil,'CenterOffsetX '..cerr end
  local finish=first+count
  if finish>ry.len or finish>rx.len or finish>cy.len or finish>cx.len then return nil,'collision geometry span exceeds Vector.<int> length' end
  local out={{}}
  for slot=first,finish-1 do
    local vx=int_vector_at(cx,slot); local vy=int_vector_at(cy,slot); local vrx=int_vector_at(rx,slot); local vry=int_vector_at(ry,slot)
    if vx==nil or vy==nil or vrx==nil or vry==nil or vrx<0 or vry<0 then return nil,'collision geometry value invalid' end
    table.insert(out,{{slot=slot,cx=vx,cy=vy,rx=vrx,ry=vry}})
  end
  return {{first=first,count=count,items=out}},nil
end
local function finite_number(v)
  return v~=nil and v==v and v<math.huge and v>-math.huge
end
local function entity_collision_origin(entity,air)
  local xr=u32(ri(entity+E_COLLISION_X)); local yr=u32(ri(entity+E_COLLISION_Y))
  if xr==nil or yr==nil or xr>=32 or yr>=32 then return nil,'collision-origin register index invalid' end
  local store=rq(entity+E_POS_STORE)
  if not sane(store) or rq(store)~=air+SCRIPT_OBJECT_VPTR_RVA then return nil,'collision-origin store identity invalid' end
  local vec=rq(store+0x20)
  if not sane(vec) or rq(vec)~=air+NUMBER_VECTOR_VPTR_RVA then return nil,'collision-origin Vector.<Number> identity invalid' end
  local len=u32(ri(vec+0x48)); if len~=32 then return nil,'collision-origin register vector length invalid' end
  local backing=rq(vec+0x38); if not sane(backing) then return nil,'collision-origin register backing invalid' end
  local cookie=u32(ri(backing)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
  if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return nil,'collision-origin register cookie mismatch' end
  local x=rd(backing+0x08+xr*8); local y=rd(backing+0x08+yr*8)
  if not finite_number(x) or not finite_number(y) then return nil,'collision-origin coordinate invalid' end
  return {{x=x,y=y,xreg=xr,yreg=yr}},nil
end
local function active_m5t_point(p,air)
  local point=rq(p+0xC8)
  if not sane(point) or rq(point)~=air+POINT_VPTR_RVA then return nil,'M5t Point identity invalid' end
  local x=rd(point+0x20); local y=rd(point+0x28)
  if not finite_number(x) or not finite_number(y) then return nil,'M5t Point coordinate invalid' end
  return {{point=point,x=x,y=y}},nil
end
local function typed(obj, traits, air)
  if not sane(obj) then return false end
  if rq(obj) ~= air + SCRIPT_OBJECT_VPTR_RVA then return false end
  local vt=rq(obj+0x10); if not sane(vt) then return false end
  return rq(vt+0x28) == traits
end
local function tamarin_string(s)
  if not sane(s) then return nil end
  local len=u32(ri(s+0x20)); local flags=u32(ri(s+0x24))
  if len==nil or flags==nil or len>512 then return nil end
  local width=flags%2; local typ=math.floor(flags/2)%4
  if typ==3 then return nil end
  local data=nil
  if typ==2 then
    local off=rq(s+0x10); local master=rq(s+0x18)
    if off==nil or not sane(master) then return nil end
    local mlen=u32(ri(master+0x20)); local mflags=u32(ri(master+0x24))
    if mlen==nil or mflags==nil then return nil end
    local mwidth=mflags%2; local mtype=math.floor(mflags/2)%4
    if mtype==2 or mtype==3 or mwidth~=width then return nil end
    local bytesPerChar=(width==1) and 2 or 1
    if (off%bytesPerChar)~=0 then return nil end
    local start=off/bytesPerChar
    if start+len>mlen then return nil end
    local masterBuffer=rq(master+0x10)
    if masterBuffer==nil or masterBuffer==0 or masterBuffer>=0x800000000000 then return nil end
    data=masterBuffer+off
  else
    data=rq(s+0x10)
    if data==nil or data==0 or data>=0x800000000000 then return nil end
  end
  if len==0 then return '' end
  local ok,text=pcall(readString,data,len,width==1)
  if not ok or text==nil or text=='' then return nil end
  return text
end
local function build_ok(air)
  if not sane(air) then return false, 'AIR module unavailable' end
  local size=safe1(getModuleSize, AIR_MODULE)
  if size ~= AIR_IMAGE_SIZE then return false, 'AIR image size mismatch' end
  local peoff=u32(ri(air+0x3C)); if peoff==nil or peoff>0x1000 then return false, 'AIR PE header unreadable' end
  local stamp=u32(ri(air+peoff+0x08))
  local image=u32(ri(air+peoff+0x50))
  if stamp ~= AIR_PE_TIMESTAMP or image ~= AIR_IMAGE_SIZE then return false, 'AIR PE identity mismatch' end
  return true, 'current build structurally matched'
end
local function roster_contains(game, entity, air)
  local vec=rq(game+0x{g_roster:X}); if not sane(vec) or rq(vec)~=air+OBJECT_VECTOR_VPTR_RVA then return false end
  local len=u32(ri(vec+0x40)); if len==nil or len>64 then return false end
  local data=rq(vec+0x38); if not sane(data) or rq(data)~=air+TRACED_ATOM_LIST_VPTR_RVA then return false end
  local cookie=u32(ri(data+0x08)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
  if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return false end
  for i=0,len-1 do
    local atom=rq(data+0x10+i*8)
    if atom~=nil and atom>1 and (atom%8)==1 and (atom-1)==entity then return true end
  end
  return false
end
local function number_backing(entity, air)
  local store=rq(entity+E_POS_STORE); if not sane(store) or rq(store)~=air+SCRIPT_OBJECT_VPTR_RVA then return nil,'bad Entity Number store' end
  local vec=rq(store+0x20); if not sane(vec) or rq(vec)~=air+NUMBER_VECTOR_VPTR_RVA then return nil,'bad Entity Number vector' end
  local len=u32(ri(vec+0x48)); if len~=32 then return nil,'Entity Number vector length mismatch' end
  local backing=rq(vec+0x38); if not sane(backing) then return nil,'bad Entity Number backing' end
  local cookie=u32(ri(backing)); local secret=u32(ri(air+VECTOR_SECRET_RVA)); if cookie==nil or secret==nil or bxor32(cookie,secret)~=32 then return nil,'Entity Number vector cookie mismatch' end
  return backing,nil
end
local function position(entity, air)
  local xr=u32(ri(entity+E_POS_X)); local yr=u32(ri(entity+E_POS_Y))
  if xr==nil or yr==nil or xr>=32 or yr>=32 or xr==yr then return nil,nil,'bad position register selectors' end
  local backing,berr=number_backing(entity,air); if berr then return nil,nil,berr end
  local x=rd(backing+0x08+xr*8); local y=rd(backing+0x08+yr*8)
  if x==nil or y==nil then return nil,nil,'position unreadable' end
  return x,y,nil
end
local function h3w_bool(raw)
  raw=u32(raw); if raw==nil then return nil end
  local selector=math.floor(raw/16777216)%32
  if selector>=24 then return nil end
  local bit=2^selector
  return (math.floor(raw/bit)%2)==1
end
local function dodge_direction(mask)
  if mask==0 then return 'neutral' end
  if mask==1 then return 'up' end
  if mask==2 then return 'down' end
  if mask==4 then return 'left' end
  if mask==8 then return 'right' end
  if mask==5 then return 'up-left' end
  if mask==9 then return 'up-right' end
  if mask==6 then return 'down-left' end
  if mask==10 then return 'down-right' end
  return nil
end
local function movement(entity, air)
  local vxr=u32(ri(entity+E_VEL_X)); local vyr=u32(ri(entity+E_VEL_Y))
  if vxr==nil or vyr==nil or vxr>=32 or vyr>=32 or vxr==vyr then return nil,'bad velocity register selectors' end
  local backing,berr=number_backing(entity,air); if berr then return nil,berr end
  local vx=rd(backing+0x08+vxr*8); local vy=rd(backing+0x08+vyr*8)
  if vx==nil or vy==nil then return nil,'velocity unreadable' end
  local facing=h3w_bool(ri(entity+E_FACING)); if facing==nil then return nil,'facing packed bool invalid' end
  local airborne=h3w_bool(ri(entity+E_AIRBORNE)); if airborne==nil then return nil,'airborne packed bool invalid' end
  local dodge=h3w_bool(ri(entity+E_DODGE_ACTIVE)); if dodge==nil then return nil,'dodge packed bool invalid' end
  local jumpKey=u32(ri(entity+E_AIR_JUMP_KEY)); local jumpEncoded=u32(ri(entity+E_AIR_JUMPS)); local jumps=bxor32(jumpKey,jumpEncoded)
  if jumps==nil or jumps>2 then return nil,'air-jump counter invalid' end
  local mask=u32(ri(entity+E_DODGE_DIRECTION)); local dir=dodge_direction(mask)
  if mask==nil or dir==nil then return nil,'dodge direction mask invalid' end
  local dtype=u32(ri(entity+E_DODGE_TYPE)); if dtype==nil then return nil,'dodge type id unreadable' end
  return {{vx=vx,vy=vy,facing_left=facing,airborne=airborne,grounded=not airborne,jumps=jumps,dodge=dodge,dodge_mask=dodge and mask or nil,dodge_dir=dodge and dir or nil,dodge_type=dodge and dtype~=0 and dtype or nil}},nil
end
local function direct_bool(raw)
  raw=u32(raw); if raw==nil then return nil end
  if raw==0 then return false end
  if raw==1 then return true end
  return nil
end
local function optional_power_point(p,off,air,label)
  local point=rq(p+off); if point==nil then return nil,label..' pointer unreadable' end
  if point==0 then return nil,nil end
  if not sane(point) or rq(point)~=air+POINT_VPTR_RVA then return nil,label..' Point identity invalid' end
  local x=rd(point+0x20); local y=rd(point+0x28)
  if not finite_number(x) or not finite_number(y) then return nil,label..' Point coordinate invalid' end
  return {{point=point,x=x,y=y}},nil
end
local function power_propagation(p,pt,air)
  local initial,ierr=optional_power_point(p,0xD8,air,'23R'); if ierr then return nil,ierr end
  local target,terr=optional_power_point(p,0xC8,air,'M5t'); if terr then return nil,terr end
  local collisionTarget=direct_bool(ri(pt+0x68)); local mirrorImpulse=direct_bool(ri(pt+0xC4))
  local targetAsSource=direct_bool(ri(pt+0x1AC)); local sameSource=direct_bool(ri(pt+0x1B4))
  local sameTarget=u32(ri(pt+0x2B4)); local mirrorCenter=i32(ri(pt+0x254)); local forceFacing=i32(ri(pt+0x294))
  if collisionTarget==nil or mirrorImpulse==nil or targetAsSource==nil or sameSource==nil or sameTarget==nil or sameTarget>4 or mirrorCenter==nil or forceFacing==nil then return nil,'Power propagation fields invalid' end
  return {{initial=initial,target=target,use_collision_as_target_pos=collisionTarget,combo_use_target_as_source=targetAsSource,combo_use_same_source_pos=sameSource,combo_use_same_target_pos_mode=sameTarget,mirror_impulse_offset=mirrorImpulse,mirror_offset_center=mirrorCenter,force_power_facing=forceFacing}},nil
end
local function propagation_nondefault(p)
  return p~=nil and (p.use_collision_as_target_pos or p.combo_use_target_as_source or p.combo_use_same_source_pos or p.combo_use_same_target_pos_mode~=0 or p.mirror_impulse_offset or p.mirror_offset_center~=0 or p.force_power_facing~=0)
end
local function background_power_propagation(h,air)
  local vec=rq(h+0xE0); if vec==nil then return nil,'background Power vector unreadable' end
  if vec==0 then return nil,nil end
  if not sane(vec) or rq(vec)~=air+OBJECT_VECTOR_VPTR_RVA then return nil,'background Power vector identity invalid' end
  local len=u32(ri(vec+0x40)); if len==nil or len>64 then return nil,'background Power vector length invalid' end
  local data=rq(vec+0x38); if not sane(data) or rq(data)~=air+TRACED_ATOM_LIST_VPTR_RVA then return nil,'background Power backing invalid' end
  local cookie=u32(ri(data+0x08)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
  if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return nil,'background Power vector cookie mismatch' end
  for i=0,len-1 do
    local atom=rq(data+0x10+i*8)
    if atom~=nil and atom>1 and (atom%8)==1 then
      local p=atom-1
      if typed(p,TRAITS_POWER,air) then
        local pt=rq(p+0xE8)
        if typed(pt,TRAITS_POWER_TYPE,air) then
          local prop,perr=power_propagation(p,pt,air)
          if perr then return nil,'background propagation '..perr end
          if propagation_nondefault(prop) then
            local id=u32(ri(pt+0x2C)); if id==nil or id==0 then return nil,'background PowerID invalid' end
            local name=tamarin_string(rq(pt+0x340))
            return {{vector_index=i,power_id=id,power_name=name,propagation=prop}},nil
          end
        end
      end
    end
  end
  return nil,nil
end
local function world_collision_geometry(entity,p,pt,geometry,air)
  if geometry==nil then return nil,'local collision geometry unavailable' end
  local tm=u32(ri(pt+0x20)); if tm==nil then return nil,'TargetMethod unreadable' end
  local facing=direct_bool(ri(p+0x28)); if facing==nil then return nil,'attack-facing latch invalid' end
  local origin=nil; local family=nil
  if tm==1 or tm==6 or tm==8 or tm==9 or tm==10 or tm==14 then
    local o,err=entity_collision_origin(entity,air); if err then return nil,err end
    origin=o; family='entity'
  elseif tm==3 or tm==5 or tm==13 then
    local o,err=active_m5t_point(p,air); if err then return nil,err end
    origin=o; family='m5t'
  else
    return nil,'unsupported anchor family A3W '..tostring(tm)
  end
  local function mirror(x) if facing then return -x else return x end end
  local items={{}}
  if family=='entity' then
    for _,g in ipairs(geometry.items) do
      table.insert(items,{{slot=g.slot,x=origin.x+mirror(g.cx),y=origin.y+g.cy,rx=g.rx,ry=g.ry}})
    end
  elseif tm==3 then
    for _,g in ipairs(geometry.items) do
      table.insert(items,{{slot=g.slot,x=origin.x,y=origin.y,rx=g.rx,ry=g.ry}})
    end
  elseif tm==5 then
    for _,g in ipairs(geometry.items) do
      table.insert(items,{{slot=g.slot,x=origin.x+mirror(g.cx),y=origin.y+g.cy,rx=g.rx,ry=g.ry}})
    end
  elseif tm==13 then
    local first=geometry.items[1]; if first==nil then return nil,'Collider geometry anchor missing' end
    local firstx=mirror(first.cx); local firsty=first.cy
    for i=2,#geometry.items do local g=geometry.items[i]; table.insert(items,{{slot=g.slot,x=origin.x+mirror(g.cx)-firstx,y=origin.y+g.cy-firsty,rx=g.rx,ry=g.ry}}) end
  end
  return {{target_method=tm,facing_left=facing,origin_x=origin.x,origin_y=origin.y,anchor_family=family,items=items}},nil
end
local function action_state(entity, air)
  local dashing=direct_bool(ri(entity+E_DASHING)); local postdash=direct_bool(ri(entity+E_POST_DASH))
  local dashrun=direct_bool(ri(entity+E_DASH_RUNNING)); local dashjump=direct_bool(ri(entity+E_DASH_JUMPING))
  if dashing==nil or postdash==nil or dashrun==nil or dashjump==nil then return nil,'dash Boolean slot invalid' end
  local dodgelocked=h3w_bool(ri(entity+E_DODGE_LOCKED)); local fastfall=h3w_bool(ri(entity+E_FAST_FALL))
  if dodgelocked==nil or fastfall==nil then return nil,'packed action Boolean invalid' end
  local wallraw=u32(ri(entity+E_WALL_SLIDE)); local dashid=u32(ri(entity+E_DASH_ID))
  if wallraw==nil or dashid==nil then return nil,'wall-slide/dash-id read failed' end
  local cast=nil; local gcd=nil
  local h=rq(entity+E_POWER_HANDLER); if not typed(h,TRAITS_HANDLER,air) then return nil,'action combat handler invalid' end
  local p=rq(h+0xE8)
  if p~=0 then
    if not typed(p,TRAITS_POWER,air) then return nil,'action active Power invalid' end
    cast=u32(ri(p+0xB4)); local flags=u32(ri(p+0x8C))
    if cast==nil or flags==nil then return nil,'active cast fields unreadable' end
    gcd=(math.floor(flags/2)%2)==1
  end
  return {{dashing=dashing,post_dash=postdash,dash_running=dashrun,dash_jumping=dashjump,dash_id=dashid,dodge_locked=dodgelocked,wall_sliding=wallraw~=0,fast_falling=fastfall,cast_index=cast,gcd=gcd}},nil
end
local function bit_on(v, bit)
  v=u32(v); if v==nil then return nil end
  return (math.floor(v/bit)%2)==1
end
local function ptr_text(p)
  if p==nil or p==0 then return 'null' end
  return string.format('0x%X',p)
end
local function input_state(entity, air)
  if not HAS_INPUT then return nil,nil end
  local ic=rq(entity+E_INPUT)
  if not typed(ic,TRAITS_INPUT,air) then return nil,'InputController identity mismatch' end
  if rq(ic+0x60)~=entity then return nil,'InputController Entity backref mismatch' end
  if rq(ic+0xA0)~=GAME then return nil,'InputController GameType backref mismatch' end
  local mirror=direct_bool(ri(ic+0x20)); local changed=direct_bool(ri(ic+0x24))
  local directionTick=u32(ri(ic+0x34)); local actionTick=u32(ri(ic+0x38))
  local committed=u32(ri(ic+0x3C)); local device=u32(ri(ic+0x40)); local mask=u32(ri(ic+0x54))
  if mirror==nil or changed==nil then return nil,'InputController Boolean slot invalid' end
  if directionTick==nil or actionTick==nil then return nil,'InputController timestamps unreadable' end
  if committed==nil or mask==nil or committed>0x3FFF or mask>0x3FFF then return nil,'InputController gameplay mask out of range' end
  if device==nil or device>3 then return nil,'InputController active-device selector invalid' end
  local raw=rq(ic+0x58); local keyboard=rq(ic+0x70); local gamepad=rq(ic+0x88); local replay=rq(ic+0x98)
  if raw==nil or keyboard==nil or gamepad==nil or replay==nil then return nil,'InputController source pointer read failed' end
  if raw~=0 and not sane(raw) then return nil,'InputController raw-keyboard pointer invalid' end
  if keyboard~=0 and not sane(keyboard) then return nil,'InputController keyboard pointer invalid' end
  if gamepad~=0 and not sane(gamepad) then return nil,'InputController gamepad pointer invalid' end
  if replay~=0 and not sane(replay) then return nil,'InputController replay-device pointer invalid' end
  local keyboardStatus='unavailable'; local keyboardDown=nil; local keyboardAction=nil
  if keyboard~=0 then
    if not typed(keyboard,TRAITS_KEYBOARD,air) then return nil,'standard keyboard identity mismatch' end
    if rq(keyboard+0x58)~=ic then return nil,'standard keyboard InputController backref mismatch' end
    if rq(keyboard+0x70)~=GAME then return nil,'standard keyboard GameType backref mismatch' end
    keyboardDown=u32(ri(keyboard+0x48)); keyboardAction=u32(ri(keyboard+0x4C))
    if keyboardDown==nil or keyboardAction==nil then return nil,'standard keyboard masks unreadable' end
    keyboardStatus='validated_current_build_standard_keyboard'
  elseif device==1 then
    return nil,'active keyboard source missing authenticated standard keyboard object'
  end
  local deviceNames={{'none','keyboard','gamepad','raw_keyboard'}}
  local dirs={{}}
  if bit_on(mask,1) then table.insert(dirs,'UP') end
  if bit_on(mask,2) then table.insert(dirs,'DOWN') end
  if bit_on(mask,4) then table.insert(dirs,'LEFT') end
  if bit_on(mask,8) then table.insert(dirs,'RIGHT') end
  if #dirs==0 then table.insert(dirs,'neutral') end
  return {{controller=ic,mask=mask,committed=committed,device=device,device_name=deviceNames[device+1],source_changed=changed,mirror_horizontal=mirror,direction_tick=directionTick,action_tick=actionTick,directions=table.concat(dirs,'+'),raw_keyboard=raw,keyboard=keyboard,keyboard_status=keyboardStatus,keyboard_down_mask=keyboardDown,keyboard_action_mask=keyboardAction,gamepad=gamepad,replay_device=replay}},nil
end
local function simulation_clock()
  local g=u32(ri(GAME+0x{g_state_flags:X})); local z=u32(ri(GAME+0x{g_secondary_state_flags:X})); local mode=u32(ri(GAME+0x{g_clock_mode:X}))
  if g==nil or z==nil or mode==nil then return nil,'simulation clock selector unreadable' end
  local primary=false
  local direct={{2,4,1024,2048,8192,262144,524288,4194304}}
  for _,b in ipairs(direct) do if bit_on(g,b) then primary=true break end end
  if not primary and (bit_on(g,32768) or (bit_on(g,32) and bit_on(z,32768))) then primary=true end
  if not primary and mode==2 and (bit_on(g,16) or (bit_on(g,32) and bit_on(z,16))) then primary=true end
  local cur=u32(ri(GAME+(primary and 0x{g_primary_current_time:X} or 0x{g_alt_current_time:X})))
  local prev=u32(ri(GAME+(primary and 0x{g_primary_previous_time:X} or 0x{g_alt_previous_time:X})))
  if cur==nil or prev==nil then return nil,'simulation clock values unreadable' end
  return {{current=cur,previous=prev,source=primary and '_-j3f/_-V3' or '_-on/_-A1g'}},nil
end
local function int_cast_field(pt,off,cast,air,required,label)
  local vec=rq(pt+off); if vec==nil then return nil,label..' pointer unreadable' end
  if vec==0 then if required then return nil,label..' vector absent' end return nil,nil end
  local view,err=int_vector_view(vec,air); if err then return nil,label..' '..err end
  if cast>=view.len then return nil,label..' cast index out of range' end
  local value=int_vector_at(view,cast); if value==nil then return nil,label..' cast value unreadable' end
  return value,nil
end
local function number_cast_field(pt,off,cast,air,label)
  local vec=rq(pt+off); if not sane(vec) or rq(vec)~=air+NUMBER_VECTOR_VPTR_RVA then return nil,label..' Vector.<Number> identity invalid' end
  local len=u32(ri(vec+0x48)); if len==nil or len>4096 or cast>=len then return nil,label..' cast index/length invalid' end
  local backing=rq(vec+0x38); if not sane(backing) then return nil,label..' backing invalid' end
  local cookie=u32(ri(backing)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
  if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return nil,label..' cookie mismatch' end
  local value=rd(backing+0x08+cast*8); if not finite_number(value) then return nil,label..' value invalid' end
  return value,nil
end
local function int_max_unset(v) if v==2147483647 then return nil end return v end
local function optional_authored_number(v)
  if v==nil then return nil,'unreadable' end
  if v~=v then return nil,nil end
  if not finite_number(v) then return nil,'non-finite' end
  return v,nil
end
local function power_hit_parameters(pt,cast,air)
  local base,err=number_cast_field(pt,0x500,cast,air,'BaseDamage'); if err then return nil,err end
  local variable; variable,err=int_cast_field(pt,0x338,cast,air,true,'VariableImpulse'); if err then return nil,err end
  local fixed; fixed,err=int_cast_field(pt,0x4E0,cast,air,true,'FixedImpulse'); if err then return nil,err end
  local ox; ox,err=int_cast_field(pt,0x4D8,cast,air,true,'ImpulseOffsetX'); if err then return nil,err end
  local oy; oy,err=int_cast_field(pt,0x4D0,cast,air,true,'ImpulseOffsetY'); if err then return nil,err end
  local omax; omax,err=int_cast_field(pt,0x4C8,cast,air,false,'ImpulseOffsetMaxX'); if err then return nil,err end; omax=int_max_unset(omax)
  local fx; fx,err=int_cast_field(pt,0x4F8,cast,air,false,'FireImpulseX'); if err then return nil,err end; fx=int_max_unset(fx)
  local fy; fy,err=int_cast_field(pt,0x4F0,cast,air,false,'FireImpulseY'); if err then return nil,err end; fy=int_max_unset(fy)
  local fmax; fmax,err=int_cast_field(pt,0x4E8,cast,air,false,'FireImpulseMaxX'); if err then return nil,err end; fmax=int_max_unset(fmax)
  local stunVec=rq(pt+0x368); if stunVec==nil then return nil,'FixedStun pointer unreadable' end
  local stun=nil
  if stunVec==0 then stun=u32(ri(pt+0x298)) else local view,verr=int_vector_view(stunVec,air); if verr then return nil,'FixedStun '..verr end; if cast>=view.len then return nil,'FixedStun cast index out of range' end; stun=int_vector_at(view,cast) end
  if stun==nil or stun<0 then return nil,'FixedStun invalid' end
  local castY=i32(ri(pt+0x2E8)); local castX=i32(ri(pt+0x2EC)); if castX==nil or castY==nil then return nil,'CastImpulse unreadable' end
  castX=int_max_unset(castX); castY=int_max_unset(castY)
  local minimum=u32(ri(pt+0x25C)); local between=u32(ri(pt+0x260)); local cooldown=u32(ri(pt+0x250))
  local allowZero=direct_bool(ri(pt+0x204)); local everyone=direct_bool(ri(pt+0x32C))
  if minimum==nil or between==nil or cooldown==nil or allowZero==nil or everyone==nil then return nil,'hit scalar fields invalid' end
  local postDamage,derr=optional_authored_number(rd(pt+0x538)); if derr then return nil,'PostHitDamageMultiplier '..derr end
  local postImpulse,ierr=optional_authored_number(rd(pt+0x530)); if ierr then return nil,'PostHitImpulseMultiplier '..ierr end
  return {{cast_index=cast,base_damage=base,variable_impulse=variable,fixed_impulse=fixed,fire_impulse_x=fx,fire_impulse_y=fy,fire_impulse_max_x=fmax,impulse_offset_x=ox,impulse_offset_y=oy,impulse_offset_max_x=omax,fixed_stun_frames=stun,fixed_stun_ms=stun*16,minimum_impulse=minimum,min_time_between_hits=between,on_hit_cooldown_frames=cooldown,on_hit_cooldown_ms=cooldown*16,cast_impulse_x=castX,cast_impulse_y=castY,allow_hit_on_zero_damage=allowZero,can_damage_everyone=everyone,post_hit_damage_multiplier=postDamage,post_hit_impulse_multiplier=postImpulse}},nil
end
local function active_power_semantics(entity, air)
  local h=rq(entity+E_POWER_HANDLER); if not typed(h,TRAITS_HANDLER,air) then return nil,'Power semantics handler invalid' end
  local p=rq(h+0xE8)
  if p==0 then return {{active=false,source_power_id=nil,damages=nil,hit_parameters=nil,hit_parameters_error=nil,timing=nil,cast_fire_complete=nil,collision_geometry=nil,collision_error=nil,collision_target_method=nil,attack_facing_left=nil,world_collision_geometry=nil,world_collision_error=nil,propagation=nil,propagation_error=nil,background_propagation=nil,background_propagation_error=nil}},nil end
  if not typed(p,TRAITS_POWER,air) then return nil,'Power semantics active Power invalid' end
  if rq(p+0xF8)~=entity then return nil,'active Power Entity ownership mismatch' end
  local pt=rq(p+0xE8); if not typed(pt,TRAITS_POWER_TYPE,air) then return nil,'Power semantics PowerType invalid' end
  local cast=u32(ri(p+0xB4)); if cast==nil then return nil,'Power cast index unreadable' end
  local jr=direct_bool(ri(pt+0x40)); local override=u32(ri(h+0x88)); if jr==nil or override==nil then return nil,'source Power selector unreadable' end
  local source=nil
  if jr and override~=0 then
    source=override
  else
    local spt=rq(pt+0x420)
    if spt==0 then
      source=0
    else
      if not typed(spt,TRAITS_POWER_TYPE,air) then return nil,'source PowerType invalid' end
      source=u32(ri(spt+0x2C)); if source==nil or source==0 then return nil,'source PowerID invalid' end
    end
  end
  local z2g=rd(pt+0x5A8); local a3e=rd(pt+0x5A0); local fallback=rd(pt+0x5B0)
  if z2g==nil or a3e==nil or fallback==nil then return nil,'Power damage scalar unreadable' end
  local damages=(z2g~=0 or a3e~=0)
  if not damages then
    local vec=rq(pt+0x500)
    if vec~=0 then
      if not sane(vec) or rq(vec)~=air+NUMBER_VECTOR_VPTR_RVA then return nil,'Power damage Vector.<Number> invalid' end
      local len=u32(ri(vec+0x48)); if len==nil or len>4096 then return nil,'Power damage vector length invalid' end
      if cast<len then
        local backing=rq(vec+0x38); if not sane(backing) then return nil,'Power damage vector backing invalid' end
        local cookie=u32(ri(backing)); local secret=u32(ri(air+VECTOR_SECRET_RVA))
        if cookie==nil or secret==nil or bxor32(cookie,secret)~=len then return nil,'Power damage vector cookie mismatch' end
        local value=rd(backing+0x08+cast*8); if value==nil then return nil,'Power damage cast value unreadable' end
        damages=value~=0
      else
        damages=fallback~=0
      end
    end
  end
  local hitParams,hitErr=power_hit_parameters(pt,cast,air)
  local prop,properr=power_propagation(p,pt,air)
  local bgprop,bgproperr=background_power_propagation(h,air)
  local fireComplete=direct_bool(ri(p+0x50))
  local geometry,gerr=collision_geometry(pt,cast,air)
  local worldGeometry,wgerr=world_collision_geometry(entity,p,pt,geometry,air)
  local targetMethod=u32(ri(pt+0x20)); local attackFacing=direct_bool(ri(p+0x28))
  local timing=nil
  local start=u32(ri(p+0x74)); local nextCast=u32(ri(p+0xA0)); local finish=u32(ri(p+0x7C))
  if start~=nil and nextCast~=nil and finish~=nil and start~=0 then
    local clock,cerr=simulation_clock()
    if not cerr then
      local current=math.floor(clock.current/16)
      if nextCast>=start and (finish==0 or finish>=start) and current>=start then
        timing={{current_frame=current,start_frame=start,elapsed=current-start,next_cast_frame=nextCast,next_in=math.max(0,nextCast-current),end_frame=finish,end_in=(finish~=0) and math.max(0,finish-current) or nil}}
      end
    end
  end
  return {{active=true,source_power_id=source,damages=damages,cast_index=cast,hit_parameters=hitParams,hit_parameters_error=hitErr,timing=timing,cast_fire_complete=fireComplete,collision_geometry=geometry,collision_error=gerr,collision_target_method=targetMethod,attack_facing_left=attackFacing,world_collision_geometry=worldGeometry,world_collision_error=wgerr,propagation=prop,propagation_error=properr,background_propagation=bgprop,background_propagation_error=bgproperr}},nil
end
local function recovery_state(entity, air, estatus, action, move)
  local clock,cerr=simulation_clock(); if cerr then return nil,cerr end
  local stunStart=nil; local stunDuration=nil; local stunRemaining=0
  if estatus.stunned then
    stunStart=u32(ri(entity+E_STUN_START)); stunDuration=u32(ri(entity+E_STUN_DURATION))
    if stunStart==nil or stunDuration==nil then return nil,'stun timer fields unreadable' end
    local finish=(stunStart+stunDuration)%4294967296
    stunRemaining=math.max(0,finish-clock.current)
  end
  local u1z=h3w_bool(ri(entity+E_MOVE_LOCK_U1Z)); local r3s=direct_bool(ri(entity+E_MOVE_LOCK_R3S)); local s61=direct_bool(ri(entity+E_MOVE_LOCK_S61))
  local postStart=u32(ri(entity+E_POST_DASH_START))
  if u1z==nil or r3s==nil or s61==nil or postStart==nil then return nil,'move-lock Entity fields invalid' end
  local h=rq(entity+E_POWER_HANDLER); if not typed(h,TRAITS_HANDLER,air) then return nil,'move-lock handler invalid' end
  local d4f=u32(ri(h+0xA8)); if d4f==nil then return nil,'move-lock handler state unreadable' end
  local slideException=false
  local p=rq(h+0xE8)
  if p~=0 then
    if not typed(p,TRAITS_POWER,air) or rq(p+0xF8)~=entity then return nil,'move-lock active Power ownership invalid' end
    local flags=u32(ri(p+0x8C)); local pt=rq(p+0xE8)
    if flags==nil or not typed(pt,TRAITS_POWER_TYPE,air) then return nil,'move-lock Power fields invalid' end
    if move.airborne and (math.floor(flags/2)%2)==0 then
      local hard=direct_bool(ri(pt+0xDC)); local slide=direct_bool(ri(pt+0x6C)); local kind=u32(ri(pt+0x20))
      if hard==nil or slide==nil or kind==nil then return nil,'move-lock PowerType flags invalid' end
      if not hard then slideException=slide and kind==8 end
    end
  end
  local reasons={{}}
  local locked=false
  if estatus.state_id~=0 and estatus.state_id~=5 then
    locked=true; table.insert(reasons,'entity_state_'..tostring(estatus.state_id))
  else
    if u1z and not slideException then locked=true; table.insert(reasons,'U1z_without_slide_charge_exception') end
    if move.dodge then locked=true; table.insert(reasons,'dodge_active') end
    if estatus.stunned then locked=true; table.insert(reasons,'stunned') end
    if d4f~=0 then locked=true; table.insert(reasons,'handler_D4f_'..tostring(d4f)) end
    if r3s then locked=true; table.insert(reasons,'r3S') end
    if s61 then locked=true; table.insert(reasons,'S61') end
    if action.dashing then locked=true; table.insert(reasons,'dashing') end
    local postWindow=(action.dash_id==3 or action.dash_id==7) and ((postStart+112)%4294967296)>clock.current
    if action.post_dash and postWindow then locked=true; table.insert(reasons,'post_dash_112ms_window') end
  end
  return {{move_locked=locked,reasons=reasons,slide_charge_exception=slideException,stun_start=stunStart,stun_duration=stunDuration,stun_remaining=stunRemaining,clock=clock}},nil
end
local function entity_status(entity, air)
  local state=u32(ri(entity+E_STATE)); if state==nil or state>9 then return nil,'Entity state ID invalid' end
  local stunned=h3w_bool(ri(entity+E_STUNNED)); if stunned==nil then return nil,'stunned packed bool invalid' end
  local stats=rq(entity+E_GAME_STATS); if not typed(stats,TRAITS_GAME_STATS,air) then return nil,'GameStats identity mismatch' end
  local deaths=u32(ri(stats+0x8C)); if deaths==nil then return nil,'Deaths unreadable' end
  local settings=rq(GAME+0x{g_settings:X}); if not typed(settings,TRAITS_GAME_SETTINGS,air) then return nil,'GameSettings identity mismatch' end
  local starting=u32(ri(settings+0x28)); if starting==nil then return nil,'StartingLives unreadable' end
  local remaining=nil
  if starting>0 then
    if deaths>starting then return nil,'Deaths exceed StartingLives in lives-enabled mode' end
    remaining=starting-deaths
  end
  return {{state_id=state,stunned=stunned,deaths=deaths,starting_lives=starting,lives_remaining=remaining}},nil
end
local function match_context(air)
  local settings=rq(GAME+0x{g_settings:X}); if not typed(settings,TRAITS_GAME_SETTINGS,air) then return nil,'GameSettings identity mismatch' end
  local starting=u32(ri(settings+0x28)); local score=u32(ri(settings+0x2C)); local rounddur=u32(ri(settings+0x30))
  local maxp=u32(ri(settings+0x34)); local speed=u32(ri(settings+0x40)); local duration=u32(ri(settings+0x4C)); local damage=u32(ri(settings+0x50))
  if starting==nil or score==nil or rounddur==nil or maxp==nil or speed==nil or duration==nil or damage==nil then return nil,'match settings scalar read failed' end
  local scoring=rq(settings+0x58); if not typed(scoring,TRAITS_SCORING_TYPE,air) then return nil,'ScoringType identity mismatch' end
  local scoringId=u32(ri(scoring+0x8C)); if scoringId==nil or scoringId>=128 then return nil,'ScoringID invalid' end
  local scoringName=tamarin_string(rq(scoring+0xD8))
  local remain=u32(ri(GAME+0x{g_remaining_match_seconds:X})); local roundremain=u32(ri(GAME+0x{g_remaining_round_seconds:X})); if remain==nil or roundremain==nil then return nil,'match timer read failed' end
  if duration==0 then
    if remain~=0 then return nil,'zero-duration mode has nonzero match countdown' end
  elseif remain>duration+6 then
    return nil,'match countdown exceeds configured duration window'
  end
  if rounddur==0 then
    if roundremain~=0 then return nil,'zero-round-duration mode has nonzero round countdown' end
  elseif roundremain>rounddur then
    return nil,'round countdown exceeds configured duration'
  end
  return {{starting_lives=starting,score_to_win=score,round_duration=rounddur,max_players=maxp,game_speed=speed,duration=duration,damage_ratio=damage,scoring_id=scoringId,scoring_name=scoringName,remaining=remain,round_remaining=roundremain}},nil
end
local function camera_projection(worldx, worldy, air)
  if not typed(CAMERA, TRAITS_CAMERA, air) or rq(CAMERA+0x80)~=GAME then return nil,nil,'camera root invalid' end
  local rect=rq(CAMERA+0x68); if not sane(rect) or rq(rect)~=air+RECTANGLE_VPTR_RVA then return nil,nil,'current camera rectangle invalid' end
  local rx,ry,rw=rd(rect+0x20),rd(rect+0x28),rd(rect+0x30); if rx==nil or ry==nil or rw==nil or rw<=0 then return nil,nil,'camera rectangle unreadable' end
  local point=rq(CAMERA+0x48); if not sane(point) or rq(point)~=air+POINT_VPTR_RVA then return nil,nil,'camera shake point invalid' end
  local sx,sy=rd(point+0x20),rd(point+0x28); local sw=rd(CAMERA+0x98); if sx==nil or sy==nil or sw==nil or sw<=0 then return nil,nil,'camera transform unreadable' end
  local scale=sw/rw
  return (worldx-rx)*scale+sx, (worldy-ry)*scale+sy, nil
end
local function combat(entity, air)
  local h=rq(entity+E_POWER_HANDLER); if not typed(h,TRAITS_HANDLER,air) then return nil,nil,nil,'combat handler invalid' end
  local itemText='Unarmed'; local itemId=nil
  local held=rq(h+0xD0)
  if held~=0 then
    if not typed(held,TRAITS_HELD,air) then return nil,nil,nil,'held item invalid' end
    local it=rq(held+0x48); if not typed(it,TRAITS_ITEM_TYPE,air) then return nil,nil,nil,'ItemType invalid' end
    itemId=u32(ri(it+0x{item_id_offset:X})); local weapon=u32(ri(it+0x24)); if itemId==nil or itemId==0 or itemId>4095 or (weapon~=0 and weapon~=1) then return nil,nil,nil,'ItemType values invalid' end
    local itemName=tamarin_string(rq(it+0x168))
    itemText=(itemName and (itemName..' (ItemID '..tostring(itemId)..')') or ('ItemID '..tostring(itemId)))..(weapon==1 and ' [weapon]' or '')
  end
  local powerText='Idle'; local powerId=nil
  local p=rq(h+0xE8)
  if p~=0 then
    if not typed(p,TRAITS_POWER,air) then return nil,nil,nil,'active Power invalid' end
    local pt=rq(p+0xE8); if not typed(pt,TRAITS_POWER_TYPE,air) then return nil,nil,nil,'PowerType invalid' end
    powerId=u32(ri(pt+0x2C)); if powerId==nil or powerId==0 then return nil,nil,nil,'PowerID invalid' end
    local powerName=tamarin_string(rq(pt+0x340))
    powerText=powerName and (powerName..' (PowerID '..tostring(powerId)..')') or ('PowerID '..tostring(powerId))
  end
  return itemText,powerText,h,nil
end

if NVD_BH_TIMER then pcall(function() NVD_BH_TIMER.destroy() end) NVD_BH_TIMER=nil end
if NVD_BH_FORM then pcall(function() NVD_BH_FORM.destroy() end) NVD_BH_FORM=nil end
local form=createForm(false)
NVD_BH_FORM=form
form.Caption='Brawlhalla Read-Only Live State - generated by dumper'
form.Width=1180; form.Height=960; form.Position='poScreenCenter'
local labels={{}}
local function mk(y, text)
  local l=createLabel(form); l.Left=16; l.Top=y; l.Width=1120; l.Caption=text; table.insert(labels,l); return l
end
local status=mk(16,'Status: initializing')
local entityLine=mk(48,'Local Entity: --')
local idLine=mk(72,'Entity / Team: --')
local damageLine=mk(96,'Damage: --')
local worldLine=mk(120,'World X/Y: --')
local screenLine=mk(144,'Screen X/Y: --')
local velocityLine=mk(168,'Velocity X/Y: --')
local facingLine=mk(192,'Facing / Ground: --')
local jumpLine=mk(216,'Air jumps: --')
local dodgeLine=mk(240,'Dodge: --')
local stateLine=mk(264,'State / Stunned: --')
local livesLine=mk(288,'Deaths / Lives: --')
local matchModeLine=mk(320,'Match Mode: --')
local matchRulesLine=mk(344,'Match Rules: --')
local matchTimerLine=mk(368,'Match Timer: --')
local itemLine=mk(400,'Held Item: --')
local powerLine=mk(424,'Active Power: --')
local actionLine=mk(448,'Action State: --')
local castLine=mk(472,'Active Cast: --')
local powerMetaLine=mk(496,'Power Semantics: --')
local powerTimingLine=mk(520,'Power Timing: --')
local powerCollisionLine=mk(544,'Power Collision: --')
local powerWorldLine=mk(568,'Power World: --')
local powerPropagationLine=mk(592,'Power Propagation: --')
local backgroundPropagationLine=mk(616,'BG Propagation: --')
local recoveryLine=mk(640,'Recovery: --')
local clockLine=mk(664,'Simulation Clock: --')
local inputLine=mk(688,'Input Mask: --')
local inputSourceLine=mk(712,'Input Source: --')
local inputTimingLine=mk(736,'Input Timing: --')
local inputKeyboardLine=mk(760,'Keyboard Raw: --')
local powerHitLine=mk(784,'Power Hit: --')
local detailLine=mk(816,'Validation: --')
local epochLine=mk(840,'Epoch: PID {expected_pid} (auto-rebind enabled)')
local modeLine=mk(864,'Mode: READ ONLY / no write or freeze code')

local function invalidate(reason)
  status.Caption='Status: INVALID / FAIL-CLOSED'
  detailLine.Caption='Validation: '..tostring(reason)
  entityLine.Caption='Local Entity: --'; idLine.Caption='Entity / Team: --'; damageLine.Caption='Damage: --'; worldLine.Caption='World X/Y: --'; screenLine.Caption='Screen X/Y: --'; velocityLine.Caption='Velocity X/Y: --'; facingLine.Caption='Facing / Ground: --'; jumpLine.Caption='Air jumps: --'; dodgeLine.Caption='Dodge: --'; stateLine.Caption='State / Stunned: --'; livesLine.Caption='Deaths / Lives: --'; matchModeLine.Caption='Match Mode: --'; matchRulesLine.Caption='Match Rules: --'; matchTimerLine.Caption='Match Timer: --'; itemLine.Caption='Held Item: --'; powerLine.Caption='Active Power: --'; actionLine.Caption='Action State: --'; castLine.Caption='Active Cast: --'; powerMetaLine.Caption='Power Semantics: --'; powerTimingLine.Caption='Power Timing: --'; powerCollisionLine.Caption='Power Collision: --'; powerWorldLine.Caption='Power World: --'; powerPropagationLine.Caption='Power Propagation: --'; backgroundPropagationLine.Caption='BG Propagation: --'; recoveryLine.Caption='Recovery: --'; clockLine.Caption='Simulation Clock: --'; inputLine.Caption='Input Mask: --'; inputSourceLine.Caption='Input Source: --'; inputTimingLine.Caption='Input Timing: --'; inputKeyboardLine.Caption='Keyboard Raw: --'; powerHitLine.Caption='Power Hit: --'
end

local rebindInFlight=false
local rebindStartedAt=0
local rebindLaunchAttempts=0
local rebindWorkerDone=false
local rebindWorkerExit=nil
local rebindWorkerError=nil
local function startRebind(pid)
  if rebindInFlight then return end
  if rebindLaunchAttempts>=1 then
    invalidate('automatic rebind already attempted; remaining fail-closed')
    return
  end
  rebindLaunchAttempts=rebindLaunchAttempts+1
  rebindInFlight=true
  rebindStartedAt=getTickCount()
  pcall(os.remove, REBIND_DONE)
  pcall(os.remove, REBIND_TABLE)
  status.Caption='Status: REBINDING NEW PROCESS EPOCH'
  detailLine.Caption='Validation: detected PID '..tostring(pid)..'; rebuilding semantic roots'
  rebindWorkerDone=false
  rebindWorkerExit=nil
  rebindWorkerError=nil
  local ok,worker=pcall(createThread,function(t)
    local okRun,out,code=pcall(function()
      return runCommand(DUMPER_EXE,{{'ce-rebind','--out-dir',REBIND_DIR,'--pool-index','{gameplay_pool_index}','--max-scan-mib','1024','--pretty'}},DUMPER_WORKDIR)
    end)
    if okRun then
      rebindWorkerExit=code
    else
      rebindWorkerError=tostring(out)
    end
    rebindWorkerDone=true
  end)
  if not ok or worker==nil then
    rebindInFlight=false
    invalidate('failed to launch dumper ce-rebind worker')
    return
  end
end

local function pollRebind()
  if not rebindInFlight then return false end
  if fileExists(REBIND_DONE) then
    if not fileExists(REBIND_TABLE) then
      rebindInFlight=false
      invalidate('dumper rebind completed without a validated table')
      return true
    end
    status.Caption='Status: REBIND COMPLETE / LOADING NEW TABLE'
    detailLine.Caption='Validation: fresh epoch passed dumper semantic gates'
    local stream=createMemoryStream()
    local ok,err=pcall(function()
      stream.loadFromFile(REBIND_TABLE)
      stream.Position=0
      loadTable(stream,false,true)
    end)
    pcall(function() stream.destroy() end)
    if not ok then
      rebindInFlight=false
      invalidate('fresh table load failed: '..tostring(err))
    end
    return true
  end
  if rebindWorkerDone and not fileExists(REBIND_DONE) then
    rebindInFlight=false
    if rebindWorkerError~=nil then
      invalidate('dumper rebind worker error: '..rebindWorkerError)
    else
      invalidate('dumper rebind exited without validated run report; exit='..tostring(rebindWorkerExit))
    end
    return true
  end
  if getTickCount()-rebindStartedAt > 120000 then
    rebindInFlight=false
    invalidate('dumper rebind timed out or failed closed')
    return true
  end
  status.Caption='Status: REBINDING NEW PROCESS EPOCH'
  return true
end

local function tick()
  if pollRebind() then return end
  local pid=getProcessIDFromProcessName('Brawlhalla.exe')
  if pid==nil or pid==0 then invalidate('Brawlhalla.exe not running'); return end
  if getOpenedProcessID()~=pid then pcall(openProcess,pid) end
  if pid~=EXPECTED_PID then startRebind(pid); return end
  local air=getAddressSafe(AIR_MODULE); local ok,why=build_ok(air); if not ok then invalidate(why); return end
  if not typed(GAME,TRAITS_GAME,air) then invalidate('GameType root identity mismatch'); return end
  local entity=rq(GAME+0x{g_local:X}); if not typed(entity,TRAITS_ENTITY,air) then invalidate('local Entity identity mismatch'); return end
  if rq(entity+E_GAME_BACKREF)~=GAME or not roster_contains(GAME,entity,air) then invalidate('local Entity not in authenticated roster'); return end
  local eid=u32(ri(entity+E_ENTITY_ID)); local team=u32(ri(entity+E_TEAM)); local damage=rd(entity+E_DAMAGE); if eid==nil or team==nil or damage==nil then invalidate('gameplay scalar read failed'); return end
  local wx,wy,perr=position(entity,air); if perr then invalidate(perr); return end
  local sx,sy,cerr=camera_projection(wx,wy,air); if cerr then invalidate(cerr); return end
  local item,power,_,comerr=combat(entity,air); if comerr then invalidate(comerr); return end
  local pmeta,pmerr=active_power_semantics(entity,air)
  local move,merr=movement(entity,air); if merr then invalidate(merr); return end
  local action,aerr=action_state(entity,air); if aerr then invalidate(aerr); return end
  local estatus,serr=entity_status(entity,air); if serr then invalidate(serr); return end
  local recovery,rerr=recovery_state(entity,air,estatus,action,move); if rerr then invalidate(rerr); return end
  local mctx,mctxerr=match_context(air); if mctxerr then invalidate(mctxerr); return end
  local input,ierr=input_state(entity,air); if ierr then invalidate(ierr); return end
  if pmerr then
    status.Caption='Status: PARTIAL / core valid; power semantics unavailable'
    detailLine.Caption='Validation: core snapshot OK; Power Semantics: '..tostring(pmerr)
  else
    status.Caption='Status: VALID / soft-healed current epoch'
    detailLine.Caption='Validation: build + roots + roster + combat + movement + action + status + recovery + match context OK'
  end
  entityLine.Caption=string.format('Local Entity: 0x%X',entity)
  idLine.Caption=string.format('Entity ID: %d    Team: %d',eid,team)
  damageLine.Caption=string.format('Damage: %.3f',damage)
  worldLine.Caption=string.format('World X/Y: %.3f / %.3f',wx,wy)
  screenLine.Caption=string.format('Screen X/Y: %.3f / %.3f',sx,sy)
  velocityLine.Caption=string.format('Velocity X/Y: %.3f / %.3f',move.vx,move.vy)
  facingLine.Caption='Facing: '..(move.facing_left and 'left' or 'right')..'    '..(move.grounded and 'Grounded' or 'Airborne')
  jumpLine.Caption='Air jumps used: '..tostring(move.jumps)..' / 2'
  if move.dodge then
    dodgeLine.Caption='Dodge: ACTIVE '..tostring(move.dodge_dir)..'  type='..tostring(move.dodge_type or '?')
  else
    dodgeLine.Caption='Dodge: idle'
  end
  stateLine.Caption='State ID: '..tostring(estatus.state_id)..'    Stunned: '..(estatus.stunned and 'yes' or 'no')
  if estatus.starting_lives>0 then
    livesLine.Caption='Deaths: '..tostring(estatus.deaths)..'    Lives: '..tostring(estatus.lives_remaining)..' / '..tostring(estatus.starting_lives)
  else
    livesLine.Caption='Deaths: '..tostring(estatus.deaths)..'    Lives: N/A (configured 0)'
  end
  matchModeLine.Caption='Match Mode: '..(mctx.scoring_name and (mctx.scoring_name..' (ScoringID '..tostring(mctx.scoring_id)..')') or ('ScoringID '..tostring(mctx.scoring_id)))..'    MaxPlayers: '..tostring(mctx.max_players)
  matchRulesLine.Caption='Match Rules: ScoreToWin '..tostring(mctx.score_to_win)..'    Duration '..tostring(mctx.duration)..'s    Round '..tostring(mctx.round_duration)..'s    Speed '..tostring(mctx.game_speed)..'%    DamageRatio '..tostring(mctx.damage_ratio)..'%'
  matchTimerLine.Caption='Match Timer: '..tostring(mctx.remaining)..'s remaining    Round: '..tostring(mctx.round_remaining)..'s'
  itemLine.Caption='Held Item: '..item
  powerLine.Caption='Active Power: '..power
  local tags={{}}
  if action.dashing then table.insert(tags,'dash') end
  if action.post_dash then table.insert(tags,'post-dash') end
  if action.dash_running then table.insert(tags,'dash-run') end
  if action.dash_jumping then table.insert(tags,'dash-jump') end
  if action.fast_falling then table.insert(tags,'fast-fall') end
  if action.wall_sliding then table.insert(tags,'wall-slide') end
  if #tags==0 then table.insert(tags,'idle') end
  actionLine.Caption='Action State: '..table.concat(tags,', ')..'    DashID '..tostring(action.dash_id)..'    DodgeLocked '..(action.dodge_locked and 'yes' or 'no')
  if action.cast_index~=nil then
    castLine.Caption='Active Cast: index '..tostring(action.cast_index)..'    GCd '..(action.gcd and 'yes' or 'no')
  else
    castLine.Caption='Active Cast: idle'
  end
  if pmerr then
    powerMetaLine.Caption='Power Semantics: unavailable ('..tostring(pmerr)..')'
    powerHitLine.Caption='Power Hit: unavailable'
    powerTimingLine.Caption='Power Timing: unavailable'
    powerCollisionLine.Caption='Power Collision: unavailable'
    powerWorldLine.Caption='Power World: unavailable'
    powerPropagationLine.Caption='Power Propagation: unavailable'
    backgroundPropagationLine.Caption='BG Propagation: unavailable'
  elseif pmeta.active then
    powerMetaLine.Caption='Power Semantics: SourcePowerID '..tostring(pmeta.source_power_id)..'    Damages '..(pmeta.damages and 'yes' or 'no')
    if pmeta.hit_parameters then
      local hp=pmeta.hit_parameters
      powerHitLine.Caption='Power Hit: cast '..tostring(hp.cast_index)..'  damage '..string.format('%.3f',hp.base_damage)..'  var/fixed '..tostring(hp.variable_impulse)..'/'..tostring(hp.fixed_impulse)..'  offset ('..tostring(hp.impulse_offset_x)..','..tostring(hp.impulse_offset_y)..')  stun '..tostring(hp.fixed_stun_frames)..'f/'..tostring(hp.fixed_stun_ms)..'ms  cooldown '..tostring(hp.on_hit_cooldown_frames)..'f'
    else
      powerHitLine.Caption='Power Hit: unavailable ('..tostring(pmeta.hit_parameters_error or 'current-cast fields unreadable')..')'
    end
    if pmeta.timing then
      local t=pmeta.timing
      local endText=t.end_in~=nil and (tostring(t.end_frame)..' ('..tostring(t.end_in)..'f)') or 'n/a'
      powerTimingLine.Caption='Power Timing: frame '..tostring(t.current_frame)..'    start '..tostring(t.start_frame)..'    elapsed '..tostring(t.elapsed)..'f    next '..tostring(t.next_cast_frame)..' ('..tostring(t.next_in)..'f)    end '..endText
    else
      powerTimingLine.Caption='Power Timing: preinitializing / unavailable'
    end
    if pmeta.collision_geometry then
      local g=pmeta.collision_geometry; local parts={{}}
      local shown=math.min(#g.items,4)
      for i=1,shown do local x=g.items[i]; table.insert(parts,'#'..tostring(x.slot)..' C('..tostring(x.cx)..','..tostring(x.cy)..') R('..tostring(x.rx)..','..tostring(x.ry)..')') end
      if #g.items>shown then table.insert(parts,'+'..tostring(#g.items-shown)..' more') end
      local fireText=pmeta.cast_fire_complete==nil and '?' or (pmeta.cast_fire_complete and 'yes' or 'no')
      powerCollisionLine.Caption='Power Collision: FireComplete '..fireText..'    AoE x'..tostring(g.count)..'    '..table.concat(parts,' | ')
    else
      powerCollisionLine.Caption='Power Collision: unavailable ('..tostring(pmeta.collision_error or 'fire/geometry unreadable')..')'
    end
    if pmeta.world_collision_geometry then
      local w=pmeta.world_collision_geometry; local parts={{}}; local shown=math.min(#w.items,4)
      for i=1,shown do local x=w.items[i]; table.insert(parts,'#'..tostring(x.slot)..' C('..string.format('%.3f',x.x)..','..string.format('%.3f',x.y)..') R('..tostring(x.rx)..','..tostring(x.ry)..')') end
      if #w.items>shown then table.insert(parts,'+'..tostring(#w.items-shown)..' more') end
      local facing=w.facing_left and 'L' or 'R'
      local suffix=#parts>0 and table.concat(parts,' | ') or '(anchor only / no queried slots)'
      powerWorldLine.Caption='Power World: A3W '..tostring(w.target_method)..' '..w.anchor_family..' origin ('..string.format('%.3f',w.origin_x)..','..string.format('%.3f',w.origin_y)..') facing '..facing..'    '..suffix
    else
      powerWorldLine.Caption='Power World: unavailable ('..tostring(pmeta.world_collision_error or 'anchor/geometry unreadable')..')'
    end
    local function yn(v) if v==nil then return '?' end return v and 'yes' or 'no' end
    local function pointText(v) if v==nil then return 'n/a' end return '('..string.format('%.3f',v.x)..','..string.format('%.3f',v.y)..')' end
    if pmeta.propagation then
      local pr=pmeta.propagation
      powerPropagationLine.Caption='Power Propagation: 23R '..pointText(pr.initial)..'  M5t '..pointText(pr.target)..'  CollisionTarget '..yn(pr.use_collision_as_target_pos)..'  TargetAsSource '..yn(pr.combo_use_target_as_source)..'  SameSource '..yn(pr.combo_use_same_source_pos)..'  SameTarget '..tostring(pr.combo_use_same_target_pos_mode)..'  MirrorImpulse '..yn(pr.mirror_impulse_offset)..'  MirrorCenter '..tostring(pr.mirror_offset_center)..'  ForceFacing '..tostring(pr.force_power_facing)
      if pmeta.background_propagation then
        local bg=pmeta.background_propagation; local bp=bg.propagation
        local name=bg.power_name or ('PowerID '..tostring(bg.power_id))
        backgroundPropagationLine.Caption='BG Propagation: #'..tostring(bg.vector_index)..' '..name..' (PowerID '..tostring(bg.power_id)..')  CollisionTarget '..yn(bp.use_collision_as_target_pos)..'  TargetAsSource '..yn(bp.combo_use_target_as_source)..'  SameSource '..yn(bp.combo_use_same_source_pos)..'  SameTarget '..tostring(bp.combo_use_same_target_pos_mode)..'  MirrorImpulse '..yn(bp.mirror_impulse_offset)..'  MirrorCenter '..tostring(bp.mirror_offset_center)..'  ForceFacing '..tostring(bp.force_power_facing)..'  23R '..pointText(bp.initial)..'  M5t '..pointText(bp.target)
      else
        backgroundPropagationLine.Caption='BG Propagation: none/non-default not active'
      end
    else
      powerPropagationLine.Caption='Power Propagation: unavailable ('..tostring(pmeta.propagation_error or 'propagation fields unreadable')..')'
      backgroundPropagationLine.Caption='BG Propagation: unavailable'
    end
  else
    powerMetaLine.Caption='Power Semantics: idle'
    powerHitLine.Caption='Power Hit: idle'
    powerTimingLine.Caption='Power Timing: idle'
    powerCollisionLine.Caption='Power Collision: idle'
    powerWorldLine.Caption='Power World: idle'
    powerPropagationLine.Caption='Power Propagation: idle'
    backgroundPropagationLine.Caption='BG Propagation: idle'
  end
  local reasonText=#recovery.reasons>0 and table.concat(recovery.reasons,', ') or 'none'
  recoveryLine.Caption='Recovery: MoveLocked '..(recovery.move_locked and 'yes' or 'no')..'    Stun '..tostring(recovery.stun_remaining)..'ms    Reasons '..reasonText
  clockLine.Caption='Simulation Clock: '..tostring(recovery.clock.current)..' / prev '..tostring(recovery.clock.previous)..'    '..recovery.clock.source
  if input then
    inputLine.Caption='Input Mask: '..string.format('0x%04X',input.mask)..'  committed '..string.format('0x%04X',input.committed)..'  direction '..input.directions..'  mirror '..(input.mirror_horizontal and 'yes' or 'no')
    inputSourceLine.Caption='Input Source: '..input.device_name..' ('..tostring(input.device)..')  changed '..(input.source_changed and 'yes' or 'no')..'  controller '..ptr_text(input.controller)..'  keyboard '..ptr_text(input.keyboard)..'  gamepad '..ptr_text(input.gamepad)
    inputTimingLine.Caption='Input Timing: direction '..tostring(input.direction_tick)..'  action '..tostring(input.action_tick)..'  raw-keyboard '..ptr_text(input.raw_keyboard)..'  replay '..ptr_text(input.replay_device)
    if input.keyboard_status=='validated_current_build_standard_keyboard' then
      inputKeyboardLine.Caption='Keyboard Raw: E50 '..string.format('0x%08X',input.keyboard_down_mask)..'  Q4u '..string.format('0x%08X',input.keyboard_action_mask)..'  '..ptr_text(input.keyboard)
    else
      inputKeyboardLine.Caption='Keyboard Raw: unavailable'
    end
  else
    inputLine.Caption='Input Mask: unavailable (pre-Phase 4P manifest)'
    inputSourceLine.Caption='Input Source: unavailable'
    inputTimingLine.Caption='Input Timing: unavailable'
    inputKeyboardLine.Caption='Keyboard Raw: unavailable'
  end
end
local timer=createTimer(form,false); NVD_BH_TIMER=timer; timer.Interval=100; timer.OnTimer=function() pcall(tick) end; timer.Enabled=true
pcall(tick)
form.show()
"#
    );

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<CheatTable CheatEngineTableVersion=\"45\">\n  <CheatEntries/>\n  <UserdefinedSymbols/>\n  <LuaScript><![CDATA[\n{lua}\n]]></LuaScript>\n</CheatTable>\n"
    );
    enforce_read_only_ct(&lua, &xml)?;
    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&args.out, xml)?;
    println!(
        "generate-ce-table: read_only=true soft_healing=current_epoch -> {}",
        args.out.display()
    );
    Ok(())
}

#[cfg(test)]
mod ct_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "brawlhalla_dumper_{name}_{}_{}",
            std::process::id(),
            nonce
        ))
    }

    #[test]
    fn generate_ct_emits_read_only_dashboard() {
        let out = temp_path("readonly.ct");
        generate_ct(&GenerateCeTableArgs {
            manifest: PathBuf::from("tests/fixtures/ce_semantic_manifest.json"),
            out: out.clone(),
        })
        .unwrap();
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(text.contains("<CheatTable CheatEngineTableVersion=\"45\">"));
        assert!(text.contains("Status: VALID / soft-healed current epoch"));
        assert!(text.contains("Status: PARTIAL / core valid; power semantics unavailable"));
        assert!(text.contains("Power Semantics: unavailable ("));
        assert!(text.contains("len>4096"));
        assert!(text.contains("if cast<len then"));
        assert!(text.contains("damages=fallback~=0"));
        assert!(!text.contains("local idx=cast<len and cast or 0"));
        assert!(text.contains("Velocity X/Y: --"));
        assert!(text.contains("Air jumps: --"));
        assert!(text.contains("Dodge: --"));
        assert!(text.contains("State / Stunned: --"));
        assert!(text.contains("Deaths / Lives: --"));
        assert!(text.contains("Match Mode: --"));
        assert!(text.contains("Action State: --"));
        assert!(text.contains("Active Cast: --"));
        assert!(text.contains("Power Semantics: --"));
        assert!(text.contains("Power Hit: --"));
        assert!(text.contains("local function power_hit_parameters(pt,cast,air)"));
        assert!(text.contains("local hitParams,hitErr=power_hit_parameters(pt,cast,air)"));
        assert!(text.contains("if v~=v then return nil,nil end"));
        assert!(text.contains("PostHitDamageMultiplier"));
        assert!(text.contains("Power Timing: --"));
        assert!(text.contains("Power Collision: --"));
        assert!(text.contains("Power World: --"));
        assert!(text.contains("Power Propagation: --"));
        assert!(text.contains("BG Propagation: --"));
        assert!(text.contains("TargetAsSource"));
        assert!(text.contains("SameTarget"));
        assert!(text.contains("background Power vector identity invalid"));
        assert!(text.contains("optional_power_point(p,0xD8"));
        assert!(text.contains("pt+0x68"));
        assert!(text.contains("pt+0xC4"));
        assert!(text.contains("pt+0x1AC"));
        assert!(text.contains("pt+0x1B4"));
        assert!(text.contains("pt+0x254"));
        assert!(text.contains("pt+0x294"));
        assert!(text.contains("local function i32(v)"));
        assert!(text.contains("mirrorCenter=i32(ri(pt+0x254))"));
        assert!(text.contains("forceFacing=i32(ri(pt+0x294))"));
        assert!(text.contains("pt+0x2B4"));
        assert!(
            text.contains("validated_current_build_m5t_world_collision_geometry")
                || text.contains("world_collision_geometry")
        );
        assert!(text.contains("p+0xC8"));
        assert!(text.contains("entity+E_COLLISION_X"));
        assert!(text.contains("entity+E_COLLISION_Y"));
        assert!(text.contains("POINT_VPTR_RVA = 0xEDF4D8"));
        assert!(text.contains("unsupported anchor family A3W"));
        assert!(text.contains("INT_VECTOR_VPTR_RVA = 0xD65270"));
        assert!(text.contains("ARRAY_OBJECT_VPTR_RVA = 0xD62EB0"));
        assert!(text.contains("p+0x50"));
        assert!(text.contains("pt+0x4A0"));
        assert!(text.contains("pt+0x358"));
        assert!(text.contains("pt+0x350"));
        assert!(text.contains("pt+0x518"));
        assert!(text.contains("pt+0x510"));
        assert!(text.contains("p+0x74"));
        assert!(text.contains("p+0xA0"));
        assert!(text.contains("p+0x7C"));
        assert!(text.contains("Recovery: --"));
        assert!(text.contains("Simulation Clock: --"));
        assert!(text.contains("SourcePowerID"));
        assert!(text.contains("MoveLocked"));
        assert!(text.contains("Match Rules: --"));
        assert!(text.contains("Match Timer: --"));
        assert!(text.contains("ScoringType identity mismatch"));
        assert!(text.contains("GameStats identity mismatch"));
        assert!(text.contains("GameSettings identity mismatch"));
        assert!(text.contains("decode_h3w_bool") || text.contains("h3w_bool"));
        assert!(text.contains("readQword"));
        assert!(!text.to_ascii_lowercase().contains("writeinteger("));
        assert!(!text.to_ascii_lowercase().contains("autoassemble("));
        assert!(!text.contains("<CheatEntry>"));
        let _ = fs::remove_file(out);
    }

    #[test]
    fn generate_ct_phase4p_input_dashboard_is_capability_gated() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        manifest["symbols"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "local.input_mask",
                "group": "Input",
                "value_type": "u32",
                "access": "read_only",
                "root": "LocalEntity",
                "steps": [
                    {"op": "field_typed", "value": "0x380:_-c1J"},
                    {"op": "field", "value": "0x54"}
                ],
                "validation": ["current-build InputController identity"],
                "live_proof": "confirmed_live_phase4p_current_build_input_state"
            }));
        manifest
            .pointer_mut("/epoch_evidence/type_traits")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(serde_json::json!({
                "epoch_traits_address": "0x000004A183000008",
                "instance_size": "0xA8",
                "qname": "_-c1J"
            }));
        manifest
            .pointer_mut("/epoch_evidence/type_traits")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(serde_json::json!({
                "epoch_traits_address": "0x000004A183000010",
                "instance_size": "0x78",
                "qname": "_-t3B"
            }));

        let manifest_path = temp_path("phase4p_manifest.json");
        let out = temp_path("phase4p.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap();

        let text = fs::read_to_string(&out).unwrap();
        assert!(text.contains("local HAS_INPUT = true"));
        assert!(text.contains("local TRAITS_INPUT = 0x000004A183000008"));
        assert!(text.contains("local TRAITS_KEYBOARD = 0x000004A183000010"));
        assert!(text.contains("local.input_mask"));
        assert!(text.contains("local.input_keyboard_down_mask"));
        assert!(text.contains("local.input_keyboard_action_mask"));
        assert!(text.contains("local.input_controller_ptr"));
        assert!(text.contains("local function input_state(entity, air)"));
        assert!(text.contains("local ic=rq(entity+E_INPUT)"));
        assert!(text.contains("mask>0x3FFF"));
        assert!(text.contains("Input Mask: --"));
        assert!(text.contains("Input Source: --"));
        assert!(text.contains("Input Timing: --"));
        assert!(text.contains("Keyboard Raw: --"));
        assert!(text.contains("keyboard+0x48"));
        assert!(text.contains("keyboard+0x4C"));
        assert!(text.contains("standard keyboard InputController backref mismatch"));
        assert!(text.contains("standard keyboard GameType backref mismatch"));
        assert!(text.contains("InputController Entity backref mismatch"));
        assert!(text.contains("InputController GameType backref mismatch"));
        assert!(!text.to_ascii_lowercase().contains("writeinteger("));
        assert!(!text.to_ascii_lowercase().contains("autoassemble("));
        let _ = fs::remove_file(manifest_path);
        let _ = fs::remove_file(out);
    }

    #[test]
    fn generate_ct_phase4p_input_symbol_requires_traits_evidence() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        manifest["symbols"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "local.input_mask",
                "group": "Input",
                "value_type": "u32",
                "access": "read_only",
                "root": "LocalEntity",
                "steps": [{"op": "field", "value": "0x54"}],
                "validation": ["test"],
                "live_proof": "test"
            }));
        let manifest_path = temp_path("phase4p_missing_traits.json");
        let out = temp_path("phase4p_missing_traits.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        let err = generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains("manifest missing epoch Traits evidence for _-c1J"));
        assert!(!out.exists());
        let _ = fs::remove_file(manifest_path);
    }

    #[test]
    fn generate_ct_phase4p_input_symbol_requires_keyboard_traits_evidence() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        manifest["symbols"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "local.input_mask",
                "group": "Input",
                "value_type": "u32",
                "access": "read_only",
                "root": "LocalEntity",
                "steps": [{"op": "field", "value": "0x54"}],
                "validation": ["test"],
                "live_proof": "test"
            }));
        manifest
            .pointer_mut("/epoch_evidence/type_traits")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(serde_json::json!({
                "epoch_traits_address": "0x000004A183000008",
                "instance_size": "0xA8",
                "qname": "_-c1J"
            }));
        let manifest_path = temp_path("phase4p_missing_keyboard_traits.json");
        let out = temp_path("phase4p_missing_keyboard_traits.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        let err = generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains("manifest missing epoch Traits evidence for _-t3B"));
        assert!(!out.exists());
        let _ = fs::remove_file(manifest_path);
    }

    #[test]
    fn generate_ct_scrambled_profile_emits_current_entity_offsets() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        manifest["gameplay_abc_sha256"] = Value::String(SCRAMBLED_GAMEPLAY_ABC_SHA256.to_string());
        manifest["entity_layout_profile"] = Value::String("scrambled_ada232".to_string());
        manifest["root_recovery"]["entity_qname"] = Value::String("_-T13".to_string());
        manifest["root_recovery"]["game_type_qname"] = Value::String("_-P1t".to_string());
        manifest["root_recovery"]["camera_qname"] = Value::String("_-H66".to_string());
        for traits in manifest["epoch_evidence"]["type_traits"]
            .as_array_mut()
            .unwrap()
        {
            if let Some(qname) = traits["qname"].as_str() {
                let replacement = match qname {
                    "_-C1c" => Some("_-T13"),
                    "_-76G" => Some("_-P1t"),
                    "_-W1X" => Some("_-H66"),
                    "_-P17" => Some("_-g4O"),
                    _ => None,
                };
                if let Some(replacement) = replacement {
                    traits["qname"] = Value::String(replacement.to_string());
                }
            }
        }
        let manifest_path = temp_path("scrambled_profile_manifest.json");
        let out = temp_path("scrambled_profile.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap();
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.contains("local E_TEAM = 0x1B4"));
        assert!(text.contains("local E_POS_X = 0x20C"));
        assert!(text.contains("local E_ENTITY_ID = 0x268"));
        assert!(text.contains("local E_POS_Y = 0x68"));
        assert!(text.contains("local E_POS_STORE = 0x2E0"));
        assert!(text.contains("local E_STATE = 0x264"));
        assert!(text.contains("local E_INPUT = 0x388"));
        assert!(text.contains("local E_VEL_X = 0x258"));
        assert!(text.contains("local E_VEL_Y = 0x25C"));
        assert!(text.contains("local E_GAME_BACKREF = 0x518"));
        assert!(text.contains("local ic=rq(entity+E_INPUT)"));
        assert!(!text.contains("entity+0x380"));
        assert!(!text.to_ascii_lowercase().contains("writeinteger("));
        assert!(!text.to_ascii_lowercase().contains("autoassemble("));
        let _ = fs::remove_file(manifest_path);
        let _ = fs::remove_file(out);
    }

    #[test]
    fn current_build_ct_and_recipes_use_migrated_roots_and_item_id() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        let template: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/readonly_recipe_template.json"
        ))
        .unwrap();
        manifest["symbols"] = template["symbols"].clone();
        for (qname, size, address) in [
            ("_-c1J", "0xA8", "0x000004A183000008"),
            ("_-t3B", "0x78", "0x000004A183000010"),
        ] {
            manifest["epoch_evidence"]["type_traits"]
                .as_array_mut()
                .unwrap()
                .push(json!({"qname":qname,"instance_size":size,"epoch_traits_address":address}));
        }
        let profile = ce_build_profile(BUILD_25942757_GAMEPLAY_ABC_SHA256).unwrap();
        rewrite_profile_text(&mut manifest, profile);
        manifest["gameplay_abc_sha256"] = json!(BUILD_25942757_GAMEPLAY_ABC_SHA256);
        manifest["entity_layout_profile"] = json!("build_25942757");
        manifest["root_recovery"]["roster_offset"] = json!("0x598");
        manifest["root_recovery"]["local_entity_offset"] = json!("0x620");
        let symbols = manifest["symbols"].as_array_mut().unwrap();
        apply_ce_build_profile_to_symbols(symbols, profile).unwrap();
        let value = |id: &str, step: usize| {
            symbols.iter().find(|s| s["id"] == id).unwrap()["steps"][step]["value"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert_eq!(value("local.entity_ptr", 0), "0x620");
        assert_eq!(value("local.item_id", 3), "0xDC");
        assert_eq!(value("match.configured_starting_lives", 0), "0x558:_-I3W");
        assert_eq!(value("match.remaining_seconds", 0), "0x130");
        assert_eq!(value("match.round_remaining_seconds", 0), "0x190");
        let manifest_path = temp_path("current_build_manifest.json");
        let out = temp_path("current_build.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap();
        let lua = fs::read_to_string(&out).unwrap();
        for expected in [
            "game+0x598",
            "GAME+0x620",
            "GAME+0x558",
            "GAME+0x218",
            "GAME+0x214",
            "GAME+0x1A8",
            "primary and 0x16C or 0x128",
            "primary and 0x178 or 0x138",
            "it+0xDC",
            "'--pool-index','668'",
        ] {
            assert!(lua.contains(expected), "missing {expected}");
        }
        assert!(!lua.contains("GAME+0x540"));
        assert!(!lua.contains("game+0x580"));
        let _ = fs::remove_file(manifest_path);
        let _ = fs::remove_file(out);
    }

    #[test]
    fn build_8771a971_profile_pins_corrected_input_and_keyboard_classes() {
        let profile = ce_build_profile(
            crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256,
        )
        .unwrap();
        assert_eq!(profile.input_controller_qname, "_-02v");
        assert_eq!(profile.keyboard_qname, "_-x3N");
        assert_eq!(profile.game_type_qname, "_-63d");
        assert_eq!(profile.camera_qname, "_-t4Q");
        assert_eq!(profile.entity_layout.profile_name, "build_8771a971");
    }

    #[test]
    fn build_8771a971_ct_uses_derived_entity_slots_state_flags_and_pool_670() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        let template: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/readonly_recipe_template.json"
        ))
        .unwrap();
        manifest["symbols"] = template["symbols"].clone();
        for (qname, size, address) in [
            ("_-c1J", "0xA8", "0x000004A183000008"),
            ("_-t3B", "0x78", "0x000004A183000010"),
        ] {
            manifest["epoch_evidence"]["type_traits"]
                .as_array_mut()
                .unwrap()
                .push(json!({"qname":qname,"instance_size":size,"epoch_traits_address":address}));
        }
        let sha = crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256;
        let profile = ce_build_profile(sha).unwrap();
        rewrite_profile_text(&mut manifest, profile);
        manifest["gameplay_abc_sha256"] = json!(sha);
        manifest["entity_layout_profile"] = json!("build_8771a971");
        manifest["root_recovery"]["roster_offset"] = json!("0x598");
        manifest["root_recovery"]["local_entity_offset"] = json!("0x620");
        let symbols = manifest["symbols"].as_array_mut().unwrap();
        apply_ce_build_profile_to_symbols(symbols, profile).unwrap();
        let value = |id: &str, step: usize| {
            symbols.iter().find(|s| s["id"] == id).unwrap()["steps"][step]["value"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert_eq!(value("local.entity_id", 0), "0x258");
        assert_eq!(value("local.world_x", 0), "0x2E0");
        assert_eq!(value("local.world_x", 1), "Entity+0x19C");
        assert_eq!(value("local.velocity_y", 1), "Entity+0x2CC");
        assert_eq!(value("local.air_jumps_used", 0), "0x29C");
        assert_eq!(value("local.air_jumps_used", 1), "0x24");
        assert_eq!(value("local.entity_state_id", 0), "0x254");
        assert_eq!(value("local.input_mask", 0), "0x388:_-02v");
        assert!(value("match.simulation_time_ms", 0).contains("state +0x21C, secondary +0x218"));
        let manifest_path = temp_path("build_8771a971_manifest.json");
        let out = temp_path("build_8771a971.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap();
        let lua = fs::read_to_string(&out).unwrap();
        for expected in [
            "local E_TEAM = 0x198",
            "local E_POS_X = 0x19C",
            "local E_ENTITY_ID = 0x258",
            "local E_POS_Y = 0x3C",
            "local E_POS_STORE = 0x2E0",
            "local E_STATE = 0x254",
            "local E_VEL_X = 0x15C",
            "local E_VEL_Y = 0x2CC",
            "local E_AIR_JUMP_KEY = 0x24",
            "local E_AIR_JUMPS = 0x29C",
            "local E_INPUT = 0x388",
            "local E_GAME_BACKREF = 0x518",
            "GAME+0x21C",
            "GAME+0x218",
            "'--pool-index','670'",
        ] {
            assert!(lua.contains(expected), "missing {expected}");
        }
        assert!(!lua.contains("local E_POS_STORE = 0x430"));
        assert!(!lua.contains("'--pool-index','668'"));
        assert!(!lua.to_ascii_lowercase().contains("writeinteger("));
        let _ = fs::remove_file(manifest_path);
        let _ = fs::remove_file(out);
    }

    #[test]
    fn generate_ct_rejects_wrong_air_build() {
        let mut manifest: Value = serde_json::from_str(
            &fs::read_to_string("tests/fixtures/ce_semantic_manifest.json").unwrap(),
        )
        .unwrap();
        manifest["air_sha256"] = Value::String("0".repeat(64));
        let manifest_path = temp_path("wrong_build.json");
        let out = temp_path("wrong_build.ct");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        let err = generate_ct(&GenerateCeTableArgs {
            manifest: manifest_path.clone(),
            out: out.clone(),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains("not the pinned current build"));
        assert!(!out.exists());
        let _ = fs::remove_file(manifest_path);
    }

    #[test]
    fn read_only_guard_rejects_ce_write_api() {
        let err = enforce_read_only_ct("writeInteger(0x1234, 1)", "<CheatTable/>").unwrap_err();
        assert!(err.contains("forbidden mutation/debug API"));
    }
}
