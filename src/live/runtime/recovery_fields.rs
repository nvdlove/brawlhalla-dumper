//! Phase 4J exact current-build recovery / move-lock semantics.
//!
//! The current gameplay ABC exports `Entity._-Y1S(now)` as `IsMoveLocked`.
//! This module reproduces that return value read-only from the exact current
//! fields and the validated combat chain. No target method is invoked.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
#[cfg(test)]
use crate::live::runtime::action_fields::{
    ENTITY_DASHING_OFFSET, ENTITY_DASH_ID_OFFSET, ENTITY_POST_DASH_OFFSET,
};
use crate::live::runtime::combat_fields::{
    validate_typed_scriptobject, CombatTypePins, ACTIVE_POWER_FLAGS_OFFSET,
    HANDLER_ACTIVE_POWER_OFFSET, POWER_TYPE_OFFSET,
};
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::instances::{CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA};
use crate::live::runtime::probe::{Check, ModuleBounds};
#[cfg(test)]
use crate::live::runtime::state_fields::{
    ENTITY_AIRBORNE_ENCODED_OFFSET, ENTITY_DODGE_ACTIVE_ENCODED_OFFSET,
};
#[cfg(test)]
use crate::live::runtime::status_fields::{ENTITY_STATE_ID_OFFSET, ENTITY_STUNNED_ENCODED_OFFSET};
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_MOVE_LOCK_U1Z_ENCODED_OFFSET: u64 = 0x48; // _-66d / _-U1z()
#[allow(dead_code)]
pub const ENTITY_MOVE_LOCK_S61_OFFSET: u64 = 0x9C; // _-S61:Boolean
#[allow(dead_code)]
pub const ENTITY_MOVE_LOCK_R3S_OFFSET: u64 = 0xB4; // _-r3S:Boolean
#[allow(dead_code)]
pub const ENTITY_POST_DASH_START_MS_OFFSET: u64 = 0x1B8; // _-U2N
pub const HANDLER_MOVE_LOCK_STATE_OFFSET: u64 = 0xA8; // _-D4f
pub const POWER_TYPE_KIND_OFFSET: u64 = 0x20; // _-A3W
pub const POWER_TYPE_SLIDE_CHARGE_FLAG_OFFSET: u64 = 0x6C; // _-I6e:Boolean
pub const POWER_TYPE_HARD_BLOCK_FLAG_OFFSET: u64 = 0xDC; // _-I1k:Boolean
pub const ACTIVE_POWER_ENTITY_OFFSET: u64 = 0xF8; // _-q3a : Entity; constructor param3
                                                  // Every supported build assigns only 0..=9 (8771a971 `_-13d`: literals 0,2,3,6,7,8,9).
                                                  // Larger values mean the state_id slot is mis-pinned, so they stay rejected.
pub const CURRENT_ENTITY_STATE_ID_MAX: u32 = 9;

#[derive(Debug, Clone, Serialize)]
pub struct EntityRecoverySnapshot {
    pub entity_address: String,
    pub move_locked: Option<bool>,
    pub move_lock_reasons: Vec<String>,
    pub slide_charge_exception: Option<bool>,
    pub status: String,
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

/// Reproduce current `Entity._-Y1S(now)` / telemetry `IsMoveLocked`.
#[allow(dead_code)]
pub fn capture_entity_recovery(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    simulation_time_ms: Option<u32>,
    pins: &CombatTypePins,
) -> EntityRecoverySnapshot {
    capture_entity_recovery_with_layout(
        mem,
        air,
        entity,
        entity_instance_size,
        simulation_time_ms,
        pins,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_recovery_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    simulation_time_ms: Option<u32>,
    pins: &CombatTypePins,
    layout: &EntityLayout,
) -> EntityRecoverySnapshot {
    let mut checks = Vec::new();
    let entity_ok = entity != 0
        && entity <= 0x7FFF_FFFF_FFFF
        && entity.is_multiple_of(8)
        && entity_instance_size > layout.dash_id as u32 + 4
        && mem.is_readable_span(entity, entity_instance_size as usize);
    checks.push(Check::new(
        "phase4j_recovery_entity_span_readable",
        entity_ok,
        format!("{} size=0x{entity_instance_size:X}", hex64(entity)),
    ));
    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = entity_ok.then(|| mem.read_u64(entity).ok()).flatten();
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        "phase4j_recovery_entity_native_vptr_exact",
        native_ok,
        format!("observed={observed_native:?} expected={expected_native:?}"),
    ));

    let now = simulation_time_ms;
    let state_id = entity_ok
        .then(|| read_u32(mem, entity + layout.state_id))
        .flatten();
    let state_ok = state_id.is_some_and(|v| v <= CURRENT_ENTITY_STATE_ID_MAX);

    let u1z = randomized_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.move_lock_u1z_encoded))
            .flatten(),
    );
    let dodge_active = randomized_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.dodge_active_encoded))
            .flatten(),
    );
    let stunned = randomized_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.stunned_encoded))
            .flatten(),
    );
    let airborne = randomized_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.airborne_encoded))
            .flatten(),
    );
    let r3s = direct_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.move_lock_r3s))
            .flatten(),
    );
    let s61 = direct_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.move_lock_s61))
            .flatten(),
    );
    let dashing = direct_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.dashing))
            .flatten(),
    );
    let post_dash = direct_bool(
        entity_ok
            .then(|| read_u32(mem, entity + layout.post_dash))
            .flatten(),
    );
    let dash_id = entity_ok
        .then(|| read_u32(mem, entity + layout.dash_id))
        .flatten();
    let post_dash_start = entity_ok
        .then(|| read_u32(mem, entity + layout.post_dash_start_ms))
        .flatten();
    let entity_fields_ok = state_ok
        && now.is_some()
        && u1z.is_some()
        && dodge_active.is_some()
        && stunned.is_some()
        && airborne.is_some()
        && r3s.is_some()
        && s61.is_some()
        && dashing.is_some()
        && post_dash.is_some()
        && dash_id.is_some()
        && post_dash_start.is_some();
    checks.push(Check::new(
        "phase4j_move_lock_entity_inputs_exact",
        entity_fields_ok,
        format!(
            "state={state_id:?} now={now:?} U1z={u1z:?} dodge={dodge_active:?} stunned={stunned:?} airborne={airborne:?} r3S={r3s:?} S61={s61:?} dashing={dashing:?} post_dash={post_dash:?} dash_id={dash_id:?} post_dash_start={post_dash_start:?}"
        ),
    ));

    let handler = entity_ok
        .then(|| mem.read_u64(entity + layout.power_handler).ok())
        .flatten();
    let mut handler_ok = false;
    let mut handler_d4f = None;
    let mut slide_charge_exception = None;
    if let Some(handler) = handler.filter(|v| *v != 0) {
        let (typed, ok) =
            validate_typed_scriptobject(mem, air, handler, &pins.handler, "move_lock_handler");
        checks.extend(typed);
        handler_ok = ok;
        if ok {
            handler_d4f = read_u32(mem, handler + HANDLER_MOVE_LOCK_STATE_OFFSET);
            let active_power = mem.read_u64(handler + HANDLER_ACTIVE_POWER_OFFSET).ok();
            slide_charge_exception = match active_power {
                Some(0) => Some(false),
                Some(power) if power != 0 => {
                    let (typed_power, power_ok) = validate_typed_scriptobject(
                        mem,
                        air,
                        power,
                        &pins.power,
                        "move_lock_active_power",
                    );
                    checks.extend(typed_power);
                    if !power_ok
                        || mem.read_u64(power + ACTIVE_POWER_ENTITY_OFFSET).ok() != Some(entity)
                    {
                        None
                    } else {
                        let flags = read_u32(mem, power + ACTIVE_POWER_FLAGS_OFFSET);
                        let power_type = mem.read_u64(power + POWER_TYPE_OFFSET).ok();
                        match (flags, power_type) {
                            (Some(flags), Some(power_type)) if power_type != 0 => {
                                let (typed_type, type_ok) = validate_typed_scriptobject(
                                    mem,
                                    air,
                                    power_type,
                                    &pins.power_type,
                                    "move_lock_power_type",
                                );
                                checks.extend(typed_type);
                                if !type_ok {
                                    None
                                } else {
                                    let hard_block = direct_bool(read_u32(
                                        mem,
                                        power_type + POWER_TYPE_HARD_BLOCK_FLAG_OFFSET,
                                    ));
                                    let slide_flag = direct_bool(read_u32(
                                        mem,
                                        power_type + POWER_TYPE_SLIDE_CHARGE_FLAG_OFFSET,
                                    ));
                                    let kind = read_u32(mem, power_type + POWER_TYPE_KIND_OFFSET);
                                    match (airborne, hard_block, slide_flag, kind) {
                                        (Some(false), _, _, _) => Some(false),
                                        (_, _, _, _) if flags & 2 != 0 => Some(false),
                                        (Some(true), Some(true), _, _) => Some(false),
                                        (Some(true), Some(false), Some(slide), Some(kind)) => {
                                            Some(slide && kind == 8)
                                        }
                                        _ => None,
                                    }
                                }
                            }
                            _ => None,
                        }
                    }
                }
                _ => None,
            };
        }
    }
    let handler_inputs_ok = handler_ok && handler_d4f.is_some() && slide_charge_exception.is_some();
    checks.push(Check::new(
        "phase4j_move_lock_combat_exception_exact",
        handler_inputs_ok,
        format!("handler={handler:?} D4f={handler_d4f:?} slide_charge_exception={slide_charge_exception:?}"),
    ));

    let mut reasons = Vec::new();
    let move_locked = if entity_fields_ok && handler_inputs_ok {
        let state = state_id.unwrap();
        let now = now.unwrap();
        let u1z = u1z.unwrap();
        let dodge = dodge_active.unwrap();
        let stunned = stunned.unwrap();
        let r3s = r3s.unwrap();
        let s61 = s61.unwrap();
        let dashing = dashing.unwrap();
        let post_dash = post_dash.unwrap();
        let dash_id = dash_id.unwrap();
        let post_dash_start = post_dash_start.unwrap();
        let special = slide_charge_exception.unwrap();
        let d4f = handler_d4f.unwrap();

        if state != 0 && state != 5 {
            reasons.push(format!("entity_state_{state}"));
            Some(true)
        } else {
            if u1z && !special {
                reasons.push("U1z_without_slide_charge_exception".into());
            }
            if dodge {
                reasons.push("dodge_active".into());
            }
            if stunned {
                reasons.push("stunned".into());
            }
            if d4f != 0 {
                reasons.push(format!("handler_D4f_{d4f}"));
            }
            if r3s {
                reasons.push("r3S".into());
            }
            if s61 {
                reasons.push("S61".into());
            }
            if dashing {
                reasons.push("dashing".into());
            }
            let post_dash_lock =
                post_dash && matches!(dash_id, 3 | 7) && post_dash_start.wrapping_add(112) > now;
            if post_dash_lock {
                reasons.push("post_dash_112ms_window".into());
            }
            Some(!reasons.is_empty())
        }
    } else {
        None
    };

    let ok = native_ok && move_locked.is_some();
    checks.push(Check::new(
        "phase4j_is_move_locked_matches_Y1S",
        ok,
        format!("move_locked={move_locked:?} reasons={reasons:?}"),
    ));

    EntityRecoverySnapshot {
        entity_address: hex64(entity),
        move_locked,
        move_lock_reasons: reasons,
        slide_charge_exception,
        status: if ok {
            "validated_current_build_recovery_state"
        } else {
            "invalid_or_partial"
        }
        .into(),
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::combat_fields::CombatTypePin;
    use crate::live::runtime::instances::{
        AVM_VTABLE_TRAITS_OFFSET, SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
    };

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0200_0000;
    const HEAP: u64 = 0x0000_4000_0000_0000;
    const ENTITY: u64 = HEAP + 0x1000;
    const HANDLER: u64 = HEAP + 0x3000;

    fn enc(selector: u32, value: bool) -> u32 {
        (selector << 24) | if value { 1 << selector } else { 0 }
    }

    fn pin(name: &str, traits: u64, size: u32) -> CombatTypePin {
        CombatTypePin {
            qname: name.into(),
            traits_address: traits,
            instance_size: size,
        }
    }

    fn world() -> (FakeLiveMemory, ModuleBounds, CombatTypePins) {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let pins = CombatTypePins {
            handler: pin("_-F5q", HEAP + 0x10000, 0x150),
            power: pin("_-P17", HEAP + 0x11000, 0x178),
            power_type: pin("PowerType", HEAP + 0x12000, 0x5B8),
            held_item: pin("_-s2m", HEAP + 0x13000, 0x68),
            item_type: pin("ItemType", HEAP + 0x14000, 0x280),
        };
        m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u32(ENTITY + ENTITY_STATE_ID_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_MOVE_LOCK_U1Z_ENCODED_OFFSET, enc(4, false));
        m.write_u32(ENTITY + ENTITY_DODGE_ACTIVE_ENCODED_OFFSET, enc(5, false));
        m.write_u32(ENTITY + ENTITY_STUNNED_ENCODED_OFFSET, enc(6, false));
        m.write_u32(ENTITY + ENTITY_AIRBORNE_ENCODED_OFFSET, enc(7, false));
        m.write_u32(ENTITY + ENTITY_MOVE_LOCK_R3S_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_MOVE_LOCK_S61_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_DASHING_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_POST_DASH_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_DASH_ID_OFFSET, 0);
        m.write_u32(ENTITY + ENTITY_POST_DASH_START_MS_OFFSET, 0);
        m.write_u64(
            ENTITY + crate::live::runtime::combat_fields::ENTITY_POWER_HANDLER_OFFSET,
            HANDLER,
        );
        let hv = HEAP + 0x4000;
        m.write_u64(HANDLER, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(HANDLER + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, hv);
        m.write_u64(hv + AVM_VTABLE_TRAITS_OFFSET, pins.handler.traits_address);
        m.write_u32(HANDLER + HANDLER_MOVE_LOCK_STATE_OFFSET, 0);
        m.write_u64(HANDLER + HANDLER_ACTIVE_POWER_OFFSET, 0);
        (m, air, pins)
    }

    #[test]
    fn idle_entity_is_not_move_locked() {
        let (mut m, air, pins) = world();
        let s = capture_entity_recovery(&mut m, &air, ENTITY, 0x638, Some(1000), &pins);
        assert_eq!(s.status, "validated_current_build_recovery_state");
        assert_eq!(s.move_locked, Some(false));
        assert!(s.move_lock_reasons.is_empty());
    }

    #[test]
    fn dashing_locks_move() {
        let (mut m, air, pins) = world();
        m.write_u32(ENTITY + ENTITY_DASHING_OFFSET, 1);
        let s = capture_entity_recovery(&mut m, &air, ENTITY, 0x638, Some(1000), &pins);
        assert_eq!(s.move_locked, Some(true));
        assert!(s.move_lock_reasons.iter().any(|r| r == "dashing"));
    }

    #[test]
    fn post_dash_three_has_112ms_lock_window() {
        let (mut m, air, pins) = world();
        m.write_u32(ENTITY + ENTITY_POST_DASH_OFFSET, 1);
        m.write_u32(ENTITY + ENTITY_DASH_ID_OFFSET, 3);
        m.write_u32(ENTITY + ENTITY_POST_DASH_START_MS_OFFSET, 950);
        let s = capture_entity_recovery(&mut m, &air, ENTITY, 0x638, Some(1000), &pins);
        assert_eq!(s.move_locked, Some(true));
        assert!(s
            .move_lock_reasons
            .iter()
            .any(|r| r == "post_dash_112ms_window"));
    }
}
