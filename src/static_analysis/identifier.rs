//! Structural Player/Entity discovery from parsed AS3 classes.
use crate::model::SlotKind;
use crate::slot_layout::SCRIPT_OBJECT_HEADER_SIZE;
use crate::static_analysis::as3_parser::{parse_as3_source, ClassSource};
use crate::static_analysis::classifier::classify_type;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscoveryReport {
    pub status: DiscoveryStatus,
    pub algorithm_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<CandidateInfo>,
    pub candidates: Vec<CandidateInfo>,
    pub unresolved_roles: Vec<String>,
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryStatus {
    Success,
    Partial,
    Failed,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CandidateInfo {
    pub qname: String,
    pub score: u32,
    pub confidence: Confidence,
    pub evidence: Vec<String>,
    pub score_breakdown: ScoreBreakdown,
    pub pools: CandidatePools,
    pub instance_size: String,
    pub slot_count: usize,
    pub relationships: Vec<Relationship>,
    pub semantic_fields: BTreeMap<String, SemanticField>,
    pub reference_matches: Vec<ReferenceMatch>,
}
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ScoreBreakdown {
    pub large_state_class: u32,
    pub damage_anchor: u32,
    pub u32_state_density: u32,
    pub game_reference: u32,
    pub session_relationship: u32,
    pub historical_fingerprint: u32,
    pub identifier_anchor: u32,
    pub team_anchor: u32,
    pub total: u32,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CandidatePools {
    pub u32_count: u32,
    pub atom_count: u32,
    pub double_count: u32,
}
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    ConfirmedStatic,
    High,
    Medium,
    Low,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Relationship {
    pub role: String,
    pub target_qname: String,
    pub evidence: String,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SemanticField {
    pub field_name: String,
    pub declared_type: String,
    pub slot_kind: String,
    pub offset: String,
    pub confidence: Confidence,
    /// exact_name | alias | structural_only
    pub resolution: String,
}
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReferenceMatch {
    pub reference_qname: String,
    pub match_kind: String,
    pub confidence: Confidence,
    pub matched_pools: bool,
    pub matched_size: bool,
    pub matched_slot_count: bool,
}

#[derive(Debug)]
pub enum DiscoveryError {
    Io(std::io::Error),
    NotDirectory(std::path::PathBuf),
    NoCandidates,
}
impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiscoveryError::Io(e) => write!(f, "io: {e}"),
            DiscoveryError::NotDirectory(p) => write!(f, "not dir: {}", p.display()),
            DiscoveryError::NoCandidates => write!(f, "no entity candidates"),
        }
    }
}
impl std::error::Error for DiscoveryError {}

pub fn discover(
    scripts_dir: &Path,
    reference_path: Option<&Path>,
) -> Result<DiscoveryReport, DiscoveryError> {
    if !scripts_dir.is_dir() {
        return Err(DiscoveryError::NotDirectory(scripts_dir.to_path_buf()));
    }
    let mut sources: BTreeMap<String, String> = BTreeMap::new();
    for entry in fs::read_dir(scripts_dir).map_err(DiscoveryError::Io)? {
        let entry = entry.map_err(DiscoveryError::Io)?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("as") {
            continue;
        }
        let body = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let qname = match parse_as3_source(&body) {
            Ok(cs) => cs.qname,
            Err(_) => continue,
        };
        sources.insert(qname, body);
    }
    let ref_val: Option<serde_json::Value> = reference_path.and_then(|p| {
        let raw = fs::read_to_string(p).unwrap_or_default();
        serde_json::from_str(&raw).ok()
    });
    discover_from_sources(&sources, ref_val.as_ref())
}

pub fn discover_from_sources(
    sources: &BTreeMap<String, String>,
    reference: Option<&serde_json::Value>,
) -> Result<DiscoveryReport, DiscoveryError> {
    let mut parsed: BTreeMap<String, ClassSource> = BTreeMap::new();
    for (qname, body) in sources {
        if let Ok(cs) = parse_as3_source(body) {
            parsed.insert(qname.clone(), cs);
        }
    }
    let ref_fp: Option<RefFingerprint> = reference.and_then(extract_ref_fingerprint);
    let mut candidates: Vec<CandidateInfo> = Vec::new();
    for (qname, cs) in &parsed {
        if cs.fields.len() >= 20 {
            if let Some(c) = score_candidate(qname, cs, &parsed, ref_fp.as_ref()) {
                candidates.push(c);
            }
        }
    }
    if candidates.is_empty() {
        return Err(DiscoveryError::NoCandidates);
    }
    candidates.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.qname.cmp(&b.qname)));
    let winner = candidates.first().cloned();
    let mut unresolved = Vec::new();
    if let Some(ref w) = winner {
        for role in &["score", "lives", "placement"] {
            if !w.semantic_fields.contains_key(*role) {
                unresolved.push(role.to_string());
            }
        }
    }
    Ok(DiscoveryReport {
        status: DiscoveryStatus::Success,
        algorithm_version: "2.2a.1".into(),
        winner,
        candidates,
        unresolved_roles: unresolved,
        warnings: vec![],
    })
}

struct RefFingerprint {
    u32_count: u32,
    atom_count: u32,
    double_count: u32,
    instance_size: usize,
    slot_count: usize,
}
fn extract_ref_fingerprint(r: &serde_json::Value) -> Option<RefFingerprint> {
    let classes = r.get("classes")?.as_object()?;
    for known in &["\u{00a7}_-S5s\u{00a7}", "\u{00a7}_-a3a\u{00a7}"] {
        if let Some(cls) = classes.get(*known) {
            if let Some(fp) = extract_one_fp(cls) {
                return Some(fp);
            }
        }
    }
    for (_, cls) in classes {
        if let Some(fp) = extract_one_fp(cls) {
            if fp.u32_count == 175 && fp.atom_count == 72 && fp.double_count == 35 {
                return Some(fp);
            }
        }
    }
    None
}
fn extract_one_fp(cls: &serde_json::Value) -> Option<RefFingerprint> {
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
    let slot_count = cls.get("slots")?.as_array()?.len();
    Some(RefFingerprint {
        u32_count,
        atom_count,
        double_count,
        instance_size,
        slot_count,
    })
}

/// Role -> (exact names, expected type substrings). Resolution precedence:
/// exact normalized name first, then alias, then structural-only, then unresolved.
fn role_names(role: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    match role {
        "damage" => Some((&["damage"], &["number"])),
        "game_ref" => Some((&["Game"], &["GameType"])),
        "player_id" => Some((&["playerID"], &["uint", "int"])),
        "entity_id" => Some((&["entityID"], &["uint", "int"])),
        "team_index" => Some((&["teamIndex"], &["uint", "int"])),
        "pos_y" => Some((&["posY", "positionY"], &[])),
        "pos_x" => Some((&["posX", "positionX"], &[])),
        "current_floor" => Some((
            &[
                "currentFloorPtr",
                "currentPlatform",
                "groundPlatform",
                "prevGroundPlatform",
            ],
            &[],
        )),
        _ => None,
    }
}

/// Resolve a semantic role inside a class by exact/alias name with type checks.
/// Returns None if the role should not be claimed.
fn resolve_semantic_field(
    cs: &ClassSource,
    role: &str,
    layout: &crate::model::PoolLayout,
) -> Option<(SemanticField, SlotKind, u32, String)> {
    let (exact, type_subs) = role_names(role)?;
    let field = cs.fields.iter().find(|f| {
        let nm = f.name.to_lowercase();
        exact.iter().any(|e| nm == e.to_lowercase())
    })?;
    let kind = classify_type(&field.type_name);
    // Type compatibility when required.
    if !type_subs.is_empty() {
        let t = field.type_name.to_lowercase();
        let ok = type_subs.iter().any(|s| t.contains(&s.to_lowercase()));
        if !ok {
            return None;
        }
    }
    let slot_idx = match kind {
        SlotKind::U32 => u32_slot_idx(cs, &field.name)?,
        SlotKind::Atom => atom_slot_idx(cs, &field.name),
        SlotKind::Double => double_slot_idx(cs, &field.name)?,
    };
    let offset = crate::slot_layout::slot_offset(layout, kind, slot_idx);
    // Primary (exact) name is the first entry in the role table; everything else is an alias.
    let primary = exact.first().map(|e| e.to_lowercase()).unwrap_or_default();
    let resolution = if field.name.to_lowercase() == primary {
        "exact_name"
    } else {
        "alias"
    };
    Some((
        SemanticField {
            field_name: field.name.clone(),
            declared_type: field.type_name.clone(),
            slot_kind: format!("{:?}", kind).to_lowercase(),
            offset: crate::model::fmt_hex(offset),
            confidence: Confidence::High,
            resolution: resolution.into(),
        },
        kind,
        slot_idx,
        resolution.to_string(),
    ))
}

fn score_candidate(
    qname: &str,
    cs: &ClassSource,
    all: &BTreeMap<String, ClassSource>,
    ref_fp: Option<&RefFingerprint>,
) -> Option<CandidateInfo> {
    let (u, a, d) = count_fields(cs);
    let layout = crate::slot_layout::compute_pool_layout(SCRIPT_OBJECT_HEADER_SIZE, u, a, d);
    let inst_size = crate::slot_layout::instance_size(&layout);
    let inst_size_str = crate::model::fmt_hex(inst_size);
    let mut breakdown = ScoreBreakdown::default();
    let mut evidence: Vec<String> = Vec::new();
    let mut semantic: BTreeMap<String, SemanticField> = BTreeMap::new();
    let mut relationships: Vec<Relationship> = Vec::new();
    let mut ref_matches: Vec<ReferenceMatch> = Vec::new();

    if cs.fields.len() >= 200 {
        breakdown.large_state_class = 30;
        evidence.push(format!("{} fields (large entity)", cs.fields.len()));
    } else if cs.fields.len() >= 100 {
        breakdown.large_state_class = 15;
        evidence.push(format!("{} fields (medium)", cs.fields.len()));
    }

    // Semantic resolution by exact/alias name — NOT first-field heuristics.
    let mut resolved = BTreeMap::new();
    for role in &[
        "damage",
        "game_ref",
        "player_id",
        "entity_id",
        "team_index",
        "pos_y",
        "pos_x",
        "current_floor",
    ] {
        if let Some((sf, _kind, _idx, res)) = resolve_semantic_field(cs, role, &layout) {
            resolved.insert((*role).to_string(), (sf, res));
        }
    }

    if let Some((sf, _)) = resolved.get("damage") {
        breakdown.damage_anchor = 20;
        evidence.push(format!(
            "damage: {}:{} @ {}",
            sf.field_name, sf.declared_type, sf.offset
        ));
        semantic.insert("damage".into(), sf.clone());
    }

    let u32_count = cs
        .fields
        .iter()
        .filter(|f| classify_type(&f.type_name) == SlotKind::U32)
        .count();
    if u32_count >= 50 {
        breakdown.u32_state_density = 15;
        evidence.push("many u32 fields (position/state)".into());
    }

    if let Some((sf, _)) = resolved.get("game_ref") {
        breakdown.game_reference = 15;
        evidence.push(format!(
            "Game ref: {} -> {}",
            sf.field_name, sf.declared_type
        ));
        semantic.insert("game_ref".into(), sf.clone());
        relationships.push(Relationship {
            role: "game_ref".into(),
            target_qname: sf.declared_type.clone(),
            evidence: format!("field {} references {}", sf.field_name, sf.declared_type),
        });
    }

    for (gs_qname, gs_cs) in all {
        let vt = format!("Vector.<{qname}>");
        if gs_cs.fields.iter().any(|f| f.type_name == vt)
            && gs_cs.fields.iter().any(|f| f.type_name == qname)
        {
            breakdown.session_relationship = 25;
            evidence.push(format!(
                "in GameSession {} (Vector<{}> + scalar)",
                gs_qname, qname
            ));
            relationships.push(Relationship {
                role: "gs_entity".into(),
                target_qname: gs_qname.clone(),
                evidence: "Vector<T> + T".into(),
            });
            break;
        }
    }

    // Identifier anchors: emit both entity_id and player_id when both resolve;
    // the anchor score is awarded at most once.
    if resolved.contains_key("entity_id") || resolved.contains_key("player_id") {
        breakdown.identifier_anchor = 10;
    }
    if let Some((sf, _)) = resolved.get("entity_id") {
        evidence.push(format!("entity ID: {} @ {}", sf.field_name, sf.offset));
        semantic.insert("entity_id".into(), sf.clone());
    }
    if let Some((sf, _)) = resolved.get("player_id") {
        evidence.push(format!("player ID: {} @ {}", sf.field_name, sf.offset));
        semantic.insert("player_id".into(), sf.clone());
    }

    if let Some((sf, _)) = resolved.get("team_index") {
        breakdown.team_anchor = 5;
        evidence.push(format!("team: {} @ {}", sf.field_name, sf.offset));
        semantic.insert("team_index".into(), sf.clone());
    }

    if let Some((sf, _)) = resolved.get("pos_x") {
        semantic.insert("pos_x".into(), sf.clone());
    }
    if let Some((sf, _)) = resolved.get("pos_y") {
        semantic.insert("pos_y".into(), sf.clone());
    }
    if let Some((sf, _)) = resolved.get("current_floor") {
        semantic.insert("current_floor".into(), sf.clone());
    }

    if let Some(rf) = ref_fp {
        let pool_ok = rf.u32_count == u && rf.atom_count == a && rf.double_count == d;
        let size_ok = rf.instance_size == inst_size;
        let slots_ok = rf.slot_count == cs.fields.len();
        if pool_ok && size_ok && slots_ok {
            breakdown.historical_fingerprint = 30;
            evidence.push(format!(
                "ref match: pools={} size={} slots={}",
                pool_ok, size_ok, slots_ok
            ));
        }
        ref_matches.push(ReferenceMatch {
            reference_qname: "ref".into(),
            match_kind: if pool_ok && size_ok && slots_ok {
                "exact_structural_fingerprint".into()
            } else {
                "partial".into()
            },
            confidence: if pool_ok && size_ok && slots_ok {
                Confidence::High
            } else {
                Confidence::Medium
            },
            matched_pools: pool_ok,
            matched_size: size_ok,
            matched_slot_count: slots_ok,
        });
    }
    breakdown.total = breakdown.large_state_class
        + breakdown.damage_anchor
        + breakdown.u32_state_density
        + breakdown.game_reference
        + breakdown.session_relationship
        + breakdown.historical_fingerprint
        + breakdown.identifier_anchor
        + breakdown.team_anchor;
    let confidence = if breakdown.total >= 80 {
        Confidence::High
    } else if breakdown.total >= 50 {
        Confidence::Medium
    } else {
        Confidence::Low
    };
    Some(CandidateInfo {
        qname: qname.to_string(),
        score: breakdown.total,
        confidence,
        evidence,
        score_breakdown: breakdown,
        pools: CandidatePools {
            u32_count: u,
            atom_count: a,
            double_count: d,
        },
        instance_size: inst_size_str,
        slot_count: cs.fields.len(),
        relationships,
        semantic_fields: semantic,
        reference_matches: ref_matches,
    })
}

fn count_fields(cs: &ClassSource) -> (u32, u32, u32) {
    let mut u = 0u32;
    let mut a = 0u32;
    let mut d = 0u32;
    for f in &cs.fields {
        match classify_type(&f.type_name) {
            SlotKind::U32 => u += 1,
            SlotKind::Atom => a += 1,
            SlotKind::Double => d += 1,
        }
    }
    (u, a, d)
}
fn double_slot_idx(cs: &ClassSource, name: &str) -> Option<u32> {
    let mut d = 0u32;
    for f in &cs.fields {
        if classify_type(&f.type_name) == SlotKind::Double {
            if f.name == name {
                return Some(d);
            }
            d += 1;
        }
    }
    None
}
fn atom_slot_idx(cs: &ClassSource, name: &str) -> u32 {
    let mut a = 0u32;
    for f in &cs.fields {
        if classify_type(&f.type_name) == SlotKind::Atom {
            if f.name == name {
                return a;
            }
            a += 1;
        }
    }
    a
}
fn u32_slot_idx(cs: &ClassSource, name: &str) -> Option<u32> {
    let mut u = 0u32;
    for f in &cs.fields {
        if classify_type(&f.type_name) == SlotKind::U32 {
            if f.name == name {
                return Some(u);
            }
            u += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mk_src(qname: &str, fields: &[(&str, &str)]) -> String {
        let mut body = format!("package {{ public class {qname} {{\n");
        for (n, t) in fields {
            body.push_str(&format!("public var {n}:{t};\n"));
        }
        body.push_str("}}\n}}\n");
        body
    }

    #[test]
    fn discovers_entity_from_structural_evidence() {
        let mut sources = BTreeMap::new();
        let mut fp: Vec<(String, String)> = vec![];
        for i in 0..80 {
            fp.push((format!("u{i}"), "uint".into()));
        }
        fp.push(("damage".into(), "Number".into()));
        for i in 0..70 {
            fp.push((format!("a{i}"), "Object".into()));
        }
        fp.push(("Game".into(), "GameType".into()));
        for i in 0..94 {
            fp.push((format!("u2_{i}"), "uint".into()));
        }
        for i in 0..34 {
            fp.push((format!("d{i}"), "Number".into()));
        }
        fp.push(("entityID".into(), "uint".into()));
        fp.push(("teamIndex".into(), "uint".into()));
        let fr: Vec<(&str, &str)> = fp.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        sources.insert("Entity".into(), mk_src("Entity", &fr));
        sources.insert(
            "GameType".into(),
            mk_src(
                "GameType",
                &[("entities", "Vector.<Entity>"), ("localPlayer", "Entity")],
            ),
        );
        let report = discover_from_sources(&sources, None).unwrap();
        let w = report.winner.unwrap();
        assert_eq!(w.qname, "Entity");
        assert!(w.score >= 70, "Entity score {} too low", w.score);
        assert!(w.score_breakdown.total > 0);
        // damage resolved by exact name
        assert_eq!(
            w.semantic_fields.get("damage").unwrap().field_name,
            "damage"
        );
        assert_eq!(
            w.semantic_fields.get("game_ref").unwrap().field_name,
            "Game"
        );
    }

    #[test]
    fn bounce_threshold_not_damage() {
        // A Number field named bounceThresholdX must NOT be claimed as damage.
        let mut sources = BTreeMap::new();
        let mut fp: Vec<(String, String)> = vec![];
        for i in 0..80 {
            fp.push((format!("u{i}"), "uint".into()));
        }
        fp.push(("bounceThresholdX".into(), "Number".into()));
        for i in 0..71 {
            fp.push((format!("a{i}"), "Object".into()));
        }
        for i in 0..95 {
            fp.push((format!("u2_{i}"), "uint".into()));
        }
        for i in 0..34 {
            fp.push((format!("d{i}"), "Number".into()));
        }
        let fr: Vec<(&str, &str)> = fp.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        sources.insert("Entity".into(), mk_src("Entity", &fr));
        let report = discover_from_sources(&sources, None).unwrap();
        let w = report.winner.unwrap();
        // No damage claim because there is no field literally named damage.
        assert!(
            !w.semantic_fields.contains_key("damage"),
            "bounceThresholdX must not be selected as damage"
        );
    }

    #[test]
    fn gameactor_not_selected_as_game() {
        // A field typed GameActor (not GameType) must not be the primary game_ref.
        let mut sources = BTreeMap::new();
        let mut fp: Vec<(String, String)> = vec![];
        for i in 0..80 {
            fp.push((format!("u{i}"), "uint".into()));
        }
        fp.push(("damage".into(), "Number".into()));
        for i in 0..70 {
            fp.push((format!("a{i}"), "Object".into()));
        }
        fp.push(("Game".into(), "GameType".into()));
        fp.push(("_SafeStr_18377".into(), "GameActor".into()));
        for i in 0..94 {
            fp.push((format!("u2_{i}"), "uint".into()));
        }
        for i in 0..34 {
            fp.push((format!("d{i}"), "Number".into()));
        }
        let fr: Vec<(&str, &str)> = fp.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        sources.insert("Entity".into(), mk_src("Entity", &fr));
        let report = discover_from_sources(&sources, None).unwrap();
        let w = report.winner.unwrap();
        let gf = w.semantic_fields.get("game_ref").unwrap();
        assert_eq!(gf.field_name, "Game");
        assert_eq!(gf.declared_type, "GameType");
    }

    #[test]
    fn ranks_by_score_ties_broken_by_qname() {
        let mut sources = BTreeMap::new();
        sources.insert(
            "Small".into(),
            mk_src("Small", &[("x", "int"), ("y", "int")]),
        );
        let mn: Vec<String> = (0..30).map(|i| format!("f{i}")).collect();
        let mr: Vec<(&str, &str)> = mn.iter().map(|s| (s.as_str(), "uint")).collect();
        sources.insert("Medium".into(), mk_src("Medium", &mr));
        let bs: Vec<String> = (0..150).map(|i| format!("b{i}")).collect();
        let mut bf: Vec<(&str, &str)> = vec![("damage", "Number"), ("entityID", "uint")];
        for (i, b) in bs.iter().enumerate() {
            bf.push((b.as_str(), if i % 2 == 0 { "uint" } else { "Object" }));
        }
        sources.insert("BigEntity".into(), mk_src("BigEntity", &bf));
        let report = discover_from_sources(&sources, None).unwrap();
        assert_eq!(report.candidates[0].qname, "BigEntity");
    }

    #[test]
    fn discovery_works_without_reference() {
        let mut sources = BTreeMap::new();
        let mut fp: Vec<(String, String)> = vec![];
        for i in 0..80 {
            fp.push((format!("u{i}"), "uint".into()));
        }
        fp.push(("damage".into(), "Number".into()));
        for i in 0..71 {
            fp.push((format!("a{i}"), "Object".into()));
        }
        for i in 0..95 {
            fp.push((format!("u2_{i}"), "uint".into()));
        }
        for i in 0..35 {
            fp.push((format!("d{i}"), "Number".into()));
        }
        fp.push(("playerID".into(), "uint".into()));
        fp.push(("teamIndex".into(), "uint".into()));
        let fr: Vec<(&str, &str)> = fp.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        sources.insert("Entity".into(), mk_src("Entity", &fr));
        let report = discover_from_sources(&sources, None).unwrap();
        assert!(report.winner.is_some());
        assert_eq!(report.winner.unwrap().qname, "Entity");
    }

    #[test]
    fn emits_both_player_id_and_entity_id() {
        // Both playerID and entityID must be emitted as separate semantic fields.
        let mut sources = BTreeMap::new();
        let mut fp: Vec<(String, String)> = vec![];
        for i in 0..80 {
            fp.push((format!("u{i}"), "uint".into()));
        }
        fp.push(("damage".into(), "Number".into()));
        for i in 0..70 {
            fp.push((format!("a{i}"), "Object".into()));
        }
        fp.push(("Game".into(), "GameType".into()));
        for i in 0..94 {
            fp.push((format!("u2_{i}"), "uint".into()));
        }
        for i in 0..34 {
            fp.push((format!("d{i}"), "Number".into()));
        }
        fp.push(("playerID".into(), "uint".into()));
        fp.push(("entityID".into(), "uint".into()));
        fp.push(("teamIndex".into(), "uint".into()));
        fp.push(("posX".into(), "Number".into()));
        fp.push(("posY".into(), "Number".into()));
        let fr: Vec<(&str, &str)> = fp.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        sources.insert("Entity".into(), mk_src("Entity", &fr));
        let report = discover_from_sources(&sources, None).unwrap();
        let w = report.winner.unwrap();
        assert_eq!(
            w.semantic_fields.get("player_id").unwrap().field_name,
            "playerID"
        );
        assert_eq!(
            w.semantic_fields.get("entity_id").unwrap().field_name,
            "entityID"
        );
        assert!(w.score_breakdown.identifier_anchor == 10);
    }

    #[test]
    fn deterministic_tie_ordering() {
        let mut sources = BTreeMap::new();
        let fstrings: Vec<String> = (0..100).map(|i| format!("f{i}")).collect();
        let f1: Vec<(&str, &str)> = fstrings.iter().map(|s| (s.as_str(), "uint")).collect();
        sources.insert("AAA".into(), mk_src("AAA", &f1));
        sources.insert("ZZZ".into(), mk_src("ZZZ", &f1));
        let report = discover_from_sources(&sources, None).unwrap();
        assert!(report.candidates.len() >= 2);
        let a_pos = report.candidates.iter().position(|c| c.qname == "AAA");
        let z_pos = report.candidates.iter().position(|c| c.qname == "ZZZ");
        assert!(a_pos.unwrap() < z_pos.unwrap());
    }
}
