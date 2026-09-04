//! Build-scoped Entity field layouts for gameplay ABC variants.
//!
//! Layout selection is keyed by the exact gameplay ABC SHA-256. Unknown hashes
//! are refused by callers rather than silently borrowing a historical layout.

pub const LEGACY_GAMEPLAY_ABC_SHA256: &str =
    "ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e";
pub const SCRAMBLED_GAMEPLAY_ABC_SHA256: &str =
    "ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityLayout {
    pub profile_name: &'static str,
    pub gameplay_abc_sha256: &'static str,
    pub team_id: u64,
    pub position_x_register: u64,
    pub entity_id: u64,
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

pub fn entity_layout_for_abc_sha256(sha256: &str) -> Option<&'static EntityLayout> {
    if sha256.eq_ignore_ascii_case(LEGACY_GAMEPLAY_ABC_SHA256) {
        Some(&LEGACY_ENTITY_LAYOUT)
    } else if sha256.eq_ignore_ascii_case(SCRAMBLED_GAMEPLAY_ABC_SHA256) {
        Some(&SCRAMBLED_ENTITY_LAYOUT)
    } else {
        None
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
}
