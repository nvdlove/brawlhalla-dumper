# Live Backend Boundary Design

**Date:** 2026-08-06 | **Status:** Design — Phase 3 implementation target

## Interface Definitions

```rust
/// Read memory from a target process. Phase 3 Windows-only implementation.
pub trait MemoryReader {
    /// Read `out.len()` bytes from `address`. Returns error on partial read
    /// or inaccessible memory.
    fn read_exact(&self, address: usize, out: &mut [u8]) -> Result<(), MemoryError>;

    /// Check if `size` bytes at `address` are readable without faulting.
    fn is_readable(&self, address: usize, size: usize) -> bool;
}

/// Inspect a running process. Phase 3 Windows-only implementation.
pub trait ProcessInspector {
    fn process_id(&self) -> u32;
    fn executable_path(&self) -> Result<PathBuf, ProcessError>;
    fn modules(&self) -> Result<Vec<ModuleInfo>, ProcessError>;
    fn memory_regions(&self) -> Result<Vec<MemoryRegion>, ProcessError>;
}
```

## Windows Implementation (Phase 3)

### Required Access Rights
```
PROCESS_QUERY_LIMITED_INFORMATION
PROCESS_QUERY_INFORMATION
PROCESS_VM_READ
```

### Required API Calls
```
OpenProcess
ReadProcessMemory
VirtualQueryEx
CloseHandle
EnumProcessModules (or Toolhelp32Snapshot)
```

### Prohibited
- WriteProcessMemory
- CreateRemoteThread
- VirtualAllocEx / VirtualFreeEx
- SetWindowsHookEx
- DLL injection (LoadLibrary, manual map)
- DebugActiveProcess
- DuplicateHandle with elevated rights

### Handle Lifecycle
- Open on attach, close on drop
- No handle sharing between threads
- No handle inheritance

### Validation Rules
- 64-bit process only (reject 32-bit)
- Module base != 0 before any RVA access
- Address + size overflow check before every read
- Region protection check (PAGE_READ* or PAGE_EXECUTE_READ*)
- Partial read returns error (no silent zero-fill)
- Alignment check for pointer-sized reads

### Module Fingerprinting
- SHA-256 of on-disk module file
- PE header timestamp
- Export directory check (optional)

## No Live Claims

The standalone crate currently contains NO live process access code.
All operations are static file analysis only.
