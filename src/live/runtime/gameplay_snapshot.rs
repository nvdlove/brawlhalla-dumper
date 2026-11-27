//! Phase 3D lightweight gameplay snapshots from previously discovered roots.
//!
//! This path performs no heap scan.  It re-authenticates epoch-local GameType
//! and CameraController ScriptObjects, follows the exact current-build Entity
//! roster, and promotes the scalar controlled Entity only when it is also a
//! validated member of that roster.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::action_fields::{
    capture_entity_action_with_layout, EntityActionSnapshot,
};
use crate::live::runtime::combat_fields::{
    capture_entity_combat_with_layout, CombatTypePins, EntityCombatSnapshot,
};
use crate::live::runtime::entity_layout::EntityLayout;
use crate::live::runtime::gameplay_fields::{
    capture_camera_gameplay, capture_entity_gameplay_with_layout, project_entity_to_screen,
    CameraGameplaySnapshot, EntityGameplaySnapshot, ScreenProjectionSnapshot,
};
use crate::live::runtime::input_fields::{capture_entity_input_with_layout, EntityInputSnapshot};
use crate::live::runtime::instances::{
    validate_current_scriptobject_instance, CheckJson, AVM_VTABLE_TRAITS_OFFSET,
};
use crate::live::runtime::object_vector::{
    inspect_entity_vector, validate_entity_object, EntityVectorSnapshot,
};
use crate::live::runtime::probe::{Check, ModuleBounds};
use crate::live::runtime::recovery_fields::{
    capture_entity_recovery_with_layout, EntityRecoverySnapshot,
};
use crate::live::runtime::state_fields::{capture_entity_state_with_layout, EntityStateSnapshot};
use crate::live::runtime::status_fields::{
    capture_entity_status_with_layout, capture_match_life_settings_with_layout,
    EntityStatusSnapshot, MatchLifeSettingsSnapshot, StatusTypePins,
};
use serde::Serialize;
use std::collections::BTreeSet;

#[cfg(test)]
pub const GAME_ENTITIES_VECTOR_OFFSET: u64 = 0x580;
#[cfg(test)]
pub const GAME_CONTROLLED_ENTITY_OFFSET: u64 = 0x600;
pub const CAMERA_GAME_OFFSET: u64 = 0x80;
#[allow(dead_code)]
pub const GAME_STATE_FLAGS_OFFSET: u64 = 0x214;

#[derive(Debug, Clone)]
pub struct ExactRoot {
    pub object_address: u64,
    pub vtable_address: u64,
    pub traits_address: u64,
    pub instance_size: u32,
}

#[derive(Debug, Clone)]
pub struct GameplayRoots {
    pub game: ExactRoot,
    pub camera: ExactRoot,
    pub entity_vtable_address: u64,
    pub entity_traits_address: u64,
    pub entity_instance_size: u32,
    pub entity_layout: &'static EntityLayout,
    pub combat_pins: Option<CombatTypePins>,
    pub status_pins: Option<StatusTypePins>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RootSnapshot {
    pub object_address: String,
    pub vtable_address: String,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ControlledEntitySnapshot {
    pub field_offset: String,
    pub object_address: Option<String>,
    pub status: String,
    pub validated_roster_member: bool,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameplaySnapshot {
    pub status: String,
    pub game: RootSnapshot,
    pub camera: RootSnapshot,
    pub camera_game_link: CheckJson,
    pub entity_vtable_binding: CheckJson,
    pub game_state_flags: Option<u32>,
    pub game_state_flags_hex: Option<String>,
    pub roster_field_offset: String,
    pub roster: Option<EntityVectorSnapshot>,
    pub controlled_entity: ControlledEntitySnapshot,
    pub roster_entity_count: usize,
    pub local_controlled_entity: Option<String>,
    pub phase3e_status: String,
    pub entities: Vec<EntityGameplaySnapshot>,
    pub local_controlled_roster_index: Option<usize>,
    pub camera_view: Option<CameraGameplaySnapshot>,
    pub phase3f_status: String,
    pub screen_projections: Vec<ScreenProjectionSnapshot>,
    pub local_controlled_projection: Option<ScreenProjectionSnapshot>,
    pub phase4a_status: String,
    pub combat_entities: Vec<EntityCombatSnapshot>,
    pub local_controlled_combat: Option<EntityCombatSnapshot>,
    pub phase4o_status: String,
    pub phase4e_status: String,
    pub state_entities: Vec<EntityStateSnapshot>,
    pub local_controlled_state: Option<EntityStateSnapshot>,
    pub phase4i_status: String,
    pub action_entities: Vec<EntityActionSnapshot>,
    pub local_controlled_action: Option<EntityActionSnapshot>,
    pub phase4f_status: String,
    pub match_life_settings: Option<MatchLifeSettingsSnapshot>,
    pub status_entities: Vec<EntityStatusSnapshot>,
    pub local_controlled_status: Option<EntityStatusSnapshot>,
    pub phase4j_status: String,
    pub recovery_entities: Vec<EntityRecoverySnapshot>,
    pub local_controlled_recovery: Option<EntityRecoverySnapshot>,
    pub phase4p_status: String,
    pub local_controlled_input: Option<EntityInputSnapshot>,
}

fn root_snapshot(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    root: &ExactRoot,
) -> (RootSnapshot, bool) {
    let (checks, ok) = validate_current_scriptobject_instance(
        mem,
        air,
        root.object_address,
        root.vtable_address,
        root.traits_address,
        root.instance_size,
    );
    (
        RootSnapshot {
            object_address: hex64(root.object_address),
            vtable_address: hex64(root.vtable_address),
            status: if ok { "validated" } else { "invalid" }.into(),
            checks: checks.into_iter().map(Into::into).collect(),
        },
        ok,
    )
}

fn read_u32(mem: &mut dyn LiveMemory, address: u64) -> Option<u32> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

pub fn capture_gameplay_snapshot(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    roots: &GameplayRoots,
) -> GameplaySnapshot {
    let (game, game_ok) = root_snapshot(mem, air, &roots.game);
    let (camera, camera_ok) = root_snapshot(mem, air, &roots.camera);

    let camera_game = if camera_ok {
        mem.read_u64(roots.camera.object_address + CAMERA_GAME_OFFSET)
            .ok()
    } else {
        None
    };
    let camera_link_ok = camera_game == Some(roots.game.object_address);
    let camera_game_link = Check::new(
        "camera_game_backref_exact",
        camera_link_ok,
        format!(
            "observed={} expected={}",
            camera_game
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(roots.game.object_address)
        ),
    )
    .into();

    let observed_entity_traits = mem
        .read_u64(roots.entity_vtable_address + AVM_VTABLE_TRAITS_OFFSET)
        .ok();
    let entity_vtable_ok = observed_entity_traits == Some(roots.entity_traits_address);
    let entity_vtable_binding = Check::new(
        "entity_vtable_traits_exact",
        entity_vtable_ok,
        format!(
            "observed={} expected={}",
            observed_entity_traits
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(roots.entity_traits_address)
        ),
    )
    .into();

    let game_state_flags = if game_ok {
        read_u32(
            mem,
            roots.game.object_address + roots.entity_layout.game_layout().state_flags,
        )
    } else {
        None
    };
    let game_state_flags_hex = game_state_flags.map(|v| format!("0x{v:08X}"));

    let vector_address = if game_ok {
        mem.read_u64(roots.game.object_address + roots.entity_layout.roster_offset)
            .ok()
    } else {
        None
    };
    let roster = match (vector_address, entity_vtable_ok) {
        (Some(vector), true) if vector != 0 => Some(inspect_entity_vector(
            mem,
            air,
            vector,
            roots.entity_vtable_address,
            roots.entity_instance_size,
            roots.game.object_address,
        )),
        _ => None,
    };

    let validated_roster_objects: Vec<u64> = roster
        .as_ref()
        .filter(|r| r.status == "validated" || r.status == "validated_empty")
        .into_iter()
        .flat_map(|r| r.entries.iter())
        .filter(|e| e.status == "validated_entity")
        .filter_map(|e| e.object_address.as_deref())
        .filter_map(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .collect();
    let validated_roster: BTreeSet<u64> = validated_roster_objects.iter().copied().collect();
    let roster_entity_count = validated_roster.len();
    let entities = validated_roster_objects
        .iter()
        .copied()
        .map(|object| {
            capture_entity_gameplay_with_layout(
                mem,
                air,
                object,
                roots.entity_instance_size,
                roots.entity_layout,
            )
        })
        .collect::<Vec<_>>();
    let camera_view = if camera_ok {
        Some(capture_camera_gameplay(
            mem,
            air,
            roots.camera.object_address,
        ))
    } else {
        None
    };

    let scalar = if game_ok {
        mem.read_u64(roots.game.object_address + roots.entity_layout.local_entity_offset)
            .ok()
    } else {
        None
    };
    let controlled_entity = match scalar {
        Some(0) => ControlledEntitySnapshot {
            field_offset: format!("0x{:X}", roots.entity_layout.local_entity_offset),
            object_address: None,
            status: "absent".into(),
            validated_roster_member: false,
            checks: Vec::new(),
        },
        Some(object) if entity_vtable_ok => {
            let (checks, object_ok) = validate_entity_object(
                mem,
                air,
                object,
                roots.entity_vtable_address,
                roots.entity_instance_size,
                roots.game.object_address,
            );
            let roster_member = validated_roster.contains(&object);
            ControlledEntitySnapshot {
                field_offset: format!("0x{:X}", roots.entity_layout.local_entity_offset),
                object_address: Some(hex64(object)),
                status: if object_ok && roster_member {
                    "local_controlled_entity_confirmed_for_build"
                } else if object_ok {
                    "validated_entity_not_in_validated_roster"
                } else {
                    "invalid_entity"
                }
                .into(),
                validated_roster_member: roster_member,
                checks: checks.into_iter().map(Into::into).collect(),
            }
        }
        Some(object) => ControlledEntitySnapshot {
            field_offset: format!("0x{:X}", roots.entity_layout.local_entity_offset),
            object_address: Some(hex64(object)),
            status: "entity_vtable_binding_invalid".into(),
            validated_roster_member: false,
            checks: Vec::new(),
        },
        None => ControlledEntitySnapshot {
            field_offset: format!("0x{:X}", roots.entity_layout.local_entity_offset),
            object_address: None,
            status: "unreadable".into(),
            validated_roster_member: false,
            checks: Vec::new(),
        },
    };

    let local_controlled_entity =
        if controlled_entity.status == "local_controlled_entity_confirmed_for_build" {
            controlled_entity.object_address.clone()
        } else {
            None
        };
    let local_controlled_roster_index = if local_controlled_entity.is_some() {
        scalar.and_then(|object| {
            validated_roster_objects
                .iter()
                .position(|candidate| *candidate == object)
        })
    } else {
        None
    };
    let screen_projections = camera_view
        .as_ref()
        .map(|camera| {
            entities
                .iter()
                .filter_map(|entity| project_entity_to_screen(entity, camera))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let local_controlled_projection = local_controlled_entity.as_ref().and_then(|address| {
        screen_projections
            .iter()
            .find(|projection| &projection.object_address == address)
            .cloned()
    });
    let match_life_settings = roots.status_pins.as_ref().map(|pins| {
        capture_match_life_settings_with_layout(
            mem,
            air,
            roots.game.object_address,
            pins,
            roots.entity_layout,
        )
    });
    let simulation_time_ms = match_life_settings
        .as_ref()
        .and_then(|settings| settings.simulation_time_ms);
    let combat_entities = roots
        .combat_pins
        .as_ref()
        .map(|pins| {
            validated_roster_objects
                .iter()
                .copied()
                .map(|object| {
                    capture_entity_combat_with_layout(
                        mem,
                        air,
                        object,
                        simulation_time_ms,
                        pins,
                        roots.entity_layout,
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let local_controlled_combat = local_controlled_roster_index
        .and_then(|index| combat_entities.get(index))
        .cloned();
    let state_entities = validated_roster_objects
        .iter()
        .copied()
        .map(|object| {
            capture_entity_state_with_layout(
                mem,
                air,
                object,
                roots.entity_instance_size,
                roots.entity_layout,
            )
        })
        .collect::<Vec<_>>();
    let local_controlled_state = local_controlled_roster_index
        .and_then(|index| state_entities.get(index))
        .cloned();
    let phase4e_status = if roster_entity_count == 0 {
        "not_active"
    } else if state_entities.len() == roster_entity_count
        && state_entities
            .iter()
            .all(|state| state.status == "validated_current_build_movement_state")
        && local_controlled_state.is_some()
    {
        "validated_current_build_movement_state_snapshot"
    } else {
        "invalid_or_partial"
    };

    let action_entities = validated_roster_objects
        .iter()
        .copied()
        .map(|object| {
            capture_entity_action_with_layout(
                mem,
                air,
                object,
                roots.entity_instance_size,
                roots.entity_layout,
            )
        })
        .collect::<Vec<_>>();
    let local_controlled_action = local_controlled_roster_index
        .and_then(|index| action_entities.get(index))
        .cloned();
    let phase4i_status = if roster_entity_count == 0 {
        "not_active"
    } else if action_entities.len() == roster_entity_count
        && action_entities
            .iter()
            .all(|action| action.status == "validated_current_build_action_state")
        && local_controlled_action.is_some()
    {
        "validated_current_build_action_state_snapshot"
    } else {
        "invalid_or_partial"
    };

    let configured_starting_lives = match_life_settings
        .as_ref()
        .filter(|settings| settings.status == "validated_current_build_life_settings")
        .and_then(|settings| settings.configured_starting_lives);
    let status_entities = roots
        .status_pins
        .as_ref()
        .map(|pins| {
            validated_roster_objects
                .iter()
                .copied()
                .map(|object| {
                    capture_entity_status_with_layout(
                        mem,
                        air,
                        object,
                        roots.entity_instance_size,
                        pins,
                        configured_starting_lives,
                        match_life_settings
                            .as_ref()
                            .and_then(|settings| settings.simulation_time_ms),
                        roots.entity_layout,
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let local_controlled_status = local_controlled_roster_index
        .and_then(|index| status_entities.get(index))
        .cloned();
    let phase4f_status = if roots.status_pins.is_none() {
        "not_requested"
    } else if roster_entity_count == 0 {
        "not_active"
    } else if match_life_settings
        .as_ref()
        .is_some_and(|settings| settings.status == "validated_current_build_life_settings")
        && status_entities.len() == roster_entity_count
        && status_entities
            .iter()
            .all(|status| status.status == "validated_current_build_entity_status")
        && local_controlled_status.is_some()
    {
        "validated_current_build_entity_status_snapshot"
    } else {
        "invalid_or_partial"
    };

    let recovery_entities = roots
        .combat_pins
        .as_ref()
        .map(|pins| {
            let simulation_time_ms = match_life_settings
                .as_ref()
                .and_then(|settings| settings.simulation_time_ms);
            validated_roster_objects
                .iter()
                .copied()
                .map(|object| {
                    capture_entity_recovery_with_layout(
                        mem,
                        air,
                        object,
                        roots.entity_instance_size,
                        simulation_time_ms,
                        pins,
                        roots.entity_layout,
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let local_controlled_recovery = local_controlled_roster_index
        .and_then(|index| recovery_entities.get(index))
        .cloned();

    let local_controlled_input = if local_controlled_entity.is_some() {
        scalar.map(|object| {
            capture_entity_input_with_layout(
                mem,
                air,
                object,
                roots.entity_instance_size,
                roots.game.object_address,
                roots.entity_layout,
            )
        })
    } else {
        None
    };
    let phase4p_status = if roster_entity_count == 0 {
        "not_active"
    } else if local_controlled_input
        .as_ref()
        .is_some_and(|input| input.status == "validated_current_build_input_state")
    {
        "validated_current_build_input_state_snapshot"
    } else {
        "invalid_or_partial"
    };

    let phase4a_status = if roots.combat_pins.is_none() {
        "not_requested"
    } else if roster_entity_count == 0 {
        "not_active"
    } else if combat_entities.len() == roster_entity_count
        && combat_entities
            .iter()
            .all(|combat| combat.status == "validated_current_build_combat_state")
        && local_controlled_combat.is_some()
    {
        "validated_current_build_combat_snapshot"
    } else {
        "invalid_or_partial"
    };

    let hit_parameters_valid = |combat: &EntityCombatSnapshot| {
        let active_ok = match combat.active_power_state.as_str() {
            "idle" => combat.active_power.is_none(),
            "active" => combat.active_power.as_ref().is_some_and(|power| {
                power.hit_parameters_status == "validated_current_build_current_cast_hit_parameters"
            }),
            _ => false,
        };
        let background_ok = match combat.background_power_state.as_str() {
            "idle" => combat.background_powers.is_empty(),
            "active" => {
                !combat.background_powers.is_empty()
                    && combat.background_powers.iter().all(|power| {
                        power.hit_parameters_status
                            == "validated_current_build_current_cast_hit_parameters"
                    })
            }
            _ => false,
        };
        active_ok && background_ok
    };
    let phase4o_status = if roots.combat_pins.is_none() {
        "not_requested"
    } else if roster_entity_count == 0 {
        "not_active"
    } else if phase4a_status == "validated_current_build_combat_snapshot"
        && combat_entities.len() == roster_entity_count
        && combat_entities.iter().all(hit_parameters_valid)
        && local_controlled_combat
            .as_ref()
            .is_some_and(hit_parameters_valid)
    {
        "validated_current_build_hit_parameters_snapshot"
    } else {
        "invalid_or_partial"
    };

    let phase4j_status = if roots.combat_pins.is_none() || roots.status_pins.is_none() {
        "not_requested"
    } else if roster_entity_count == 0 {
        "not_active"
    } else if phase4a_status == "validated_current_build_combat_snapshot"
        && phase4f_status == "validated_current_build_entity_status_snapshot"
        && recovery_entities.len() == roster_entity_count
        && recovery_entities
            .iter()
            .all(|recovery| recovery.status == "validated_current_build_recovery_state")
        && local_controlled_recovery.is_some()
    {
        "validated_current_build_recovery_snapshot"
    } else {
        "invalid_or_partial"
    };

    let phase3e_entities_ok = roster_entity_count != 0
        && entities.len() == roster_entity_count
        && entities
            .iter()
            .all(|entity| entity.status == "validated_current_build_gameplay_fields");
    let phase3e_camera_ok = camera_view
        .as_ref()
        .is_some_and(|camera| camera.status == "validated_current_build_camera_fields");
    let phase3e_status = if local_controlled_entity.is_some()
        && local_controlled_roster_index.is_some()
        && phase3e_entities_ok
        && phase3e_camera_ok
    {
        "validated_current_build_gameplay_snapshot"
    } else if roster_entity_count == 0 {
        "not_active"
    } else {
        "invalid_or_partial"
    };
    let phase3f_status = if phase3e_status == "validated_current_build_gameplay_snapshot"
        && screen_projections.len() == entities.len()
        && local_controlled_projection.is_some()
    {
        "validated_current_build_screen_projection"
    } else if roster_entity_count == 0 {
        "not_active"
    } else {
        "invalid_or_partial"
    };
    let roster_ok = roster
        .as_ref()
        .map(|r| r.status == "validated" || r.status == "validated_empty")
        .unwrap_or(false);
    let status = if game_ok
        && camera_ok
        && camera_link_ok
        && entity_vtable_ok
        && roster_ok
        && local_controlled_entity.is_some()
    {
        "validated_active_gameplay_with_local_controlled_entity"
    } else if game_ok && camera_ok && camera_link_ok && entity_vtable_ok && roster_ok {
        "validated_roots_and_roster"
    } else {
        "invalid_or_incomplete"
    };

    GameplaySnapshot {
        status: status.into(),
        game,
        camera,
        camera_game_link,
        entity_vtable_binding,
        game_state_flags,
        game_state_flags_hex,
        roster_field_offset: format!("0x{:X}", roots.entity_layout.roster_offset),
        roster,
        controlled_entity,
        roster_entity_count,
        local_controlled_entity,
        phase3e_status: phase3e_status.into(),
        entities,
        local_controlled_roster_index,
        camera_view,
        phase3f_status: phase3f_status.into(),
        screen_projections,
        local_controlled_projection,
        phase4a_status: phase4a_status.into(),
        combat_entities,
        local_controlled_combat,
        phase4o_status: phase4o_status.into(),
        phase4e_status: phase4e_status.into(),
        state_entities,
        local_controlled_state,
        phase4i_status: phase4i_status.into(),
        action_entities,
        local_controlled_action,
        phase4f_status: phase4f_status.into(),
        match_life_settings,
        status_entities,
        local_controlled_status,
        phase4j_status: phase4j_status.into(),
        recovery_entities,
        local_controlled_recovery,
        phase4p_status: phase4p_status.into(),
        local_controlled_input,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::entity_layout::LEGACY_ENTITY_LAYOUT;
    use crate::live::runtime::instances::{
        CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA, SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
    };
    use crate::live::runtime::object_vector::{
        CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA, CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA,
        CURRENT_VECTOR_SMASH_SECRET_RVA, ENTITY_GAME_OFFSET, TRACED_LIST_COOKIE_OFFSET,
        TRACED_LIST_ENTRIES_OFFSET, VECTOR_ATOM_LIST_DATA_OFFSET, VECTOR_ATOM_LIST_LEN_OFFSET,
        VECTOR_DEBUG_CREATED_OFFSET,
    };

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0130_0000;
    const FIRST_VIRTUAL: u64 = AIR_BASE + 0x2000;
    const GAME: u64 = 0x0000_4000_0010_0000;
    const CAMERA: u64 = 0x0000_4000_0020_0000;
    const VECTOR: u64 = 0x0000_4000_0030_0000;
    const DATA: u64 = 0x0000_4000_0040_0000;
    const ENTITY: u64 = 0x0000_4000_0050_0000;
    const GAME_VTABLE: u64 = 0x0000_4000_0060_0000;
    const CAMERA_VTABLE: u64 = 0x0000_4000_0070_0000;
    const ENTITY_VTABLE: u64 = 0x0000_4000_0080_0000;
    const GAME_TRAITS: u64 = 0x0000_4000_0090_0000;
    const CAMERA_TRAITS: u64 = 0x0000_4000_00A0_0000;
    const ENTITY_TRAITS: u64 = 0x0000_4000_00B0_0000;
    const SECRET: u32 = 0x2DAC_71EA;

    fn world(with_entity: bool) -> (FakeLiveMemory, ModuleBounds, GameplayRoots) {
        let mut m = FakeLiveMemory::new(32 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(0x0000_4000_0000_0000, 0x00C0_0000);
        m.write_u64(
            AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA,
            FIRST_VIRTUAL,
        );

        for (object, vtable, traits) in [
            (GAME, GAME_VTABLE, GAME_TRAITS),
            (CAMERA, CAMERA_VTABLE, CAMERA_TRAITS),
        ] {
            m.write_u64(object, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
            m.write_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, vtable);
            m.write_u64(vtable + AVM_VTABLE_TRAITS_OFFSET, traits);
        }
        m.write_u64(CAMERA + CAMERA_GAME_OFFSET, GAME);
        m.write_u32(GAME + GAME_STATE_FLAGS_OFFSET, 8);
        m.write_u64(GAME + GAME_ENTITIES_VECTOR_OFFSET, VECTOR);

        m.write_u64(VECTOR, AIR_BASE + CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA);
        m.write(VECTOR + VECTOR_DEBUG_CREATED_OFFSET, &[1]);
        m.write_u64(VECTOR + VECTOR_ATOM_LIST_DATA_OFFSET, DATA);
        m.write_u32(
            VECTOR + VECTOR_ATOM_LIST_LEN_OFFSET,
            if with_entity { 1 } else { 0 },
        );
        m.write_u64(DATA, AIR_BASE + CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA);
        m.write_u32(
            DATA + TRACED_LIST_COOKIE_OFFSET,
            SECRET ^ if with_entity { 1 } else { 0 },
        );
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, SECRET);
        m.write_u64(ENTITY_VTABLE + AVM_VTABLE_TRAITS_OFFSET, ENTITY_TRAITS);

        if with_entity {
            m.write_u64(DATA + TRACED_LIST_ENTRIES_OFFSET, ENTITY | 1);
            m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
            m.write_u64(ENTITY + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, ENTITY_VTABLE);
            m.write_u64(ENTITY + ENTITY_GAME_OFFSET, GAME);
            m.write_u64(GAME + GAME_CONTROLLED_ENTITY_OFFSET, ENTITY);
        }

        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
            GameplayRoots {
                game: ExactRoot {
                    object_address: GAME,
                    vtable_address: GAME_VTABLE,
                    traits_address: GAME_TRAITS,
                    instance_size: 0x6F0,
                },
                camera: ExactRoot {
                    object_address: CAMERA,
                    vtable_address: CAMERA_VTABLE,
                    traits_address: CAMERA_TRAITS,
                    instance_size: 0xD8,
                },
                entity_vtable_address: ENTITY_VTABLE,
                entity_traits_address: ENTITY_TRAITS,
                entity_instance_size: 0x638,
                entity_layout: &LEGACY_ENTITY_LAYOUT,
                combat_pins: None,
                status_pins: None,
            },
        )
    }

    #[test]
    fn validates_empty_reused_roots_without_promoting_local_entity() {
        let (mut m, air, roots) = world(false);
        let s = capture_gameplay_snapshot(&mut m, &air, &roots);
        assert_eq!(s.status, "validated_roots_and_roster");
        assert_eq!(s.game_state_flags, Some(8));
        assert_eq!(s.game_state_flags_hex.as_deref(), Some("0x00000008"));
        assert_eq!(s.roster_entity_count, 0);
        assert_eq!(s.controlled_entity.status, "absent");
        assert!(s.local_controlled_entity.is_none());
    }

    #[test]
    fn promotes_controlled_entity_only_when_validated_roster_member() {
        let (mut m, air, roots) = world(true);
        let s = capture_gameplay_snapshot(&mut m, &air, &roots);
        assert_eq!(
            s.status,
            "validated_active_gameplay_with_local_controlled_entity"
        );
        assert_eq!(s.roster_entity_count, 1);
        assert_eq!(
            s.controlled_entity.status,
            "local_controlled_entity_confirmed_for_build"
        );
        assert_eq!(s.local_controlled_entity, Some(hex64(ENTITY)));
    }

    #[test]
    fn rejects_controlled_entity_when_not_in_roster() {
        let (mut m, air, roots) = world(false);
        m.write_u64(GAME + GAME_CONTROLLED_ENTITY_OFFSET, ENTITY);
        m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(ENTITY + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, ENTITY_VTABLE);
        m.write_u64(ENTITY + ENTITY_GAME_OFFSET, GAME);
        let s = capture_gameplay_snapshot(&mut m, &air, &roots);
        assert_eq!(
            s.controlled_entity.status,
            "validated_entity_not_in_validated_roster"
        );
        assert!(s.local_controlled_entity.is_none());
    }
}
