//! Empirical validation of the historical Adobe AIR runtime anchors.
//!
//! Reads only the documented slot/vtable RVAs and the documented object
//! offsets. It does **not** read Player/Entity/GameType/roster/camera state,
//! does not heap/AOB scan, and never walks supporting structures.
//!
//! Everything here operates against `LiveMemory`, so the same logic runs
//! against the real process (via `ProcessMemory`) and against
//! `FakeLiveMemory` in tests.

use crate::live::memory::LiveMemory;
use crate::live::modules::is_in_module;
use crate::live::output::hex64;
use serde_json::{json, Value};

// ── Historical anchor constants (Phase 3A catalog: pinned_reference) ────────

/// Slot RVA holding the MMgc/GC context, *not* AvmCore. Diagnostic only.
pub const AVMCORE_SLOT_RVA: u64 = 0x1218FE0;
/// Slot RVA holding the PlayerAvmCore object.
pub const PLAYERAVMCORE_SLOT_RVA: u64 = 0x1219040;
/// Slot RVA holding the PlayerToplevel object.
pub const PLAYERTOPLEVEL_SLOT_RVA: u64 = 0x1218FF0;
/// Slot RVA holding the Host object.
pub const HOST_SLOT_RVA: u64 = 0x1219038;
/// Slot RVA holding the ScriptPlayer object.
pub const SCRIPTPLAYER_SLOT_RVA: u64 = 0x1219048;
/// Slot RVA holding the CodeContext object.
pub const CODECONTEXT_SLOT_RVA: u64 = 0x1219020;
/// Historical PlayerAvmCore vtable RVA.
pub const PLAYERAVMCORE_VTABLE_RVA: u64 = 0xE42880;
/// Historical PlayerToplevel vtable RVA.
pub const PLAYERTOPLEVEL_VTABLE_RVA: u64 = 0xECCA78;

/// `playeravmcore::HOST_BACKREF_OFFSET`.
pub const HOST_BACKREF_OFFSET: u64 = 0xAC0;
/// `playeravmcore::ABC_ENV_OFFSET` (supporting pointer only).
pub const ABC_ENV_OFFSET: u64 = 0xAD8;
/// `playeravmcore::ACTIVE_POOL_OFFSET` (supporting pointer only).
pub const ACTIVE_POOL_OFFSET: u64 = 0xAE8;
/// `playertoplevel::AVMCORE_BACKREF_OFFSET` (route A).
pub const AVMCORE_BACKREF_OFFSET: u64 = 0x20;
/// `playertoplevel::CODE_CONTEXT_OFFSET` (route C).
pub const CODE_CONTEXT_OFFSET: u64 = 0x120;
/// `playertoplevel::POOL_OBJECT_OFFSET` (documented; not consumed in Phase 3B).
#[allow(dead_code)]
pub const POOL_OBJECT_OFFSET: u64 = 0x100;

/// Maximum canonical x64 user-space address (47-bit user space).
pub const X64_USER_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;

/// Number of vtable entries probed for plausibility.
pub const VTABLE_ENTRIES_PROBED: usize = 4;

/// A `PIN_REQUIRED` historical anchor is one whose value is still `0x0`;
/// such anchors must never be probed as runtime routes.
pub fn is_pin_required(rva: u64) -> bool {
    rva == 0
}

// ── Checks ───────────────────────────────────────────────────────────────────

/// A single named check with an explicit pass/fail (never collapsed).
#[derive(Debug, Clone)]
pub struct Check {
    pub name: String,
    pub pass: bool,
    pub detail: String,
}

impl Check {
    pub fn new(name: &str, pass: bool, detail: String) -> Self {
        Check {
            name: name.to_string(),
            pass,
            detail,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({ "name": self.name, "pass": self.pass, "detail": self.detail })
    }
}

// ── Slot validation ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRole {
    /// Feeds the P/T/H/C graph used by the independent routes.
    Primary,
    /// Recorded diagnostically only; never counted as a route.
    LegacyDiagnosticOnly,
    /// Supporting evidence only (ScriptPlayer).
    Supporting,
}

impl SlotRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            SlotRole::Primary => "primary",
            SlotRole::LegacyDiagnosticOnly => "legacy_diagnostic_only",
            SlotRole::Supporting => "supporting",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotStatus {
    Pass,
    Fail,
    /// Pointer read succeeded but was null.
    Null,
    /// The slot itself could not be read.
    Unknown,
}

impl SlotStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            SlotStatus::Pass => "pass",
            SlotStatus::Fail => "fail",
            SlotStatus::Null => "null",
            SlotStatus::Unknown => "unknown",
        }
    }
}

/// Validation outcome for one candidate slot.
#[derive(Debug, Clone)]
pub struct SlotResult {
    pub qualified_symbol: &'static str,
    pub role: SlotRole,
    pub rva: u64,
    pub slot_address: u64,
    pub observed_pointer: Option<u64>,
    pub status: SlotStatus,
    pub checks: Vec<Check>,
    pub notes: Vec<String>,
}

impl SlotResult {
    pub fn to_json(&self) -> Value {
        json!({
            "qualified_symbol": self.qualified_symbol,
            "role": self.role.as_str(),
            "rva": hex64(self.rva),
            "slot_address": hex64(self.slot_address),
            "observed_pointer": self.observed_pointer.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "status": self.status.as_str(),
            "checks": self.checks.iter().map(Check::to_json).collect::<Vec<_>>(),
            "notes": self.notes,
        })
    }
}

/// Candidate slot table. All RVAs come from the Phase 3A catalog as
/// `pinned_reference`; none are `PIN_REQUIRED` (0x0).
pub const SLOT_DEFS: &[(&str, u64, SlotRole)] = &[
    (
        "PLAYERAVMCORE_SLOT_RVA",
        PLAYERAVMCORE_SLOT_RVA,
        SlotRole::Primary,
    ),
    (
        "PLAYERTOPLEVEL_SLOT_RVA",
        PLAYERTOPLEVEL_SLOT_RVA,
        SlotRole::Primary,
    ),
    ("HOST_SLOT_RVA", HOST_SLOT_RVA, SlotRole::Primary),
    (
        "CODECONTEXT_SLOT_RVA",
        CODECONTEXT_SLOT_RVA,
        SlotRole::Primary,
    ),
    (
        "SCRIPTPLAYER_SLOT_RVA",
        SCRIPTPLAYER_SLOT_RVA,
        SlotRole::Supporting,
    ),
    (
        "AVMCORE_SLOT_RVA",
        AVMCORE_SLOT_RVA,
        SlotRole::LegacyDiagnosticOnly,
    ),
];

/// Validate one candidate slot at `air_base + rva`.
pub fn validate_slot<M: LiveMemory>(
    mem: &mut M,
    air_base: u64,
    air_size: u64,
    qualified_symbol: &'static str,
    role: SlotRole,
    rva: u64,
) -> SlotResult {
    let mut checks = Vec::new();
    let mut notes = Vec::new();

    if is_pin_required(rva) {
        notes.push("PIN_REQUIRED anchor (value 0x0); not probed".into());
        return SlotResult {
            qualified_symbol,
            role,
            rva,
            slot_address: 0,
            observed_pointer: None,
            status: SlotStatus::Unknown,
            checks,
            notes,
        };
    }

    // 1. RVA inside module.
    let rva_ok = rva < air_size;
    checks.push(Check::new(
        "rva_inside_module",
        rva_ok,
        format!("rva 0x{rva:X} < module size 0x{air_size:X}"),
    ));

    // 2. Checked slot address arithmetic.
    let Some(slot_addr) = air_base.checked_add(rva) else {
        checks.push(Check::new(
            "slot_address_checked",
            false,
            format!("0x{:X} + 0x{rva:X} overflows", air_base),
        ));
        return SlotResult {
            qualified_symbol,
            role,
            rva,
            slot_address: 0,
            observed_pointer: None,
            status: SlotStatus::Fail,
            checks,
            notes,
        };
    };

    // 3. Slot span inside the module.
    let span_ok = is_in_module(slot_addr, air_base, air_size)
        && slot_addr
            .checked_add(8)
            .is_some_and(|e| e <= air_base + air_size);
    checks.push(Check::new(
        "slot_span_inside_module",
        span_ok,
        format!("[0x{slot_addr:X}, +8) inside [0x{air_base:X}, +0x{air_size:X})"),
    ));

    // 4. Slot page readable.
    let readable = mem.is_readable_span(slot_addr, 8);
    checks.push(Check::new(
        "slot_page_readable",
        readable,
        format!("0x{slot_addr:X}..+8"),
    ));

    // 5. Read the qword pointer.
    let mut observed = None;
    let mut status = SlotStatus::Unknown;
    match mem.read_u64(slot_addr) {
        Ok(v) => observed = Some(v),
        Err(e) => {
            checks.push(Check::new("read_pointer", false, e.to_string()));
        }
    }

    if let Some(p) = observed {
        // 6. Non-null.
        let non_null = p != 0;
        checks.push(Check::new("pointer_non_null", non_null, hex64(p)));
        // 7. Canonical x64 user pointer.
        let canonical = p <= X64_USER_MAX;
        checks.push(Check::new(
            "pointer_canonical_x64_user",
            canonical,
            format!("{p:#X} <= {X64_USER_MAX:#X}"),
        ));
        // 8. Alignment.
        let aligned = p % 8 == 0;
        checks.push(Check::new(
            "pointer_aligned_8",
            aligned,
            format!("{p:#X} % 8"),
        ));
        // 9. Target page readable.
        let target_readable = if canonical && aligned {
            mem.is_readable_span(p, 8)
        } else {
            false
        };
        checks.push(Check::new(
            "target_page_readable",
            target_readable,
            format!("0x{p:X}..+8"),
        ));
        status = if p == 0 {
            SlotStatus::Null
        } else if non_null && canonical && aligned && target_readable {
            SlotStatus::Pass
        } else {
            SlotStatus::Fail
        };
    }

    SlotResult {
        qualified_symbol,
        role,
        rva,
        slot_address: slot_addr,
        observed_pointer: observed,
        status,
        checks,
        notes,
    }
}

// ── Vtable validation ────────────────────────────────────────────────────────

/// Validation outcome for an object's vtable.
#[derive(Debug, Clone)]
pub struct VtableResult {
    pub vtable: Option<u64>,
    pub plausible: bool,
    pub historical_vtable_match: bool,
    pub vtable_rva_observed: Option<u64>,
    pub checks: Vec<Check>,
}

impl VtableResult {
    pub fn to_json(&self) -> Value {
        json!({
            "vtable": self.vtable.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "plausible": self.plausible,
            "historical_vtable_match": self.historical_vtable_match,
            "vtable_rva_observed": self.vtable_rva_observed.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "checks": self.checks.iter().map(Check::to_json).collect::<Vec<_>>(),
        })
    }
}

/// Validate `obj`'s vtable: readable, inside the AIR image, first
/// `VTABLE_ENTRIES_PROBED` entries readable and pointing into executable AIR
/// pages. `expected_vtable_rva` is historical evidence only — a differing but
/// valid vtable is recorded, not automatically rejected.
pub fn validate_vtable<M: LiveMemory>(
    mem: &mut M,
    air_base: u64,
    air_size: u64,
    obj: u64,
    expected_vtable_rva: u64,
) -> VtableResult {
    let mut checks = Vec::new();
    let mut vtable = None;
    let mut plausible = false;

    let read = mem.read_u64(obj);
    match read {
        Ok(v) => {
            vtable = Some(v);
            checks.push(Check::new("read_vtable_pointer", true, hex64(v)));
        }
        Err(e) => {
            checks.push(Check::new("read_vtable_pointer", false, e.to_string()));
        }
    }

    if let Some(vt) = vtable {
        let non_null = vt != 0;
        let canonical = vt <= X64_USER_MAX;
        let in_module = is_in_module(vt, air_base, air_size);
        let page_readable = canonical && mem.is_readable_span(vt, 8);
        checks.push(Check::new("vtable_non_null", non_null, hex64(vt)));
        checks.push(Check::new(
            "vtable_canonical_x64_user",
            canonical,
            format!("{vt:#X} <= {X64_USER_MAX:#X}"),
        ));
        checks.push(Check::new(
            "vtable_inside_air_module",
            in_module,
            format!("[0x{air_base:X}, +0x{air_size:X})"),
        ));
        checks.push(Check::new(
            "vtable_page_readable",
            page_readable,
            format!("0x{vt:X}..+8"),
        ));

        // First entries readable and pointing into executable AIR regions.
        let mut entries_ok = true;
        for i in 0..VTABLE_ENTRIES_PROBED {
            let entry_addr = vt.checked_add((i * 8) as u64);
            let entry_ok = match entry_addr {
                Some(addr) => match mem.read_u64(addr) {
                    Ok(e) => {
                        let exec_in_air = e != 0
                            && mem.is_executable_address(e)
                            && is_in_module(e, air_base, air_size);
                        checks.push(Check::new(
                            &format!("vtable_entry_{i}_readable_executable_in_air"),
                            exec_in_air,
                            format!("entry {i} = {}", hex64(e)),
                        ));
                        exec_in_air
                    }
                    Err(e) => {
                        checks.push(Check::new(
                            &format!("vtable_entry_{i}_readable_executable_in_air"),
                            false,
                            e.to_string(),
                        ));
                        false
                    }
                },
                None => {
                    checks.push(Check::new(
                        &format!("vtable_entry_{i}_readable_executable_in_air"),
                        false,
                        "address wrap".to_string(),
                    ));
                    false
                }
            };
            entries_ok &= entry_ok;
        }

        plausible = non_null && canonical && in_module && page_readable && entries_ok;
    }

    let (historical_vtable_match, vtable_rva_observed) = match vtable {
        Some(vt) if is_in_module(vt, air_base, air_size) => {
            (vt == air_base + expected_vtable_rva, Some(vt - air_base))
        }
        _ => (false, None),
    };

    VtableResult {
        vtable,
        plausible,
        historical_vtable_match,
        vtable_rva_observed,
        checks,
    }
}

// ── Independent relationship routes ──────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteStatus {
    Pass,
    Fail,
    Unknown,
}

impl RouteStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            RouteStatus::Pass => "pass",
            RouteStatus::Fail => "fail",
            RouteStatus::Unknown => "unknown",
        }
    }
}

/// Outcome of one independent back-reference relationship.
#[derive(Debug, Clone)]
pub struct RouteResult {
    pub name: &'static str,
    pub status: RouteStatus,
    pub checks: Vec<Check>,
    pub observed: Option<u64>,
    pub expected: Option<u64>,
}

impl RouteResult {
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "status": self.status.as_str(),
            "checks": self.checks.iter().map(Check::to_json).collect::<Vec<_>>(),
            "observed": self.observed.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "expected": self.expected.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
        })
    }
}

/// Read `*(source + offset)` and compare with `expected`.
pub fn route_backref<M: LiveMemory>(
    mem: &mut M,
    name: &'static str,
    source: Option<u64>,
    offset: u64,
    expected: Option<u64>,
) -> RouteResult {
    let mut checks = Vec::new();
    let (Some(src), Some(exp)) = (source, expected) else {
        return RouteResult {
            name,
            status: RouteStatus::Unknown,
            checks,
            observed: None,
            expected,
        };
    };
    let addr = match src.checked_add(offset) {
        Some(a) => a,
        None => {
            checks.push(Check::new(
                "backref_address_checked",
                false,
                "overflow".into(),
            ));
            return RouteResult {
                name,
                status: RouteStatus::Unknown,
                checks,
                observed: None,
                expected,
            };
        }
    };
    let observed = match mem.read_u64(addr) {
        Ok(v) => {
            checks.push(Check::new(
                "backref_readable",
                true,
                format!("*[{}+0x{offset:X}] = {}", hex64(src), hex64(v)),
            ));
            v
        }
        Err(e) => {
            checks.push(Check::new("backref_readable", false, e.to_string()));
            return RouteResult {
                name,
                status: RouteStatus::Unknown,
                checks,
                observed: None,
                expected,
            };
        }
    };
    if exp == 0 {
        checks.push(Check::new(
            "expected_object_non_null",
            false,
            "expected object pointer is null; route cannot be evaluated".to_string(),
        ));
        return RouteResult {
            name,
            status: RouteStatus::Unknown,
            checks,
            observed: None,
            expected,
        };
    }
    let canonical = observed <= X64_USER_MAX;
    let aligned = observed % 8 == 0;
    let target_readable = canonical && aligned && mem.is_readable_span(observed, 8);
    checks.push(Check::new("backref_canonical", canonical, hex64(observed)));
    checks.push(Check::new("backref_aligned", aligned, hex64(observed)));
    checks.push(Check::new(
        "backref_target_readable",
        target_readable,
        format!("0x{observed:X}..+8"),
    ));
    let equal = observed == exp;
    checks.push(Check::new(
        "backref_equals_expected",
        equal,
        format!("{} vs {}", hex64(observed), hex64(exp)),
    ));
    RouteResult {
        name,
        status: if equal {
            RouteStatus::Pass
        } else {
            RouteStatus::Fail
        },
        checks,
        observed: Some(observed),
        expected,
    }
}

// ── Per-sample capture ───────────────────────────────────────────────────────

/// One repeated sample of the anchor graph.
#[derive(Debug, Clone)]
pub struct Sample {
    pub index: u32,
    /// True when P/T/H/C were all captured (the graph is coherent enough to
    /// evaluate routes).
    pub captured: bool,
    pub read_failures: Vec<String>,
    pub p: Option<u64>,
    pub t: Option<u64>,
    pub h: Option<u64>,
    pub c: Option<u64>,
    pub s: Option<u64>,
    pub p_vtable: VtableResult,
    pub t_vtable: VtableResult,
    pub s_ok: bool,
    pub s_vtable_plausible: bool,
    pub s_checks: Vec<Check>,
    pub route_a: RouteResult,
    pub route_b: RouteResult,
    pub route_c: RouteResult,
    pub abc_env: Option<u64>,
    pub active_pool: Option<u64>,
    pub abc_env_ok: bool,
    pub active_pool_ok: bool,
    pub slot_results: Vec<SlotResult>,
}

impl Sample {
    pub fn to_json(&self) -> Value {
        json!({
            "index": self.index,
            "captured": self.captured,
            "read_failures": self.read_failures,
            "p": self.p.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "t": self.t.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "h": self.h.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "c": self.c.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "s": self.s.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "p_vtable": self.p_vtable.to_json(),
            "t_vtable": self.t_vtable.to_json(),
            "s_ok": self.s_ok,
            "s_vtable_plausible": self.s_vtable_plausible,
            "abc_env": self.abc_env.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "abc_env_ok": self.abc_env_ok,
            "active_pool": self.active_pool.map(|v| Value::String(hex64(v))).unwrap_or(Value::Null),
            "active_pool_ok": self.active_pool_ok,
            "s_checks": self.s_checks.iter().map(Check::to_json).collect::<Vec<_>>(),
            "route_a": self.route_a.to_json(),
            "route_b": self.route_b.to_json(),
            "route_c": self.route_c.to_json(),
        })
    }
}

fn validate_scriptplayer<M: LiveMemory>(
    mem: &mut M,
    air_base: u64,
    air_size: u64,
    s: Option<u64>,
) -> (bool, bool, Vec<Check>) {
    let mut checks = Vec::new();
    let Some(s) = s else {
        return (false, false, checks);
    };
    let canonical = s <= X64_USER_MAX;
    let aligned = s % 8 == 0;
    let readable = canonical && mem.is_readable_span(s, 8);
    checks.push(Check::new("scriptplayer_canonical", canonical, hex64(s)));
    checks.push(Check::new("scriptplayer_aligned", aligned, hex64(s)));
    checks.push(Check::new(
        "scriptplayer_readable",
        readable,
        format!("0x{s:X}..+8"),
    ));
    // Vtable plausibility only; ScriptPlayer caches are not traversed.
    let vt = if readable { mem.read_u64(s).ok() } else { None };
    let vtable_ok = vt
        .map(|v| {
            let in_mod = is_in_module(v, air_base, air_size);
            let exec = mem.is_executable_address(v);
            checks.push(Check::new(
                "scriptplayer_vtable_plausible",
                v != 0 && in_mod && exec,
                format!("vtable {} in_module={in_mod} executable={exec}", hex64(v)),
            ));
            v != 0 && in_mod && exec
        })
        .unwrap_or(false);
    (canonical && aligned && readable, vtable_ok, checks)
}

/// Capture one sample of the anchor graph. No game-state reads occur.
pub fn capture_sample<M: LiveMemory>(
    mem: &mut M,
    air_base: u64,
    air_size: u64,
    index: u32,
) -> Sample {
    let mut read_failures = Vec::new();

    // Read every candidate slot.
    let mut slots = Vec::new();
    for &(sym, rva, role) in SLOT_DEFS {
        let r = validate_slot(mem, air_base, air_size, sym, role, rva);
        if r.status == SlotStatus::Unknown {
            read_failures.push(format!("{sym}: slot 0x{rva:X} could not be read"));
        }
        slots.push(r);
    }

    let get = |sym: &'static str| -> Option<u64> {
        slots
            .iter()
            .find(|s| s.qualified_symbol == sym)
            .and_then(|s| s.observed_pointer)
    };

    let p = get("PLAYERAVMCORE_SLOT_RVA");
    let t = get("PLAYERTOPLEVEL_SLOT_RVA");
    let h = get("HOST_SLOT_RVA");
    let c = get("CODECONTEXT_SLOT_RVA");
    let s = get("SCRIPTPLAYER_SLOT_RVA");

    let p_vtable = match p {
        Some(pa) => validate_vtable(mem, air_base, air_size, pa, PLAYERAVMCORE_VTABLE_RVA),
        None => VtableResult {
            vtable: None,
            plausible: false,
            historical_vtable_match: false,
            vtable_rva_observed: None,
            checks: vec![Check::new(
                "read_vtable_pointer",
                false,
                "P unavailable".to_string(),
            )],
        },
    };
    let t_vtable = match t {
        Some(ta) => validate_vtable(mem, air_base, air_size, ta, PLAYERTOPLEVEL_VTABLE_RVA),
        None => VtableResult {
            vtable: None,
            plausible: false,
            historical_vtable_match: false,
            vtable_rva_observed: None,
            checks: vec![Check::new(
                "read_vtable_pointer",
                false,
                "T unavailable".to_string(),
            )],
        },
    };

    // Independent routes.
    let route_a = route_backref(
        mem,
        "playeravmcore_via_playertoplevel",
        t,
        AVMCORE_BACKREF_OFFSET,
        p,
    );
    let route_b = route_backref(mem, "host_via_playeravmcore", p, HOST_BACKREF_OFFSET, h);
    let route_c = route_backref(
        mem,
        "codecontext_via_playertoplevel",
        t,
        CODE_CONTEXT_OFFSET,
        c,
    );

    // Supporting PlayerAvmCore fields: canonicality, readability, stability
    // only. Never walked.
    let (abc_env, abc_env_ok) = match p {
        Some(pa) => match pa
            .checked_add(ABC_ENV_OFFSET)
            .and_then(|a| mem.read_u64(a).ok())
        {
            Some(v) => (
                Some(v),
                v != 0 && v <= X64_USER_MAX && mem.is_readable_span(v, 8),
            ),
            None => (None, false),
        },
        None => (None, false),
    };
    let (active_pool, active_pool_ok) = match p {
        Some(pa) => match pa
            .checked_add(ACTIVE_POOL_OFFSET)
            .and_then(|a| mem.read_u64(a).ok())
        {
            Some(v) => (
                Some(v),
                v != 0 && v <= X64_USER_MAX && mem.is_readable_span(v, 8),
            ),
            None => (None, false),
        },
        None => (None, false),
    };

    let (s_ok, s_vtable_plausible, s_checks) = validate_scriptplayer(mem, air_base, air_size, s);

    let captured = p.is_some() && t.is_some() && h.is_some() && c.is_some();

    Sample {
        index,
        captured,
        read_failures,
        p,
        t,
        h,
        c,
        s,
        p_vtable,
        t_vtable,
        s_ok,
        s_vtable_plausible,
        s_checks,
        route_a,
        route_b,
        route_c,
        abc_env,
        active_pool,
        abc_env_ok,
        active_pool_ok,
        slot_results: slots,
    }
}

// ── Stability aggregation ────────────────────────────────────────────────────

/// Cross-sample stability summary.
#[derive(Debug, Clone)]
pub struct Stability {
    pub samples_attempted: usize,
    pub samples_captured: usize,
    pub route_a_stable: bool,
    pub route_b_stable: bool,
    pub route_c_stable: bool,
    pub p_vtable_stable: bool,
    pub t_vtable_stable: bool,
    pub supporting_stable: bool,
    pub s_stable: bool,
}

/// A route is stable only if it passes on *every* successfully captured
/// sample. Samples with read failures do not count toward stability.
pub fn aggregate_stability(samples: &[Sample]) -> Stability {
    let captured: Vec<&Sample> = samples.iter().filter(|s| s.captured).collect();
    let captured_count = captured.len();
    let all_pass = |f: &dyn Fn(&Sample) -> RouteStatus| -> bool {
        captured_count > 0 && captured.iter().all(|s| f(s) == RouteStatus::Pass)
    };
    let all_equal_opt = |f: &dyn Fn(&Sample) -> Option<u64>| -> bool {
        captured_count > 0 && {
            let first = f(captured[0]);
            captured.iter().all(|s| f(s) == first)
        }
    };
    Stability {
        samples_attempted: samples.len(),
        samples_captured: captured_count,
        route_a_stable: all_pass(&|s| s.route_a.status),
        route_b_stable: all_pass(&|s| s.route_b.status),
        route_c_stable: all_pass(&|s| s.route_c.status),
        p_vtable_stable: all_equal_opt(&|s| s.p_vtable.vtable),
        t_vtable_stable: all_equal_opt(&|s| s.t_vtable.vtable),
        supporting_stable: captured_count > 0
            && captured.iter().all(|s| {
                s.abc_env == captured[0].abc_env && s.active_pool == captured[0].active_pool
            }),
        s_stable: all_equal_opt(&|s| s.s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x200_0000; // covers all slot RVAs (<= 0x1219048)

    /// Build a coherent fake AIR world:
    /// * `air_base + PLAYERAVMCORE_SLOT_RVA` -> P
    /// * `air_base + PLAYERTOPLEVEL_SLOT_RVA` -> T
    /// * `air_base + HOST_SLOT_RVA` -> H
    /// * `air_base + CODECONTEXT_SLOT_RVA` -> C
    /// * `air_base + SCRIPTPLAYER_SLOT_RVA` -> S
    /// * `*(T + 0x20) == P` (route A), `*(P + 0xAC0) == H` (route B),
    ///   `*(T + 0x120) == C` (route C)
    /// * P/T vtable pointers live in an executable AIR region.
    fn build_world(budget: u64) -> FakeLiveMemory {
        let mut mem = FakeLiveMemory::new(budget);
        // Non-overlapping AIR sections (data + code, like a real image).
        mem.add_rw(AIR_BASE, 0x300_000); // object area + backrefs
        mem.add_rx(AIR_BASE + 0xE4_0000, 0x20_0000); // code: vtables + entry targets
        mem.add_rw(AIR_BASE + 0x120_0000, 0x400_000); // slot-table area (18-22 MiB)

        let p = AIR_BASE + 0x1_0000;
        let t = AIR_BASE + 0x2_0000;
        let h = AIR_BASE + 0x3_0000;
        let c = AIR_BASE + 0x4_0000;
        let s = AIR_BASE + 0x5_0000;

        mem.write_u64(AIR_BASE + PLAYERAVMCORE_SLOT_RVA, p);
        mem.write_u64(AIR_BASE + PLAYERTOPLEVEL_SLOT_RVA, t);
        mem.write_u64(AIR_BASE + HOST_SLOT_RVA, h);
        mem.write_u64(AIR_BASE + CODECONTEXT_SLOT_RVA, c);
        mem.write_u64(AIR_BASE + SCRIPTPLAYER_SLOT_RVA, s);

        // Vtables in the executable region.
        let p_vt = AIR_BASE + PLAYERAVMCORE_VTABLE_RVA;
        let t_vt = AIR_BASE + PLAYERTOPLEVEL_VTABLE_RVA;
        mem.write_u64(p, p_vt);
        mem.write_u64(t, t_vt);
        // First vtable entries point into executable AIR code.
        for i in 0..VTABLE_ENTRIES_PROBED {
            mem.write_u64(
                p_vt + (i * 8) as u64,
                AIR_BASE + 0xE4_0100 + (i as u64) * 0x10,
            );
            mem.write_u64(
                t_vt + (i * 8) as u64,
                AIR_BASE + 0xE4_0200 + (i as u64) * 0x10,
            );
        }

        // Routes.
        mem.write_u64(t + AVMCORE_BACKREF_OFFSET, p);
        mem.write_u64(p + HOST_BACKREF_OFFSET, h);
        mem.write_u64(t + CODE_CONTEXT_OFFSET, c);
        // Supporting fields.
        mem.write_u64(p + ABC_ENV_OFFSET, AIR_BASE + 0x6_0000);
        mem.write_u64(p + ACTIVE_POOL_OFFSET, AIR_BASE + 0x7_0000);
        // ScriptPlayer vtable plausibility.
        mem.write_u64(s, t_vt);

        mem
    }

    #[test]
    fn coherent_world_passes_all_routes() {
        let mut mem = build_world(1 << 20);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert!(sample.captured);
        assert_eq!(sample.route_a.status, RouteStatus::Pass);
        assert_eq!(sample.route_b.status, RouteStatus::Pass);
        assert_eq!(sample.route_c.status, RouteStatus::Pass);
        assert!(sample.p_vtable.plausible);
        assert!(sample.p_vtable.historical_vtable_match);
        assert!(sample.t_vtable.historical_vtable_match);
        assert!(sample.abc_env_ok && sample.active_pool_ok);
        assert!(sample.s_ok && sample.s_vtable_plausible);
    }

    #[test]
    fn route_a_mismatch_fails() {
        let mut mem = build_world(1 << 20);
        // Break *(T + 0x20).
        mem.write_u64(
            AIR_BASE + 0x2_0000 + AVMCORE_BACKREF_OFFSET,
            AIR_BASE + 0x9999,
        );
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert_eq!(sample.route_a.status, RouteStatus::Fail);
        // Independent routes B and C still pass.
        assert_eq!(sample.route_b.status, RouteStatus::Pass);
        assert_eq!(sample.route_c.status, RouteStatus::Pass);
    }

    #[test]
    fn route_b_mismatch_fails() {
        let mut mem = build_world(1 << 20);
        mem.write_u64(AIR_BASE + 0x1_0000 + HOST_BACKREF_OFFSET, AIR_BASE + 0x9999);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert_eq!(sample.route_b.status, RouteStatus::Fail);
        assert_eq!(sample.route_a.status, RouteStatus::Pass);
        assert_eq!(sample.route_c.status, RouteStatus::Pass);
    }

    #[test]
    fn route_c_mismatch_fails() {
        let mut mem = build_world(1 << 20);
        mem.write_u64(AIR_BASE + 0x2_0000 + CODE_CONTEXT_OFFSET, AIR_BASE + 0x9999);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert_eq!(sample.route_c.status, RouteStatus::Fail);
        assert_eq!(sample.route_a.status, RouteStatus::Pass);
        assert_eq!(sample.route_b.status, RouteStatus::Pass);
    }

    #[test]
    fn historical_vtable_match_detected() {
        let mut mem = build_world(1 << 20);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert!(sample.p_vtable.historical_vtable_match);
        assert_eq!(
            sample.p_vtable.vtable_rva_observed,
            Some(PLAYERAVMCORE_VTABLE_RVA)
        );
    }

    #[test]
    fn valid_changed_vtable_still_plausible_but_not_historical() {
        let mut mem = build_world(1 << 20);
        // Move P's vtable to a different executable address inside the image.
        let new_vt = AIR_BASE + 0xE5_0000;
        mem.write_u64(AIR_BASE + 0x1_0000, new_vt);
        for i in 0..VTABLE_ENTRIES_PROBED {
            mem.write_u64(
                new_vt + (i * 8) as u64,
                AIR_BASE + 0xE4_0300 + (i as u64) * 0x10,
            );
        }
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        assert!(sample.p_vtable.plausible);
        assert!(!sample.p_vtable.historical_vtable_match);
        // Routes are pointer-equality relations, so they still pass.
        assert_eq!(sample.route_a.status, RouteStatus::Pass);
    }

    #[test]
    fn garbage_pointer_slot_fails_checks() {
        let mut mem = build_world(1 << 20);
        // Unaligned, non-canonical kernel pointer.
        mem.write_u64(AIR_BASE + HOST_SLOT_RVA, 0xFFFF_FFFF_FFFF_FFFF);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        let host = sample
            .slot_results
            .iter()
            .find(|s| s.qualified_symbol == "HOST_SLOT_RVA")
            .unwrap();
        assert_eq!(host.status, SlotStatus::Fail);
        assert!(host
            .checks
            .iter()
            .any(|c| c.name == "pointer_canonical_x64_user" && !c.pass));
        // The route evaluates against the readable-but-garbage H and fails.
        assert_eq!(sample.route_b.status, RouteStatus::Fail);
    }

    #[test]
    fn null_slot_pointer_is_null_status() {
        let mut mem = build_world(1 << 20);
        mem.write_u64(AIR_BASE + CODECONTEXT_SLOT_RVA, 0);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        let cc = sample
            .slot_results
            .iter()
            .find(|s| s.qualified_symbol == "CODECONTEXT_SLOT_RVA")
            .unwrap();
        assert_eq!(cc.status, SlotStatus::Null);
        assert_eq!(sample.route_c.status, RouteStatus::Unknown);
        assert!(sample
            .route_c
            .checks
            .iter()
            .any(|c| c.name == "expected_object_non_null"));
    }

    #[test]
    fn unreadable_slot_is_unknown() {
        let mut mem2 = FakeLiveMemory::new(1 << 20);
        mem2.add_rw(AIR_BASE, 0x1000); // slot table far outside the region
        let sample = capture_sample(&mut mem2, AIR_BASE, AIR_SIZE, 0);
        assert!(!sample.captured);
        assert!(!sample.read_failures.is_empty());
        assert_eq!(sample.route_a.status, RouteStatus::Unknown);
    }

    #[test]
    fn pin_required_anchor_is_never_probed() {
        assert!(is_pin_required(0));
        assert!(!is_pin_required(PLAYERAVMCORE_SLOT_RVA));
        let mut mem = FakeLiveMemory::new(1 << 20);
        mem.add_rw(AIR_BASE, 0x1000);
        let r = validate_slot(&mut mem, AIR_BASE, 0x1000, "TEST", SlotRole::Primary, 0);
        assert_eq!(r.status, SlotStatus::Unknown);
        assert!(r.notes.iter().any(|n| n.contains("PIN_REQUIRED")));
        assert!(r.checks.is_empty());
    }

    #[test]
    fn legacy_avmcore_slot_recorded_but_never_a_route() {
        let mut mem = build_world(1 << 20);
        mem.write_u64(AIR_BASE + AVMCORE_SLOT_RVA, AIR_BASE + 0xAA00);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        let avm = sample
            .slot_results
            .iter()
            .find(|s| s.qualified_symbol == "AVMCORE_SLOT_RVA")
            .unwrap();
        assert_eq!(avm.role, SlotRole::LegacyDiagnosticOnly);
        assert_eq!(avm.status, SlotStatus::Pass);
        // The legacy slot never appears in any route's input.
        assert_ne!(sample.route_a.expected, avm.observed_pointer);
    }

    #[test]
    fn stability_requires_all_captured_samples() {
        let mut mem = build_world(1 << 20);
        let mut samples = Vec::new();
        for i in 0..3 {
            samples.push(capture_sample(&mut mem, AIR_BASE, AIR_SIZE, i));
        }
        let st = aggregate_stability(&samples);
        assert_eq!(st.samples_attempted, 3);
        assert_eq!(st.samples_captured, 3);
        assert!(st.route_a_stable && st.route_b_stable && st.route_c_stable);
        assert!(st.supporting_stable && st.s_stable);
    }

    #[test]
    fn unstable_pointer_across_samples_breaks_stability() {
        let mut mem = build_world(1 << 20);
        let mut samples = Vec::new();
        samples.push(capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0));
        // Mutate H between samples.
        mem.write_u64(AIR_BASE + HOST_SLOT_RVA, AIR_BASE + 0x3_1000);
        samples.push(capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 1));
        let st = aggregate_stability(&samples);
        assert!(!st.route_b_stable); // H changed -> route B not stable
        assert!(st.route_a_stable);
        // Supporting pointers unchanged -> still stable.
        assert!(st.supporting_stable);
    }

    #[test]
    fn one_route_only_failure_insufficient() {
        let mut mem = build_world(1 << 20);
        mem.write_u64(AIR_BASE + 0x1_0000 + HOST_BACKREF_OFFSET, AIR_BASE + 0x9999);
        let mut samples = Vec::new();
        for i in 0..3 {
            samples.push(capture_sample(&mut mem, AIR_BASE, AIR_SIZE, i));
        }
        let st = aggregate_stability(&samples);
        assert!(st.route_a_stable && st.route_c_stable);
        assert!(!st.route_b_stable);
        let stable = [st.route_a_stable, st.route_b_stable, st.route_c_stable];
        assert_eq!(stable.iter().filter(|&&b| b).count(), 2);
    }

    #[test]
    fn hex_serialization_of_sample() {
        let mut mem = build_world(1 << 20);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        let v = sample.to_json();
        assert_eq!(v["route_a"]["status"], json!("pass"));
        // Addresses must be hex strings, not numbers.
        assert!(v["p"].is_string());
        assert!(v["p"].as_str().unwrap().starts_with("0x"));
        let avmcore_p = json!(AIR_BASE + 0x1_0000);
        assert_ne!(v["p"], avmcore_p); // string vs number
    }

    #[test]
    fn sample_json_has_no_raw_numeric_pointers() {
        let mut mem = build_world(1 << 20);
        let sample = capture_sample(&mut mem, AIR_BASE, AIR_SIZE, 0);
        let v = sample.to_json();
        // The fixed 16-digit hex format itself is unit-tested in output.rs;
        // here we enforce the stronger contract: no pointer-bearing key may
        // hold a JSON number (prose detail strings are exempt).
        let ptr_keys = [
            "p",
            "t",
            "h",
            "c",
            "s",
            "observed_pointer",
            "slot_address",
            "vtable",
            "observed",
            "expected",
            "abc_env",
            "active_pool",
        ];
        fn check_keys(v: &Value, keys: &[&str]) {
            match v {
                Value::Object(o) => {
                    for (k, val) in o {
                        if keys.contains(&k.as_str()) {
                            assert!(
                                val.is_string() || val.is_null(),
                                "key {k} must be a hex string or null, got {val}"
                            );
                        }
                        check_keys(val, keys);
                    }
                }
                Value::Array(a) => a.iter().for_each(|x| check_keys(x, keys)),
                _ => {}
            }
        }
        check_keys(&v, &ptr_keys);
    }
}
