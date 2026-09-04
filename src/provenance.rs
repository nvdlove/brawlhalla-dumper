#![allow(dead_code)]
//! Provenance tracking for all numeric values and offsets.
//!
//! Every value must carry a source and confidence status.

use serde::{Deserialize, Serialize};

/// Address/offset category classification.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValueCategory {
    ModuleRva,
    AbsoluteProcessAddress,
    ObjectFieldOffset,
    PointerChainStep,
    VtableRva,
    VtableSlot,
    AbcSlotId,
    AbcTraitIndex,
    InstructionDisplacement,
    StructureSize,
    PoolIndex,
    UnknownNumericConstant,
}

/// Confidence level for a value.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    None,
    Low,
    Medium,
    High,
    VerifiedLive,
    VerifiedBuild,
    VerifiedStatic,
    Corroborated,
    Inferred,
    Stale,
    Rejected,
}

/// Discovery method for a value.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryMethod {
    Hardcoded,
    ManualCeObservation,
    AobSignature,
    StaticDisassembly,
    AbcTraitParsing,
    StructuralFingerprint,
    ValueScan,
    CrossRunCorrelation,
    DocumentationClaim,
    Unknown,
}

/// Provenance record for a single value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueProvenance {
    pub symbol: String,
    pub value_hex: String,
    pub value_dec: usize,
    pub category: ValueCategory,
    pub source_path: String,
    pub target: String,
    pub discovery: DiscoveryMethod,
    pub confidence: Confidence,
    pub notes: Vec<String>,
}

/// Comparison result between a dump value and a reference value.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonResult {
    Match,
    Mismatch,
    MissingFromDump,
    MissingFromReference,
    Ambiguous,
    StaleCandidate,
    UnparseableReference,
}

/// A single comparison entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceComparison {
    pub symbol: String,
    pub dump_value: Option<String>,
    pub reference_value: Option<String>,
    pub reference_source: String,
    pub result: ComparisonResult,
    pub notes: String,
}

/// Full comparison report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonReport {
    pub dump_source: String,
    pub comparisons: Vec<ReferenceComparison>,
    pub summary: ComparisonSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonSummary {
    pub total: usize,
    pub matches: usize,
    pub mismatches: usize,
    pub missing_from_dump: usize,
    pub missing_from_reference: usize,
    pub ambiguous: usize,
    pub stale_candidates: usize,
    pub unparseable: usize,
}
