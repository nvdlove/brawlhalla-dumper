//! Read-only target-memory abstraction.
//!
//! `LiveMemory` is the interface the anchor validator consumes. The Windows
//! implementation (`ProcessMemory`) uses `ReadProcessMemory` + `VirtualQueryEx`
//! and enforces the command-level read budget. `FakeLiveMemory` is the pure,
//! deterministic backend used by the unit tests (mirroring the Phase 3A
//! fake-memory philosophy without touching `live_design`).

use crate::live::error::LiveError;
use std::collections::BTreeMap;

// Local copies of the Windows protection/state constants (same numeric
// values); keeping them here lets the pure classifier be unit-tested on any
// platform.
/// Used by `classify_region` unit tests to prove noaccess is not readable.
#[allow(dead_code)]
pub const PAGE_NOACCESS: u32 = 0x01;
pub const PAGE_READONLY: u32 = 0x02;
pub const PAGE_READWRITE: u32 = 0x04;
pub const PAGE_WRITECOPY: u32 = 0x08;
pub const PAGE_EXECUTE: u32 = 0x10;
pub const PAGE_EXECUTE_READ: u32 = 0x20;
pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;
pub const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
pub const PAGE_GUARD: u32 = 0x100;
pub const MEM_COMMIT: u32 = 0x1000;
pub const MEM_RESERVE: u32 = 0x2000;
pub const MEM_FREE: u32 = 0x10000;

/// Default maximum span for a single `read_exact` call.
pub const MAX_SINGLE_READ: usize = 1 << 20;

/// A memory region as observed by `VirtualQueryEx` (or the fake backend).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionInfo {
    pub base: u64,
    pub size: u64,
    /// `"commit"`, `"reserve"`, `"free"`, or `"unknown"`.
    pub state: String,
    /// Compact protection string, e.g. `"r-x"`, `"rw-"`, `"---"`.
    pub protection: String,
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
    pub guard: bool,
}

/// Pure classification of a region from raw state/protection bits.
pub fn classify_region(base: u64, size: u64, state: u32, protect: u32) -> RegionInfo {
    let guard = protect & PAGE_GUARD != 0;
    let exec_bits = protect
        & (PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
        != 0;
    let write_bits = protect
        & (PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
        != 0;
    let read_bits = protect
        & (PAGE_READONLY
            | PAGE_READWRITE
            | PAGE_WRITECOPY
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY)
        != 0;
    let committed = state & MEM_COMMIT != 0;
    let state_name = if state & MEM_FREE != 0 {
        "free"
    } else if committed {
        "commit"
    } else if state & MEM_RESERVE != 0 {
        "reserve"
    } else {
        "unknown"
    };
    // A page is not readable merely because it exists.
    let readable = committed && read_bits && !guard;
    let writable = committed && write_bits && !guard;
    let executable = committed && exec_bits && !guard;
    let protection = format!(
        "{}{}{}",
        if readable { 'r' } else { '-' },
        if writable { 'w' } else { '-' },
        if executable { 'x' } else { '-' }
    );
    RegionInfo {
        base,
        size,
        state: state_name.to_string(),
        protection,
        readable,
        writable,
        executable,
        guard,
    }
}

/// Reject a short `ReadProcessMemory` result: partial reads are never silently
/// accepted (no zero-fill fallback).
pub fn reject_partial(
    address: u64,
    requested: usize,
    got: usize,
    last_error: u32,
) -> Result<(), LiveError> {
    if got == requested {
        Ok(())
    } else {
        Err(LiveError::PartialRead {
            address,
            requested,
            got,
            last_error,
        })
    }
}

/// Read-only memory contract consumed by the anchor validator.
pub trait LiveMemory {
    /// Fill `out` from `addr`, or error. Partial fills are rejected; failure
    /// never yields silently zero-filled bytes.
    fn read_exact(&mut self, addr: u64, out: &mut [u8]) -> Result<(), LiveError>;

    /// Region covering `addr`, if the query succeeded.
    fn region_at(&mut self, addr: u64) -> Option<RegionInfo>;

    /// Snapshot the target virtual-memory map. Backends that cannot enumerate
    /// regions may return an empty vector; live heap scanners must then fail
    /// closed rather than infer coverage.
    fn regions(&mut self) -> Vec<RegionInfo> {
        Vec::new()
    }

    /// Total target bytes read so far (for the read budget).
    fn bytes_read(&self) -> u64;

    /// Command-level byte budget. Part of the `LiveMemory` contract;
    /// exercised by the mock backends in tests.
    #[allow(dead_code)]
    fn budget_bytes(&self) -> u64;

    /// Whether `[addr, addr+len)` lies fully inside readable, non-guard,
    /// committed regions.
    fn is_readable_span(&mut self, addr: u64, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        let Some(end) = addr.checked_add(len as u64) else {
            return false;
        };
        let mut cur = addr;
        while cur < end {
            let Some(r) = self.region_at(cur) else {
                return false;
            };
            if !r.readable || r.guard || r.size == 0 {
                return false;
            }
            let region_end = r.base.saturating_add(r.size);
            if region_end >= end {
                return true;
            }
            if region_end <= cur {
                return false; // no progress => malformed region map
            }
            cur = region_end;
        }
        true
    }

    /// Whether `addr` lies on a committed, executable, non-guard page.
    fn is_executable_address(&mut self, addr: u64) -> bool {
        if addr == 0 {
            return false;
        }
        self.region_at(addr).map(|r| r.executable).unwrap_or(false)
    }

    /// Read a little-endian u64.
    fn read_u64(&mut self, addr: u64) -> Result<u64, LiveError> {
        let mut b = [0u8; 8];
        self.read_exact(addr, &mut b)?;
        Ok(u64::from_le_bytes(b))
    }
}

// ── Fake backend (deterministic, pure) ───────────────────────────────────────

/// Deterministic test backend; never constructed by the binary itself.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FakeRegion {
    pub base: u64,
    pub size: u64,
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
    pub guard: bool,
}

#[allow(dead_code)]
impl FakeRegion {
    pub fn contains(&self, addr: u64, len: usize) -> bool {
        match (
            addr.checked_add(len as u64),
            self.base.checked_add(self.size),
        ) {
            (Some(end), Some(region_end)) => addr >= self.base && end <= region_end,
            _ => false,
        }
    }
}

/// Deterministic fake target memory for unit tests.
#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct FakeLiveMemory {
    regions: Vec<FakeRegion>,
    bytes: BTreeMap<u64, u8>,
    budget: u64,
    bytes_read: u64,
}

#[allow(dead_code)]
impl FakeLiveMemory {
    pub fn new(budget: u64) -> Self {
        FakeLiveMemory {
            regions: Vec::new(),
            bytes: BTreeMap::new(),
            budget,
            bytes_read: 0,
        }
    }

    pub fn add_region(
        &mut self,
        base: u64,
        size: u64,
        readable: bool,
        writable: bool,
        executable: bool,
        guard: bool,
    ) -> &mut Self {
        self.regions.push(FakeRegion {
            base,
            size,
            readable,
            writable,
            executable,
            guard,
        });
        self
    }

    /// Convenience: a plain readable/writable region.
    pub fn add_rw(&mut self, base: u64, size: u64) -> &mut Self {
        self.add_region(base, size, true, true, false, false)
    }

    /// Convenience: a readable/executable region (code).
    pub fn add_rx(&mut self, base: u64, size: u64) -> &mut Self {
        self.add_region(base, size, true, false, true, false)
    }

    pub fn write(&mut self, addr: u64, data: &[u8]) {
        for (i, b) in data.iter().enumerate() {
            self.bytes.insert(addr + i as u64, *b);
        }
    }

    pub fn write_u64(&mut self, addr: u64, v: u64) {
        self.write(addr, &v.to_le_bytes());
    }

    pub fn write_u32(&mut self, addr: u64, v: u32) {
        self.write(addr, &v.to_le_bytes());
    }

    fn covering(&self, addr: u64, len: usize) -> Option<&FakeRegion> {
        self.regions.iter().find(|r| r.contains(addr, len))
    }
}

impl LiveMemory for FakeLiveMemory {
    fn read_exact(&mut self, addr: u64, out: &mut [u8]) -> Result<(), LiveError> {
        if out.is_empty() {
            return Ok(()); // zero-length read is well-defined
        }
        if out.len() > MAX_SINGLE_READ {
            return Err(LiveError::Other(format!(
                "single read span {} exceeds MAX_SINGLE_READ",
                out.len()
            )));
        }
        let span_end = addr
            .checked_add(out.len() as u64)
            .ok_or_else(|| LiveError::Other("address wrap in read_exact".into()))?;
        let _ = span_end;
        if self.bytes_read + out.len() as u64 > self.budget {
            return Err(LiveError::BudgetExceeded {
                limit_bytes: self.budget,
            });
        }
        let region = self.covering(addr, out.len());
        match region {
            None => Err(LiveError::Other(format!(
                "unreadable 0x{addr:x}+{}: no mapped region",
                out.len()
            ))),
            Some(r) if !r.readable || r.guard => Err(LiveError::Other(format!(
                "unreadable 0x{addr:x}+{}: guard/noaccess",
                out.len()
            ))),
            Some(_) => {
                // Sparse heap: unwritten bytes inside a readable region read 0.
                for (i, slot) in out.iter_mut().enumerate() {
                    *slot = self.bytes.get(&(addr + i as u64)).copied().unwrap_or(0);
                }
                self.bytes_read += out.len() as u64;
                Ok(())
            }
        }
    }

    fn region_at(&mut self, addr: u64) -> Option<RegionInfo> {
        let r = self.regions.iter().find(|r| r.contains(addr, 1))?;
        Some(RegionInfo {
            base: r.base,
            size: r.size,
            state: "commit".to_string(),
            protection: format!(
                "{}{}{}",
                if r.readable { 'r' } else { '-' },
                if r.writable { 'w' } else { '-' },
                if r.executable { 'x' } else { '-' }
            ),
            readable: r.readable && !r.guard,
            writable: r.writable && !r.guard,
            executable: r.executable && !r.guard,
            guard: r.guard,
        })
    }

    fn regions(&mut self) -> Vec<RegionInfo> {
        self.regions
            .iter()
            .map(|r| RegionInfo {
                base: r.base,
                size: r.size,
                state: "commit".to_string(),
                protection: format!(
                    "{}{}{}",
                    if r.readable && !r.guard { 'r' } else { '-' },
                    if r.writable && !r.guard { 'w' } else { '-' },
                    if r.executable && !r.guard { 'x' } else { '-' }
                ),
                readable: r.readable && !r.guard,
                writable: r.writable && !r.guard,
                executable: r.executable && !r.guard,
                guard: r.guard,
            })
            .collect()
    }

    fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    fn budget_bytes(&self) -> u64 {
        self.budget
    }
}

// ── Windows backend ──────────────────────────────────────────────────────────

#[cfg(windows)]
pub struct ProcessMemory {
    handle: windows_sys::Win32::Foundation::HANDLE,
    budget: u64,
    bytes_read: u64,
}

#[cfg(windows)]
impl ProcessMemory {
    pub fn new(handle: &crate::live::handle::ProcessHandle, budget: u64) -> Self {
        ProcessMemory {
            handle: handle.raw(),
            budget,
            bytes_read: 0,
        }
    }
}

#[cfg(windows)]
impl LiveMemory for ProcessMemory {
    fn read_exact(&mut self, addr: u64, out: &mut [u8]) -> Result<(), LiveError> {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
        if out.is_empty() {
            return Ok(());
        }
        if out.len() > MAX_SINGLE_READ {
            return Err(LiveError::Other(format!(
                "single read span {} exceeds MAX_SINGLE_READ",
                out.len()
            )));
        }
        let _ = addr
            .checked_add(out.len() as u64)
            .ok_or_else(|| LiveError::Other("address wrap in read_exact".to_string()))?;
        if self.bytes_read + out.len() as u64 > self.budget {
            return Err(LiveError::BudgetExceeded {
                limit_bytes: self.budget,
            });
        }
        let mut nread: usize = 0;
        let ok = unsafe {
            ReadProcessMemory(
                self.handle,
                addr as *const core::ffi::c_void,
                out.as_mut_ptr() as *mut core::ffi::c_void,
                out.len(),
                &mut nread,
            )
        };
        if ok == 0 {
            let code = unsafe { GetLastError() };
            return Err(LiveError::Win {
                operation: "ReadProcessMemory",
                code,
            });
        }
        reject_partial(addr, out.len(), nread, unsafe { GetLastError() })?;
        self.bytes_read += out.len() as u64;
        Ok(())
    }

    fn region_at(&mut self, addr: u64) -> Option<RegionInfo> {
        use std::mem::size_of;
        use windows_sys::Win32::System::Memory::{VirtualQueryEx, MEMORY_BASIC_INFORMATION};
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        let n = unsafe {
            VirtualQueryEx(
                self.handle,
                addr as *const core::ffi::c_void,
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };
        if n == 0 {
            return None;
        }
        Some(classify_region(
            mbi.BaseAddress as u64,
            mbi.RegionSize as u64,
            mbi.State,
            mbi.Protect,
        ))
    }

    fn regions(&mut self) -> Vec<RegionInfo> {
        use std::mem::size_of;
        use windows_sys::Win32::System::Memory::{VirtualQueryEx, MEMORY_BASIC_INFORMATION};

        let mut out = Vec::new();
        let mut addr = 0u64;
        // User-mode x64 canonical ceiling. The loop guard is a second bound
        // against malformed/non-progressing region maps.
        for _ in 0..1_000_000usize {
            let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
            let n = unsafe {
                VirtualQueryEx(
                    self.handle,
                    addr as *const core::ffi::c_void,
                    &mut mbi,
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                )
            };
            if n == 0 {
                break;
            }
            let base = mbi.BaseAddress as u64;
            let size = mbi.RegionSize as u64;
            if size == 0 {
                break;
            }
            out.push(classify_region(base, size, mbi.State, mbi.Protect));
            let Some(next) = base.checked_add(size) else {
                break;
            };
            if next <= addr || next > 0x0000_7FFF_FFFF_FFFF {
                break;
            }
            addr = next;
        }
        out
    }

    fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    fn budget_bytes(&self) -> u64 {
        self.budget
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_classification_rules() {
        // Writable data page.
        let r = classify_region(0x1000, 0x1000, MEM_COMMIT, PAGE_READWRITE);
        assert!(r.readable && r.writable && !r.executable && !r.guard);
        assert_eq!(r.protection, "rw-");
        assert_eq!(r.state, "commit");
        // Execute-read page.
        let r = classify_region(0x2000, 0x1000, MEM_COMMIT, PAGE_EXECUTE_READ);
        assert!(r.readable && !r.writable && r.executable);
        assert_eq!(r.protection, "r-x");
        // Guard page is not readable even with RW protection.
        let r = classify_region(0x3000, 0x1000, MEM_COMMIT, PAGE_READWRITE | PAGE_GUARD);
        assert!(!r.readable && !r.writable && r.guard);
        // Free memory is not readable merely because it exists.
        let r = classify_region(0x4000, 0, MEM_FREE, 0);
        assert!(!r.readable && !r.executable);
        assert_eq!(r.state, "free");
        // NoAccess is not readable.
        let r = classify_region(0x5000, 0x1000, MEM_COMMIT, PAGE_NOACCESS);
        assert!(!r.readable);
    }

    #[test]
    fn partial_read_rejection_helper() {
        assert!(reject_partial(0x1000, 8, 8, 0).is_ok());
        let err = reject_partial(0x1000, 8, 3, 299).unwrap_err();
        match err {
            LiveError::PartialRead {
                address,
                requested,
                got,
                last_error,
            } => {
                assert_eq!(address, 0x1000);
                assert_eq!(requested, 8);
                assert_eq!(got, 3);
                assert_eq!(last_error, 299);
            }
            _ => panic!("expected PartialRead"),
        }
    }

    #[test]
    fn fake_memory_basic_reads_and_regions() {
        let mut mem = FakeLiveMemory::new(1 << 20);
        mem.add_rw(0x1000, 0x1000);
        mem.add_rx(0x8000_0000, 0x1000);
        mem.write_u64(0x1000, 0xCAFEBABE);
        assert_eq!(mem.read_u64(0x1000).unwrap(), 0xCAFEBABE);
        assert!(mem.is_readable_span(0x1000, 8));
        assert!(!mem.is_readable_span(0x1FF0, 32)); // crosses region end
        assert!(!mem.is_readable_span(0x9999, 4)); // unmapped
        assert!(mem.is_executable_address(0x8000_0000));
        assert!(!mem.is_executable_address(0x1000)); // data page
                                                     // Zero-length read is well-defined even at unmapped addresses.
        assert!(mem.read_exact(0x9999, &mut []).is_ok());
    }

    #[test]
    fn fake_memory_rejects_guard_and_unbacked_reads() {
        let mut mem = FakeLiveMemory::new(1 << 20);
        mem.add_region(0x3000, 0x100, true, true, false, true);
        assert!(mem.read_exact(0x3000, &mut [0u8; 4]).is_err());
        assert!(!mem.is_readable_span(0x3000, 4));
        assert!(mem.read_exact(0x5000, &mut [0u8; 4]).is_err());
    }

    #[test]
    fn fake_memory_enforces_budget() {
        let mut mem = FakeLiveMemory::new(16);
        mem.add_rw(0x1000, 0x1000);
        assert!(mem.read_exact(0x1000, &mut [0u8; 8]).is_ok());
        assert!(mem.read_exact(0x1010, &mut [0u8; 8]).is_ok());
        assert_eq!(mem.bytes_read(), 16);
        match mem.read_exact(0x1020, &mut [0u8; 8]) {
            Err(LiveError::BudgetExceeded { limit_bytes }) => assert_eq!(limit_bytes, 16),
            other => panic!("expected BudgetExceeded, got {other:?}"),
        }
    }

    #[test]
    fn fake_memory_rejects_address_wrap() {
        let mut mem = FakeLiveMemory::new(1 << 20);
        mem.add_rw(0xFFFF_FFFF_FFFF_FFF0, 0x100);
        assert!(mem
            .read_exact(0xFFFF_FFFF_FFFF_FFF8, &mut [0u8; 16])
            .is_err());
    }

    /// A mock backend that simulates a target whose reads come back short
    /// (the Windows `ProcessMemory` rejects partials; the validator must
    /// surface the failure instead of trusting truncated data).
    struct ShortReadMemory {
        inner: FakeLiveMemory,
    }

    impl LiveMemory for ShortReadMemory {
        fn read_exact(&mut self, addr: u64, out: &mut [u8]) -> Result<(), LiveError> {
            if out.len() >= 8 {
                // Simulate ReadProcessMemory returning half the buffer.
                return Err(LiveError::PartialRead {
                    address: addr,
                    requested: out.len(),
                    got: out.len() / 2,
                    last_error: 0,
                });
            }
            self.inner.read_exact(addr, out)
        }
        fn region_at(&mut self, addr: u64) -> Option<RegionInfo> {
            self.inner.region_at(addr)
        }
        fn bytes_read(&self) -> u64 {
            self.inner.bytes_read()
        }
        fn budget_bytes(&self) -> u64 {
            self.inner.budget_bytes()
        }
    }

    #[test]
    fn partial_read_surfaces_error_not_zero_fill() {
        let mut inner = FakeLiveMemory::new(1 << 20);
        inner.add_rw(0x1000, 0x100);
        inner.write_u64(0x1000, 0xDEADBEEF);
        let mut mem = ShortReadMemory { inner };
        let err = mem.read_u64(0x1000).unwrap_err();
        assert!(matches!(err, LiveError::PartialRead { .. }));
    }
}
