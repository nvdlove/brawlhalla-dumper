//! Optional `bh-dumper.toml` configuration.
//!
//! Contract: configuration is strictly *read-side* — output locations,
//! parallelism, verbosity, database paths. No option may enable memory
//! writes, injection, hooks, or any other mutation capability; there is
//! deliberately no such field here.
//!
//! Precedence (highest wins): explicit CLI flags > `--config <path>` >
//! `./bh-dumper.toml` (when present) > built-in defaults. Absent files and
//! absent keys are not errors; everything defaults.

use crate::error::BhError;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Default config file name probed in the current directory.
pub const DEFAULT_CONFIG_FILE: &str = "bh-dumper.toml";

/// Read-side-only dumper configuration.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DumperConfig {
    /// Default directory for generated artifacts.
    pub output_dir: Option<PathBuf>,
    /// Worker-thread override for parallel (rayon) scans; `None`/`Some(0)`
    /// means the rayon default (logical cores).
    pub threads: Option<usize>,
    /// Default verbosity when neither `--quiet` nor `--verbose` is passed.
    pub verbose: Option<bool>,
    /// Location of the build-history database used by `builds`/`compare`.
    pub build_db: Option<PathBuf>,
}

impl DumperConfig {
    /// Effective worker count; `None` lets rayon pick.
    pub fn threads(&self) -> Option<usize> {
        self.threads.filter(|t| *t > 0)
    }
}

/// Parse configuration from an explicit file path.
pub fn load(path: &Path) -> Result<DumperConfig, BhError> {
    let text = std::fs::read_to_string(path).map_err(|e| BhError::InvalidInput {
        reason: format!("cannot read config {}: {e}", path.display()),
    })?;
    toml::from_str(&text).map_err(|e| BhError::InvalidInput {
        reason: format!("invalid config {}: {e}", path.display()),
    })
}

/// Load from an explicit path when given, otherwise from
/// `./bh-dumper.toml` when it exists, otherwise the default config.
pub fn load_optional(explicit: Option<&Path>) -> Result<DumperConfig, BhError> {
    if let Some(path) = explicit {
        return load(path);
    }
    let cwd_default = Path::new(DEFAULT_CONFIG_FILE);
    if cwd_default.is_file() {
        return load(cwd_default);
    }
    Ok(DumperConfig::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_config() {
        let cfg: DumperConfig = toml::from_str(
            r#"
output_dir = "output/platform"
threads = 8
verbose = true
build_db = "output/builds/db.json"
"#,
        )
        .unwrap();
        assert_eq!(cfg.output_dir, Some(PathBuf::from("output/platform")));
        assert_eq!(cfg.threads(), Some(8));
        assert_eq!(cfg.verbose, Some(true));
        assert_eq!(cfg.build_db, Some(PathBuf::from("output/builds/db.json")));
    }

    #[test]
    fn empty_config_defaults_everything() {
        let cfg: DumperConfig = toml::from_str("").unwrap();
        assert!(cfg.output_dir.is_none());
        assert_eq!(cfg.threads(), None, "0/absent means rayon default");
        assert!(cfg.verbose.is_none());
        assert!(cfg.build_db.is_none());
    }

    #[test]
    fn zero_threads_falls_back_to_rayon_default() {
        let cfg: DumperConfig = toml::from_str("threads = 0").unwrap();
        assert_eq!(cfg.threads(), None);
    }

    #[test]
    fn unknown_fields_are_rejected() {
        // Guard rail: a typo must not silently disable a setting, and no
        // future write/injection knob can sneak in unnoticed.
        assert!(toml::from_str::<DumperConfig>("enable_memory_writes = true").is_err());
    }

    #[test]
    fn malformed_toml_is_an_invalid_input_error() {
        let dir = std::env::temp_dir().join(format!(
            "bh_config_test_{}_{}",
            std::process::id(),
            crate::core::envelope::now_unix()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bh-dumper.toml");
        std::fs::write(&path, "threads = [").unwrap();
        match load(&path) {
            Err(BhError::InvalidInput { .. }) => {}
            other => panic!("expected InvalidInput, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn optional_load_defaults_when_absent() {
        let cfg = load_optional(Some(Path::new("definitely/missing/bh-dumper.toml")));
        assert!(cfg.is_err(), "explicit missing config must error");
        // No explicit path: whatever the cwd holds, it must not panic.
        let _ = load_optional(None).unwrap();
    }
}
