//! Phase 4I current-build action / mobility-combat state decoding.
//!
//! These semantics come from the current gameplay ABC telemetry exporter (`_-s3l`):
//! Dashing, PostDash, DashJumping, DashRunning, DashID, IsDodgeLocked,
//! WallSliding, and FastFalling are exported directly from the Entity fields/functions
//! pinned below.  This layer is read-only and fail-closed.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::instances::{CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA};
use crate::live::runtime::probe::{Check, ModuleBounds};
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_FAST_FALLING_ENCODED_OFFSET: u64 = 0x3C; // _-633 / R2T()
#[allow(dead_code)]
pub const ENTITY_DODGE_LOCKED_ENCODED_OFFSET: u64 = 0x50; // _-XO / EX()
#[allow(dead_code)]
pub const ENTITY_POST_DASH_OFFSET: u64 = 0xB0; // _-12k : Boolean
#[allow(dead_code)]
pub const ENTITY_DASHING_OFFSET: u64 = 0x104; // _-a1o : Boolean
#[allow(dead_code)]
pub const ENTITY_DASH_RUNNING_OFFSET: u64 = 0x108; // _-H4c : Boolean
#[allow(dead_code)]
pub const ENTITY_DASH_JUMPING_OFFSET: u64 = 0x10C; // _-R5b : Boolean
#[allow(dead_code)]
pub const ENTITY_WALL_SLIDE_STATE_OFFSET: u64 = 0x16C; // _-V5q : uint; telemetry uses != 0
#[allow(dead_code)]
pub const ENTITY_DASH_ID_OFFSET: u64 = 0x2A0; // _-S4n : uint

#[derive(Debug, Clone, Serialize)]
pub struct EntityActionSnapshot {
    pub entity_address: String,
    pub status: String,
    pub dashing: Option<bool>,
    pub post_dash: Option<bool>,
    pub dash_jumping: Option<bool>,
    pub dash_running: Option<bool>,
    pub dash_id: Option<u32>,
    pub dodge_locked: Option<bool>,
    pub wall_sliding: Option<bool>,
    pub fast_falling: Option<bool>,
    pub checks: Vec<CheckJson>,
}

fn read_u32(mem: &mut dyn LiveMemory, address: u64) -> Option<u32> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn direct_bool(value: Option<u32>) -> Option<bool> {
    match value {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

fn randomized_bool(value: Option<u32>) -> Option<bool> {
    let encoded = value?;
    let selector = (encoded >> 24) & 0x1F;
    if selector >= 24 {
        return None;
    }
    Some((encoded & (1u32 << selector)) != 0)
}

#[allow(dead_code)]
pub fn capture_entity_action(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
) -> EntityActionSnapshot {
    capture_entity_action_with_layout(
        mem,
        air,
        entity,
        entity_instance_size,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_action_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    layout: &EntityLayout,
) -> EntityActionSnapshot {
    let mut checks = Vec::new();
    let entity_ok = entity != 0
        && entity <= 0x7FFF_FFFF_FFFF
        && entity.is_multiple_of(8)
        && entity_instance_size > layout.dash_id as u32 + 4
        && mem.is_readable_span(entity, entity_instance_size as usize);
    checks.push(Check::new(
        "phase4i_entity_span_readable",
        entity_ok,
        format!("{} size=0x{entity_instance_size:X}", hex64(entity)),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = entity_ok.then(|| mem.read_u64(entity).ok()).flatten();
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        "phase4i_entity_native_scriptobject_vptr_exact",
        native_ok,
        format!(
            "observed={} expected={}",
            observed_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let dashing_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.dashing))
        .flatten();
    let post_dash_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.post_dash))
        .flatten();
    let dash_jumping_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.dash_jumping))
        .flatten();
    let dash_running_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.dash_running))
        .flatten();
    let dashing = direct_bool(dashing_raw);
    let post_dash = direct_bool(post_dash_raw);
    let dash_jumping = direct_bool(dash_jumping_raw);
    let dash_running = direct_bool(dash_running_raw);
    let direct_bools_ok = dashing.is_some()
        && post_dash.is_some()
        && dash_jumping.is_some()
        && dash_running.is_some();
    checks.push(Check::new(
        "phase4i_dash_boolean_slots_exact",
        direct_bools_ok,
        format!(
            "dashing={:?} post_dash={:?} dash_jumping={:?} dash_running={:?}",
            dashing_raw, post_dash_raw, dash_jumping_raw, dash_running_raw
        ),
    ));

    let dodge_locked_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.dodge_locked_encoded))
        .flatten();
    let fast_falling_raw = entity_ok
        .then(|| read_u32(mem, entity + layout.fast_falling_encoded))
        .flatten();
    let dodge_locked = randomized_bool(dodge_locked_raw);
    let fast_falling = randomized_bool(fast_falling_raw);
    let packed_ok = dodge_locked.is_some() && fast_falling.is_some();
    checks.push(Check::new(
        "phase4i_packed_action_booleans_decode",
        packed_ok,
        format!(
            "dodge_locked={} fast_falling={}",
            dodge_locked_raw
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into()),
            fast_falling_raw
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let wall_slide_state = entity_ok
        .then(|| read_u32(mem, entity + layout.wall_slide_state))
        .flatten();
    let dash_id = entity_ok
        .then(|| read_u32(mem, entity + layout.dash_id))
        .flatten();
    checks.push(Check::new(
        "phase4i_wall_slide_and_dash_id_readable",
        wall_slide_state.is_some() && dash_id.is_some(),
        format!("wall_slide_state={wall_slide_state:?} dash_id={dash_id:?}"),
    ));

    let ok = entity_ok
        && native_ok
        && direct_bools_ok
        && packed_ok
        && wall_slide_state.is_some()
        && dash_id.is_some();

    EntityActionSnapshot {
        entity_address: hex64(entity),
        status: if ok {
            "validated_current_build_action_state"
        } else {
            "invalid_or_partial"
        }
        .into(),
        dashing,
        post_dash,
        dash_jumping,
        dash_running,
        dash_id,
        dodge_locked,
        wall_sliding: wall_slide_state.map(|v| v != 0),
        fast_falling,
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0200_0000;
    const ENTITY: u64 = 0x0000_4000_0010_0000;

    fn encoded_bool(selector: u32, value: bool) -> u32 {
        let mut raw = selector << 24;
        if value {
            raw |= 1 << selector;
        }
        raw
    }

    fn fixture() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(0x0000_4000_0000_0000, 0x0200_0000);
        m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u32(ENTITY + ENTITY_DASHING_OFFSET, 1);
        m.write_u32(ENTITY + ENTITY_POST_DASH_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_DASH_RUNNING_OFFSET, 1);
        m.write_u32(ENTITY + ENTITY_DASH_JUMPING_OFFSET, 0);
        m.write_u32(
            ENTITY + ENTITY_DODGE_LOCKED_ENCODED_OFFSET,
            encoded_bool(7, true),
        );
        m.write_u32(
            ENTITY + ENTITY_FAST_FALLING_ENCODED_OFFSET,
            encoded_bool(11, false),
        );
        m.write_u32(ENTITY + ENTITY_WALL_SLIDE_STATE_OFFSET, 2);
        m.write_u32(ENTITY + ENTITY_DASH_ID_OFFSET, 4);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn decodes_telemetry_grounded_action_fields() {
        let (mut m, air) = fixture();
        let s = capture_entity_action(&mut m, &air, ENTITY, 0x638);
        assert_eq!(s.status, "validated_current_build_action_state");
        assert_eq!(s.dashing, Some(true));
        assert_eq!(s.post_dash, Some(false));
        assert_eq!(s.dash_running, Some(true));
        assert_eq!(s.dash_jumping, Some(false));
        assert_eq!(s.dodge_locked, Some(true));
        assert_eq!(s.fast_falling, Some(false));
        assert_eq!(s.wall_sliding, Some(true));
        assert_eq!(s.dash_id, Some(4));
    }

    #[test]
    fn rejects_non_boolean_direct_slot() {
        let (mut m, air) = fixture();
        m.write_u32(ENTITY + ENTITY_DASHING_OFFSET, 2);
        let s = capture_entity_action(&mut m, &air, ENTITY, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.dashing.is_none());
    }

    #[test]
    fn rejects_impossible_packed_boolean_selector() {
        let (mut m, air) = fixture();
        m.write_u32(ENTITY + ENTITY_FAST_FALLING_ENCODED_OFFSET, 31 << 24);
        let s = capture_entity_action(&mut m, &air, ENTITY, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.fast_falling.is_none());
    }
}
