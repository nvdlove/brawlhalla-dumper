//! Scoped anchor index for Phase 3C.
//!
//! The committed `output/runtime_structure_anchor_subset.json` is the scoped
//! projection of the authoritative runtime anchor catalog. This module loads
//! it (the command layer passes the path) and exposes scope-scoped offset
//! lookup that refuses `PIN_REQUIRED` zero anchors.
//!
//! Unit tests build the index inline via [`AnchorSet::from_records`] so the
//! discovery logic is testable without touching the catalog.

use crate::live::error::LiveError;
use std::collections::HashMap;

/// A single scoped anchor record (projection of the catalog record).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedAnchor {
    pub qualified_symbol: String,
    pub symbol: String,
    pub value: i64,
    pub hex: String,
    pub category: String,
    pub source_line: u64,
    pub comment: String,
    pub status: String,
    pub conflicts: Vec<String>,
}

impl ScopedAnchor {
    /// Whether this anchor may be used as a runtime offset. `PIN_REQUIRED`
    /// anchors and zero values are never usable.
    pub fn is_usable(&self) -> bool {
        !self.status.eq_ignore_ascii_case("pin_required")
            && self.value != 0
            && self.hex != "0x0"
            && self.hex != "0"
    }
}

/// A set of scoped anchors indexed by `(scope, symbol)`.
#[derive(Debug, Clone, Default)]
pub struct AnchorSet {
    by_scope_symbol: HashMap<(String, String), ScopedAnchor>,
    by_qualified: HashMap<String, ScopedAnchor>,
    pub scopes: Vec<String>,
}

impl AnchorSet {
    pub fn from_records(records: Vec<ScopedAnchor>) -> Self {
        let mut by_scope_symbol = HashMap::new();
        let mut by_qualified = HashMap::new();
        for r in records {
            let scope = scope_of(&r.qualified_symbol).unwrap_or_else(|| "unknown".to_string());
            by_scope_symbol.insert((scope, r.symbol.clone()), r.clone());
            by_qualified.insert(r.qualified_symbol.clone(), r);
        }
        AnchorSet {
            by_scope_symbol,
            by_qualified,
            scopes: Vec::new(),
        }
    }

    /// The committed AIR/Tamarin runtime anchor subset, compiled into the binary so
    /// live commands work from a standalone executable with no repository around it.
    pub const EMBEDDED_SUBSET: &'static str =
        include_str!("../../../data/runtime_structure_anchor_subset.json");

    /// Load the embedded subset (the default for every live command).
    pub fn load_default() -> Result<Self, LiveError> {
        Self::from_json_text(Self::EMBEDDED_SUBSET)
    }

    /// Load a subset JSON from disk.
    #[allow(dead_code)]
    pub fn load(path: &std::path::Path) -> Result<Self, LiveError> {
        let text = std::fs::read_to_string(path).map_err(LiveError::Io)?;
        Self::from_json_text(&text)
    }

    fn from_json_text(text: &str) -> Result<Self, LiveError> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(LiveError::Json)?;
        let mut records = Vec::new();
        if let Some(arr) = v.get("anchors").and_then(|a| a.as_array()) {
            for a in arr {
                records.push(ScopedAnchor {
                    qualified_symbol: a["qualified_symbol"].as_str().unwrap_or("").to_string(),
                    symbol: a["symbol"].as_str().unwrap_or("").to_string(),
                    value: a["value"].as_i64().unwrap_or(0),
                    hex: a["hex"].as_str().unwrap_or("").to_string(),
                    category: a["category"].as_str().unwrap_or("").to_string(),
                    source_line: a["source_line"].as_u64().unwrap_or(0),
                    comment: a["comment"].as_str().unwrap_or("").to_string(),
                    status: a["status"].as_str().unwrap_or("").to_string(),
                    conflicts: a["conflicts"]
                        .as_array()
                        .map(|c| {
                            c.iter()
                                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                });
            }
        }
        let scopes = v
            .get("scopes")
            .and_then(|s| s.as_array())
            .map(|s| {
                s.iter()
                    .filter_map(|x| x.as_str().map(|st| st.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let mut set = AnchorSet::from_records(records);
        set.scopes = scopes;
        Ok(set)
    }

    /// Look up an anchor by scope + symbol.
    pub fn get(&self, scope: &str, symbol: &str) -> Option<&ScopedAnchor> {
        self.by_scope_symbol
            .get(&(scope.to_string(), symbol.to_string()))
    }

    /// Look up by fully qualified symbol.
    ///
    /// Reserved index API: the Phase 3C live layer consumes `(scope, symbol)`
    /// lookups via [`AnchorSet::get`]/[`AnchorSet::offset`]; qualified-string
    /// lookup is retained for tooling and the next phase.
    #[allow(dead_code)]
    pub fn get_qualified(&self, qualified: &str) -> Option<&ScopedAnchor> {
        self.by_qualified.get(qualified)
    }

    /// Usable offset for `(scope, symbol)`. Refuses missing / PIN_REQUIRED /
    /// zero anchors.
    pub fn offset(&self, scope: &str, symbol: &str) -> Result<u64, LiveError> {
        let a = self
            .get(scope, symbol)
            .ok_or_else(|| LiveError::Other(format!("missing scoped anchor {scope}::{symbol}")))?;
        if !a.is_usable() {
            return Err(LiveError::Other(format!(
                "anchor {scope}::{symbol} is not usable (status={}, value={})",
                a.status, a.value
            )));
        }
        Ok(a.value as u64)
    }

    /// Number of loaded records. Used by tooling; the commands gate on
    /// [`AnchorSet::is_empty`] and always load the committed subset, so this
    /// accessor is currently only exercised by tests.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.by_qualified.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_qualified.is_empty()
    }
}

/// Minimal scope extraction from a qualified symbol (traits_v2/v3 win over
/// `traits`; namespaces win over generic `namespace`).
pub fn scope_of(qualified: &str) -> Option<String> {
    let ql = qualified.to_ascii_lowercase();
    for s in [
        "traits_v3",
        "traits_v2",
        "traitsbindings",
        "namespace_v2",
        "playeravmcore",
        "playertoplevel",
        "codecontext",
        "scriptplayer",
        "poolobject",
        "abcenv",
        "domainenv",
        "domain",
        "traits",
        "classclosure",
        "vtable",
        "scriptobject",
        "namespace",
        "multiname",
        "constantpool",
        "string",
        "heap_hashtable",
        "namespace_set",
        "hashtable_bucket",
        "avmcore",
        "scope_chain",
    ] {
        if ql.contains(s) {
            return Some(s.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(qualified: &str, symbol: &str, value: i64, status: &str) -> ScopedAnchor {
        ScopedAnchor {
            qualified_symbol: qualified.to_string(),
            symbol: symbol.to_string(),
            value,
            hex: format!("0x{value:X}"),
            category: "field_offset".to_string(),
            source_line: 0,
            comment: String::new(),
            status: status.to_string(),
            conflicts: Vec::new(),
        }
    }

    #[test]
    fn usable_offset_lookup() {
        let set = AnchorSet::from_records(vec![
            rec(
                "stratum::bot::dumper::tamarin_structs::poolobject::NAMED_TRAITS_HASHTABLE_OFFSET",
                "NAMED_TRAITS_HASHTABLE_OFFSET",
                0x188,
                "reference_only",
            ),
            rec(
                "stratum::bot::dumper::tamarin_structs::string::LENGTH_OFFSET",
                "LENGTH_OFFSET",
                0x20,
                "pinned_reference",
            ),
            rec(
                "stratum::bot::dumper::tamarin_structs::classclosure::VTABLE_OFFSET",
                "VTABLE_OFFSET",
                0,
                "pin_required",
            ),
        ]);
        assert_eq!(
            set.offset("poolobject", "NAMED_TRAITS_HASHTABLE_OFFSET")
                .unwrap(),
            0x188
        );
        assert_eq!(set.offset("string", "LENGTH_OFFSET").unwrap(), 0x20);
        // PIN_REQUIRED zero anchor must be refused.
        assert!(set.offset("classclosure", "VTABLE_OFFSET").is_err());
        // Missing anchor refused.
        assert!(set.offset("abcenv", "SOMETHING").is_err());
    }

    #[test]
    fn pin_required_never_usable() {
        let a = rec("x::Y", "Y", 0, "pin_required");
        assert!(!a.is_usable());
        let a = rec("x::Y", "Y", 0x20, "pinned_reference");
        assert!(a.is_usable());
    }

    #[test]
    fn scope_extraction_prefers_specific() {
        assert_eq!(
            scope_of("stratum::bot::dumper::tamarin_structs::traits_v2::SLOT_ARRAY_OFFSET")
                .unwrap(),
            "traits_v2"
        );
        assert_eq!(
            scope_of("stratum::bot::dumper::tamarin_structs::poolobject::X").unwrap(),
            "poolobject"
        );
    }

    #[test]
    fn embedded_subset_loads_without_any_file_on_disk() {
        let set = AnchorSet::load_default().unwrap();
        assert!(!set.is_empty());
        assert_eq!(set.by_qualified.len(), 192);
        assert_eq!(set.scopes.len(), 27);
    }
}
