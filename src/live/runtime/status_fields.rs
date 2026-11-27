//! Phase 4F current-build Entity status / stock-state decoding.
//!
//! Exact current-build provenance:
//! - Entity._-y25 @ 0x260 is the Entity state enum (explicitly diagnosed as
//!   "entity state" by the current gameplay ABC).
//! - Entity._-II() decodes _-75s @ 0x154 and is exported to combat/training
//!   telemetry as TargetStunned/Stunned.
//! - Entity._-DN @ 0x448 is GameStats; GameStats._-U1G @ 0x8C is serialized as
//!   "Deaths" and incremented on a death.
//! - GameType._-I1j @ 0x540 is current match settings (_-71N);
//!   _-71N._-H50 @ 0x28 is StartingLives.
//! - The game itself computes livesRemaining as StartingLives - Deaths.
//!
//! Every subordinate ScriptObject is authenticated by the exact current Traits*
//! identity before values are published. `lives_remaining` is optional and is
//! only published when StartingLives is non-zero and Deaths <= StartingLives.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeStringAddress;
use crate::live::runtime::entity_layout::{EntityLayout, LEGACY_ENTITY_LAYOUT};
use crate::live::runtime::instances::{
    CheckJson, AVM_VTABLE_TRAITS_OFFSET, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA,
    SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
};
use crate::live::runtime::probe::{Check, ModuleBounds};
use crate::live::runtime::strings::read_runtime_string;
use serde::Serialize;

#[allow(dead_code)]
pub const ENTITY_STUNNED_ENCODED_OFFSET: u64 = 0x154; // _-75s / _-II() / _-h2n()
#[allow(dead_code)]
pub const ENTITY_STATE_ID_OFFSET: u64 = 0x260; // _-y25
#[allow(dead_code)]
pub const ENTITY_GAME_STATS_OFFSET: u64 = 0x448; // _-DN : GameStats
pub const GAME_STATS_DEATHS_OFFSET: u64 = 0x8C; // _-U1G / "Deaths"
#[allow(dead_code)]
pub const GAME_SETTINGS_OFFSET: u64 = 0x540; // GameType._-I1j : _-71N
pub const GAME_SETTINGS_STARTING_LIVES_OFFSET: u64 = 0x28; // _-71N._-H50
pub const GAME_SETTINGS_SCORE_TO_WIN_OFFSET: u64 = 0x2C; // _-71N._-B5h
pub const GAME_SETTINGS_ROUND_DURATION_OFFSET: u64 = 0x30; // _-71N._-13Q
pub const GAME_SETTINGS_MAX_PLAYERS_OFFSET: u64 = 0x34; // _-71N._-z1F
pub const GAME_SETTINGS_GAME_SPEED_OFFSET: u64 = 0x40; // _-71N._-Z33
pub const GAME_SETTINGS_DURATION_OFFSET: u64 = 0x4C; // _-71N.mDuration
pub const GAME_SETTINGS_DAMAGE_RATIO_OFFSET: u64 = 0x50; // _-71N._-K1U
pub const GAME_SETTINGS_SCORING_TYPE_OFFSET: u64 = 0x58; // _-71N._-l1k : ScoringType
pub const SCORING_TYPE_ID_OFFSET: u64 = 0x8C; // ScoringType._-F4F / ScoringID
pub const SCORING_TYPE_NAME_STRING_OFFSET: u64 = 0xD8; // ScoringType._-L2a / constructor scoring name
#[allow(dead_code)]
pub const GAME_REMAINING_MATCH_SECONDS_OFFSET: u64 = 0x12C; // GameType._-z2B
#[allow(dead_code)]
pub const GAME_REMAINING_ROUND_SECONDS_OFFSET: u64 = 0x18C; // GameType._-R2S
#[allow(dead_code)]
pub const GAME_ALT_CURRENT_TIME_OFFSET: u64 = 0x124; // GameType._-on
#[allow(dead_code)]
pub const GAME_ALT_PREVIOUS_TIME_OFFSET: u64 = 0x134; // GameType._-A1g
#[allow(dead_code)]
pub const GAME_PRIMARY_CURRENT_TIME_OFFSET: u64 = 0x168; // GameType._-j3f
#[allow(dead_code)]
pub const GAME_PRIMARY_PREVIOUS_TIME_OFFSET: u64 = 0x174; // GameType._-V3
#[allow(dead_code)]
pub const GAME_CLOCK_MODE_OFFSET: u64 = 0x1A4; // GameType._-F4i
#[allow(dead_code)]
pub const GAME_SECONDARY_STATE_FLAGS_OFFSET: u64 = 0x210; // GameType._-za
#[allow(dead_code)]
pub const GAME_STATE_FLAGS_OFFSET: u64 = 0x214; // GameType._-g1R
#[allow(dead_code)]
pub const ENTITY_STUN_START_MS_OFFSET: u64 = 0x1CC; // Entity._-06I
#[allow(dead_code)]
pub const ENTITY_STUN_DURATION_MS_OFFSET: u64 = 0x1D0; // Entity._-K4i
                                                       // Every supported build assigns only 0..=9 (8771a971 `_-13d`: literals 0,2,3,6,7,8,9).
                                                       // Larger values mean the state_id slot is mis-pinned, so they stay rejected.
pub const CURRENT_ENTITY_STATE_ID_MAX: u32 = 9;
pub const CURRENT_SCORING_ID_MAX_EXCLUSIVE: u32 = 128;

#[derive(Debug, Clone)]
pub struct StatusTypePin {
    pub qname: String,
    pub traits_address: u64,
    pub instance_size: u32,
}

#[derive(Debug, Clone)]
pub struct StatusTypePins {
    pub game_stats: StatusTypePin,
    pub game_settings: StatusTypePin,
    pub scoring_type: StatusTypePin,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchLifeSettingsSnapshot {
    pub object_address: Option<String>,
    pub configured_starting_lives: Option<u32>,
    pub configured_score_to_win: Option<u32>,
    pub configured_round_duration_seconds: Option<u32>,
    pub configured_max_players: Option<u32>,
    pub configured_game_speed_percent: Option<u32>,
    pub configured_duration_seconds: Option<u32>,
    pub configured_damage_ratio_percent: Option<u32>,
    pub scoring_type_address: Option<String>,
    pub scoring_id: Option<u32>,
    pub scoring_name_string_address: Option<String>,
    pub scoring_name: Option<String>,
    pub remaining_match_seconds: Option<u32>,
    pub remaining_round_seconds: Option<u32>,
    pub simulation_time_ms: Option<u32>,
    pub simulation_previous_time_ms: Option<u32>,
    pub simulation_clock_source: Option<String>,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityStatusSnapshot {
    pub entity_address: String,
    pub status: String,
    pub entity_state_id: Option<u32>,
    pub stunned: Option<bool>,
    pub stun_start_ms: Option<u32>,
    pub stun_duration_ms: Option<u32>,
    pub stun_timer_remaining_ms: Option<u32>,
    pub game_stats_address: Option<String>,
    pub deaths: Option<u32>,
    pub configured_starting_lives: Option<u32>,
    pub lives_remaining: Option<u32>,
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

fn decode_current_randomized_bool(encoded: u32) -> Option<bool> {
    let selector = (encoded >> 24) & 0x1F;
    if selector >= 24 {
        return None;
    }
    Some((encoded & (1u32 << selector)) != 0)
}

fn primary_simulation_clock_selected(game_state: u32, secondary_state: u32, mode: u32) -> bool {
    const DIRECT_PRIMARY: u32 = 4 | 2 | 4_194_304 | 1024 | 2048 | 8192 | 262_144 | 524_288;
    if game_state & DIRECT_PRIMARY != 0 {
        return true;
    }
    if game_state & 32_768 != 0 || (game_state & 32 != 0 && secondary_state & 32_768 != 0) {
        return true;
    }
    mode == 2 && (game_state & 16 != 0 || (game_state & 32 != 0 && secondary_state & 16 != 0))
}

fn validate_typed_scriptobject(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: u64,
    pin: &StatusTypePin,
    label: &str,
) -> (Vec<Check>, bool) {
    let mut checks = Vec::new();
    let span_ok = canonical_aligned(object)
        && pin.instance_size >= 0x20
        && mem.is_readable_span(object, pin.instance_size as usize);
    checks.push(Check::new(
        &format!("phase4f_{label}_span_readable"),
        span_ok,
        format!("{} size=0x{:X}", hex64(object), pin.instance_size),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = span_ok.then(|| mem.read_u64(object).ok()).flatten();
    let native_ok = observed_native == expected_native;
    checks.push(Check::new(
        &format!("phase4f_{label}_native_scriptobject_vptr_exact"),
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
        &format!("phase4f_{label}_avm_vtable_readable"),
        vtable_ok,
        avm_vtable.map(hex64).unwrap_or_else(|| "unreadable".into()),
    ));

    let observed_traits = avm_vtable
        .filter(|_| vtable_ok)
        .and_then(|v| mem.read_u64(v + AVM_VTABLE_TRAITS_OFFSET).ok());
    let traits_ok = observed_traits == Some(pin.traits_address);
    checks.push(Check::new(
        &format!("phase4f_{label}_traits_exact"),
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

#[allow(dead_code)]
pub fn capture_match_life_settings(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    game: u64,
    pins: &StatusTypePins,
) -> MatchLifeSettingsSnapshot {
    capture_match_life_settings_with_layout(mem, air, game, pins, &LEGACY_ENTITY_LAYOUT)
}

pub fn capture_match_life_settings_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    game: u64,
    pins: &StatusTypePins,
    layout: &EntityLayout,
) -> MatchLifeSettingsSnapshot {
    let game_layout = layout.game_layout();
    let mut checks = Vec::new();
    let settings = mem.read_u64(game + game_layout.settings).ok();
    let settings_ptr_ok = settings.is_some_and(canonical_aligned);
    checks.push(Check::new(
        "phase4f_game_settings_pointer_sane",
        settings_ptr_ok,
        settings
            .map(hex64)
            .unwrap_or_else(|| "unreadable_or_null".into()),
    ));

    let settings_ok = if let Some(object) = settings.filter(|_| settings_ptr_ok) {
        let (typed_checks, ok) =
            validate_typed_scriptobject(mem, air, object, &pins.game_settings, "game_settings");
        checks.extend(typed_checks);
        ok
    } else {
        false
    };

    let configured_starting_lives = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_STARTING_LIVES_OFFSET));
    checks.push(Check::new(
        "phase4f_configured_starting_lives_readable",
        configured_starting_lives.is_some(),
        configured_starting_lives
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let configured_score_to_win = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_SCORE_TO_WIN_OFFSET));
    let configured_round_duration_seconds = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_ROUND_DURATION_OFFSET));
    let configured_max_players = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_MAX_PLAYERS_OFFSET));
    let configured_game_speed_percent = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_GAME_SPEED_OFFSET));
    let configured_duration_seconds = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_DURATION_OFFSET));
    let configured_damage_ratio_percent = settings
        .filter(|_| settings_ok)
        .and_then(|object| read_u32(mem, object + GAME_SETTINGS_DAMAGE_RATIO_OFFSET));
    let settings_scalars_ok = configured_score_to_win.is_some()
        && configured_round_duration_seconds.is_some()
        && configured_max_players.is_some()
        && configured_game_speed_percent.is_some()
        && configured_duration_seconds.is_some()
        && configured_damage_ratio_percent.is_some();
    checks.push(Check::new(
        "phase4g_match_setting_scalars_readable",
        settings_scalars_ok,
        format!(
            "score_to_win={} round_duration={} max_players={} game_speed={} duration={} damage_ratio={}",
            configured_score_to_win.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            configured_round_duration_seconds.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            configured_max_players.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            configured_game_speed_percent.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            configured_duration_seconds.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            configured_damage_ratio_percent.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
        ),
    ));

    let scoring_type = settings.filter(|_| settings_ok).and_then(|object| {
        mem.read_u64(object + GAME_SETTINGS_SCORING_TYPE_OFFSET)
            .ok()
    });
    let scoring_ptr_ok = scoring_type.is_some_and(canonical_aligned);
    checks.push(Check::new(
        "phase4g_scoring_type_pointer_sane",
        scoring_ptr_ok,
        scoring_type
            .map(hex64)
            .unwrap_or_else(|| "unreadable_or_null".into()),
    ));
    let scoring_type_ok = if let Some(object) = scoring_type.filter(|_| scoring_ptr_ok) {
        let (typed_checks, ok) =
            validate_typed_scriptobject(mem, air, object, &pins.scoring_type, "scoring_type");
        checks.extend(typed_checks);
        ok
    } else {
        false
    };
    let scoring_id = scoring_type
        .filter(|_| scoring_type_ok)
        .and_then(|object| read_u32(mem, object + SCORING_TYPE_ID_OFFSET));
    let scoring_id_ok = scoring_id.is_some_and(|id| id < CURRENT_SCORING_ID_MAX_EXCLUSIVE);
    checks.push(Check::new(
        "phase4g_scoring_id_current_build_bounded",
        scoring_id_ok,
        scoring_id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));
    let scoring_name_string = scoring_type
        .filter(|_| scoring_type_ok)
        .and_then(|object| mem.read_u64(object + SCORING_TYPE_NAME_STRING_OFFSET).ok())
        .filter(|value| canonical_aligned(*value));
    let scoring_name = scoring_name_string
        .and_then(|ptr| read_runtime_string(mem, RuntimeStringAddress::new(ptr)).ok())
        .map(|result| result.string)
        .filter(|name| !name.is_empty());

    let remaining_match_seconds = read_u32(mem, game + game_layout.remaining_match_seconds);
    let remaining_round_seconds = read_u32(mem, game + game_layout.remaining_round_seconds);

    let game_state = read_u32(mem, game + game_layout.state_flags);
    let secondary_state = read_u32(mem, game + game_layout.secondary_state_flags);
    let clock_mode = read_u32(mem, game + game_layout.clock_mode);
    let use_primary_clock =
        game_state
            .zip(secondary_state)
            .zip(clock_mode)
            .map(|((state, secondary), mode)| {
                primary_simulation_clock_selected(state, secondary, mode)
            });
    let simulation_time_ms = use_primary_clock.and_then(|primary| {
        read_u32(
            mem,
            game + if primary {
                game_layout.primary_current_time
            } else {
                game_layout.alt_current_time
            },
        )
    });
    let simulation_previous_time_ms = use_primary_clock.and_then(|primary| {
        read_u32(
            mem,
            game + if primary {
                game_layout.primary_previous_time
            } else {
                game_layout.alt_previous_time
            },
        )
    });
    let simulation_clock_source = use_primary_clock.map(|primary| {
        if layout.gameplay_abc_sha256
            == crate::live::runtime::entity_layout::BUILD_8771A971_GAMEPLAY_ABC_SHA256
        {
            if primary {
                "_-36y/_-356"
            } else {
                "_-i62/_-X43"
            }
        } else if layout.gameplay_abc_sha256
            == crate::live::runtime::entity_layout::BUILD_25942757_GAMEPLAY_ABC_SHA256
        {
            if primary {
                "_-94N/_-73m"
            } else {
                "_-v4J/_-p2O"
            }
        } else if primary {
            "_-j3f/_-V3"
        } else {
            "_-on/_-A1g"
        }
        .to_string()
    });
    let clock_ok = simulation_time_ms.is_some()
        && simulation_previous_time_ms.is_some()
        && simulation_clock_source.is_some();
    checks.push(Check::new(
        "phase4j_game_simulation_clock_exact_branch",
        clock_ok,
        format!(
            "g1R={game_state:?} za={secondary_state:?} F4i={clock_mode:?} source={simulation_clock_source:?} current={simulation_time_ms:?} previous={simulation_previous_time_ms:?}"
        ),
    ));
    let remaining_match_ok = match (configured_duration_seconds, remaining_match_seconds) {
        (Some(0), Some(0)) => true,
        (Some(duration), Some(remaining)) if duration > 0 => {
            remaining <= duration.saturating_add(6)
        }
        _ => false,
    };
    let remaining_round_ok = match (configured_round_duration_seconds, remaining_round_seconds) {
        (Some(0), Some(0)) => true,
        (Some(duration), Some(remaining)) if duration > 0 => remaining <= duration,
        _ => false,
    };
    checks.push(Check::new(
        "phase4g_remaining_match_seconds_consistent",
        remaining_match_ok,
        format!(
            "configured={} remaining={}",
            configured_duration_seconds
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            remaining_match_seconds
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));
    checks.push(Check::new(
        "phase4g_remaining_round_seconds_consistent",
        remaining_round_ok,
        format!(
            "configured={} remaining={}",
            configured_round_duration_seconds
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            remaining_round_seconds
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into())
        ),
    ));

    let ok = settings_ok
        && configured_starting_lives.is_some()
        && settings_scalars_ok
        && scoring_type_ok
        && scoring_id_ok
        && remaining_match_ok
        && remaining_round_ok
        && clock_ok;
    MatchLifeSettingsSnapshot {
        object_address: settings.filter(|_| settings_ok).map(hex64),
        configured_starting_lives,
        configured_score_to_win,
        configured_round_duration_seconds,
        configured_max_players,
        configured_game_speed_percent,
        configured_duration_seconds,
        configured_damage_ratio_percent,
        scoring_type_address: scoring_type.filter(|_| scoring_type_ok).map(hex64),
        scoring_id,
        scoring_name_string_address: scoring_name_string.map(hex64),
        scoring_name,
        remaining_match_seconds,
        remaining_round_seconds,
        simulation_time_ms,
        simulation_previous_time_ms,
        simulation_clock_source,
        status: if ok {
            "validated_current_build_life_settings"
        } else {
            "invalid_or_partial"
        }
        .into(),
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

#[allow(dead_code)]
pub fn capture_entity_status(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    pins: &StatusTypePins,
    configured_starting_lives: Option<u32>,
    simulation_time_ms: Option<u32>,
) -> EntityStatusSnapshot {
    capture_entity_status_with_layout(
        mem,
        air,
        entity,
        entity_instance_size,
        pins,
        configured_starting_lives,
        simulation_time_ms,
        &LEGACY_ENTITY_LAYOUT,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn capture_entity_status_with_layout(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    entity: u64,
    entity_instance_size: u32,
    pins: &StatusTypePins,
    configured_starting_lives: Option<u32>,
    simulation_time_ms: Option<u32>,
    layout: &EntityLayout,
) -> EntityStatusSnapshot {
    let mut checks = Vec::new();
    let entity_span_ok = canonical_aligned(entity)
        && entity_instance_size > layout.game_stats as u32 + 8
        && mem.is_readable_span(entity, entity_instance_size as usize);
    checks.push(Check::new(
        "phase4f_entity_span_readable",
        entity_span_ok,
        format!("{} size=0x{entity_instance_size:X}", hex64(entity)),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = entity_span_ok.then(|| mem.read_u64(entity).ok()).flatten();
    let entity_native_ok = observed_native == expected_native;
    checks.push(Check::new(
        "phase4f_entity_native_scriptobject_vptr_exact",
        entity_native_ok,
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

    let entity_state_id = entity_span_ok
        .then(|| read_u32(mem, entity + layout.state_id))
        .flatten();
    let entity_state_ok = entity_state_id.is_some_and(|v| v <= CURRENT_ENTITY_STATE_ID_MAX);
    checks.push(Check::new(
        "phase4f_entity_state_id_current_build_bounded",
        entity_state_ok,
        entity_state_id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let stunned_encoded = entity_span_ok
        .then(|| read_u32(mem, entity + layout.stunned_encoded))
        .flatten();
    let stunned = stunned_encoded.and_then(decode_current_randomized_bool);
    checks.push(Check::new(
        "phase4f_stunned_randomized_bool_decodes",
        stunned.is_some(),
        stunned_encoded
            .map(|v| format!("0x{v:08X}"))
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let raw_stun_start_ms = entity_span_ok
        .then(|| read_u32(mem, entity + layout.stun_start_ms))
        .flatten();
    let raw_stun_duration_ms = entity_span_ok
        .then(|| read_u32(mem, entity + layout.stun_duration_ms))
        .flatten();
    let stun_start_ms = stunned.filter(|value| *value).and(raw_stun_start_ms);
    let stun_duration_ms = stunned.filter(|value| *value).and(raw_stun_duration_ms);
    let stun_timer_remaining_ms = stunned.and_then(|active| {
        if !active {
            Some(0)
        } else {
            stun_start_ms
                .zip(stun_duration_ms)
                .zip(simulation_time_ms)
                .map(|((start, duration), now)| start.wrapping_add(duration).saturating_sub(now))
        }
    });
    let stun_timer_ok = match stunned {
        Some(false) => {
            stun_start_ms.is_none()
                && stun_duration_ms.is_none()
                && stun_timer_remaining_ms == Some(0)
        }
        Some(true) => {
            stun_start_ms.is_some()
                && stun_duration_ms.is_some()
                && stun_timer_remaining_ms.is_some()
                && simulation_time_ms.is_some()
        }
        None => false,
    };
    checks.push(Check::new(
        "phase4j_stun_timer_current_build",
        stun_timer_ok,
        format!(
            "stunned={stunned:?} start={stun_start_ms:?} duration={stun_duration_ms:?} now={simulation_time_ms:?} remaining={stun_timer_remaining_ms:?}"
        ),
    ));

    let game_stats = entity_span_ok
        .then(|| mem.read_u64(entity + layout.game_stats).ok())
        .flatten();
    let game_stats_ptr_ok = game_stats.is_some_and(canonical_aligned);
    checks.push(Check::new(
        "phase4f_game_stats_pointer_sane",
        game_stats_ptr_ok,
        game_stats
            .map(hex64)
            .unwrap_or_else(|| "unreadable_or_null".into()),
    ));

    let game_stats_ok = if let Some(object) = game_stats.filter(|_| game_stats_ptr_ok) {
        let (typed_checks, ok) =
            validate_typed_scriptobject(mem, air, object, &pins.game_stats, "game_stats");
        checks.extend(typed_checks);
        ok
    } else {
        false
    };

    let deaths = game_stats
        .filter(|_| game_stats_ok)
        .and_then(|object| read_u32(mem, object + GAME_STATS_DEATHS_OFFSET));
    checks.push(Check::new(
        "phase4f_deaths_readable",
        deaths.is_some(),
        deaths
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let lives_remaining = configured_starting_lives
        .filter(|starting| *starting > 0)
        .zip(deaths)
        .and_then(|(starting, deaths)| starting.checked_sub(deaths));
    let lives_relation_ok = match (configured_starting_lives, deaths) {
        (Some(0), Some(_)) => true, // training/non-stock configuration: not applicable
        (Some(starting), Some(deaths)) => deaths <= starting,
        _ => false,
    };
    checks.push(Check::new(
        "phase4f_lives_remaining_relation_safe",
        lives_relation_ok,
        format!(
            "starting={} deaths={} remaining={}",
            configured_starting_lives
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            deaths.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
            lives_remaining
                .map(|v| v.to_string())
                .unwrap_or_else(|| "not_applicable".into())
        ),
    ));

    let ok = entity_span_ok
        && entity_native_ok
        && entity_state_ok
        && stunned.is_some()
        && stun_timer_ok
        && game_stats_ok
        && deaths.is_some()
        && configured_starting_lives.is_some()
        && lives_relation_ok;

    EntityStatusSnapshot {
        entity_address: hex64(entity),
        status: if ok {
            "validated_current_build_entity_status"
        } else {
            "invalid_or_partial"
        }
        .into(),
        entity_state_id,
        stunned,
        stun_start_ms,
        stun_duration_ms,
        stun_timer_remaining_ms,
        game_stats_address: game_stats.filter(|_| game_stats_ok).map(hex64),
        deaths,
        configured_starting_lives,
        lives_remaining,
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
    const GAME: u64 = HEAP + 0x1000;
    const ENTITY: u64 = HEAP + 0x3000;
    const STATS: u64 = HEAP + 0x5000;
    const SETTINGS: u64 = HEAP + 0x7000;
    const STATS_VTABLE: u64 = HEAP + 0x9000;
    const SETTINGS_VTABLE: u64 = HEAP + 0xA000;
    const STATS_TRAITS: u64 = HEAP + 0xB000;
    const SETTINGS_TRAITS: u64 = HEAP + 0xC000;
    const SCORING: u64 = HEAP + 0xD000;
    const SCORING_VTABLE: u64 = HEAP + 0xE000;
    const SCORING_TRAITS: u64 = HEAP + 0xF000;
    const SCORING_NAME: u64 = HEAP + 0x11000;
    const SCORING_NAME_DATA: u64 = HEAP + 0x12000;

    fn encoded_bool(selector: u32, value: bool) -> u32 {
        assert!(selector < 24);
        let mut encoded = selector << 24;
        if value {
            encoded |= 1 << selector;
        }
        encoded
    }

    fn fixture(starting_lives: u32, deaths: u32) -> (FakeLiveMemory, ModuleBounds, StatusTypePins) {
        let mut m = FakeLiveMemory::new(4 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(HEAP, 0x20_0000);
        let air = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let native = AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA;

        m.write_u64(ENTITY, native);
        m.write_u32(ENTITY + ENTITY_STATE_ID_OFFSET, 5);
        m.write_u32(
            ENTITY + ENTITY_STUNNED_ENCODED_OFFSET,
            encoded_bool(12, true),
        );
        m.write_u64(ENTITY + ENTITY_GAME_STATS_OFFSET, STATS);

        m.write_u64(STATS, native);
        m.write_u64(STATS + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, STATS_VTABLE);
        m.write_u64(STATS_VTABLE + AVM_VTABLE_TRAITS_OFFSET, STATS_TRAITS);
        m.write_u32(STATS + GAME_STATS_DEATHS_OFFSET, deaths);

        m.write_u64(GAME + GAME_SETTINGS_OFFSET, SETTINGS);
        m.write_u64(SETTINGS, native);
        m.write_u64(SETTINGS + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, SETTINGS_VTABLE);
        m.write_u64(SETTINGS_VTABLE + AVM_VTABLE_TRAITS_OFFSET, SETTINGS_TRAITS);
        m.write_u32(
            SETTINGS + GAME_SETTINGS_STARTING_LIVES_OFFSET,
            starting_lives,
        );
        m.write_u32(SETTINGS + GAME_SETTINGS_SCORE_TO_WIN_OFFSET, 3);
        m.write_u32(SETTINGS + GAME_SETTINGS_ROUND_DURATION_OFFSET, 60);
        m.write_u32(SETTINGS + GAME_SETTINGS_MAX_PLAYERS_OFFSET, 2);
        m.write_u32(SETTINGS + GAME_SETTINGS_GAME_SPEED_OFFSET, 100);
        m.write_u32(SETTINGS + GAME_SETTINGS_DURATION_OFFSET, 180);
        m.write_u32(SETTINGS + GAME_SETTINGS_DAMAGE_RATIO_OFFSET, 100);
        m.write_u64(SETTINGS + GAME_SETTINGS_SCORING_TYPE_OFFSET, SCORING);
        m.write_u32(GAME + GAME_REMAINING_MATCH_SECONDS_OFFSET, 120);
        m.write_u32(GAME + GAME_REMAINING_ROUND_SECONDS_OFFSET, 30);
        m.write_u32(GAME + GAME_STATE_FLAGS_OFFSET, 0x8000);
        m.write_u32(GAME + GAME_SECONDARY_STATE_FLAGS_OFFSET, 0);
        m.write_u32(GAME + GAME_CLOCK_MODE_OFFSET, 0);
        m.write_u32(GAME + GAME_PRIMARY_CURRENT_TIME_OFFSET, 10_000);
        m.write_u32(GAME + GAME_PRIMARY_PREVIOUS_TIME_OFFSET, 9_984);
        m.write_u32(GAME + GAME_ALT_CURRENT_TIME_OFFSET, 20_000);
        m.write_u32(GAME + GAME_ALT_PREVIOUS_TIME_OFFSET, 19_984);
        m.write_u32(ENTITY + ENTITY_STUN_START_MS_OFFSET, 9_700);
        m.write_u32(ENTITY + ENTITY_STUN_DURATION_MS_OFFSET, 500);

        m.write_u64(SCORING, native);
        m.write_u64(SCORING + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, SCORING_VTABLE);
        m.write_u64(SCORING_VTABLE + AVM_VTABLE_TRAITS_OFFSET, SCORING_TRAITS);
        m.write_u32(SCORING + SCORING_TYPE_ID_OFFSET, 8);
        m.write_u64(SCORING + SCORING_TYPE_NAME_STRING_OFFSET, SCORING_NAME);
        m.write_u64(SCORING_NAME + 0x10, SCORING_NAME_DATA);
        m.write_u32(SCORING_NAME + 0x20, 8);
        m.write_u32(SCORING_NAME + 0x24, 0);
        m.write(SCORING_NAME_DATA, b"TRAINING");

        let pins = StatusTypePins {
            game_stats: StatusTypePin {
                qname: "GameStats".into(),
                traits_address: STATS_TRAITS,
                instance_size: 0x130,
            },
            game_settings: StatusTypePin {
                qname: "_-71N".into(),
                traits_address: SETTINGS_TRAITS,
                instance_size: 0x68,
            },
            scoring_type: StatusTypePin {
                qname: "ScoringType".into(),
                traits_address: SCORING_TRAITS,
                instance_size: 0x178,
            },
        };
        (m, air, pins)
    }

    #[test]
    fn decodes_state_stun_deaths_and_remaining_lives() {
        let (mut m, air, pins) = fixture(3, 2);
        let settings = capture_match_life_settings(&mut m, &air, GAME, &pins);
        assert_eq!(settings.status, "validated_current_build_life_settings");
        assert_eq!(settings.configured_starting_lives, Some(3));
        assert_eq!(settings.configured_score_to_win, Some(3));
        assert_eq!(settings.configured_round_duration_seconds, Some(60));
        assert_eq!(settings.configured_max_players, Some(2));
        assert_eq!(settings.configured_game_speed_percent, Some(100));
        assert_eq!(settings.simulation_time_ms, Some(10_000));
        assert_eq!(settings.simulation_previous_time_ms, Some(9_984));
        assert_eq!(
            settings.simulation_clock_source.as_deref(),
            Some("_-j3f/_-V3")
        );
        assert_eq!(settings.configured_duration_seconds, Some(180));
        assert_eq!(settings.configured_damage_ratio_percent, Some(100));
        assert_eq!(settings.scoring_id, Some(8));
        assert_eq!(settings.scoring_name.as_deref(), Some("TRAINING"));
        assert_eq!(settings.remaining_match_seconds, Some(120));
        assert_eq!(settings.remaining_round_seconds, Some(30));
        let s = capture_entity_status(
            &mut m,
            &air,
            ENTITY,
            0x638,
            &pins,
            settings.configured_starting_lives,
            settings.simulation_time_ms,
        );
        assert_eq!(s.status, "validated_current_build_entity_status");
        assert_eq!(s.entity_state_id, Some(5));
        assert_eq!(s.stunned, Some(true));
        assert_eq!(s.stun_start_ms, Some(9_700));
        assert_eq!(s.stun_duration_ms, Some(500));
        assert_eq!(s.stun_timer_remaining_ms, Some(200));
        assert_eq!(s.deaths, Some(2));
        assert_eq!(s.lives_remaining, Some(1));
    }

    #[test]
    fn training_zero_starting_lives_is_valid_but_remaining_is_not_applicable() {
        let (mut m, air, pins) = fixture(0, 258);
        let settings = capture_match_life_settings(&mut m, &air, GAME, &pins);
        let s = capture_entity_status(
            &mut m,
            &air,
            ENTITY,
            0x638,
            &pins,
            settings.configured_starting_lives,
            settings.simulation_time_ms,
        );
        assert_eq!(s.status, "validated_current_build_entity_status");
        assert_eq!(s.deaths, Some(258));
        assert_eq!(s.configured_starting_lives, Some(0));
        assert_eq!(s.lives_remaining, None);
    }

    #[test]
    fn rejects_wrong_game_stats_traits() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u64(STATS_VTABLE + AVM_VTABLE_TRAITS_OFFSET, SETTINGS_TRAITS);
        let s = capture_entity_status(&mut m, &air, ENTITY, 0x638, &pins, Some(3), Some(10_000));
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.deaths.is_none());
    }

    #[test]
    fn rejects_impossible_current_state_id() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u32(
            ENTITY + ENTITY_STATE_ID_OFFSET,
            CURRENT_ENTITY_STATE_ID_MAX + 1,
        );
        let s = capture_entity_status(&mut m, &air, ENTITY, 0x638, &pins, Some(3), Some(10_000));
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.entity_state_id, Some(10));
    }

    #[test]
    fn rejects_invalid_stun_boolean_selector() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u32(ENTITY + ENTITY_STUNNED_ENCODED_OFFSET, 31 << 24);
        let s = capture_entity_status(&mut m, &air, ENTITY, 0x638, &pins, Some(3), Some(10_000));
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.stunned, None);
    }

    #[test]
    fn rejects_wrong_game_settings_traits() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u64(SETTINGS_VTABLE + AVM_VTABLE_TRAITS_OFFSET, STATS_TRAITS);
        let s = capture_match_life_settings(&mut m, &air, GAME, &pins);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.configured_starting_lives.is_none());
    }

    #[test]
    fn rejects_wrong_scoring_type_traits() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u64(SCORING_VTABLE + AVM_VTABLE_TRAITS_OFFSET, STATS_TRAITS);
        let s = capture_match_life_settings(&mut m, &air, GAME, &pins);
        assert_eq!(s.status, "invalid_or_partial");
        assert!(s.scoring_id.is_none());
    }

    #[test]
    fn rejects_countdown_beyond_configured_duration() {
        let (mut m, air, pins) = fixture(3, 1);
        m.write_u32(GAME + GAME_REMAINING_MATCH_SECONDS_OFFSET, 187);
        let s = capture_match_life_settings(&mut m, &air, GAME, &pins);
        assert_eq!(s.status, "invalid_or_partial");
        assert_eq!(s.configured_duration_seconds, Some(180));
        assert_eq!(s.remaining_match_seconds, Some(187));
    }

    #[test]
    fn current_build_reads_migrated_settings_timers_and_both_clocks() {
        use crate::live::runtime::entity_layout::ENTITY_LAYOUT_25942757;
        let (mut mem, air, pins) = fixture(3, 1);
        mem.write_u64(GAME + 0x540, 0); // stale root must not work
        mem.write_u64(GAME + 0x558, SETTINGS);
        mem.write_u32(GAME + 0x130, 120);
        mem.write_u32(GAME + 0x190, 30);
        mem.write_u32(GAME + 0x218, 0x8000);
        mem.write_u32(GAME + 0x214, 0);
        mem.write_u32(GAME + 0x1A8, 0);
        mem.write_u32(GAME + 0x16C, 10_000);
        mem.write_u32(GAME + 0x178, 9_984);
        mem.write_u32(GAME + 0x128, 20_000);
        mem.write_u32(GAME + 0x138, 19_984);
        let current = capture_match_life_settings_with_layout(
            &mut mem,
            &air,
            GAME,
            &pins,
            &ENTITY_LAYOUT_25942757,
        );
        assert_eq!(current.status, "validated_current_build_life_settings");
        assert_eq!(current.configured_starting_lives, Some(3));
        assert_eq!(current.remaining_match_seconds, Some(120));
        assert_eq!(current.remaining_round_seconds, Some(30));
        assert_eq!(current.simulation_time_ms, Some(10_000));
        assert_eq!(current.simulation_previous_time_ms, Some(9_984));
        mem.write_u32(GAME + 0x218, 0);
        let alternate = capture_match_life_settings_with_layout(
            &mut mem,
            &air,
            GAME,
            &pins,
            &ENTITY_LAYOUT_25942757,
        );
        assert_eq!(alternate.simulation_time_ms, Some(20_000));
        assert_eq!(alternate.simulation_previous_time_ms, Some(19_984));
        assert_ne!(
            capture_match_life_settings(&mut mem, &air, GAME, &pins).status,
            "validated_current_build_life_settings"
        );
    }
}
