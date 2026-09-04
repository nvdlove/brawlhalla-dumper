#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Process / module / match epochs plus the snapshot sequence.
//!
//! Epochs are the invalidation backbone of the live design: every cached
//! address or snapshot is tagged with the epoch it was taken in, and any epoch
//! bump invalidates every dependent cached value. Absolute addresses are never
//! persisted across process restarts; only fingerprints and discovery evidence
//! survive.

/// Process, module, and match epochs plus the snapshot sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RuntimeEpoch {
    pub process_epoch: u64,
    pub module_epoch: u64,
    pub match_epoch: u64,
    pub snapshot_sequence: u64,
}

impl RuntimeEpoch {
    pub const fn new() -> Self {
        Self {
            process_epoch: 0,
            module_epoch: 0,
            match_epoch: 0,
            snapshot_sequence: 0,
        }
    }

    /// A PID/start-time change invalidates everything.
    pub fn bump_process(&mut self) {
        self.process_epoch += 1;
        self.module_epoch = 0;
        self.match_epoch = 0;
        self.snapshot_sequence = 0;
    }

    /// An AIR module base/hash change invalidates every RVA-derived address.
    pub fn bump_module(&mut self) {
        self.module_epoch += 1;
        self.match_epoch = 0;
        self.snapshot_sequence = 0;
    }

    /// A GameType pointer change invalidates the roster and local-player cache.
    pub fn bump_match(&mut self) {
        self.match_epoch += 1;
        self.snapshot_sequence = 0;
    }

    /// Record the next snapshot sequence number.
    pub fn next_snapshot(&mut self) -> u64 {
        self.snapshot_sequence += 1;
        self.snapshot_sequence
    }

    /// A cached entry is valid only when every tag matches the current epoch.
    pub fn matches(&self, other: &RuntimeEpoch) -> bool {
        self.process_epoch == other.process_epoch
            && self.module_epoch == other.module_epoch
            && self.match_epoch == other.match_epoch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_bump_invalidates_everything() {
        let mut e = RuntimeEpoch::new();
        e.bump_module();
        e.bump_match();
        e.next_snapshot();
        let stale = e;
        e.bump_process();
        assert_ne!(e.process_epoch, stale.process_epoch);
        assert_eq!(e.module_epoch, 0);
        assert_eq!(e.match_epoch, 0);
        assert_eq!(e.snapshot_sequence, 0);
        assert!(!e.matches(&stale));
    }

    #[test]
    fn module_bump_invalidates_rva_derived_addresses() {
        let mut e = RuntimeEpoch::new();
        e.bump_match();
        e.next_snapshot();
        let stale = e;
        e.bump_module();
        assert_eq!(e.match_epoch, 0);
        assert_eq!(e.snapshot_sequence, 0);
        assert!(!e.matches(&stale));
    }

    #[test]
    fn match_bump_invalidates_roster_and_local_player() {
        let mut e = RuntimeEpoch::new();
        e.next_snapshot();
        let stale = e;
        e.bump_match();
        assert_eq!(e.snapshot_sequence, 0);
        assert!(!e.matches(&stale));
    }

    #[test]
    fn snapshot_sequence_increments() {
        let mut e = RuntimeEpoch::new();
        assert_eq!(e.next_snapshot(), 1);
        assert_eq!(e.next_snapshot(), 2);
        assert_eq!(e.next_snapshot(), 3);
    }

    #[test]
    fn identical_epochs_match() {
        let a = RuntimeEpoch::new();
        let b = RuntimeEpoch::new();
        assert!(a.matches(&b));
    }
}
