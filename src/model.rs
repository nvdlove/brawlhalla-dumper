//! Core data model types for the standalone Brawlhalla dumper.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Canonical analysis report — no run-specific data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DumpReport {
    pub schema_version: String,
    #[serde(default)]
    pub source_kind: SourceKind,
    #[serde(default)]
    pub classes: BTreeMap<String, ClassEntry>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Run-specific metadata, separate from canonical analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunManifest {
    pub schema_version: String,
    pub tool_version: String,
    pub generated_at_utc: String,
    pub git_commit: String,
    pub working_directory: String,
    #[serde(default)]
    pub commands: Vec<ManifestCommand>,
    #[serde(default)]
    pub inputs: Vec<RunManifestInput>,
    #[serde(default)]
    pub outputs: Vec<ManifestOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestCommand {
    pub command: String,
    #[serde(default)]
    pub exit_code: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunManifestInput {
    pub logical_name: String,
    pub absolute_path: String,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestOutput {
    pub path: String,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    #[default]
    DecompiledAs3,
    DirectAbc,
    Mixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEntry {
    #[serde(default)]
    pub qname: String,
    pub super_qname: Option<String>,
    pub instance_size: InstanceSize,
    pub pools: PoolLayout,
    pub slots: Vec<SlotEntry>,
    /// Interfaces implemented by this class (`implements IFoo, IBar`),
    /// preserved in declaration order.
    #[serde(default)]
    pub interfaces: Vec<String>,
    #[serde(default)]
    pub methods: Vec<MethodEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSize {
    pub value: usize,
    pub hex: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolLayout {
    pub u32_count: u32,
    pub atom_count: u32,
    pub double_count: u32,
    pub u32_start: String,
    pub atom_start: String,
    pub double_start: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotEntry {
    pub name: String,
    pub r#type: String,
    pub slot: u32,
    pub offset: SlotOffset,
    pub kind: SlotKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotOffset {
    pub value: usize,
    pub hex: String,
    #[serde(default)]
    pub category: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    U32,
    Atom,
    Double,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEntry {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jit_addr: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abc_offset: Option<String>,
}

pub fn fmt_hex(addr: usize) -> String {
    format!("0x{:X}", addr)
}

/// SHA-256 hex digest of a file's contents.
pub fn file_sha256(path: &std::path::Path) -> String {
    use sha2::{Digest, Sha256};
    match std::fs::read(path) {
        Ok(bytes) => {
            let mut h = Sha256::new();
            h.update(&bytes);
            let out = h.finalize();
            out.iter().map(|b| format!("{b:02x}")).collect()
        }
        Err(_) => String::new(),
    }
}

/// Convert days since 1970-01-01 to a (year, month, day) civil date.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Current time as an ISO-8601 UTC timestamp, dependency-free.
pub fn utc_now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// Current repository HEAD commit, or "unknown" outside a git checkout.
pub fn git_head() -> String {
    match std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "unknown".into(),
    }
}

fn collect_rel(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_rel(root, &p, out);
            } else if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.display().to_string().replace('\\', "/"));
            }
        }
    }
}

/// Deterministic SHA-256 over the sorted relative paths of a directory tree.
pub fn dir_manifest_sha256(dir: &std::path::Path) -> String {
    use sha2::{Digest, Sha256};
    let mut rels = Vec::new();
    collect_rel(dir, dir, &mut rels);
    rels.sort();
    let mut h = Sha256::new();
    for r in rels {
        h.update(r.as_bytes());
        h.update(b"\n");
    }
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hash a manifest input: directories get a path-manifest hash, files get content SHA-256.
pub fn input_sha256(path: &std::path::Path) -> String {
    if path.is_dir() {
        dir_manifest_sha256(path)
    } else {
        file_sha256(path)
    }
}

/// Create an empty run manifest shell for the current execution.
pub fn make_run_manifest() -> RunManifest {
    RunManifest {
        schema_version: "1".into(),
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        generated_at_utc: utc_now_iso(),
        git_commit: git_head(),
        working_directory: std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        commands: vec![],
        inputs: vec![],
        outputs: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_hex_uppercase_no_pad() {
        assert_eq!(fmt_hex(0x570), "0x570");
        assert_eq!(fmt_hex(0xD4), "0xD4");
        assert_eq!(fmt_hex(0), "0x0");
    }

    #[test]
    fn report_roundtrips() {
        let report = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        let json = serde_json::to_string(&report).unwrap();
        let parsed: DumpReport = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.schema_version, "1");
    }

    #[test]
    fn deserializes_old_player_layout_format() {
        let old_json = r#"{"schema_version":"1","captured_at":"@0","air_dll_hash":"x","air_dll_base":"0x0","process":{"pid":0,"exe":"<from-swf>"},"static_chains":{"avmcore_slot":"","atom_static_getter":"","classclosure_first_atom":""},"classes":{},"engine_functions":{},"warnings":[]}"#;
        let report: DumpReport = serde_json::from_str(old_json).unwrap();
        assert_eq!(report.schema_version, "1");
        assert!(report.classes.is_empty());
    }
}
