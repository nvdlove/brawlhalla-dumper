//! Phase 4P current-build local input-controller state decoding.
//!
//! Current pinned ABC/source establishes the chain
//! `_-C1c._-l2N : _-c1J` at Entity/Player +0x380.  The `_-c1J` object owns
//! the merged/cooked gameplay command mask and active input-source selector.
//! This module is intentionally read-only and fail-closed: historical CT
//! offsets are not trusted, and the InputController must back-reference both
//! the exact Entity and GameType before any semantic fields are promoted.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::instances::{CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA};
use crate::live::runtime::probe::{Check, ModuleBounds};
use serde::Serialize;

// Current pinned ABC: _-C1c._-l2N : _-c1J.
#[allow(dead_code)]
pub const ENTITY_INPUT_CONTROLLER_OFFSET: u64 = 0x380;

// Current pinned _-c1J layout.
pub const INPUT_CONTROLLER_INSTANCE_SIZE: u32 = 0xA8;
pub const INPUT_MIRROR_HORIZONTAL_OFFSET: u64 = 0x20; // _-o1o : Boolean
pub const INPUT_SOURCE_CHANGED_OFFSET: u64 = 0x24; // _-aV : Boolean latch
pub const INPUT_DIRECTION_CHANGE_TICK_OFFSET: u64 = 0x34; // _-oe : uint
pub const INPUT_LAST_ACTION_TICK_OFFSET: u64 = 0x38; // _-k4v : uint
pub const INPUT_LAST_COMMITTED_MASK_OFFSET: u64 = 0x3C; // _-z3l : uint
pub const INPUT_ACTIVE_DEVICE_OFFSET: u64 = 0x40; // _-z2P : uint (0..3)
pub const INPUT_COOKED_MASK_OFFSET: u64 = 0x54; // _-36L : uint
pub const INPUT_RAW_KEYBOARD_OFFSET: u64 = 0x58; // _-C5u : _-Z3O
pub const INPUT_PLAYER_BACKREF_OFFSET: u64 = 0x60; // _-z23 : _-C1c
pub const INPUT_KEYBOARD_OFFSET: u64 = 0x70; // _-b1G : _-t3B
pub const INPUT_GAMEPAD_OFFSET: u64 = 0x88; // _-X6q : _-q5D
pub const INPUT_REPLAY_DEVICE_OFFSET: u64 = 0x98; // _-8I : _-t3B
pub const INPUT_GAME_BACKREF_OFFSET: u64 = 0xA0; // _-O55 : _-76G

// Current pinned _-t3B standard-keyboard layout.
pub const KEYBOARD_INSTANCE_SIZE: u32 = 0x78;
pub const KEYBOARD_DOWN_MASK_OFFSET: u64 = 0x48; // _-E50 : uint
pub const KEYBOARD_ACTION_MASK_OFFSET: u64 = 0x4C; // _-Q4u : uint
pub const KEYBOARD_INPUT_CONTROLLER_BACKREF_OFFSET: u64 = 0x58; // _-l2N : _-c1J
pub const KEYBOARD_GAME_BACKREF_OFFSET: u64 = 0x70; // _-O55 : _-76G

// Current Commands initializer: gameplay command bits occupy the low 14 bits.
pub const INPUT_GAMEPLAY_MASK: u32 = 0x3FFF;
pub const INPUT_UP: u32 = 0x0001;
pub const INPUT_DOWN: u32 = 0x0002;
pub const INPUT_LEFT: u32 = 0x0004;
pub const INPUT_RIGHT: u32 = 0x0008;
pub const INPUT_DIRECTION_MASK: u32 = INPUT_UP | INPUT_DOWN | INPUT_LEFT | INPUT_RIGHT;

#[derive(Debug, Clone, Serialize)]
pub struct EntityInputSnapshot {
    pub entity_address: String,
    pub input_controller_address: Option<String>,
    pub status: String,
    pub mirror_horizontal_inputs: Option<bool>,
    pub input_source_changed_latch: Option<bool>,
    pub active_device_id: Option<u32>,
    pub active_device_name: Option<String>,
    pub cooked_input_mask: Option<u32>,
    pub cooked_input_mask_hex: Option<String>,
    pub last_committed_input_mask: Option<u32>,
    pub last_committed_input_mask_hex: Option<String>,
    pub direction_bits: Option<u32>,
    pub up: Option<bool>,
    pub down: Option<bool>,
    pub left: Option<bool>,
    pub right: Option<bool>,
    pub direction_change_tick: Option<u32>,
    pub last_action_input_tick: Option<u32>,
    pub player_backref: Option<String>,
    pub game_backref: Option<String>,
    pub raw_keyboard_address: Option<String>,
    pub keyboard_address: Option<String>,
    pub keyboard_status: String,
    pub keyboard_down_mask: Option<u32>,
    pub keyboard_down_mask_hex: Option<String>,
    pub keyboard_action_this_frame_mask: Option<u32>,
    pub keyboard_action_this_frame_mask_hex: Option<String>,
    pub keyboard_input_controller_backref: Option<String>,
    pub keyboard_game_backref: Option<String>,
    pub gamepad_address: Option<String>,
    pub replay_device_address: Option<String>,
    pub checks: Vec<CheckJson>,
}

fn read_u32(mem: &mut dyn LiveMemory, address: u64) -> Option<u32> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn read_u64(mem: &mut dyn LiveMemory, address: u64) -> Option<u64> {
    mem.read_u64(address).ok()
}

fn direct_bool(value: Option<u32>) -> Option<bool> {
    match value {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

fn sane_ptr(value: Option<u64>) -> Option<u64> {
    value.filter(|v| *v != 0 && *v <= 0x7FFF_FFFF_FFFF && v.is_multiple_of(8))
}

fn optional_hex_ptr(value: Option<u64>) -> Option<String> {
    sane_ptr(value).map(hex64)
}

fn active_device_name(id: Option<u32>) -> Option<String> {
    match id? {
        0 => Some("none".into()),
        1 => Some("keyboard".into()),
        2 => Some("gamepad".into()),
        3 => Some("raw_keyboard".into()),
        _ => None,
    }
}

#[allow(dead_code)]
pub fn capture_entity_input(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    expected_game: u64,
) -> EntityInputSnapshot {
    capture_entity_input_with_layout(
        mem,
        air,
        entity,
        entity_instance_size,
        expected_game,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_input_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    expected_game: u64,
    layout: &EntityLayout,
) -> EntityInputSnapshot {
    let mut checks = Vec::new();

    let entity_ok = entity != 0
        && entity <= 0x7FFF_FFFF_FFFF
        && entity.is_multiple_of(8)
        && entity_instance_size >= layout.input_controller as u32 + 8
        && mem.is_readable_span(entity, entity_instance_size as usize);
    checks.push(Check::new(
        "phase4p_entity_span_readable",
        entity_ok,
        format!("{} size=0x{entity_instance_size:X}", hex64(entity)),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_entity_native = entity_ok.then(|| read_u64(mem, entity)).flatten();
    let entity_native_ok = observed_entity_native == expected_native;
    checks.push(Check::new(
        "phase4p_entity_native_scriptobject_vptr_exact",
        entity_native_ok,
        format!(
            "observed={} expected={}",
            observed_entity_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let input_controller = if entity_ok {
        sane_ptr(read_u64(mem, entity + layout.input_controller))
    } else {
        None
    };
    let input_controller_address = input_controller.map(hex64);
    checks.push(Check::new(
        "phase4p_input_controller_pointer_sane",
        input_controller.is_some(),
        input_controller_address
            .clone()
            .unwrap_or_else(|| "null_or_invalid".into()),
    ));

    let ic_span_ok = input_controller
        .is_some_and(|ic| mem.is_readable_span(ic, INPUT_CONTROLLER_INSTANCE_SIZE as usize));
    checks.push(Check::new(
        "phase4p_input_controller_span_readable",
        ic_span_ok,
        input_controller
            .map(|ic| format!("{} size=0x{INPUT_CONTROLLER_INSTANCE_SIZE:X}", hex64(ic)))
            .unwrap_or_else(|| "no_controller".into()),
    ));

    let observed_ic_native = input_controller
        .filter(|_| ic_span_ok)
        .and_then(|ic| read_u64(mem, ic));
    let ic_native_ok = observed_ic_native == expected_native;
    checks.push(Check::new(
        "phase4p_input_controller_native_scriptobject_vptr_exact",
        ic_native_ok,
        format!(
            "observed={} expected={}",
            observed_ic_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let player_backref_raw =
        input_controller.and_then(|ic| read_u64(mem, ic + INPUT_PLAYER_BACKREF_OFFSET));
    let player_backref_ok = player_backref_raw == Some(entity);
    checks.push(Check::new(
        "phase4p_input_controller_player_backref_exact",
        player_backref_ok,
        format!(
            "observed={} expected={}",
            player_backref_raw
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(entity)
        ),
    ));

    let game_backref_raw =
        input_controller.and_then(|ic| read_u64(mem, ic + INPUT_GAME_BACKREF_OFFSET));
    let game_backref_ok = game_backref_raw == Some(expected_game);
    checks.push(Check::new(
        "phase4p_input_controller_game_backref_exact",
        game_backref_ok,
        format!(
            "observed={} expected={}",
            game_backref_raw
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(expected_game)
        ),
    ));

    let mirror_raw =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_MIRROR_HORIZONTAL_OFFSET));
    let source_changed_raw =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_SOURCE_CHANGED_OFFSET));
    let mirror_horizontal_inputs = direct_bool(mirror_raw);
    let input_source_changed_latch = direct_bool(source_changed_raw);
    let booleans_ok = mirror_horizontal_inputs.is_some() && input_source_changed_latch.is_some();
    checks.push(Check::new(
        "phase4p_input_controller_boolean_slots_exact",
        booleans_ok,
        format!("mirror={mirror_raw:?} source_changed={source_changed_raw:?}"),
    ));

    // A valid active-device id is 0..=3. When the build-pinned InputController
    // offsets do not match the running build, this slot reads an out-of-range
    // value; report the device as unknown (None) rather than emitting a
    // schema-invalid integer, so the input dimension degrades to a clean
    // "invalid_or_partial" instead of corrupting the whole snapshot.
    let active_device_id = input_controller
        .and_then(|ic| read_u32(mem, ic + INPUT_ACTIVE_DEVICE_OFFSET))
        .filter(|v| *v <= 3);
    let active_device_name = active_device_name(active_device_id);
    let active_device_ok = active_device_name.is_some();
    checks.push(Check::new(
        "phase4p_active_input_device_bounded",
        active_device_ok,
        format!("active_device={active_device_id:?}"),
    ));

    let cooked_input_mask =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_COOKED_MASK_OFFSET));
    let last_committed_input_mask =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_LAST_COMMITTED_MASK_OFFSET));
    let masks_ok = cooked_input_mask.is_some_and(|v| v & !INPUT_GAMEPLAY_MASK == 0)
        && last_committed_input_mask.is_some_and(|v| v & !INPUT_GAMEPLAY_MASK == 0);
    checks.push(Check::new(
        "phase4p_gameplay_input_masks_bounded_14bit",
        masks_ok,
        format!(
            "cooked={} committed={}",
            cooked_input_mask
                .map(|v| format!("0x{v:04X}"))
                .unwrap_or_else(|| "?".into()),
            last_committed_input_mask
                .map(|v| format!("0x{v:04X}"))
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let direction_change_tick =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_DIRECTION_CHANGE_TICK_OFFSET));
    let last_action_input_tick =
        input_controller.and_then(|ic| read_u32(mem, ic + INPUT_LAST_ACTION_TICK_OFFSET));
    let ticks_ok = direction_change_tick.is_some() && last_action_input_tick.is_some();
    checks.push(Check::new(
        "phase4p_input_timestamps_readable",
        ticks_ok,
        format!(
            "direction_change={direction_change_tick:?} last_action={last_action_input_tick:?}"
        ),
    ));

    let raw_keyboard_raw =
        input_controller.and_then(|ic| read_u64(mem, ic + INPUT_RAW_KEYBOARD_OFFSET));
    let keyboard_raw = input_controller.and_then(|ic| read_u64(mem, ic + INPUT_KEYBOARD_OFFSET));
    let keyboard = sane_ptr(keyboard_raw);
    let keyboard_present = keyboard_raw.is_some_and(|value| value != 0);
    let gamepad_raw = input_controller.and_then(|ic| read_u64(mem, ic + INPUT_GAMEPAD_OFFSET));
    let replay_device_raw =
        input_controller.and_then(|ic| read_u64(mem, ic + INPUT_REPLAY_DEVICE_OFFSET));

    let keyboard_span_ok = keyboard
        .is_some_and(|address| mem.is_readable_span(address, KEYBOARD_INSTANCE_SIZE as usize));
    checks.push(Check::new(
        "phase4p_keyboard_span_readable_or_absent",
        !keyboard_present || keyboard_span_ok,
        keyboard
            .map(|address| format!("{} size=0x{KEYBOARD_INSTANCE_SIZE:X}", hex64(address)))
            .unwrap_or_else(|| {
                if keyboard_present {
                    "invalid_pointer".into()
                } else {
                    "absent".into()
                }
            }),
    ));

    let observed_keyboard_native = keyboard
        .filter(|_| keyboard_span_ok)
        .and_then(|address| read_u64(mem, address));
    let keyboard_native_ok = !keyboard_present || observed_keyboard_native == expected_native;
    checks.push(Check::new(
        "phase4p_keyboard_native_scriptobject_vptr_exact_or_absent",
        keyboard_native_ok,
        format!(
            "observed={} expected={}",
            observed_keyboard_native
                .map(hex64)
                .unwrap_or_else(|| if keyboard_present {
                    "unreadable".into()
                } else {
                    "absent".into()
                }),
            expected_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let keyboard_input_controller_backref_raw = keyboard
        .filter(|_| keyboard_span_ok)
        .and_then(|address| read_u64(mem, address + KEYBOARD_INPUT_CONTROLLER_BACKREF_OFFSET));
    let keyboard_input_controller_backref_ok =
        !keyboard_present || keyboard_input_controller_backref_raw == input_controller;
    checks.push(Check::new(
        "phase4p_keyboard_input_controller_backref_exact_or_absent",
        keyboard_input_controller_backref_ok,
        format!(
            "observed={} expected={}",
            keyboard_input_controller_backref_raw
                .map(hex64)
                .unwrap_or_else(|| if keyboard_present {
                    "unreadable".into()
                } else {
                    "absent".into()
                }),
            input_controller
                .map(hex64)
                .unwrap_or_else(|| "no_controller".into())
        ),
    ));

    let keyboard_game_backref_raw = keyboard
        .filter(|_| keyboard_span_ok)
        .and_then(|address| read_u64(mem, address + KEYBOARD_GAME_BACKREF_OFFSET));
    let keyboard_game_backref_ok =
        !keyboard_present || keyboard_game_backref_raw == Some(expected_game);
    checks.push(Check::new(
        "phase4p_keyboard_game_backref_exact_or_absent",
        keyboard_game_backref_ok,
        format!(
            "observed={} expected={}",
            keyboard_game_backref_raw
                .map(hex64)
                .unwrap_or_else(|| if keyboard_present {
                    "unreadable".into()
                } else {
                    "absent".into()
                }),
            hex64(expected_game)
        ),
    ));

    let keyboard_down_mask = keyboard
        .filter(|_| keyboard_span_ok)
        .and_then(|address| read_u32(mem, address + KEYBOARD_DOWN_MASK_OFFSET));
    let keyboard_action_this_frame_mask = keyboard
        .filter(|_| keyboard_span_ok)
        .and_then(|address| read_u32(mem, address + KEYBOARD_ACTION_MASK_OFFSET));
    let keyboard_masks_ok = !keyboard_present
        || (keyboard_down_mask.is_some() && keyboard_action_this_frame_mask.is_some());
    checks.push(Check::new(
        "phase4p_keyboard_masks_readable_or_absent",
        keyboard_masks_ok,
        format!(
            "down={} action={}",
            keyboard_down_mask
                .map(|value| format!("0x{value:08X}"))
                .unwrap_or_else(|| if keyboard_present {
                    "?".into()
                } else {
                    "absent".into()
                }),
            keyboard_action_this_frame_mask
                .map(|value| format!("0x{value:08X}"))
                .unwrap_or_else(|| if keyboard_present {
                    "?".into()
                } else {
                    "absent".into()
                })
        ),
    ));

    let keyboard_validated = keyboard_present
        && keyboard_span_ok
        && keyboard_native_ok
        && keyboard_input_controller_backref_ok
        && keyboard_game_backref_ok
        && keyboard_masks_ok;
    let keyboard_status = if !keyboard_present {
        "unavailable"
    } else if keyboard_validated {
        "validated_current_build_standard_keyboard"
    } else {
        "invalid_or_partial"
    };
    let active_keyboard_authenticated = active_device_id != Some(1) || keyboard_validated;
    checks.push(Check::new(
        "phase4p_active_keyboard_source_authenticated",
        active_keyboard_authenticated,
        format!("active_device={active_device_id:?} keyboard_status={keyboard_status}"),
    ));

    let direction_bits = cooked_input_mask.map(|v| v & INPUT_DIRECTION_MASK);
    let up = cooked_input_mask.map(|v| v & INPUT_UP != 0);
    let down = cooked_input_mask.map(|v| v & INPUT_DOWN != 0);
    let left = cooked_input_mask.map(|v| v & INPUT_LEFT != 0);
    let right = cooked_input_mask.map(|v| v & INPUT_RIGHT != 0);

    let ok = entity_ok
        && entity_native_ok
        && input_controller.is_some()
        && ic_span_ok
        && ic_native_ok
        && player_backref_ok
        && game_backref_ok
        && booleans_ok
        && active_device_ok
        && masks_ok
        && ticks_ok
        && active_keyboard_authenticated;

    EntityInputSnapshot {
        entity_address: hex64(entity),
        input_controller_address,
        status: if ok {
            "validated_current_build_input_state"
        } else {
            "invalid_or_partial"
        }
        .into(),
        mirror_horizontal_inputs,
        input_source_changed_latch,
        active_device_id,
        active_device_name,
        cooked_input_mask,
        cooked_input_mask_hex: cooked_input_mask.map(|v| format!("0x{v:04X}")),
        last_committed_input_mask,
        last_committed_input_mask_hex: last_committed_input_mask.map(|v| format!("0x{v:04X}")),
        direction_bits,
        up,
        down,
        left,
        right,
        direction_change_tick,
        last_action_input_tick,
        player_backref: player_backref_raw.map(hex64),
        game_backref: game_backref_raw.map(hex64),
        raw_keyboard_address: optional_hex_ptr(raw_keyboard_raw),
        keyboard_address: keyboard.map(hex64),
        keyboard_status: keyboard_status.into(),
        keyboard_down_mask,
        keyboard_down_mask_hex: keyboard_down_mask.map(|value| format!("0x{value:08X}")),
        keyboard_action_this_frame_mask,
        keyboard_action_this_frame_mask_hex: keyboard_action_this_frame_mask
            .map(|value| format!("0x{value:08X}")),
        keyboard_input_controller_backref: keyboard_input_controller_backref_raw.map(hex64),
        keyboard_game_backref: keyboard_game_backref_raw.map(hex64),
        gamepad_address: optional_hex_ptr(gamepad_raw),
        replay_device_address: optional_hex_ptr(replay_device_raw),
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0200_0000;
    const HEAP: u64 = 0x0000_4000_0000_0000;
    const ENTITY: u64 = HEAP + 0x0010_0000;
    const INPUT: u64 = HEAP + 0x0020_0000;
    const GAME: u64 = HEAP + 0x0030_0000;
    const KEYBOARD: u64 = HEAP + 0x0040_0000;

    fn fixture() -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(8 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x0080_0000);
        let native = AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA;
        m.write_u64(ENTITY, native);
        m.write_u64(INPUT, native);
        m.write_u64(KEYBOARD, native);
        m.write_u64(ENTITY + ENTITY_INPUT_CONTROLLER_OFFSET, INPUT);
        m.write_u32(INPUT + INPUT_MIRROR_HORIZONTAL_OFFSET, 0);
        m.write_u32(INPUT + INPUT_SOURCE_CHANGED_OFFSET, 1);
        m.write_u32(INPUT + INPUT_DIRECTION_CHANGE_TICK_OFFSET, 1234);
        m.write_u32(INPUT + INPUT_LAST_ACTION_TICK_OFFSET, 1250);
        m.write_u32(INPUT + INPUT_LAST_COMMITTED_MASK_OFFSET, INPUT_LEFT | 0x40);
        m.write_u32(INPUT + INPUT_ACTIVE_DEVICE_OFFSET, 2);
        m.write_u32(
            INPUT + INPUT_COOKED_MASK_OFFSET,
            INPUT_LEFT | INPUT_UP | 0x40,
        );
        m.write_u64(INPUT + INPUT_PLAYER_BACKREF_OFFSET, ENTITY);
        m.write_u64(INPUT + INPUT_GAME_BACKREF_OFFSET, GAME);
        m.write_u64(INPUT + INPUT_KEYBOARD_OFFSET, KEYBOARD);
        m.write_u64(INPUT + INPUT_GAMEPAD_OFFSET, HEAP + 0x0050_0000);
        m.write_u32(KEYBOARD + KEYBOARD_DOWN_MASK_OFFSET, INPUT_RIGHT | 0x40);
        m.write_u32(KEYBOARD + KEYBOARD_ACTION_MASK_OFFSET, 0x40);
        m.write_u64(KEYBOARD + KEYBOARD_INPUT_CONTROLLER_BACKREF_OFFSET, INPUT);
        m.write_u64(KEYBOARD + KEYBOARD_GAME_BACKREF_OFFSET, GAME);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn phase4p_decodes_current_input_controller_state() {
        let (mut m, air) = fixture();
        let s = capture_entity_input(&mut m, &air, ENTITY, 0x638, GAME);
        assert_eq!(s.status, "validated_current_build_input_state");
        assert_eq!(
            s.input_controller_address.as_deref(),
            Some(hex64(INPUT).as_str())
        );
        assert_eq!(s.mirror_horizontal_inputs, Some(false));
        assert_eq!(s.input_source_changed_latch, Some(true));
        assert_eq!(s.active_device_id, Some(2));
        assert_eq!(s.active_device_name.as_deref(), Some("gamepad"));
        assert_eq!(s.cooked_input_mask, Some(INPUT_LEFT | INPUT_UP | 0x40));
        assert_eq!(s.direction_bits, Some(INPUT_LEFT | INPUT_UP));
        assert_eq!(s.up, Some(true));
        assert_eq!(s.down, Some(false));
        assert_eq!(s.left, Some(true));
        assert_eq!(s.right, Some(false));
        assert_eq!(s.direction_change_tick, Some(1234));
        assert_eq!(s.last_action_input_tick, Some(1250));
        assert_eq!(s.player_backref.as_deref(), Some(hex64(ENTITY).as_str()));
        assert_eq!(s.game_backref.as_deref(), Some(hex64(GAME).as_str()));
        assert_eq!(
            s.keyboard_address.as_deref(),
            Some(hex64(KEYBOARD).as_str())
        );
        assert_eq!(
            s.keyboard_status,
            "validated_current_build_standard_keyboard"
        );
        assert_eq!(s.keyboard_down_mask, Some(INPUT_RIGHT | 0x40));
        assert_eq!(s.keyboard_action_this_frame_mask, Some(0x40));
        assert_eq!(
            s.keyboard_input_controller_backref.as_deref(),
            Some(hex64(INPUT).as_str())
        );
        assert_eq!(
            s.keyboard_game_backref.as_deref(),
            Some(hex64(GAME).as_str())
        );
    }

    #[test]
    fn phase4p_rejects_stale_historical_entity_offset() {
        let (mut m, air) = fixture();
        m.write_u64(ENTITY + ENTITY_INPUT_CONTROLLER_OFFSET, 0);
        m.write_u64(ENTITY + 0x388, INPUT); // historical friend-CT location
        let s = capture_entity_input(&mut m, &air, ENTITY, 0x638, GAME);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.input_controller_address.is_none());
    }

    #[test]
    fn phase4p_rejects_wrong_player_backref() {
        let (mut m, air) = fixture();
        m.write_u64(INPUT + INPUT_PLAYER_BACKREF_OFFSET, ENTITY + 8);
        let s = capture_entity_input(&mut m, &air, ENTITY, 0x638, GAME);
        assert_eq!(s.status, "invalid_or_partial");
    }

    #[test]
    fn phase4p_rejects_out_of_range_device_or_mask() {
        let (mut m, air) = fixture();
        m.write_u32(INPUT + INPUT_ACTIVE_DEVICE_OFFSET, 4);
        m.write_u32(INPUT + INPUT_COOKED_MASK_OFFSET, 0x4000);
        let s = capture_entity_input(&mut m, &air, ENTITY, 0x638, GAME);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.active_device_name.is_none());
    }

    #[test]
    fn phase4p_active_keyboard_requires_exact_keyboard_backrefs() {
        let (mut m, air) = fixture();
        m.write_u32(INPUT + INPUT_ACTIVE_DEVICE_OFFSET, 1);
        m.write_u64(
            KEYBOARD + KEYBOARD_INPUT_CONTROLLER_BACKREF_OFFSET,
            INPUT + 8,
        );
        let s = capture_entity_input(&mut m, &air, ENTITY, 0x638, GAME);
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.active_device_name.as_deref(), Some("keyboard"));
        assert_eq!(s.keyboard_status, "invalid_or_partial");
    }
}
