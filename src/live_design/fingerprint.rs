#![allow(dead_code)] // design infrastructure; its consumers arrive with the Phase 3B backend
//! Runtime fingerprint model (Phase 3B input contract).
//!
//! Pure data: no capture logic, no OS calls. The fingerprint ties every
//! RVA-derived address to one exact executable + AIR module pair. Historical
//! module RVAs must never become trusted on an unknown AIR hash.

use serde::{Deserialize, Serialize};

/// Trust policy for an anchor profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorProfileStatus {
    ExactKnownBuild,
    CompatibleCandidate,
    UnknownBuild,
    MismatchedBuild,
}

impl AnchorProfileStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            AnchorProfileStatus::ExactKnownBuild => "exact_known_build",
            AnchorProfileStatus::CompatibleCandidate => "compatible_candidate",
            AnchorProfileStatus::UnknownBuild => "unknown_build",
            AnchorProfileStatus::MismatchedBuild => "mismatched_build",
        }
    }

    /// Historical module RVAs may only be trusted on an exact known build.
    pub fn permits_historical_rvas(self) -> bool {
        matches!(self, AnchorProfileStatus::ExactKnownBuild)
    }
}

/// Executable / game process identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessFingerprint {
    pub pid: u32,
    pub start_time: String,
    pub architecture: String,
    pub executable_path: String,
    pub exe_sha256: String,
    pub pe_timestamp: u32,
    pub size_of_image: u32,
    pub file_version: String,
}

/// Adobe AIR runtime module identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirFingerprint {
    pub module_name: String,
    pub module_path: String,
    pub module_base: String,
    pub module_size: u64,
    pub sha256: String,
    pub pe_timestamp: u32,
    pub file_version: String,
}

/// A secondary loaded module (for exclusion / cross-checks only).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleRef {
    pub name: String,
    pub base: String,
    pub size: u64,
}

/// Full runtime fingerprint (schema `schemas/runtime_fingerprint.schema.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeFingerprint {
    pub schema_version: String,
    pub captured_at_utc: String,
    pub process: ProcessFingerprint,
    pub air: AirFingerprint,
    #[serde(default)]
    pub other_modules: Vec<ModuleRef>,
    pub anchor_profile: String,
    pub anchor_profile_status: AnchorProfileStatus,
}

impl RuntimeFingerprint {
    /// Internally coherent only when both hashes are present; `unknown_build`
    /// is the default status until cross-checked against a known profile.
    pub fn is_well_formed(&self) -> bool {
        !self.process.exe_sha256.is_empty() && !self.air.sha256.is_empty()
    }

    /// A fingerprint may seed RVA-derived addresses only under an exact match.
    pub fn anchors_trusted(&self) -> bool {
        self.is_well_formed() && self.anchor_profile_status.permits_historical_rvas()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RuntimeFingerprint {
        RuntimeFingerprint {
            schema_version: "1".into(),
            captured_at_utc: "2026-08-06T00:00:00Z".into(),
            process: ProcessFingerprint {
                pid: 4242,
                start_time: "2026-08-06T00:00:00Z".into(),
                architecture: "x86_64".into(),
                executable_path: "C:/games/Brawlhalla/Brawlhalla.exe".into(),
                exe_sha256: "aa".repeat(32),
                pe_timestamp: 0,
                size_of_image: 0x10_0000,
                file_version: "1.0.0.0".into(),
            },
            air: AirFingerprint {
                module_name: "Adobe AIR.dll".into(),
                module_path: "C:/games/Brawlhalla/Adobe AIR.dll".into(),
                module_base: "0x7FF600000000".into(),
                module_size: 0x200_0000,
                sha256: "bb".repeat(32),
                pe_timestamp: 0,
                file_version: "32.0.0.0".into(),
            },
            other_modules: vec![],
            anchor_profile: "bh-32.0.0.0".into(),
            anchor_profile_status: AnchorProfileStatus::UnknownBuild,
        }
    }

    #[test]
    fn fingerprint_roundtrips() {
        let f = sample();
        let json = serde_json::to_string(&f).unwrap();
        let back: RuntimeFingerprint = serde_json::from_str(&json).unwrap();
        assert_eq!(back, f);
    }

    #[test]
    fn unknown_build_does_not_trust_historical_rvas() {
        let mut f = sample();
        assert!(f.is_well_formed());
        assert!(!f.anchors_trusted());
        f.anchor_profile_status = AnchorProfileStatus::ExactKnownBuild;
        assert!(f.anchors_trusted());
        f.anchor_profile_status = AnchorProfileStatus::MismatchedBuild;
        assert!(!f.anchors_trusted());
    }

    #[test]
    fn missing_hashes_are_not_well_formed() {
        let mut f = sample();
        f.process.exe_sha256.clear();
        assert!(!f.is_well_formed());
    }
}
