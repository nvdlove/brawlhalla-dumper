//! Brawlhalla process discovery.
//!
//! The ranking core is pure and platform-independent (unit-tested without
//! Windows); the actual process enumeration uses Toolhelp on Windows.

/// Normalized process architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    X86,
    Arm64,
}

impl Arch {
    /// Human-readable form.
    pub fn as_str(&self) -> &'static str {
        match self {
            Arch::X86_64 => "x86_64",
            Arch::X86 => "x86",
            Arch::Arm64 => "arm64",
        }
    }

    /// Pointer width in bits.
    pub fn pointer_width(&self) -> u32 {
        match self {
            Arch::X86_64 => 64,
            Arch::Arm64 => 64,
            Arch::X86 => 32,
        }
    }
}

/// `IMAGE_FILE_MACHINE_UNKNOWN` — reported by `IsWow64Process2` for native
/// (non-WOW64) processes; the native machine is then authoritative.
pub const IMAGE_FILE_MACHINE_UNKNOWN: u16 = 0;
/// `IMAGE_FILE_MACHINE_AMD64`.
pub const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
/// `IMAGE_FILE_MACHINE_I386`.
pub const IMAGE_FILE_MACHINE_I386: u16 = 0x014C;
/// `IMAGE_FILE_MACHINE_ARM64`.
pub const IMAGE_FILE_MACHINE_ARM64: u16 = 0xAA64;

/// Resolve the effective machine architecture of a process.
///
/// `IsWow64Process2` reports `IMAGE_FILE_MACHINE_UNKNOWN` (0) for native
/// (non-WOW64) processes; in that case the native machine is authoritative.
pub fn effective_machine(process_machine: u16, native_machine: u16) -> u16 {
    if process_machine == IMAGE_FILE_MACHINE_UNKNOWN {
        native_machine
    } else {
        process_machine
    }
}

/// Normalize a Windows machine value (from `IsWow64Process2`) into `Arch`.
///
/// `IsWow64Process2` reports the *process* machine: `AMD64` for a native
/// 64-bit process, `I386` for a WOW64 (32-bit-under-64) process.
pub fn normalize_arch(process_machine: u16) -> Option<Arch> {
    match process_machine {
        IMAGE_FILE_MACHINE_AMD64 => Some(Arch::X86_64),
        IMAGE_FILE_MACHINE_I386 => Some(Arch::X86),
        IMAGE_FILE_MACHINE_ARM64 => Some(Arch::Arm64),
        _ => None,
    }
}

/// Whether an executable basename matches Brawlhalla (case-insensitive).
pub fn is_brawlhalla_name(basename: &str) -> bool {
    let lower = basename.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "brawlhalla.exe" | "brawlhalla" | "brawl halla.exe" | "brawl halla"
    )
}

/// A process candidate discovered during automatic selection.
#[derive(Debug, Clone)]
pub struct ProcessCandidate {
    pub pid: u32,
    /// Executable basename from Toolhelp (`szExeFile`).
    pub exe_name: String,
    /// Full executable path when available.
    pub exe_path: Option<String>,
    /// Detected architecture when available.
    pub arch: Option<Arch>,
    /// Whether `Adobe AIR.dll` was observed among its loaded modules.
    pub has_air_module: bool,
}

/// Outcome of automatic candidate selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Exactly one candidate selected.
    Selected(u32),
    /// No candidate found.
    None,
    /// Multiple candidates that cannot be safely distinguished.
    Ambiguous(Vec<String>),
}

/// Rank candidates per the Phase 3B policy:
/// 1. Prefer candidates with a loaded `Adobe AIR.dll` module.
/// 2. If exactly one top candidate remains, select it.
/// 3. Zero candidates -> `None`; multiple top candidates -> `Ambiguous`.
pub fn select_candidate(candidates: &[ProcessCandidate]) -> Selection {
    if candidates.is_empty() {
        return Selection::None;
    }
    let best: Vec<&ProcessCandidate> = candidates.iter().filter(|c| c.has_air_module).collect();
    let pool = if best.is_empty() {
        // No candidate proves an AIR module; fall back to name-only
        // candidates and report the fact at the call site.
        candidates.iter().collect()
    } else {
        best
    };
    if pool.len() == 1 {
        return Selection::Selected(pool[0].pid);
    }
    Selection::Ambiguous(
        pool.iter()
            .map(|c| {
                format!(
                    "{} (pid {}, arch {}, path {})",
                    c.exe_name,
                    c.pid,
                    c.arch.map(|a| a.as_str()).unwrap_or("?"),
                    c.exe_path.as_deref().unwrap_or("?")
                )
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(pid: u32, name: &str, air: bool) -> ProcessCandidate {
        ProcessCandidate {
            pid,
            exe_name: name.to_string(),
            exe_path: None,
            arch: Some(Arch::X86_64),
            has_air_module: air,
        }
    }

    #[test]
    fn brawlhalla_name_matching_is_case_insensitive() {
        assert!(is_brawlhalla_name("Brawlhalla.exe"));
        assert!(is_brawlhalla_name("BRAWLHALLA.EXE"));
        assert!(is_brawlhalla_name("brawlhalla"));
        assert!(!is_brawlhalla_name("BrawlHallaLauncher"));
        assert!(!is_brawlhalla_name("brawlhalla-dumper.exe"));
        assert!(!is_brawlhalla_name("brawlhalla-dumper-gui.exe"));
        assert!(!is_brawlhalla_name("steam.exe"));
        assert!(!is_brawlhalla_name("Adobe AIR.dll"));
    }

    #[test]
    fn single_candidate_selected() {
        let s = select_candidate(&[cand(100, "Brawlhalla.exe", false)]);
        assert_eq!(s, Selection::Selected(100));
    }

    #[test]
    fn air_module_preference_breaks_tie() {
        let s = select_candidate(&[
            cand(100, "Brawlhalla.exe", false),
            cand(200, "Brawlhalla.exe", true),
        ]);
        assert_eq!(s, Selection::Selected(200));
    }

    #[test]
    fn multiple_air_candidates_ambiguous() {
        let s = select_candidate(&[
            cand(100, "Brawlhalla.exe", true),
            cand(200, "Brawlhalla.exe", true),
        ]);
        match s {
            Selection::Ambiguous(list) => assert_eq!(list.len(), 2),
            _ => panic!("expected ambiguous"),
        }
    }

    #[test]
    fn no_candidates_none() {
        assert_eq!(select_candidate(&[]), Selection::None);
    }

    #[test]
    fn effective_machine_resolution() {
        // Native x64: UNKNOWN process machine, AMD64 native machine.
        assert_eq!(
            effective_machine(IMAGE_FILE_MACHINE_UNKNOWN, IMAGE_FILE_MACHINE_AMD64),
            IMAGE_FILE_MACHINE_AMD64
        );
        // WOW64 x86-under-x64: I386 process machine.
        assert_eq!(
            effective_machine(IMAGE_FILE_MACHINE_I386, IMAGE_FILE_MACHINE_AMD64),
            IMAGE_FILE_MACHINE_I386
        );
        // Native x64 reports AMD64 directly on some systems.
        assert_eq!(
            effective_machine(IMAGE_FILE_MACHINE_AMD64, IMAGE_FILE_MACHINE_AMD64),
            IMAGE_FILE_MACHINE_AMD64
        );
    }

    #[test]
    fn arch_normalization() {
        assert_eq!(normalize_arch(IMAGE_FILE_MACHINE_AMD64), Some(Arch::X86_64));
        assert_eq!(normalize_arch(IMAGE_FILE_MACHINE_I386), Some(Arch::X86));
        assert_eq!(normalize_arch(IMAGE_FILE_MACHINE_ARM64), Some(Arch::Arm64));
        assert_eq!(normalize_arch(0x1234), None);
        assert_eq!(Arch::X86_64.as_str(), "x86_64");
        assert_eq!(Arch::X86.pointer_width(), 32);
        assert_eq!(Arch::X86_64.pointer_width(), 64);
        assert_eq!(Arch::Arm64.pointer_width(), 64);
    }
}
