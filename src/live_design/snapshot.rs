#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Snapshot consistency: root-identity re-read and bounded retry.
//!
//! The documented retry policy: read the root identity, read the dependent
//! graph, read the root identity again; if the identity changed the snapshot
//! is torn and must be discarded. Retries are bounded — never spin.

use crate::live_design::address::AbsoluteAddress;
use crate::live_design::epoch::RuntimeEpoch;
use crate::live_design::memory::{MemoryError, MemoryReader};

/// Default maximum retries for a torn snapshot.
pub const DEFAULT_MAX_SNAPSHOT_RETRIES: u32 = 3;

/// Retry policy for torn reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotPolicy {
    pub max_retries: u32,
}

impl Default for SnapshotPolicy {
    fn default() -> Self {
        Self {
            max_retries: DEFAULT_MAX_SNAPSHOT_RETRIES,
        }
    }
}

/// Read `span` bytes from `address` twice; identical results mean the root
/// identity did not change between the two reads.
pub fn root_identity_stable<M: MemoryReader>(
    mem: &M,
    address: AbsoluteAddress,
    span: usize,
) -> Result<bool, MemoryError> {
    let mut a = vec![0u8; span];
    let mut b = vec![0u8; span];
    mem.read_exact(address, &mut a)?;
    mem.read_exact(address, &mut b)?;
    Ok(a == b)
}

/// Outcome of the bounded retry decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotDecision {
    Accept,
    Retry { retries_left: u32 },
    GiveUp,
}

/// Decide whether to accept, retry, or give up on a snapshot.
pub fn decide_snapshot(
    retries_used: u32,
    identity_stable: bool,
    policy: &SnapshotPolicy,
) -> SnapshotDecision {
    if identity_stable {
        SnapshotDecision::Accept
    } else if retries_used < policy.max_retries {
        SnapshotDecision::Retry {
            retries_left: policy.max_retries - retries_used,
        }
    } else {
        SnapshotDecision::GiveUp
    }
}

/// A snapshot is only coherent when it belongs to one epoch.
pub fn snapshot_belongs_to(snapshot_epoch: &RuntimeEpoch, current: &RuntimeEpoch) -> bool {
    snapshot_epoch.matches(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live_design::memory::{FakeMemory, MemoryReader, RegionProtection};
    use std::cell::Cell;

    /// A read-only fake that flips one byte on the second read — a torn read.
    struct TornReader {
        data: Vec<u8>,
        reads: Cell<u32>,
        flip_at: usize,
    }

    impl MemoryReader for TornReader {
        fn read_exact(&self, address: AbsoluteAddress, out: &mut [u8]) -> Result<(), MemoryError> {
            let n = self.reads.get();
            self.reads.set(n + 1);
            let start = address.0 as usize;
            let mut src = self.data.clone();
            if n % 2 == 1 && self.flip_at < src.len() {
                src[self.flip_at] ^= 0xFF;
            }
            for (i, slot) in out.iter_mut().enumerate() {
                *slot = src[start + i];
            }
            Ok(())
        }

        fn is_readable(
            &self,
            _address: AbsoluteAddress,
            _size: usize,
        ) -> Result<bool, MemoryError> {
            Ok(true)
        }

        fn regions(&self) -> Vec<crate::live_design::memory::MemoryRegion> {
            vec![]
        }
    }

    #[test]
    fn stable_identity_is_accepted() {
        let mut mem = FakeMemory::new();
        mem.add_region(0x0, 0x1000, RegionProtection::ReadWrite);
        mem.write_u64(0x0, 0xABCD);
        let stable = root_identity_stable(&mem, AbsoluteAddress(0x0), 8).unwrap();
        assert!(stable);
        assert_eq!(
            decide_snapshot(0, stable, &SnapshotPolicy::default()),
            SnapshotDecision::Accept
        );
    }

    #[test]
    fn torn_read_retries_then_gives_up() {
        let torn = TornReader {
            data: vec![0u8; 64],
            reads: Cell::new(0),
            flip_at: 4,
        };
        let policy = SnapshotPolicy { max_retries: 2 };
        let mut retries_used = 0;
        loop {
            let stable = root_identity_stable(&torn, AbsoluteAddress(0), 64).unwrap();
            match decide_snapshot(retries_used, stable, &policy) {
                SnapshotDecision::Accept => panic!("torn read must not accept"),
                SnapshotDecision::Retry { retries_left } => {
                    assert_eq!(retries_left, policy.max_retries - retries_used);
                    retries_used += 1;
                }
                SnapshotDecision::GiveUp => break,
            }
            assert!(retries_used <= policy.max_retries, "must not spin");
        }
        assert_eq!(retries_used, policy.max_retries);
    }

    #[test]
    fn snapshot_epoch_must_match_current() {
        let mut current = RuntimeEpoch::new();
        let snapshot_epoch = current;
        assert!(snapshot_belongs_to(&snapshot_epoch, &current));
        current.bump_match();
        assert!(!snapshot_belongs_to(&snapshot_epoch, &current));
        current.bump_process();
        assert!(!snapshot_belongs_to(&snapshot_epoch, &current));
    }
}
