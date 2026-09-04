//! JSON document builders for the Phase 3C runtime outputs.

use crate::live::output::hex64;
use serde_json::{json, Value};

/// runtime_repin_profile.json — build-scoped observed offsets (never mutates
/// the historical catalog).
pub fn repin_profile_doc(
    air_sha256: &str,
    pid: u32,
    process_start: &str,
    repin: &crate::live::runtime::repin::RepinResult,
    route_a_historical: u64,
) -> Value {
    json!({
        "schema_version": "1",
        "air_sha256": air_sha256,
        "process_epoch": { "pid": pid, "start_time": process_start },
        "repins": [{
            "structure": "playertoplevel",
            "semantic_role": "avmcore_backref",
            "historical_offset": format!("0x{route_a_historical:X}"),
            "observed_offsets": repin.observed_offsets.iter().map(|o| format!("0x{o:X}")).collect::<Vec<_>>(),
            "stable_offsets": repin.stable_offsets.iter().map(|o| format!("0x{o:X}")).collect::<Vec<_>>(),
            "selected_offset": repin.stable_offsets.first().map(|o| format!("0x{o:X}")),
            "status": repin.status,
            "samples": repin.sample_count,
            "samples_with_matches": repin.samples_with_matches,
            "checks": repin.checks.iter().map(|c| json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
            "notes": [
                "build-scoped to the exact AIR SHA-256",
                "historical constant not modified; this is an observed-profile overlay",
            ],
        }],
        "warnings": [
            "route A historical offset 0x20 did not equal P on the live build",
            "strong_candidate requires exactly one stable offset across every captured sample",
        ],
    })
}

/// runtime_metadata_discovery.json.
pub fn metadata_discovery_doc(
    air_sha256: &str,
    pid: u32,
    process_start: &str,
    roots: &[(String, u64)],
    pool: &crate::live::runtime::pool::PoolValidation,
    steps: &[crate::live::runtime::metadata::MetadataStep],
    class_walk_gate: &Value,
) -> Value {
    json!({
        "schema_version": "1",
        "air_sha256": air_sha256,
        "process_epoch": { "pid": pid, "start_time": process_start },
        "roots": roots.iter().map(|(n, a)| json!({"name": n, "address": hex64(*a)})).collect::<Vec<_>>(),
        "pool": pool.to_json(),
        "discovery": steps.iter().map(|s| s.to_json()).collect::<Vec<_>>(),
        "class_walk_gate": class_walk_gate.clone(),
        "warnings": [
            "abcenv has no scoped anchors; a null P+0xAD8 is reported unresolved, never guessed",
        ],
    })
}

/// runtime_static_class_comparison.json — metadata-to-metadata only.
pub fn static_class_comparison_doc(
    runtime_qnames: &[String],
    static_classes: &std::collections::BTreeMap<String, u32>,
    schema_version: &str,
) -> Value {
    let mut per_class = Vec::new();
    for name in runtime_qnames {
        let static_hits = static_classes.get(name).copied().unwrap_or(0);
        per_class.push(json!({
            "qname": name,
            "runtime_resolved": true,
            "static_present": static_hits > 0,
            "status": if static_hits > 0 { "qname_match" } else { "runtime_only" },
        }));
    }
    json!({
        "schema_version": schema_version,
        "runtime_class_count": runtime_qnames.len(),
        "static_class_count": static_classes.len(),
        "matched_qnames": runtime_qnames.iter().filter(|n| static_classes.contains_key(*n)).count(),
        "comparisons": per_class,
        "note": "metadata-to-metadata comparison only; no instance field values compared",
    })
}

pub fn class_walk_gate_doc(
    pool_ok: bool,
    nt_ok: bool,
    string_pinned: bool,
    qname_ok: bool,
) -> Value {
    json!({
        "pool_validated": pool_ok,
        "named_traits_validated": nt_ok,
        "string_layout_pinned": string_pinned,
        "traits_qname_anchor_usable": qname_ok,
    })
}
