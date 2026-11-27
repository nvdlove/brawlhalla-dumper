//! Build-scoped Entity field layouts for gameplay ABC variants.
//!
//! Layout selection is keyed by the exact gameplay ABC SHA-256. Unknown hashes
//! are refused by callers rather than silently borrowing a historical layout.

pub const LEGACY_GAMEPLAY_ABC_SHA256: &str =
    "ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e";
pub const SCRAMBLED_GAMEPLAY_ABC_SHA256: &str =
    "ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6";
/// Build 25942757. Offsets taken from the live-verified profile produced for this
/// build (38 entity fields + 6 subobjects, all read from the running process).
pub const BUILD_25942757_GAMEPLAY_ABC_SHA256: &str =
    "7d308423eaebcc82dfdda4ecc0e57d3abe78569534023aa7f9d776f626356db9";
/// Build 26796548 (ABC re-scrambled from 25942757). The re-scramble permuted the
/// Entity u32 pool and moved the position store and InputController atoms, so the
/// 25942757 offsets do not carry over. Offsets below were derived statically by
/// line-aligning the decompiled Entity source against three independently
/// aligned builds (25942757, ada232, legacy ee6e68) and reading the new slot
/// packing from this ABC; all three chains agree on every field. Live-validated
/// in Training Room: `ce-rebind` 9/9 and a 25-sample passive soak, 0 failed checks.
pub const BUILD_8771A971_GAMEPLAY_ABC_SHA256: &str =
    "8771a9711717d9a3b32afd0c2f6424fd945ae235c012df87752361690d423e82";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityLayout {
    pub profile_name: &'static str,
    pub gameplay_abc_sha256: &'static str,
    pub team_id: u64,
    pub position_x_register: u64,
    pub entity_id: u64,
    /// GameType -> local controlled Entity. Moved between builds
    /// (0x600 -> 0x620), so it belongs in the per-build layout.
    pub local_entity_offset: u64,
    /// GameType -> Vector<Entity> roster. Moved 0x580 -> 0x598.
    pub roster_offset: u64,
    pub position_y_register: u64,
    pub position_store: u64,
    pub damage: u64,
    pub stunned_encoded: u64,
    pub state_id: u64,
    pub game_stats: u64,
    pub stun_start_ms: u64,
    pub stun_duration_ms: u64,
    pub power_handler: u64,
    pub collision_origin_x_register: u64,
    pub collision_origin_y_register: u64,
    pub fast_falling_encoded: u64,
    pub dodge_locked_encoded: u64,
    pub post_dash: u64,
    pub dashing: u64,
    pub dash_running: u64,
    pub dash_jumping: u64,
    pub wall_slide_state: u64,
    pub dash_id: u64,
    pub facing_left_encoded: u64,
    pub velocity_x_register: u64,
    pub velocity_y_register: u64,
    pub air_jump_xor_key: u64,
    pub dodge_active_encoded: u64,
    pub airborne_encoded: u64,
    pub dodge_type_id: u64,
    pub dodge_direction_mask: u64,
    pub air_jumps_encoded: u64,
    pub move_lock_u1z_encoded: u64,
    pub move_lock_s61: u64,
    pub move_lock_r3s: u64,
    pub post_dash_start_ms: u64,
    pub input_controller: u64,
    pub graphics_wrapper: u64,
    pub game_backref: u64,
}

pub const LEGACY_ENTITY_LAYOUT: EntityLayout = EntityLayout {
    profile_name: "legacy_ee6e68",
    gameplay_abc_sha256: LEGACY_GAMEPLAY_ABC_SHA256,
    local_entity_offset: 0x600,
    roster_offset: 0x580,
    team_id: 0x1C4,
    position_x_register: 0x208,
    entity_id: 0x264,
    position_y_register: 0x080,
    position_store: 0x3E0,
    damage: 0x5D8,
    stunned_encoded: 0x154,
    state_id: 0x260,
    game_stats: 0x448,
    stun_start_ms: 0x1CC,
    stun_duration_ms: 0x1D0,
    power_handler: 0x4C8,
    collision_origin_x_register: 0x178,
    collision_origin_y_register: 0x07C,
    fast_falling_encoded: 0x03C,
    dodge_locked_encoded: 0x050,
    post_dash: 0x0B0,
    dashing: 0x104,
    dash_running: 0x108,
    dash_jumping: 0x10C,
    wall_slide_state: 0x16C,
    dash_id: 0x2A0,
    facing_left_encoded: 0x030,
    velocity_x_register: 0x058,
    velocity_y_register: 0x06C,
    air_jump_xor_key: 0x08C,
    dodge_active_encoded: 0x184,
    airborne_encoded: 0x248,
    dodge_type_id: 0x270,
    dodge_direction_mask: 0x27C,
    air_jumps_encoded: 0x2A8,
    move_lock_u1z_encoded: 0x048,
    move_lock_s61: 0x09C,
    move_lock_r3s: 0x0B4,
    post_dash_start_ms: 0x1B8,
    input_controller: 0x380,
    graphics_wrapper: 0x440,
    game_backref: 0x518,
};

pub const SCRAMBLED_ENTITY_LAYOUT: EntityLayout = EntityLayout {
    profile_name: "scrambled_ada232",
    gameplay_abc_sha256: SCRAMBLED_GAMEPLAY_ABC_SHA256,
    local_entity_offset: 0x600,
    roster_offset: 0x580,
    team_id: 0x1B4,
    position_x_register: 0x20C,
    entity_id: 0x268,
    position_y_register: 0x068,
    position_store: 0x2E0,
    damage: 0x5D8,
    stunned_encoded: 0x05C,
    state_id: 0x264,
    game_stats: 0x448,
    stun_start_ms: 0x1B8,
    stun_duration_ms: 0x1BC,
    power_handler: 0x4C8,
    collision_origin_x_register: 0x024,
    collision_origin_y_register: 0x040,
    fast_falling_encoded: 0x140,
    dodge_locked_encoded: 0x260,
    post_dash: 0x09C,
    dashing: 0x0F0,
    dash_running: 0x0F4,
    dash_jumping: 0x0F8,
    wall_slide_state: 0x168,
    dash_id: 0x2A4,
    facing_left_encoded: 0x074,
    velocity_x_register: 0x258,
    velocity_y_register: 0x25C,
    air_jump_xor_key: 0x14C,
    dodge_active_encoded: 0x1EC,
    airborne_encoded: 0x1CC,
    dodge_type_id: 0x278,
    dodge_direction_mask: 0x284,
    air_jumps_encoded: 0x2AC,
    move_lock_u1z_encoded: 0x02C,
    move_lock_s61: 0x088,
    move_lock_r3s: 0x0A0,
    post_dash_start_ms: 0x1A8,
    input_controller: 0x388,
    graphics_wrapper: 0x440,
    game_backref: 0x518,
};

pub static ENTITY_LAYOUT_25942757: EntityLayout = EntityLayout {
    profile_name: "build_25942757",
    gameplay_abc_sha256: BUILD_25942757_GAMEPLAY_ABC_SHA256,
    local_entity_offset: 0x620,
    roster_offset: 0x598,
    team_id: 0x1B4,
    position_x_register: 0x2C,
    entity_id: 0x260,
    position_y_register: 0x64,
    position_store: 0x430,
    damage: 0x5D8,
    stunned_encoded: 0x1CC,
    state_id: 0x25C,
    game_stats: 0x448,
    stun_start_ms: 0x1B8,
    stun_duration_ms: 0x1BC,
    power_handler: 0x4C8,
    collision_origin_x_register: 0x144,
    collision_origin_y_register: 0x2D0,
    fast_falling_encoded: 0x138,
    dodge_locked_encoded: 0x178,
    post_dash: 0x8C,
    dashing: 0xE0,
    dash_running: 0xE4,
    dash_jumping: 0xE8,
    wall_slide_state: 0x15C,
    dash_id: 0x298,
    facing_left_encoded: 0x1D8,
    velocity_x_register: 0x164,
    velocity_y_register: 0x38,
    air_jump_xor_key: 0x1F8,
    dodge_active_encoded: 0x238,
    airborne_encoded: 0x2D4,
    dodge_type_id: 0x26C,
    dodge_direction_mask: 0x278,
    air_jumps_encoded: 0x2A4,
    move_lock_u1z_encoded: 0x34,
    move_lock_s61: 0x78,
    move_lock_r3s: 0x90,
    post_dash_start_ms: 0x1A8,
    input_controller: 0x380,
    graphics_wrapper: 0x440,
    game_backref: 0x518,
};

/// Build 26796548 / gameplay ABC 8771a971. Statically derived (see
/// `BUILD_8771A971_GAMEPLAY_ABC_SHA256`). Only damage, GameStats, PowerHandler,
/// graphics wrapper and the GameType backref kept their 25942757 slots; the
/// position store moved to atom slot 0 (`0x2E0`, interface `_-C1r`, concrete
/// `_-43w` with its `Vector.<Number>` still at `+0x20`) and the InputController
/// (`_-02v`, 0xA8) moved to `0x388` — `0x380` now holds an unrelated `_-I4k`.
pub static ENTITY_LAYOUT_8771A971: EntityLayout = EntityLayout {
    profile_name: "build_8771a971",
    gameplay_abc_sha256: BUILD_8771A971_GAMEPLAY_ABC_SHA256,
    local_entity_offset: 0x620,
    roster_offset: 0x598,
    team_id: 0x198,
    position_x_register: 0x19C,
    entity_id: 0x258,
    position_y_register: 0x3C,
    position_store: 0x2E0,
    damage: 0x5D8,
    stunned_encoded: 0x1F4,
    state_id: 0x254,
    game_stats: 0x448,
    stun_start_ms: 0x1A0,
    stun_duration_ms: 0x1A4,
    power_handler: 0x4C8,
    collision_origin_x_register: 0x2C,
    collision_origin_y_register: 0x54,
    fast_falling_encoded: 0x1E4,
    dodge_locked_encoded: 0x150,
    post_dash: 0x7C,
    dashing: 0xD0,
    dash_running: 0xD4,
    dash_jumping: 0xD8,
    wall_slide_state: 0x148,
    dash_id: 0x294,
    facing_left_encoded: 0x234,
    velocity_x_register: 0x15C,
    velocity_y_register: 0x2CC,
    air_jump_xor_key: 0x24,
    dodge_active_encoded: 0x58,
    airborne_encoded: 0x20,
    dodge_type_id: 0x268,
    dodge_direction_mask: 0x274,
    air_jumps_encoded: 0x29C,
    move_lock_u1z_encoded: 0x28,
    move_lock_s61: 0x68,
    move_lock_r3s: 0x80,
    post_dash_start_ms: 0x18C,
    input_controller: 0x388,
    graphics_wrapper: 0x440,
    game_backref: 0x518,
};

pub fn entity_layout_for_abc_sha256(sha256: &str) -> Option<&'static EntityLayout> {
    if sha256.eq_ignore_ascii_case(LEGACY_GAMEPLAY_ABC_SHA256) {
        Some(&LEGACY_ENTITY_LAYOUT)
    } else if sha256.eq_ignore_ascii_case(SCRAMBLED_GAMEPLAY_ABC_SHA256) {
        Some(&SCRAMBLED_ENTITY_LAYOUT)
    } else if sha256.eq_ignore_ascii_case(BUILD_25942757_GAMEPLAY_ABC_SHA256) {
        Some(&ENTITY_LAYOUT_25942757)
    } else if sha256.eq_ignore_ascii_case(BUILD_8771A971_GAMEPLAY_ABC_SHA256) {
        Some(&ENTITY_LAYOUT_8771A971)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameLayout {
    pub instance_size: u64,
    pub settings: u64,
    pub remaining_match_seconds: u64,
    pub remaining_round_seconds: u64,
    pub alt_current_time: u64,
    pub alt_previous_time: u64,
    pub primary_current_time: u64,
    pub primary_previous_time: u64,
    pub clock_mode: u64,
    pub secondary_state_flags: u64,
    pub state_flags: u64,
}

impl EntityLayout {
    pub fn game_layout(&self) -> GameLayout {
        if self.gameplay_abc_sha256 == BUILD_8771A971_GAMEPLAY_ABC_SHA256 {
            // Same as 25942757 except the two state bitfields, which moved +4
            // (GameType `_-43W`/`_-81u`, source-aligned at 70/70 and 269/269 votes).
            GameLayout {
                instance_size: 0x718,
                settings: 0x558,
                remaining_match_seconds: 0x130,
                remaining_round_seconds: 0x190,
                alt_current_time: 0x128,
                alt_previous_time: 0x138,
                primary_current_time: 0x16C,
                primary_previous_time: 0x178,
                clock_mode: 0x1A8,
                secondary_state_flags: 0x218,
                state_flags: 0x21C,
            }
        } else if self.gameplay_abc_sha256 == BUILD_25942757_GAMEPLAY_ABC_SHA256 {
            GameLayout {
                instance_size: 0x718,
                settings: 0x558,
                remaining_match_seconds: 0x130,
                remaining_round_seconds: 0x190,
                alt_current_time: 0x128,
                alt_previous_time: 0x138,
                primary_current_time: 0x16C,
                primary_previous_time: 0x178,
                clock_mode: 0x1A8,
                secondary_state_flags: 0x214,
                state_flags: 0x218,
            }
        } else {
            GameLayout {
                instance_size: 0x6F0,
                settings: 0x540,
                remaining_match_seconds: 0x12C,
                remaining_round_seconds: 0x18C,
                alt_current_time: 0x124,
                alt_previous_time: 0x134,
                primary_current_time: 0x168,
                primary_previous_time: 0x174,
                clock_mode: 0x1A4,
                secondary_state_flags: 0x210,
                state_flags: 0x214,
            }
        }
    }

    pub fn item_id_offset(&self) -> u64 {
        if self.gameplay_abc_sha256 == BUILD_25942757_GAMEPLAY_ABC_SHA256
            || self.gameplay_abc_sha256 == BUILD_8771A971_GAMEPLAY_ABC_SHA256
        {
            0xDC
        } else {
            0xD8
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_hashes_select_exact_layouts() {
        assert_eq!(
            entity_layout_for_abc_sha256(LEGACY_GAMEPLAY_ABC_SHA256),
            Some(&LEGACY_ENTITY_LAYOUT)
        );
        assert_eq!(
            entity_layout_for_abc_sha256(SCRAMBLED_GAMEPLAY_ABC_SHA256),
            Some(&SCRAMBLED_ENTITY_LAYOUT)
        );
        assert!(entity_layout_for_abc_sha256("00").is_none());
    }

    #[test]
    fn scrambled_profile_pins_live_proven_migrations() {
        let l = SCRAMBLED_ENTITY_LAYOUT;
        assert_eq!(l.input_controller, 0x388);
        assert_eq!(l.position_store, 0x2E0);
        assert_eq!(l.state_id, 0x264);
        assert_eq!(l.facing_left_encoded, 0x74);
        assert_eq!(l.velocity_x_register, 0x258);
        assert_eq!(l.velocity_y_register, 0x25C);
        assert_eq!(l.game_stats, 0x448);
        assert_eq!(l.power_handler, 0x4C8);
    }

    #[test]
    fn build_8771a971_selects_its_own_profile_not_a_25942757_clone() {
        let l = entity_layout_for_abc_sha256(BUILD_8771A971_GAMEPLAY_ABC_SHA256).unwrap();
        assert_eq!(l.profile_name, "build_8771a971");
        assert_ne!(*l, ENTITY_LAYOUT_25942757);
    }

    #[test]
    fn build_8771a971_pins_statically_derived_entity_slots() {
        let l = ENTITY_LAYOUT_8771A971;
        // Moved by the re-scramble.
        assert_eq!(l.position_store, 0x2E0);
        assert_eq!(
            (l.position_x_register, l.position_y_register),
            (0x19C, 0x3C)
        );
        assert_eq!(
            (l.velocity_x_register, l.velocity_y_register),
            (0x15C, 0x2CC)
        );
        assert_eq!((l.state_id, l.entity_id), (0x254, 0x258));
        assert_eq!((l.air_jumps_encoded, l.air_jump_xor_key), (0x29C, 0x24));
        assert_eq!((l.stun_start_ms, l.stun_duration_ms), (0x1A0, 0x1A4));
        assert_eq!(l.input_controller, 0x388);
        assert_eq!(l.team_id, 0x198);
        // Unchanged from 25942757.
        assert_eq!(l.damage, ENTITY_LAYOUT_25942757.damage);
        assert_eq!(l.game_stats, ENTITY_LAYOUT_25942757.game_stats);
        assert_eq!(l.power_handler, ENTITY_LAYOUT_25942757.power_handler);
        assert_eq!(l.graphics_wrapper, ENTITY_LAYOUT_25942757.graphics_wrapper);
        assert_eq!(l.game_backref, ENTITY_LAYOUT_25942757.game_backref);
    }

    #[test]
    fn build_8771a971_u32_and_atom_slots_are_unique_and_in_pool() {
        let l = ENTITY_LAYOUT_8771A971;
        let u32_slots = [
            l.team_id,
            l.position_x_register,
            l.entity_id,
            l.position_y_register,
            l.stunned_encoded,
            l.state_id,
            l.stun_start_ms,
            l.stun_duration_ms,
            l.collision_origin_x_register,
            l.collision_origin_y_register,
            l.fast_falling_encoded,
            l.dodge_locked_encoded,
            l.post_dash,
            l.dashing,
            l.dash_running,
            l.dash_jumping,
            l.wall_slide_state,
            l.dash_id,
            l.facing_left_encoded,
            l.velocity_x_register,
            l.velocity_y_register,
            l.air_jump_xor_key,
            l.dodge_active_encoded,
            l.airborne_encoded,
            l.dodge_type_id,
            l.dodge_direction_mask,
            l.air_jumps_encoded,
            l.move_lock_u1z_encoded,
            l.move_lock_s61,
            l.move_lock_r3s,
            l.post_dash_start_ms,
        ];
        // Entity u32 pool: 175 slots from 0x20; atom pool: 72 slots from 0x2E0.
        for s in u32_slots {
            assert!(
                (0x20..0x20 + 175 * 4).contains(&s) && s % 4 == 0,
                "u32 slot {s:#X}"
            );
        }
        let mut sorted = u32_slots.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), u32_slots.len(), "duplicate u32 slot");
        for s in [
            l.position_store,
            l.input_controller,
            l.graphics_wrapper,
            l.game_stats,
            l.power_handler,
            l.game_backref,
        ] {
            assert!(
                (0x2E0..0x2E0 + 72 * 8).contains(&s) && s % 8 == 0,
                "atom slot {s:#X}"
            );
        }
    }

    #[test]
    fn build_8771a971_game_state_flags_moved_but_clocks_did_not() {
        let new = ENTITY_LAYOUT_8771A971.game_layout();
        let prev = ENTITY_LAYOUT_25942757.game_layout();
        assert_eq!((new.secondary_state_flags, new.state_flags), (0x218, 0x21C));
        assert_eq!(
            (prev.secondary_state_flags, prev.state_flags),
            (0x214, 0x218)
        );
        assert_eq!(new.primary_current_time, prev.primary_current_time);
        assert_eq!(new.alt_current_time, prev.alt_current_time);
        assert_eq!(new.clock_mode, prev.clock_mode);
        assert_eq!(new.settings, prev.settings);
        assert_eq!(new.instance_size, prev.instance_size);
    }
}
