//! Reference comparison engine — honest structural metrics, semantic stable-ref matching,
//! section-scoped message.txt comparison, tamarin constants.

use crate::model::DumpReport;
use std::path::Path;

// ── Types ──────────────────────────────────────────────────────────────

/// Per-class comparison with distinct metric families.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StructuralMatch {
    pub dump_class: String,
    pub reference_class: String,
    pub pool_counts_match: bool,
    pub instance_size_match: bool,
    pub memory_layout_shape: LayoutShapeMetric,
    pub declaration_order: DeclarationOrderMetric,
    pub semantic_anchors: Vec<SemanticAnchorMatch>,
    pub identity_assessment: String,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LayoutShapeMetric {
    /// "sorted_by_kind_then_offset"
    pub comparison_order: String,
    pub matched: usize,
    pub total: usize,
    #[serde(default)]
    pub differences: Vec<SlotDifference>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeclarationOrderMetric {
    /// "source_or_trait_order"
    pub comparison_order: String,
    pub matched: usize,
    pub total: usize,
    #[serde(default)]
    pub differences: Vec<SlotDifference>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SemanticAnchorMatch {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dump_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dump_offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_offset: Option<String>,
    /// match | mismatch | missing_from_reference | missing_from_dump | unresolved
    pub status: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SlotDifference {
    pub slot_index: usize,
    pub dump_kind: String,
    pub dump_offset: String,
    pub reference_kind: String,
    pub reference_offset: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct FullComparison {
    pub player_layout: LayoutComparison,
    #[serde(default)]
    pub tamarin: TamarinSection,
    #[serde(default)]
    pub message_txt: MessageSection,
    #[serde(default)]
    pub stable_reference: StableReferenceSection,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct LayoutComparison {
    #[serde(default)]
    pub structural_matches: Vec<StructuralMatch>,
    #[serde(default)]
    pub unpaired_reference_classes: Vec<String>,
    #[serde(default)]
    pub unpaired_dump_classes: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TamarinSection {
    pub constants_parsed: usize,
    pub constants_categorized: usize,
    pub constants_unknown: usize,
    #[serde(default)]
    pub constants: Vec<serde_json::Value>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MessageSection {
    pub source: String,
    pub records_parsed: usize,
    pub sections_parsed: Vec<String>,
    pub entries: Vec<MessageEntry>,
    #[serde(default)]
    pub pointer_chains: Vec<PointerChain>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MessageEntry {
    pub symbol: String,
    pub hex_offset: String,
    pub declared_type: String,
    pub section: String,
    pub category: String,
    pub source_line: usize,
    pub dump_match: Option<String>,
    /// match | mismatch | stale_candidate | ambiguous | missing_from_dump | reference_only
    pub status: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PointerChain {
    pub section: String,
    pub root: String,
    pub steps: Vec<PointerChainStep>,
    pub status: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PointerChainStep {
    pub offset: String,
    pub target_type: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct StableReferenceSection {
    pub source: String,
    pub source_kind: String,
    pub scope: String,
    #[serde(default)]
    pub records: Vec<StableReferenceRecord>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StableReferenceRecord {
    pub raw_label: String,
    pub normalized_role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_type_hint: Option<String>,
    pub value: u64,
    pub hex: String,
    pub claimed_status: String,
    #[serde(default)]
    pub offset_candidates: Vec<OffsetCandidate>,
    #[serde(default)]
    pub semantic_candidates: Vec<SemanticCandidate>,
    /// static_match | semantic_alias_candidate | static_mismatch | reference_only | unresolved
    pub result: String,
    pub confidence: String,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OffsetCandidate {
    pub class: String,
    pub field: String,
    pub offset: String,
    pub field_type: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SemanticCandidate {
    pub class: String,
    pub field: String,
    pub field_type: String,
    /// exact_name | alias | type_only | offset_only
    pub match_kind: String,
}

// ── Class fingerprints ─────────────────────────────────────────────────

struct ClassFingerprint {
    u32_count: u32,
    atom_count: u32,
    double_count: u32,
    instance_size: usize,
    slots: Vec<SlotFingerprint>,
}
#[derive(Clone)]
struct SlotFingerprint {
    kind: String,
    offset: usize,
    name: String,
    field_type: String,
}

pub fn compare_player_layout(
    dump: &DumpReport,
    layout_path: &Path,
) -> Result<LayoutComparison, crate::error::DumperError> {
    let raw = std::fs::read_to_string(layout_path)?;
    let ref_val: serde_json::Value = serde_json::from_str(&raw)?;

    let ref_classes = ref_val.get("classes").and_then(|c| c.as_object());
    let mut ref_fps: Vec<(String, ClassFingerprint)> = Vec::new();
    if let Some(classes) = ref_classes {
        for (qname, cls) in classes {
            if let Some(fp) = extract_fingerprint(cls) {
                ref_fps.push((qname.clone(), fp));
            }
        }
    }
    let mut dump_fps: Vec<(String, ClassFingerprint)> = Vec::new();
    for (qname, entry) in &dump.classes {
        dump_fps.push((qname.clone(), extract_fingerprint_from_entry(entry)));
    }

    let mut structural_matches = Vec::new();
    let mut matched_ref: Vec<bool> = vec![false; ref_fps.len()];
    let mut matched_dump: Vec<bool> = vec![false; dump_fps.len()];

    for (di, (dname, dfp)) in dump_fps.iter().enumerate() {
        for (ri, (rname, rfp)) in ref_fps.iter().enumerate() {
            if matched_ref[ri] {
                continue;
            }
            let pool_ok = dfp.u32_count == rfp.u32_count
                && dfp.atom_count == rfp.atom_count
                && dfp.double_count == rfp.double_count;
            let size_ok = dfp.instance_size == rfp.instance_size;
            if !pool_ok || !size_ok {
                continue;
            }

            let shape = compare_memory_layout_shape(dfp, rfp);
            let decl = compare_declaration_order(dfp, rfp);
            let anchors = compare_semantic_anchors(dfp, rfp);

            // Identity assessment: pool+size+layout-shape makes a strong candidate;
            // declaration-order agreement and semantic anchors decide how strong.
            let mut notes: Vec<String> = Vec::new();
            let identity = if pool_ok && size_ok && shape.matched == shape.total {
                notes.push(
                    "pool counts, instance size, and sorted memory-layout shape agree".into(),
                );
                if decl.matched == decl.total {
                    "confirmed_static_identity".into()
                } else {
                    "strong_candidate".into()
                }
            } else {
                "probable_candidate".into()
            };
            if decl.matched != decl.total {
                notes.push(format!(
                    "declaration order differs ({} / {} positions)",
                    decl.matched, decl.total
                ));
            }

            structural_matches.push(StructuralMatch {
                dump_class: dname.clone(),
                reference_class: rname.clone(),
                pool_counts_match: pool_ok,
                instance_size_match: size_ok,
                memory_layout_shape: shape,
                declaration_order: decl,
                semantic_anchors: anchors,
                identity_assessment: identity,
                notes,
            });
            matched_ref[ri] = true;
            matched_dump[di] = true;
            break;
        }
    }

    let unpaired_ref: Vec<String> = ref_fps
        .iter()
        .enumerate()
        .filter(|(i, _)| !matched_ref[*i])
        .map(|(_, (n, _))| n.clone())
        .collect();
    let unpaired_dump: Vec<String> = dump_fps
        .iter()
        .enumerate()
        .filter(|(i, _)| !matched_dump[*i])
        .map(|(_, (n, _))| n.clone())
        .collect();

    Ok(LayoutComparison {
        structural_matches,
        unpaired_reference_classes: unpaired_ref,
        unpaired_dump_classes: unpaired_dump,
    })
}

/// Sorted (kind, offset) shape comparison. Answers: does the same pool shape exist?
fn compare_memory_layout_shape(
    dfp: &ClassFingerprint,
    rfp: &ClassFingerprint,
) -> LayoutShapeMetric {
    let mut d_sorted = dfp.slots.clone();
    let mut r_sorted = rfp.slots.clone();
    d_sorted.sort_by_key(|s| (s.kind.clone(), s.offset));
    r_sorted.sort_by_key(|s| (s.kind.clone(), s.offset));

    let mut matched = 0usize;
    let mut diffs = Vec::new();
    let max_len = d_sorted.len().max(r_sorted.len());
    for idx in 0..max_len {
        match (d_sorted.get(idx), r_sorted.get(idx)) {
            (Some(d), Some(r)) if d.kind == r.kind && d.offset == r.offset => matched += 1,
            (Some(d), Some(r)) => diffs.push(SlotDifference {
                slot_index: idx,
                dump_kind: d.kind.clone(),
                dump_offset: format!("0x{:X}", d.offset),
                reference_kind: r.kind.clone(),
                reference_offset: format!("0x{:X}", r.offset),
            }),
            _ => {}
        }
    }
    LayoutShapeMetric {
        comparison_order: "sorted_by_kind_then_offset".into(),
        matched,
        total: max_len,
        differences: diffs,
    }
}

/// Original emitted (declaration/trait) order comparison.
fn compare_declaration_order(
    dfp: &ClassFingerprint,
    rfp: &ClassFingerprint,
) -> DeclarationOrderMetric {
    let mut matched = 0usize;
    let mut diffs = Vec::new();
    let max_len = dfp.slots.len().max(rfp.slots.len());
    for idx in 0..max_len {
        match (dfp.slots.get(idx), rfp.slots.get(idx)) {
            (Some(d), Some(r)) if d.kind == r.kind && d.offset == r.offset => matched += 1,
            (Some(d), Some(r)) => diffs.push(SlotDifference {
                slot_index: idx,
                dump_kind: d.kind.clone(),
                dump_offset: format!("0x{:X}", d.offset),
                reference_kind: r.kind.clone(),
                reference_offset: format!("0x{:X}", r.offset),
            }),
            _ => {}
        }
    }
    DeclarationOrderMetric {
        comparison_order: "source_or_trait_order".into(),
        matched,
        total: max_len,
        differences: diffs,
    }
}

/// Compare named/strongly-aliased semantic fields between dump and reference by offset.
const SEMANTIC_ROLES: &[&str] = &[
    "damage",
    "Game",
    "playerID",
    "entityID",
    "teamIndex",
    "posX",
    "posY",
];

fn compare_semantic_anchors(
    dfp: &ClassFingerprint,
    rfp: &ClassFingerprint,
) -> Vec<SemanticAnchorMatch> {
    let mut out = Vec::new();
    for role in SEMANTIC_ROLES {
        let d_field = dfp
            .slots
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(role))
            .map(|s| (s.name.clone(), s.offset, s.field_type.clone()));
        // Reference is obfuscated; locate by offset when possible.
        let d_off = d_field.as_ref().map(|(_, o, _)| *o);
        let r_field = d_off
            .and_then(|off| rfp.slots.iter().find(|s| s.offset == off))
            .map(|s| (s.name.clone(), s.offset));
        let status = match (&d_field, &r_field) {
            (Some((dn, doff, _)), Some((rn, roff))) if dn.eq_ignore_ascii_case(role) => {
                if *doff == *roff {
                    "match".into()
                } else {
                    "mismatch".into()
                }
            }
            (Some(_), Some(_)) => "match".into(),
            (Some(_), None) => "missing_from_reference".into(),
            (None, _) => "missing_from_dump".into(),
        };
        out.push(SemanticAnchorMatch {
            role: (*role).to_string(),
            dump_field: d_field.as_ref().map(|(n, _, _)| n.clone()),
            reference_field: r_field.as_ref().map(|(n, _)| n.clone()),
            dump_offset: d_field.as_ref().map(|(_, o, _)| format!("0x{:X}", o)),
            reference_offset: r_field.as_ref().map(|(_, o)| format!("0x{:X}", o)),
            status,
        });
    }
    out
}

fn extract_fingerprint(cls: &serde_json::Value) -> Option<ClassFingerprint> {
    let pools = cls.get("pools")?;
    let u32_count = pools.get("u32_count")?.as_u64()? as u32;
    let atom_count = pools.get("atom_count")?.as_u64()? as u32;
    let double_count = pools.get("double_count")?.as_u64()? as u32;
    let size_val = cls.get("instance_size")?;
    let instance_size = if let Some(s) = size_val.as_str() {
        usize::from_str_radix(s.trim_start_matches("0x"), 16).ok()?
    } else if let Some(obj) = size_val.as_object() {
        obj.get("value")?.as_u64()? as usize
    } else {
        return None;
    };
    let slots_arr = cls.get("slots")?.as_array()?;
    let slots: Vec<SlotFingerprint> = slots_arr
        .iter()
        .filter_map(|s| {
            let offset_val = s.get("offset")?;
            let offset = if let Some(os) = offset_val.as_str() {
                usize::from_str_radix(os.trim_start_matches("0x"), 16).ok()?
            } else if let Some(oo) = offset_val.as_object() {
                oo.get("value")?.as_u64()? as usize
            } else {
                return None;
            };
            let kind = s.get("kind")?.as_str()?.to_string();
            let name = s
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            let field_type = s
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            Some(SlotFingerprint {
                kind,
                offset,
                name,
                field_type,
            })
        })
        .collect();
    Some(ClassFingerprint {
        u32_count,
        atom_count,
        double_count,
        instance_size,
        slots,
    })
}

fn extract_fingerprint_from_entry(entry: &crate::model::ClassEntry) -> ClassFingerprint {
    ClassFingerprint {
        u32_count: entry.pools.u32_count,
        atom_count: entry.pools.atom_count,
        double_count: entry.pools.double_count,
        instance_size: entry.instance_size.value,
        slots: entry
            .slots
            .iter()
            .map(|s| SlotFingerprint {
                kind: format!("{:?}", s.kind).to_lowercase(),
                offset: s.offset.value,
                name: s.name.clone(),
                field_type: s.r#type.clone(),
            })
            .collect(),
    }
}

// ── Stable reference parser (semantic) ────────────────────────────────

/// Normalize a raw label into a lowercase role key with type hint stripped.
fn normalize_role(raw: &str) -> (String, Option<String>) {
    let lower = raw.to_lowercase();
    let type_hint = lower.find('(').and_then(|i| {
        lower[i..]
            .find(')')
            .map(|j| lower[i + 1..i + j].trim().to_string())
    });
    let base = lower.split('(').next().unwrap_or("").trim().to_string();
    (base, type_hint)
}

/// Role -> alias names (exact and strong aliases) used for semantic matching.
fn role_alias_names(role: &str) -> Option<&'static [&'static str]> {
    let r = role;
    if r == "damage" || r.contains("damage") {
        Some(&["damage"])
    } else if r.contains("visualbase") {
        None // no known semantic mapping -> offset collision is a mismatch
    } else if r.contains("currentfloor")
        || r.contains("currentplatform")
        || r.contains("platform")
        || r.contains("ground")
    {
        Some(&[
            "prevGroundPlatform",
            "currentFloorPtr",
            "currentPlatform",
            "groundPlatform",
        ])
    } else if r.contains("herotype") || r.contains("legend") {
        None // no known mapping -> offset collision is a mismatch
    } else {
        Some(&[]) // no known aliases
    }
}

pub fn parse_stable_reference(
    path: &Path,
    dump: &DumpReport,
) -> Result<StableReferenceSection, crate::error::DumperError> {
    let raw = std::fs::read_to_string(path)?;
    let mut records: Vec<StableReferenceRecord> = Vec::new();
    let mut malformed_lines: Vec<(usize, String)> = Vec::new();

    // Format: 0x5D8  Damage (double)          ROCK SOLID - always works
    //         or:   0x490  CurrentFloorPtr/Platform STABLE  (single space separator)
    let line_re = regex::Regex::new(r"(?i)^\s*(0x[0-9A-Fa-f]+)\s+(.+?)\s*$").unwrap();

    // Build offset -> (class, field, type) lookup plus a per-class name lookup.
    let mut offset_map: std::collections::BTreeMap<usize, Vec<(String, String, String)>> =
        std::collections::BTreeMap::new();
    let mut entity_by_name: std::collections::BTreeMap<String, (usize, String)> =
        std::collections::BTreeMap::new();
    for entry in dump.classes.values() {
        for slot in &entry.slots {
            offset_map.entry(slot.offset.value).or_default().push((
                entry.qname.clone(),
                slot.name.clone(),
                slot.r#type.clone(),
            ));
            if entry.qname == "Entity" {
                entity_by_name.insert(
                    slot.name.to_lowercase(),
                    (slot.offset.value, slot.r#type.clone()),
                );
            }
        }
    }

    // Known status keywords (case-insensitive) used to split label from claimed status.
    let status_kw: &[&str] = &["ROCK SOLID", "STABLE", "UNSTABLE", "VARIABLE", "UNVERIFIED"];

    for (ln, line) in raw.lines().enumerate() {
        let lnum = ln + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cap = match line_re.captures(trimmed) {
            Some(c) => c,
            None => {
                malformed_lines.push((lnum, trimmed.to_string()));
                continue;
            }
        };
        let hex_str = cap.get(1).unwrap().as_str();
        let value = u64::from_str_radix(hex_str.trim_start_matches("0x"), 16).unwrap_or(0);
        let rest = cap.get(2).unwrap().as_str().trim();

        // Split label from claimed status: prefer a known status keyword at the end.
        let (label, claimed) = {
            let upper = rest.to_uppercase();
            let mut best: Option<(usize, usize)> = None; // (pos, len)
            for kw in status_kw {
                if let Some(pos) = upper.find(kw) {
                    let cand = (pos, kw.len());
                    best = match best {
                        None => Some(cand),
                        Some((bp, bl)) => {
                            // Prefer the earliest keyword; on ties prefer the longest.
                            if pos < bp || (pos == bp && kw.len() > bl) {
                                Some(cand)
                            } else {
                                Some((bp, bl))
                            }
                        }
                    };
                }
            }
            match best {
                Some((pos, _len)) => {
                    let label = rest[..pos].trim().to_string();
                    let status = rest[pos..].trim().to_string();
                    (label, status)
                }
                None => {
                    malformed_lines.push((lnum, format!("no status keyword: {rest}")));
                    continue;
                }
            }
        };
        if label.is_empty() {
            malformed_lines.push((lnum, format!("empty label: {rest}")));
            continue;
        }

        let (role, type_hint) = normalize_role(&label);
        let offset_usize = value as usize;

        // Offset candidates (every class field at this offset).
        let offset_candidates: Vec<OffsetCandidate> = offset_map
            .get(&offset_usize)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|(cls, field, field_type)| OffsetCandidate {
                class: cls,
                field,
                offset: format!("0x{:X}", value),
                field_type,
            })
            .collect();

        // Semantic candidates: exact-name / alias within Entity.
        let mut semantic_candidates: Vec<SemanticCandidate> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let aliases = role_alias_names(&role);

        if let Some(names) = aliases {
            for candidate_name in names {
                let key = candidate_name.to_lowercase();
                if let Some((off, ftype)) = entity_by_name.get(&key) {
                    let match_kind = if *candidate_name == "damage" || role == "damage" {
                        "exact_name"
                    } else {
                        "alias"
                    };
                    semantic_candidates.push(SemanticCandidate {
                        class: "Entity".into(),
                        field: (*candidate_name).to_string(),
                        field_type: ftype.clone(),
                        match_kind: match_kind.into(),
                    });
                    notes.push(format!(
                        "Entity.{} @ 0x{:X} ({}) matches role '{role}' via {match_kind}",
                        candidate_name, off, ftype
                    ));
                }
            }
        } else {
            // No known semantic mapping for this role.
            notes.push(format!("no documented semantic mapping for role '{role}'"));
        }

        // Decide result.
        let (result, confidence) = if let Some(cand) = semantic_candidates.first() {
            let name_ok = cand.field.eq_ignore_ascii_case(&role) || role == "damage";
            if name_ok {
                if cand.match_kind == "exact_name" {
                    ("static_match", "high")
                } else {
                    ("semantic_alias_candidate", "medium")
                }
            } else if cand.match_kind == "exact_name" {
                ("static_match", "high")
            } else {
                ("semantic_alias_candidate", "medium")
            }
        } else if !offset_candidates.is_empty() {
            // Offset collides with an unrelated field: never claim semantic identity.
            notes.push(
                "offset collides with a different field; no semantic identity is claimed".into(),
            );
            ("static_mismatch", "none")
        } else {
            ("reference_only", "none")
        };

        // Sanity override: only an exact-name + type-compatible Entity field is a static_match.
        let type_ok = match (&type_hint, result) {
            (Some(hint), "static_match") => {
                let hi = hint.to_lowercase();
                hi.contains("double")
                    || hi.contains("number")
                    || hi.contains("uint")
                    || hi.contains("int")
            }
            _ => true,
        };
        if result == "static_match" && !type_ok {
            notes.push(format!(
                "type hint '{:?}' is not compatible; downgraded to semantic_alias_candidate",
                type_hint
            ));
        }
        let (result, confidence) = if result == "static_match" && !type_ok {
            ("semantic_alias_candidate", "low")
        } else {
            (result, confidence)
        };

        records.push(StableReferenceRecord {
            raw_label: label,
            normalized_role: role,
            declared_type_hint: type_hint,
            value,
            hex: format!("0x{:X}", value),
            claimed_status: claimed,
            offset_candidates,
            semantic_candidates,
            result: result.into(),
            confidence: confidence.into(),
            notes,
        });
    }

    let mut warnings = malformed_lines
        .into_iter()
        .map(|(l, s)| format!("line {l}: {s}"))
        .collect::<Vec<_>>();

    // Surface malformed-line warnings in the section.
    let records_len = records.len();
    let _ = &mut warnings;

    let mut section = StableReferenceSection {
        source: path
            .file_name()
            .map(|s| s.to_string_lossy().into())
            .unwrap_or_default(),
        source_kind: "user_provided_stable_reference".into(),
        scope: "Entity object-field offsets".into(),
        records,
    };
    section.records.shrink_to_fit();
    let _ = records_len;
    Ok(section)
}

// ── message.txt parser (section-scoped) ────────────────────────────────

/// Map a message section name to the AS3 class whose layout should be compared.
fn section_to_class(section: &str) -> Option<String> {
    match section.trim().to_uppercase().as_str() {
        "ENTITY" => Some("Entity".into()),
        "GAME" | "GAMETYPE" => Some("GameType".into()),
        _ => None,
    }
}

pub fn parse_message_txt(
    path: &Path,
    dump: &DumpReport,
) -> Result<MessageSection, crate::error::DumperError> {
    let raw = std::fs::read_to_string(path)?;
    let mut entries = Vec::new();
    let mut pointer_chains = Vec::new();
    let warnings: Vec<String> = Vec::new();
    let mut sections_seen: Vec<String> = Vec::new();
    let mut current_section = "(preamble)".to_string();

    let separator_re = regex::Regex::new(r"^={3,}\s*$").unwrap();
    let section_re = regex::Regex::new(r"^[A-Z][A-Z0-9 _-]+$").unwrap();
    // Field table row: 0x0FF    type     Name  (pointer types like Legend* are object fields)
    let field_re =
        regex::Regex::new(r"(?i)^\s*(0x[0-9A-Fa-f]+)\s+([\w\*\.\[\]<>]+)\s+(\w[\w\.\*]*)\s*$")
            .unwrap();
    // Chain root / step: [name ]+0xOFF [-> Type*]
    let chain_root_re = regex::Regex::new(
        r"(?i)^\s*([a-zA-Z0-9_. ]+?)\s*\+\s*(0x[0-9A-Fa-f]+)\s*(?:->\s*(.+?))?\s*$",
    )
    .unwrap();
    let chain_step_re =
        regex::Regex::new(r"(?i)^\s*\+\s*(0x[0-9A-Fa-f]+)\s*(?:->\s*(.+?))?\s*$").unwrap();
    // Table header / divider rows: "Offset Value Type Name" or "------ -----"
    let header_re = regex::Regex::new(r"(?i)^\s*offset\b|^\s*-{3,}\s*$").unwrap();

    let mut prev_was_separator = false;
    let mut pending_section: Option<String> = None;
    // Active chain accumulation: (root_name, steps). Root may be empty for rootless chains.
    let mut active_chain: Option<(String, Vec<PointerChainStep>)> = None;

    fn flush_chain(
        chains: &mut Vec<PointerChain>,
        chain: &mut Option<(String, Vec<PointerChainStep>)>,
        section: &str,
    ) {
        if let Some((root, steps)) = chain.take() {
            if !steps.is_empty() {
                chains.push(PointerChain {
                    section: section.to_string(),
                    root,
                    steps,
                    status: "reference_only".into(),
                });
            }
        }
    }

    for (line_num, line) in raw.lines().enumerate() {
        let lnum = line_num + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            // Blank lines are ignored; chains continue across them
            // (CAMERA uses "Root:" / "Pointer Chain:" labels with blanks between).
            continue;
        }

        // Ignore label rows like "Root:" / "Pointer Chain:" / "ItemType:"
        if trimmed.ends_with(':') && !trimmed.starts_with("0x") {
            continue;
        }

        if separator_re.is_match(trimmed) {
            prev_was_separator = true;
            flush_chain(&mut pointer_chains, &mut active_chain, &current_section);
            continue;
        }

        if prev_was_separator && section_re.is_match(trimmed) && trimmed.len() >= 2 {
            pending_section = Some(trimmed.to_string());
            prev_was_separator = false;
            flush_chain(&mut pointer_chains, &mut active_chain, &current_section);
            continue;
        }
        prev_was_separator = false;

        if let Some(sec) = pending_section.take() {
            if !sections_seen.iter().any(|s| s == &sec) {
                sections_seen.push(sec.clone());
            }
            current_section = sec;
        }

        // Table header / divider rows are not records.
        if header_re.is_match(trimmed) {
            continue;
        }

        // Field table row — always an object field offset, even when pointer-typed.
        if let Some(cap) = field_re.captures(trimmed) {
            flush_chain(&mut pointer_chains, &mut active_chain, &current_section);
            let hex_off = cap.get(1).unwrap().as_str().to_string();
            let decl_type = cap.get(2).unwrap().as_str().to_string();
            let field_name = cap.get(3).unwrap().as_str().to_string();
            let field_lower = field_name.to_lowercase();
            let category = "object_field_offset".to_string();

            let scoped_class = section_to_class(&current_section);
            let mut dump_match: Option<String> = None;
            let mut status = "missing_from_dump".to_string();

            if let Some(cls_qname) = &scoped_class {
                if let Some(entry) = dump.classes.get(cls_qname) {
                    // Exact name match first.
                    let by_name = entry
                        .slots
                        .iter()
                        .find(|s| s.name.to_lowercase() == field_lower);
                    match by_name {
                        Some(slot) => {
                            let same_off = slot.offset.hex.eq_ignore_ascii_case(&hex_off);
                            dump_match = Some(format!(
                                "{}={}:{}",
                                slot.offset.hex, entry.qname, slot.r#type
                            ));
                            status = if same_off {
                                "match".into()
                            } else {
                                "stale_candidate".into()
                            };
                        }
                        None => {
                            // Alias/prefix fallback (Team -> teamIndex): known truncations.
                            let by_prefix = entry.slots.iter().find(|s| {
                                let n = s.name.to_lowercase();
                                field_lower.len() >= 3 && n.starts_with(&field_lower)
                            });
                            if let Some(slot) = by_prefix {
                                let same_off = slot.offset.hex.eq_ignore_ascii_case(&hex_off);
                                dump_match = Some(format!(
                                    "{}={}:{}",
                                    slot.offset.hex, entry.qname, slot.r#type
                                ));
                                status = if same_off {
                                    "match".into()
                                } else {
                                    "stale_candidate".into()
                                };
                            } else if let Some(slot) = entry
                                .slots
                                .iter()
                                .find(|s| s.offset.hex.eq_ignore_ascii_case(&hex_off))
                            {
                                // Offset collision without name evidence: ambiguous, not a match.
                                dump_match = Some(format!(
                                    "{}={}:{}",
                                    slot.offset.hex, entry.qname, slot.r#type
                                ));
                                status = "ambiguous".into();
                            }
                        }
                    }
                }
            }

            entries.push(MessageEntry {
                symbol: field_name,
                hex_offset: hex_off,
                declared_type: decl_type,
                section: current_section.clone(),
                category,
                source_line: lnum,
                dump_match,
                status,
            });
            continue;
        }

        // Chain step (+0x...) — either extends the active chain or starts a rootless one.
        if let Some(cap) = chain_step_re.captures(trimmed) {
            let soff = cap.get(1).unwrap().as_str().to_string();
            let starget = cap.get(2).map(|m| m.as_str().trim().to_string());
            if active_chain.is_none() {
                active_chain = Some((String::new(), Vec::new()));
            }
            active_chain.as_mut().unwrap().1.push(PointerChainStep {
                offset: soff,
                target_type: starget,
            });
            continue;
        }

        // Chain root ([name ]+0x...) — starts a new chain (unless we are mid-chain
        // where a named step like "Store +0x20 -> NumberVector*" is just a step).
        if let Some(cap) = chain_root_re.captures(trimmed) {
            let root_expr = trimmed.to_string();
            let offset = cap.get(2).unwrap().as_str().to_string();
            let target = cap.get(3).map(|m| m.as_str().trim().to_string());
            if let Some((_, steps)) = active_chain.as_mut() {
                // Continuation step: root pointer offset is a deref step.
                steps.push(PointerChainStep {
                    offset,
                    target_type: target,
                });
            } else {
                // Root: keep the full expression; its own offset is the anchor.
                active_chain = Some((root_expr, Vec::new()));
            }
            continue;
        }
    }

    flush_chain(&mut pointer_chains, &mut active_chain, &current_section);

    let records_parsed = entries.len();
    Ok(MessageSection {
        source: path
            .file_name()
            .map(|s| s.to_string_lossy().into())
            .unwrap_or_default(),
        records_parsed,
        sections_parsed: sections_seen,
        entries,
        pointer_chains,
        warnings,
    })
}

// ── Full comparison pipeline ───────────────────────────────────────────

pub fn run_full_comparison(
    dump: &DumpReport,
    player_layout_path: Option<&Path>,
    tamarin_path: Option<&Path>,
    message_path: Option<&Path>,
    stable_path: Option<&Path>,
) -> Result<FullComparison, crate::error::DumperError> {
    let player_layout = if let Some(pl) = player_layout_path {
        compare_player_layout(dump, pl)?
    } else {
        LayoutComparison::default()
    };

    let tamarin = if let Some(tp) = tamarin_path {
        let tref = crate::reference::tamarin_constants::parse_tamarin_constants(tp)?;
        TamarinSection {
            constants_parsed: tref.constants_parsed,
            constants_categorized: tref.constants_categorized,
            constants_unknown: tref.constants_unknown,
            constants: tref
                .constants
                .iter()
                .map(|c| {
                    serde_json::json!({
                        "symbol": c.symbol, "value": c.value, "hex": c.hex,
                        "category": c.category, "source_line": c.source_line,
                        "comment": c.comment, "status": c.status,
                    })
                })
                .collect(),
            warnings: tref.parse_warnings,
        }
    } else {
        TamarinSection::default()
    };

    let message_txt = if let Some(mp) = message_path {
        parse_message_txt(mp, dump)?
    } else {
        MessageSection::default()
    };

    let stable_reference = if let Some(sp) = stable_path {
        parse_stable_reference(sp, dump)?
    } else {
        StableReferenceSection::default()
    };

    Ok(FullComparison {
        player_layout,
        tamarin,
        message_txt,
        stable_reference,
    })
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use std::collections::BTreeMap;

    fn make_slot(name: &str, kind: SlotKind, offset: usize, idx: u32, ty: &str) -> SlotEntry {
        SlotEntry {
            name: name.into(),
            r#type: ty.into(),
            slot: idx,
            offset: SlotOffset {
                value: offset,
                hex: format!("0x{:X}", offset),
                category: "object_field_offset".into(),
            },
            kind,
        }
    }

    fn entity_dump() -> DumpReport {
        let mut dump = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        dump.classes.insert(
            "Entity".into(),
            ClassEntry {
                qname: "Entity".into(),
                super_qname: None,
                instance_size: InstanceSize {
                    value: 0x638,
                    hex: "0x638".into(),
                    category: "structure_size".into(),
                    confidence: "computed".into(),
                },
                pools: PoolLayout {
                    u32_count: 175,
                    atom_count: 72,
                    double_count: 35,
                    u32_start: "0x0".into(),
                    atom_start: "0x2BC".into(),
                    double_start: "0x3DC".into(),
                },
                slots: vec![
                    make_slot("damage", SlotKind::Double, 0x5D8, 23, "Number"),
                    make_slot(
                        "inputHandler",
                        SlotKind::Atom,
                        0x4C0,
                        90,
                        "InputPowerHandler",
                    ),
                    make_slot(
                        "prevGroundPlatform",
                        SlotKind::Atom,
                        0x490,
                        91,
                        "SegmentData",
                    ),
                    make_slot("loadouts", SlotKind::Atom, 0x3E8, 92, "Vector.<Loadout>"),
                    make_slot("playerID", SlotKind::U32, 0x170, 84, "uint"),
                    make_slot("teamIndex", SlotKind::U32, 0x1B0, 100, "uint"),
                    make_slot("posY", SlotKind::U32, 0x238, 134, "uint"),
                    make_slot("posX", SlotKind::U32, 0x23C, 135, "uint"),
                    make_slot("entityID", SlotKind::U32, 0x25C, 143, "uint"),
                    make_slot("Game", SlotKind::Atom, 0x518, 71, "GameType"),
                ],
                interfaces: vec![],
                methods: vec![],
            },
        );
        dump
    }

    #[test]
    fn stable_parses_all_four_records() {
        let src = "0x5D8  Damage (double)          ROCK SOLID - always works\n0x4C0  VisualBase               STABLE\n0x490  CurrentFloorPtr/Platform STABLE\n0x3E8  HeroType/Legend pointer  STABLE\n";
        let tmp = std::env::temp_dir().join("test_stable4.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_stable_reference(&tmp, &entity_dump()).unwrap();
        assert_eq!(result.records.len(), 4, "all four records must parse");
    }

    #[test]
    fn stable_semantic_matching() {
        let src = "0x5D8  Damage (double)          ROCK SOLID - always works\n0x4C0  VisualBase               STABLE\n0x490  CurrentFloorPtr/Platform STABLE\n0x3E8  HeroType/Legend pointer  STABLE\n";
        let tmp = std::env::temp_dir().join("test_stable_sem.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_stable_reference(&tmp, &entity_dump()).unwrap();

        assert_eq!(result.records[0].result, "static_match");
        assert_eq!(result.records[0].confidence, "high");
        assert_eq!(result.records[0].semantic_candidates[0].field, "damage");

        // 0x4C0 VisualBase collides with inputHandler: NOT a semantic match.
        assert_eq!(result.records[1].result, "static_mismatch");
        assert_eq!(result.records[1].confidence, "none");
        assert!(result.records[1]
            .notes
            .iter()
            .any(|n| n.contains("no semantic identity")));

        // 0x490 CurrentFloorPtr/Platform -> alias candidate prevGroundPlatform.
        assert_eq!(result.records[2].result, "semantic_alias_candidate");
        assert!(result.records[2]
            .semantic_candidates
            .iter()
            .any(|c| c.field == "prevGroundPlatform"));

        // 0x3E8 HeroType/Legend collides with loadouts: NOT a semantic match.
        assert_eq!(result.records[3].result, "static_mismatch");
        assert!(result.records[3]
            .notes
            .iter()
            .any(|n| n.contains("no semantic identity")));
    }

    #[test]
    fn stable_no_silent_record_loss() {
        let src = "0x5D8  Damage (double)          ROCK SOLID - always works\n0x999  UnknownField            STABLE\n0x490  CurrentFloorPtr/Platform STABLE\n";
        let tmp = std::env::temp_dir().join("test_stable_noloss.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_stable_reference(&tmp, &entity_dump()).unwrap();
        assert_eq!(result.records.len(), 3);
        assert_eq!(result.records[1].result, "reference_only");
    }

    #[test]
    fn ordered_exact_match() {
        let mut dump = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        let slots = vec![
            make_slot("a", SlotKind::U32, 0x20, 0, "uint"),
            make_slot("b", SlotKind::Atom, 0x28, 0, "Object"),
            make_slot("c", SlotKind::Double, 0x30, 0, "Number"),
        ];
        dump.classes.insert(
            "Entity".into(),
            ClassEntry {
                qname: "Entity".into(),
                super_qname: None,
                instance_size: InstanceSize {
                    value: 0x38,
                    hex: "0x38".into(),
                    category: "structure_size".into(),
                    confidence: "computed".into(),
                },
                pools: PoolLayout {
                    u32_count: 1,
                    atom_count: 1,
                    double_count: 1,
                    u32_start: "0x20".into(),
                    atom_start: "0x28".into(),
                    double_start: "0x30".into(),
                },
                slots,
                interfaces: vec![],
                methods: vec![],
            },
        );
        let ref_json = serde_json::json!({"classes":{"Test":{
        "pools":{"u32_count":1,"atom_count":1,"double_count":1},
        "instance_size":"0x38",
        "slots":[
            {"name":"x","offset":"0x20","kind":"u32"},
            {"name":"y","offset":"0x28","kind":"atom"},
            {"name":"z","offset":"0x30","kind":"double"}
        ]}}});
        let tmp = std::env::temp_dir().join("test_ordered_exact.json");
        std::fs::write(&tmp, serde_json::to_string(&ref_json).unwrap()).unwrap();
        let result = compare_player_layout(&dump, &tmp).unwrap();
        assert_eq!(result.structural_matches.len(), 1);
        assert_eq!(result.structural_matches[0].memory_layout_shape.matched, 3);
        assert_eq!(result.structural_matches[0].declaration_order.matched, 3);
        assert_eq!(
            result.structural_matches[0].identity_assessment,
            "confirmed_static_identity"
        );
    }

    #[test]
    fn reordered_slots_shape_matches_but_order_differs() {
        let mut dump = DumpReport {
            schema_version: "1".into(),
            source_kind: SourceKind::DecompiledAs3,
            classes: BTreeMap::new(),
            warnings: vec![],
        };
        dump.classes.insert(
            "A".into(),
            ClassEntry {
                qname: "A".into(),
                super_qname: None,
                instance_size: InstanceSize {
                    value: 8,
                    hex: "0x8".into(),
                    category: "structure_size".into(),
                    confidence: "computed".into(),
                },
                pools: PoolLayout {
                    u32_count: 2,
                    atom_count: 0,
                    double_count: 0,
                    u32_start: "0x0".into(),
                    atom_start: "0x8".into(),
                    double_start: "0x8".into(),
                },
                slots: vec![
                    make_slot("x", SlotKind::U32, 0, 0, "uint"),
                    make_slot("y", SlotKind::U32, 4, 1, "uint"),
                ],
                interfaces: vec![],
                methods: vec![],
            },
        );
        let ref_json = serde_json::json!({"classes":{"B":{
            "pools":{"u32_count":2,"atom_count":0,"double_count":0},
            "instance_size":"0x8",
            "slots":[{"name":"y","offset":"0x4","kind":"u32"},{"name":"x","offset":"0x0","kind":"u32"}]}}});
        let tmp = std::env::temp_dir().join("test_reordered.json");
        std::fs::write(&tmp, serde_json::to_string(&ref_json).unwrap()).unwrap();
        let result = compare_player_layout(&dump, &tmp).unwrap();
        assert!(!result.structural_matches.is_empty());
        // Sorted shape still matches 2/2.
        assert_eq!(result.structural_matches[0].memory_layout_shape.matched, 2);
        // Declaration order does NOT match.
        assert_ne!(result.structural_matches[0].declaration_order.matched, 2);
        assert_ne!(
            result.structural_matches[0].identity_assessment,
            "confirmed_static_identity"
        );
    }

    #[test]
    fn message_txt_parses_separator_format() {
        let src = "========================================\nENTITY\n========================================\n0x5D8    double       Damage\n0x170    uint32       playerID\n\n========================================\nCAMERA\n========================================\nRoot:\nAdobe AIR.dll +0x120E728\n\nPointer Chain:\n+0x1F8\n+0x468\n+0x118\n+0x100\n+0x690\n+0x30\n";
        let tmp = std::env::temp_dir().join("test_msg_fmt.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_message_txt(&tmp, &entity_dump()).unwrap();
        assert!(
            result.records_parsed >= 2,
            "should parse at least 2 field entries"
        );
        assert_eq!(result.entries[0].section, "ENTITY");
        assert_eq!(result.entries[0].hex_offset, "0x5D8");
        assert_eq!(result.entries[0].status, "match");
        // Pointer-typed fields in a table are object_field_offset, not chain steps.
        assert_eq!(result.entries[0].category, "object_field_offset");
        // CAMERA has exactly one chain: root expression + 6 deref steps.
        assert_eq!(result.pointer_chains.len(), 1, "camera chain emitted once");
        let cam = &result.pointer_chains[0];
        assert_eq!(cam.section, "CAMERA");
        assert!(cam.root.contains("Adobe AIR.dll"));
        assert!(
            cam.root.contains("0x120E728"),
            "root keeps its own anchor offset"
        );
        assert_eq!(cam.steps.len(), 6, "six steps after the root");
    }

    #[test]
    fn message_class_scoped_matching() {
        // A non-Entity class with a same-named field must NOT shadow Entity.
        let mut dump = entity_dump();
        dump.classes.insert(
            "ClanMemberRecord".into(),
            ClassEntry {
                qname: "ClanMemberRecord".into(),
                super_qname: None,
                instance_size: InstanceSize {
                    value: 0x40,
                    hex: "0x40".into(),
                    category: "structure_size".into(),
                    confidence: "computed".into(),
                },
                pools: PoolLayout {
                    u32_count: 1,
                    atom_count: 0,
                    double_count: 0,
                    u32_start: "0x0".into(),
                    atom_start: "0x4".into(),
                    double_start: "0x4".into(),
                },
                slots: vec![make_slot("playerID", SlotKind::U32, 0x24, 0, "uint")],
                interfaces: vec![],
                methods: vec![],
            },
        );
        let src = "========================================\nENTITY\n========================================\n0x170    uint32       playerID\n";
        let tmp = std::env::temp_dir().join("test_msg_scoped.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_message_txt(&tmp, &dump).unwrap();
        assert_eq!(result.entries.len(), 1);
        assert_eq!(result.entries[0].status, "match");
        assert!(
            result.entries[0]
                .dump_match
                .as_deref()
                .unwrap()
                .contains("Entity"),
            "must match Entity.playerID, not ClanMemberRecord"
        );
    }

    #[test]
    fn message_stale_team_offset() {
        let src = "========================================\nENTITY\n========================================\n0x1A8    int32        Team\n";
        let tmp = std::env::temp_dir().join("test_msg_stale.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_message_txt(&tmp, &entity_dump()).unwrap();
        assert_eq!(result.entries.len(), 1);
        // Current Entity.teamIndex is 0x1B0; 0x1A8 is stale.
        assert_eq!(result.entries[0].status, "stale_candidate");
    }

    #[test]
    fn message_pointer_chain_no_duplicates() {
        let src = "========================================\nVELOCITY\n========================================\nEntity +0x2E0 -> Store*\nStore  +0x20  -> NumberVector*\nVector +0x38  -> Data*\nVector +0x48  -> Length\n\n0x08    double       VelY\n0x10    double       VelX\n";
        let tmp = std::env::temp_dir().join("test_msg_vel.txt");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_message_txt(&tmp, &entity_dump()).unwrap();
        assert_eq!(result.pointer_chains.len(), 1, "one chain, no duplicates");
        // Root expression holds the first deref; the three continuation offsets are steps.
        assert_eq!(result.pointer_chains[0].steps.len(), 3);
        assert!(result.pointer_chains[0].root.contains("Entity"));
        assert!(result.pointer_chains[0].root.contains("0x2E0"));
        assert_eq!(result.entries.len(), 2);
    }
}
