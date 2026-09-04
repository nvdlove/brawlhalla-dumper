#![allow(dead_code)]
//! Stub reference modules — loaded from player_layout.json and tamarin_structs.rs.
//! In a Phase 3 live phase, these would hold parsed constant values.

pub fn load_player_layout(
    path: &std::path::Path,
) -> Result<crate::model::DumpReport, crate::error::DumperError> {
    let raw = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}
