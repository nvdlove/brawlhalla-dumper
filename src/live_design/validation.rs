#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Pure validation evidence model and scoring for runtime candidates.
//!
//! Every fact carries transparent per-check outcomes; no field becomes
//! `confirmed` from a single source. `EntityValidator` implements the
//! documented Level 1-4 checks (span, vtable, field reads, game relation,
//! roster membership) for an Entity candidate using only a `MemoryReader`
//! (FakeMemory in Phase 3A). No OS call is made here.

use crate::live_design::address::{AbsoluteAddress, ObjectFieldOffset};
use crate::live_design::epoch::RuntimeEpoch;
use crate::live_design::memory::{
    read_f64, read_ptr, read_u32, MemoryReader, RegionProtection, ENTITY_MIN_SPAN,
};

/// Per-check outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckOutcome {
    Pass,
    Fail,
    Unknown,
}

/// One named check with evidence.
#[derive(Debug, Clone)]
pub struct CheckResult {
    pub check: String,
    pub result: CheckOutcome,
    pub evidence: String,
}

impl CheckResult {
    fn pass(check: &str, evidence: &str) -> Self {
        Self {
            check: check.into(),
            result: CheckOutcome::Pass,
            evidence: evidence.into(),
        }
    }
    fn fail(check: &str, evidence: &str) -> Self {
        Self {
            check: check.into(),
            result: CheckOutcome::Fail,
            evidence: evidence.into(),
        }
    }
}

/// Candidate status vocabulary (documented in RUNTIME_VALIDATION_RULES.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateStatus {
    ConfirmedForSnapshot,
    HighConfidence,
    Candidate,
    Stale,
    Rejected,
    Unreadable,
}

impl CandidateStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            CandidateStatus::ConfirmedForSnapshot => "confirmed_for_snapshot",
            CandidateStatus::HighConfidence => "high_confidence",
            CandidateStatus::Candidate => "candidate",
            CandidateStatus::Stale => "stale",
            CandidateStatus::Rejected => "rejected",
            CandidateStatus::Unreadable => "unreadable",
        }
    }
}

/// Confidence level for a validation fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// One validation fact: name, address, category, sources, checks, status.
#[derive(Debug, Clone)]
pub struct ValidationEvidence {
    pub name: String,
    pub address: String,
    pub category: String,
    pub sources: Vec<String>,
    pub status: CandidateStatus,
    pub confidence: Confidence,
    pub checks: Vec<CheckResult>,
    pub epoch: RuntimeEpoch,
    pub notes: Vec<String>,
}

/// Static baseline field offsets for Entity candidates.
pub const ENTITY_GAME_OFFSET: u64 = 0x518;
pub const ENTITY_PLAYER_ID_OFFSET: u64 = 0x170;
pub const ENTITY_ENTITY_ID_OFFSET: u64 = 0x25C;
pub const ENTITY_TEAM_INDEX_OFFSET: u64 = 0x1B0;
pub const ENTITY_DAMAGE_OFFSET: u64 = 0x5D8;

/// Entity candidate validation (Level 1-4 of the validation hierarchy).
#[derive(Debug, Clone)]
pub struct EntityValidator {
    /// Expected GameType pointer; when set, the candidate's Game field must
    /// equal it (Level 4 relationship check).
    pub expected_game: Option<AbsoluteAddress>,
    /// Roster membership; when set, the candidate must appear in it.
    pub roster: Option<Vec<AbsoluteAddress>>,
    /// Minimum readable object span.
    pub required_span: usize,
}

impl Default for EntityValidator {
    fn default() -> Self {
        Self {
            expected_game: None,
            roster: None,
            required_span: ENTITY_MIN_SPAN,
        }
    }
}

impl EntityValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_game(mut self, game: AbsoluteAddress) -> Self {
        self.expected_game = Some(game);
        self
    }

    pub fn with_roster(mut self, roster: Vec<AbsoluteAddress>) -> Self {
        self.roster = Some(roster);
        self
    }

    /// Validate an Entity candidate. Never panics: every failure is a
    /// structured `ValidationEvidence` with per-check detail.
    pub fn validate<M: MemoryReader>(
        &self,
        mem: &M,
        address: AbsoluteAddress,
        epoch: RuntimeEpoch,
    ) -> ValidationEvidence {
        let mut checks = Vec::new();
        let mut notes = Vec::new();

        // Level 1: object span readable.
        let span_ok = match mem.is_readable(address, self.required_span) {
            Ok(true) => {
                checks.push(CheckResult::pass(
                    "object_span_readable",
                    &format!(
                        "0x{:x}..0x{:x} readable",
                        address.0,
                        address.0 + self.required_span as u64
                    ),
                ));
                true
            }
            Ok(false) => {
                checks.push(CheckResult::fail(
                    "object_span_readable",
                    "span outside readable regions",
                ));
                false
            }
            Err(e) => {
                checks.push(CheckResult::fail("object_span_readable", &format!("{e:?}")));
                false
            }
        };
        if !span_ok {
            return finish_evidence(
                "Entity",
                address,
                vec!["static_as3".into(), "direct_abc".into()],
                CandidateStatus::Unreadable,
                Confidence::Low,
                checks,
                epoch,
                notes,
            );
        }

        // Level 2: vtable plausibility.
        let vtable = read_ptr(mem, address);
        let vtable_ok = match vtable {
            Ok(v)
                if v != 0
                    && AbsoluteAddress(v).is_canonical_user()
                    && points_into_executable(mem, v) =>
            {
                checks.push(CheckResult::pass(
                    "vtable_plausible",
                    &format!("0x{v:x} into executable region"),
                ));
                true
            }
            Ok(v) => {
                checks.push(CheckResult::fail(
                    "vtable_plausible",
                    &format!("0x{v:x} not into an executable region"),
                ));
                false
            }
            Err(e) => {
                checks.push(CheckResult::fail("vtable_plausible", &format!("{e:?}")));
                false
            }
        };
        if !vtable_ok {
            return finish_evidence(
                "Entity",
                address,
                vec!["static_as3".into(), "direct_abc".into()],
                CandidateStatus::Stale,
                Confidence::Low,
                checks,
                epoch,
                notes,
            );
        }

        // Level 3: required fields readable (the Game pointer is 8 bytes).
        let game_ptr = read_pointer_field(
            mem,
            address,
            ENTITY_GAME_OFFSET,
            "game_pointer",
            &mut checks,
        );
        read_field(
            mem,
            address,
            ENTITY_PLAYER_ID_OFFSET,
            "player_id",
            &mut checks,
        );
        read_field(
            mem,
            address,
            ENTITY_ENTITY_ID_OFFSET,
            "entity_id",
            &mut checks,
        );
        read_field(
            mem,
            address,
            ENTITY_TEAM_INDEX_OFFSET,
            "team_index",
            &mut checks,
        );

        // Damage must be a finite double.
        match field_addr(address, ENTITY_DAMAGE_OFFSET) {
            Some(damage_addr) => match read_f64(mem, damage_addr) {
                Ok(d) if d.is_finite() => {
                    checks.push(CheckResult::pass(
                        "damage_finite_double",
                        &format!("{d} at 0x{:x}", damage_addr.0),
                    ));
                }
                Ok(d) => {
                    checks.push(CheckResult::fail(
                        "damage_finite_double",
                        &format!("non-finite {d}"),
                    ));
                    notes.push(
                        "damage being finite is a consistency check, not identity proof".into(),
                    );
                }
                Err(e) => checks.push(CheckResult::fail("damage_finite_double", &format!("{e:?}"))),
            },
            None => checks.push(CheckResult::fail("damage_finite_double", "offset overflow")),
        }

        // Level 4: game relation + roster membership.
        let game_consistent = match (self.expected_game, game_ptr) {
            (Some(expected), Ok(actual)) if actual == expected.0 => {
                checks.push(CheckResult::pass(
                    "game_relation_consistent",
                    &format!("0x{actual:x} == expected 0x{:x}", expected.0),
                ));
                true
            }
            (Some(expected), Ok(actual)) => {
                checks.push(CheckResult::fail(
                    "game_relation_consistent",
                    &format!("0x{actual:x} != expected 0x{:x}", expected.0),
                ));
                false
            }
            (Some(_), Err(_)) => {
                checks.push(CheckResult::fail(
                    "game_relation_consistent",
                    "game pointer unreadable",
                ));
                false
            }
            (None, Ok(actual)) => {
                checks.push(CheckResult::pass(
                    "game_pointer_readable",
                    &format!("0x{actual:x}"),
                ));
                true
            }
            (None, Err(e)) => {
                checks.push(CheckResult::fail(
                    "game_pointer_readable",
                    &format!("{e:?}"),
                ));
                false
            }
        };

        let in_roster = match &self.roster {
            Some(roster) => {
                let present = roster.contains(&address);
                if present {
                    checks.push(CheckResult::pass(
                        "appears_in_roster",
                        &format!("0x{:x} among {} element(s)", address.0, roster.len()),
                    ));
                } else {
                    checks.push(CheckResult::fail(
                        "appears_in_roster",
                        "not among roster elements",
                    ));
                }
                present
            }
            None => false,
        };

        let (status, confidence) = classify(&checks, game_consistent, in_roster);
        finish_evidence(
            "Entity",
            address,
            vec![
                "static_as3".into(),
                "direct_abc".into(),
                "historical_tamarin".into(),
                "runtime_read".into(),
                "cross_object_relationship".into(),
            ],
            status,
            confidence,
            checks,
            epoch,
            notes,
        )
    }
}

/// Read one 8-byte pointer field, pushing a pass/fail check.
fn read_pointer_field<M: MemoryReader>(
    mem: &M,
    base: AbsoluteAddress,
    offset: u64,
    check_name: &str,
    checks: &mut Vec<CheckResult>,
) -> Result<u64, crate::live_design::memory::MemoryError> {
    let Some(addr) = field_addr(base, offset) else {
        checks.push(CheckResult::fail(check_name, "offset overflow"));
        return Err(crate::live_design::memory::MemoryError::Unreadable {
            address: base.0,
            size: 8,
            reason: "offset overflow".into(),
        });
    };
    match read_ptr(mem, addr) {
        Ok(v) => {
            checks.push(CheckResult::pass(
                check_name,
                &format!("0x{v:x} at 0x{:x}", addr.0),
            ));
            Ok(v)
        }
        Err(e) => {
            checks.push(CheckResult::fail(check_name, &format!("{e:?}")));
            Err(e)
        }
    }
}

/// Read one u32 field, pushing a pass/fail check (evidence only).
fn read_field<M: MemoryReader>(
    mem: &M,
    base: AbsoluteAddress,
    offset: u64,
    check_name: &str,
    checks: &mut Vec<CheckResult>,
) {
    let Some(addr) = field_addr(base, offset) else {
        checks.push(CheckResult::fail(check_name, "offset overflow"));
        return;
    };
    match read_u32(mem, addr) {
        Ok(v) => checks.push(CheckResult::pass(
            check_name,
            &format!("{v} at 0x{:x}", addr.0),
        )),
        Err(e) => checks.push(CheckResult::fail(check_name, &format!("{e:?}"))),
    }
}

fn field_addr(address: AbsoluteAddress, offset: u64) -> Option<AbsoluteAddress> {
    let off = ObjectFieldOffset(u32::try_from(offset).ok()?);
    address.checked_add_field(off)
}

/// Whether `ptr` points into an executable mapped region (Level 2).
fn points_into_executable<M: MemoryReader>(mem: &M, ptr: u64) -> bool {
    mem.regions()
        .iter()
        .any(|r| r.protection == RegionProtection::Execute && r.contains_span(ptr, 8))
}

/// Deterministic status decision over the collected checks.
fn classify(
    checks: &[CheckResult],
    game_consistent: bool,
    in_roster: bool,
) -> (CandidateStatus, Confidence) {
    let fails = checks
        .iter()
        .filter(|c| c.result == CheckOutcome::Fail)
        .count();
    if !game_consistent {
        return (CandidateStatus::Rejected, Confidence::Low);
    }
    if fails == 0 {
        if in_roster {
            (CandidateStatus::ConfirmedForSnapshot, Confidence::High)
        } else {
            (CandidateStatus::HighConfidence, Confidence::High)
        }
    } else if fails == 1 {
        // A single soft failure (e.g. non-finite damage) downgrades but does
        // not reject — supporting evidence is never identity proof.
        (CandidateStatus::Candidate, Confidence::Medium)
    } else {
        (CandidateStatus::Stale, Confidence::Low)
    }
}

#[allow(clippy::too_many_arguments)] // evidence builder; mirrors the documented schema
fn finish_evidence(
    name: &str,
    address: AbsoluteAddress,
    sources: Vec<String>,
    status: CandidateStatus,
    confidence: Confidence,
    checks: Vec<CheckResult>,
    epoch: RuntimeEpoch,
    notes: Vec<String>,
) -> ValidationEvidence {
    ValidationEvidence {
        name: name.into(),
        address: format!("0x{:X}", address.0),
        category: "entity_candidate".into(),
        sources,
        status,
        confidence,
        checks,
        epoch,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live_design::memory::{FakeWorld, VECTOR_LENGTH_OFFSET};

    fn world() -> FakeWorld {
        FakeWorld::build()
    }

    #[test]
    fn valid_roster_entity_is_confirmed_for_snapshot() {
        let w = world();
        let game = AbsoluteAddress(w.game_addr);
        let roster: Vec<AbsoluteAddress> =
            w.entity_addrs.iter().map(|a| AbsoluteAddress(*a)).collect();
        let v = EntityValidator::new()
            .with_game(game)
            .with_roster(roster)
            .validate(
                &w.mem,
                AbsoluteAddress(w.entity_addrs[0]),
                RuntimeEpoch::new(),
            );
        assert_eq!(v.status, CandidateStatus::ConfirmedForSnapshot);
        assert_eq!(v.confidence, Confidence::High);
        assert!(v.checks.iter().all(|c| c.result == CheckOutcome::Pass));
    }

    #[test]
    fn valid_entity_without_roster_is_high_confidence() {
        let w = world();
        let v = EntityValidator::new()
            .with_game(AbsoluteAddress(w.game_addr))
            .validate(
                &w.mem,
                AbsoluteAddress(w.entity_addrs[1]),
                RuntimeEpoch::new(),
            );
        assert_eq!(v.status, CandidateStatus::HighConfidence);
    }

    #[test]
    fn broken_vtable_marks_stale() {
        let mut w = world();
        w.break_entity_vtable(0);
        let v = EntityValidator::new().validate(
            &w.mem,
            AbsoluteAddress(w.entity_addrs[0]),
            RuntimeEpoch::new(),
        );
        assert_eq!(v.status, CandidateStatus::Stale);
        assert!(v
            .checks
            .iter()
            .any(|c| c.check == "vtable_plausible" && c.result == CheckOutcome::Fail));
    }

    #[test]
    fn mismatched_game_pointer_rejects_candidate() {
        let mut w = world();
        w.point_entity_game_elsewhere(0);
        let v = EntityValidator::new()
            .with_game(AbsoluteAddress(w.game_addr))
            .validate(
                &w.mem,
                AbsoluteAddress(w.entity_addrs[0]),
                RuntimeEpoch::new(),
            );
        assert_eq!(v.status, CandidateStatus::Rejected);
        assert!(v
            .checks
            .iter()
            .any(|c| c.check == "game_relation_consistent" && c.result == CheckOutcome::Fail));
    }

    #[test]
    fn nan_damage_downgrades_to_candidate() {
        let mut w = world();
        w.nan_damage(0);
        let v = EntityValidator::new()
            .with_game(AbsoluteAddress(w.game_addr))
            .validate(
                &w.mem,
                AbsoluteAddress(w.entity_addrs[0]),
                RuntimeEpoch::new(),
            );
        assert_eq!(v.status, CandidateStatus::Candidate);
        assert_eq!(v.confidence, Confidence::Medium);
    }

    #[test]
    fn unmapped_candidate_is_unreadable() {
        let w = world();
        let v = EntityValidator::new().validate(
            &w.mem,
            AbsoluteAddress(0x0000_7FF8_0000_0000),
            RuntimeEpoch::new(),
        );
        assert_eq!(v.status, CandidateStatus::Unreadable);
    }

    #[test]
    fn entity_not_in_roster_is_not_confirmed() {
        let w = world();
        let v = EntityValidator::new()
            .with_game(AbsoluteAddress(w.game_addr))
            .with_roster(vec![AbsoluteAddress(w.entity_addrs[0])])
            .validate(
                &w.mem,
                AbsoluteAddress(w.entity_addrs[1]),
                RuntimeEpoch::new(),
            );
        // Game relation is correct but the candidate is absent from the
        // roster: supporting evidence only, never identity proof.
        assert_eq!(v.status, CandidateStatus::Candidate);
        assert_eq!(v.confidence, Confidence::Medium);
        assert!(v
            .checks
            .iter()
            .any(|c| c.check == "appears_in_roster" && c.result == CheckOutcome::Fail));
    }

    #[test]
    fn zero_length_roster_has_no_elements_to_validate() {
        let mut w = world();
        w.set_roster_length(0);
        let len = crate::live_design::memory::read_u32(
            &w.mem,
            AbsoluteAddress(w.roster_vec_addr + VECTOR_LENGTH_OFFSET),
        )
        .unwrap();
        assert_eq!(len, 0);
    }
}
