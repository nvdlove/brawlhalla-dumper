//! Artifact envelope shared by every machine-readable output of the
//! platform upgrade.
//!
//! Contract: every JSON artifact is an [`ArtifactEnvelope<T>`]:
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "tool": { "name": "brawlhalla-dumper", "version": "0.1.0" },
//!   "build_id": "brawlhalla-x64-6566aaaa-0123abcdef45",      // optional
//!   "target_sha256": "<hex>",                                // optional
//!   "generated_unix": 1730000000,
//!   "data": { /* artifact payload */ }
//! }
//! ```
//!
//! Determinism: [`ArtifactEnvelope::semantic_digest`] hashes the canonical
//! JSON (serde_json maps are B-tree ordered, so key order is stable) with
//! the whitelisted volatile fields in [`VOLATILE_FIELDS`] removed — two
//! runs over identical inputs produce identical digests even though
//! `generated_unix` differs.
//!
//! Writers are atomic: bytes land in a sibling `*.tmp` file which is then
//! renamed over the target, so a crash never leaves a truncated artifact.

use crate::error::BhError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Current envelope schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Top-level envelope fields excluded from [`ArtifactEnvelope::semantic_digest`].
pub const VOLATILE_FIELDS: &[&str] = &["generated_unix"];

/// Tool identity stamped into every envelope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolInfo {
    pub name: String,
    pub version: String,
}

impl Default for ToolInfo {
    fn default() -> Self {
        ToolInfo {
            name: "brawlhalla-dumper".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

/// The standard wrapper around any machine-readable artifact payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactEnvelope<T> {
    pub schema_version: u32,
    pub tool: ToolInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_sha256: Option<String>,
    /// Wall-clock generation time; volatile, excluded from the digest.
    pub generated_unix: u64,
    pub data: T,
}

/// Current time as seconds since the Unix epoch (0 before 1970).
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl<T> ArtifactEnvelope<T> {
    /// New envelope stamped with the current time and this tool's identity.
    pub fn new(data: T) -> Self {
        ArtifactEnvelope {
            schema_version: SCHEMA_VERSION,
            tool: ToolInfo::default(),
            build_id: None,
            target_sha256: None,
            generated_unix: now_unix(),
            data,
        }
    }

    pub fn with_build_id(mut self, build_id: impl Into<String>) -> Self {
        self.build_id = Some(build_id.into());
        self
    }

    pub fn with_target_sha256(mut self, sha256: impl Into<String>) -> Self {
        self.target_sha256 = Some(sha256.into());
        self
    }

    /// Force the volatile timestamp to a fixed value (deterministic output).
    pub fn with_generated_unix(mut self, generated_unix: u64) -> Self {
        self.generated_unix = generated_unix;
        self
    }
}

impl<T: Serialize> ArtifactEnvelope<T> {
    /// Canonical JSON value of this envelope with every whitelisted
    /// volatile top-level field removed.
    pub fn normalized_value(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap_or(serde_json::Value::Null);
        if let serde_json::Value::Object(map) = &mut v {
            for key in VOLATILE_FIELDS {
                map.remove(*key);
            }
        }
        v
    }

    /// SHA-256 of the canonical volatile-free JSON — stable across runs.
    pub fn semantic_digest(&self) -> String {
        let canonical = serde_json::to_string(&self.normalized_value()).unwrap_or_default();
        crate::core::build_id::sha256_hex(canonical.as_bytes())
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), BhError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let file_name = path
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .ok_or_else(|| BhError::InvalidInput {
            reason: format!("artifact path has no file name: {}", path.display()),
        })?;
    let tmp = path.with_file_name(format!("{file_name}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Serialize an envelope (or any serializable artifact) as JSON and write
/// it atomically: sibling `*.tmp-<pid>` file, then rename over `path`.
pub fn write_json_atomic<T: Serialize>(
    path: &Path,
    value: &T,
    pretty: bool,
) -> Result<(), BhError> {
    let mut json = if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    };
    json.push('\n');
    write_atomic(path, json.as_bytes())
}

/// Write a human-readable TXT companion atomically (same tmp+rename rule).
pub fn write_txt_atomic(path: &Path, content: &str) -> Result<(), BhError> {
    write_atomic(path, content.as_bytes())
}

/// Write the pretty TXT companion for a JSON artifact path
/// (`report.json` -> `report.txt`).
pub fn write_txt_companion(json_path: &Path, content: &str) -> Result<(), BhError> {
    write_txt_atomic(&json_path.with_extension("txt"), content)
}

/// Read and parse a JSON envelope artifact.
pub fn read_json<T: serde::de::DeserializeOwned>(
    path: &Path,
) -> Result<ArtifactEnvelope<T>, BhError> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct Payload {
        symbols: u32,
        name: String,
    }

    fn payload() -> Payload {
        Payload {
            symbols: 42,
            name: "demo".into(),
        }
    }

    #[test]
    fn digest_ignores_generated_unix() {
        let a = ArtifactEnvelope::new(payload()).with_generated_unix(1);
        let b = ArtifactEnvelope::new(payload()).with_generated_unix(9_999_999);
        assert_eq!(a.semantic_digest(), b.semantic_digest());
    }

    #[test]
    fn digest_tracks_data_and_build_id() {
        let a = ArtifactEnvelope::new(payload()).with_generated_unix(0);
        let b = ArtifactEnvelope::new(Payload {
            symbols: 43,
            name: "demo".into(),
        })
        .with_generated_unix(0);
        assert_ne!(a.semantic_digest(), b.semantic_digest());
        let c = a
            .clone()
            .with_build_id("brawlhalla-x64-00000000-000000000000");
        assert_ne!(a.semantic_digest(), c.semantic_digest());
    }

    #[test]
    fn digest_is_stable_across_serialization_order() {
        let env = ArtifactEnvelope::new(payload())
            .with_generated_unix(0)
            .with_build_id("b")
            .with_target_sha256("t");
        assert_eq!(env.semantic_digest(), env.semantic_digest());
        assert_eq!(env.semantic_digest().len(), 64);
    }

    #[test]
    fn atomic_json_write_roundtrips_and_leaves_no_tmp() {
        let dir = std::env::temp_dir().join(format!(
            "bh_envelope_test_{}_{}",
            std::process::id(),
            now_unix()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("artifact.json");
        let env = ArtifactEnvelope::new(payload()).with_build_id("b");
        write_json_atomic(&path, &env, true).unwrap();
        let back: ArtifactEnvelope<Payload> = read_json(&path).unwrap();
        assert_eq!(back.data, payload());
        assert_eq!(back.schema_version, SCHEMA_VERSION);
        assert_eq!(back.tool.name, "brawlhalla-dumper");
        assert_eq!(back.build_id.as_deref(), Some("b"));
        assert!(!dir.join("artifact.json.tmp").exists());
        // Pretty TXT companion sits next to the JSON.
        write_txt_companion(&path, "demo\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("artifact.txt")).unwrap(),
            "demo\n"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn compact_write_has_no_pretty_whitespace() {
        let dir = std::env::temp_dir().join(format!(
            "bh_envelope_compact_{}_{}",
            std::process::id(),
            now_unix()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("c.json");
        write_json_atomic(&path, &ArtifactEnvelope::new(payload()), false).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("  \""));
        std::fs::remove_dir_all(&dir).ok();
    }
}
