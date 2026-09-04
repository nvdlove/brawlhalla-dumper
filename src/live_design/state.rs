#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Stale-pointer runtime state machine.
//!
//! Every transition is explicit. No absolute addresses are ever persisted
//! across process restarts; a PID/start-time change returns to `NoProcess`
//! and invalidates everything. Transitions not listed in the documented table
//! are no-ops so spurious events never corrupt an established pipeline.

/// All runtime pipeline states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeState {
    NoProcess,
    ProcessFound,
    ModulesFingerprinting,
    ModulesReady,
    RuntimeAnchorCandidate,
    RuntimeValidated,
    NoActiveMatch,
    GameCandidate,
    GameValidated,
    RosterCandidate,
    RosterValidated,
    LocalPlayerValidated,
    Stale,
    ReadError,
    BuildMismatch,
}

impl RuntimeState {
    pub fn as_str(&self) -> &'static str {
        match self {
            RuntimeState::NoProcess => "NoProcess",
            RuntimeState::ProcessFound => "ProcessFound",
            RuntimeState::ModulesFingerprinting => "ModulesFingerprinting",
            RuntimeState::ModulesReady => "ModulesReady",
            RuntimeState::RuntimeAnchorCandidate => "RuntimeAnchorCandidate",
            RuntimeState::RuntimeValidated => "RuntimeValidated",
            RuntimeState::NoActiveMatch => "NoActiveMatch",
            RuntimeState::GameCandidate => "GameCandidate",
            RuntimeState::GameValidated => "GameValidated",
            RuntimeState::RosterCandidate => "RosterCandidate",
            RuntimeState::RosterValidated => "RosterValidated",
            RuntimeState::LocalPlayerValidated => "LocalPlayerValidated",
            RuntimeState::Stale => "Stale",
            RuntimeState::ReadError => "ReadError",
            RuntimeState::BuildMismatch => "BuildMismatch",
        }
    }
}

/// Events that drive the state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateEvent {
    /// Process identified (PID + start time captured).
    ProcessSpawned,
    /// PID or start time changed, or the process exited.
    ProcessDied,
    /// Process + module enumeration completed; fingerprinting begins.
    ModulesDiscovered,
    /// AIR module base/hash changed — every RVA-derived address is invalid.
    ModuleFingerprintChanged,
    /// A runtime anchor candidate passed level-0/1 checks.
    AnchorCandidate,
    /// Independent anchor cross-checks succeeded.
    AnchorValidated,
    /// Anchor failed validation — return to fingerprinting.
    AnchorInvalidated,
    /// A GameType pointer was observed (possibly changed).
    GameTypeChanged,
    /// GameType passed structure + relationship validation.
    GameValidated,
    /// A roster Vector candidate was located.
    RosterCandidateFound,
    /// Roster passed layout + element validation.
    RosterValidated,
    /// Local player belongs to the roster and passes Entity validation.
    LocalPlayerValidated,
    /// Roster length became 0 (no active match).
    RosterEmpty,
    /// A match reappeared after `NoActiveMatch`.
    RosterRecovered,
    /// A bounded read failed (transient or fatal).
    ReadFailure,
    /// A vtable/readability failure or an orphaned local player.
    StaleDetected,
    /// The build fingerprint is unknown or mismatched.
    BuildMismatchDetected,
}

/// Documented canonical transitions. Pairs not listed are no-ops.
pub fn transition(state: RuntimeState, event: StateEvent) -> RuntimeState {
    match (state, event) {
        // Process lifecycle
        (RuntimeState::NoProcess, StateEvent::ProcessSpawned) => RuntimeState::ProcessFound,
        (_, StateEvent::ProcessDied) => RuntimeState::NoProcess,
        (RuntimeState::NoProcess, _) => RuntimeState::NoProcess, // ignore events without a process
        // Module fingerprinting
        (RuntimeState::ProcessFound, StateEvent::ModulesDiscovered) => {
            RuntimeState::ModulesFingerprinting
        }
        (_, StateEvent::ModuleFingerprintChanged) => RuntimeState::ModulesFingerprinting,
        // Runtime anchors
        (RuntimeState::ModulesFingerprinting, StateEvent::AnchorCandidate) => {
            RuntimeState::RuntimeAnchorCandidate
        }
        (RuntimeState::RuntimeAnchorCandidate, StateEvent::AnchorValidated) => {
            RuntimeState::RuntimeValidated
        }
        (
            RuntimeState::RuntimeAnchorCandidate | RuntimeState::RuntimeValidated,
            StateEvent::AnchorInvalidated,
        ) => RuntimeState::ModulesFingerprinting,
        // Match lifecycle
        (
            RuntimeState::RuntimeValidated | RuntimeState::GameValidated,
            StateEvent::GameTypeChanged,
        ) => RuntimeState::GameCandidate,
        (RuntimeState::GameCandidate, StateEvent::GameValidated) => RuntimeState::GameValidated,
        // Roster / local player
        (RuntimeState::GameValidated, StateEvent::RosterCandidateFound) => {
            RuntimeState::RosterCandidate
        }
        (RuntimeState::RosterCandidate, StateEvent::RosterValidated) => {
            RuntimeState::RosterValidated
        }
        (RuntimeState::RosterValidated, StateEvent::LocalPlayerValidated) => {
            RuntimeState::LocalPlayerValidated
        }
        (
            RuntimeState::GameValidated
            | RuntimeState::RosterCandidate
            | RuntimeState::RosterValidated
            | RuntimeState::LocalPlayerValidated,
            StateEvent::RosterEmpty,
        ) => RuntimeState::NoActiveMatch,
        (RuntimeState::NoActiveMatch, StateEvent::RosterRecovered) => RuntimeState::RosterCandidate,
        // Errors (after the NoProcess guard so a dead process always wins)
        (_, StateEvent::ReadFailure) => RuntimeState::ReadError,
        (_, StateEvent::StaleDetected) => RuntimeState::Stale,
        (_, StateEvent::BuildMismatchDetected) => RuntimeState::BuildMismatch,
        // Unknown pairs: no-op.
        (s, _) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_pipeline_reaches_local_player() {
        let mut s = RuntimeState::NoProcess;
        s = transition(s, StateEvent::ProcessSpawned);
        assert_eq!(s, RuntimeState::ProcessFound);
        s = transition(s, StateEvent::ModulesDiscovered);
        assert_eq!(s, RuntimeState::ModulesFingerprinting);
        s = transition(s, StateEvent::AnchorCandidate);
        assert_eq!(s, RuntimeState::RuntimeAnchorCandidate);
        s = transition(s, StateEvent::AnchorValidated);
        assert_eq!(s, RuntimeState::RuntimeValidated);
        s = transition(s, StateEvent::GameTypeChanged);
        assert_eq!(s, RuntimeState::GameCandidate);
        s = transition(s, StateEvent::GameValidated);
        assert_eq!(s, RuntimeState::GameValidated);
        s = transition(s, StateEvent::RosterCandidateFound);
        assert_eq!(s, RuntimeState::RosterCandidate);
        s = transition(s, StateEvent::RosterValidated);
        assert_eq!(s, RuntimeState::RosterValidated);
        s = transition(s, StateEvent::LocalPlayerValidated);
        assert_eq!(s, RuntimeState::LocalPlayerValidated);
    }

    #[test]
    fn process_died_resets_everything_from_any_state() {
        for state in [
            RuntimeState::RuntimeValidated,
            RuntimeState::GameValidated,
            RuntimeState::RosterValidated,
            RuntimeState::LocalPlayerValidated,
            RuntimeState::Stale,
            RuntimeState::ReadError,
            RuntimeState::BuildMismatch,
        ] {
            assert_eq!(
                transition(state, StateEvent::ProcessDied),
                RuntimeState::NoProcess,
                "{state:?} must reset to NoProcess"
            );
        }
    }

    #[test]
    fn module_change_reenters_fingerprinting() {
        assert_eq!(
            transition(
                RuntimeState::RuntimeValidated,
                StateEvent::ModuleFingerprintChanged
            ),
            RuntimeState::ModulesFingerprinting
        );
        assert_eq!(
            transition(
                RuntimeState::GameValidated,
                StateEvent::ModuleFingerprintChanged
            ),
            RuntimeState::ModulesFingerprinting
        );
    }

    #[test]
    fn anchor_invalidation_returns_to_fingerprinting() {
        assert_eq!(
            transition(
                RuntimeState::RuntimeAnchorCandidate,
                StateEvent::AnchorInvalidated
            ),
            RuntimeState::ModulesFingerprinting
        );
        assert_eq!(
            transition(
                RuntimeState::RuntimeValidated,
                StateEvent::AnchorInvalidated
            ),
            RuntimeState::ModulesFingerprinting
        );
    }

    #[test]
    fn empty_roster_means_no_active_match() {
        for state in [
            RuntimeState::GameValidated,
            RuntimeState::RosterCandidate,
            RuntimeState::RosterValidated,
            RuntimeState::LocalPlayerValidated,
        ] {
            assert_eq!(
                transition(state, StateEvent::RosterEmpty),
                RuntimeState::NoActiveMatch
            );
        }
        assert_eq!(
            transition(RuntimeState::NoActiveMatch, StateEvent::RosterRecovered),
            RuntimeState::RosterCandidate
        );
    }

    #[test]
    fn stale_and_error_detection() {
        assert_eq!(
            transition(RuntimeState::RosterValidated, StateEvent::StaleDetected),
            RuntimeState::Stale
        );
        assert_eq!(
            transition(
                RuntimeState::RuntimeAnchorCandidate,
                StateEvent::ReadFailure
            ),
            RuntimeState::ReadError
        );
        assert_eq!(
            transition(
                RuntimeState::GameValidated,
                StateEvent::BuildMismatchDetected
            ),
            RuntimeState::BuildMismatch
        );
    }

    #[test]
    fn events_without_a_process_are_ignored() {
        assert_eq!(
            transition(RuntimeState::NoProcess, StateEvent::AnchorValidated),
            RuntimeState::NoProcess
        );
        assert_eq!(
            transition(RuntimeState::NoProcess, StateEvent::ReadFailure),
            RuntimeState::NoProcess
        );
    }

    #[test]
    fn unknown_pairs_are_noops() {
        assert_eq!(
            transition(RuntimeState::GameValidated, StateEvent::AnchorValidated),
            RuntimeState::GameValidated
        );
    }
}
