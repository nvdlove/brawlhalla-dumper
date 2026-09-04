#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Read-only memory abstraction for the Phase 3 live design.
//!
//! `MemoryReader` is the interface contract the Phase 3B Windows backend must
//! satisfy. Phase 3A ships only `FakeMemory` — a deterministic, pure in-memory
//! heap used for design tests — and `FakeWorld`, a realistic fake process
//! (AIR module + GameType + roster + Entities) built from the static baseline.
//! No OS API is referenced or called anywhere in this module.

use crate::live_design::address::AbsoluteAddress;
use std::collections::BTreeMap;

/// Structured failure for a bounded read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    /// No mapped region covers the requested span, or it is guard/noaccess.
    Unreadable {
        address: u64,
        size: usize,
        reason: String,
    },
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryError::Unreadable {
                address,
                size,
                reason,
            } => write!(f, "unreadable 0x{address:x}..+{size}: {reason}"),
        }
    }
}

impl std::error::Error for MemoryError {}

/// Simplified protection model for design purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionProtection {
    Read,
    ReadWrite,
    Execute,
    /// guard / no-access pages.
    None,
}

/// A mapped region `[base, base+size)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryRegion {
    pub base: u64,
    pub size: u64,
    pub protection: RegionProtection,
}

impl MemoryRegion {
    /// End address (exclusive), or `None` on overflow.
    pub fn end(&self) -> Option<u64> {
        self.base.checked_add(self.size)
    }

    /// Whether `[address, address+len)` lies fully inside this region.
    pub fn contains_span(&self, address: u64, len: usize) -> bool {
        match (address.checked_add(len as u64), self.end()) {
            (Some(end), Some(region_end)) => address >= self.base && end <= region_end,
            _ => false,
        }
    }
}

/// The read-only interface a Phase 3B backend must satisfy.
pub trait MemoryReader {
    /// Fill `out` from the target at `address`, or return a structured error
    /// when any byte lies outside a readable mapped region.
    fn read_exact(&self, address: AbsoluteAddress, out: &mut [u8]) -> Result<(), MemoryError>;

    /// Whether the whole span is inside a readable mapped region.
    fn is_readable(&self, address: AbsoluteAddress, size: usize) -> Result<bool, MemoryError>;

    /// The current region map (used for module/vtable validation).
    fn regions(&self) -> Vec<MemoryRegion>;
}

// ── Typed scalar read helpers ────────────────────────────────────────────────

/// Read a little-endian u32.
pub fn read_u32<M: MemoryReader>(mem: &M, address: AbsoluteAddress) -> Result<u32, MemoryError> {
    let mut b = [0u8; 4];
    mem.read_exact(address, &mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// Read a little-endian u64.
pub fn read_u64<M: MemoryReader>(mem: &M, address: AbsoluteAddress) -> Result<u64, MemoryError> {
    let mut b = [0u8; 8];
    mem.read_exact(address, &mut b)?;
    Ok(u64::from_le_bytes(b))
}

/// Read a little-endian f64 (raw bits; NaN/Inf are caller's responsibility).
pub fn read_f64<M: MemoryReader>(mem: &M, address: AbsoluteAddress) -> Result<f64, MemoryError> {
    let mut b = [0u8; 8];
    mem.read_exact(address, &mut b)?;
    Ok(f64::from_le_bytes(b))
}

/// Read a pointer-sized value (x64: u64).
pub fn read_ptr<M: MemoryReader>(mem: &M, address: AbsoluteAddress) -> Result<u64, MemoryError> {
    read_u64(mem, address)
}

// ── FakeMemory ───────────────────────────────────────────────────────────────

/// Deterministic fake heap: regions with protections plus byte storage.
#[derive(Debug, Clone, Default)]
pub struct FakeMemory {
    bytes: BTreeMap<u64, u8>,
    regions: Vec<MemoryRegion>,
}

impl FakeMemory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a readable/protected region. The heap is sparse: bytes are only
    /// stored when written, and unwritten bytes inside a readable region read
    /// as zero. Adding a region is O(1) regardless of its size.
    pub fn add_region(&mut self, base: u64, size: u64, protection: RegionProtection) -> &mut Self {
        self.regions.push(MemoryRegion {
            base,
            size,
            protection,
        });
        self
    }

    pub fn write(&mut self, addr: u64, data: &[u8]) {
        for (i, b) in data.iter().enumerate() {
            self.bytes.insert(addr + i as u64, *b);
        }
    }

    pub fn write_u32(&mut self, addr: u64, v: u32) {
        self.write(addr, &v.to_le_bytes());
    }

    pub fn write_u64(&mut self, addr: u64, v: u64) {
        self.write(addr, &v.to_le_bytes());
    }

    pub fn write_f64(&mut self, addr: u64, v: f64) {
        self.write(addr, &v.to_le_bytes());
    }

    fn covering(&self, addr: u64, len: usize) -> Option<RegionProtection> {
        self.regions
            .iter()
            .find(|r| r.contains_span(addr, len))
            .map(|r| r.protection)
    }
}

impl MemoryReader for FakeMemory {
    fn read_exact(&self, address: AbsoluteAddress, out: &mut [u8]) -> Result<(), MemoryError> {
        let addr = address.0;
        if out.is_empty() {
            return Ok(());
        }
        match self.covering(addr, out.len()) {
            None => Err(MemoryError::Unreadable {
                address: addr,
                size: out.len(),
                reason: "no mapped region covers span".into(),
            }),
            Some(RegionProtection::None) => Err(MemoryError::Unreadable {
                address: addr,
                size: out.len(),
                reason: "guard/noaccess region".into(),
            }),
            Some(_) => {
                // Sparse heap: unwritten bytes inside a readable region are 0.
                for (i, slot) in out.iter_mut().enumerate() {
                    *slot = self.bytes.get(&(addr + i as u64)).copied().unwrap_or(0);
                }
                Ok(())
            }
        }
    }

    fn is_readable(&self, address: AbsoluteAddress, size: usize) -> Result<bool, MemoryError> {
        let addr = address.0;
        Ok(matches!(
            self.covering(addr, size),
            Some(p) if p != RegionProtection::None
        ))
    }

    fn regions(&self) -> Vec<MemoryRegion> {
        self.regions.clone()
    }
}

// ── FakeWorld: deterministic fake process ────────────────────────────────────
//
// Values come from the verified static baseline plus documented candidate
// Vector internals (data ~+0x18, length ~+0x20, capacity ~+0x24). These are
// explicitly candidate hints for the fake, not live-verified facts.

/// AIR module base (fake).
pub const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
/// AIR module size (fake, covers the slot-RVA table range).
pub const AIR_SIZE: u64 = 0x200_0000;
/// Game executable module base (fake).
pub const EXE_BASE: u64 = 0x0000_7FF6_4000_0000;
/// Game executable module size (fake).
pub const EXE_SIZE: u64 = 0x10_0000;

/// Historical candidate anchors used only inside the fake.
pub const PLAYERAVMCORE_SLOT_RVA: u64 = 0x121_9040;
pub const PLAYERAVMCORE_VTABLE_RVA: u64 = 0xE4_2880;

/// Static baseline offsets.
pub const ENTITY_GAME_OFFSET: u64 = 0x518;
pub const ENTITY_PLAYER_ID_OFFSET: u64 = 0x170;
pub const ENTITY_ENTITY_ID_OFFSET: u64 = 0x25C;
pub const ENTITY_TEAM_INDEX_OFFSET: u64 = 0x1B0;
pub const ENTITY_DAMAGE_OFFSET: u64 = 0x5D8;
pub const ENTITY_POS_X_OFFSET: u64 = 0x23C;
pub const ENTITY_POS_Y_OFFSET: u64 = 0x238;
/// Minimum readable span for an Entity candidate (instance size 0x638 + slack).
pub const ENTITY_MIN_SPAN: usize = 0x640;

pub const GAME_ENTITIES_OFFSET: u64 = 0x550;
pub const GAME_LOCAL_PLAYER_OFFSET: u64 = 0x5D0;

/// Candidate Vector internals (data ~+0x18, length ~+0x20, capacity ~+0x24).
pub const VECTOR_DATA_OFFSET: u64 = 0x18;
pub const VECTOR_LENGTH_OFFSET: u64 = 0x20;
pub const VECTOR_CAPACITY_OFFSET: u64 = 0x24;

/// A deterministic fake process for design tests.
#[derive(Debug, Clone)]
pub struct FakeWorld {
    pub mem: FakeMemory,
    pub air_base: u64,
    pub exe_base: u64,
    pub avmcore_candidate: u64,
    pub game_addr: u64,
    pub entity_addrs: Vec<u64>,
    pub local_player_addr: u64,
    pub roster_vec_addr: u64,
    pub roster_data_addr: u64,
    pub vtable_good: u64,
}

impl FakeWorld {
    /// Standard scenario: AIR module + GameType + 2-Entity roster + local
    /// player, with every Entity pointing back at the same GameType.
    pub fn build() -> Self {
        let mut mem = FakeMemory::new();
        let air_base = AIR_BASE;
        let exe_base = EXE_BASE;
        mem.add_region(air_base, AIR_SIZE, RegionProtection::ReadWrite);
        mem.add_region(exe_base, EXE_SIZE, RegionProtection::Execute);

        // Candidate AIR anchors: slot RVA holds the PlayerAvmCore candidate.
        let avmcore_candidate = air_base + 0x8000;
        mem.write_u64(air_base + PLAYERAVMCORE_SLOT_RVA, avmcore_candidate);
        mem.write_u64(avmcore_candidate, air_base + PLAYERAVMCORE_VTABLE_RVA);

        let vtable_good = exe_base + 0x1000; // inside the executable module
        let game_addr = air_base + 0x1_0000;
        mem.write_u64(game_addr, vtable_good);

        let roster_vec_addr = game_addr + GAME_ENTITIES_OFFSET;
        let roster_data_addr = air_base + 0x2_0000;
        let entity_addrs = vec![air_base + 0x3_0000, air_base + 0x3_4000];

        // Vector internals (candidate layout).
        mem.write_u64(roster_vec_addr + VECTOR_DATA_OFFSET, roster_data_addr);
        mem.write_u32(roster_vec_addr + VECTOR_LENGTH_OFFSET, 2);
        mem.write_u32(roster_vec_addr + VECTOR_CAPACITY_OFFSET, 2);
        mem.write_u64(roster_data_addr, entity_addrs[0]);
        mem.write_u64(roster_data_addr + 8, entity_addrs[1]);

        let local_player_addr = entity_addrs[0];
        mem.write_u64(game_addr + GAME_LOCAL_PLAYER_OFFSET, local_player_addr);

        for (i, addr) in entity_addrs.iter().enumerate() {
            Self::write_entity(
                &mut mem,
                *addr,
                vtable_good,
                game_addr,
                i as u32,
                100 + i as u32,
                7 + i as u32,
                0.0,
            );
        }

        FakeWorld {
            mem,
            air_base,
            exe_base,
            avmcore_candidate,
            game_addr,
            entity_addrs,
            local_player_addr,
            roster_vec_addr,
            roster_data_addr,
            vtable_good,
        }
    }

    #[allow(clippy::too_many_arguments)] // fixture writer; args mirror the static field set
    fn write_entity(
        mem: &mut FakeMemory,
        addr: u64,
        vtable: u64,
        game: u64,
        player_id: u32,
        entity_id: u32,
        team: u32,
        damage: f64,
    ) {
        mem.write_u64(addr, vtable);
        mem.write_u64(addr + ENTITY_GAME_OFFSET, game);
        mem.write_u32(addr + ENTITY_PLAYER_ID_OFFSET, player_id);
        mem.write_u32(addr + ENTITY_ENTITY_ID_OFFSET, entity_id);
        mem.write_u32(addr + ENTITY_TEAM_INDEX_OFFSET, team);
        mem.write_f64(addr + ENTITY_DAMAGE_OFFSET, damage);
        mem.write_u32(addr + ENTITY_POS_X_OFFSET, 0);
        mem.write_u32(addr + ENTITY_POS_Y_OFFSET, 0);
    }

    // ── Mutation helpers for scenario tests ──

    /// Give entity `i` a garbage (non-executable) vtable pointer.
    pub fn break_entity_vtable(&mut self, i: usize) {
        let a = self.entity_addrs[i];
        self.mem.write_u64(a, 0x10);
    }

    /// Point entity `i` at a different GameType (graph inconsistency).
    pub fn point_entity_game_elsewhere(&mut self, i: usize) {
        let a = self.entity_addrs[i];
        self.mem
            .write_u64(a + ENTITY_GAME_OFFSET, self.game_addr + 0x8000);
    }

    /// Corrupt entity `i` damage to NaN.
    pub fn nan_damage(&mut self, i: usize) {
        let a = self.entity_addrs[i];
        self.mem.write_f64(a + ENTITY_DAMAGE_OFFSET, f64::NAN);
    }

    /// Set the roster Vector length (0 => no active match).
    pub fn set_roster_length(&mut self, n: u32) {
        self.mem
            .write_u32(self.roster_vec_addr + VECTOR_LENGTH_OFFSET, n);
    }

    /// Reallocate the roster array to a new data pointer (stale scenario).
    /// The new array keeps the first `n` roster elements.
    pub fn move_roster(&mut self, new_data: u64, n: u32) {
        self.roster_data_addr = new_data;
        self.mem
            .write_u64(self.roster_vec_addr + VECTOR_DATA_OFFSET, new_data);
        self.mem
            .write_u32(self.roster_vec_addr + VECTOR_LENGTH_OFFSET, n);
        self.mem
            .write_u32(self.roster_vec_addr + VECTOR_CAPACITY_OFFSET, n);
        if n > 0 {
            self.mem.write_u64(new_data, self.entity_addrs[0]);
        }
    }

    /// Direct write helper for scenario tests.
    pub fn write_u64(&mut self, addr: u64, v: u64) {
        self.mem.write_u64(addr, v);
    }

    /// Direct write helper for scenario tests.
    pub fn write_f64(&mut self, addr: u64, v: f64) {
        self.mem.write_f64(addr, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_respect_region_boundaries() {
        let mut mem = FakeMemory::new();
        mem.add_region(0x1000, 0x100, RegionProtection::ReadWrite);
        mem.write_u64(0x1000, 0xCAFEBABE);
        let mut out = [0u8; 8];
        mem.read_exact(AbsoluteAddress(0x1000), &mut out).unwrap();
        assert_eq!(u64::from_le_bytes(out), 0xCAFEBABE);
        // Span crossing the region end is unreadable.
        assert!(mem
            .read_exact(AbsoluteAddress(0x10F0), &mut [0u8; 32])
            .is_err());
        // Unmapped address is unreadable.
        assert!(mem
            .read_exact(AbsoluteAddress(0x2000), &mut [0u8; 4])
            .is_err());
    }

    #[test]
    fn guard_regions_are_not_readable() {
        let mut mem = FakeMemory::new();
        mem.add_region(0x3000, 0x100, RegionProtection::None);
        assert!(!mem.is_readable(AbsoluteAddress(0x3000), 4).unwrap());
        assert!(mem
            .read_exact(AbsoluteAddress(0x3000), &mut [0u8; 4])
            .is_err());
    }

    #[test]
    fn fake_world_builds_a_readable_roster() {
        let w = FakeWorld::build();
        assert!(w
            .mem
            .is_readable(AbsoluteAddress(w.game_addr), 0x600)
            .unwrap());
        assert!(w
            .mem
            .is_readable(AbsoluteAddress(w.entity_addrs[0]), ENTITY_MIN_SPAN)
            .unwrap());
        // Vector internals read back.
        let len = read_u32(
            &w.mem,
            AbsoluteAddress(w.roster_vec_addr + VECTOR_LENGTH_OFFSET),
        )
        .unwrap();
        assert_eq!(len, 2);
        // localPlayer pointer stored at GameType + 0x5D0.
        let lp = read_ptr(
            &w.mem,
            AbsoluteAddress(w.game_addr + GAME_LOCAL_PLAYER_OFFSET),
        )
        .unwrap();
        assert_eq!(lp, w.local_player_addr);
    }

    #[test]
    fn moved_roster_reads_old_element_pointers_as_stale() {
        let mut w = FakeWorld::build();
        let old_data = w.roster_data_addr;
        let new_data = w.air_base + 0x5_0000;
        w.move_roster(new_data, 1);
        // The old element pointer is still reachable through the old data
        // address, which is now outside the live roster — a stale-cache case.
        assert_ne!(old_data, w.roster_data_addr);
        let ptr = read_ptr(&w.mem, AbsoluteAddress(w.roster_data_addr)).unwrap();
        assert_eq!(ptr, w.entity_addrs[0]);
        // length reflects the new, smaller roster.
        let len = read_u32(
            &w.mem,
            AbsoluteAddress(w.roster_vec_addr + VECTOR_LENGTH_OFFSET),
        )
        .unwrap();
        assert_eq!(len, 1);
    }
}
