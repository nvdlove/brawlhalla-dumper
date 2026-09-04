//! Phase 4E current-build movement / traversal state decoding.
//!
//! All fields here were re-established from the current runtime-extracted gameplay ABC.
//! The module deliberately re-authenticates the Entity's _-N3m Number-vector backing
//! before publishing velocity values, so a stale Phase 3E snapshot cannot make a later
//! movement sample appear valid.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::gameplay_fields::{
    CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA, EXPECTED_POSITION_REGISTER_COUNT,
    NUMBER_VECTOR_BACKING_COOKIE_OFFSET, NUMBER_VECTOR_BACKING_OFFSET,
    NUMBER_VECTOR_BACKING_VALUES_OFFSET, NUMBER_VECTOR_LENGTH_OFFSET,
    POSITION_STORE_NUMBER_VECTOR_OFFSET,
};
use crate::live::runtime::instances::{CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA};
use crate::live::runtime::object_vector::CURRENT_VECTOR_SMASH_SECRET_RVA;
use crate::live::runtime::probe::{Check, ModuleBounds};
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_FACING_LEFT_ENCODED_OFFSET: u64 = 0x30; // _-f5j, V3F()/j13()
#[allow(dead_code)]
pub const ENTITY_VELOCITY_X_REGISTER_OFFSET: u64 = 0x58; // _-A5D
#[allow(dead_code)]
pub const ENTITY_VELOCITY_Y_REGISTER_OFFSET: u64 = 0x6C; // _-K1l
#[allow(dead_code)]
pub const ENTITY_AIR_JUMP_XOR_KEY_OFFSET: u64 = 0x8C; // _-c1
#[allow(dead_code)]
pub const ENTITY_DODGE_ACTIVE_ENCODED_OFFSET: u64 = 0x184; // _-J2N, 327()/a48()
#[allow(dead_code)]
pub const ENTITY_AIRBORNE_ENCODED_OFFSET: u64 = 0x248; // _-M1, kN()/X1n()
#[allow(dead_code)]
pub const ENTITY_DODGE_TYPE_ID_OFFSET: u64 = 0x270; // _-d4O
#[allow(dead_code)]
pub const ENTITY_DODGE_DIRECTION_MASK_OFFSET: u64 = 0x27C; // _-n2v
#[allow(dead_code)]
pub const ENTITY_AIR_JUMPS_ENCODED_OFFSET: u64 = 0x2A8; // _-p5P, y5x()/o1R()
#[allow(dead_code)]
pub const ENTITY_POSITION_STORE_OFFSET: u64 = 0x3E0; // _-N3m
pub const CURRENT_MAX_AIR_JUMPS: u32 = 2; // current Entity._-05S() returns 2

#[derive(Debug, Clone, Serialize)]
pub struct EntityStateSnapshot {
    pub entity_address: String,
    pub status: String,
    pub facing_left: Option<bool>,
    pub facing: Option<String>,
    pub velocity_x_register: Option<u32>,
    pub velocity_y_register: Option<u32>,
    pub velocity_x: Option<f64>,
    pub velocity_y: Option<f64>,
    pub airborne: Option<bool>,
    pub grounded: Option<bool>,
    pub air_jumps_used: Option<u32>,
    pub air_jumps_max: u32,
    pub dodge_active: Option<bool>,
    pub dodge_direction_mask: Option<u32>,
    pub dodge_direction: Option<String>,
    pub dodge_type_id: Option<u32>,
    pub checks: Vec<CheckJson>,
}

fn canonical_aligned(address: u64) -> bool {
    address != 0 && address <= 0x7FFF_FFFF_FFFF && address.is_multiple_of(8)
}

fn read_u32(mem: &mut dyn LiveMemory, address: u64) -> Option<u32> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn read_f64(mem: &mut dyn LiveMemory, address: u64) -> Option<f64> {
    let mut bytes = [0u8; 8];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(f64::from_le_bytes(bytes))
}

/// Current Entity._-H3w stores booleans by choosing a random bit index in 0..24,
/// putting that index into bits 24..28, and setting/clearing that selected bit.
fn decode_current_randomized_bool(encoded: u32) -> Option<bool> {
    let selector = (encoded >> 24) & 0x1F;
    if selector >= 24 {
        return None;
    }
    Some((encoded & (1u32 << selector)) != 0)
}

fn decode_dodge_direction(mask: u32) -> Option<&'static str> {
    match mask {
        0 => Some("neutral"),
        1 => Some("up"),
        2 => Some("down"),
        4 => Some("left"),
        8 => Some("right"),
        5 => Some("up_left"),
        9 => Some("up_right"),
        6 => Some("down_left"),
        10 => Some("down_right"),
        _ => None,
    }
}

#[allow(dead_code)]
pub fn capture_entity_state(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
) -> EntityStateSnapshot {
    capture_entity_state_with_layout(
        mem,
        air,
        entity,
        entity_instance_size,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_state_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    layout: &EntityLayout,
) -> EntityStateSnapshot {
    let mut checks = Vec::new();

    let entity_span_ok = canonical_aligned(entity)
        && entity_instance_size >= 0x2AC
        && mem.is_readable_span(entity, entity_instance_size as usize);
    checks.push(Check::new(
        "phase4e_entity_span_readable",
        entity_span_ok,
        format!("{} size=0x{entity_instance_size:X}", hex64(entity)),
    ));

    let expected_script_vptr = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_script_vptr = entity_span_ok.then(|| mem.read_u64(entity).ok()).flatten();
    let entity_native_ok = observed_script_vptr == expected_script_vptr;
    checks.push(Check::new(
        "phase4e_entity_native_scriptobject_vptr_exact",
        entity_native_ok,
        format!(
            "observed={} expected={}",
            observed_script_vptr
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_script_vptr
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let facing_encoded = entity_span_ok
        .then(|| read_u32(mem, entity + layout.facing_left_encoded))
        .flatten();
    let facing_left = facing_encoded.and_then(decode_current_randomized_bool);
    checks.push(Check::new(
        "phase4e_facing_left_randomized_bool_decodes",
        facing_left.is_some(),
        facing_encoded
            .map(|v| format!("0x{v:08X}"))
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let airborne_encoded = entity_span_ok
        .then(|| read_u32(mem, entity + layout.airborne_encoded))
        .flatten();
    let airborne = airborne_encoded.and_then(decode_current_randomized_bool);
    checks.push(Check::new(
        "phase4e_airborne_randomized_bool_decodes",
        airborne.is_some(),
        airborne_encoded
            .map(|v| format!("0x{v:08X}"))
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let dodge_encoded = entity_span_ok
        .then(|| read_u32(mem, entity + layout.dodge_active_encoded))
        .flatten();
    let dodge_active = dodge_encoded.and_then(decode_current_randomized_bool);
    checks.push(Check::new(
        "phase4e_dodge_active_randomized_bool_decodes",
        dodge_active.is_some(),
        dodge_encoded
            .map(|v| format!("0x{v:08X}"))
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let air_jump_key = entity_span_ok
        .then(|| read_u32(mem, entity + layout.air_jump_xor_key))
        .flatten();
    let air_jumps_encoded = entity_span_ok
        .then(|| read_u32(mem, entity + layout.air_jumps_encoded))
        .flatten();
    let air_jumps_used = air_jump_key
        .zip(air_jumps_encoded)
        .map(|(key, encoded)| key ^ encoded)
        .filter(|used| *used <= CURRENT_MAX_AIR_JUMPS);
    checks.push(Check::new(
        "phase4e_air_jumps_used_xor_decodes_and_bounded",
        air_jumps_used.is_some(),
        format!(
            "encoded={} key={} decoded={} max={CURRENT_MAX_AIR_JUMPS}",
            air_jumps_encoded
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into()),
            air_jump_key
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into()),
            air_jump_key
                .zip(air_jumps_encoded)
                .map(|(key, encoded)| (key ^ encoded).to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let dodge_direction_mask = entity_span_ok
        .then(|| read_u32(mem, entity + layout.dodge_direction_mask))
        .flatten();
    let decoded_direction = dodge_direction_mask.and_then(decode_dodge_direction);
    let dodge_mask_ok = decoded_direction.is_some();
    checks.push(Check::new(
        "phase4e_dodge_direction_mask_current_build",
        dodge_mask_ok,
        dodge_direction_mask
            .map(|v| format!("0x{v:X}"))
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let raw_dodge_type_id = entity_span_ok
        .then(|| read_u32(mem, entity + layout.dodge_type_id))
        .flatten();
    let dodge_type_readable = raw_dodge_type_id.is_some();
    checks.push(Check::new(
        "phase4e_dodge_type_id_readable",
        dodge_type_readable,
        raw_dodge_type_id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let vx_register = entity_span_ok
        .then(|| read_u32(mem, entity + layout.velocity_x_register))
        .flatten();
    let vy_register = entity_span_ok
        .then(|| read_u32(mem, entity + layout.velocity_y_register))
        .flatten();
    let velocity_registers_ok = vx_register.zip(vy_register).is_some_and(|(x, y)| {
        x < EXPECTED_POSITION_REGISTER_COUNT && y < EXPECTED_POSITION_REGISTER_COUNT && x != y
    });
    checks.push(Check::new(
        "phase4e_velocity_register_indices_bounded",
        velocity_registers_ok,
        format!(
            "vx={} vy={} bound={EXPECTED_POSITION_REGISTER_COUNT}",
            vx_register
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            vy_register
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let store = entity_span_ok
        .then(|| mem.read_u64(entity + layout.position_store).ok())
        .flatten();
    let store_ok = store.is_some_and(|v| canonical_aligned(v) && mem.is_readable_span(v, 0x28));
    checks.push(Check::new(
        "phase4e_position_store_readable",
        store_ok,
        store.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let observed_store_native = store
        .filter(|_| store_ok)
        .and_then(|v| mem.read_u64(v).ok());
    let store_native_ok = observed_store_native == expected_script_vptr;
    checks.push(Check::new(
        "phase4e_position_store_native_scriptobject_vptr_exact",
        store_native_ok,
        format!(
            "observed={} expected={}",
            observed_store_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_script_vptr
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let number_vector = store
        .filter(|_| store_ok && store_native_ok)
        .and_then(|v| mem.read_u64(v + POSITION_STORE_NUMBER_VECTOR_OFFSET).ok());
    let vector_span_ok =
        number_vector.is_some_and(|v| canonical_aligned(v) && mem.is_readable_span(v, 0x50));
    checks.push(Check::new(
        "phase4e_number_vector_readable",
        vector_span_ok,
        number_vector
            .map(hex64)
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let expected_vector_native = air.base.checked_add(CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA);
    let observed_vector_native = number_vector
        .filter(|_| vector_span_ok)
        .and_then(|v| mem.read_u64(v).ok());
    let vector_native_ok = observed_vector_native == expected_vector_native;
    checks.push(Check::new(
        "phase4e_number_vector_native_vptr_exact_current_build",
        vector_native_ok,
        format!(
            "observed={} expected={}",
            observed_vector_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_vector_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let vector_len = number_vector
        .filter(|_| vector_span_ok)
        .and_then(|v| read_u32(mem, v + NUMBER_VECTOR_LENGTH_OFFSET));
    let vector_len_ok = vector_len == Some(EXPECTED_POSITION_REGISTER_COUNT);
    checks.push(Check::new(
        "phase4e_number_vector_length_exact",
        vector_len_ok,
        vector_len
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let backing = number_vector
        .filter(|_| vector_span_ok)
        .and_then(|v| mem.read_u64(v + NUMBER_VECTOR_BACKING_OFFSET).ok());
    let backing_span = 8usize + EXPECTED_POSITION_REGISTER_COUNT as usize * 8;
    let backing_ok =
        backing.is_some_and(|v| canonical_aligned(v) && mem.is_readable_span(v, backing_span));
    checks.push(Check::new(
        "phase4e_number_vector_backing_readable",
        backing_ok,
        backing.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let secret = air
        .base
        .checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)
        .and_then(|v| read_u32(mem, v));
    let cookie = backing
        .filter(|_| backing_ok)
        .and_then(|v| read_u32(mem, v + NUMBER_VECTOR_BACKING_COOKIE_OFFSET));
    let cookie_ok = secret
        .zip(cookie)
        .zip(vector_len)
        .is_some_and(|((secret, cookie), len)| cookie == (secret ^ len));
    checks.push(Check::new(
        "phase4e_number_vector_smash_cookie_matches_length",
        cookie_ok,
        format!(
            "cookie={} secret={} len={}",
            cookie
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into()),
            secret
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "?".into()),
            vector_len
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let velocity = match (backing, vx_register, vy_register) {
        (Some(backing), Some(vx_index), Some(vy_index))
            if backing_ok
                && velocity_registers_ok
                && vector_len_ok
                && vector_native_ok
                && cookie_ok =>
        {
            let vx = read_f64(
                mem,
                backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(vx_index) * 8,
            );
            let vy = read_f64(
                mem,
                backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(vy_index) * 8,
            );
            vx.zip(vy)
                .filter(|(vx, vy)| vx.is_finite() && vy.is_finite())
        }
        _ => None,
    };
    checks.push(Check::new(
        "phase4e_velocity_xy_finite",
        velocity.is_some(),
        velocity
            .map(|(vx, vy)| format!("vx={vx:.6} vy={vy:.6}"))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let required_ok = entity_span_ok
        && entity_native_ok
        && facing_left.is_some()
        && airborne.is_some()
        && dodge_active.is_some()
        && air_jumps_used.is_some()
        && dodge_mask_ok
        && dodge_type_readable
        && velocity_registers_ok
        && store_ok
        && store_native_ok
        && vector_span_ok
        && vector_native_ok
        && vector_len_ok
        && backing_ok
        && cookie_ok
        && velocity.is_some();

    EntityStateSnapshot {
        entity_address: hex64(entity),
        status: if required_ok {
            "validated_current_build_movement_state"
        } else {
            "invalid_or_partial"
        }
        .into(),
        facing_left,
        facing: facing_left.map(|left| if left { "left" } else { "right" }.to_string()),
        velocity_x_register: vx_register,
        velocity_y_register: vy_register,
        velocity_x: velocity.map(|v| v.0),
        velocity_y: velocity.map(|v| v.1),
        airborne,
        grounded: airborne.map(|air| !air),
        air_jumps_used,
        air_jumps_max: CURRENT_MAX_AIR_JUMPS,
        dodge_active,
        dodge_direction_mask: dodge_active
            .and_then(|active| active.then_some(dodge_direction_mask).flatten()),
        dodge_direction: dodge_active.and_then(|active| {
            active
                .then(|| decoded_direction.map(str::to_string))
                .flatten()
        }),
        dodge_type_id: dodge_active.and_then(|active| {
            active
                .then(|| raw_dodge_type_id.filter(|value| *value != 0))
                .flatten()
        }),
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
    const SECRET: u32 = 0x2DAC_71EA;

    fn write_f64(m: &mut FakeLiveMemory, addr: u64, value: f64) {
        m.write(addr, &value.to_le_bytes());
    }

    fn encoded_bool(selector: u32, value: bool) -> u32 {
        assert!(selector < 24);
        let mut encoded = selector << 24;
        if value {
            encoded |= 1 << selector;
        }
        encoded
    }

    fn fixture() -> (FakeLiveMemory, ModuleBounds, u64) {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let entity = HEAP + 0x1000;
        let store = HEAP + 0x3000;
        let vector = HEAP + 0x5000;
        let backing = HEAP + 0x7000;

        m.write_u64(entity, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u32(
            entity + ENTITY_FACING_LEFT_ENCODED_OFFSET,
            encoded_bool(7, true),
        );
        m.write_u32(entity + ENTITY_VELOCITY_X_REGISTER_OFFSET, 6);
        m.write_u32(entity + ENTITY_VELOCITY_Y_REGISTER_OFFSET, 7);
        m.write_u32(entity + ENTITY_AIR_JUMP_XOR_KEY_OFFSET, 0xABCD_1234);
        m.write_u32(entity + ENTITY_AIR_JUMPS_ENCODED_OFFSET, 0xABCD_1234 ^ 1);
        m.write_u32(
            entity + ENTITY_DODGE_ACTIVE_ENCODED_OFFSET,
            encoded_bool(12, true),
        );
        m.write_u32(
            entity + ENTITY_AIRBORNE_ENCODED_OFFSET,
            encoded_bool(4, true),
        );
        m.write_u32(entity + ENTITY_DODGE_TYPE_ID_OFFSET, 7);
        m.write_u32(entity + ENTITY_DODGE_DIRECTION_MASK_OFFSET, 1 | 4);
        m.write_u64(entity + ENTITY_POSITION_STORE_OFFSET, store);

        m.write_u64(store, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(store + POSITION_STORE_NUMBER_VECTOR_OFFSET, vector);
        m.write_u64(vector, AIR_BASE + CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA);
        m.write_u64(vector + NUMBER_VECTOR_BACKING_OFFSET, backing);
        m.write_u32(
            vector + NUMBER_VECTOR_LENGTH_OFFSET,
            EXPECTED_POSITION_REGISTER_COUNT,
        );
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, SECRET);
        m.write_u32(
            backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET,
            SECRET ^ EXPECTED_POSITION_REGISTER_COUNT,
        );
        write_f64(
            &mut m,
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 6 * 8,
            -42.5,
        );
        write_f64(
            &mut m,
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 7 * 8,
            17.25,
        );

        (m, air, entity)
    }

    #[test]
    fn decodes_current_movement_state() {
        let (mut m, air, entity) = fixture();
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "validated_current_build_movement_state");
        assert_eq!(s.facing_left, Some(true));
        assert_eq!(s.facing.as_deref(), Some("left"));
        assert_eq!(s.velocity_x, Some(-42.5));
        assert_eq!(s.velocity_y, Some(17.25));
        assert_eq!(s.airborne, Some(true));
        assert_eq!(s.grounded, Some(false));
        assert_eq!(s.air_jumps_used, Some(1));
        assert_eq!(s.air_jumps_max, 2);
        assert_eq!(s.dodge_active, Some(true));
        assert_eq!(s.dodge_direction_mask, Some(5));
        assert_eq!(s.dodge_direction.as_deref(), Some("up_left"));
        assert_eq!(s.dodge_type_id, Some(7));
    }

    #[test]
    fn idle_dodge_hides_stale_direction_and_type() {
        let (mut m, air, entity) = fixture();
        m.write_u32(
            entity + ENTITY_DODGE_ACTIVE_ENCODED_OFFSET,
            encoded_bool(12, false),
        );
        // Raw fields intentionally remain populated to model post-dodge stale state.
        m.write_u32(entity + ENTITY_DODGE_DIRECTION_MASK_OFFSET, 8);
        m.write_u32(entity + ENTITY_DODGE_TYPE_ID_OFFSET, 9);
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "validated_current_build_movement_state");
        assert_eq!(s.dodge_active, Some(false));
        assert_eq!(s.dodge_direction_mask, None);
        assert_eq!(s.dodge_direction, None);
        assert_eq!(s.dodge_type_id, None);
    }

    #[test]
    fn rejects_randomized_bool_with_impossible_selector() {
        let (mut m, air, entity) = fixture();
        m.write_u32(entity + ENTITY_FACING_LEFT_ENCODED_OFFSET, 31 << 24);
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.facing_left, None);
    }

    #[test]
    fn rejects_air_jump_count_above_current_max() {
        let (mut m, air, entity) = fixture();
        m.write_u32(entity + ENTITY_AIR_JUMPS_ENCODED_OFFSET, 0xABCD_1234 ^ 3);
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.air_jumps_used, None);
    }

    #[test]
    fn rejects_impossible_dodge_direction_mask() {
        let (mut m, air, entity) = fixture();
        m.write_u32(entity + ENTITY_DODGE_DIRECTION_MASK_OFFSET, 1 | 2);
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
    }

    #[test]
    fn rejects_bad_number_vector_cookie() {
        let (mut m, air, entity) = fixture();
        let store = m
            .read_u64(entity + ENTITY_POSITION_STORE_OFFSET)
            .expect("store");
        let vector = m
            .read_u64(store + POSITION_STORE_NUMBER_VECTOR_OFFSET)
            .expect("vector");
        let backing = m
            .read_u64(vector + NUMBER_VECTOR_BACKING_OFFSET)
            .expect("backing");
        m.write_u32(backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET, 0xDEAD_BEEF);
        let s = capture_entity_state(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.velocity_x, None);
        assert_eq!(s.velocity_y, None);
    }
}
