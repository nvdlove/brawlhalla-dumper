#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Typed address categories with explicit, checked arithmetic.
//!
//! Categories are distinct wrapper types so unrelated address kinds cannot be
//! combined by accident: only the documented pair operations exist, and every
//! operation is checked (no silent wraparound). There is deliberately **no**
//! generic `Add`/`Sub` implementation that would let arbitrary categories mix.

/// Maximum canonical user-mode address on x64 Windows (2^48 - 1).
pub const MAX_CANONICAL_USER_ADDRESS: u64 = (1 << 48) - 1;

/// A canonical absolute address in the target process's address space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbsoluteAddress(pub u64);

/// Base address of a loaded module (the target's view).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleBase(pub u64);

/// A relative virtual address inside a module image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleRva(pub u64);

/// A fixed object-field offset (e.g. `Entity.damage` at 0x5D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectFieldOffset(pub u32);

/// One pointer indirection step in a traversal chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PointerChainStep(pub u32);

/// RVA of a vtable inside the AIR module image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VtableRva(pub u64);

/// Slot index into a vtable (x64 entry = slot * 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VtableSlot(pub u32);

/// A slot identifier from the ABC `slot_id` trait payload (declaration order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbcSlotId(pub u32);

/// A pool index from the ABC layout (u32/atom/double pool position).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PoolIndex(pub u32);

impl ModuleBase {
    /// `ModuleBase + ModuleRva -> AbsoluteAddress` (checked).
    pub fn checked_add_rva(self, rva: ModuleRva) -> Option<AbsoluteAddress> {
        self.0.checked_add(rva.0).map(AbsoluteAddress)
    }
}

impl AbsoluteAddress {
    /// `AbsoluteAddress + ObjectFieldOffset -> AbsoluteAddress` (checked).
    pub fn checked_add_field(self, off: ObjectFieldOffset) -> Option<AbsoluteAddress> {
        self.0.checked_add(u64::from(off.0)).map(AbsoluteAddress)
    }

    /// `AbsoluteAddress + PointerChainStep -> AbsoluteAddress` (checked).
    pub fn checked_add_step(self, step: PointerChainStep) -> Option<AbsoluteAddress> {
        self.0.checked_add(u64::from(step.0)).map(AbsoluteAddress)
    }

    /// True when this is a canonical x64 user-mode address (<= 2^48 - 1).
    pub fn is_canonical_user(self) -> bool {
        self.0 <= MAX_CANONICAL_USER_ADDRESS
    }

    /// Pointer validation Level 1: non-null and canonical.
    pub fn is_valid_pointer(self) -> bool {
        self.0 != 0 && self.is_canonical_user()
    }

    /// True when 8-byte aligned (required for most Tamarin pointer fields).
    pub fn is_8byte_aligned(self) -> bool {
        self.0.is_multiple_of(8)
    }
}

impl VtableRva {
    /// x64 vtable entry RVA for a slot: `vtable_rva + slot * 8` (checked).
    pub fn checked_entry_rva(self, slot: VtableSlot) -> Option<u64> {
        let off = u64::from(slot.0).checked_mul(8)?;
        self.0.checked_add(off)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_base_plus_rva_is_checked() {
        let base = ModuleBase(0x0000_7FF6_0000_0000);
        assert_eq!(
            base.checked_add_rva(ModuleRva(0x121_9040)),
            Some(AbsoluteAddress(0x0000_7FF6_0121_9040))
        );
        // Overflow returns None instead of wrapping.
        assert_eq!(ModuleBase(u64::MAX - 1).checked_add_rva(ModuleRva(4)), None);
    }

    #[test]
    fn field_and_step_arithmetic_is_checked() {
        let a = AbsoluteAddress(0x1000);
        assert_eq!(
            a.checked_add_field(ObjectFieldOffset(0x5D8)),
            Some(AbsoluteAddress(0x15D8))
        );
        assert_eq!(
            AbsoluteAddress(u64::MAX).checked_add_field(ObjectFieldOffset(1)),
            None
        );
        assert_eq!(
            a.checked_add_step(PointerChainStep(8)),
            Some(AbsoluteAddress(0x1008))
        );
        assert_eq!(
            AbsoluteAddress(u64::MAX).checked_add_step(PointerChainStep(1)),
            None
        );
    }

    #[test]
    fn vtable_slot_entry_is_checked() {
        assert_eq!(
            VtableRva(0xECCA78).checked_entry_rva(VtableSlot(0)),
            Some(0xECCA78)
        );
        assert_eq!(
            VtableRva(0xECCA78).checked_entry_rva(VtableSlot(3)),
            Some(0xECCA78 + 24)
        );
        assert_eq!(VtableRva(u64::MAX).checked_entry_rva(VtableSlot(1)), None);
    }

    #[test]
    fn canonicality_and_alignment() {
        assert!(AbsoluteAddress(0x0000_7FF6_1234_5678).is_canonical_user());
        assert!(!AbsoluteAddress(0x0001_0000_0000_0000).is_canonical_user());
        assert!(!AbsoluteAddress(0).is_valid_pointer());
        assert!(AbsoluteAddress(0x1000).is_8byte_aligned());
        assert!(!AbsoluteAddress(0x1004).is_8byte_aligned());
    }
}
