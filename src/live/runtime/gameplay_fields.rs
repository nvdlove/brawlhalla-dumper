//! Phase 3E current-build gameplay field decoding.
//!
//! This module consumes already-validated Phase 3D Entity/Camera roots and
//! reads only exact-build fields whose semantics were re-established from the
//! runtime-extracted ABC plus live memory. Historical aliases are deliberately
//! not accepted.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::instances::{CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA};
use crate::live::runtime::object_vector::CURRENT_VECTOR_SMASH_SECRET_RVA;
use crate::live::runtime::probe::{Check, ModuleBounds};
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_TEAM_ID_OFFSET: u64 = 0x1C4; // _-G1h
#[allow(dead_code)]
pub const ENTITY_POSITION_X_REGISTER_OFFSET: u64 = 0x208; // _-J13
#[allow(dead_code)]
pub const ENTITY_ENTITY_ID_OFFSET: u64 = 0x264; // _-z25
#[allow(dead_code)]
pub const ENTITY_POSITION_Y_REGISTER_OFFSET: u64 = 0x080; // _-e2n
#[allow(dead_code)]
pub const ENTITY_POSITION_STORE_OFFSET: u64 = 0x3E0; // _-N3m
#[allow(dead_code)]
pub const ENTITY_DAMAGE_OFFSET: u64 = 0x5D8; // _-U4c

pub const POSITION_STORE_NUMBER_VECTOR_OFFSET: u64 = 0x20;
pub const NUMBER_VECTOR_BACKING_OFFSET: u64 = 0x38;
pub const NUMBER_VECTOR_LENGTH_OFFSET: u64 = 0x48;
pub const NUMBER_VECTOR_BACKING_COOKIE_OFFSET: u64 = 0x00;
pub const NUMBER_VECTOR_BACKING_VALUES_OFFSET: u64 = 0x08;
pub const EXPECTED_POSITION_REGISTER_COUNT: u32 = 32;
pub const CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA: u64 = 0xD657B0;

pub const CAMERA_TRACKED_BOUNDS_OFFSET: u64 = 0x40; // _-kI
pub const CAMERA_SHAKE_OFFSET: u64 = 0x48; // _-E5g
pub const CAMERA_TARGET_BOUNDS_OFFSET: u64 = 0x50; // _-V3x
pub const CAMERA_CURRENT_BOUNDS_OFFSET: u64 = 0x68; // _-m3k
pub const CAMERA_LEVEL_BOUNDS_OFFSET: u64 = 0x78; // _-4A
pub const CAMERA_SCREEN_WIDTH_OFFSET: u64 = 0x98; // _-X3j
pub const CAMERA_SCREEN_HEIGHT_OFFSET: u64 = 0xA8; // _-K2A
pub const CURRENT_RECTANGLE_CPP_VTABLE_RVA: u64 = 0xED9D68;
pub const CURRENT_POINT_CPP_VTABLE_RVA: u64 = 0xEDF4D8;

#[derive(Debug, Clone, Serialize)]
pub struct PositionSnapshot {
    pub store_address: String,
    pub number_vector_address: String,
    pub backing_address: String,
    pub x_register: u32,
    pub y_register: u32,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityGameplaySnapshot {
    pub object_address: String,
    pub status: String,
    pub entity_id: Option<u32>,
    pub team_id: Option<u32>,
    pub damage: Option<f64>,
    pub position: Option<PositionSnapshot>,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PointSnapshot {
    pub object_address: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RectangleSnapshot {
    pub object_address: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl RectangleSnapshot {
    fn right(&self) -> f64 {
        self.x + self.width
    }

    fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CameraGameplaySnapshot {
    pub status: String,
    pub screen_width: Option<f64>,
    pub screen_height: Option<f64>,
    pub world_to_screen_scale: Option<f64>,
    pub shake_offset: Option<PointSnapshot>,
    pub tracked_entity_bounds: Option<RectangleSnapshot>,
    pub target_bounds: Option<RectangleSnapshot>,
    pub current_bounds: Option<RectangleSnapshot>,
    pub level_bounds: Option<RectangleSnapshot>,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScreenProjectionSnapshot {
    pub object_address: String,
    pub entity_id: Option<u32>,
    pub world_x: f64,
    pub world_y: f64,
    pub screen_x: f64,
    pub screen_y: f64,
    pub in_viewport: bool,
}

pub fn project_entity_to_screen(
    entity: &EntityGameplaySnapshot,
    camera: &CameraGameplaySnapshot,
) -> Option<ScreenProjectionSnapshot> {
    let position = entity.position.as_ref()?;
    let current = camera.current_bounds.as_ref()?;
    let shake = camera.shake_offset.as_ref()?;
    let scale = camera.world_to_screen_scale?;
    let screen_width = camera.screen_width?;
    let screen_height = camera.screen_height?;
    let screen_x = (position.x - current.x) * scale + shake.x;
    let screen_y = (position.y - current.y) * scale + shake.y;
    if !screen_x.is_finite() || !screen_y.is_finite() {
        return None;
    }
    Some(ScreenProjectionSnapshot {
        object_address: entity.object_address.clone(),
        entity_id: entity.entity_id,
        world_x: position.x,
        world_y: position.y,
        screen_x,
        screen_y,
        in_viewport: screen_x >= 0.0
            && screen_x <= screen_width
            && screen_y >= 0.0
            && screen_y <= screen_height,
    })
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

fn canonical_aligned(address: u64) -> bool {
    address != 0 && address <= 0x7FFF_FFFF_FFFF && address.is_multiple_of(8)
}

#[allow(dead_code)]
pub fn capture_entity_gameplay(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: u64,
    entity_instance_size: u32,
) -> EntityGameplaySnapshot {
    capture_entity_gameplay_with_layout(
        mem,
        air,
        object,
        entity_instance_size,
        &LEGACY_ENTITY_LAYOUT,
    )
}

pub fn capture_entity_gameplay_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: u64,
    entity_instance_size: u32,
    layout: &EntityLayout,
) -> EntityGameplaySnapshot {
    let mut checks = Vec::new();
    let span_ok =
        canonical_aligned(object) && mem.is_readable_span(object, entity_instance_size as usize);
    checks.push(Check::new(
        "phase3e_entity_span_readable",
        span_ok,
        format!("{}..+0x{entity_instance_size:X}", hex64(object)),
    ));

    let expected_script_vptr = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_script_vptr = if span_ok {
        mem.read_u64(object).ok()
    } else {
        None
    };
    let entity_native_ok = expected_script_vptr == observed_script_vptr;
    checks.push(Check::new(
        "phase3e_entity_native_scriptobject_vptr_exact",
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

    let entity_id = span_ok
        .then(|| read_u32(mem, object + layout.entity_id))
        .flatten();
    let entity_id_ok = entity_id.is_some_and(|v| v != 0);
    checks.push(Check::new(
        "phase3e_entity_id_current_build",
        entity_id_ok,
        entity_id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let team_id = span_ok
        .then(|| read_u32(mem, object + layout.team_id))
        .flatten();
    checks.push(Check::new(
        "phase3e_team_id_current_build_readable",
        team_id.is_some(),
        team_id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let damage = span_ok
        .then(|| read_f64(mem, object + layout.damage))
        .flatten()
        .filter(|v| v.is_finite());
    let damage_ok = damage.is_some_and(|v| (0.0..=10_000.0).contains(&v));
    checks.push(Check::new(
        "phase3e_damage_finite_sane",
        damage_ok,
        damage
            .map(|v| format!("{v:.6}"))
            .unwrap_or_else(|| "unreadable_or_nonfinite".into()),
    ));

    let x_register = span_ok
        .then(|| read_u32(mem, object + layout.position_x_register))
        .flatten();
    let y_register = span_ok
        .then(|| read_u32(mem, object + layout.position_y_register))
        .flatten();
    let registers_ok = x_register.zip(y_register).is_some_and(|(x, y)| {
        x < EXPECTED_POSITION_REGISTER_COUNT && y < EXPECTED_POSITION_REGISTER_COUNT && x != y
    });
    checks.push(Check::new(
        "phase3e_position_register_indices_bounded",
        registers_ok,
        format!(
            "x={} y={} bound={EXPECTED_POSITION_REGISTER_COUNT}",
            x_register
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            y_register
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let store = if span_ok {
        mem.read_u64(object + layout.position_store).ok()
    } else {
        None
    };
    let store_ok = store.is_some_and(|v| canonical_aligned(v) && mem.is_readable_span(v, 0x28));
    checks.push(Check::new(
        "phase3e_position_store_readable",
        store_ok,
        store.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let observed_store_native = store
        .filter(|_| store_ok)
        .and_then(|v| mem.read_u64(v).ok());
    let store_native_ok = observed_store_native == expected_script_vptr;
    checks.push(Check::new(
        "phase3e_position_store_native_scriptobject_vptr_exact",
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
        "phase3e_number_vector_readable",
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
        "phase3e_number_vector_native_vptr_exact_current_build",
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
        "phase3e_number_vector_length_exact",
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
        "phase3e_number_vector_backing_readable",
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
        .is_some_and(|((s, c), len)| c == (s ^ len));
    checks.push(Check::new(
        "phase3e_number_vector_smash_cookie_matches_length",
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

    let coordinates = match (backing, x_register, y_register) {
        (Some(backing), Some(xi), Some(yi))
            if backing_ok && registers_ok && vector_len_ok && cookie_ok =>
        {
            let x = read_f64(
                mem,
                backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(xi) * 8,
            );
            let y = read_f64(
                mem,
                backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + u64::from(yi) * 8,
            );
            x.zip(y).filter(|(x, y)| x.is_finite() && y.is_finite())
        }
        _ => None,
    };
    checks.push(Check::new(
        "phase3e_position_xy_finite",
        coordinates.is_some(),
        coordinates
            .map(|(x, y)| format!("x={x:.6} y={y:.6}"))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let position = match (
        store,
        number_vector,
        backing,
        x_register,
        y_register,
        coordinates,
    ) {
        (Some(store), Some(vector), Some(backing), Some(xr), Some(yr), Some((x, y)))
            if store_ok
                && store_native_ok
                && vector_span_ok
                && vector_native_ok
                && vector_len_ok
                && backing_ok
                && cookie_ok =>
        {
            Some(PositionSnapshot {
                store_address: hex64(store),
                number_vector_address: hex64(vector),
                backing_address: hex64(backing),
                x_register: xr,
                y_register: yr,
                x,
                y,
            })
        }
        _ => None,
    };

    let ok = span_ok
        && entity_native_ok
        && entity_id_ok
        && team_id.is_some()
        && damage_ok
        && position.is_some();

    EntityGameplaySnapshot {
        object_address: hex64(object),
        status: if ok {
            "validated_current_build_gameplay_fields"
        } else {
            "invalid_or_partial"
        }
        .into(),
        entity_id,
        team_id,
        damage,
        position,
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

fn read_point(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: Option<u64>,
    label: &str,
) -> (Option<PointSnapshot>, Vec<Check>, bool) {
    let mut checks = Vec::new();
    let ptr_ok = object.is_some_and(canonical_aligned);
    checks.push(Check::new(
        &format!("phase3f_camera_{label}_pointer_sane"),
        ptr_ok,
        object
            .map(hex64)
            .unwrap_or_else(|| "null_or_unreadable".into()),
    ));
    let span_ok = object.is_some_and(|v| ptr_ok && mem.is_readable_span(v, 0x30));
    checks.push(Check::new(
        &format!("phase3f_camera_{label}_point_span_readable"),
        span_ok,
        object
            .map(|v| format!("{}..+0x30", hex64(v)))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let expected_native = air.base.checked_add(CURRENT_POINT_CPP_VTABLE_RVA);
    let observed_native = object
        .filter(|_| span_ok)
        .and_then(|v| mem.read_u64(v).ok());
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        &format!("phase3f_camera_{label}_point_native_vptr_exact"),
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

    let values = object.filter(|_| span_ok && native_ok).and_then(|v| {
        let x = read_f64(mem, v + 0x20)?;
        let y = read_f64(mem, v + 0x28)?;
        Some((x, y))
    });
    let values_ok = values.is_some_and(|(x, y)| x.is_finite() && y.is_finite());
    checks.push(Check::new(
        &format!("phase3f_camera_{label}_point_values_finite"),
        values_ok,
        values
            .map(|(x, y)| format!("x={x:.6} y={y:.6}"))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let snapshot = match (object, values) {
        (Some(object), Some((x, y))) if values_ok => Some(PointSnapshot {
            object_address: hex64(object),
            x,
            y,
        }),
        _ => None,
    };
    (snapshot, checks, values_ok)
}

fn read_rectangle(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: Option<u64>,
    label: &str,
) -> (Option<RectangleSnapshot>, Vec<Check>, bool) {
    let mut checks = Vec::new();
    let ptr_ok = object.is_some_and(canonical_aligned);
    checks.push(Check::new(
        &format!("phase3e_camera_{label}_pointer_sane"),
        ptr_ok,
        object
            .map(hex64)
            .unwrap_or_else(|| "null_or_unreadable".into()),
    ));
    let span_ok = object.is_some_and(|v| ptr_ok && mem.is_readable_span(v, 0x40));
    checks.push(Check::new(
        &format!("phase3e_camera_{label}_rectangle_span_readable"),
        span_ok,
        object
            .map(|v| format!("{}..+0x40", hex64(v)))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let expected_native = air.base.checked_add(CURRENT_RECTANGLE_CPP_VTABLE_RVA);
    let observed_native = object
        .filter(|_| span_ok)
        .and_then(|v| mem.read_u64(v).ok());
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        &format!("phase3e_camera_{label}_rectangle_native_vptr_exact"),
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

    let values = object.filter(|_| span_ok && native_ok).and_then(|v| {
        let x = read_f64(mem, v + 0x20)?;
        let y = read_f64(mem, v + 0x28)?;
        let width = read_f64(mem, v + 0x30)?;
        let height = read_f64(mem, v + 0x38)?;
        Some((x, y, width, height))
    });
    let values_ok = values.is_some_and(|(x, y, width, height)| {
        x.is_finite()
            && y.is_finite()
            && width.is_finite()
            && height.is_finite()
            && width > 0.0
            && height > 0.0
    });
    checks.push(Check::new(
        &format!("phase3e_camera_{label}_rectangle_values_finite_positive"),
        values_ok,
        values
            .map(|(x, y, w, h)| format!("x={x:.6} y={y:.6} w={w:.6} h={h:.6}"))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let snapshot = match (object, values) {
        (Some(object), Some((x, y, width, height))) if values_ok => Some(RectangleSnapshot {
            object_address: hex64(object),
            x,
            y,
            width,
            height,
        }),
        _ => None,
    };
    (snapshot, checks, values_ok)
}

fn contains(outer: &RectangleSnapshot, inner: &RectangleSnapshot) -> bool {
    const EPSILON: f64 = 1e-6;
    inner.x + EPSILON >= outer.x
        && inner.y + EPSILON >= outer.y
        && inner.right() <= outer.right() + EPSILON
        && inner.bottom() <= outer.bottom() + EPSILON
}

pub fn capture_camera_gameplay(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    camera: u64,
) -> CameraGameplaySnapshot {
    let mut checks = Vec::new();

    let screen_width =
        read_f64(mem, camera + CAMERA_SCREEN_WIDTH_OFFSET).filter(|v| v.is_finite() && *v > 0.0);
    let screen_height =
        read_f64(mem, camera + CAMERA_SCREEN_HEIGHT_OFFSET).filter(|v| v.is_finite() && *v > 0.0);
    checks.push(Check::new(
        "phase3e_camera_screen_dimensions_finite_positive",
        screen_width.zip(screen_height).is_some(),
        format!(
            "width={} height={}",
            screen_width
                .map(|v| format!("{v:.3}"))
                .unwrap_or_else(|| "?".into()),
            screen_height
                .map(|v| format!("{v:.3}"))
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let tracked_ptr = mem.read_u64(camera + CAMERA_TRACKED_BOUNDS_OFFSET).ok();
    let shake_ptr = mem.read_u64(camera + CAMERA_SHAKE_OFFSET).ok();
    let target_ptr = mem.read_u64(camera + CAMERA_TARGET_BOUNDS_OFFSET).ok();
    let current_ptr = mem.read_u64(camera + CAMERA_CURRENT_BOUNDS_OFFSET).ok();
    let level_ptr = mem.read_u64(camera + CAMERA_LEVEL_BOUNDS_OFFSET).ok();

    let (tracked, tracked_checks, tracked_ok) =
        read_rectangle(mem, air, tracked_ptr, "tracked_bounds");
    let (shake_offset, shake_checks, shake_ok) = read_point(mem, air, shake_ptr, "shake_offset");
    let (target, target_checks, target_ok) = read_rectangle(mem, air, target_ptr, "target_bounds");
    let (current, current_checks, current_ok) =
        read_rectangle(mem, air, current_ptr, "current_bounds");
    let (level, level_checks, level_ok) = read_rectangle(mem, air, level_ptr, "level_bounds");
    checks.extend(tracked_checks);
    checks.extend(shake_checks);
    checks.extend(target_checks);
    checks.extend(current_checks);
    checks.extend(level_checks);

    let target_in_level = level
        .as_ref()
        .zip(target.as_ref())
        .is_some_and(|(outer, inner)| contains(outer, inner));
    checks.push(Check::new(
        "phase3e_camera_target_contained_by_level_bounds",
        target_in_level,
        format!(
            "level={} target={}",
            level_ptr.map(hex64).unwrap_or_else(|| "?".into()),
            target_ptr.map(hex64).unwrap_or_else(|| "?".into())
        ),
    ));

    let tracked_in_target = target
        .as_ref()
        .zip(tracked.as_ref())
        .is_some_and(|(outer, inner)| contains(outer, inner));
    checks.push(Check::new(
        "phase3e_camera_tracked_contained_by_target_bounds",
        tracked_in_target,
        format!(
            "target={} tracked={}",
            target_ptr.map(hex64).unwrap_or_else(|| "?".into()),
            tracked_ptr.map(hex64).unwrap_or_else(|| "?".into())
        ),
    ));

    let world_to_screen_scale = screen_width
        .zip(current.as_ref().map(|v| v.width))
        .map(|(screen, world)| screen / world)
        .filter(|v| v.is_finite() && *v > 0.0);
    checks.push(Check::new(
        "phase3e_camera_world_to_screen_scale_finite_positive",
        world_to_screen_scale.is_some(),
        world_to_screen_scale
            .map(|v| format!("{v:.9}"))
            .unwrap_or_else(|| "unavailable".into()),
    ));

    let ok = screen_width.is_some()
        && screen_height.is_some()
        && tracked_ok
        && shake_ok
        && target_ok
        && current_ok
        && level_ok
        && target_in_level
        && world_to_screen_scale.is_some();

    CameraGameplaySnapshot {
        status: if ok {
            "validated_current_build_camera_fields"
        } else {
            "invalid_or_partial"
        }
        .into(),
        screen_width,
        screen_height,
        world_to_screen_scale,
        shake_offset,
        tracked_entity_bounds: tracked,
        target_bounds: target,
        current_bounds: current,
        level_bounds: level,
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

    #[test]
    fn decodes_current_t5r_position_store_and_gameplay_scalars() {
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
        m.write_u32(entity + ENTITY_ENTITY_ID_OFFSET, 2);
        m.write_u32(entity + ENTITY_TEAM_ID_OFFSET, 1);
        m.write_u32(entity + ENTITY_POSITION_X_REGISTER_OFFSET, 4);
        m.write_u32(entity + ENTITY_POSITION_Y_REGISTER_OFFSET, 5);
        m.write_u64(entity + ENTITY_POSITION_STORE_OFFSET, store);
        write_f64(&mut m, entity + ENTITY_DAMAGE_OFFSET, 87.5);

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
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 4 * 8,
            123.25,
        );
        write_f64(
            &mut m,
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 5 * 8,
            456.5,
        );

        let s = capture_entity_gameplay(&mut m, &air, entity, 0x638);
        assert_eq!(s.status, "validated_current_build_gameplay_fields");
        assert_eq!(s.entity_id, Some(2));
        assert_eq!(s.team_id, Some(1));
        assert_eq!(s.damage, Some(87.5));
        let p = s.position.expect("position");
        assert_eq!(p.x_register, 4);
        assert_eq!(p.y_register, 5);
        assert_eq!(p.x, 123.25);
        assert_eq!(p.y, 456.5);
    }

    #[test]
    fn decodes_camera_rectangles_and_scale() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let camera = HEAP + 0x1000;
        let shake = HEAP + 0x2800;
        let tracked = HEAP + 0x3000;
        let target = HEAP + 0x4000;
        let current = HEAP + 0x5000;
        let level = HEAP + 0x6000;

        for (field, object) in [
            (CAMERA_TRACKED_BOUNDS_OFFSET, tracked),
            (CAMERA_TARGET_BOUNDS_OFFSET, target),
            (CAMERA_CURRENT_BOUNDS_OFFSET, current),
            (CAMERA_LEVEL_BOUNDS_OFFSET, level),
        ] {
            m.write_u64(camera + field, object);
            m.write_u64(object, AIR_BASE + CURRENT_RECTANGLE_CPP_VTABLE_RVA);
        }
        m.write_u64(camera + CAMERA_SHAKE_OFFSET, shake);
        m.write_u64(shake, AIR_BASE + CURRENT_POINT_CPP_VTABLE_RVA);
        write_f64(&mut m, shake + 0x20, 0.0);
        write_f64(&mut m, shake + 0x28, 0.0);
        write_f64(&mut m, camera + CAMERA_SCREEN_WIDTH_OFFSET, 1280.0);
        write_f64(&mut m, camera + CAMERA_SCREEN_HEIGHT_OFFSET, 720.0);
        for (object, x, y, w, h) in [
            (tracked, 100.0, 100.0, 800.0, 500.0),
            (target, 0.0, 0.0, 1200.0, 700.0),
            (current, 50.0, 50.0, 1000.0, 600.0),
            (level, -100.0, -100.0, 1400.0, 900.0),
        ] {
            write_f64(&mut m, object + 0x20, x);
            write_f64(&mut m, object + 0x28, y);
            write_f64(&mut m, object + 0x30, w);
            write_f64(&mut m, object + 0x38, h);
        }

        let s = capture_camera_gameplay(&mut m, &air, camera);
        assert_eq!(s.status, "validated_current_build_camera_fields");
        assert_eq!(s.screen_width, Some(1280.0));
        assert_eq!(s.screen_height, Some(720.0));
        assert_eq!(s.world_to_screen_scale, Some(1.28));
        assert_eq!(
            s.shake_offset.as_ref().map(|p| (p.x, p.y)),
            Some((0.0, 0.0))
        );
        assert_eq!(s.level_bounds.expect("level").width, 1400.0);
    }

    #[test]
    fn projects_world_position_with_current_bounds_scale_and_shake() {
        let entity = EntityGameplaySnapshot {
            object_address: hex64(HEAP + 0x1000),
            status: "validated_current_build_gameplay_fields".into(),
            entity_id: Some(7),
            team_id: Some(2),
            damage: Some(12.0),
            position: Some(PositionSnapshot {
                store_address: hex64(HEAP + 0x2000),
                number_vector_address: hex64(HEAP + 0x3000),
                backing_address: hex64(HEAP + 0x4000),
                x_register: 4,
                y_register: 5,
                x: 150.0,
                y: 250.0,
            }),
            checks: Vec::new(),
        };
        let camera = CameraGameplaySnapshot {
            status: "validated_current_build_camera_fields".into(),
            screen_width: Some(1280.0),
            screen_height: Some(720.0),
            world_to_screen_scale: Some(1.28),
            shake_offset: Some(PointSnapshot {
                object_address: hex64(HEAP + 0x5000),
                x: 3.0,
                y: -2.0,
            }),
            tracked_entity_bounds: None,
            target_bounds: None,
            current_bounds: Some(RectangleSnapshot {
                object_address: hex64(HEAP + 0x6000),
                x: 50.0,
                y: 100.0,
                width: 1000.0,
                height: 600.0,
            }),
            level_bounds: None,
            checks: Vec::new(),
        };
        let p = project_entity_to_screen(&entity, &camera).expect("projection");
        assert!((p.screen_x - 131.0).abs() < 1e-9);
        assert!((p.screen_y - 190.0).abs() < 1e-9);
        assert!(p.in_viewport);
    }

    #[test]
    fn rejects_position_store_with_bad_smash_cookie() {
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
        m.write_u32(entity + ENTITY_ENTITY_ID_OFFSET, 1);
        m.write_u32(entity + ENTITY_TEAM_ID_OFFSET, 1);
        m.write_u32(entity + ENTITY_POSITION_X_REGISTER_OFFSET, 4);
        m.write_u32(entity + ENTITY_POSITION_Y_REGISTER_OFFSET, 5);
        m.write_u64(entity + ENTITY_POSITION_STORE_OFFSET, store);
        write_f64(&mut m, entity + ENTITY_DAMAGE_OFFSET, 0.0);
        m.write_u64(store, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(store + POSITION_STORE_NUMBER_VECTOR_OFFSET, vector);
        m.write_u64(vector, AIR_BASE + CURRENT_NUMBER_VECTOR_CPP_VTABLE_RVA);
        m.write_u64(vector + NUMBER_VECTOR_BACKING_OFFSET, backing);
        m.write_u32(
            vector + NUMBER_VECTOR_LENGTH_OFFSET,
            EXPECTED_POSITION_REGISTER_COUNT,
        );
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, SECRET);
        m.write_u32(backing + NUMBER_VECTOR_BACKING_COOKIE_OFFSET, 0xDEAD_BEEF);
        write_f64(
            &mut m,
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 4 * 8,
            100.0,
        );
        write_f64(
            &mut m,
            backing + NUMBER_VECTOR_BACKING_VALUES_OFFSET + 5 * 8,
            200.0,
        );

        let snapshot = capture_entity_gameplay(&mut m, &air, entity, 0x638);
        assert_eq!(snapshot.status, "invalid_or_partial");
        assert!(snapshot.position.is_none());
        assert!(snapshot.checks.iter().any(|check| check.name
            == "phase3e_number_vector_smash_cookie_matches_length"
            && !check.passed));
    }

    #[test]
    fn rejects_camera_target_outside_level_bounds() {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let camera = HEAP + 0x1000;
        let shake = HEAP + 0x2800;
        let tracked = HEAP + 0x3000;
        let target = HEAP + 0x4000;
        let current = HEAP + 0x5000;
        let level = HEAP + 0x6000;

        for (field, object) in [
            (CAMERA_TRACKED_BOUNDS_OFFSET, tracked),
            (CAMERA_TARGET_BOUNDS_OFFSET, target),
            (CAMERA_CURRENT_BOUNDS_OFFSET, current),
            (CAMERA_LEVEL_BOUNDS_OFFSET, level),
        ] {
            m.write_u64(camera + field, object);
            m.write_u64(object, AIR_BASE + CURRENT_RECTANGLE_CPP_VTABLE_RVA);
        }
        m.write_u64(camera + CAMERA_SHAKE_OFFSET, shake);
        m.write_u64(shake, AIR_BASE + CURRENT_POINT_CPP_VTABLE_RVA);
        write_f64(&mut m, shake + 0x20, 0.0);
        write_f64(&mut m, shake + 0x28, 0.0);
        write_f64(&mut m, camera + CAMERA_SCREEN_WIDTH_OFFSET, 1280.0);
        write_f64(&mut m, camera + CAMERA_SCREEN_HEIGHT_OFFSET, 720.0);
        for (object, x, y, w, h) in [
            (tracked, 0.0, 0.0, 100.0, 100.0),
            (target, -200.0, -200.0, 1600.0, 1200.0),
            (current, 0.0, 0.0, 1000.0, 600.0),
            (level, 0.0, 0.0, 1200.0, 900.0),
        ] {
            write_f64(&mut m, object + 0x20, x);
            write_f64(&mut m, object + 0x28, y);
            write_f64(&mut m, object + 0x30, w);
            write_f64(&mut m, object + 0x38, h);
        }

        let snapshot = capture_camera_gameplay(&mut m, &air, camera);
        assert_eq!(snapshot.status, "invalid_or_partial");
        assert!(snapshot.checks.iter().any(|check| check.name
            == "phase3e_camera_target_contained_by_level_bounds"
            && !check.passed));
    }
}
