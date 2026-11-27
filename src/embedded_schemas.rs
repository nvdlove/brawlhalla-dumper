//! JSON schemas compiled into the binary, so a standalone `brawlhalla-dumper.exe`
//! validates its own output without a `schemas/` directory next to it.
//!
//! The embedded text comes from the same `schemas/` files at build time, so the
//! binary and its contract cannot drift apart. Paths not listed here are read
//! from disk unchanged.

use std::io;
use std::path::Path;

const EMBEDDED: &[(&str, &str)] = &[
    (
        "schemas/anchor_validation.schema.json",
        include_str!("../schemas/anchor_validation.schema.json"),
    ),
    (
        "schemas/ce_semantic_manifest.schema.json",
        include_str!("../schemas/ce_semantic_manifest.schema.json"),
    ),
    (
        "schemas/gameplay_snapshot.schema.json",
        include_str!("../schemas/gameplay_snapshot.schema.json"),
    ),
    (
        "schemas/live_modules.schema.json",
        include_str!("../schemas/live_modules.schema.json"),
    ),
    (
        "schemas/live_pool_catalog.schema.json",
        include_str!("../schemas/live_pool_catalog.schema.json"),
    ),
    (
        "schemas/multiname_traits_layout_profile.schema.json",
        include_str!("../schemas/multiname_traits_layout_profile.schema.json"),
    ),
    (
        "schemas/named_traits_layout_probe.schema.json",
        include_str!("../schemas/named_traits_layout_probe.schema.json"),
    ),
    (
        "schemas/runtime_class_catalog.schema.json",
        include_str!("../schemas/runtime_class_catalog.schema.json"),
    ),
    (
        "schemas/runtime_fingerprint.schema.json",
        include_str!("../schemas/runtime_fingerprint.schema.json"),
    ),
    (
        "schemas/runtime_metadata_discovery.schema.json",
        include_str!("../schemas/runtime_metadata_discovery.schema.json"),
    ),
    (
        "schemas/runtime_repin_profile.schema.json",
        include_str!("../schemas/runtime_repin_profile.schema.json"),
    ),
    (
        "schemas/runtime_static_class_comparison.schema.json",
        include_str!("../schemas/runtime_static_class_comparison.schema.json"),
    ),
];

fn embedded(path: &Path) -> Option<&'static str> {
    let key = path.to_string_lossy().replace('\\', "/");
    EMBEDDED
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, text)| *text)
}

/// Schema text for `path`: the embedded copy when known, otherwise the file on disk.
pub fn read(path: &Path) -> io::Result<String> {
    match embedded(path) {
        Some(text) => Ok(text.to_owned()),
        None => std::fs::read_to_string(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_schema_matches_disk_and_compiles() {
        for (name, text) in EMBEDDED {
            let disk = std::fs::read_to_string(name).unwrap();
            assert_eq!(
                disk.replace("\r\n", "\n"),
                text.replace("\r\n", "\n"),
                "{name} drifted"
            );
            let value: serde_json::Value = serde_json::from_str(text).unwrap();
            jsonschema::JSONSchema::compile(&value).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }

    #[test]
    fn lookup_accepts_both_separators_and_falls_back_for_unknown_paths() {
        assert!(embedded(Path::new("schemas/gameplay_snapshot.schema.json")).is_some());
        assert!(embedded(Path::new("schemas\\gameplay_snapshot.schema.json")).is_some());
        assert!(embedded(Path::new("schemas/not_embedded.schema.json")).is_none());
        assert!(read(Path::new("schemas/definitely_missing.schema.json")).is_err());
    }
}
