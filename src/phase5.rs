//! Phase 5 one-command self-healing runtime dump acceptance layer.
//!
//! Reuses the proven Phase 4D read-only rebind pipeline, then verifies that the
//! live build is recognized, all required artifacts were produced, semantic
//! output is populated, and the generated CE table remains observation-only.

use crate::ce_rebind::{self, CeRebindArgs};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct SelfHealDumpArgs {
    pub out_dir: PathBuf,
    pub pool_index: u32,
    pub max_scan_mib: u64,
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

fn require_file(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !path.is_file() {
        return Err(format!("required Phase 5 artifact missing: {}", path.display()).into());
    }
    Ok(())
}

fn count_token(haystack: &str, needle: &str) -> usize {
    haystack.match_indices(needle).count()
}

fn path_arg(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn run_child(exe: &Path, args: &[String]) -> Result<bool, Box<dyn std::error::Error>> {
    Ok(Command::new(exe).args(args).status()?.success())
}

fn same_epoch_and_build(saved: &Value, current: &Value) -> bool {
    saved.pointer("/process/pid") == current.pointer("/process/pid")
        && saved.pointer("/process/start_time") == current.pointer("/process/start_time")
        && saved.pointer("/process/exe_sha256") == current.pointer("/process/exe_sha256")
        && saved.pointer("/air/sha256") == current.pointer("/air/sha256")
        && current.get("anchor_profile_status").and_then(Value::as_str) == Some("exact_known_build")
}
const CACHE_SCHEMA_VERSION: &str = "1";

fn cache_artifacts(out_dir: &Path) -> [(&'static str, PathBuf); 6] {
    [
        ("fingerprint", out_dir.join("fingerprint.json")),
        ("runtime_classes", out_dir.join("runtime_classes.json")),
        ("gameplay_abc", out_dir.join("gameplay.abc")),
        ("abc_analysis", out_dir.join("abc_analysis.json")),
        ("bridge", out_dir.join("bridge.json")),
        ("instances", out_dir.join("instances.json")),
    ]
}

fn write_cache_state(out_dir: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut hashes = serde_json::Map::new();
    for (name, path) in cache_artifacts(out_dir) {
        require_file(&path)?;
        hashes.insert(name.into(), Value::String(sha256_file(&path)?));
    }
    let fp = read_json(&out_dir.join("fingerprint.json"))?;
    let state = serde_json::json!({
        "schema_version": CACHE_SCHEMA_VERSION,
        "kind": "phase5_runtime_cache",
        "process_epoch": {
            "pid": fp.pointer("/process/pid"),
            "start_time": fp.pointer("/process/start_time"),
        },
        "build": {
            "exe_sha256": fp.pointer("/process/exe_sha256"),
            "air_sha256": fp.pointer("/air/sha256"),
            "anchor_profile_status": fp.get("anchor_profile_status"),
        },
        "hashes": hashes,
    });
    let path = out_dir.join("cache_state.json");
    fs::write(&path, serde_json::to_vec_pretty(&state)?)?;
    Ok(path)
}

fn validate_cache_state(out_dir: &Path) -> Result<(bool, String), Box<dyn std::error::Error>> {
    let state_path = out_dir.join("cache_state.json");
    if !state_path.is_file() {
        return Ok((false, "cache_state_missing".into()));
    }
    let state = read_json(&state_path)?;
    if state.get("schema_version").and_then(Value::as_str) != Some(CACHE_SCHEMA_VERSION) {
        return Ok((false, "cache_schema_mismatch".into()));
    }
    if state.get("kind").and_then(Value::as_str) != Some("phase5_runtime_cache") {
        return Ok((false, "cache_kind_mismatch".into()));
    }
    for (name, path) in cache_artifacts(out_dir) {
        if !path.is_file() {
            return Ok((false, format!("cache_artifact_missing:{name}")));
        }
        let expected = state
            .pointer(&format!("/hashes/{name}"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if expected.is_empty() || !sha256_file(&path)?.eq_ignore_ascii_case(expected) {
            return Ok((false, format!("cache_hash_mismatch:{name}")));
        }
    }
    Ok((true, "cache_integrity_valid".into()))
}
pub fn run(args: &SelfHealDumpArgs) -> Result<(), Box<dyn std::error::Error>> {
    let phase_started = Instant::now();
    fs::create_dir_all(&args.out_dir)?;
    let fingerprint_path = args.out_dir.join("fingerprint.json");
    let runtime_classes_path = args.out_dir.join("runtime_classes.json");
    let gameplay_abc_path = args.out_dir.join("gameplay.abc");
    let abc_analysis_path = args.out_dir.join("abc_analysis.json");
    let bridge_path = args.out_dir.join("bridge.json");
    let instances_path = args.out_dir.join("instances.json");
    let snapshot_path = args.out_dir.join("snapshot.json");
    let manifest_path = args.out_dir.join("manifest.json");
    let table_path = args.out_dir.join("table.ct");
    let rebind_path = args.out_dir.join("rebind_run.json");
    let exe = std::env::current_exe()?;
    let current_fingerprint_path = args.out_dir.join("current_fingerprint.json");
    let mut fast_path_used = false;
    let mut fast_path_attempted = false;
    let (cache_valid, cache_reason) = validate_cache_state(&args.out_dir)?;

    if cache_valid
        && fingerprint_path.is_file()
        && runtime_classes_path.is_file()
        && bridge_path.is_file()
        && instances_path.is_file()
    {
        fast_path_attempted = true;
        let mut fp_args = vec![
            "live".into(),
            "fingerprint".into(),
            "--out".into(),
            path_arg(&current_fingerprint_path),
        ];
        if args.pretty {
            fp_args.push("--pretty".into());
        }
        if run_child(&exe, &fp_args)? {
            let saved_fp = read_json(&fingerprint_path)?;
            let current_fp = read_json(&current_fingerprint_path)?;
            if same_epoch_and_build(&saved_fp, &current_fp) {
                let mut snap_args = vec![
                    "live".into(),
                    "probe-gameplay-snapshot".into(),
                    "--fingerprint".into(),
                    path_arg(&fingerprint_path),
                    "--roots".into(),
                    path_arg(&instances_path),
                    "--bridge".into(),
                    path_arg(&bridge_path),
                    "--class-catalog".into(),
                    path_arg(&runtime_classes_path),
                    "--out".into(),
                    path_arg(&snapshot_path),
                    "--skip-vtable-refresh".into(),
                ];
                if args.pretty {
                    snap_args.push("--pretty".into());
                }
                if run_child(&exe, &snap_args)? {
                    let snapshot = read_json(&snapshot_path)?;
                    let final_snapshot = snapshot.pointer("/final_sample/snapshot");
                    let snapshot_status = final_snapshot
                        .and_then(|v| v.get("status"))
                        .and_then(Value::as_str)
                        .unwrap_or("unknown");
                    let phase3e_status = final_snapshot
                        .and_then(|v| v.get("phase3e_status"))
                        .and_then(Value::as_str)
                        .unwrap_or("unknown");
                    if snapshot_status == "validated_active_gameplay_with_local_controlled_entity" {
                        let mut manifest_args = vec![
                            "generate-ce-manifest".into(),
                            "--snapshot".into(),
                            path_arg(&snapshot_path),
                            "--class-catalog".into(),
                            path_arg(&runtime_classes_path),
                            "--out".into(),
                            path_arg(&manifest_path),
                        ];
                        if args.pretty {
                            manifest_args.push("--pretty".into());
                        }
                        if run_child(&exe, &manifest_args)?
                            && run_child(
                                &exe,
                                &[
                                    "generate-ce-table".into(),
                                    "--manifest".into(),
                                    path_arg(&manifest_path),
                                    "--out".into(),
                                    path_arg(&table_path),
                                ],
                            )?
                        {
                            fast_path_used = true;
                        }
                    } else if phase3e_status == "not_active" {
                        let runtime = read_json(&runtime_classes_path)?;
                        let class_count = runtime
                            .get("classes")
                            .and_then(Value::as_array)
                            .map(Vec::len)
                            .unwrap_or(0);
                        let bridge = read_json(&bridge_path)?;
                        let mapping_count = bridge
                            .get("mappings")
                            .and_then(Value::as_array)
                            .map(Vec::len)
                            .unwrap_or(0);
                        let elapsed_ms = phase_started.elapsed().as_millis();
                        let idle_summary = serde_json::json!({
                            "schema_version": "1",
                            "kind": "phase5_self_healing_runtime_dump",
                            "status": "waiting_for_active_gameplay",
                            "verdict": "WAITING",
                            "discovery_mode": "fast_reuse",
                            "elapsed_ms": elapsed_ms,
                            "read_only": true,
                            "publication": {"state": "blocked_inactive_gameplay", "manifest": false, "table": false},
                            "artifact_inventory": {
                                "fingerprint": fingerprint_path.is_file(),
                                "runtime_classes": runtime_classes_path.is_file(),
                                "gameplay_abc": gameplay_abc_path.is_file(),
                                "abc_analysis": abc_analysis_path.is_file(),
                                "bridge": bridge_path.is_file(),
                                "instances": instances_path.is_file(),
                                "snapshot": snapshot_path.is_file(),
                                "manifest": manifest_path.is_file(),
                                "table": table_path.is_file(),
                                "cache_state": args.out_dir.join("cache_state.json").is_file()
                            },
                            "publication_blocked": true,
                            "reason": "live semantic publication requires an active validated local gameplay snapshot",
                            "fast_path": {"attempted": true, "used": true, "fallback": false, "reason": "cache_integrity_valid"},
                            "cache": {"valid": true, "reason": cache_reason, "state": args.out_dir.join("cache_state.json")},
                            "build": {
                                "anchor_profile_status": "exact_known_build",
                                "build_drift_detected": false,
                                "exe_sha256": current_fp.pointer("/process/exe_sha256").and_then(Value::as_str),
                                "air_sha256": current_fp.pointer("/air/sha256").and_then(Value::as_str),
                            },
                            "acceptance": {
                                "runtime_class_count": class_count,
                                "semantic_bridge_mappings": mapping_count,
                                "snapshot_status": snapshot_status,
                                "phase3e_status": phase3e_status,
                                "manifest_generated": false,
                                "table_generated": false,
                            }
                        });
                        let verdict_path = args.out_dir.join("phase5_run.json");
                        fs::write(&verdict_path, serde_json::to_vec_pretty(&idle_summary)?)?;
                        println!("self-heal-dump: status=waiting_for_active_gameplay fast_path=true classes={} mappings={} read_only=true snapshot={} verdict={}", class_count, mapping_count, snapshot_status, verdict_path.display());
                        return Ok(());
                    }
                }
            }
        }
    }

    let rebind_result = if fast_path_used {
        Ok(())
    } else {
        ce_rebind::run(&CeRebindArgs {
            out_dir: args.out_dir.clone(),
            pool_index: args.pool_index,
            max_scan_mib: args.max_scan_mib,
            pretty: args.pretty,
        })
    };

    if let Err(err) = rebind_result {
        if snapshot_path.is_file() {
            let snapshot = read_json(&snapshot_path)?;
            let final_snapshot = snapshot.pointer("/final_sample/snapshot");
            let snapshot_status = final_snapshot
                .and_then(|v| v.get("status"))
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let phase3e_status = final_snapshot
                .and_then(|v| v.get("phase3e_status"))
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            if snapshot_status != "validated_active_gameplay_with_local_controlled_entity"
                && phase3e_status == "not_active"
            {
                let fingerprint = read_json(&fingerprint_path)?;
                let profile_status = fingerprint
                    .get("anchor_profile_status")
                    .and_then(Value::as_str)
                    .unwrap_or("missing");
                if profile_status != "exact_known_build" {
                    return Err(format!(
                        "build drift detected while idle: anchor_profile_status={profile_status}"
                    )
                    .into());
                }
                let runtime = read_json(&runtime_classes_path)?;
                let class_count = runtime
                    .get("classes")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0);
                let bridge = read_json(&bridge_path)?;
                let mapping_count = bridge
                    .get("mappings")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0);
                let cache_state_path = write_cache_state(&args.out_dir)?;
                let elapsed_ms = phase_started.elapsed().as_millis();
                let idle_summary = serde_json::json!({
                    "schema_version": "1",
                    "kind": "phase5_self_healing_runtime_dump",
                    "status": "waiting_for_active_gameplay",
                    "verdict": "WAITING",
                    "discovery_mode": "full_rediscovery",
                    "elapsed_ms": elapsed_ms,
                    "read_only": true,
                    "publication": {"state": "blocked_inactive_gameplay", "manifest": false, "table": false},
                    "artifact_inventory": {
                        "fingerprint": fingerprint_path.is_file(),
                        "runtime_classes": runtime_classes_path.is_file(),
                        "gameplay_abc": gameplay_abc_path.is_file(),
                        "abc_analysis": abc_analysis_path.is_file(),
                        "bridge": bridge_path.is_file(),
                        "instances": instances_path.is_file(),
                        "snapshot": snapshot_path.is_file(),
                        "manifest": manifest_path.is_file(),
                        "table": table_path.is_file(),
                        "cache_state": cache_state_path.is_file()
                    },
                    "publication_blocked": true,
                    "reason": "live semantic publication requires an active validated local gameplay snapshot",
                    "underlying_rebind_error": err.to_string(),
                    "fast_path": {"attempted": fast_path_attempted, "used": false, "fallback": true, "reason": cache_reason},
                    "cache": {"valid": true, "reason": "cache_written_after_full_discovery", "state": cache_state_path},
                    "build": {
                        "anchor_profile_status": profile_status,
                        "build_drift_detected": false,
                        "exe_sha256": fingerprint.pointer("/process/exe_sha256").and_then(Value::as_str),
                        "air_sha256": fingerprint.pointer("/air/sha256").and_then(Value::as_str),
                    },
                    "acceptance": {
                        "runtime_class_count": class_count,
                        "semantic_bridge_mappings": mapping_count,
                        "snapshot_status": snapshot_status,
                        "phase3e_status": phase3e_status,
                        "manifest_generated": false,
                        "table_generated": false,
                    },
                    "artifacts": {
                        "fingerprint": fingerprint_path,
                        "runtime_classes": runtime_classes_path,
                        "gameplay_abc": gameplay_abc_path,
                        "abc_analysis": abc_analysis_path,
                        "bridge": bridge_path,
                        "instances": instances_path,
                        "snapshot": snapshot_path,
                    }
                });
                let verdict_path = args.out_dir.join("phase5_run.json");
                fs::write(&verdict_path, serde_json::to_vec_pretty(&idle_summary)?)?;
                println!(
                    "self-heal-dump: status=waiting_for_active_gameplay build=exact_known_build classes={} mappings={} read_only=true snapshot={} verdict={}",
                    class_count,
                    mapping_count,
                    snapshot_status,
                    verdict_path.display()
                );
                return Ok(());
            }
        }
        return Err(err);
    }

    for path in [
        &fingerprint_path,
        &runtime_classes_path,
        &gameplay_abc_path,
        &abc_analysis_path,
        &bridge_path,
        &instances_path,
        &snapshot_path,
        &manifest_path,
        &table_path,
        &rebind_path,
    ] {
        require_file(path)?;
    }

    let fingerprint = read_json(&fingerprint_path)?;
    let profile_status = fingerprint
        .get("anchor_profile_status")
        .and_then(Value::as_str)
        .unwrap_or("missing");
    if profile_status != "exact_known_build" {
        return Err(format!("build drift detected: anchor_profile_status={profile_status}; refusing stale semantic publication").into());
    }
    let exe_sha = fingerprint
        .pointer("/process/exe_sha256")
        .and_then(Value::as_str)
        .ok_or("fingerprint missing process.exe_sha256")?;
    let air_sha = fingerprint
        .pointer("/air/sha256")
        .and_then(Value::as_str)
        .ok_or("fingerprint missing air.sha256")?;
    let loaded_pe = fingerprint
        .pointer("/process/loaded_pe_validation")
        .ok_or("fingerprint missing loaded_pe_validation")?;
    for field in [
        "machine_match",
        "mz_ok",
        "pe_ok",
        "size_of_image_match",
        "timestamp_match",
    ] {
        if loaded_pe.get(field).and_then(Value::as_bool) != Some(true) {
            return Err(format!("loaded PE validation failed: {field}").into());
        }
    }

    let runtime = read_json(&runtime_classes_path)?;
    let class_count = runtime
        .get("classes")
        .and_then(Value::as_array)
        .map(Vec::len)
        .ok_or("runtime class catalog missing classes array")?;
    if class_count == 0 {
        return Err("runtime class catalog is empty".into());
    }

    let abc = read_json(&abc_analysis_path)?;
    let abc_sha = abc
        .get("sha256")
        .and_then(Value::as_str)
        .unwrap_or("unknown");

    let bridge = read_json(&bridge_path)?;
    let mapping_count = bridge
        .get("mappings")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if mapping_count == 0 {
        return Err("semantic bridge contains zero mappings".into());
    }

    let snapshot = read_json(&snapshot_path)?;
    let final_snapshot = snapshot
        .pointer("/final_sample/snapshot")
        .ok_or("snapshot missing final_sample.snapshot")?;
    let snapshot_status = final_snapshot
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");

    let manifest = read_json(&manifest_path)?;
    let symbol_count = manifest
        .get("symbols")
        .and_then(Value::as_array)
        .map(Vec::len)
        .ok_or("manifest missing symbols array")?;
    if symbol_count == 0 {
        return Err("semantic manifest contains zero symbols".into());
    }

    let table_text = fs::read_to_string(&table_path)?;
    let forbidden = [
        "writeInteger",
        "writeQword",
        "writeDouble",
        "writeFloat",
        "writeBytes",
        "writeString",
        "writeProcessMemory",
        "autoAssemble",
        "<CheatEntry>",
    ];
    let mut mutation_hits = serde_json::Map::new();
    for token in forbidden {
        let count = count_token(&table_text, token);
        mutation_hits.insert(token.to_string(), Value::from(count as u64));
        if count != 0 {
            return Err(
                format!("generated table failed read-only audit: {token} count={count}").into(),
            );
        }
    }

    let rebind = read_json(&rebind_path)?;
    if rebind.get("status").and_then(Value::as_str) != Some("pass") {
        return Err("underlying ce-rebind did not report pass".into());
    }
    let rebind_steps = rebind
        .get("steps")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);

    let mut hashes = serde_json::Map::new();
    for (name, path) in [
        ("fingerprint", &fingerprint_path),
        ("runtime_classes", &runtime_classes_path),
        ("gameplay_abc", &gameplay_abc_path),
        ("abc_analysis", &abc_analysis_path),
        ("bridge", &bridge_path),
        ("instances", &instances_path),
        ("snapshot", &snapshot_path),
        ("manifest", &manifest_path),
        ("table", &table_path),
        ("rebind_run", &rebind_path),
    ] {
        hashes.insert(name.into(), Value::String(sha256_file(path)?));
    }

    let cache_state_path = write_cache_state(&args.out_dir)?;
    let elapsed_ms = phase_started.elapsed().as_millis();
    let summary = serde_json::json!({
        "schema_version": "1",
        "kind": "phase5_self_healing_runtime_dump",
        "status": "pass",
        "verdict": "PASS",
        "discovery_mode": if fast_path_used { "fast_reuse" } else { "full_rediscovery" },
        "elapsed_ms": elapsed_ms,
        "read_only": true,
        "publication": {"state": "published", "manifest": true, "table": true},
        "artifact_inventory": {
            "fingerprint": fingerprint_path.is_file(),
            "runtime_classes": runtime_classes_path.is_file(),
            "gameplay_abc": gameplay_abc_path.is_file(),
            "abc_analysis": abc_analysis_path.is_file(),
            "bridge": bridge_path.is_file(),
            "instances": instances_path.is_file(),
            "snapshot": snapshot_path.is_file(),
            "manifest": manifest_path.is_file(),
            "table": table_path.is_file(),
            "cache_state": cache_state_path.is_file()
        },
        "fast_path": {"attempted": fast_path_attempted, "used": fast_path_used, "fallback": !fast_path_used, "reason": if fast_path_used { "cache_integrity_valid" } else { cache_reason.as_str() }},
        "cache": {"valid": true, "reason": if fast_path_used { "cache_integrity_valid" } else { "cache_written_after_full_discovery" }, "state": cache_state_path},
        "build": {
            "anchor_profile_status": profile_status,
            "build_drift_detected": false,
            "exe_sha256": exe_sha,
            "air_sha256": air_sha,
            "gameplay_abc_sha256": abc_sha,
        },
        "acceptance": {
            "rebind_steps": rebind_steps,
            "runtime_class_count": class_count,
            "semantic_bridge_mappings": mapping_count,
            "snapshot_status": snapshot_status,
            "semantic_symbol_count": symbol_count,
            "read_only_mutation_token_hits": mutation_hits,
        },
        "hashes": hashes,
        "artifacts": {
            "fingerprint": fingerprint_path,
            "runtime_classes": runtime_classes_path,
            "gameplay_abc": gameplay_abc_path,
            "abc_analysis": abc_analysis_path,
            "bridge": bridge_path,
            "instances": instances_path,
            "snapshot": snapshot_path,
            "manifest": manifest_path,
            "table": table_path,
            "rebind_run": rebind_path,
        }
    });
    let verdict_path = args.out_dir.join("phase5_run.json");
    fs::write(&verdict_path, serde_json::to_vec_pretty(&summary)?)?;
    println!("self-heal-dump: status=pass build=exact_known_build classes={} mappings={} symbols={} read_only=true snapshot={} verdict={}", class_count, mapping_count, symbol_count, snapshot_status, verdict_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{count_token, same_epoch_and_build, validate_cache_state, write_cache_state};
    use serde_json::json;

    #[test]
    fn count_token_is_exact_and_bounded() {
        assert_eq!(count_token("abc abc xabc", "abc"), 3);
        assert_eq!(count_token("clean", "writeInteger"), 0);
    }

    fn fp(pid: u64, start: &str, exe: &str, air: &str, status: &str) -> serde_json::Value {
        json!({
            "process": {"pid": pid, "start_time": start, "exe_sha256": exe},
            "air": {"sha256": air},
            "anchor_profile_status": status,
        })
    }

    #[test]
    fn fast_path_accepts_exact_same_epoch_and_build() {
        let saved = fp(
            123,
            "2026-08-25T08:00:00Z",
            "exe",
            "air",
            "exact_known_build",
        );
        let current = saved.clone();
        assert!(same_epoch_and_build(&saved, &current));
    }

    #[test]
    fn fast_path_rejects_pid_start_hash_or_profile_drift() {
        let saved = fp(
            123,
            "2026-08-25T08:00:00Z",
            "exe",
            "air",
            "exact_known_build",
        );
        assert!(!same_epoch_and_build(
            &saved,
            &fp(
                124,
                "2026-08-25T08:00:00Z",
                "exe",
                "air",
                "exact_known_build"
            )
        ));
        assert!(!same_epoch_and_build(
            &saved,
            &fp(
                123,
                "2026-08-25T08:00:01Z",
                "exe",
                "air",
                "exact_known_build"
            )
        ));
        assert!(!same_epoch_and_build(
            &saved,
            &fp(
                123,
                "2026-08-25T08:00:00Z",
                "exe2",
                "air",
                "exact_known_build"
            )
        ));
        assert!(!same_epoch_and_build(
            &saved,
            &fp(
                123,
                "2026-08-25T08:00:00Z",
                "exe",
                "air2",
                "exact_known_build"
            )
        ));
        assert!(!same_epoch_and_build(
            &saved,
            &fp(123, "2026-08-25T08:00:00Z", "exe", "air", "unknown_build")
        ));
    }

    #[test]
    fn cache_integrity_accepts_exact_hashes_and_rejects_corruption() {
        let dir = std::env::temp_dir().join(format!(
            "brawlhalla_phase5_cache_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("fingerprint.json"),
            serde_json::to_vec(&json!({
                "process": {"pid": 123, "start_time": "2026-08-25T08:00:00Z", "exe_sha256": "exe"},
                "air": {"sha256": "air"},
                "anchor_profile_status": "exact_known_build"
            }))
            .unwrap(),
        )
        .unwrap();
        for name in [
            "runtime_classes.json",
            "gameplay.abc",
            "abc_analysis.json",
            "bridge.json",
            "instances.json",
        ] {
            std::fs::write(dir.join(name), format!("fixture:{name}")).unwrap();
        }
        write_cache_state(&dir).unwrap();
        let (valid, reason) = validate_cache_state(&dir).unwrap();
        assert!(valid);
        assert_eq!(reason, "cache_integrity_valid");

        std::fs::write(dir.join("bridge.json"), "corrupted").unwrap();
        let (valid, reason) = validate_cache_state(&dir).unwrap();
        assert!(!valid);
        assert_eq!(reason, "cache_hash_mismatch:bridge");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_integrity_rejects_missing_state() {
        let dir = std::env::temp_dir().join(format!(
            "brawlhalla_phase5_cache_missing_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (valid, reason) = validate_cache_state(&dir).unwrap();
        assert!(!valid);
        assert_eq!(reason, "cache_state_missing");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
