//! Standalone Brawlhalla dumper â€” static analysis CLI.

mod ce_manifest;
mod ce_rebind;
mod cli;
mod embedded_schemas;
mod error;
mod launcher;
mod live;
mod live_design;
mod live_design_check;
mod model;
mod offset_dump;
mod output;
mod phase5;
mod phase6a;
mod phase6b;
mod phase6c;
mod phase6d;
mod phase6e;
mod phase7b;
mod provenance;
mod reference;
mod slot_layout;
mod static_analysis;

// Platform-upgrade foundation modules. Each `run_*` entry point takes the
// module-owned clap Args struct and reports `error::BhError`; `main` maps
// failures to the documented process exit codes via `BhError::exit_code`.
pub mod builds;
pub mod core;
pub mod doctor;
pub mod dump;
pub mod layout;
pub mod migration;
pub mod native;
pub mod offsets;
pub mod pe;
pub mod signatures;
pub mod snapshot;
pub mod symbols;

use clap::Parser;
use std::io::Write;

/// Run a platform-foundation command, mapping `BhError`s to the documented
/// process exit codes (0 success, 1 general, 2 invalid input,
/// 3 build mismatch, 4 verification failure, 5 runtime access unavailable,
/// 6 ambiguous migration).
fn run_platform_command(
    result: Result<(), error::BhError>,
) -> Result<(), Box<dyn std::error::Error>> {
    match result {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(e.exit_code());
        }
    }
}

/// Same mapping, adapted to the `LiveError`-typed live dispatcher.
fn platform_as_live(result: Result<(), error::BhError>) -> Result<(), live::error::LiveError> {
    match result {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(e.exit_code());
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if launcher::is_double_click_launch() {
        launcher::print_banner();
        let result = dispatch(cli::Cli::parse_from(launcher::default_args()));
        launcher::finish(&result);
        return result;
    }
    dispatch(cli::Cli::parse())
}

fn dispatch(cli: cli::Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        cli::Command::Inventory { input, out } => cmd_inventory(&input, &out),
        cli::Command::AnalyzeAs3 {
            input,
            out,
            filter,
            pretty,
            emit_rust,
            warnings,
        } => cmd_analyze_as3(
            &input,
            &out,
            filter.as_deref(),
            pretty,
            emit_rust.as_deref(),
            warnings.as_deref(),
        ),
        cli::Command::DiscoverPlayer {
            input,
            out,
            reference,
        } => cmd_discover_player(&input, &out, reference.as_deref()),
        cli::Command::CompareReferences {
            dump,
            player_layout,
            message,
            tamarin,
            stable,
            out,
        } => cmd_compare_references(
            &dump,
            &player_layout,
            &message,
            tamarin.as_deref(),
            stable.as_deref(),
            &out,
        ),
        cli::Command::AnalyzeSwf { input, out } => cmd_analyze_swf(&input, &out),
        cli::Command::AnalyzeAbc { input, out } => cmd_analyze_abc(&input, &out),
        cli::Command::BridgeRuntimeSemantics {
            runtime,
            abc_analysis,
            out,
        } => cmd_bridge_runtime_semantics(&runtime, &abc_analysis, &out),
        cli::Command::VerifyStatic { as3, abc, out } => cmd_verify_static(&as3, &abc, &out),
        cli::Command::GenerateCeManifest {
            snapshot,
            class_catalog,
            out,
            pretty,
        } => ce_manifest::generate(&ce_manifest::GenerateCeManifestArgs {
            snapshot,
            class_catalog,
            out,
            pretty,
        }),
        cli::Command::DumpOffsets {
            manifest,
            for_gameplay_abc_sha256,
            out,
        } => offset_dump::generate(&offset_dump::DumpOffsetsArgs {
            manifest,
            for_gameplay_abc_sha256,
            out,
        }),
        cli::Command::GenerateCeTable { manifest, out } => {
            ce_manifest::generate_ct(&ce_manifest::GenerateCeTableArgs { manifest, out })
        }
        cli::Command::CeRebind {
            out_dir,
            pool_index,
            max_scan_mib,
            pretty,
        } => ce_rebind::run(&ce_rebind::CeRebindArgs {
            out_dir,
            pool_index,
            max_scan_mib,
            pretty,
        }),
        cli::Command::SelfHealDump {
            out_dir,
            pool_index,
            max_scan_mib,
            pretty,
        } => phase5::run(&phase5::SelfHealDumpArgs {
            out_dir,
            pool_index,
            max_scan_mib,
            pretty,
        }),
        cli::Command::PowerCatalog { command } => match command {
            cli::PowerCatalogCommand::Build {
                identity_catalog,
                nondefault_catalog,
                out,
                pretty,
            } => phase7b::build(&phase7b::BuildArgs {
                identity_catalog,
                nondefault_catalog,
                out,
                pretty,
            }),
        },
        cli::Command::PowerKnowledge { command } => match command {
            cli::PowerKnowledgeCommand::Build {
                database,
                population,
                identified_catalog,
                out,
                pretty,
            } => phase6e::build(&phase6e::BuildArgs {
                database,
                population,
                identified_catalog,
                out,
                pretty,
            }),
            cli::PowerKnowledgeCommand::Query {
                knowledge,
                term,
                out,
                pretty,
            } => phase6e::query(&phase6e::QueryArgs {
                knowledge,
                term,
                out,
                pretty,
            }),
            cli::PowerKnowledgeCommand::Diff {
                old,
                new,
                out,
                pretty,
            } => phase6e::diff(&phase6e::DiffArgs {
                old,
                new,
                out,
                pretty,
            }),
        },
        cli::Command::Database { command } => match command {
            cli::DatabaseCommand::Build {
                history,
                confidence,
                manifest,
                out,
                pretty,
            } => phase6d::build(&phase6d::BuildArgs {
                history,
                confidence,
                manifest,
                out,
                pretty,
            }),
            cli::DatabaseCommand::Query {
                database,
                term,
                out,
                pretty,
            } => phase6d::query(&phase6d::QueryArgs {
                database,
                term,
                out,
                pretty,
            }),
        },
        cli::Command::Confidence { command } => match command {
            cli::ConfidenceCommand::Assess {
                history,
                out,
                pretty,
            } => phase6c::assess(&phase6c::AssessArgs {
                history,
                out,
                pretty,
            }),
            cli::ConfidenceCommand::Compare {
                old,
                new,
                out,
                pretty,
            } => phase6c::compare(&phase6c::CompareArgs {
                old,
                new,
                out,
                pretty,
            }),
        },
        cli::Command::History { command } => match command {
            cli::HistoryCommand::Capture {
                input_dir,
                out,
                pretty,
            } => phase6b::capture(&phase6b::CaptureArgs {
                input_dir,
                out,
                pretty,
            }),
            cli::HistoryCommand::Diff {
                old,
                new,
                out,
                pretty,
            } => phase6b::diff(&phase6b::DiffArgs {
                old,
                new,
                out,
                pretty,
            }),
        },
        cli::Command::Operator { command } => match command {
            cli::OperatorCommand::Status { out_dir, pretty } => {
                phase6a::status(&phase6a::OperatorStatusArgs { out_dir, pretty })
            }
            cli::OperatorCommand::Dump {
                out_dir,
                pool_index,
                max_scan_mib,
                pretty,
            } => phase6a::dump(&phase6a::OperatorDumpArgs {
                out_dir,
                pool_index,
                max_scan_mib,
                pretty,
            }),
        },
        cli::Command::LiveDesignCheck { out } => live_design_check::run(&out),
        cli::Command::Live { command } => run_live_command(command),
        // -- platform upgrade foundation --
        cli::Command::Fingerprint(args) => {
            run_platform_command(crate::core::build_id::run_fingerprint(&args))
        }
        cli::Command::Pe(args) => run_platform_command(pe::run_pe(&args)),
        cli::Command::Classes(args) => run_platform_command(native::run_classes(&args)),
        cli::Command::Class(args) => run_platform_command(native::run_class(&args)),
        cli::Command::Methods(args) => run_platform_command(native::run_methods(&args)),
        cli::Command::Method(args) => run_platform_command(native::run_method(&args)),
        cli::Command::Functions(args) => run_platform_command(native::run_functions(&args)),
        cli::Command::Strings(args) => run_platform_command(native::run_strings(&args)),
        cli::Command::Xrefs(args) => run_platform_command(native::run_xrefs(&args)),
        cli::Command::Layouts(args) => run_platform_command(layout::run_layouts(&args)),
        cli::Command::Offsets(args) => run_platform_command(offsets::run_offsets(&args)),
        cli::Command::Offset(args) => run_platform_command(offsets::run_offset(&args)),
        cli::Command::Signatures(args) => run_platform_command(signatures::run_signatures(&args)),
        cli::Command::Signature(args) => run_platform_command(signatures::run_signature(&args)),
        cli::Command::Symbols(args) => run_platform_command(symbols::run_symbols(&args)),
        cli::Command::Dump(args) => run_platform_command(dump::run_dump(&args)),
        cli::Command::Compare(args) => run_platform_command(migration::run_compare(&args)),
        cli::Command::Update(args) => run_platform_command(dump::run_update(&args)),
        cli::Command::Builds(args) => run_platform_command(builds::run_builds(&args)),
        cli::Command::Snapshot(args) => run_platform_command(snapshot::run_snapshot(&args)),
        cli::Command::Verify(args) => run_platform_command(migration::run_verify(&args)),
        cli::Command::Doctor(args) => run_platform_command(doctor::run_doctor(&args)),
        cli::Command::Search(args) => run_platform_command(symbols::run_search(&args)),
    }
}

/// Run a Phase 3B/3C live command, mapping structured `LiveError`s to the
/// documented process exit codes instead of the generic `1` that `Result`
/// propagation would produce.
fn run_live_command(command: cli::LiveCommand) -> Result<(), Box<dyn std::error::Error>> {
    use live::cmds::{
        CaptureAnimationTransitionArgs, CompareStaticArgs, DumpAnimationCatalogArgs,
        DumpAnimationCorpusArgs, DumpAnimationStateArgs, DumpItemIdentitiesArgs, DumpLiveItemsArgs,
        DumpPowerAnimationLinksArgs, DumpPowerIdentitiesArgs, DumpWorldObjectsArgs,
        FingerprintArgs, InspectArgs, ProbeGameplaySnapshotArgs, ProbeInstancesArgs,
        ProbeNamedTraitsArgs, RepinArgs, ValidateArgs, WalkClassesArgs,
    };
    let result = match command {
        cli::LiveCommand::Fingerprint {
            pid,
            process_name,
            out,
            modules_out,
            pretty,
        } => live::cmds::cmd_fingerprint(FingerprintArgs {
            pid,
            process_name,
            out,
            modules_out,
            pretty,
        }),
        cli::LiveCommand::ValidateAirAnchors {
            fingerprint,
            out,
            pid,
            probe_historical_candidates,
            repeat,
            delay_ms,
            pretty,
        } => live::cmds::cmd_validate_air_anchors(ValidateArgs {
            fingerprint_path: fingerprint,
            out,
            pid,
            probe_historical_candidates,
            repeat,
            delay_ms,
            pretty,
        }),
        cli::LiveCommand::RepinRuntime {
            fingerprint,
            out,
            repeat,
            delay_ms,
            pretty,
        } => live::cmds::cmd_repin_runtime(RepinArgs {
            fingerprint_path: fingerprint,
            out,
            repeat,
            delay_ms,
            pretty,
        }),
        cli::LiveCommand::InspectAvmRuntime {
            fingerprint,
            out,
            repeat,
            delay_ms,
            pretty,
        } => live::cmds::cmd_inspect_avm_runtime(InspectArgs {
            fingerprint_path: fingerprint,
            out,
            repeat,
            delay_ms,
            pretty,
        }),
        cli::LiveCommand::ProbeNamedTraits {
            fingerprint,
            out,
            profile_out,
            repeat,
            delay_ms,
            pretty,
        } => live::cmds::cmd_probe_named_traits(ProbeNamedTraitsArgs {
            fingerprint_path: fingerprint,
            out,
            profile_out,
            repeat,
            delay_ms,
            pretty,
        }),
        cli::LiveCommand::ProbeLivePools {
            fingerprint,
            out,
            max_pools,
            pretty,
        } => live::cmds::cmd_probe_live_pools(live::cmds::ProbeLivePoolsArgs {
            fingerprint_path: fingerprint,
            out,
            max_pools,
            pretty,
        }),
        cli::LiveCommand::DumpPoolAbc {
            fingerprint,
            pool_index,
            out,
        } => live::cmds::cmd_dump_pool_abc(live::cmds::DumpPoolAbcArgs {
            fingerprint_path: fingerprint,
            pool_index,
            out,
        }),
        cli::LiveCommand::WalkRuntimeClasses {
            fingerprint,
            out,
            filter,
            pool_index,
            max_classes,
            repeat,
            delay_ms,
            pretty,
        } => live::cmds::cmd_walk_runtime_classes(WalkClassesArgs {
            fingerprint_path: fingerprint,
            out,
            filter,
            pool_index,
            max_classes,
            repeat,
            delay_ms,
            pretty,
        }),
        cli::LiveCommand::ProbeInstances {
            fingerprint,
            bridge,
            out,
            max_scan_mib,
            pretty,
        } => live::cmds::cmd_probe_instances(ProbeInstancesArgs {
            fingerprint_path: fingerprint,
            bridge_path: bridge,
            out,
            max_scan_mib,
            pretty,
        }),
        cli::LiveCommand::DumpAnimationState {
            fingerprint,
            snapshot,
            class_catalog,
            power_instances,
            out,
            pretty,
        } => live::cmds::cmd_dump_animation_state(DumpAnimationStateArgs {
            fingerprint_path: fingerprint,
            snapshot_path: snapshot,
            class_catalog_path: class_catalog,
            power_instances_path: power_instances,
            out,
            pretty,
        }),
        cli::LiveCommand::CaptureAnimationTransition {
            fingerprint,
            snapshot,
            class_catalog,
            out,
            duration_ms,
            interval_ms,
            pretty,
        } => live::cmds::cmd_capture_animation_transition(CaptureAnimationTransitionArgs {
            fingerprint_path: fingerprint,
            snapshot_path: snapshot,
            class_catalog_path: class_catalog,
            out,
            duration_ms,
            interval_ms,
            pretty,
        }),
        cli::LiveCommand::DumpPowerAnimationLinks {
            fingerprint,
            power_instances,
            class_catalog,
            animation_catalog,
            out,
            pretty,
        } => live::cmds::cmd_dump_power_animation_links(DumpPowerAnimationLinksArgs {
            fingerprint_path: fingerprint,
            power_instances_path: power_instances,
            class_catalog_path: class_catalog,
            animation_catalog_path: animation_catalog,
            out,
            pretty,
        }),
        cli::LiveCommand::DumpAnimationCorpus {
            fingerprint,
            class_catalog,
            out,
            max_scan_mib,
            pretty,
        } => live::cmds::cmd_dump_animation_corpus(DumpAnimationCorpusArgs {
            fingerprint_path: fingerprint,
            class_catalog_path: class_catalog,
            out,
            max_scan_mib,
            pretty,
        }),
        cli::LiveCommand::DumpAnimationCatalog {
            fingerprint,
            snapshot,
            class_catalog,
            out,
            pretty,
        } => live::cmds::cmd_dump_animation_catalog(DumpAnimationCatalogArgs {
            fingerprint_path: fingerprint,
            snapshot_path: snapshot,
            class_catalog_path: class_catalog,
            out,
            pretty,
        }),
        cli::LiveCommand::DumpLiveItems {
            fingerprint,
            class_catalog,
            out,
            max_scan_mib,
            pretty,
        } => live::cmds::cmd_dump_live_items(DumpLiveItemsArgs {
            fingerprint_path: fingerprint,
            class_catalog_path: class_catalog,
            out,
            max_scan_mib,
            pretty,
        }),
        cli::LiveCommand::DumpWorldObjects {
            fingerprint,
            class_catalog,
            out,
            max_scan_mib,
            pretty,
        } => live::cmds::cmd_dump_world_objects(DumpWorldObjectsArgs {
            fingerprint_path: fingerprint,
            class_catalog_path: class_catalog,
            out,
            max_scan_mib,
            pretty,
        }),
        cli::LiveCommand::DumpItemIdentities {
            fingerprint,
            class_catalog,
            out,
            max_scan_mib,
            pretty,
        } => live::cmds::cmd_dump_item_identities(DumpItemIdentitiesArgs {
            fingerprint_path: fingerprint,
            class_catalog_path: class_catalog,
            out,
            max_scan_mib,
            pretty,
        }),
        cli::LiveCommand::DumpPowerIdentities {
            fingerprint,
            instances,
            out,
            pretty,
        } => live::cmds::cmd_dump_power_identities(DumpPowerIdentitiesArgs {
            fingerprint_path: fingerprint,
            instances_path: instances,
            out,
            pretty,
        }),
        cli::LiveCommand::ProbeGameplaySnapshot {
            fingerprint,
            roots,
            bridge,
            class_catalog,
            out,
            repeat,
            delay_ms,
            continue_after_active,
            skip_vtable_refresh,
            pretty,
        } => live::cmds::cmd_probe_gameplay_snapshot(ProbeGameplaySnapshotArgs {
            fingerprint_path: fingerprint,
            roots_path: roots,
            bridge_path: bridge,
            class_catalog_path: class_catalog,
            out,
            repeat,
            delay_ms,
            continue_after_active,
            skip_vtable_refresh,
            pretty,
        }),
        cli::LiveCommand::CompareRuntimeStatic {
            runtime,
            static_dump,
            out,
            pretty,
        } => live::cmds::cmd_compare_runtime_static(CompareStaticArgs {
            runtime_path: runtime,
            static_path: static_dump,
            out,
            pretty,
        }),
        // -- platform upgrade foundation (stubbed; BhError exit codes) --
        cli::LiveCommand::Status(args) => platform_as_live(snapshot::run_live_status(&args)),
        cli::LiveCommand::Modules(args) => platform_as_live(snapshot::run_live_modules(&args)),
        cli::LiveCommand::VerifyBuild(args) => {
            platform_as_live(snapshot::run_live_verify_build(&args))
        }
        cli::LiveCommand::Resolve(args) => platform_as_live(snapshot::run_live_resolve(&args)),
        cli::LiveCommand::Snapshot(args) => platform_as_live(snapshot::run_live_snapshot(&args)),
    };
    match result {
        Ok(()) => Ok(()),
        Err(e) => {
            eprintln!("live: {e}");
            std::process::exit(e.exit_code());
        }
    }
}

fn collect_as_files(dir: &std::path::Path) -> std::io::Result<Vec<std::path::PathBuf>> {
    let mut files = Vec::new();
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                files.extend(collect_as_files(&path)?);
            } else if path.extension().and_then(|e| e.to_str()) == Some("as") {
                files.push(path);
            }
        }
    }
    Ok(files)
}

fn cmd_inventory(
    input: &std::path::Path,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let as_files = collect_as_files(input)?;
    let mut classes = 0u64;
    let mut interfaces = 0u64;
    let helpers = 0u64;
    let mut no_decl = 0u64;
    let mut malformed = 0u64;
    let mut read_errors = 0u64;
    let mut duplicate_qnames = 0u64;
    let mut file_entries = Vec::new();
    let mut seen_qnames: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut warnings = Vec::new();
    let mut qname_to_file: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let iface_re = regex::Regex::new(r"public\s+interface\s+(\S+)")?;

    for path in &as_files {
        let rel = path
            .strip_prefix(input)
            .unwrap_or(path)
            .display()
            .to_string()
            .replace('\\', "/");
        let body = match std::fs::read_to_string(path) {
            Ok(b) => b,
            Err(e) => {
                read_errors += 1;
                file_entries.push(serde_json::json!({"path":rel,"classification":"read_error","error":e.to_string()}));
                continue;
            }
        };

        // Check for interface first
        if let Some(cap) = iface_re.captures(&body) {
            let qname = cap.get(1).unwrap().as_str().to_string();
            interfaces += 1;
            if seen_qnames.contains(&qname) {
                duplicate_qnames += 1;
                warnings.push(format!(
                    "duplicate qname: {qname} ({} and {})",
                    qname_to_file.get(&qname).unwrap_or(&"?".into()),
                    rel
                ));
            }
            seen_qnames.insert(qname.clone());
            qname_to_file.insert(qname.clone(), rel.clone());
            file_entries
                .push(serde_json::json!({"path":rel,"qname":qname,"classification":"interface"}));
            continue;
        }

        match static_analysis::parse_as3_source(&body) {
            Ok(cs) => {
                let qname = &cs.qname;
                if seen_qnames.contains(qname) {
                    duplicate_qnames += 1;
                    warnings.push(format!(
                        "duplicate qname: {qname} ({} and {})",
                        qname_to_file.get(qname).unwrap_or(&"?".into()),
                        rel
                    ));
                }
                seen_qnames.insert(qname.clone());
                qname_to_file.insert(qname.clone(), rel.clone());
                classes += 1;
                file_entries
                    .push(serde_json::json!({"path":rel,"qname":qname,"classification":"class"}));
            }
            Err(static_analysis::ParseError::NoClassFound) => {
                no_decl += 1;
                file_entries.push(
                    serde_json::json!({"path":rel,"classification":"no_supported_declaration"}),
                );
            }
            Err(_) => {
                malformed += 1;
                file_entries.push(serde_json::json!({"path":rel,"classification":"malformed"}));
            }
        }
    }

    let output = serde_json::json!({
        "schema_version":"1","input_root":"gamefiles",
        "total_entries":as_files.len(),"directories":0,"as_files":as_files.len(),
        "classes":classes,"interfaces":interfaces,"namespace_or_package_helpers":helpers,
        "no_supported_declaration":no_decl,"malformed":malformed,"read_errors":read_errors,
        "duplicate_qnames":duplicate_qnames,"other_files":0,
        "files":file_entries,"warnings":warnings
    });
    let mut f = std::fs::File::create(out)?;
    f.write_all(serde_json::to_string_pretty(&output)?.as_bytes())?;
    f.write_all(b"\n")?;
    let mut manifest = model::make_run_manifest();
    manifest.commands.push(model::ManifestCommand {
        command: format!(
            "inventory --input {} --out {}",
            input.display(),
            out.display()
        ),
        exit_code: 0,
    });
    manifest.inputs.push(model::RunManifestInput {
        logical_name: "gamefiles".into(),
        absolute_path: input.display().to_string(),
        sha256: model::input_sha256(input),
    });
    manifest.outputs.push(model::ManifestOutput {
        path: out.display().to_string(),
        sha256: model::file_sha256(out),
    });
    let mpath = out.with_file_name("run_manifest.json");
    std::fs::write(&mpath, serde_json::to_string_pretty(&manifest)?)?;
    println!(
        "inventory: {} .as files, {} classes, {} interfaces, {} malformed -> {}",
        as_files.len(),
        classes,
        interfaces,
        malformed,
        out.display()
    );
    Ok(())
}

fn cmd_analyze_as3(
    input: &std::path::Path,
    out: &std::path::Path,
    filter: Option<&str>,
    pretty: bool,
    emit_rust: Option<&std::path::Path>,
    warnings_out: Option<&std::path::Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = static_analysis::analyze_swf_scripts(input)
        .map_err(|e| error::DumperError::Analysis(e.to_string()))?;
    let report = if let Some(re_str) = filter {
        let re = regex::Regex::new(re_str)?;
        let mut f = report;
        f.classes.retain(|q, _| re.is_match(q));
        f
    } else {
        report
    };
    if let Some(wp) = warnings_out {
        let mut f = std::fs::File::create(wp)?;
        for w in &report.warnings {
            writeln!(f, "{w}")?;
        }
    }
    let json = if pretty {
        serde_json::to_string_pretty(&report)?
    } else {
        serde_json::to_string(&report)?
    };
    std::fs::write(out, format!("{json}\n"))?;
    if let Some(rp) = emit_rust {
        output::rust::write_to_file(&report, rp)?;
    }
    let mut manifest = model::make_run_manifest();
    manifest.commands.push(model::ManifestCommand {
        command: format!(
            "analyze-as3 --input {} --out {}",
            input.display(),
            out.display()
        ),
        exit_code: 0,
    });
    manifest.inputs.push(model::RunManifestInput {
        logical_name: "gamefiles".into(),
        absolute_path: input.display().to_string(),
        sha256: model::input_sha256(input),
    });
    manifest.outputs.push(model::ManifestOutput {
        path: out.display().to_string(),
        sha256: model::file_sha256(out),
    });
    std::fs::write(
        out.with_file_name("run_manifest.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;
    println!(
        "analyze-as3: {} classes, {} warnings -> {}",
        report.classes.len(),
        report.warnings.len(),
        out.display()
    );
    Ok(())
}

fn cmd_discover_player(
    input: &std::path::Path,
    out: &std::path::Path,
    reference: Option<&std::path::Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = static_analysis::discover(input, reference)?;
    std::fs::write(out, format!("{}\n", serde_json::to_string_pretty(&report)?))?;
    if let Some(w) = &report.winner {
        println!(
            "discover-player: winner={} score={} confidence={:?} -> {}",
            w.qname,
            w.score,
            w.confidence,
            out.display()
        );
    } else {
        println!(
            "discover-player: no winner, {} candidates -> {}",
            report.candidates.len(),
            out.display()
        );
    }
    Ok(())
}

fn cmd_compare_references(
    dump_path: &std::path::Path,
    player_layout_path: &std::path::Path,
    message_path: &std::path::Path,
    tamarin_path: Option<&std::path::Path>,
    stable_path: Option<&std::path::Path>,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let dump: model::DumpReport = serde_json::from_str(&std::fs::read_to_string(dump_path)?)?;
    let combined = reference::comparison::run_full_comparison(
        &dump,
        Some(player_layout_path),
        tamarin_path,
        Some(message_path),
        stable_path,
    )?;
    std::fs::write(
        out,
        format!("{}\n", serde_json::to_string_pretty(&combined)?),
    )?;
    println!(
        "compare-references: {} structural match(es), {} tamarin consts, {} msg records, {} stable refs -> {}",
        combined.player_layout.structural_matches.len(),
        combined.tamarin.constants_parsed,
        combined.message_txt.records_parsed,
        combined.stable_reference.records.len(),
        out.display()
    );
    Ok(())
}

fn cmd_analyze_swf(
    input: &std::path::Path,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = static_analysis::analyze_swf_file(input)
        .map_err(|e| error::DumperError::Abc(e.to_string()))?;
    std::fs::write(out, format!("{}\n", serde_json::to_string_pretty(&report)?))?;
    println!(
        "analyze-swf: {} classes, {} abc block(s), {} warning(s) -> {}",
        report.classes.len(),
        report.abc_blocks.len(),
        report.warnings.len(),
        out.display()
    );
    Ok(())
}

fn cmd_analyze_abc(
    input: &std::path::Path,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = static_analysis::analyze_abc_file(input)
        .map_err(|e| error::DumperError::Abc(e.to_string()))?;
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(out, format!("{}\n", serde_json::to_string_pretty(&report)?))?;
    println!(
        "analyze-abc: {} classes, ABC {}/{}, {} warning(s) sha256={} -> {}",
        report.classes.len(),
        report.minor_version,
        report.major_version,
        report.warnings.len(),
        report.input_sha256,
        out.display()
    );
    Ok(())
}

fn cmd_bridge_runtime_semantics(
    runtime_path: &std::path::Path,
    abc_analysis_path: &std::path::Path,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let runtime: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(runtime_path)?)?;
    let abc: static_analysis::abc::RawAbcDumpReport =
        serde_json::from_str(&std::fs::read_to_string(abc_analysis_path)?)?;
    let report = static_analysis::semantic_bridge::build_semantic_traits_bridge(&runtime, &abc)
        .map_err(error::DumperError::Analysis)?;
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(out, format!("{}\n", serde_json::to_string_pretty(&report)?))?;
    println!(
        "bridge-runtime-semantics: {} mapping(s), gameplay_pool={} abc_sha256={} -> {}",
        report.mappings.len(),
        report.gameplay_pool_address,
        report.abc_sha256,
        out.display()
    );
    Ok(())
}

fn cmd_verify_static(
    as3_path: &std::path::Path,
    abc_path: &std::path::Path,
    out: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let as3_dump: model::DumpReport = serde_json::from_str(&std::fs::read_to_string(as3_path)?)?;
    let abc_dump: static_analysis::AbcDumpReport =
        serde_json::from_str(&std::fs::read_to_string(abc_path)?)?;
    let report = static_analysis::verify_static(
        &as3_dump,
        &abc_dump,
        &as3_path.display().to_string(),
        &abc_path.display().to_string(),
    );
    std::fs::write(out, format!("{}\n", serde_json::to_string_pretty(&report)?))?;
    let s = &report.summary;
    println!(
        "verify-static: {} exact, {} structural, {} order, {} mismatch, {} missing-as3, {} missing-abc -> {}",
        s.exact_matches,
        s.structural_matches,
        s.field_order_mismatches,
        s.mismatches,
        s.missing_from_as3,
        s.missing_from_abc,
        out.display()
    );
    Ok(())
}
