//! Phase 6A operator workflow shell.
//!
//! This module wraps the frozen Phase 5 self-healing dumper without changing
//! its runtime semantics. `operator status` performs a cheap current-build
//! fingerprint and summarizes the last Phase 5 result; `operator dump` calls
//! Phase 5 and then emits the same concise operator status.

use crate::phase5::{self, SelfHealDumpArgs};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct OperatorStatusArgs {
    pub out_dir: PathBuf,
    pub pretty: bool,
}

#[derive(Debug, Clone)]
pub struct OperatorDumpArgs {
    pub out_dir: PathBuf,
    pub pool_index: u32,
    pub max_scan_mib: u64,
    pub pretty: bool,
}

fn read_json(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn operator_state(profile: &str, phase5_status: Option<&str>) -> &'static str {
    if profile != "exact_known_build" {
        return "DRIFTED";
    }
    match phase5_status {
        Some("pass") => "READY",
        Some("waiting_for_active_gameplay") | None => "WAITING",
        Some(_) => "ATTENTION",
    }
}

pub fn status(args: &OperatorStatusArgs) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(&args.out_dir)?;
    let started = Instant::now();
    let exe = std::env::current_exe()?;
    let fp_path = args.out_dir.join("operator_current_fingerprint.json");
    let mut child_args = vec![
        "live".to_string(),
        "fingerprint".to_string(),
        "--out".to_string(),
        fp_path.to_string_lossy().into_owned(),
    ];
    if args.pretty {
        child_args.push("--pretty".into());
    }
    let status = Command::new(&exe).args(&child_args).status()?;
    if !status.success() {
        let doc = serde_json::json!({
            "schema_version": "1",
            "kind": "phase6a_operator_status",
            "state": "GAME_NOT_AVAILABLE",
            "read_only": true,
            "elapsed_ms": started.elapsed().as_millis(),
            "current_build": null,
            "last_phase5": null,
        });
        let out = args.out_dir.join("operator_status.json");
        fs::write(&out, serde_json::to_vec_pretty(&doc)?)?;
        println!("operator status: GAME_NOT_AVAILABLE -> {}", out.display());
        return Ok(());
    }

    let fp = read_json(&fp_path)?;
    let profile = fp
        .get("anchor_profile_status")
        .and_then(Value::as_str)
        .unwrap_or("unknown_build");
    let phase5_path = args.out_dir.join("phase5_run.json");
    let phase5 = if phase5_path.is_file() {
        Some(read_json(&phase5_path)?)
    } else {
        None
    };
    let phase5_status = phase5
        .as_ref()
        .and_then(|v| v.get("status"))
        .and_then(Value::as_str);
    let state = operator_state(profile, phase5_status);
    let doc = serde_json::json!({
        "schema_version": "1",
        "kind": "phase6a_operator_status",
        "state": state,
        "read_only": true,
        "elapsed_ms": started.elapsed().as_millis(),
        "current_build": {
            "profile": profile,
            "pid": fp.pointer("/process/pid"),
            "start_time": fp.pointer("/process/start_time"),
            "exe_sha256": fp.pointer("/process/exe_sha256"),
            "air_sha256": fp.pointer("/air/sha256"),
        },
        "last_phase5": phase5.as_ref().map(|v| serde_json::json!({
            "verdict": v.get("verdict"),
            "status": v.get("status"),
            "discovery_mode": v.get("discovery_mode"),
            "elapsed_ms": v.get("elapsed_ms"),
            "cache": v.get("cache"),
            "publication": v.get("publication"),
            "runtime_class_count": v.pointer("/acceptance/runtime_class_count"),
            "semantic_bridge_mappings": v.pointer("/acceptance/semantic_bridge_mappings"),
        })),
        "paths": {
            "phase5_run": if phase5_path.is_file() { Some(phase5_path) } else { None },
            "current_fingerprint": fp_path,
        }
    });
    let out = args.out_dir.join("operator_status.json");
    fs::write(&out, serde_json::to_vec_pretty(&doc)?)?;
    println!(
        "operator status: {} build={} phase5={} -> {}",
        state,
        profile,
        phase5_status.unwrap_or("not_run"),
        out.display()
    );
    Ok(())
}

pub fn dump(args: &OperatorDumpArgs) -> Result<(), Box<dyn std::error::Error>> {
    phase5::run(&SelfHealDumpArgs {
        out_dir: args.out_dir.clone(),
        pool_index: args.pool_index,
        max_scan_mib: args.max_scan_mib,
        pretty: args.pretty,
    })?;
    status(&OperatorStatusArgs {
        out_dir: args.out_dir.clone(),
        pretty: args.pretty,
    })
}

#[cfg(test)]
mod tests {
    use super::operator_state;

    #[test]
    fn operator_state_is_truthful() {
        assert_eq!(operator_state("unknown_build", None), "DRIFTED");
        assert_eq!(operator_state("exact_known_build", None), "WAITING");
        assert_eq!(
            operator_state("exact_known_build", Some("waiting_for_active_gameplay")),
            "WAITING"
        );
        assert_eq!(operator_state("exact_known_build", Some("pass")), "READY");
        assert_eq!(
            operator_state("exact_known_build", Some("other")),
            "ATTENTION"
        );
    }
}
