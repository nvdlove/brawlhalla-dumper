//! Phase 4D same-build CE rebind orchestration.
//!
//! This command intentionally reuses the dumper's existing read-only CLI gates
//! as subprocesses of the current executable. It never carries epoch-local heap
//! addresses across process restarts: every run fingerprints the current game,
//! re-walks the gameplay runtime classes, extracts the current ABC, rebuilds the
//! semantic bridge, rediscovers concrete roots, snapshots gameplay/combat state,
//! and regenerates the CE manifest/table.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct CeRebindArgs {
    pub out_dir: PathBuf,
    pub pool_index: u32,
    pub max_scan_mib: u64,
    pub pretty: bool,
}

#[derive(Debug)]
struct StepResult {
    name: &'static str,
    status: ExitStatus,
    elapsed_ms: u128,
}

fn run_step(
    exe: &Path,
    name: &'static str,
    args: &[String],
) -> Result<StepResult, Box<dyn std::error::Error>> {
    let started = Instant::now();
    let status = Command::new(exe).args(args).status()?;
    let result = StepResult {
        name,
        status,
        elapsed_ms: started.elapsed().as_millis(),
    };
    if !result.status.success() {
        return Err(format!(
            "ce-rebind step {} failed with status {}",
            result.name, result.status
        )
        .into());
    }
    Ok(result)
}

fn p(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub fn run(args: &CeRebindArgs) -> Result<(), Box<dyn std::error::Error>> {
    if args.pool_index > 4096 {
        return Err("--pool-index must be <= 4096".into());
    }
    if !(64..=4096).contains(&args.max_scan_mib) {
        return Err("--max-scan-mib must be between 64 and 4096".into());
    }

    fs::create_dir_all(&args.out_dir)?;
    let exe = std::env::current_exe()?;
    let fingerprint = args.out_dir.join("fingerprint.json");
    let runtime_classes = args.out_dir.join("runtime_classes.json");
    let gameplay_abc = args.out_dir.join("gameplay.abc");
    let abc_analysis = args.out_dir.join("abc_analysis.json");
    let bridge = args.out_dir.join("bridge.json");
    let instances = args.out_dir.join("instances.json");
    let snapshot = args.out_dir.join("snapshot.json");
    let manifest = args.out_dir.join("manifest.json");
    let table = args.out_dir.join("table.ct");

    let mut steps = Vec::new();
    let pretty = if args.pretty {
        vec!["--pretty".to_string()]
    } else {
        Vec::new()
    };

    let mut a = vec![
        "live".into(),
        "fingerprint".into(),
        "--out".into(),
        p(&fingerprint),
    ];
    a.extend(pretty.clone());
    steps.push(run_step(&exe, "fingerprint", &a)?);

    let mut a = vec![
        "live".into(),
        "walk-runtime-classes".into(),
        "--fingerprint".into(),
        p(&fingerprint),
        "--pool-index".into(),
        args.pool_index.to_string(),
        "--max-classes".into(),
        "1024".into(),
        "--out".into(),
        p(&runtime_classes),
    ];
    a.extend(pretty.clone());
    steps.push(run_step(&exe, "walk-runtime-classes", &a)?);

    steps.push(run_step(
        &exe,
        "dump-pool-abc",
        &[
            "live".into(),
            "dump-pool-abc".into(),
            "--fingerprint".into(),
            p(&fingerprint),
            "--pool-index".into(),
            args.pool_index.to_string(),
            "--out".into(),
            p(&gameplay_abc),
        ],
    )?);

    steps.push(run_step(
        &exe,
        "analyze-abc",
        &[
            "analyze-abc".into(),
            "--input".into(),
            p(&gameplay_abc),
            "--out".into(),
            p(&abc_analysis),
        ],
    )?);

    steps.push(run_step(
        &exe,
        "bridge-runtime-semantics",
        &[
            "bridge-runtime-semantics".into(),
            "--runtime".into(),
            p(&runtime_classes),
            "--abc-analysis".into(),
            p(&abc_analysis),
            "--out".into(),
            p(&bridge),
        ],
    )?);

    let mut a = vec![
        "live".into(),
        "probe-instances".into(),
        "--fingerprint".into(),
        p(&fingerprint),
        "--bridge".into(),
        p(&bridge),
        "--out".into(),
        p(&instances),
        "--max-scan-mib".into(),
        args.max_scan_mib.to_string(),
    ];
    a.extend(pretty.clone());
    steps.push(run_step(&exe, "probe-instances", &a)?);

    let mut a = vec![
        "live".into(),
        "probe-gameplay-snapshot".into(),
        "--fingerprint".into(),
        p(&fingerprint),
        "--roots".into(),
        p(&instances),
        "--bridge".into(),
        p(&bridge),
        "--class-catalog".into(),
        p(&runtime_classes),
        "--out".into(),
        p(&snapshot),
    ];
    a.extend(pretty.clone());
    steps.push(run_step(&exe, "probe-gameplay-snapshot", &a)?);

    let mut a = vec![
        "generate-ce-manifest".into(),
        "--snapshot".into(),
        p(&snapshot),
        "--class-catalog".into(),
        p(&runtime_classes),
        "--out".into(),
        p(&manifest),
    ];
    a.extend(pretty);
    steps.push(run_step(&exe, "generate-ce-manifest", &a)?);

    steps.push(run_step(
        &exe,
        "generate-ce-table",
        &[
            "generate-ce-table".into(),
            "--manifest".into(),
            p(&manifest),
            "--out".into(),
            p(&table),
        ],
    )?);

    let (offsets_md, offsets_txt) = crate::offset_dump::generate_pair(&manifest, &args.out_dir)?;

    let summary = serde_json::json!({
        "schema_version": "1",
        "kind": "ce_rebind_run",
        "pool_index": args.pool_index,
        "max_scan_mib": args.max_scan_mib,
        "status": "pass",
        "steps": steps.iter().map(|s| serde_json::json!({
            "name": s.name,
            "exit_code": s.status.code(),
            "elapsed_ms": s.elapsed_ms,
        })).collect::<Vec<_>>(),
        "artifacts": {
            "fingerprint": p(&fingerprint),
            "runtime_classes": p(&runtime_classes),
            "gameplay_abc": p(&gameplay_abc),
            "abc_analysis": p(&abc_analysis),
            "bridge": p(&bridge),
            "instances": p(&instances),
            "snapshot": p(&snapshot),
            "manifest": p(&manifest),
            "table": p(&table),
            "offsets_md": p(&offsets_md),
            "offsets_txt": p(&offsets_txt),
        }
    });
    fs::write(
        args.out_dir.join("rebind_run.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;

    let total_ms: u128 = steps.iter().map(|s| s.elapsed_ms).sum();
    println!(
        "ce-rebind: status=pass steps={} elapsed_ms={} table={}",
        steps.len(),
        total_ms,
        table.display()
    );
    Ok(())
}
