//! Historical-anchor trust policy.
//!
//! Phase 3A catalogged the historical RVAs as `pinned_reference`, not
//! guaranteed-current values. This module encodes the policy:
//!
//! * An **exact known-build** profile requires an exact AIR SHA-256 match
//!   against the historically pinned hash (from
//!   `stratum-main/generated/dumper/tamarin_structs.rs`).
//! * Strict mode refuses anything that is not an exact known build.
//! * Candidate-probe mode allows read-only empirical testing of the
//!   documented RVAs, but can at most reach `compatible_candidate` — it never
//!   promotes to `exact_known_build`.

/// Historical AIR SHA-256 the pinned RVAs were pinned against
/// (`AIR_DLL_HASH_PINNED_AGAINST`, pinned 2026-05-11). Lowercased.
pub const KNOWN_AIR_SHA256: &str =
    "714be535cf0abb294041d354d9d8a57de4f47a414cbeb7a3105ee9798d9669e4";

/// Anchor-profile status values (must match the schema enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileStatus {
    ExactKnownBuild,
    CompatibleCandidate,
    UnknownBuild,
    /// Reserved for a future known-hash profile that no longer matches.
    #[allow(dead_code)]
    MismatchedBuild,
}

impl ProfileStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProfileStatus::ExactKnownBuild => "exact_known_build",
            ProfileStatus::CompatibleCandidate => "compatible_candidate",
            ProfileStatus::UnknownBuild => "unknown_build",
            ProfileStatus::MismatchedBuild => "mismatched_build",
        }
    }

    /// Schema-round-trip helper; exercised by unit tests.
    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "exact_known_build" => Some(ProfileStatus::ExactKnownBuild),
            "compatible_candidate" => Some(ProfileStatus::CompatibleCandidate),
            "unknown_build" => Some(ProfileStatus::UnknownBuild),
            "mismatched_build" => Some(ProfileStatus::MismatchedBuild),
            _ => None,
        }
    }
}

/// Initial status derived purely from the AIR SHA-256.
pub fn initial_profile_status(air_sha256: &str) -> ProfileStatus {
    if air_sha256.eq_ignore_ascii_case(KNOWN_AIR_SHA256) {
        ProfileStatus::ExactKnownBuild
    } else {
        ProfileStatus::UnknownBuild
    }
}

/// Anchor-validation modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationMode {
    /// Default: only proceeds on an exact known build.
    Strict,
    /// Explicit `--probe-historical-candidates`: empirically probe documented
    /// RVAs read-only; historical candidates stay classified as candidates.
    HistoricalCandidateProbe,
}

impl ValidationMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ValidationMode::Strict => "strict",
            ValidationMode::HistoricalCandidateProbe => "historical_candidate_probe",
        }
    }
}

/// Whether strict mode allows running against this initial status.
pub fn strict_allows(status: ProfileStatus) -> bool {
    status == ProfileStatus::ExactKnownBuild
}

/// Minimum number of independent relationship routes required for a
/// `compatible_candidate` classification.
pub const REQUIRED_INDEPENDENT_ROUTES: usize = 2;

/// Result of the profile assessment after sampling.
#[derive(Debug, Clone)]
pub struct Assessment {
    pub status: ProfileStatus,
    pub independent_routes_passed: usize,
    pub required_independent_routes: usize,
    /// True when candidate probing promoted an unprofiled build to
    /// `compatible_candidate` based on observed relationships.
    pub historical_candidates_promoted: bool,
    pub reason: String,
}

/// Assess the final profile from the mode, the initial status, and the stable
/// route outcomes. Never promotes to `exact_known_build` without an exact
/// hash match.
pub fn assess(mode: ValidationMode, initial: ProfileStatus, stable_routes: &[bool]) -> Assessment {
    let passed = stable_routes.iter().filter(|&&b| b).count();
    match mode {
        ValidationMode::Strict => Assessment {
            // Strict only runs when `initial == ExactKnownBuild`; the status
            // is the hash-determined one, and historical candidates were
            // never promoted.
            status: initial,
            independent_routes_passed: passed,
            required_independent_routes: REQUIRED_INDEPENDENT_ROUTES,
            historical_candidates_promoted: false,
            reason: format!(
                "strict mode; exact known AIR hash; {passed}/{} independent routes stable",
                REQUIRED_INDEPENDENT_ROUTES
            ),
        },
        ValidationMode::HistoricalCandidateProbe => {
            if initial == ProfileStatus::ExactKnownBuild {
                Assessment {
                    status: ProfileStatus::ExactKnownBuild,
                    independent_routes_passed: passed,
                    required_independent_routes: REQUIRED_INDEPENDENT_ROUTES,
                    historical_candidates_promoted: false,
                    reason: format!(
                        "exact known AIR hash matched; {passed}/{} independent routes stable",
                        REQUIRED_INDEPENDENT_ROUTES
                    ),
                }
            } else if passed >= REQUIRED_INDEPENDENT_ROUTES {
                Assessment {
                    status: ProfileStatus::CompatibleCandidate,
                    independent_routes_passed: passed,
                    required_independent_routes: REQUIRED_INDEPENDENT_ROUTES,
                    historical_candidates_promoted: true,
                    reason: format!(
                        "{passed} independent routes stable on an unprofiled AIR build; historical candidates classified compatible (not exact)"
                    ),
                }
            } else {
                Assessment {
                    status: ProfileStatus::UnknownBuild,
                    independent_routes_passed: passed,
                    required_independent_routes: REQUIRED_INDEPENDENT_ROUTES,
                    historical_candidates_promoted: false,
                    reason: format!(
                        "{passed}/{} independent routes stable; insufficient for compatible_candidate",
                        REQUIRED_INDEPENDENT_ROUTES
                    ),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_hash_matches_case_insensitively() {
        assert_eq!(
            initial_profile_status(&KNOWN_AIR_SHA256.to_uppercase()),
            ProfileStatus::ExactKnownBuild
        );
        assert_eq!(
            initial_profile_status(
                "0000000000000000000000000000000000000000000000000000000000000000"
            ),
            ProfileStatus::UnknownBuild
        );
    }

    #[test]
    fn strict_allows_only_exact_known_build() {
        assert!(strict_allows(ProfileStatus::ExactKnownBuild));
        assert!(!strict_allows(ProfileStatus::UnknownBuild));
        assert!(!strict_allows(ProfileStatus::CompatibleCandidate));
    }

    #[test]
    fn candidate_probe_two_routes_promotes_compatible() {
        let a = assess(
            ValidationMode::HistoricalCandidateProbe,
            ProfileStatus::UnknownBuild,
            &[true, true, false],
        );
        assert_eq!(a.status, ProfileStatus::CompatibleCandidate);
        assert!(a.historical_candidates_promoted);
        assert_eq!(a.independent_routes_passed, 2);
    }

    #[test]
    fn candidate_probe_one_route_stays_unknown() {
        let a = assess(
            ValidationMode::HistoricalCandidateProbe,
            ProfileStatus::UnknownBuild,
            &[true, false, false],
        );
        assert_eq!(a.status, ProfileStatus::UnknownBuild);
        assert!(!a.historical_candidates_promoted);
    }

    #[test]
    fn exact_hash_never_demoted_by_route_failure() {
        // The *build* is exact by hash; route count is reported separately.
        let a = assess(
            ValidationMode::HistoricalCandidateProbe,
            ProfileStatus::ExactKnownBuild,
            &[false, false, false],
        );
        assert_eq!(a.status, ProfileStatus::ExactKnownBuild);
        assert!(!a.historical_candidates_promoted);
        assert_eq!(a.independent_routes_passed, 0);
    }

    #[test]
    fn profile_status_round_trip() {
        for s in [
            ProfileStatus::ExactKnownBuild,
            ProfileStatus::CompatibleCandidate,
            ProfileStatus::UnknownBuild,
            ProfileStatus::MismatchedBuild,
        ] {
            assert_eq!(ProfileStatus::from_str(s.as_str()), Some(s));
        }
        assert_eq!(ProfileStatus::from_str("trusted_forever"), None);
    }
}
