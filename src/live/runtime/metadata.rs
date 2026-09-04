//! AVM runtime metadata discovery.
//!
//! Relationship-driven chains only (never a blind scan for "the first
//! plausible pointer"):
//!   - AbcEnv:    *[P + playeravmcore::ABC_ENV_OFFSET (0xAD8)]
//!   - ScriptPlayer → SwfPlayer (+0xF0) → DomainEnv (+0x50) → Domain
//!     (PRIMARY +0xD0, SECONDARY +0xD8)
//!   - Pool → DEFAULT_NAMESPACE_SET (+0xB0) → NamespaceSet URIs
//!
//! If the catalog cannot distinguish a structure, it is reported unresolved.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeAddress;
use crate::live::runtime::names::namespace_set_uris;
use crate::live::runtime::probe::{validate_object, Check, ModuleBounds};

pub const P_ABC_ENV_OFFSET: u64 = 0xAD8;
pub const S_SWF_PLAYER_OFFSET: u64 = 0xF0;
pub const SWF_PLAYER_DOMAIN_ENV_OFFSET: u64 = 0x50;
pub const DOMAIN_ENV_PRIMARY_DOMAIN_OFFSET: u64 = 0xD0;
pub const DOMAIN_ENV_SECONDARY_DOMAIN_OFFSET: u64 = 0xD8;
pub const Q_DEFAULT_NS_SET_OFFSET: u64 = 0xB0;

/// Outcome of a single metadata discovery step.
#[derive(Debug, Clone)]
pub struct MetadataStep {
    pub name: String,
    pub status: String, // validated | candidate | unresolved | not_reachable
    pub address: Option<u64>,
    pub detail: String,
    pub checks: Vec<Check>,
}

impl MetadataStep {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "status": self.status,
            "address": self.address.map(hex64),
            "detail": self.detail,
            "checks": self.checks.iter().map(|c| serde_json::json!({"name": c.name, "passed": c.passed, "detail": c.detail})).collect::<Vec<_>>(),
        })
    }
}

/// Run the full AVM metadata discovery over the validated roots.
pub fn discover_avm_metadata(
    mem: &mut dyn LiveMemory,
    bounds: &ModuleBounds,
    p: u64,
    t: u64,
    c: u64,
    s: u64,
    pool_q: u64,
) -> Result<Vec<MetadataStep>, LiveError> {
    let mut steps = Vec::new();

    // 1. AbcEnv attempt (historical P+0xAD8 is null on this build).
    {
        let raw = mem.read_u64(p + P_ABC_ENV_OFFSET)?;
        let mut checks = vec![Check::new(
            "abc_env_slot_readable",
            raw != 0 && raw <= 0x7FFF_FFFF_FFFF,
            format!("*[P+0xAD8] = {}", hex64(raw)),
        )];
        if raw != 0 {
            let (o, ok) = validate_object(mem, bounds, RuntimeAddress::new(raw), false);
            checks.extend(o);
            steps.push(MetadataStep {
                name: "abcenv".to_string(),
                status: if ok { "validated" } else { "candidate" }.to_string(),
                address: Some(raw),
                detail: "relationship not independently proven; structural probe only".to_string(),
                checks,
            });
        } else {
            steps.push(MetadataStep {
                name: "abcenv".to_string(),
                status: "unresolved".to_string(),
                address: None,
                detail: "P+0xAD8 reads null; no scoped abcenv anchors exist to fingerprint an alternative".to_string(),
                checks,
            });
        }
    }

    // 2. Domain chain via ScriptPlayer → SwfPlayer → DomainEnv → Domain.
    {
        let swf = mem.read_u64(s + S_SWF_PLAYER_OFFSET)?;
        let mut checks = vec![Check::new(
            "scriptplayer_swf_player",
            swf != 0 && swf <= 0x7FFF_FFFF_FFFF && mem.is_readable_span(swf, 0x60),
            format!("*[S+0xF0] = {}", hex64(swf)),
        )];
        let mut dstep = MetadataStep {
            name: "domain".to_string(),
            status: "unresolved".to_string(),
            address: None,
            detail: String::new(),
            checks: Vec::new(),
        };
        if swf != 0 && mem.is_readable_span(swf, 0x60) {
            let denv = mem.read_u64(swf + SWF_PLAYER_DOMAIN_ENV_OFFSET)?;
            checks.push(Check::new(
                "swf_player_domain_env",
                denv != 0 && mem.is_readable_span(denv, 0x100),
                format!("*[SwfPlayer+0x50] = {}", hex64(denv)),
            ));
            if denv != 0 && mem.is_readable_span(denv, 0x100) {
                let primary = mem.read_u64(denv + DOMAIN_ENV_PRIMARY_DOMAIN_OFFSET)?;
                let secondary = mem.read_u64(denv + DOMAIN_ENV_SECONDARY_DOMAIN_OFFSET)?;
                let (p_checks, p_ok) =
                    validate_object(mem, bounds, RuntimeAddress::new(primary), false);
                checks.extend(p_checks);
                checks.push(Check::new(
                    "secondary_domain_readable",
                    secondary != 0 && mem.is_readable_span(secondary, 8),
                    format!("secondary = {}", hex64(secondary)),
                ));
                dstep = MetadataStep {
                    name: "domain".to_string(),
                    status: if p_ok { "validated" } else { "candidate" }.to_string(),
                    address: if primary != 0 { Some(primary) } else { None },
                    detail: format!(
                        "DomainEnv chain: S→SwfPlayer(+0x50)→DomainEnv; primary={}, secondary={}",
                        hex64(primary),
                        hex64(secondary)
                    ),
                    checks,
                };
            } else {
                dstep.checks = checks;
                dstep.detail = "DomainEnv not reachable from SwfPlayer".to_string();
            }
        } else {
            dstep.checks = checks;
            dstep.detail = "ScriptPlayer→SwfPlayer not reachable".to_string();
        }
        steps.push(dstep);
    }

    // 3. Namespace set from the validated pool.
    {
        let mut nstep = MetadataStep {
            name: "namespace_set".to_string(),
            status: "unresolved".to_string(),
            address: None,
            detail: String::new(),
            checks: Vec::new(),
        };
        if pool_q != 0 && mem.is_readable_span(pool_q, (Q_DEFAULT_NS_SET_OFFSET + 8) as usize) {
            let nset = mem.read_u64(pool_q + Q_DEFAULT_NS_SET_OFFSET)?;
            let mut checks = vec![Check::new(
                "pool_default_namespace_set",
                nset != 0 && mem.is_readable_span(nset, 0x40),
                format!("*[Q+0xB0] = {}", hex64(nset)),
            )];
            if nset != 0 && mem.is_readable_span(nset, 0x40) {
                let uris = namespace_set_uris(mem, nset)?;
                checks.push(Check::new(
                    "namespace_uris_read",
                    !uris.is_empty(),
                    format!("{} uri(s)", uris.len()),
                ));
                nstep = MetadataStep {
                    name: "namespace_set".to_string(),
                    status: if !uris.is_empty() {
                        "validated"
                    } else {
                        "candidate"
                    }
                    .to_string(),
                    address: Some(nset),
                    detail: format!(
                        "default NamespaceSet with {} uri(s): {}",
                        uris.len(),
                        uris.join(", ")
                    ),
                    checks,
                };
            } else {
                nstep.checks = checks;
                nstep.detail = "pool default NamespaceSet not readable".to_string();
            }
        } else {
            nstep.detail = "pool not validated; namespace chain not attempted".to_string();
        }
        steps.push(nstep);
    }

    // 4. CodeContext identity (already validated via route C).
    steps.push(MetadataStep {
        name: "codecontext".to_string(),
        status: "validated".to_string(),
        address: Some(c),
        detail: "validated by route C (T+0x120 == CODECONTEXT_SLOT_RVA)".to_string(),
        checks: vec![Check::new("route_c_validated", true, hex64(c))],
    });

    // 5. ScriptPlayer vtable-table classification correction (Phase 3C §24).
    //    A normal C++ vtable table lives in readable non-executable memory;
    //    the Phase 3B "supporting-only" verdict was based on requiring the
    //    table page itself to be executable, which is the wrong test. The
    //    corrected test: table readable, table inside the module, and the
    //    sampled function-pointer entries point into executable AIR pages.
    {
        let mut checks = Vec::new();
        let (o_checks, ok) = validate_object(mem, bounds, RuntimeAddress::new(s), false);
        checks.extend(o_checks);
        let vt = if ok { mem.read_u64(s)? } else { 0 };
        checks.push(Check::new(
            "scriptplayer_vtable_table_readable",
            vt != 0 && mem.is_readable_span(vt, 0x40),
            format!("vtable table {}", hex64(vt)),
        ));
        let mut entries_exec = 0u32;
        let mut entries_sampled = 0u32;
        if vt != 0 && mem.is_readable_span(vt, 0x40) {
            for i in 0..8u64 {
                let Ok(entry) = mem.read_u64(vt + i * 8) else {
                    break;
                };
                entries_sampled += 1;
                let in_module = bounds.contains(entry, 1);
                let exec = mem.region_at(entry).map(|r| r.executable).unwrap_or(false);
                checks.push(Check::new(
                    "vtable_entry_exec_air",
                    in_module && exec,
                    format!("entry[{i}] = {}", hex64(entry)),
                ));
                if in_module && exec {
                    entries_exec += 1;
                }
            }
        }
        let status = if entries_exec >= 4 {
            "validated"
        } else if entries_exec > 0 {
            "candidate"
        } else {
            "unresolved"
        };
        steps.push(MetadataStep {
            name: "scriptplayer_vtable".to_string(),
            status: status.to_string(),
            address: if vt != 0 { Some(vt) } else { None },
            detail: format!(
                "vtable table readable + in-module; {entries_exec}/{entries_sampled} sampled entries point into executable AIR pages"
            ),
            checks,
        });
    }

    let _ = t; // T used indirectly by the pool validation; kept for signature clarity
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x2000_0000;
    const P: u64 = 0x0000_7000_0000_1000;

    #[test]
    fn null_abc_env_is_reported_unresolved() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.write_u64(P + P_ABC_ENV_OFFSET, 0);
        let b = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let steps =
            discover_avm_metadata(&mut m, &b, P, P + 0x100, P + 0x200, P + 0x300, 0).unwrap();
        let abc = steps.iter().find(|s| s.name == "abcenv").unwrap();
        assert_eq!(abc.status, "unresolved");
    }

    #[test]
    fn valid_abc_env_candidate_recorded() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.write_u64(P + P_ABC_ENV_OFFSET, 0x7000_0000_2000);
        m.write_u64(0x7000_0000_2000, AIR_BASE + 0x3000); // vtable
        let b = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let steps =
            discover_avm_metadata(&mut m, &b, P, P + 0x100, P + 0x200, P + 0x300, 0).unwrap();
        let abc = steps.iter().find(|s| s.name == "abcenv").unwrap();
        assert_ne!(abc.status, "unresolved");
        assert_eq!(abc.address, Some(0x7000_0000_2000));
    }

    #[test]
    fn scriptplayer_vtable_classification_uses_entry_executability() {
        // Phase 3C §24: the vtable table page need not be executable; the
        // sampled function entries must point into executable AIR pages.
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        let s = 0x0000_7000_0000_1000;
        m.write_u64(s, AIR_BASE + 0x4000); // vtable table inside AIR (rx)
        for i in 0..8u64 {
            m.write_u64(AIR_BASE + 0x4000 + i * 8, AIR_BASE + 0x1000 + i * 0x10);
        }
        let b = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let steps = discover_avm_metadata(&mut m, &b, P, P + 0x100, P + 0x200, s, 0).unwrap();
        let sp = steps
            .iter()
            .find(|x| x.name == "scriptplayer_vtable")
            .unwrap();
        assert_eq!(sp.status, "validated");
    }

    #[test]
    fn scriptplayer_vtable_unresolved_when_entries_not_executable() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        let s = 0x0000_7000_0000_1000;
        m.write_u64(s, AIR_BASE + 0x4000);
        for i in 0..8u64 {
            m.write_u64(AIR_BASE + 0x4000 + i * 8, 0x0000_7000_0000_2000 + i * 0x10);
        }
        let b = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let steps = discover_avm_metadata(&mut m, &b, P, P + 0x100, P + 0x200, s, 0).unwrap();
        let sp = steps
            .iter()
            .find(|x| x.name == "scriptplayer_vtable")
            .unwrap();
        assert_ne!(sp.status, "validated");
    }

    #[test]
    fn domain_chain_reports_unreachable_when_scriptplayer_missing() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x0000_7000_0000_0000, 0x8000);
        m.add_rx(AIR_BASE, AIR_SIZE);
        let b = ModuleBounds {
            base: AIR_BASE,
            size: AIR_SIZE,
        };
        let steps =
            discover_avm_metadata(&mut m, &b, P, P + 0x100, P + 0x200, P + 0x300, 0).unwrap();
        let dom = steps.iter().find(|s| s.name == "domain").unwrap();
        assert_eq!(dom.status, "unresolved");
    }
}
