use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "brawlhalla-dumper",
    version,
    about = "Standalone static Brawlhalla dumper"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
    #[command(flatten)]
    pub globals: GlobalArgs,
}

/// Global flags accepted by every subcommand (clap `global = true`).
///
/// Subcommand-local args with the same id (e.g. the legacy `--input` on
/// `inventory`) shadow the global for that subcommand; the parsed value is
/// still visible here. Platform-upgrade modules receive these through a
/// `#[command(flatten)] pub globals: GlobalArgs` field of their own Args
/// struct.
#[derive(clap::Args, Debug, Clone, Default)]
pub struct GlobalArgs {
    /// Input target (PE binary, artifact, or directory; meaning is
    /// subcommand-specific).
    #[arg(long, global = true, value_name = "PATH")]
    pub input: Option<PathBuf>,
    /// Output artifact path (meaning is subcommand-specific).
    #[arg(long, global = true, value_name = "PATH")]
    pub output: Option<PathBuf>,
    /// Emit machine-readable JSON on stdout.
    #[arg(long, global = true)]
    pub json: bool,
    /// Suppress non-essential stdout output.
    #[arg(long, global = true)]
    pub quiet: bool,
    /// Increase diagnostic verbosity.
    #[arg(long, global = true)]
    pub verbose: bool,
    /// Expected build id (`brawlhalla-<arch>-<ts>-<sha12>`) for
    /// build-scoped commands.
    #[arg(long, global = true, value_name = "BUILD_ID")]
    pub build_id: Option<String>,
    /// Explicit `bh-dumper.toml` config path (read-side settings only).
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Command {
    Inventory {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    AnalyzeAs3 {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        filter: Option<String>,
        #[arg(long)]
        pretty: bool,
        #[arg(long)]
        emit_rust: Option<PathBuf>,
        #[arg(long)]
        warnings: Option<PathBuf>,
    },
    DiscoverPlayer {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        reference: Option<PathBuf>,
    },
    CompareReferences {
        #[arg(long)]
        dump: PathBuf,
        #[arg(long)]
        player_layout: PathBuf,
        #[arg(long)]
        message: PathBuf,
        #[arg(long)]
        tamarin: Option<PathBuf>,
        #[arg(long)]
        stable: Option<PathBuf>,
        #[arg(short, long)]
        out: PathBuf,
    },
    AnalyzeSwf {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Analyze an already-extracted raw AVM2 ABC buffer.
    AnalyzeAbc {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Join build-scoped semantic ABC identities to a saved validated runtime class catalog.
    BridgeRuntimeSemantics {
        #[arg(long)]
        runtime: PathBuf,
        #[arg(long = "abc-analysis")]
        abc_analysis: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    VerifyStatic {
        #[arg(long)]
        as3: PathBuf,
        #[arg(long)]
        abc: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Generate the build-scoped read-only semantic manifest consumed by the self-healing CE table generator.
    GenerateCeManifest {
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Generate an address-free human-readable semantic offset dump from a validated CE manifest.
    DumpOffsets {
        #[arg(long)]
        manifest: PathBuf,
        /// Render recipes for an exact supported build without carrying runtime evidence.
        #[arg(long)]
        for_gameplay_abc_sha256: Option<String>,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Generate the read-only Phase 4C Cheat Engine table from a validated semantic manifest.
    GenerateCeTable {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Phase 4D: reacquire a fresh same-build runtime epoch and regenerate the CE table end-to-end.
    CeRebind {
        #[arg(long = "out-dir")]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 646)]
        pool_index: u32,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 5: one-command self-healing current-build runtime dump with fail-closed acceptance.
    SelfHealDump {
        #[arg(long = "out-dir")]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 646)]
        pool_index: u32,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7B: complete stable PowerType property catalog from exhaustive identity + Phase 4N provenance.
    PowerCatalog {
        #[command(subcommand)]
        command: PowerCatalogCommand,
    },
    /// Phase 6E: offline PowerType knowledge base build, query, and diff.
    PowerKnowledge {
        #[command(subcommand)]
        command: PowerKnowledgeCommand,
    },
    /// Phase 6D: canonical semantic database build and query.
    Database {
        #[command(subcommand)]
        command: DatabaseCommand,
    },
    /// Phase 6C: semantic confidence and provenance assessment.
    Confidence {
        #[command(subcommand)]
        command: ConfidenceCommand,
    },
    /// Phase 6B: normalized build-history capture and deterministic semantic diff.
    History {
        #[command(subcommand)]
        command: HistoryCommand,
    },
    /// Phase 6A operator workflow: cheap status and friendly dump entry points.
    Operator {
        #[command(subcommand)]
        command: OperatorCommand,
    },
    /// Exercise the Phase 3A read-only live-memory design on deterministic
    /// fake memory. Performs no process access.
    LiveDesignCheck {
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Phase 3B/3C live read-only backend (Windows).
    Live {
        #[command(subcommand)]
        command: LiveCommand,
    },
    // -- platform upgrade foundation --
    // Each variant delegates to its owning module's Args struct; all of
    // them also accept the GlobalArgs flags.
    /// Compute the deterministic build identity of a PE binary.
    Fingerprint(crate::core::build_id::FingerprintArgs),
    /// PE header/section/import intelligence for a target binary.
    Pe(crate::pe::PeArgs),
    /// List cataloged classes.
    Classes(crate::native::ClassesArgs),
    /// Inspect one class by name.
    Class(crate::native::ClassArgs),
    /// List cataloged methods.
    Methods(crate::native::MethodsArgs),
    /// Inspect one method by name.
    Method(crate::native::MethodArgs),
    /// Build/query the native function catalog.
    Functions(crate::native::FunctionsArgs),
    /// String discovery and references.
    Strings(crate::native::StringsArgs),
    /// Cross-reference graph over the native catalog.
    Xrefs(crate::native::XrefsArgs),
    /// Structure layout inference.
    Layouts(crate::layout::LayoutsArgs),
    /// Validate and emit the known-offset table.
    Offsets(crate::offsets::OffsetsArgs),
    /// Inspect/validate one known-offset record.
    Offset(crate::offsets::OffsetArgs),
    /// Derive/verify AOB signatures for the catalog.
    Signatures(crate::signatures::SignaturesArgs),
    /// Derive/verify the signature of one symbol.
    Signature(crate::signatures::SignatureArgs),
    /// Emit the unified symbol database.
    Symbols(crate::symbols::SymbolsArgs),
    /// Run the full read-only static pipeline.
    Dump(crate::dump::DumpArgs),
    /// Compare two builds and classify symbol migrations.
    Compare(crate::migration::CompareArgs),
    /// Re-run the pipeline for a new build and reconcile history.
    Update(crate::dump::UpdateArgs),
    /// Build-history database operations.
    Builds(crate::builds::BuildsArgs),
    /// Read-only runtime snapshot files.
    Snapshot(crate::snapshot::SnapshotArgs),
    /// Verify previously accepted artifacts against a build.
    Verify(crate::migration::VerifyArgs),
    /// Environment and toolchain self-diagnosis.
    Doctor(crate::doctor::DoctorArgs),
    /// Substring search across the unified symbol database.
    Search(crate::symbols::SearchArgs),
}

#[derive(Subcommand)]
pub enum LiveCommand {
    /// Fingerprint the running Brawlhalla process + loaded Adobe AIR runtime.
    /// Read-only: process identity, module enumeration, PE headers only.
    Fingerprint {
        #[arg(long)]
        pid: Option<u32>,
        #[arg(long)]
        process_name: Option<String>,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        modules_out: Option<PathBuf>,
        #[arg(long)]
        pretty: bool,
    },
    /// Empirically validate the historical Adobe AIR runtime anchors against
    /// the live process. Read-only. Strict by default; add
    /// --probe-historical-candidates for the explicit diagnostic probe.
    ValidateAirAnchors {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pid: Option<u32>,
        #[arg(long)]
        probe_historical_candidates: bool,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long, default_value_t = 100)]
        delay_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Repin the PlayerToplevelâ†’PlayerAvmCore back-reference (Route A) by a
    /// bounded scan of the validated T object. Read-only.
    RepinRuntime {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long, default_value_t = 100)]
        delay_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Inspect the AVM runtime metadata graph (active pool, AbcEnv, Domain,
    /// namespaces) from the validated roots. Read-only.
    InspectAvmRuntime {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long, default_value_t = 100)]
        delay_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 3C.1: bounded header probe + layout repin of
    /// PoolObject::namedTraits as a MultinameTraitsHashtable. Read-only.
    ProbeNamedTraits {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        profile_out: Option<PathBuf>,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long, default_value_t = 100)]
        delay_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Enumerate AvmCore livePools and sample each validated PoolObject registry. Read-only.
    ProbeLivePools {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 128)]
        max_pools: usize,
        #[arg(long)]
        pretty: bool,
    },
    /// Extract the exact ABC ScriptBuffer for one validated AvmCore live-pool index. Read-only.
    DumpPoolAbc {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        pool_index: usize,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Walk the runtime class registry (gated on pool + string + traits pins).
    /// Read-only; refuses structurally if the metadata chain is not validated.
    WalkRuntimeClasses {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        filter: Option<String>,
        /// Select an epoch-local AvmCore livePools index instead of the builtin pool.
        #[arg(long)]
        pool_index: Option<usize>,
        #[arg(long, default_value_t = 256)]
        max_classes: usize,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long, default_value_t = 100)]
        delay_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 3D: bounded read-only discovery of concrete ScriptObject instances
    /// from the build-scoped semantic Traits bridge.
    ProbeInstances {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        bridge: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 512)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7D: decode the validated local Entity visual animation state. Read-only and address-free.
    DumpAnimationState {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(long = "power-instances")]
        power_instances: Option<PathBuf>,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7D: fast passive animation/Power transition capture from a validated local Entity.
    CaptureAnimationTransition {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 8000)]
        duration_ms: u64,
        #[arg(long, default_value_t = 16)]
        interval_ms: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7E: enumerate the authenticated current animation registry. Read-only and address-free.
    /// Phase 7E: revalidate authenticated PowerTypes and publish stable Power -> CastAnim links.
    DumpPowerAnimationLinks {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long = "power-instances")]
        power_instances: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(long = "animation-catalog")]
        animation_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7F: discover every loaded animation registry and publish a stable address-free corpus.
    DumpAnimationCorpus {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    DumpAnimationCatalog {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        snapshot: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7C: discover live spawned items/gadgets and decode stable read-only state.
    DumpLiveItems {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7C: discover stable ItemSpawn/Hazard/MovingPlatform state. Read-only and address-free.
    DumpWorldObjects {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7C: exhaustively discover current ItemType instances and decode stable ItemID/name/weapon identity. Read-only.
    DumpItemIdentities {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long = "class-catalog")]
        class_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 7A: decode all PowerID/name identities from a current authenticated PowerType instance scan. Read-only.
    DumpPowerIdentities {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        instances: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Phase 3D: cheaply revalidate saved GameType/Camera roots and snapshot
    /// roster/local-controlled-Entity state without rescanning the heap.
    ProbeGameplaySnapshot {
        #[arg(long)]
        fingerprint: PathBuf,
        #[arg(long)]
        roots: PathBuf,
        #[arg(long)]
        bridge: PathBuf,
        /// Optional Phase 4A validated runtime class catalog for typed combat/weapon subobjects.
        #[arg(long)]
        class_catalog: Option<PathBuf>,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1)]
        repeat: usize,
        #[arg(long, default_value_t = 250)]
        delay_ms: u64,
        /// Keep collecting the bounded repeat window after active local control is observed.
        #[arg(long)]
        continue_after_active: bool,
        /// Skip the expensive current-Traits VTable refresh scan and reuse the already-proven saved current-epoch Entity VTable. Intended only for bounded transition soaks after PID/start-time/AIR identity has been revalidated.
        #[arg(long)]
        skip_vtable_refresh: bool,
        #[arg(long)]
        pretty: bool,
    },
    /// Compare runtime class metadata to the static AS3 dump (metadata-only).
    CompareRuntimeStatic {
        #[arg(long)]
        runtime: PathBuf,
        #[arg(long = "static")]
        static_dump: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    // -- platform upgrade foundation --
    // New platform `live` surface; implemented by the snapshot/live wave
    // (stubs return NOT_IMPLEMENTED). Existing variants above are
    // untouched.
    /// Platform: read-only live status overview.
    Status(crate::snapshot::LiveStatusArgs),
    /// Platform: list modules loaded by the live process.
    Modules(crate::snapshot::LiveModulesArgs),
    /// Platform: verify the running process matches the expected build.
    VerifyBuild(crate::snapshot::LiveVerifyBuildArgs),
    /// Platform: resolve a symbol to a module+RVA in the live process.
    Resolve(crate::snapshot::LiveResolveArgs),
    /// Platform: capture a read-only snapshot from the live process.
    Snapshot(crate::snapshot::LiveSnapshotArgs),
}

#[derive(Subcommand)]
pub enum OperatorCommand {
    /// Cheap read-only current-build/readiness status. Does not perform a full dump.
    Status {
        #[arg(long = "out-dir", default_value = "output/phase6/current")]
        out_dir: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Friendly one-command entry point to the frozen Phase 5 self-healing dumper.
    Dump {
        #[arg(long = "out-dir", default_value = "output/phase6/current")]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 646)]
        pool_index: u32,
        #[arg(long, default_value_t = 1024)]
        max_scan_mib: u64,
        #[arg(long)]
        pretty: bool,
    },
}

#[derive(Subcommand)]
pub enum HistoryCommand {
    /// Capture normalized build semantics from a sealed dump directory.
    Capture {
        #[arg(long = "input-dir")]
        input_dir: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Diff two normalized build-history records.
    Diff {
        #[arg(long)]
        old: PathBuf,
        #[arg(long)]
        new: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
}

#[derive(Subcommand)]
pub enum ConfidenceCommand {
    /// Assess semantic confidence for one normalized build-history record.
    Assess {
        #[arg(long)]
        history: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Compare semantic confidence across two normalized build-history records.
    Compare {
        #[arg(long)]
        old: PathBuf,
        #[arg(long)]
        new: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
}

#[derive(Subcommand)]
pub enum DatabaseCommand {
    /// Build one canonical semantic database from normalized history, confidence, and an optional read-only semantic manifest.
    Build {
        #[arg(long)]
        history: PathBuf,
        #[arg(long)]
        confidence: PathBuf,
        #[arg(long)]
        manifest: Option<PathBuf>,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Query the canonical database by semantic name, runtime QName, class QName, field QName, symbol id, or group.
    Query {
        #[arg(long)]
        database: PathBuf,
        #[arg(long)]
        term: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        pretty: bool,
    },
}

#[derive(Subcommand)]
pub enum PowerKnowledgeCommand {
    /// Build the current-build PowerType knowledge base from sealed evidence.
    Build {
        #[arg(long)]
        database: PathBuf,
        #[arg(long = "population")]
        population: PathBuf,
        #[arg(long = "identified-catalog")]
        identified_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
    /// Query by numeric PowerID or case-insensitive Power name text.
    Query {
        #[arg(long)]
        knowledge: PathBuf,
        #[arg(long)]
        term: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        pretty: bool,
    },
    /// Diff two PowerType knowledge bases.
    Diff {
        #[arg(long)]
        old: PathBuf,
        #[arg(long)]
        new: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
}

#[derive(Subcommand)]
pub enum PowerCatalogCommand {
    /// Build the complete 3709-entry propagation/facing catalog for the pinned build.
    Build {
        #[arg(long = "identity-catalog")]
        identity_catalog: PathBuf,
        #[arg(long = "nondefault-catalog")]
        nondefault_catalog: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        pretty: bool,
    },
}
