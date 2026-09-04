#![allow(dead_code)]
//! Structured report generation for static analysis results.
use crate::model::DumpReport;
use crate::static_analysis::identifier::DiscoveryReport;

pub fn generate_static_results(
    report: &DumpReport,
    discovery: Option<&DiscoveryReport>,
    file_count: usize,
    success_count: usize,
    fail_count: usize,
    failures: &[(String, String)],
) -> String {
    let mut out = String::new();
    out.push_str("# Static Analysis Results\n\n");
    out.push_str(&format!("- Files found: {file_count}\n"));
    out.push_str(&format!("- Successful parses: {success_count}\n"));
    out.push_str(&format!("- Failed parses: {fail_count}\n"));
    out.push_str(&format!("- Classes produced: {}\n", report.classes.len()));
    out.push_str(&format!("- Warnings: {}\n\n", report.warnings.len()));
    if !failures.is_empty() {
        out.push_str("## Parse Failures\n\n");
        for (file, reason) in failures {
            out.push_str(&format!("- {file}: {reason}\n"));
        }
        out.push('\n');
    }
    if let Some(disc) = discovery {
        out.push_str("## Player Discovery\n\n");
        if let Some(winner) = &disc.winner {
            out.push_str(&format!("- Winner: {}\n", winner.qname));
            out.push_str(&format!("- Score: {}\n", winner.score));
            out.push_str(&format!("- Confidence: {:?}\n", winner.confidence));
            out.push_str(&format!(
                "- Pools: {}/{}/{}\n",
                winner.pools.u32_count, winner.pools.atom_count, winner.pools.double_count
            ));
            out.push_str(&format!("- Instance size: {}\n", winner.instance_size));
            for e in &winner.evidence {
                out.push_str(&format!("  - {e}\n"));
            }
        }
        out.push_str(&format!("- Candidates: {}\n", disc.candidates.len()));
    }
    out
}
