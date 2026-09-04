//! Tamarin slot layout computation.
//!
//! Ported from `stratum-main/src/bot/dumper/slot_decoder.rs`.
//! Adapted: removed Stratum coupling, standalone crate path.

use crate::model::{fmt_hex, PoolLayout, SlotKind};

/// Default Tamarin ScriptObject header size for classes that extend Object directly.
/// Covers vtable + cls + MMgc bookkeeping.
pub const SCRIPT_OBJECT_HEADER_SIZE: usize = 0x20;

/// 8-byte alignment helper. Used between every pool boundary.
pub fn align_up_8(x: usize) -> usize {
    (x + 7) & !7
}

/// Compute the pool layout for a class.
/// `parent_size` is the parent class's instance size.
pub fn compute_pool_layout(
    parent_size: usize,
    u32_count: u32,
    atom_count: u32,
    double_count: u32,
) -> PoolLayout {
    let u32_start = parent_size;
    let atom_start = align_up_8(u32_start + (u32_count as usize) * 4);
    let double_start = atom_start + (atom_count as usize) * 8;
    PoolLayout {
        u32_count,
        atom_count,
        double_count,
        u32_start: fmt_hex(u32_start),
        atom_start: fmt_hex(atom_start),
        double_start: fmt_hex(double_start),
    }
}

/// Compute total instance size from a pool layout.
pub fn instance_size(layout: &PoolLayout) -> usize {
    let double_start = parse_hex(&layout.double_start);
    align_up_8(double_start + (layout.double_count as usize) * 8)
}

/// Compute the byte offset of a given slot.
pub fn slot_offset(layout: &PoolLayout, slot_kind: SlotKind, slot_index: u32) -> usize {
    let pool_start = match slot_kind {
        SlotKind::U32 => parse_hex(&layout.u32_start),
        SlotKind::Atom => parse_hex(&layout.atom_start),
        SlotKind::Double => parse_hex(&layout.double_start),
    };
    let stride = match slot_kind {
        SlotKind::U32 => 4,
        SlotKind::Atom => 8,
        SlotKind::Double => 8,
    };
    pool_start + (slot_index as usize) * stride
}

pub(crate) fn parse_hex(s: &str) -> usize {
    let trimmed = s.strip_prefix("0x").unwrap_or(s);
    usize::from_str_radix(trimmed, 16).expect("parse_hex: invalid hex string from fmt_hex")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gamesession_layout() -> PoolLayout {
        compute_pool_layout(SCRIPT_OBJECT_HEADER_SIZE, 151, 138, 2)
    }

    #[test]
    fn align_up_8_rounds_correctly() {
        assert_eq!(align_up_8(0x278), 0x278);
        assert_eq!(align_up_8(0x279), 0x280);
        assert_eq!(align_up_8(0x27C), 0x280);
        assert_eq!(align_up_8(0x280), 0x280);
    }

    #[test]
    fn gamesession_pool_starts_match_wiki() {
        let layout = gamesession_layout();
        assert_eq!(layout.u32_start, "0x20");
        assert_eq!(layout.atom_start, "0x280");
        assert_eq!(layout.double_start, "0x6D0");
    }

    #[test]
    fn gamesession_instance_size_is_0x6e0() {
        assert_eq!(instance_size(&gamesession_layout()), 0x6E0);
    }

    #[test]
    fn gamesession_slot_94_atom_is_0x570() {
        let layout = gamesession_layout();
        assert_eq!(slot_offset(&layout, SlotKind::Atom, 94), 0x570);
    }

    #[test]
    fn gamesession_slot_110_atom_is_0x5f0() {
        let layout = gamesession_layout();
        assert_eq!(slot_offset(&layout, SlotKind::Atom, 110), 0x5F0);
    }

    #[test]
    fn first_atom_after_zero_u32_pool_is_at_header_aligned_to_8() {
        let layout = compute_pool_layout(SCRIPT_OBJECT_HEADER_SIZE, 0, 5, 0);
        assert_eq!(layout.atom_start, "0x20");
        assert_eq!(slot_offset(&layout, SlotKind::Atom, 0), 0x20);
    }

    #[test]
    fn double_pool_follows_atom_pool() {
        let layout = compute_pool_layout(SCRIPT_OBJECT_HEADER_SIZE, 0, 4, 3);
        assert_eq!(layout.atom_start, "0x20");
        assert_eq!(layout.double_start, "0x40");
        assert_eq!(slot_offset(&layout, SlotKind::Double, 2), 0x50);
    }
}
