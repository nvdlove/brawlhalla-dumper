//! `live design-check` — exercise the Phase 3A read-only live-memory design
//! on deterministic fake memory.
//!
//! Performs no process access: the fake world is built in-memory, validation
//! runs through `FakeMemory`, and every number in the report is a pure
//! function of the input. The report is deterministic.

use crate::live_design::address::AbsoluteAddress;
use crate::live_design::address::{
    AbcSlotId, ModuleBase, ModuleRva, ObjectFieldOffset, PointerChainStep, PoolIndex, VtableRva,
    VtableSlot,
};
use crate::live_design::epoch::RuntimeEpoch;
use crate::live_design::fingerprint::{
    AirFingerprint, AnchorProfileStatus, ModuleRef, ProcessFingerprint, RuntimeFingerprint,
};
use crate::live_design::memory::{read_u32, FakeWorld, VECTOR_LENGTH_OFFSET};
use crate::live_design::snapshot::{
    decide_snapshot, root_identity_stable, SnapshotDecision, SnapshotPolicy,
};
use crate::live_design::state::{transition, RuntimeState, StateEvent};
use crate::live_design::validation::{CheckOutcome, Confidence, EntityValidator};
use std::io::Write;

/// Run the design self-check and write a deterministic JSON report.
pub fn run(out: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut epoch = RuntimeEpoch::new();
    let world = FakeWorld::build();
    let game = AbsoluteAddress(world.game_addr);
    let roster: Vec<AbsoluteAddress> = world
        .entity_addrs
        .iter()
        .map(|a| AbsoluteAddress(*a))
        .collect();

    // 1) Entity validation against the fake roster.
    let mut entity_validation = Vec::new();
    for (i, addr) in world.entity_addrs.iter().enumerate() {
        let v = EntityValidator::new()
            .with_game(game)
            .with_roster(roster.clone())
            .validate(&world.mem, AbsoluteAddress(*addr), epoch);
        if i == 0 {
            epoch.next_snapshot();
        }
        entity_validation.push(serde_json::json!({
            "candidate": format!("0x{:X}", addr),
            "status": v.status.as_str(),
            "confidence": match v.confidence {
                Confidence::High => "high",
                Confidence::Medium => "medium",
                Confidence::Low => "low",
            },
            "checks_passed": v.checks.iter().filter(|c| c.result == CheckOutcome::Pass).count(),
            "checks_failed": v.checks.iter().filter(|c| c.result == CheckOutcome::Fail).count(),
            "checks": v.checks.iter().map(|c| serde_json::json!({
                "check": c.check.clone(),
                "result": match c.result {
                    CheckOutcome::Pass => "pass",
                    CheckOutcome::Fail => "fail",
                    CheckOutcome::Unknown => "unknown",
                },
                "evidence": c.evidence.clone(),
            })).collect::<Vec<_>>(),
        }));
    }

    // 2) State machine: canonical pipeline from NoProcess to LocalPlayerValidated.
    let mut pipeline = Vec::new();
    let mut s = RuntimeState::NoProcess;
    for ev in [
        StateEvent::ProcessSpawned,
        StateEvent::ModulesDiscovered,
        StateEvent::AnchorCandidate,
        StateEvent::AnchorValidated,
        StateEvent::GameTypeChanged,
        StateEvent::GameValidated,
        StateEvent::RosterCandidateFound,
        StateEvent::RosterValidated,
        StateEvent::LocalPlayerValidated,
    ] {
        s = transition(s, ev);
        pipeline.push(s.as_str().to_string());
    }
    epoch.bump_match();

    // 3) Snapshot consistency + bounded retry.
    let stable = root_identity_stable(&world.mem, AbsoluteAddress(world.game_addr), 8)?;
    let policy = SnapshotPolicy::default();
    let decision = match decide_snapshot(0, stable, &policy) {
        SnapshotDecision::Accept => "accept",
        SnapshotDecision::Retry { .. } => "retry",
        SnapshotDecision::GiveUp => "give_up",
    };
    let torn_decision = match decide_snapshot(0, false, &policy) {
        SnapshotDecision::Accept => "accept".to_string(),
        SnapshotDecision::Retry { retries_left } => format!("retry({retries_left} left)"),
        SnapshotDecision::GiveUp => "give_up".to_string(),
    };

    // 4) Runtime fingerprint trust policy (design self-check).
    let fp = RuntimeFingerprint {
        schema_version: "1".into(),
        captured_at_utc: "design-check".into(),
        process: ProcessFingerprint {
            pid: 0,
            start_time: String::new(),
            architecture: "x86_64".into(),
            executable_path: String::new(),
            exe_sha256: "aa".repeat(32),
            pe_timestamp: 0,
            size_of_image: 0x10_0000,
            file_version: String::new(),
        },
        air: AirFingerprint {
            module_name: "Adobe AIR.dll".into(),
            module_path: String::new(),
            module_base: "0x7FF600000000".into(),
            module_size: 0x200_0000,
            sha256: "bb".repeat(32),
            pe_timestamp: 0,
            file_version: String::new(),
        },
        other_modules: vec![ModuleRef {
            name: "game.exe".into(),
            base: "0x7FF640000000".into(),
            size: 0x10_0000,
        }],
        anchor_profile: "design-profile".into(),
        anchor_profile_status: AnchorProfileStatus::UnknownBuild,
    };

    // 5) Typed address arithmetic self-check.
    let base = ModuleBase(world.air_base);
    let slot_addr = base
        .checked_add_rva(ModuleRva(0x121_9040))
        .map(|a| format!("0x{:X}", a.0));
    let overflow_none = base.checked_add_rva(ModuleRva(u64::MAX)).is_none();
    let vtable_entry = VtableRva(0xECCA78)
        .checked_entry_rva(VtableSlot(2))
        .map(|v| format!("0x{:X}", v));
    let field_add = AbsoluteAddress(0x1000)
        .checked_add_field(ObjectFieldOffset(0x5D8))
        .map(|a| format!("0x{:X}", a.0));
    let step_add = AbsoluteAddress(0x1000)
        .checked_add_step(PointerChainStep(8))
        .map(|a| format!("0x{:X}", a.0));
    // Category markers: constructing each wrapper proves the categories exist
    // and are distinct types (no generic arithmetic can mix them).
    let _slot_ids = [AbcSlotId(1), AbcSlotId(2)];
    let _pool_indices = [PoolIndex(0), PoolIndex(1)];

    // 6) Roster vector internals read through the fake.
    let roster_len = read_u32(
        &world.mem,
        AbsoluteAddress(world.roster_vec_addr + VECTOR_LENGTH_OFFSET),
    )?;

    let report = serde_json::json!({
        "schema_version": "1",
        "entity_validation": entity_validation,
        "state_machine": {
            "pipeline": pipeline,
            "final_state": s.as_str(),
        },
        "snapshot": {
            "stable_identity": stable,
            "decision": decision,
            "simulated_torn_decision": torn_decision,
            "max_retries": policy.max_retries,
        },
        "epoch": {
            "process_epoch": epoch.process_epoch,
            "module_epoch": epoch.module_epoch,
            "match_epoch": epoch.match_epoch,
            "snapshot_sequence": epoch.snapshot_sequence,
        },
        "roster": {
            "vector_length_offset": "0x20",
            "length": roster_len,
            "element_count": world.entity_addrs.len(),
        },
        "fingerprint": {
            "well_formed": fp.is_well_formed(),
            "anchors_trusted": fp.anchors_trusted(),
            "profile_status": fp.anchor_profile_status.as_str(),
        },
        "typed_addresses": {
            "module_base_plus_rva": slot_addr,
            "checked_overflow_returns_none": overflow_none,
            "vtable_slot_entry": vtable_entry,
            "object_field_offset_add": field_add,
            "pointer_chain_step_add": step_add,
            "categories": [
                "AbsoluteAddress", "ModuleBase", "ModuleRva", "ObjectFieldOffset",
                "PointerChainStep", "VtableRva", "VtableSlot", "AbcSlotId", "PoolIndex",
            ],
        },
        "warnings": []
    });

    let mut f = std::fs::File::create(out)?;
    f.write_all(serde_json::to_string_pretty(&report)?.as_bytes())?;
    f.write_all(b"\n")?;
    println!(
        "live-design-check: {} entity result(s), final state {} -> {}",
        entity_validation.len(),
        s.as_str(),
        out.display()
    );
    Ok(())
}
