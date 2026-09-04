#![allow(dead_code)]
//! JSON output — deterministic pretty-printed JSON.
//!
//! Ported from `stratum-main/src/bot/dumper/emit_json.rs`.

use crate::model::DumpReport;
use std::io::Write;

pub fn to_pretty_json(report: &DumpReport) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report)
}

pub fn write_to<W: Write>(report: &DumpReport, mut writer: W) -> std::io::Result<()> {
    let s = to_pretty_json(report).map_err(std::io::Error::other)?;
    writer.write_all(s.as_bytes())?;
    writer.write_all(b"\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use std::collections::BTreeMap;

    #[test]
    fn pretty_json_starts_with_brace() {
        let report = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        let json = to_pretty_json(&report).unwrap();
        assert!(json.starts_with('{'));
        assert!(json.contains("\"schema_version\""));
    }

    #[test]
    fn roundtrips() {
        let mut report = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        report.classes.insert(
            "Foo".into(),
            ClassEntry {
                qname: "Foo".into(),
                super_qname: Some("Object".into()),
                instance_size: InstanceSize {
                    value: 0x20,
                    hex: "0x20".into(),
                    category: "structure_size".into(),
                    confidence: "computed".into(),
                },
                pools: PoolLayout {
                    u32_count: 0,
                    atom_count: 0,
                    double_count: 0,
                    u32_start: "0x20".into(),
                    atom_start: "0x20".into(),
                    double_start: "0x20".into(),
                },
                slots: vec![],
                interfaces: vec![],
                methods: vec![],
            },
        );
        let json = to_pretty_json(&report).unwrap();
        let back: DumpReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back.classes.len(), 1);
    }
}
