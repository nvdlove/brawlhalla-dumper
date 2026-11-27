//! Phase 4A current-build combat/weapon state decoding.
//!
//! This layer follows only exact fields recovered from the pinned gameplay ABC
//! and validates every non-null ScriptObject against the expected current
//! Traits* identity before publishing gameplay values.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeStringAddress;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::gameplay_fields::{
    CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA, CURRENT_POINT_CPP_VTABLE_RVA,
    EXPECTED_POSITION_REGISTER_COUNT, NUMBER_VECTOR_BACKING_COOKIE_OFFSET,
    NUMBER_VECTOR_BACKING_OFFSET, NUMBER_VECTOR_BACKING_VALUES_OFFSET, NUMBER_VECTOR_LENGTH_OFFSET,
    POSITION_STORE_NUMBER_VECTOR_OFFSET,
};
use crate::live::runtime::instances::{
    CheckJson, AVM_VTABLE_TRAITS_OFFSET, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA,
    SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
};
use crate::live::runtime::object_vector::{
    CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA, CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA,
    CURRENT_VECTOR_SMASH_SECRET_RVA, TRACED_LIST_COOKIE_OFFSET, TRACED_LIST_ENTRIES_OFFSET,
    VECTOR_ATOM_LIST_DATA_OFFSET, VECTOR_ATOM_LIST_LEN_OFFSET, VECTOR_DEBUG_CREATED_OFFSET,
};
use crate::live::runtime::probe::{Check, ModuleBounds};
use crate::live::runtime::strings::read_runtime_string;
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_POWER_HANDLER_OFFSET: u64 = 0x4C8; // _-g5E : _-F5q
pub const HANDLER_HELD_ITEM_OFFSET: u64 = 0xD0; // _-83h : _-s2m
pub const HANDLER_BACKGROUND_POWERS_OFFSET: u64 = 0xE0; // _-T4J : Vector.<_-P17>
pub const HANDLER_ACTIVE_POWER_OFFSET: u64 = 0xE8; // _-x1u : _-P17
pub const HANDLER_SOURCE_POWER_ID_OVERRIDE_OFFSET: u64 = 0x88; // _-O5T; _-h53 override stores source PowerID
pub const HELD_ITEM_TYPE_OFFSET: u64 = 0x48; // _-w5D : ItemType
pub const POWER_TYPE_OFFSET: u64 = 0xE8; // _-uM : PowerType
pub const ACTIVE_POWER_FLAGS_OFFSET: u64 = 0x8C; // _-m3H; telemetry GCd uses bit 1 (mask 2)
pub const ACTIVE_POWER_CAST_INDEX_OFFSET: u64 = 0xB4; // _-ME / ActivePowerCastIdx
pub const ACTIVE_POWER_START_FRAME_OFFSET: u64 = 0x74; // _-45o; initialized from floor(simulation_ms / 16)
pub const ACTIVE_POWER_END_FRAME_OFFSET: u64 = 0x7C; // _-A1h; execution/recovery end threshold
pub const ACTIVE_POWER_NEXT_CAST_FRAME_OFFSET: u64 = 0xA0; // _-K2K; next cast transition threshold
pub const ACTIVE_POWER_CAST_FIRE_COMPLETE_OFFSET: u64 = 0x50; // _-J4P; current-cast fire-complete gate
pub const ACTIVE_POWER_ATTACK_FACING_LEFT_OFFSET: u64 = 0x28; // _-b27; Y50/V2s attack-start facing latch
pub const ACTIVE_POWER_M5T_POINT_OFFSET: u64 = 0xC8; // _-M5t; live cast/collision target origin
pub const ACTIVE_POWER_INITIAL_CAST_ORIGIN_POINT_OFFSET: u64 = 0xD8; // _-23R; initial/source cast origin
pub const POWER_TARGET_METHOD_OFFSET: u64 = 0x20; // PowerType._-A3W / TargetMethod selector
pub const POWER_USE_COLLISION_AS_TARGET_POS_OFFSET: u64 = 0x68; // PowerType._-22H / UseCollisionAsTargetPos
pub const POWER_MIRROR_IMPULSE_OFFSET: u64 = 0xC4; // PowerType._-yf / MirrorImpulseOffset
pub const POWER_COMBO_USE_TARGET_AS_SOURCE_OFFSET: u64 = 0x1AC; // PowerType._-z4o / ComboUseTargetAsSource
pub const POWER_COMBO_USE_SAME_SOURCE_POS_OFFSET: u64 = 0x1B4; // PowerType._-w7 / ComboUseSameSourcePos
pub const POWER_MIRROR_OFFSET_CENTER_OFFSET: u64 = 0x254; // PowerType._-p1V / MirrorOffsetCenter
pub const POWER_FORCE_POWER_FACING_OFFSET: u64 = 0x294; // PowerType._-Y3Q / ForcePowerFacing
pub const POWER_COMBO_USE_SAME_TARGET_POS_OFFSET: u64 = 0x2B4; // PowerType._-w37 / ComboUseSameTargetPos mode
#[allow(dead_code)]
pub const ENTITY_COLLISION_ORIGIN_X_REGISTER_OFFSET: u64 = 0x178; // Entity._-K2V; L28 param4 register
#[allow(dead_code)]
pub const ENTITY_COLLISION_ORIGIN_Y_REGISTER_OFFSET: u64 = 0x07C; // Entity._-03N; L28 param5 register
pub const POWER_AOE_RADIUS_Y_VECTOR_OFFSET: u64 = 0x350; // PowerType._-H12 / AoERadiusY
pub const POWER_AOE_RADIUS_X_VECTOR_OFFSET: u64 = 0x358; // PowerType._-U6a / AoERadiusX
pub const POWER_GEOMETRY_REMAP_ARRAY_OFFSET: u64 = 0x4A0; // PowerType._-p57; packed count<<16 | first slot
pub const POWER_CENTER_OFFSET_Y_VECTOR_OFFSET: u64 = 0x510; // PowerType._-d4b / CenterOffsetY
pub const POWER_CENTER_OFFSET_X_VECTOR_OFFSET: u64 = 0x518; // PowerType._-c2Y / CenterOffsetX
pub const CURRENT_INT_VECTOR_CPP_VTABLE_RVA: u64 = 0xD65270;
pub const CURRENT_ARRAY_OBJECT_CPP_VTABLE_RVA: u64 = 0xD62EB0;
pub const ARRAY_DENSE_DATA_OFFSET: u64 = 0x28;
pub const ARRAY_DENSE_LENGTH_OFFSET: u64 = 0x30;
pub const ARRAY_DENSE_START_OFFSET: u64 = 0x38;
pub const ARRAY_DENSE_USED_OFFSET: u64 = 0x3C;
pub const ARRAY_LOGICAL_LENGTH_OFFSET: u64 = 0x40;
pub const ARRAY_TRACED_LIST_COOKIE_OFFSET: u64 = 0x08;
pub const ARRAY_TRACED_LIST_ENTRIES_OFFSET: u64 = 0x10;
pub const AVM_ATOM_TAG_MASK: u64 = 7;
pub const AVM_ATOM_INTPTR_TAG: u64 = 6;
pub const MAX_POWER_GEOMETRY_ENTRIES: u32 = 4096;
pub const MAX_BACKGROUND_POWER_ENTRIES: u32 = 64;
pub const POWER_ID_OFFSET: u64 = 0x2C; // PowerType._-j4 / XML PowerID
pub const POWER_NAME_STRING_OFFSET: u64 = 0x340; // PowerType._-b4t
pub const POWER_SOURCE_OVERRIDE_BOOL_OFFSET: u64 = 0x40; // PowerType._-jr
pub const POWER_SOURCE_TYPE_OFFSET: u64 = 0x420; // PowerType._-n5X
pub const POWER_DAMAGE_CAST_VECTOR_OFFSET: u64 = 0x500; // PowerType._-M5V : Vector.<Number>
pub const POWER_DAMAGE_A3E_OFFSET: u64 = 0x5A0; // PowerType._-a3e:Number
pub const POWER_DAMAGE_Z2G_OFFSET: u64 = 0x5A8; // PowerType._-Z2G:Number
pub const POWER_DAMAGE_FALLBACK_OFFSET: u64 = 0x5B0; // PowerType._-s2:Number
pub const MAX_POWER_DAMAGE_CAST_VECTOR_LENGTH: u32 = 4096; // current build legitimately reaches 355 (BaseGroundPound family); structural vptr/span/cookie checks remain mandatory
                                                           // Phase 4O current-build PowerType hit-result authoring fields.
pub const POWER_VARIABLE_IMPULSE_VECTOR_OFFSET: u64 = 0x338; // _-01P : Vector.<int>
pub const POWER_FIXED_STUN_VECTOR_OFFSET: u64 = 0x368; // _-7g : Vector.<int>, optional override
pub const POWER_ON_HIT_COOLDOWN_FRAMES_OFFSET: u64 = 0x250; // _-R65 / OnHitCooldownTime
pub const POWER_MINIMUM_IMPULSE_OFFSET: u64 = 0x25C; // _-q3 / MinimumImpulse
pub const POWER_MIN_TIME_BETWEEN_HITS_OFFSET: u64 = 0x260; // _-02e / MinTimeBetweenHits
pub const POWER_FIXED_STUN_FRAMES_OFFSET: u64 = 0x298; // _-DE / FixedStunTime scalar fallback
pub const POWER_CAST_IMPULSE_Y_OFFSET: u64 = 0x2E8; // _-e34 / CastImpulseY
pub const POWER_CAST_IMPULSE_X_OFFSET: u64 = 0x2EC; // _-E6F / CastImpulseX
pub const POWER_ALLOW_HIT_ZERO_DAMAGE_OFFSET: u64 = 0x204; // _-H2h / AllowHitOnZeroDamage
pub const POWER_CAN_DAMAGE_EVERYONE_OFFSET: u64 = 0x32C; // _-rk / CanDamageEveryone
pub const POWER_IMPULSE_OFFSET_MAX_X_VECTOR_OFFSET: u64 = 0x4C8; // _-r5z
pub const POWER_IMPULSE_OFFSET_Y_VECTOR_OFFSET: u64 = 0x4D0; // _-n1G
pub const POWER_IMPULSE_OFFSET_X_VECTOR_OFFSET: u64 = 0x4D8; // _-f5X
pub const POWER_FIXED_IMPULSE_VECTOR_OFFSET: u64 = 0x4E0; // _-A6Z
pub const POWER_FIRE_IMPULSE_MAX_X_VECTOR_OFFSET: u64 = 0x4E8; // _-V4G, INT_MAX means unset
pub const POWER_FIRE_IMPULSE_Y_VECTOR_OFFSET: u64 = 0x4F0; // _-Y4R, INT_MAX means unset
pub const POWER_FIRE_IMPULSE_X_VECTOR_OFFSET: u64 = 0x4F8; // _-l3l, INT_MAX means unset
pub const POWER_POST_HIT_IMPULSE_MULTIPLIER_OFFSET: u64 = 0x530; // _-WJ
pub const POWER_POST_HIT_DAMAGE_MULTIPLIER_OFFSET: u64 = 0x538; // _-H1u
pub const ITEM_IS_WEAPON_OFFSET: u64 = 0x24; // ItemType._-M6V / XML Weapon
#[allow(dead_code)]
pub const ITEM_ID_OFFSET: u64 = 0xD8; // ItemType._-L65 / XML ItemID
pub const ITEM_NAME_STRING_OFFSET: u64 = 0x168; // ItemType._-i3r

#[derive(Debug, Clone)]
pub struct CombatTypePin {
    pub qname: String,
    pub traits_address: u64,
    pub instance_size: u32,
}

#[derive(Debug, Clone)]
pub struct CombatTypePins {
    pub handler: CombatTypePin,
    pub power: CombatTypePin,
    pub power_type: CombatTypePin,
    pub held_item: CombatTypePin,
    pub item_type: CombatTypePin,
}

#[derive(Debug, Clone, Serialize)]
pub struct HeldItemSnapshot {
    pub object_address: String,
    pub item_type_address: String,
    pub item_id: u32,
    pub is_weapon: bool,
    pub item_name_string_address: Option<String>,
    pub item_name: Option<String>,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PowerCollisionGeometrySnapshot {
    pub geometry_slot: u32,
    pub center_offset_x: i32,
    pub center_offset_y: i32,
    pub radius_x: i32,
    pub radius_y: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PowerWorldCollisionGeometrySnapshot {
    pub geometry_slot: u32,
    pub world_center_x: f64,
    pub world_center_y: f64,
    pub radius_x: i32,
    pub radius_y: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PowerHitParametersSnapshot {
    pub cast_index: u32,
    pub base_damage: f64,
    pub variable_impulse: i32,
    pub fixed_impulse: i32,
    pub fire_impulse_x: Option<i32>,
    pub fire_impulse_y: Option<i32>,
    pub fire_impulse_max_x: Option<i32>,
    pub impulse_offset_x: i32,
    pub impulse_offset_y: i32,
    pub impulse_offset_max_x: Option<i32>,
    pub fixed_stun_frames: i32,
    pub fixed_stun_ms: i64,
    pub minimum_impulse: u32,
    pub min_time_between_hits: u32,
    pub on_hit_cooldown_frames: u32,
    pub on_hit_cooldown_ms: u64,
    pub cast_impulse_x: Option<i32>,
    pub cast_impulse_y: Option<i32>,
    pub allow_hit_on_zero_damage: bool,
    pub can_damage_everyone: bool,
    pub post_hit_damage_multiplier: Option<f64>,
    pub post_hit_impulse_multiplier: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivePowerSnapshot {
    pub object_address: String,
    pub power_type_address: String,
    pub power_id: u32,
    pub cast_index: u32,
    pub gcd_flag: bool,
    pub source_power_id: u32,
    pub damages: bool,
    pub hit_parameters_status: String,
    pub hit_parameters: Option<PowerHitParametersSnapshot>,
    pub cast_fire_complete: Option<bool>,
    pub collision_geometry_status: String,
    pub collision_geometry_first_slot: Option<u32>,
    pub collision_geometry_count: Option<u32>,
    pub collision_geometry: Vec<PowerCollisionGeometrySnapshot>,
    pub collision_world_status: String,
    pub collision_target_method: Option<u32>,
    pub attack_facing_left: Option<bool>,
    pub collision_origin_x: Option<f64>,
    pub collision_origin_y: Option<f64>,
    pub initial_cast_origin_x: Option<f64>,
    pub initial_cast_origin_y: Option<f64>,
    pub propagation_status: String,
    pub use_collision_as_target_pos: Option<bool>,
    pub combo_use_target_as_source: Option<bool>,
    pub combo_use_same_source_pos: Option<bool>,
    pub combo_use_same_target_pos_mode: Option<u32>,
    pub mirror_impulse_offset: Option<bool>,
    pub mirror_offset_center: Option<i32>,
    pub force_power_facing: Option<i32>,
    pub collision_world_geometry: Vec<PowerWorldCollisionGeometrySnapshot>,
    pub timing_status: String,
    pub current_frame: Option<u32>,
    pub execution_start_frame: Option<u32>,
    pub elapsed_frames: Option<u32>,
    pub next_cast_frame: Option<u32>,
    pub frames_until_next_cast: Option<u32>,
    pub execution_end_frame: Option<u32>,
    pub frames_until_execution_end: Option<u32>,
    pub power_name_string_address: Option<String>,
    pub power_name: Option<String>,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackgroundPowerSnapshot {
    pub vector_index: u32,
    pub object_address: String,
    pub power_type_address: String,
    pub power_id: u32,
    pub cast_index: u32,
    pub power_name_string_address: Option<String>,
    pub power_name: Option<String>,
    pub hit_parameters_status: String,
    pub hit_parameters: Option<PowerHitParametersSnapshot>,
    pub collision_geometry_status: String,
    pub collision_geometry_first_slot: Option<u32>,
    pub collision_geometry_count: Option<u32>,
    pub collision_geometry: Vec<PowerCollisionGeometrySnapshot>,
    pub collision_target_method: Option<u32>,
    pub attack_facing_left: Option<bool>,
    pub m5t_point_address: Option<String>,
    pub collision_origin_x: Option<f64>,
    pub collision_origin_y: Option<f64>,
    pub initial_cast_origin_x: Option<f64>,
    pub initial_cast_origin_y: Option<f64>,
    pub propagation_status: String,
    pub use_collision_as_target_pos: Option<bool>,
    pub combo_use_target_as_source: Option<bool>,
    pub combo_use_same_source_pos: Option<bool>,
    pub combo_use_same_target_pos_mode: Option<u32>,
    pub mirror_impulse_offset: Option<bool>,
    pub mirror_offset_center: Option<i32>,
    pub force_power_facing: Option<i32>,
    pub collision_world_status: String,
    pub collision_world_geometry: Vec<PowerWorldCollisionGeometrySnapshot>,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityCombatSnapshot {
    pub entity_address: String,
    pub handler_address: Option<String>,
    pub held_item_state: String,
    pub held_item: Option<HeldItemSnapshot>,
    pub active_power_state: String,
    pub active_power: Option<ActivePowerSnapshot>,
    pub background_power_state: String,
    pub background_power_vector_address: Option<String>,
    pub background_powers: Vec<BackgroundPowerSnapshot>,
    pub status: String,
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

fn read_i32(mem: &mut dyn LiveMemory, address: u64) -> Option<i32> {
    let mut bytes = [0u8; 4];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(i32::from_le_bytes(bytes))
}

fn read_f64(mem: &mut dyn LiveMemory, address: u64) -> Option<f64> {
    let mut bytes = [0u8; 8];
    mem.read_exact(address, &mut bytes).ok()?;
    Some(f64::from_le_bytes(bytes))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum PowerDamageCastValue {
    NoVector,
    InRange(f64),
    OutOfRange,
}

fn read_power_damage_cast_value(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    vector: u64,
    cast_index: u32,
) -> Option<PowerDamageCastValue> {
    if vector == 0 {
        return Some(PowerDamageCastValue::NoVector);
    }
    if !canonical_aligned(vector) || !mem.is_readable_span(vector, 0x50) {
        return None;
    }
    let expected_vptr = air.base.checked_add(CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA)?;
    if mem.read_u64(vector).ok()? != expected_vptr {
        return None;
    }
    let len = read_u32(mem, vector + NUMBER_VECTOR_LENGTH_OFFSET)?;
    if len > MAX_POWER_DAMAGE_CAST_VECTOR_LENGTH {
        return None;
    }

    // Exact current _-P17._-zJ semantics from the pinned gameplay ABC:
    // a non-null vector uses the scalar fallback only when cast >= length.
    // A zero in-range element remains false, and a null vector does not use
    // the scalar fallback at all.
    if cast_index >= len {
        return Some(PowerDamageCastValue::OutOfRange);
    }

    let backing = mem.read_u64(vector + NUMBER_VECTOR_BACKING_OFFSET).ok()?;
    if !canonical_aligned(backing) || !mem.is_readable_span(backing, 0x08 + len as usize * 8) {
        return None;
    }
    let cookie = read_u32(mem, backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET)?;
    let secret = read_u32(mem, air.base.checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)?)?;
    if cookie ^ secret != len {
        return None;
    }
    let value = read_f64(
        mem,
        backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + cast_index as u64 * 8,
    )?;
    value
        .is_finite()
        .then_some(PowerDamageCastValue::InRange(value))
}

fn damage_after_zero_scalars(cast: PowerDamageCastValue, fallback: f64) -> bool {
    match cast {
        PowerDamageCastValue::NoVector => false,
        PowerDamageCastValue::InRange(value) => value != 0.0,
        PowerDamageCastValue::OutOfRange => fallback != 0.0,
    }
}

#[derive(Debug, Clone, Copy)]
struct IntVectorView {
    backing: u64,
    len: u32,
}

fn read_int_vector_view(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    vector: u64,
) -> Option<IntVectorView> {
    if !canonical_aligned(vector) || !mem.is_readable_span(vector, 0x50) {
        return None;
    }
    let expected_vptr = air.base.checked_add(CURRENT_INT_VECTOR_CPP_VTABLE_RVA)?;
    if mem.read_u64(vector).ok()? != expected_vptr {
        return None;
    }
    let len = read_u32(mem, vector + NUMBER_VECTOR_LENGTH_OFFSET)?;
    if len > MAX_POWER_GEOMETRY_ENTRIES {
        return None;
    }
    let backing = mem.read_u64(vector + NUMBER_VECTOR_BACKING_OFFSET).ok()?;
    let bytes = 4usize.checked_add(len as usize * 4)?;
    if !canonical_aligned(backing) || !mem.is_readable_span(backing, bytes) {
        return None;
    }
    let cookie = read_u32(mem, backing)?;
    let secret = read_u32(mem, air.base.checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)?)?;
    if cookie ^ secret != len {
        return None;
    }
    Some(IntVectorView { backing, len })
}

fn read_int_vector_value(mem: &mut dyn LiveMemory, view: IntVectorView, index: u32) -> Option<i32> {
    if index >= view.len {
        return None;
    }
    read_i32(mem, view.backing.checked_add(4 + u64::from(index) * 4)?)
}

fn read_required_int_cast_value(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_type: u64,
    vector_offset: u64,
    cast_index: u32,
) -> Option<i32> {
    let vector = mem.read_u64(power_type.checked_add(vector_offset)?).ok()?;
    if vector == 0 {
        return None;
    }
    let view = read_int_vector_view(mem, air, vector)?;
    read_int_vector_value(mem, view, cast_index)
}

fn read_optional_int_cast_value(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_type: u64,
    vector_offset: u64,
    cast_index: u32,
) -> Option<Option<i32>> {
    let vector = mem.read_u64(power_type.checked_add(vector_offset)?).ok()?;
    if vector == 0 {
        return Some(None);
    }
    let view = read_int_vector_view(mem, air, vector)?;
    Some(Some(read_int_vector_value(mem, view, cast_index)?))
}

fn int_max_means_unset(value: Option<i32>) -> Option<i32> {
    value.filter(|value| *value != i32::MAX)
}

fn authored_optional_number(value: f64) -> Option<Option<f64>> {
    if value.is_nan() {
        Some(None)
    } else if value.is_finite() {
        Some(Some(value))
    } else {
        None
    }
}

fn read_power_hit_parameters(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_type: u64,
    cast_index: u32,
) -> Option<PowerHitParametersSnapshot> {
    let base_damage_vector = mem
        .read_u64(power_type.checked_add(POWER_DAMAGE_CAST_VECTOR_OFFSET)?)
        .ok()?;
    let base_damage = match read_power_damage_cast_value(mem, air, base_damage_vector, cast_index)?
    {
        PowerDamageCastValue::InRange(value) => value,
        PowerDamageCastValue::NoVector | PowerDamageCastValue::OutOfRange => return None,
    };

    let variable_impulse = read_required_int_cast_value(
        mem,
        air,
        power_type,
        POWER_VARIABLE_IMPULSE_VECTOR_OFFSET,
        cast_index,
    )?;
    let fixed_impulse = read_required_int_cast_value(
        mem,
        air,
        power_type,
        POWER_FIXED_IMPULSE_VECTOR_OFFSET,
        cast_index,
    )?;
    let impulse_offset_x = read_required_int_cast_value(
        mem,
        air,
        power_type,
        POWER_IMPULSE_OFFSET_X_VECTOR_OFFSET,
        cast_index,
    )?;
    let impulse_offset_y = read_required_int_cast_value(
        mem,
        air,
        power_type,
        POWER_IMPULSE_OFFSET_Y_VECTOR_OFFSET,
        cast_index,
    )?;
    let impulse_offset_max_x = int_max_means_unset(read_optional_int_cast_value(
        mem,
        air,
        power_type,
        POWER_IMPULSE_OFFSET_MAX_X_VECTOR_OFFSET,
        cast_index,
    )?);
    let fire_impulse_x = int_max_means_unset(read_optional_int_cast_value(
        mem,
        air,
        power_type,
        POWER_FIRE_IMPULSE_X_VECTOR_OFFSET,
        cast_index,
    )?);
    let fire_impulse_y = int_max_means_unset(read_optional_int_cast_value(
        mem,
        air,
        power_type,
        POWER_FIRE_IMPULSE_Y_VECTOR_OFFSET,
        cast_index,
    )?);
    let fire_impulse_max_x = int_max_means_unset(read_optional_int_cast_value(
        mem,
        air,
        power_type,
        POWER_FIRE_IMPULSE_MAX_X_VECTOR_OFFSET,
        cast_index,
    )?);

    let fixed_stun_vector = mem
        .read_u64(power_type.checked_add(POWER_FIXED_STUN_VECTOR_OFFSET)?)
        .ok()?;
    let fixed_stun_frames = if fixed_stun_vector == 0 {
        i32::try_from(read_u32(mem, power_type + POWER_FIXED_STUN_FRAMES_OFFSET)?).ok()?
    } else {
        let view = read_int_vector_view(mem, air, fixed_stun_vector)?;
        read_int_vector_value(mem, view, cast_index)?
    };
    if fixed_stun_frames < 0 {
        return None;
    }

    let cast_impulse_x = int_max_means_unset(Some(read_i32(
        mem,
        power_type + POWER_CAST_IMPULSE_X_OFFSET,
    )?));
    let cast_impulse_y = int_max_means_unset(Some(read_i32(
        mem,
        power_type + POWER_CAST_IMPULSE_Y_OFFSET,
    )?));
    let minimum_impulse = read_u32(mem, power_type + POWER_MINIMUM_IMPULSE_OFFSET)?;
    let min_time_between_hits = read_u32(mem, power_type + POWER_MIN_TIME_BETWEEN_HITS_OFFSET)?;
    let on_hit_cooldown_frames = read_u32(mem, power_type + POWER_ON_HIT_COOLDOWN_FRAMES_OFFSET)?;
    let allow_hit_on_zero_damage = direct_bool(read_u32(
        mem,
        power_type + POWER_ALLOW_HIT_ZERO_DAMAGE_OFFSET,
    ))?;
    let can_damage_everyone =
        direct_bool(read_u32(mem, power_type + POWER_CAN_DAMAGE_EVERYONE_OFFSET))?;
    let post_hit_damage_multiplier = authored_optional_number(read_f64(
        mem,
        power_type + POWER_POST_HIT_DAMAGE_MULTIPLIER_OFFSET,
    )?)?;
    let post_hit_impulse_multiplier = authored_optional_number(read_f64(
        mem,
        power_type + POWER_POST_HIT_IMPULSE_MULTIPLIER_OFFSET,
    )?)?;
    if !base_damage.is_finite() {
        return None;
    }

    Some(PowerHitParametersSnapshot {
        cast_index,
        base_damage,
        variable_impulse,
        fixed_impulse,
        fire_impulse_x,
        fire_impulse_y,
        fire_impulse_max_x,
        impulse_offset_x,
        impulse_offset_y,
        impulse_offset_max_x,
        fixed_stun_frames,
        fixed_stun_ms: i64::from(fixed_stun_frames) * 16,
        minimum_impulse,
        min_time_between_hits,
        on_hit_cooldown_frames,
        on_hit_cooldown_ms: u64::from(on_hit_cooldown_frames) * 16,
        cast_impulse_x,
        cast_impulse_y,
        allow_hit_on_zero_damage,
        can_damage_everyone,
        post_hit_damage_multiplier,
        post_hit_impulse_multiplier,
    })
}

fn read_cast_geometry_span(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_type: u64,
    cast_index: u32,
) -> Option<(u32, u32)> {
    let remap = mem
        .read_u64(power_type.checked_add(POWER_GEOMETRY_REMAP_ARRAY_OFFSET)?)
        .ok()?;
    if remap == 0 {
        return Some((cast_index, 1));
    }
    if !canonical_aligned(remap) || !mem.is_readable_span(remap, 0x50) {
        return None;
    }
    let expected_vptr = air.base.checked_add(CURRENT_ARRAY_OBJECT_CPP_VTABLE_RVA)?;
    if mem.read_u64(remap).ok()? != expected_vptr {
        return None;
    }
    let data = mem.read_u64(remap + ARRAY_DENSE_DATA_OFFSET).ok()?;
    let dense_len = read_u32(mem, remap + ARRAY_DENSE_LENGTH_OFFSET)?;
    let dense_start = read_u32(mem, remap + ARRAY_DENSE_START_OFFSET)?;
    let dense_used = read_u32(mem, remap + ARRAY_DENSE_USED_OFFSET)?;
    let logical_len = read_u32(mem, remap + ARRAY_LOGICAL_LENGTH_OFFSET)?;
    if dense_len == 0
        || dense_len > MAX_POWER_GEOMETRY_ENTRIES
        || dense_used > dense_len
        || logical_len < dense_start.checked_add(dense_len)?
        || cast_index < dense_start
        || cast_index >= dense_start.checked_add(dense_len)?
    {
        return None;
    }
    let bytes = 0x10usize.checked_add(dense_len as usize * 8)?;
    if !canonical_aligned(data) || !mem.is_readable_span(data, bytes) {
        return None;
    }
    let cookie = read_u32(mem, data + ARRAY_TRACED_LIST_COOKIE_OFFSET)?;
    let secret = read_u32(mem, air.base.checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)?)?;
    if cookie ^ secret != dense_len {
        return None;
    }
    let dense_index = cast_index - dense_start;
    let atom = mem
        .read_u64(data + ARRAY_TRACED_LIST_ENTRIES_OFFSET + u64::from(dense_index) * 8)
        .ok()?;
    if atom & AVM_ATOM_TAG_MASK != AVM_ATOM_INTPTR_TAG {
        return None;
    }
    let packed = atom >> 3;
    if packed > u64::from(u32::MAX) {
        return None;
    }
    let packed = packed as u32;
    let first = packed & 0xFFFF;
    let count = packed >> 16;
    (count != 0).then_some((first, count))
}

fn read_current_cast_collision_geometry(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_type: u64,
    cast_index: u32,
) -> Option<(u32, u32, Vec<PowerCollisionGeometrySnapshot>)> {
    let (first, count) = read_cast_geometry_span(mem, air, power_type, cast_index)?;
    let end = first.checked_add(count)?;
    if end > MAX_POWER_GEOMETRY_ENTRIES {
        return None;
    }
    let radius_y_ptr = mem
        .read_u64(power_type + POWER_AOE_RADIUS_Y_VECTOR_OFFSET)
        .ok()?;
    let radius_x_ptr = mem
        .read_u64(power_type + POWER_AOE_RADIUS_X_VECTOR_OFFSET)
        .ok()?;
    let center_y_ptr = mem
        .read_u64(power_type + POWER_CENTER_OFFSET_Y_VECTOR_OFFSET)
        .ok()?;
    let center_x_ptr = mem
        .read_u64(power_type + POWER_CENTER_OFFSET_X_VECTOR_OFFSET)
        .ok()?;
    let radius_y = read_int_vector_view(mem, air, radius_y_ptr)?;
    let radius_x = read_int_vector_view(mem, air, radius_x_ptr)?;
    let center_y = read_int_vector_view(mem, air, center_y_ptr)?;
    let center_x = read_int_vector_view(mem, air, center_x_ptr)?;
    if [radius_y.len, radius_x.len, center_y.len, center_x.len]
        .into_iter()
        .any(|len| end > len)
    {
        return None;
    }
    let mut geometry = Vec::with_capacity(count as usize);
    for slot in first..end {
        let rx = read_int_vector_value(mem, radius_x, slot)?;
        let ry = read_int_vector_value(mem, radius_y, slot)?;
        if rx < 0 || ry < 0 {
            return None;
        }
        geometry.push(PowerCollisionGeometrySnapshot {
            geometry_slot: slot,
            center_offset_x: read_int_vector_value(mem, center_x, slot)?,
            center_offset_y: read_int_vector_value(mem, center_y, slot)?,
            radius_x: rx,
            radius_y: ry,
        });
    }
    Some((first, count, geometry))
}

fn read_entity_collision_origin(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    layout: &EntityLayout,
) -> Option<(u32, u32, f64, f64)> {
    let x_register = read_u32(mem, entity + layout.collision_origin_x_register)?;
    let y_register = read_u32(mem, entity + layout.collision_origin_y_register)?;
    if x_register >= EXPECTED_POSITION_REGISTER_COUNT
        || y_register >= EXPECTED_POSITION_REGISTER_COUNT
    {
        return None;
    }
    let store = mem.read_u64(entity + layout.position_store).ok()?;
    if !canonical_aligned(store) || !mem.is_readable_span(store, 0x28) {
        return None;
    }
    if mem.read_u64(store).ok()? != air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA)? {
        return None;
    }
    let vector = mem
        .read_u64(store + POSITION_STORE_NUMBER_VECTOR_OFFSET)
        .ok()?;
    if !canonical_aligned(vector) || !mem.is_readable_span(vector, 0x50) {
        return None;
    }
    if mem.read_u64(vector).ok()? != air.base.checked_add(CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA)? {
        return None;
    }
    let len = read_u32(mem, vector + NUMBER_VECTOR_LENGTH_OFFSET)?;
    if len != EXPECTED_POSITION_REGISTER_COUNT {
        return None;
    }
    let backing = mem.read_u64(vector + NUMBER_VECTOR_BACKING_OFFSET).ok()?;
    let span = 8usize.checked_add(len as usize * 8)?;
    if !canonical_aligned(backing) || !mem.is_readable_span(backing, span) {
        return None;
    }
    let cookie = read_u32(mem, backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET)?;
    let secret = read_u32(mem, air.base.checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)?)?;
    if cookie ^ secret != len {
        return None;
    }
    let x = read_f64(
        mem,
        backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(x_register) * 8,
    )?;
    let y = read_f64(
        mem,
        backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(y_register) * 8,
    )?;
    (x.is_finite() && y.is_finite()).then_some((x_register, y_register, x, y))
}

fn entity_origin_target_method(target_method: u32) -> bool {
    matches!(target_method, 1 | 6 | 8 | 9 | 10 | 14)
}

fn m5t_target_method(target_method: u32) -> bool {
    matches!(target_method, 3 | 5 | 13)
}

fn read_active_power_point(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_object: u64,
    field_offset: u64,
) -> Option<(u64, f64, f64)> {
    let point = mem.read_u64(power_object + field_offset).ok()?;
    if !canonical_aligned(point) || !mem.is_readable_span(point, 0x30) {
        return None;
    }
    if mem.read_u64(point).ok()? != air.base.checked_add(CURRENT_POINT_CPP_VTABLE_RVA)? {
        return None;
    }
    let x = read_f64(mem, point + 0x20)?;
    let y = read_f64(mem, point + 0x28)?;
    (x.is_finite() && y.is_finite()).then_some((point, x, y))
}

fn read_active_power_m5t(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    power_object: u64,
) -> Option<(u64, f64, f64)> {
    read_active_power_point(mem, air, power_object, ACTIVE_POWER_M5T_POINT_OFFSET)
}

#[derive(Debug, Clone, Copy)]
struct PowerPropagationSemantics {
    use_collision_as_target_pos: Option<bool>,
    combo_use_target_as_source: Option<bool>,
    combo_use_same_source_pos: Option<bool>,
    combo_use_same_target_pos_mode: Option<u32>,
    mirror_impulse_offset: Option<bool>,
    mirror_offset_center: Option<i32>,
    force_power_facing: Option<i32>,
}

fn direct_bool(raw: Option<u32>) -> Option<bool> {
    match raw {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

fn read_power_propagation_semantics(
    mem: &mut dyn LiveMemory,
    power_type: u64,
) -> PowerPropagationSemantics {
    PowerPropagationSemantics {
        use_collision_as_target_pos: direct_bool(read_u32(
            mem,
            power_type + POWER_USE_COLLISION_AS_TARGET_POS_OFFSET,
        )),
        combo_use_target_as_source: direct_bool(read_u32(
            mem,
            power_type + POWER_COMBO_USE_TARGET_AS_SOURCE_OFFSET,
        )),
        combo_use_same_source_pos: direct_bool(read_u32(
            mem,
            power_type + POWER_COMBO_USE_SAME_SOURCE_POS_OFFSET,
        )),
        combo_use_same_target_pos_mode: read_u32(
            mem,
            power_type + POWER_COMBO_USE_SAME_TARGET_POS_OFFSET,
        )
        .filter(|v| *v <= 4),
        mirror_impulse_offset: direct_bool(read_u32(mem, power_type + POWER_MIRROR_IMPULSE_OFFSET)),
        mirror_offset_center: read_i32(mem, power_type + POWER_MIRROR_OFFSET_CENTER_OFFSET),
        force_power_facing: read_i32(mem, power_type + POWER_FORCE_POWER_FACING_OFFSET),
    }
}

fn power_propagation_semantics_ok(value: PowerPropagationSemantics) -> bool {
    value.use_collision_as_target_pos.is_some()
        && value.combo_use_target_as_source.is_some()
        && value.combo_use_same_source_pos.is_some()
        && value.combo_use_same_target_pos_mode.is_some()
        && value.mirror_impulse_offset.is_some()
        && value.mirror_offset_center.is_some()
        && value.force_power_facing.is_some()
}

fn build_entity_origin_world_geometry(
    local: &[PowerCollisionGeometrySnapshot],
    origin_x: f64,
    origin_y: f64,
    attack_facing_left: bool,
) -> Option<Vec<PowerWorldCollisionGeometrySnapshot>> {
    let mut world = Vec::with_capacity(local.len());
    for g in local {
        let mirrored_x = if attack_facing_left {
            -f64::from(g.center_offset_x)
        } else {
            f64::from(g.center_offset_x)
        };
        let world_center_x = origin_x + mirrored_x;
        let world_center_y = origin_y + f64::from(g.center_offset_y);
        if !world_center_x.is_finite() || !world_center_y.is_finite() {
            return None;
        }
        world.push(PowerWorldCollisionGeometrySnapshot {
            geometry_slot: g.geometry_slot,
            world_center_x,
            world_center_y,
            radius_x: g.radius_x,
            radius_y: g.radius_y,
        });
    }
    Some(world)
}

fn build_m5t_world_geometry(
    local: &[PowerCollisionGeometrySnapshot],
    target_method: u32,
    m5t_x: f64,
    m5t_y: f64,
    attack_facing_left: bool,
) -> Option<Vec<PowerWorldCollisionGeometrySnapshot>> {
    if !m5t_target_method(target_method) || !m5t_x.is_finite() || !m5t_y.is_finite() {
        return None;
    }
    let first = local.first()?;
    let mirror = |x: i32| {
        if attack_facing_left {
            -f64::from(x)
        } else {
            f64::from(x)
        }
    };
    let first_x = mirror(first.center_offset_x);
    let first_y = f64::from(first.center_offset_y);
    let mut world = Vec::with_capacity(local.len());
    for g in local {
        let (world_center_x, world_center_y) = match target_method {
            3 => (m5t_x, m5t_y),
            5 => (
                m5t_x + mirror(g.center_offset_x),
                m5t_y + f64::from(g.center_offset_y),
            ),
            13 => {
                if g.geometry_slot == first.geometry_slot {
                    continue;
                }
                (
                    m5t_x + mirror(g.center_offset_x) - first_x,
                    m5t_y + f64::from(g.center_offset_y) - first_y,
                )
            }
            _ => return None,
        };
        if !world_center_x.is_finite() || !world_center_y.is_finite() {
            return None;
        }
        world.push(PowerWorldCollisionGeometrySnapshot {
            geometry_slot: g.geometry_slot,
            world_center_x,
            world_center_y,
            radius_x: g.radius_x,
            radius_y: g.radius_y,
        });
    }
    Some(world)
}

pub(crate) fn validate_typed_scriptobject(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: u64,
    pin: &CombatTypePin,
    label: &str,
) -> (Vec<Check>, bool) {
    let mut checks = Vec::new();
    let span_ok = canonical_aligned(object)
        && pin.instance_size >= 0x20
        && mem.is_readable_span(object, pin.instance_size as usize);
    checks.push(Check::new(
        &format!("phase4a_{label}_span_readable"),
        span_ok,
        format!("{} size=0x{:X}", hex64(object), pin.instance_size),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = span_ok.then(|| mem.read_u64(object).ok()).flatten();
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        &format!("phase4a_{label}_native_scriptobject_vptr_exact"),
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

    let avm_vtable = span_ok
        .then(|| mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET).ok())
        .flatten();
    let vtable_ok =
        avm_vtable.is_some_and(|v| canonical_aligned(v) && mem.is_readable_span(v, 0x30));
    checks.push(Check::new(
        &format!("phase4a_{label}_avm_vtable_readable"),
        vtable_ok,
        avm_vtable.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let observed_traits = avm_vtable
        .filter(|_| vtable_ok)
        .and_then(|v| mem.read_u64(v + AVM_VTABLE_TRAITS_OFFSET).ok());
    let traits_ok = observed_traits == Some(pin.traits_address);
    checks.push(Check::new(
        &format!("phase4a_{label}_traits_exact"),
        traits_ok,
        format!(
            "qname={} observed={} expected={}",
            pin.qname,
            observed_traits
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(pin.traits_address)
        ),
    ));

    (checks, span_ok && native_ok && vtable_ok && traits_ok)
}

fn capture_background_power(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    power_object: u64,
    vector_index: u32,
    pins: &CombatTypePins,
    layout: &EntityLayout,
) -> Option<BackgroundPowerSnapshot> {
    let mut checks = Vec::new();
    let (typed, power_object_ok) =
        validate_typed_scriptobject(mem, air, power_object, &pins.power, "background_power");
    checks.extend(typed);
    if !power_object_ok {
        return None;
    }

    let power_type = mem
        .read_u64(power_object + POWER_TYPE_OFFSET)
        .ok()
        .filter(|v| canonical_aligned(*v))?;
    let (typed, power_type_ok) = validate_typed_scriptobject(
        mem,
        air,
        power_type,
        &pins.power_type,
        "background_power_type",
    );
    checks.extend(typed);
    if !power_type_ok {
        return None;
    }

    let power_id = read_u32(mem, power_type + POWER_ID_OFFSET)?;
    let cast_index = read_u32(mem, power_object + ACTIVE_POWER_CAST_INDEX_OFFSET)?;
    let collision_target_method = read_u32(mem, power_type + POWER_TARGET_METHOD_OFFSET);
    let attack_facing_left =
        match read_u32(mem, power_object + ACTIVE_POWER_ATTACK_FACING_LEFT_OFFSET) {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        };
    checks.push(Check::new(
        "phase4m_background_power_identity_and_cast",
        power_id != 0 && collision_target_method.is_some() && attack_facing_left.is_some(),
        format!(
            "index={vector_index} power_id={power_id} cast={cast_index} A3W={collision_target_method:?} b27={attack_facing_left:?}"
        ),
    ));

    let initial_cast_origin = read_active_power_point(
        mem,
        air,
        power_object,
        ACTIVE_POWER_INITIAL_CAST_ORIGIN_POINT_OFFSET,
    );
    let (initial_cast_origin_x, initial_cast_origin_y) = initial_cast_origin
        .map(|(_, x, y)| (Some(x), Some(y)))
        .unwrap_or((None, None));
    let propagation = read_power_propagation_semantics(mem, power_type);
    let propagation_ok = power_propagation_semantics_ok(propagation);
    checks.push(Check::new(
        "phase4n_background_power_source_target_propagation",
        propagation_ok,
        format!("initial={initial_cast_origin:?} semantics={propagation:?}"),
    ));

    let hit_parameters = read_power_hit_parameters(mem, air, power_type, cast_index);
    let hit_parameters_ok = hit_parameters.is_some();
    checks.push(Check::new(
        "phase4o_background_power_current_cast_hit_parameters",
        hit_parameters_ok,
        format!("cast={cast_index} hit_parameters={hit_parameters:?}"),
    ));

    let collision_geometry = collision_target_method
        .and_then(|_| read_current_cast_collision_geometry(mem, air, power_type, cast_index));
    let (collision_geometry_first_slot, collision_geometry_count, collision_geometry_values) =
        collision_geometry
            .map(|(first, count, values)| (Some(first), Some(count), values))
            .unwrap_or((None, None, Vec::new()));
    let collision_geometry_ok = collision_geometry_first_slot.is_some()
        && collision_geometry_count.is_some()
        && !collision_geometry_values.is_empty();
    checks.push(Check::new(
        "phase4m_background_power_collision_geometry",
        collision_geometry_ok,
        format!(
            "first={collision_geometry_first_slot:?} count={collision_geometry_count:?} geometry={collision_geometry_values:?}"
        ),
    ));

    let m5t = read_active_power_m5t(mem, air, power_object);
    let entity_origin = read_entity_collision_origin(mem, air, entity, layout);
    let entity_origin_family = collision_target_method.is_some_and(entity_origin_target_method);
    let m5t_family = collision_target_method.is_some_and(m5t_target_method);
    let collision_world_geometry = if entity_origin_family && collision_geometry_ok {
        entity_origin
            .zip(attack_facing_left)
            .and_then(|((_, _, x, y), facing_left)| {
                build_entity_origin_world_geometry(&collision_geometry_values, x, y, facing_left)
            })
    } else if m5t_family && collision_geometry_ok {
        m5t.zip(attack_facing_left)
            .and_then(|((_, x, y), facing_left)| {
                build_m5t_world_geometry(
                    &collision_geometry_values,
                    collision_target_method.expect("M5t target method"),
                    x,
                    y,
                    facing_left,
                )
            })
    } else {
        None
    };
    let collision_world_ok = collision_world_geometry.is_some();
    let collision_world_status = if collision_world_ok && entity_origin_family {
        "validated_current_build_entity_origin_world_collision_geometry"
    } else if collision_world_ok && m5t_family {
        "validated_current_build_m5t_world_collision_geometry"
    } else if collision_target_method.is_some() && !entity_origin_family && !m5t_family {
        "unsupported_anchor_family"
    } else {
        "unavailable_or_invalid"
    };
    let collision_origin = if entity_origin_family {
        entity_origin.map(|(_, _, x, y)| (x, y))
    } else if m5t_family {
        m5t.map(|(_, x, y)| (x, y))
    } else {
        None
    };
    let (collision_origin_x, collision_origin_y) = collision_origin
        .map(|(x, y)| (Some(x), Some(y)))
        .unwrap_or((None, None));
    let collision_world_geometry_values = collision_world_geometry.unwrap_or_default();
    checks.push(Check::new(
        "phase4m_background_power_world_collision",
        collision_world_ok,
        format!(
            "A3W={collision_target_method:?} M5t={m5t:?} origin={collision_origin:?} world={collision_world_geometry_values:?}"
        ),
    ));

    let name_ptr = mem
        .read_u64(power_type + POWER_NAME_STRING_OFFSET)
        .ok()
        .filter(|v| canonical_aligned(*v));
    let power_name = name_ptr
        .and_then(|ptr| read_runtime_string(mem, RuntimeStringAddress::new(ptr)).ok())
        .map(|result| result.string)
        .filter(|name| !name.is_empty());

    let core_ok =
        power_id != 0 && collision_target_method.is_some() && attack_facing_left.is_some();
    Some(BackgroundPowerSnapshot {
        vector_index,
        object_address: hex64(power_object),
        power_type_address: hex64(power_type),
        power_id,
        cast_index,
        power_name_string_address: name_ptr.map(hex64),
        power_name,
        hit_parameters_status: if hit_parameters_ok {
            "validated_current_build_current_cast_hit_parameters"
        } else {
            "unavailable_or_invalid"
        }
        .into(),
        hit_parameters,
        collision_geometry_status: if collision_geometry_ok {
            "validated_current_build_cast_collision_geometry"
        } else {
            "unavailable_or_unsupported"
        }
        .into(),
        collision_geometry_first_slot,
        collision_geometry_count,
        collision_geometry: collision_geometry_values,
        collision_target_method,
        attack_facing_left,
        m5t_point_address: m5t.map(|(point, _, _)| hex64(point)),
        collision_origin_x,
        collision_origin_y,
        initial_cast_origin_x,
        initial_cast_origin_y,
        propagation_status: if propagation_ok {
            "validated_current_build_power_source_target_propagation"
        } else {
            "unavailable_or_invalid"
        }
        .into(),
        use_collision_as_target_pos: propagation.use_collision_as_target_pos,
        combo_use_target_as_source: propagation.combo_use_target_as_source,
        combo_use_same_source_pos: propagation.combo_use_same_source_pos,
        combo_use_same_target_pos_mode: propagation.combo_use_same_target_pos_mode,
        mirror_impulse_offset: propagation.mirror_impulse_offset,
        mirror_offset_center: propagation.mirror_offset_center,
        force_power_facing: propagation.force_power_facing,
        collision_world_status: collision_world_status.into(),
        collision_world_geometry: collision_world_geometry_values,
        status: if core_ok {
            "validated_current_build_background_power"
        } else {
            "invalid_or_partial"
        }
        .into(),
        checks: checks.into_iter().map(Into::into).collect(),
    })
}

fn capture_background_powers(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    handler: u64,
    pins: &CombatTypePins,
    layout: &EntityLayout,
) -> (
    String,
    Option<String>,
    Vec<BackgroundPowerSnapshot>,
    Vec<Check>,
) {
    let mut checks = Vec::new();
    let vector = match mem
        .read_u64(handler + HANDLER_BACKGROUND_POWERS_OFFSET)
        .ok()
    {
        Some(0) => return ("idle".into(), None, Vec::new(), checks),
        Some(v) if canonical_aligned(v) && mem.is_readable_span(v, 0x48) => v,
        other => {
            checks.push(Check::new(
                "phase4m_background_power_vector_pointer_sane",
                false,
                other.map(hex64).unwrap_or_else(|| "unreadable".into()),
            ));
            return ("invalid_or_partial".into(), None, Vec::new(), checks);
        }
    };
    let vector_address = Some(hex64(vector));
    let expected_vector_vptr = air.base.checked_add(CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA);
    let vector_vptr = mem.read_u64(vector).ok();
    let debug_created = read_u32(mem, vector + VECTOR_DEBUG_CREATED_OFFSET);
    let length = read_u32(mem, vector + VECTOR_ATOM_LIST_LEN_OFFSET);
    let data = mem.read_u64(vector + VECTOR_ATOM_LIST_DATA_OFFSET).ok();
    let vector_header_ok = vector_vptr == expected_vector_vptr
        && debug_created == Some(1)
        && length.is_some_and(|v| v <= MAX_BACKGROUND_POWER_ENTRIES)
        && data.is_some_and(canonical_aligned);
    checks.push(Check::new(
        "phase4m_background_power_vector_header_current_build",
        vector_header_ok,
        format!(
            "vector={} vptr={vector_vptr:?} debug={debug_created:?} len={length:?} data={data:?}",
            hex64(vector)
        ),
    ));
    if !vector_header_ok {
        return (
            "invalid_or_partial".into(),
            vector_address,
            Vec::new(),
            checks,
        );
    }
    let length = length.expect("validated background vector length");
    let data = data.expect("validated background vector data");
    let span = TRACED_LIST_ENTRIES_OFFSET as usize + length as usize * 8;
    let backing_readable = mem.is_readable_span(data, span);
    let expected_backing_vptr = air
        .base
        .checked_add(CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA);
    let backing_vptr = backing_readable.then(|| mem.read_u64(data).ok()).flatten();
    let secret = air
        .base
        .checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)
        .and_then(|a| read_u32(mem, a));
    let cookie = backing_readable
        .then(|| read_u32(mem, data + TRACED_LIST_COOKIE_OFFSET))
        .flatten();
    let backing_ok = backing_readable
        && backing_vptr == expected_backing_vptr
        && secret.zip(cookie).is_some_and(|(s, c)| c == (s ^ length));
    checks.push(Check::new(
        "phase4m_background_power_vector_backing_current_build",
        backing_ok,
        format!(
            "data={} span=0x{span:X} vptr={backing_vptr:?} cookie={cookie:?} secret={secret:?}",
            hex64(data)
        ),
    ));
    if !backing_ok {
        return (
            "invalid_or_partial".into(),
            vector_address,
            Vec::new(),
            checks,
        );
    }

    let mut powers = Vec::with_capacity(length as usize);
    let mut entries_ok = true;
    for index in 0..length {
        let atom_address = data + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8;
        let atom = match mem.read_u64(atom_address).ok() {
            Some(atom) if atom & AVM_ATOM_TAG_MASK == 1 => atom,
            _ => {
                entries_ok = false;
                continue;
            }
        };
        let object = atom & !AVM_ATOM_TAG_MASK;
        if !canonical_aligned(object) {
            entries_ok = false;
            continue;
        }
        match capture_background_power(mem, air, entity, object, index, pins, layout) {
            Some(power) => powers.push(power),
            None => entries_ok = false,
        }
    }
    checks.push(Check::new(
        "phase4m_background_power_entries_validated",
        entries_ok && powers.len() == length as usize,
        format!("length={length} published={}", powers.len()),
    ));
    let state = if !entries_ok || powers.len() != length as usize {
        "invalid_or_partial"
    } else if powers.is_empty() {
        "idle"
    } else {
        "active"
    };
    (state.into(), vector_address, powers, checks)
}
#[allow(dead_code)]
pub fn capture_entity_combat(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    simulation_time_ms: Option<u32>,
    pins: &CombatTypePins,
) -> EntityCombatSnapshot {
    capture_entity_combat_with_layout(
        mem,
        air,
        entity,
        simulation_time_ms,
        pins,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_combat_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    simulation_time_ms: Option<u32>,
    pins: &CombatTypePins,
    layout: &EntityLayout,
) -> EntityCombatSnapshot {
    let mut checks = Vec::new();
    let handler = mem.read_u64(entity + layout.power_handler).ok();
    let handler_nonnull = handler.is_some_and(canonical_aligned);
    checks.push(Check::new(
        "phase4a_entity_power_handler_pointer_sane",
        handler_nonnull,
        handler.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let handler_ok = if let Some(handler) = handler.filter(|_| handler_nonnull) {
        let (typed, ok) =
            validate_typed_scriptobject(mem, air, handler, &pins.handler, "power_handler");
        checks.extend(typed);
        ok
    } else {
        false
    };

    let mut held_item_state = "unreadable".to_string();
    let mut held_item = None;
    let mut held_path_ok = false;
    let mut active_power_state = "unreadable".to_string();
    let mut active_power = None;
    let mut power_path_ok = false;
    let mut background_power_state = "unreadable".to_string();
    let mut background_power_vector_address = None;
    let mut background_powers = Vec::new();

    if handler_ok {
        let handler = handler.expect("validated handler");

        match mem.read_u64(handler + HANDLER_HELD_ITEM_OFFSET).ok() {
            Some(0) => {
                held_item_state = "unarmed".into();
                held_path_ok = true;
            }
            Some(item_object) if canonical_aligned(item_object) => {
                let mut item_checks = Vec::new();
                let (typed, item_object_ok) = validate_typed_scriptobject(
                    mem,
                    air,
                    item_object,
                    &pins.held_item,
                    "held_item",
                );
                item_checks.extend(typed);
                let item_type = item_object_ok
                    .then(|| mem.read_u64(item_object + HELD_ITEM_TYPE_OFFSET).ok())
                    .flatten();
                let item_type_ptr_ok = item_type.is_some_and(canonical_aligned);
                item_checks.push(Check::new(
                    "phase4a_held_item_type_pointer_sane",
                    item_type_ptr_ok,
                    item_type.map(hex64).unwrap_or_else(|| "unreadable".into()),
                ));
                let item_type_ok = if let Some(item_type) = item_type.filter(|_| item_type_ptr_ok) {
                    let (typed, ok) = validate_typed_scriptobject(
                        mem,
                        air,
                        item_type,
                        &pins.item_type,
                        "item_type",
                    );
                    item_checks.extend(typed);
                    ok
                } else {
                    false
                };

                let item_id = item_type
                    .filter(|_| item_type_ok)
                    .and_then(|v| read_u32(mem, v + layout.item_id_offset()));
                let item_id_ok = item_id.is_some_and(|v| v != 0 && v <= 4095);
                item_checks.push(Check::new(
                    "phase4a_item_id_current_build",
                    item_id_ok,
                    item_id
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unreadable".into()),
                ));

                let is_weapon_raw = item_type
                    .filter(|_| item_type_ok)
                    .and_then(|v| read_u32(mem, v + ITEM_IS_WEAPON_OFFSET));
                let is_weapon_ok = matches!(is_weapon_raw, Some(0 | 1));
                item_checks.push(Check::new(
                    "phase4a_item_weapon_boolean_exact",
                    is_weapon_ok,
                    is_weapon_raw
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unreadable".into()),
                ));

                let name_ptr = item_type
                    .filter(|_| item_type_ok)
                    .and_then(|v| mem.read_u64(v + ITEM_NAME_STRING_OFFSET).ok())
                    .filter(|v| canonical_aligned(*v));
                let item_name = name_ptr
                    .and_then(|ptr| read_runtime_string(mem, RuntimeStringAddress::new(ptr)).ok())
                    .map(|result| result.string)
                    .filter(|name| !name.is_empty());

                held_path_ok = item_object_ok && item_type_ok && item_id_ok && is_weapon_ok;
                held_item_state = if held_path_ok {
                    "held_item"
                } else {
                    "invalid_or_partial"
                }
                .into();
                if let (Some(item_type), Some(item_id), Some(is_weapon_raw)) =
                    (item_type, item_id, is_weapon_raw)
                {
                    held_item = Some(HeldItemSnapshot {
                        object_address: hex64(item_object),
                        item_type_address: hex64(item_type),
                        item_id,
                        is_weapon: is_weapon_raw != 0,
                        item_name_string_address: name_ptr.map(hex64),
                        item_name,
                        status: if held_path_ok {
                            "validated_current_build_held_item"
                        } else {
                            "invalid_or_partial"
                        }
                        .into(),
                        checks: item_checks.into_iter().map(Into::into).collect(),
                    });
                }
            }
            _ => {
                held_item_state = "invalid_or_partial".into();
            }
        }

        match mem.read_u64(handler + HANDLER_ACTIVE_POWER_OFFSET).ok() {
            Some(0) => {
                active_power_state = "idle".into();
                power_path_ok = true;
            }
            Some(power_object) if canonical_aligned(power_object) => {
                let mut power_checks = Vec::new();
                let (typed, power_object_ok) = validate_typed_scriptobject(
                    mem,
                    air,
                    power_object,
                    &pins.power,
                    "active_power",
                );
                power_checks.extend(typed);
                let power_type = power_object_ok
                    .then(|| mem.read_u64(power_object + POWER_TYPE_OFFSET).ok())
                    .flatten();
                let power_type_ptr_ok = power_type.is_some_and(canonical_aligned);
                power_checks.push(Check::new(
                    "phase4a_power_type_pointer_sane",
                    power_type_ptr_ok,
                    power_type.map(hex64).unwrap_or_else(|| "unreadable".into()),
                ));
                let power_type_ok =
                    if let Some(power_type) = power_type.filter(|_| power_type_ptr_ok) {
                        let (typed, ok) = validate_typed_scriptobject(
                            mem,
                            air,
                            power_type,
                            &pins.power_type,
                            "power_type",
                        );
                        power_checks.extend(typed);
                        ok
                    } else {
                        false
                    };

                let cast_index = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_CAST_INDEX_OFFSET))
                    .flatten();
                let power_flags = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_FLAGS_OFFSET))
                    .flatten();
                let active_runtime_fields_ok = cast_index.is_some() && power_flags.is_some();
                power_checks.push(Check::new(
                    "phase4i_active_power_cast_and_gcd_readable",
                    active_runtime_fields_ok,
                    format!("cast_index={cast_index:?} flags={power_flags:?}"),
                ));

                // Current _-P17 timing is frame-based. _-a4u initializes _-45o
                // from floor(simulation_ms / 16), _-K2K from start+CastTime[0],
                // and _-A1h from start + total cast duration + recovery terms.
                // The update loop advances casts at _-K2K and terminates after
                // its final gate when current_frame reaches _-A1h. These are
                // exact threshold relations; semantic phase labels come later.
                let current_frame = simulation_time_ms.map(|ms| (ms - ms % 16) / 16);
                let execution_start_frame = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_START_FRAME_OFFSET))
                    .flatten();
                let next_cast_frame = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_NEXT_CAST_FRAME_OFFSET))
                    .flatten();
                let execution_end_frame = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_END_FRAME_OFFSET))
                    .flatten();
                let timing_markers_ok = execution_start_frame.is_some_and(|v| v != 0)
                    && next_cast_frame
                        .zip(execution_start_frame)
                        .is_some_and(|(next, start)| next >= start)
                    && execution_end_frame
                        .zip(execution_start_frame)
                        .is_some_and(|(end, start)| end == 0 || end >= start)
                    && current_frame
                        .zip(execution_start_frame)
                        .is_some_and(|(current, start)| current >= start);
                let elapsed_frames = timing_markers_ok.then(|| {
                    current_frame
                        .expect("timing current frame")
                        .saturating_sub(execution_start_frame.expect("timing start frame"))
                });
                let frames_until_next_cast = timing_markers_ok.then(|| {
                    next_cast_frame
                        .expect("timing next cast")
                        .saturating_sub(current_frame.expect("timing current frame"))
                });
                let frames_until_execution_end = timing_markers_ok
                    .then(|| execution_end_frame.expect("timing end frame"))
                    .filter(|end| *end != 0)
                    .map(|end| end.saturating_sub(current_frame.expect("timing current frame")));
                power_checks.push(Check::new(
                    "phase4k_active_power_timing_thresholds_current_build",
                    timing_markers_ok,
                    format!(
                        "current={current_frame:?} start={execution_start_frame:?} next_cast={next_cast_frame:?} end={execution_end_frame:?} elapsed={elapsed_frames:?} next_in={frames_until_next_cast:?} end_in={frames_until_execution_end:?}"
                    ),
                ));

                // _-J4P is a per-current-cast fire-complete gate, not a generic
                // hitbox-active flag. Non-final casts can fire and advance _-ME
                // within the same update, resetting _-J4P before a frame-boundary
                // observer sees it. Geometry follows PowerType._-M65/_-p9 exactly:
                // p57[cast] packs (count << 16) | first geometry slot.
                let cast_fire_complete_raw = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_CAST_FIRE_COMPLETE_OFFSET))
                    .flatten();
                let cast_fire_complete = match cast_fire_complete_raw {
                    Some(0) => Some(false),
                    Some(1) => Some(true),
                    _ => None,
                };
                let collision_geometry = power_type
                    .filter(|_| power_type_ok)
                    .zip(cast_index)
                    .and_then(|(power_type, cast_index)| {
                        read_current_cast_collision_geometry(mem, air, power_type, cast_index)
                    });
                let collision_geometry_ok =
                    cast_fire_complete.is_some() && collision_geometry.is_some();
                let (
                    collision_geometry_first_slot,
                    collision_geometry_count,
                    collision_geometry_values,
                ) = collision_geometry
                    .map(|(first, count, values)| (Some(first), Some(count), values))
                    .unwrap_or((None, None, Vec::new()));
                power_checks.push(Check::new(
                    "phase4l_current_cast_fire_gate_and_collision_geometry",
                    collision_geometry_ok,
                    format!(
                        "J4P={cast_fire_complete:?} first={collision_geometry_first_slot:?} count={collision_geometry_count:?} geometry={collision_geometry_values:?}"
                    ),
                ));

                // _-P17._-L28 uses PowerType._-A3W to choose the collision source.
                // The entity-origin family (1/6/8/9/10/14) receives Entity K2V/03N
                // through param4/param5 and mirrors local X by the attack-start b27
                // latch. Path/RangedAoE/Collider (3/5/13) use the authenticated M5t
                // cast/collision origin. Candidate-list families remain explicit
                // unsupported overlays until their anchor/list semantics are proven.
                let collision_target_method = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_u32(mem, v + POWER_TARGET_METHOD_OFFSET));
                let attack_facing_raw = power_object_ok
                    .then(|| read_u32(mem, power_object + ACTIVE_POWER_ATTACK_FACING_LEFT_OFFSET))
                    .flatten();
                let attack_facing_left = match attack_facing_raw {
                    Some(0) => Some(false),
                    Some(1) => Some(true),
                    _ => None,
                };
                let entity_collision_origin =
                    read_entity_collision_origin(mem, air, entity, layout);
                let m5t = power_object_ok
                    .then(|| read_active_power_m5t(mem, air, power_object))
                    .flatten();
                let entity_origin_family =
                    collision_target_method.is_some_and(entity_origin_target_method);
                let m5t_family = collision_target_method.is_some_and(m5t_target_method);
                let collision_world_geometry = if entity_origin_family && collision_geometry_ok {
                    entity_collision_origin.zip(attack_facing_left).and_then(
                        |((_, _, x, y), facing_left)| {
                            build_entity_origin_world_geometry(
                                &collision_geometry_values,
                                x,
                                y,
                                facing_left,
                            )
                        },
                    )
                } else if m5t_family && collision_geometry_ok {
                    m5t.zip(attack_facing_left)
                        .and_then(|((_, x, y), facing_left)| {
                            build_m5t_world_geometry(
                                &collision_geometry_values,
                                collision_target_method.expect("M5t target method"),
                                x,
                                y,
                                facing_left,
                            )
                        })
                } else {
                    None
                };
                let collision_world_ok = collision_world_geometry.is_some();
                let collision_world_status = if collision_world_ok && entity_origin_family {
                    "validated_current_build_entity_origin_world_collision_geometry"
                } else if collision_world_ok && m5t_family {
                    "validated_current_build_m5t_world_collision_geometry"
                } else if collision_target_method.is_some() && !entity_origin_family && !m5t_family
                {
                    "unsupported_anchor_family"
                } else {
                    "unavailable_or_invalid"
                };
                let collision_origin = if entity_origin_family {
                    entity_collision_origin.map(|(_, _, x, y)| (x, y))
                } else if m5t_family {
                    m5t.map(|(_, x, y)| (x, y))
                } else {
                    None
                };
                let (collision_origin_x, collision_origin_y) = collision_origin
                    .map(|(x, y)| (Some(x), Some(y)))
                    .unwrap_or((None, None));
                let collision_world_geometry_values = collision_world_geometry.unwrap_or_default();
                power_checks.push(Check::new(
                    "phase4m_world_collision_anchor_and_geometry",
                    collision_world_ok,
                    format!(
                        "A3W={collision_target_method:?} b27={attack_facing_left:?} entity_origin={entity_collision_origin:?} M5t={m5t:?} selected_origin={collision_origin:?} status={collision_world_status} world={collision_world_geometry_values:?}"
                    ),
                ));

                let initial_cast_origin = power_object_ok
                    .then(|| {
                        read_active_power_point(
                            mem,
                            air,
                            power_object,
                            ACTIVE_POWER_INITIAL_CAST_ORIGIN_POINT_OFFSET,
                        )
                    })
                    .flatten();
                let (initial_cast_origin_x, initial_cast_origin_y) = initial_cast_origin
                    .map(|(_, x, y)| (Some(x), Some(y)))
                    .unwrap_or((None, None));
                let propagation = power_type
                    .filter(|_| power_type_ok)
                    .map(|power_type| read_power_propagation_semantics(mem, power_type));
                let propagation_ok = propagation.is_some_and(power_propagation_semantics_ok);
                power_checks.push(Check::new(
                    "phase4n_active_power_source_target_propagation",
                    propagation_ok,
                    format!("initial={initial_cast_origin:?} semantics={propagation:?}"),
                ));

                let power_id = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_u32(mem, v + POWER_ID_OFFSET));
                let power_id_ok = power_id.is_some_and(|v| v != 0);
                power_checks.push(Check::new(
                    "phase4a_power_id_current_build",
                    power_id_ok,
                    power_id
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unreadable".into()),
                ));
                let source_override_id = handler_ok
                    .then(|| read_u32(mem, handler + HANDLER_SOURCE_POWER_ID_OVERRIDE_OFFSET))
                    .flatten();
                let source_override_bool = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_u32(mem, v + POWER_SOURCE_OVERRIDE_BOOL_OFFSET));
                let source_override_bool_ok = matches!(source_override_bool, Some(0 | 1));
                let mut source_power_id = None;
                let mut source_path_ok = false;
                if source_override_bool_ok {
                    if source_override_bool == Some(1)
                        && source_override_id.is_some_and(|id| id != 0)
                    {
                        source_power_id = source_override_id;
                        source_path_ok = true;
                    } else if let Some(power_type) = power_type.filter(|_| power_type_ok) {
                        match mem.read_u64(power_type + POWER_SOURCE_TYPE_OFFSET).ok() {
                            Some(0) => {
                                source_power_id = Some(0);
                                source_path_ok = true;
                            }
                            Some(source_type) if canonical_aligned(source_type) => {
                                let (typed, typed_ok) = validate_typed_scriptobject(
                                    mem,
                                    air,
                                    source_type,
                                    &pins.power_type,
                                    "source_power_type",
                                );
                                power_checks.extend(typed);
                                let id = typed_ok
                                    .then(|| read_u32(mem, source_type + POWER_ID_OFFSET))
                                    .flatten();
                                if id.is_some_and(|v| v != 0) {
                                    source_power_id = id;
                                    source_path_ok = true;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                power_checks.push(Check::new(
                    "phase4j_active_source_power_id_matches_h53_semantics",
                    source_path_ok,
                    format!(
                        "jr={source_override_bool:?} handler_override={source_override_id:?} source_power_id={source_power_id:?}"
                    ),
                ));

                let damage_a3e = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_f64(mem, v + POWER_DAMAGE_A3E_OFFSET));
                let damage_z2g = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_f64(mem, v + POWER_DAMAGE_Z2G_OFFSET));
                let damage_fallback = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| read_f64(mem, v + POWER_DAMAGE_FALLBACK_OFFSET));
                let damage_scalars_ok = [damage_a3e, damage_z2g, damage_fallback]
                    .into_iter()
                    .all(|v| v.is_some_and(f64::is_finite));
                let cast_damage_value = power_type
                    .filter(|_| power_type_ok)
                    .zip(cast_index)
                    .and_then(|(power_type, cast_index)| {
                        let vector = mem
                            .read_u64(power_type + POWER_DAMAGE_CAST_VECTOR_OFFSET)
                            .ok()?;
                        read_power_damage_cast_value(mem, air, vector, cast_index)
                    });
                let damages = if damage_scalars_ok {
                    match (damage_z2g, damage_a3e, cast_damage_value, damage_fallback) {
                        (Some(z2g), Some(a3e), _, _) if z2g != 0.0 || a3e != 0.0 => Some(true),
                        (Some(_), Some(_), Some(cast), Some(fallback)) => {
                            Some(damage_after_zero_scalars(cast, fallback))
                        }
                        _ => None,
                    }
                } else {
                    None
                };
                let damages_ok = damages.is_some();
                power_checks.push(Check::new(
                    "phase4j_active_power_damages_matches_zJ_semantics",
                    damages_ok,
                    format!(
                        "a3e={damage_a3e:?} z2g={damage_z2g:?} cast={cast_damage_value:?} fallback={damage_fallback:?} damages={damages:?}"
                    ),
                ));

                let hit_parameters = power_type
                    .filter(|_| power_type_ok)
                    .zip(cast_index)
                    .and_then(|(power_type, cast_index)| {
                        read_power_hit_parameters(mem, air, power_type, cast_index)
                    });
                let hit_parameters_ok = hit_parameters.is_some();
                power_checks.push(Check::new(
                    "phase4o_active_power_current_cast_hit_parameters",
                    hit_parameters_ok,
                    format!("cast={cast_index:?} hit_parameters={hit_parameters:?}"),
                ));

                let name_ptr = power_type
                    .filter(|_| power_type_ok)
                    .and_then(|v| mem.read_u64(v + POWER_NAME_STRING_OFFSET).ok())
                    .filter(|v| canonical_aligned(*v));
                let power_name = name_ptr
                    .and_then(|ptr| read_runtime_string(mem, RuntimeStringAddress::new(ptr)).ok())
                    .map(|result| result.string)
                    .filter(|name| !name.is_empty());

                power_path_ok = power_object_ok
                    && power_type_ok
                    && power_id_ok
                    && active_runtime_fields_ok
                    && source_path_ok
                    && damages_ok;
                active_power_state = if power_path_ok {
                    "active"
                } else {
                    "invalid_or_partial"
                }
                .into();
                if let (
                    Some(power_type),
                    Some(power_id),
                    Some(cast_index),
                    Some(power_flags),
                    Some(source_power_id),
                    Some(damages),
                ) = (
                    power_type,
                    power_id,
                    cast_index,
                    power_flags,
                    source_power_id,
                    damages,
                ) {
                    active_power = Some(ActivePowerSnapshot {
                        object_address: hex64(power_object),
                        power_type_address: hex64(power_type),
                        power_id,
                        cast_index,
                        gcd_flag: (power_flags & 2) != 0,
                        source_power_id,
                        damages,
                        hit_parameters_status: if hit_parameters_ok {
                            "validated_current_build_current_cast_hit_parameters"
                        } else {
                            "unavailable_or_invalid"
                        }
                        .into(),
                        hit_parameters,
                        cast_fire_complete,
                        collision_geometry_status: if collision_geometry_ok {
                            "validated_current_build_cast_collision_geometry"
                        } else {
                            "unavailable_or_unsupported"
                        }
                        .into(),
                        collision_geometry_first_slot,
                        collision_geometry_count,
                        collision_geometry: collision_geometry_values,
                        collision_world_status: collision_world_status.into(),
                        collision_target_method,
                        attack_facing_left,
                        collision_origin_x,
                        collision_origin_y,
                        initial_cast_origin_x,
                        initial_cast_origin_y,
                        propagation_status: if propagation_ok {
                            "validated_current_build_power_source_target_propagation"
                        } else {
                            "unavailable_or_invalid"
                        }
                        .into(),
                        use_collision_as_target_pos: propagation
                            .and_then(|v| v.use_collision_as_target_pos),
                        combo_use_target_as_source: propagation
                            .and_then(|v| v.combo_use_target_as_source),
                        combo_use_same_source_pos: propagation
                            .and_then(|v| v.combo_use_same_source_pos),
                        combo_use_same_target_pos_mode: propagation
                            .and_then(|v| v.combo_use_same_target_pos_mode),
                        mirror_impulse_offset: propagation.and_then(|v| v.mirror_impulse_offset),
                        mirror_offset_center: propagation.and_then(|v| v.mirror_offset_center),
                        force_power_facing: propagation.and_then(|v| v.force_power_facing),
                        collision_world_geometry: collision_world_geometry_values,
                        timing_status: if timing_markers_ok {
                            "validated_current_build_power_timing_thresholds"
                        } else {
                            "unavailable_or_preinitialization"
                        }
                        .into(),
                        current_frame: timing_markers_ok.then_some(current_frame).flatten(),
                        execution_start_frame: timing_markers_ok
                            .then_some(execution_start_frame)
                            .flatten(),
                        elapsed_frames,
                        next_cast_frame: timing_markers_ok.then_some(next_cast_frame).flatten(),
                        frames_until_next_cast,
                        execution_end_frame: timing_markers_ok
                            .then_some(execution_end_frame)
                            .flatten(),
                        frames_until_execution_end,
                        power_name_string_address: name_ptr.map(hex64),
                        power_name,
                        status: if power_path_ok {
                            "validated_current_build_active_power"
                        } else {
                            "invalid_or_partial"
                        }
                        .into(),
                        checks: power_checks.into_iter().map(Into::into).collect(),
                    });
                }
            }
            _ => {
                active_power_state = "invalid_or_partial".into();
            }
        }

        let (bg_state, bg_vector, bg_powers, bg_checks) =
            capture_background_powers(mem, air, entity, handler, pins, layout);
        background_power_state = bg_state;
        background_power_vector_address = bg_vector;
        background_powers = bg_powers;
        checks.extend(bg_checks);
    }

    let ok = handler_ok && held_path_ok && power_path_ok;
    EntityCombatSnapshot {
        entity_address: hex64(entity),
        handler_address: handler.filter(|_| handler_ok).map(hex64),
        held_item_state,
        held_item,
        active_power_state,
        active_power,
        background_power_state,
        background_power_vector_address,
        background_powers,
        status: if ok {
            "validated_current_build_combat_state"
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

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0200_0000;
    const HEAP: u64 = 0x0000_4000_0000_0000;

    fn pin(qname: &str, traits: u64, size: u32) -> CombatTypePin {
        CombatTypePin {
            qname: qname.into(),
            traits_address: traits,
            instance_size: size,
        }
    }

    fn pins() -> CombatTypePins {
        CombatTypePins {
            handler: pin("_-F5q", HEAP + 0x10000, 0x150),
            power: pin("_-P17", HEAP + 0x11000, 0x178),
            power_type: pin("PowerType", HEAP + 0x12000, 0x5B8),
            held_item: pin("_-s2m", HEAP + 0x13000, 0x68),
            item_type: pin("ItemType", HEAP + 0x14000, 0x280),
        }
    }

    fn write_typed(mem: &mut FakeLiveMemory, object: u64, vtable: u64, traits: u64) {
        mem.write_u64(object, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        mem.write_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, vtable);
        mem.write_u64(vtable + AVM_VTABLE_TRAITS_OFFSET, traits);
    }

    #[test]
    fn validates_idle_unarmed_combat_state() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let pins = pins();
        let entity = HEAP + 0x1000;
        let handler = HEAP + 0x3000;
        write_typed(&mut m, handler, HEAP + 0x4000, pins.handler.traits_address);
        m.write_u64(entity + ENTITY_POWER_HANDLER_OFFSET, handler);
        m.write_u64(handler + HANDLER_HELD_ITEM_OFFSET, 0);
        m.write_u64(handler + HANDLER_ACTIVE_POWER_OFFSET, 0);
        let s = capture_entity_combat(&mut m, &air, entity, None, &pins);
        assert_eq!(s.status, "validated_current_build_combat_state");
        assert_eq!(s.held_item_state, "unarmed");
        assert_eq!(s.active_power_state, "idle");
    }

    #[test]
    fn validates_held_weapon_and_active_power_ids() {
        for layout in [
            &LEGACY_ENTITY_LAYOUT,
            &crate::live::runtime::entity_layout::ENTITY_LAYOUT_25942757,
        ] {
            let mut m = FakeLiveMemory::new(4 << 20);
            m.add_rx(AIR_BASE, AIR_SIZE);
            m.add_rw(HEAP, 0x20_0000);
            let air = ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            };
            let pins = pins();
            let entity = HEAP + 0x1000;
            let handler = HEAP + 0x3000;
            let held = HEAP + 0x5000;
            let item_type = HEAP + 0x7000;
            let power = HEAP + 0x9000;
            let power_type = HEAP + 0xB000;
            let source_power_type = HEAP + 0xD000;
            let item_name = HEAP + 0x16000;
            let item_name_data = HEAP + 0x17000;
            let power_name = HEAP + 0x18000;
            let power_name_data = HEAP + 0x19000;
            write_typed(&mut m, handler, HEAP + 0x4000, pins.handler.traits_address);
            write_typed(&mut m, held, HEAP + 0x6000, pins.held_item.traits_address);
            write_typed(
                &mut m,
                item_type,
                HEAP + 0x8000,
                pins.item_type.traits_address,
            );
            write_typed(&mut m, power, HEAP + 0xA000, pins.power.traits_address);
            write_typed(
                &mut m,
                power_type,
                HEAP + 0xC000,
                pins.power_type.traits_address,
            );
            write_typed(
                &mut m,
                source_power_type,
                HEAP + 0xE000,
                pins.power_type.traits_address,
            );
            m.write_u64(entity + ENTITY_POWER_HANDLER_OFFSET, handler);
            m.write_u64(handler + HANDLER_HELD_ITEM_OFFSET, held);
            m.write_u64(held + HELD_ITEM_TYPE_OFFSET, item_type);
            m.write_u32(item_type + layout.item_id_offset(), 103);
            m.write_u32(item_type + ITEM_IS_WEAPON_OFFSET, 1);
            m.write_u64(item_type + ITEM_NAME_STRING_OFFSET, item_name);
            m.write_u64(item_name + 0x10, item_name_data);
            m.write_u32(item_name + 0x20, 5);
            m.write_u32(item_name + 0x24, 0);
            m.write(item_name_data, b"Sword");
            m.write_u64(handler + HANDLER_ACTIVE_POWER_OFFSET, power);
            m.write_u64(power + POWER_TYPE_OFFSET, power_type);
            m.write_u32(power_type + POWER_ID_OFFSET, 777);
            m.write_u32(power_type + POWER_SOURCE_OVERRIDE_BOOL_OFFSET, 0);
            m.write_u64(power_type + POWER_SOURCE_TYPE_OFFSET, source_power_type);
            m.write_u32(source_power_type + POWER_ID_OFFSET, 123);
            m.write_u64(power_type + POWER_DAMAGE_A3E_OFFSET, 1.0f64.to_bits());
            m.write_u64(power_type + POWER_DAMAGE_Z2G_OFFSET, 0.0f64.to_bits());
            m.write_u64(power_type + POWER_DAMAGE_FALLBACK_OFFSET, 0.0f64.to_bits());
            m.write_u64(power_type + POWER_DAMAGE_CAST_VECTOR_OFFSET, 0);
            m.write_u64(power_type + POWER_NAME_STRING_OFFSET, power_name);
            m.write_u64(power_name + 0x10, power_name_data);
            m.write_u32(power_name + 0x20, 9);
            m.write_u32(power_name + 0x24, 0);
            m.write(power_name_data, b"SwordSide");
            m.write_u32(power + ACTIVE_POWER_START_FRAME_OFFSET, 100);
            m.write_u32(power + ACTIVE_POWER_NEXT_CAST_FRAME_OFFSET, 105);
            m.write_u32(power + ACTIVE_POWER_END_FRAME_OFFSET, 120);
            let s = capture_entity_combat_with_layout(
                &mut m,
                &air,
                entity,
                Some(103 * 16),
                &pins,
                layout,
            );
            assert_eq!(s.status, "validated_current_build_combat_state");
            assert_eq!(s.held_item.as_ref().unwrap().item_id, 103);
            assert!(s.held_item.as_ref().unwrap().is_weapon);
            assert_eq!(
                s.held_item.as_ref().unwrap().item_name.as_deref(),
                Some("Sword")
            );
            assert_eq!(s.active_power.as_ref().unwrap().power_id, 777);
            assert_eq!(s.active_power.as_ref().unwrap().source_power_id, 123);
            assert!(s.active_power.as_ref().unwrap().damages);
            let timing = s.active_power.as_ref().unwrap();
            assert_eq!(
                timing.timing_status,
                "validated_current_build_power_timing_thresholds"
            );
            assert_eq!(timing.current_frame, Some(103));
            assert_eq!(timing.execution_start_frame, Some(100));
            assert_eq!(timing.elapsed_frames, Some(3));
            assert_eq!(timing.next_cast_frame, Some(105));
            assert_eq!(timing.frames_until_next_cast, Some(2));
            assert_eq!(timing.execution_end_frame, Some(120));
            assert_eq!(timing.frames_until_execution_end, Some(17));
            assert_eq!(
                s.active_power.as_ref().unwrap().power_name.as_deref(),
                Some("SwordSide")
            );
        }
    }

    #[test]
    fn damage_cast_vector_out_of_range_uses_scalar_fallback_path() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let vector = HEAP + 0x1A000;
        let backing = HEAP + 0x1B000;
        let secret = 0x1234_5678u32;
        m.write_u64(vector, AIR_BASE + CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA);
        m.write_u64(vector + NUMBER_VECTOR_BACKING_OFFSET, backing);
        m.write_u32(vector + NUMBER_VECTOR_LENGTH_OFFSET, 1);
        m.write_u32(backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET, secret ^ 1);
        m.write_u64(
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET,
            123.0f64.to_bits(),
        );
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, secret);

        assert_eq!(
            read_power_damage_cast_value(&mut m, &air, vector, 0),
            Some(PowerDamageCastValue::InRange(123.0))
        );
        assert_eq!(
            read_power_damage_cast_value(&mut m, &air, vector, 7),
            Some(PowerDamageCastValue::OutOfRange)
        );
    }

    #[test]
    fn damage_cast_vector_accepts_current_build_groundpound_length() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let vector = HEAP + 0x1C000;
        let backing = HEAP + 0x1D000;
        let secret = 0x2DAC_71EAu32;
        let len = 355u32;
        m.write_u64(vector, AIR_BASE + CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA);
        m.write_u64(vector + NUMBER_VECTOR_BACKING_OFFSET, backing);
        m.write_u32(vector + NUMBER_VECTOR_LENGTH_OFFSET, len);
        m.write_u32(backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET, secret ^ len);
        m.write_u64(
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET,
            17.0f64.to_bits(),
        );
        m.write_u64(
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 6 * 8,
            17.0f64.to_bits(),
        );
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, secret);

        assert_eq!(
            read_power_damage_cast_value(&mut m, &air, vector, 6),
            Some(PowerDamageCastValue::InRange(17.0))
        );
        assert_eq!(
            read_power_damage_cast_value(&mut m, &air, vector, 999),
            Some(PowerDamageCastValue::OutOfRange)
        );
    }

    #[test]
    fn phase4o_optional_post_hit_multiplier_preserves_as3_nan_as_unset() {
        assert_eq!(authored_optional_number(f64::NAN), Some(None));
        assert_eq!(authored_optional_number(1.25), Some(Some(1.25)));
        assert_eq!(authored_optional_number(f64::INFINITY), None);
        assert_eq!(authored_optional_number(f64::NEG_INFINITY), None);
    }

    #[test]
    fn damage_predicate_matches_pinned_zj_branch_semantics() {
        assert!(!damage_after_zero_scalars(
            PowerDamageCastValue::NoVector,
            99.0
        ));
        assert!(!damage_after_zero_scalars(
            PowerDamageCastValue::InRange(0.0),
            99.0
        ));
        assert!(damage_after_zero_scalars(
            PowerDamageCastValue::InRange(1.0),
            0.0
        ));
        assert!(!damage_after_zero_scalars(
            PowerDamageCastValue::OutOfRange,
            0.0
        ));
        assert!(damage_after_zero_scalars(
            PowerDamageCastValue::OutOfRange,
            5.0
        ));
    }

    fn write_int_vector(
        mem: &mut FakeLiveMemory,
        vector: u64,
        backing: u64,
        values: &[i32],
        secret: u32,
    ) {
        mem.write_u64(vector, AIR_BASE + CURRENT_INT_VECTOR_CPP_VTABLE_RVA);
        mem.write_u64(vector + NUMBER_VECTOR_BACKING_OFFSET, backing);
        mem.write_u32(vector + NUMBER_VECTOR_LENGTH_OFFSET, values.len() as u32);
        mem.write_u32(backing, secret ^ values.len() as u32);
        for (index, value) in values.iter().enumerate() {
            mem.write_u32(backing + 4 + index as u64 * 4, *value as u32);
        }
    }

    #[test]
    fn collision_geometry_without_remap_uses_cast_index() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let power_type = HEAP + 0x20000;
        let secret = 0x41A2_55C3;
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, secret);
        m.write_u64(power_type + POWER_GEOMETRY_REMAP_ARRAY_OFFSET, 0);

        let vectors = [
            (
                POWER_AOE_RADIUS_Y_VECTOR_OFFSET,
                HEAP + 0x21000,
                HEAP + 0x22000,
                [31, 32, 33],
            ),
            (
                POWER_AOE_RADIUS_X_VECTOR_OFFSET,
                HEAP + 0x23000,
                HEAP + 0x24000,
                [41, 42, 43],
            ),
            (
                POWER_CENTER_OFFSET_Y_VECTOR_OFFSET,
                HEAP + 0x25000,
                HEAP + 0x26000,
                [-1, -2, -3],
            ),
            (
                POWER_CENTER_OFFSET_X_VECTOR_OFFSET,
                HEAP + 0x27000,
                HEAP + 0x28000,
                [71, 72, 73],
            ),
        ];
        for (offset, vector, backing, values) in vectors {
            m.write_u64(power_type + offset, vector);
            write_int_vector(&mut m, vector, backing, &values, secret);
        }

        let (first, count, geometry) =
            read_current_cast_collision_geometry(&mut m, &air, power_type, 1).unwrap();
        assert_eq!((first, count), (1, 1));
        assert_eq!(geometry.len(), 1);
        let g = &geometry[0];
        assert_eq!(g.geometry_slot, 1);
        assert_eq!((g.center_offset_x, g.center_offset_y), (72, -2));
        assert_eq!((g.radius_x, g.radius_y), (42, 32));
    }

    #[test]
    fn collision_geometry_decodes_dense_p57_intptr_atom_remap() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let power_type = HEAP + 0x30000;
        let remap = HEAP + 0x31000;
        let remap_data = HEAP + 0x32000;
        let secret = 0x725A_D19C;
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, secret);
        m.write_u64(power_type + POWER_GEOMETRY_REMAP_ARRAY_OFFSET, remap);
        m.write_u64(remap, AIR_BASE + CURRENT_ARRAY_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(remap + ARRAY_DENSE_DATA_OFFSET, remap_data);
        m.write_u32(remap + ARRAY_DENSE_LENGTH_OFFSET, 2);
        m.write_u32(remap + ARRAY_DENSE_START_OFFSET, 0);
        m.write_u32(remap + ARRAY_DENSE_USED_OFFSET, 2);
        m.write_u32(remap + ARRAY_LOGICAL_LENGTH_OFFSET, 2);
        m.write_u32(remap_data + ARRAY_TRACED_LIST_COOKIE_OFFSET, secret ^ 2);
        let packed = 0x0002_0000u64;
        let atom = (packed << 3) | AVM_ATOM_INTPTR_TAG;
        m.write_u64(remap_data + ARRAY_TRACED_LIST_ENTRIES_OFFSET, atom);
        m.write_u64(remap_data + ARRAY_TRACED_LIST_ENTRIES_OFFSET + 8, atom);

        let vectors = [
            (
                POWER_AOE_RADIUS_Y_VECTOR_OFFSET,
                HEAP + 0x33000,
                HEAP + 0x34000,
                [37, 36],
            ),
            (
                POWER_AOE_RADIUS_X_VECTOR_OFFSET,
                HEAP + 0x35000,
                HEAP + 0x36000,
                [22, 37],
            ),
            (
                POWER_CENTER_OFFSET_Y_VECTOR_OFFSET,
                HEAP + 0x37000,
                HEAP + 0x38000,
                [-8, -29],
            ),
            (
                POWER_CENTER_OFFSET_X_VECTOR_OFFSET,
                HEAP + 0x39000,
                HEAP + 0x3A000,
                [51, 74],
            ),
        ];
        for (offset, vector, backing, values) in vectors {
            m.write_u64(power_type + offset, vector);
            write_int_vector(&mut m, vector, backing, &values, secret);
        }

        let (first, count, geometry) =
            read_current_cast_collision_geometry(&mut m, &air, power_type, 1).unwrap();
        assert_eq!((first, count), (0, 2));
        assert_eq!(geometry.len(), 2);
        assert_eq!(
            (
                geometry[0].geometry_slot,
                geometry[0].center_offset_x,
                geometry[0].center_offset_y,
                geometry[0].radius_x,
                geometry[0].radius_y,
            ),
            (0, 51, -8, 22, 37)
        );
        assert_eq!(
            (
                geometry[1].geometry_slot,
                geometry[1].center_offset_x,
                geometry[1].center_offset_y,
                geometry[1].radius_x,
                geometry[1].radius_y,
            ),
            (1, 74, -29, 37, 36)
        );
    }

    #[test]
    fn collision_geometry_rejects_bad_p57_cookie() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let power_type = HEAP + 0x3B000;
        let remap = HEAP + 0x3C000;
        let remap_data = HEAP + 0x3D000;
        let secret = 0x51C8_09F2;
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, secret);
        m.write_u64(power_type + POWER_GEOMETRY_REMAP_ARRAY_OFFSET, remap);
        m.write_u64(remap, AIR_BASE + CURRENT_ARRAY_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(remap + ARRAY_DENSE_DATA_OFFSET, remap_data);
        m.write_u32(remap + ARRAY_DENSE_LENGTH_OFFSET, 1);
        m.write_u32(remap + ARRAY_DENSE_START_OFFSET, 0);
        m.write_u32(remap + ARRAY_DENSE_USED_OFFSET, 1);
        m.write_u32(remap + ARRAY_LOGICAL_LENGTH_OFFSET, 1);
        m.write_u32(remap_data + ARRAY_TRACED_LIST_COOKIE_OFFSET, secret ^ 2);
        m.write_u64(
            remap_data + ARRAY_TRACED_LIST_ENTRIES_OFFSET,
            (0x0001_0000u64 << 3) | AVM_ATOM_INTPTR_TAG,
        );
        assert!(read_cast_geometry_span(&mut m, &air, power_type, 0).is_none());
    }

    #[test]
    fn phase4m_m5t_world_geometry_matches_l28_families() {
        let local = vec![
            PowerCollisionGeometrySnapshot {
                geometry_slot: 0,
                center_offset_x: -299,
                center_offset_y: -207,
                radius_x: 55,
                radius_y: 41,
            },
            PowerCollisionGeometrySnapshot {
                geometry_slot: 1,
                center_offset_x: -250,
                center_offset_y: -150,
                radius_x: 20,
                radius_y: 30,
            },
        ];

        let path = build_m5t_world_geometry(&local[..1], 3, 388.956, -30.0, false)
            .expect("Path world geometry");
        assert_eq!(path.len(), 1);
        assert!((path[0].world_center_x - 388.956).abs() < 1e-9);
        assert!((path[0].world_center_y + 30.0).abs() < 1e-9);

        let ranged = build_m5t_world_geometry(&local[..1], 5, 388.956, -30.0, false)
            .expect("RangedAoE world geometry");
        assert_eq!(ranged.len(), 1);
        assert!((ranged[0].world_center_x - 89.956).abs() < 1e-9);
        assert!((ranged[0].world_center_y + 237.0).abs() < 1e-9);
        assert_eq!((ranged[0].radius_x, ranged[0].radius_y), (55, 41));

        let ranged_left = build_m5t_world_geometry(&local[..1], 5, 388.956, -30.0, true)
            .expect("left RangedAoE world geometry");
        assert!((ranged_left[0].world_center_x - 687.956).abs() < 1e-9);
        assert!((ranged_left[0].world_center_y + 237.0).abs() < 1e-9);

        let collider = build_m5t_world_geometry(&local, 13, 388.956, -30.0, false)
            .expect("Collider world geometry");
        assert_eq!(collider.len(), 1, "first collider slot is anchor-only");
        assert_eq!(collider[0].geometry_slot, 1);
        assert!((collider[0].world_center_x - 437.956).abs() < 1e-9);
        assert!((collider[0].world_center_y - 27.0).abs() < 1e-9);
    }

    #[test]
    fn phase4m_m5t_target_family_is_exact() {
        for method in [3, 5, 13] {
            assert!(m5t_target_method(method), "method {method}");
        }
        for method in [0, 1, 2, 4, 6, 7, 8, 9, 10, 11, 12, 14, 15] {
            assert!(!m5t_target_method(method), "method {method}");
        }
    }

    #[test]
    fn phase4m_entity_origin_family_is_exact() {
        for method in [1, 6, 8, 9, 10, 14] {
            assert!(entity_origin_target_method(method), "method {method}");
        }
        for method in [0, 2, 3, 4, 5, 7, 11, 12, 13, 15] {
            assert!(!entity_origin_target_method(method), "method {method}");
        }
    }

    #[test]
    fn phase4m_world_geometry_uses_attack_facing_latch() {
        let local = vec![PowerCollisionGeometrySnapshot {
            geometry_slot: 2,
            center_offset_x: 76,
            center_offset_y: 4,
            radius_x: 45,
            radius_y: 33,
        }];
        let right = build_entity_origin_world_geometry(&local, 295.856_831_488, 318.99, false)
            .expect("right-facing world geometry");
        let left = build_entity_origin_world_geometry(&local, 295.856_831_488, 318.99, true)
            .expect("left-facing world geometry");
        assert_eq!(right.len(), 1);
        assert_eq!(left.len(), 1);
        assert!((right[0].world_center_x - 371.856_831_488).abs() < 1e-9);
        assert!((left[0].world_center_x - 219.856_831_488).abs() < 1e-9);
        assert!((right[0].world_center_y - 322.99).abs() < 1e-9);
        assert!((left[0].world_center_y - 322.99).abs() < 1e-9);
        assert_eq!((right[0].radius_x, right[0].radius_y), (45, 33));
        assert_eq!((left[0].radius_x, left[0].radius_y), (45, 33));
    }

    #[test]
    fn phase4n_reads_current_power_source_target_propagation_fields() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rw(HEAP, 0x20_0000);
        let power_type = HEAP + 0x41000;
        m.write_u32(power_type + POWER_USE_COLLISION_AS_TARGET_POS_OFFSET, 1);
        m.write_u32(power_type + POWER_COMBO_USE_TARGET_AS_SOURCE_OFFSET, 1);
        m.write_u32(power_type + POWER_COMBO_USE_SAME_SOURCE_POS_OFFSET, 0);
        m.write_u32(power_type + POWER_COMBO_USE_SAME_TARGET_POS_OFFSET, 4);
        m.write_u32(power_type + POWER_MIRROR_IMPULSE_OFFSET, 1);
        m.write_u32(
            power_type + POWER_MIRROR_OFFSET_CENTER_OFFSET,
            (-17i32) as u32,
        );
        m.write_u32(power_type + POWER_FORCE_POWER_FACING_OFFSET, (-1i32) as u32);

        let semantics = read_power_propagation_semantics(&mut m, power_type);
        assert!(power_propagation_semantics_ok(semantics));
        assert_eq!(semantics.use_collision_as_target_pos, Some(true));
        assert_eq!(semantics.combo_use_target_as_source, Some(true));
        assert_eq!(semantics.combo_use_same_source_pos, Some(false));
        assert_eq!(semantics.combo_use_same_target_pos_mode, Some(4));
        assert_eq!(semantics.mirror_impulse_offset, Some(true));
        assert_eq!(semantics.mirror_offset_center, Some(-17));
        assert_eq!(semantics.force_power_facing, Some(-1));

        m.write_u32(power_type + POWER_COMBO_USE_SAME_TARGET_POS_OFFSET, 5);
        let invalid = read_power_propagation_semantics(&mut m, power_type);
        assert_eq!(invalid.combo_use_same_target_pos_mode, None);
        assert!(!power_propagation_semantics_ok(invalid));
    }

    #[test]
    fn rejects_wrong_handler_traits() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let pins = pins();
        let entity = HEAP + 0x1000;
        let handler = HEAP + 0x3000;
        write_typed(&mut m, handler, HEAP + 0x4000, HEAP + 0xDEAD0);
        m.write_u64(entity + ENTITY_POWER_HANDLER_OFFSET, handler);
        let s = capture_entity_combat(&mut m, &air, entity, None, &pins);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.handler_address.is_none());
    }
}
