#!/usr/bin/env python3
"""Phase 3C CLI wiring (one-shot, do not re-run).

1. src/live/error.rs: runtime exit codes 23-33 + RuntimeBlocker variant.
2. src/live/cmds.rs: RepinArgs/InspectArgs/WalkClassesArgs/CompareStaticArgs,
   budgets, windows_impl implementations, non-Windows stubs, pub use.
"""
import io
import sys


def patch(path, replacements):
    s = io.open(path, encoding='utf-8').read()
    for name, old, new in replacements:
        if old in s:
            s = s.replace(old, new, 1)
            print(f'  OK   {name}')
        else:
            print(f'  SKIP {name} (pattern not found)')
            sys.exit(1)
    io.open(path, 'w', encoding='utf-8', newline='').write(s)


print('== src/live/error.rs ==')
patch('src/live/error.rs', [
    ('exit code consts',
     '''/// Generic failure exit code.
pub const EXIT_GENERIC: i32 = 1;''',
     '''/// Generic failure exit code.
pub const EXIT_GENERIC: i32 = 1;
/// Phase 3C: runtime structure anchors insufficient for a traversal.
pub const EXIT_RUNTIME_ANCHORS_INSUFFICIENT: i32 = 23;
/// Phase 3C: repin result is ambiguous (no unique stable match).
pub const EXIT_REPIN_AMBIGUOUS: i32 = 24;
/// Phase 3C: active PoolObject could not be validated.
pub const EXIT_POOL_UNRESOLVED: i32 = 25;
/// Phase 3C: AbcEnv could not be located.
pub const EXIT_ABCENV_UNRESOLVED: i32 = 26;
/// Phase 3C: Domain/DomainEnv could not be validated.
pub const EXIT_DOMAIN_UNRESOLVED: i32 = 27;
/// Phase 3C: runtime string layout is unresolved.
pub const EXIT_STRING_LAYOUT_UNRESOLVED: i32 = 28;
/// Phase 3C: Traits layout is unresolved.
pub const EXIT_TRAITS_LAYOUT_UNRESOLVED: i32 = 29;
/// Phase 3C: class catalog could not be produced.
pub const EXIT_CLASS_CATALOG_UNAVAILABLE: i32 = 30;
/// Phase 3C: requested class not found in the catalog.
pub const EXIT_CLASS_NOT_FOUND: i32 = 31;
/// Phase 3C: resource limit exceeded.
pub const EXIT_RESOURCE_LIMIT: i32 = 32;
/// Phase 3C: runtime graph went stale mid-discovery.
pub const EXIT_STALE_RUNTIME_GRAPH: i32 = 33;'''),
    ('variant',
     '''    /// Schema validation of an output failed.
    Schema { path: String, errors: Vec<String> },''',
     '''    /// Schema validation of an output failed.
    Schema { path: String, errors: Vec<String> },
    /// A structured Phase 3C runtime blocker with a distinct exit code.
    RuntimeBlocker { code: i32, reason: String },'''),
    ('exit_code match',
     '''            LiveError::BudgetExceeded { .. } => EXIT_BUDGET_EXCEEDED,
            LiveError::Timeout { .. } => EXIT_TIMEOUT,
            _ => EXIT_GENERIC,''',
     '''            LiveError::BudgetExceeded { .. } => EXIT_BUDGET_EXCEEDED,
            LiveError::Timeout { .. } => EXIT_TIMEOUT,
            LiveError::RuntimeBlocker { code, .. } => *code,
            _ => EXIT_GENERIC,'''),
    ('display',
     '''            LiveError::Schema { path, errors } => {
                write!(f, "schema validation failed for {path}: {}", errors.join("; "))
            }''',
     '''            LiveError::Schema { path, errors } => {
                write!(f, "schema validation failed for {path}: {}", errors.join("; "))
            }
            LiveError::RuntimeBlocker { code, reason } => {
                write!(f, "runtime blocker (exit {code}): {reason}")
            }'''),
])

print('== src/live/cmds.rs (arg structs + budgets) ==')
patch('src/live/cmds.rs', [
    ('arg structs',
     '''pub struct ValidateArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub pid: Option<u32>,
    pub probe_historical_candidates: bool,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}''',
     '''pub struct ValidateArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub pid: Option<u32>,
    pub probe_historical_candidates: bool,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: repin the PlayerToplevel->PlayerAvmCore back-reference.
pub struct RepinArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: inspect the AVM runtime metadata graph.
pub struct InspectArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: walk the runtime class registry (gated).
pub struct WalkClassesArgs {
    pub fingerprint_path: PathBuf,
    pub out: PathBuf,
    pub filter: Option<String>,
    pub max_classes: usize,
    pub repeat: usize,
    pub delay_ms: u64,
    pub pretty: bool,
}

/// Phase 3C: metadata-only comparison of runtime vs static classes.
pub struct CompareStaticArgs {
    pub runtime_path: PathBuf,
    pub static_path: PathBuf,
    pub out: PathBuf,
    pub pretty: bool,
}'''),
    ('budgets',
     '''/// Maximum repeat samples and delay for `validate-air-anchors`.
pub const MAX_REPEAT: usize = 20;
pub const MAX_DELAY_MS: u64 = 2000;''',
     '''/// Maximum repeat samples and delay for `validate-air-anchors`.
pub const MAX_REPEAT: usize = 20;
pub const MAX_DELAY_MS: u64 = 2000;
/// Phase 3C per-command read budgets.
pub const REPIN_BUDGET: u64 = 8 << 20;
pub const INSPECT_BUDGET: u64 = 16 << 20;
pub const WALK_BUDGET: u64 = 32 << 20;'''),
])

print('== src/live/cmds.rs (windows_impl bodies + stubs + pub use) ==')
RUNTIME_IMPL = r'''
    // ── Phase 3C runtime commands ──────────────────────────────────────────

    struct RuntimeAttach {
        _handle: ProcessHandle,
        pid: u32,
        fp_start: String,
        air_base: u64,
        air_size: u64,
        air_sha256: String,
        fp_sha256: String,
    }

    fn attach_runtime(fp_path: &Path) -> Result<RuntimeAttach, LiveError> {
        let fp: Value = serde_json::from_str(&std::fs::read_to_string(fp_path)?)?;
        let fp_sha256 = sha256_file(fp_path)?;
        let fp_pid = fp["process"]["pid"]
            .as_u64()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "process.pid missing".into(),
            })? as u32;
        let fp_start = fp["process"]["start_time"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "process.start_time missing".into(),
            })?
            .to_string();
        let fp_air_base = fp["air"]["module_base"]
            .as_str()
            .and_then(parse_hex64)
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.module_base missing".into(),
            })?;
        let fp_air_size = fp["air"]["module_size"]
            .as_u64()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.module_size missing".into(),
            })?;
        let fp_air_sha = fp["air"]["sha256"]
            .as_str()
            .ok_or_else(|| LiveError::FingerprintMismatch {
                reason: "air.sha256 missing".into(),
            })?
            .to_string();
        let handle =
            ProcessHandle::open(fp_pid, ACCESS_ANCHOR_VALIDATION).map_err(|_| {
                LiveError::ProcessNotFound {
                    pid: fp_pid,
                    detail: "OpenProcess failed".into(),
                }
            })?;
        verify_epoch(&handle, fp_pid, &fp_start, fp_air_base, fp_air_size)?;
        let modules = enumerate_modules(fp_pid)?;
        let air = find_module(&modules, AIR_MODULE_NAME)
            .ok_or(LiveError::AirModuleNotFound { pid: fp_pid })?
            .clone();
        let air_sha = sha256_file(Path::new(&air.path))?;
        if !air_sha.eq_ignore_ascii_case(&fp_air_sha) {
            return Err(LiveError::StaleSnapshot {
                reason: "AIR SHA-256 differs from fingerprint".into(),
            });
        }
        Ok(RuntimeAttach {
            _handle: handle,
            pid: fp_pid,
            fp_start,
            air_base: air.base,
            air_size: air.size,
            air_sha256: air_sha,
            fp_sha256,
        })
    }

    /// Re-derive P/T/C/S from the AIR slots on one sample (never reuse
    /// absolute addresses from previous evidence).
    fn capture_roots(
        mem: &mut ProcessMemory,
        air_base: u64,
        air_size: u64,
        i: u32,
    ) -> Option<(u64, u64, u64, u64)> {
        let s = capture_sample(mem, air_base, air_size, i);
        if s.captured && s.p != 0 && s.t != 0 {
            Some((s.p, s.t, s.c, s.s))
        } else {
            None
        }
    }

    pub fn cmd_repin_runtime(args: RepinArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        if anchors.is_empty() {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_RUNTIME_ANCHORS_INSUFFICIENT,
                reason: "scoped anchor subset is empty".into(),
            });
        }
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, REPIN_BUDGET);
        let mut samples = Vec::new();
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            let Some((p, t, _, _)) = capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32)
            else {
                return Err(LiveError::StaleSnapshot {
                    reason: "runtime roots not captured".into(),
                });
            };
            let (matches, _) =
                crate::live::runtime::repin::sample_t_to_p(&mut mem, &bounds, t, p);
            samples.push(matches);
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let repin = crate::live::runtime::repin::aggregate_repin(&samples);
        let doc = crate::live::runtime::output::repin_profile_doc(
            &attach.air_sha256,
            attach.pid,
            &attach.fp_start,
            &repin,
            0x20,
        );
        validate_json_schema(&doc, Path::new("schemas/runtime_repin_profile.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live repin-runtime: status={} stable={:?} observed={:?} bytes_read={} -> {}",
            repin.status,
            repin.stable_offsets.iter().map(|o| format!("0x{o:X}")).collect::<Vec<_>>(),
            repin.observed_offsets.iter().map(|o| format!("0x{o:X}")).collect::<Vec<_>>(),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_inspect_avm_runtime(args: InspectArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, INSPECT_BUDGET);
        let mut roots = None;
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            if let Some(r) = capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32) {
                roots = Some(r);
            }
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let (p, t, c, s) = roots.ok_or_else(|| LiveError::StaleSnapshot {
            reason: "runtime roots not captured".into(),
        })?;
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let pool = crate::live::runtime::pool::validate_pool(&mut mem, &bounds, p, t)?;
        let steps =
            crate::live::runtime::metadata::discover_avm_metadata(&mut mem, &bounds, p, t, c, s, pool.q)?;
        let string_pinned = anchors
            .get("string", "LENGTH_OFFSET")
            .map(|a| a.is_usable())
            .unwrap_or(false);
        let qname_ok = anchors
            .get("traits_v3", "QNAME_OFFSET")
            .map(|a| a.is_usable())
            .unwrap_or(false);
        let gate = crate::live::runtime::output::class_walk_gate_doc(
            pool.pool_ok,
            pool.named_traits.is_some(),
            string_pinned,
            qname_ok,
        );
        let doc = crate::live::runtime::output::metadata_discovery_doc(
            &attach.air_sha256,
            attach.pid,
            &attach.fp_start,
            &[
                ("P".to_string(), p),
                ("T".to_string(), t),
                ("C".to_string(), c),
                ("S".to_string(), s),
            ],
            &pool,
            &steps,
            &gate,
        );
        validate_json_schema(&doc, Path::new("schemas/runtime_metadata_discovery.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live inspect-avm-runtime: pool_ok={} named_traits={} abcenv={} domain={} bytes_read={} -> {}",
            pool.pool_ok,
            pool.named_traits.is_some(),
            steps.iter().find(|x| x.name == "abcenv").map(|x| x.status.as_str()).unwrap_or("?"),
            steps.iter().find(|x| x.name == "domain").map(|x| x.status.as_str()).unwrap_or("?"),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_walk_runtime_classes(args: WalkClassesArgs) -> Result<(), LiveError> {
        let start = Instant::now();
        let attach = attach_runtime(&args.fingerprint_path)?;
        let anchors = crate::live::runtime::anchors::AnchorSet::load(Path::new(
            "output/runtime_structure_anchor_subset.json",
        ))?;
        let bounds = crate::live::runtime::probe::ModuleBounds {
            base: attach.air_base,
            size: attach.air_size,
        };
        let repeat = args.repeat.clamp(1, MAX_REPEAT);
        let delay = args.delay_ms.min(MAX_DELAY_MS);
        let mut mem = ProcessMemory::new(&attach._handle, WALK_BUDGET);
        let mut roots = None;
        for i in 0..repeat {
            check_timeout(&start)?;
            verify_epoch(
                &attach._handle,
                attach.pid,
                &attach.fp_start,
                attach.air_base,
                attach.air_size,
            )?;
            if let Some(r) = capture_roots(&mut mem, attach.air_base, attach.air_size, i as u32) {
                roots = Some(r);
            }
            if i + 1 < repeat {
                std::thread::sleep(Duration::from_millis(delay));
            }
        }
        let (p, t, _, _) = roots.ok_or_else(|| LiveError::StaleSnapshot {
            reason: "runtime roots not captured".into(),
        })?;
        verify_epoch(
            &attach._handle,
            attach.pid,
            &attach.fp_start,
            attach.air_base,
            attach.air_size,
        )?;
        let pool = crate::live::runtime::pool::validate_pool(&mut mem, &bounds, p, t)?;
        let result = crate::live::runtime::class_catalog::walk_classes(
            &mut mem,
            &bounds,
            &pool,
            &anchors,
            &["Object", "Entity", "GameType", "CameraController"],
        )?;
        let mut doc = result.to_json();
        // Optional name filter.
        if let Some(f) = &args.filter {
            let keep = f.to_ascii_lowercase();
            if let Some(classes) = doc.get_mut("classes").and_then(|c| c.as_array_mut()) {
                classes.retain(|c| {
                    c["qname"]["local_name"]
                        .as_str()
                        .map(|n| n.to_ascii_lowercase().contains(&keep))
                        .unwrap_or(false)
                });
                if let Some(count) = doc.get_mut("class_count") {
                    *count = serde_json::json!(classes.len());
                }
            }
        }
        if let Some(count) = doc.get_mut("class_count") {
            if count.as_u64().unwrap_or(0) > args.max_classes as u64 {
                *count = serde_json::json!(args.max_classes);
            }
        }
        validate_json_schema(&doc, Path::new("schemas/runtime_class_catalog.schema.json"))?;
        write_json(&args.out, &doc, args.pretty)?;
        if result.gated {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_CLASS_CATALOG_UNAVAILABLE,
                reason: result.gate_reason,
            });
        }
        let found = result
            .found
            .iter()
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>();
        println!(
            "live walk-runtime-classes: classes={} buckets={} found=[{}] bytes_read={} -> {}",
            result.classes.len(),
            result.buckets_scanned,
            found.join(","),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }

    pub fn cmd_compare_runtime_static(args: CompareStaticArgs) -> Result<(), LiveError> {
        let runtime: Value = serde_json::from_str(&std::fs::read_to_string(&args.runtime_path)?)?;
        if runtime.get("gated").and_then(|g| g.as_bool()).unwrap_or(true) {
            return Err(LiveError::RuntimeBlocker {
                code: crate::live::error::EXIT_CLASS_CATALOG_UNAVAILABLE,
                reason: "runtime class catalog is gated or absent".into(),
            });
        }
        let static_dump: Value =
            serde_json::from_str(&std::fs::read_to_string(&args.static_path)?)?;
        let mut static_classes: std::collections::BTreeMap<String, u32> = Default::default();
        if let Some(classes) = static_dump.get("classes").and_then(|c| c.as_object()) {
            for (name, entry) in classes {
                let slots = entry.get("slots").and_then(|s| s.as_array()).map(|a| a.len() as u32).unwrap_or(0);
                static_classes.insert(name.clone(), slots);
            }
        }
        let runtime_qnames: Vec<String> = runtime
            .get("classes")
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|c| c["qname"]["local_name"].as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let doc = crate::live::runtime::output::static_class_comparison_doc(
            &runtime_qnames,
            &static_classes,
            "1",
        );
        validate_json_schema(
            &doc,
            Path::new("schemas/runtime_static_class_comparison.schema.json"),
        )?;
        write_json(&args.out, &doc, args.pretty)?;
        println!(
            "live compare-runtime-static: runtime_classes={} static_classes={} qname_matches={} -> {}",
            runtime_qnames.len(),
            static_classes.len(),
            runtime_qnames.iter().filter(|n| static_classes.contains_key(*n)).count(),
            args.out.display()
        );
        Ok(())
    }
'''

patch('src/live/cmds.rs', [
    ('windows_impl runtime bodies',
     '''        println!(
            "live validate-air-anchors: mode={} samples={} captured={} routes_stable=[a={} b={} c={}] profile={} bytes_read={} -> {}",
            mode.as_str(),
            stability.samples_attempted,
            stability.samples_captured,
            stability.route_a_stable,
            stability.route_b_stable,
            stability.route_c_stable,
            assessment.status.as_str(),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }
}''',
     '''        println!(
            "live validate-air-anchors: mode={} samples={} captured={} routes_stable=[a={} b={} c={}] profile={} bytes_read={} -> {}",
            mode.as_str(),
            stability.samples_attempted,
            stability.samples_captured,
            stability.route_a_stable,
            stability.route_b_stable,
            stability.route_c_stable,
            assessment.status.as_str(),
            mem.bytes_read(),
            args.out.display()
        );
        Ok(())
    }
''' + RUNTIME_IMPL + '''
}'''),
    ('pub use + stubs',
     '''#[cfg(windows)]
pub use windows_impl::{cmd_fingerprint, cmd_validate_air_anchors};

#[cfg(not(windows))]
pub fn cmd_fingerprint(_args: FingerprintArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_validate_air_anchors(_args: ValidateArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}''',
     '''#[cfg(windows)]
pub use windows_impl::{
    cmd_compare_runtime_static, cmd_fingerprint, cmd_inspect_avm_runtime, cmd_repin_runtime,
    cmd_validate_air_anchors, cmd_walk_runtime_classes,
};

#[cfg(not(windows))]
pub fn cmd_fingerprint(_args: FingerprintArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_validate_air_anchors(_args: ValidateArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_repin_runtime(_args: RepinArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_inspect_avm_runtime(_args: InspectArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_walk_runtime_classes(_args: WalkClassesArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}

#[cfg(not(windows))]
pub fn cmd_compare_runtime_static(_args: CompareStaticArgs) -> Result<(), LiveError> {
    Err(LiveError::PlatformUnsupported)
}'''),
])

print('ALL WIRING PATCHES APPLIED')
