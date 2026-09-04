//! Loaded-module model and matching helpers.
//!
//! Matching helpers are pure; module enumeration is Windows-only (Toolhelp).

/// A loaded module in the target process.
#[derive(Debug, Clone)]
pub struct LoadedModule {
    /// Module basename (e.g. `Adobe AIR.dll`).
    pub name: String,
    /// Full path on disk when available.
    pub path: String,
    /// Base address of the loaded image.
    pub base: u64,
    /// Loaded image size in bytes (Toolhelp `modBaseSize`).
    pub size: u64,
}

/// `Adobe AIR.dll` — the runtime module Phase 3B fingerprints.
pub const AIR_MODULE_NAME: &str = "Adobe AIR.dll";

/// Exact, case-insensitive basename comparison.
pub fn basename_eq(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Whether a module basename is exactly `Adobe AIR.dll` (case-insensitive).
pub fn is_air_module(name: &str) -> bool {
    basename_eq(name, AIR_MODULE_NAME)
}

/// Find the module whose basename equals `basename` (case-insensitive).
pub fn find_module<'a>(modules: &'a [LoadedModule], basename: &str) -> Option<&'a LoadedModule> {
    modules.iter().find(|m| basename_eq(&m.name, basename))
}

/// Extract a basename from a Windows path (handles both `\` and `/`).
pub fn path_basename(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Whether `addr` lies inside `[base, base+size)`.
pub fn is_in_module(addr: u64, base: u64, size: u64) -> bool {
    match base.checked_add(size) {
        Some(end) => addr >= base && addr < end,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(name: &str, base: u64, size: u64) -> LoadedModule {
        LoadedModule {
            name: name.to_string(),
            path: format!("C:\\dir\\{name}"),
            base,
            size,
        }
    }

    #[test]
    fn air_module_detection_is_case_insensitive() {
        assert!(is_air_module("Adobe AIR.dll"));
        assert!(is_air_module("adobe air.DLL"));
        assert!(is_air_module("ADOBE AIR.DLL"));
        assert!(!is_air_module("AdobeAIR.dll"));
        assert!(!is_air_module("Adobe AIR 32.dll"));
    }

    #[test]
    fn find_module_exact_basename() {
        let ms = vec![
            module("Brawlhalla.exe", 0x1000, 0x1000),
            module("Adobe AIR.dll", 0x2000, 0x3000),
            module("kernel32.dll", 0x3000, 0x1000),
        ];
        let air = find_module(&ms, "adobe air.dll").unwrap();
        assert_eq!(air.base, 0x2000);
        assert!(find_module(&ms, "user32.dll").is_none());
        // No partial-name matching: "AIR" must not match "Adobe AIR.dll".
        assert!(find_module(&ms, "AIR").is_none());
    }

    #[test]
    fn path_basename_extraction() {
        assert_eq!(path_basename("C:\\x\\Adobe AIR.dll"), "Adobe AIR.dll");
        assert_eq!(path_basename("C:/x/Brawlhalla.exe"), "Brawlhalla.exe");
        assert_eq!(path_basename("Brawlhalla.exe"), "Brawlhalla.exe");
    }

    #[test]
    fn module_containment_boundaries() {
        assert!(is_in_module(0x2000, 0x2000, 0x3000));
        assert!(is_in_module(0x4FFF, 0x2000, 0x3000));
        assert!(!is_in_module(0x5000, 0x2000, 0x3000)); // end is exclusive
        assert!(!is_in_module(0x1FFF, 0x2000, 0x3000));
        // Overflow-safe: huge size cannot wrap around and accept anything.
        assert!(!is_in_module(0x10, 0xFFFF_FFFF_FFFF_FFF0, 0x1000));
    }
}
