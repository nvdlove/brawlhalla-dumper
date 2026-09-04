//! Typed runtime addresses.
//!
//! Module RVAs, object field offsets, object addresses and string addresses
//! are distinct categories; mixing them is a category error. These newtypes
//! enforce that distinction at the type level and use checked arithmetic.

use crate::live::output::hex64;

/// A pointer into the target process (absolute).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RuntimeAddress(u64);

impl RuntimeAddress {
    pub fn new(addr: u64) -> Self {
        RuntimeAddress(addr)
    }
    pub fn get(self) -> u64 {
        self.0
    }
    /// Checked add of a field offset.
    ///
    /// Convenience for the checked field arithmetic the probe/repin layers
    /// need; the live call sites currently keep raw `u64` slot math on the
    /// roots and use [`RuntimeAddress::get`], so `field`/`hex` stay exercised
    /// by the address unit tests and are reserved for the next phase.
    #[allow(dead_code)]
    pub fn field(self, off: u64) -> Option<Self> {
        self.0.checked_add(off).map(RuntimeAddress)
    }
    #[allow(dead_code)]
    pub fn hex(self) -> String {
        hex64(self.0)
    }
}

/// A field offset inside a runtime object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RuntimeFieldOffset(u64);

impl RuntimeFieldOffset {
    pub fn new(off: u64) -> Self {
        RuntimeFieldOffset(off)
    }
    pub fn get(self) -> u64 {
        self.0
    }
}

/// A module-relative offset (RVA).
///
/// Reserved category for slot-RVA call sites: the scoped anchor subset
/// currently loads slot RVAs as plain `u64`, so this type is not yet
/// constructed by the live layer. It stays as the documented vocabulary for
/// the next phase (Phase 3D class-to-object bridge) where slot-RVA math is
/// central. [`RuntimeAddress`] and [`RuntimeStringAddress`] are wired into the
/// probe/string readers.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleRva(u64);

#[allow(dead_code)]
impl ModuleRva {
    pub fn new(rva: u64) -> Self {
        ModuleRva(rva)
    }
    pub fn get(self) -> u64 {
        self.0
    }
}

/// A runtime string object address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeStringAddress(u64);

impl RuntimeStringAddress {
    pub fn new(addr: u64) -> Self {
        RuntimeStringAddress(addr)
    }
    pub fn get(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_field_add() {
        let a = RuntimeAddress::new(0x1000);
        assert_eq!(a.field(0x20).unwrap().get(), 0x1020);
        assert!(RuntimeAddress::new(u64::MAX).field(1).is_none());
    }

    #[test]
    fn hex_format_fixed() {
        assert_eq!(
            RuntimeAddress::new(0x7FFD3AF70000).hex(),
            "0x00007FFD3AF70000"
        );
        assert_eq!(hex64(0x1234), "0x0000000000001234");
    }
}
