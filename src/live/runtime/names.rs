//! Runtime multiname/namespace → qname resolution.
//!
//! Uses only scoped anchors:
//!   multiname::NAME_STRING_OFFSET 0x8  (Stringp; may be null for any-name)
//!   namespace_set::COUNT_OFFSET 0x30, FIRST_NAMESPACE_OFFSET 0x38,
//!   NAMESPACE_PTR_STRIDE 8
//!   namespace_v2::URI_STRING_OFFSET 0x8
//! The runtime multiname representation is separate from the static ABC pool
//! index space; no ABC pool index is ever reused as a runtime address.

use crate::live::error::LiveError;
use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::address::RuntimeStringAddress;
use crate::live::runtime::probe::Check;
use crate::live::runtime::strings::read_runtime_string;

pub const MULTINAME_NAME_STRING_OFFSET: u64 = 0x8;
pub const NS_SET_COUNT_OFFSET: u64 = 0x30;
pub const NS_SET_FIRST_OFFSET: u64 = 0x38;
pub const NS_SET_STRIDE: u64 = 0x8;
pub const NS_URI_STRING_OFFSET: u64 = 0x8;

/// Maximum namespaces resolved per set.
pub const MAX_NAMESPACES_PER_SET: u64 = 32;

/// Resolve a multiname pointer to its local name string (nullable).
pub fn multiname_local_name(
    mem: &mut dyn LiveMemory,
    multiname: u64,
) -> Result<(String, Vec<Check>), LiveError> {
    let mut checks = Vec::new();
    let canonical = multiname != 0 && multiname <= 0x7FFF_FFFF_FFFF && multiname.is_multiple_of(8);
    checks.push(Check::new(
        "multiname_canonical",
        canonical,
        hex64(multiname),
    ));
    if !canonical || !mem.is_readable_span(multiname, 0x10) {
        return Err(LiveError::Other(format!(
            "multiname 0x{multiname:x} not readable"
        )));
    }
    let namep = mem.read_u64(multiname + MULTINAME_NAME_STRING_OFFSET)?;
    checks.push(Check::new("name_string_non_null", namep != 0, hex64(namep)));
    if namep == 0 {
        return Ok((String::new(), checks)); // any-name multiname
    }
    let r = read_runtime_string(mem, RuntimeStringAddress::new(namep))?;
    checks.push(Check::new(
        "name_string_readable",
        true,
        format!(
            "{} (utf16={}, dependent={})",
            r.string, r.utf16, r.dependent
        ),
    ));
    Ok((r.string, checks))
}

/// Resolve the URI string of a namespace object (may be null/empty).
pub fn namespace_uri(mem: &mut dyn LiveMemory, ns: u64) -> Result<String, LiveError> {
    if ns == 0 {
        return Ok(String::new());
    }
    if !mem.is_readable_span(ns, 0x10) {
        return Err(LiveError::Other(format!("namespace 0x{ns:x} unreadable")));
    }
    let uri_p = mem.read_u64(ns + NS_URI_STRING_OFFSET)?;
    if uri_p == 0 {
        return Ok(String::new());
    }
    Ok(read_runtime_string(mem, RuntimeStringAddress::new(uri_p))?.string)
}

/// Iterate the namespaces of a NamespaceSet (bounded).
pub fn namespace_set_uris(mem: &mut dyn LiveMemory, set: u64) -> Result<Vec<String>, LiveError> {
    let mut out = Vec::new();
    if set == 0 || !mem.is_readable_span(set, (NS_SET_FIRST_OFFSET + 8) as usize) {
        return Ok(out);
    }
    let count =
        (mem.read_u64(set + NS_SET_COUNT_OFFSET)? & 0xFFFF_FFFF).min(MAX_NAMESPACES_PER_SET);
    for i in 0..count {
        let ns = mem.read_u64(set + NS_SET_FIRST_OFFSET + i * NS_SET_STRIDE)?;
        if ns == 0 {
            continue;
        }
        if let Ok(uri) = namespace_uri(mem, ns) {
            out.push(uri);
        }
    }
    Ok(out)
}

/// A fully qualified runtime name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeQName {
    pub local_name: String,
    pub namespace_uris: Vec<String>,
    pub qualified: String,
}

impl RuntimeQName {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "local_name": self.local_name,
            "namespace": self.namespace_uris.join("::"),
            "qualified": self.qualified,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;
    use crate::live::runtime::strings::{STR_BUFFER_OFFSET, STR_FLAGS_OFFSET, STR_LENGTH_OFFSET};

    fn put_str(m: &mut FakeLiveMemory, base: u64, s: &str) -> u64 {
        let data = base + 0x200;
        m.write_u64(base + STR_LENGTH_OFFSET, s.len() as u64);
        m.write_u64(base + STR_FLAGS_OFFSET, 0);
        m.write_u64(base + STR_BUFFER_OFFSET, data);
        m.write(data, s.as_bytes());
        base
    }

    #[test]
    fn multiname_resolves_local_name() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x1000, 0x4000);
        let strp = put_str(&mut m, 0x1000, "Entity");
        m.write_u64(0x1100 + MULTINAME_NAME_STRING_OFFSET, strp);
        let (name, checks) = multiname_local_name(&mut m, 0x1100).unwrap();
        assert_eq!(name, "Entity");
        assert!(checks.iter().all(|c| c.passed));
    }

    #[test]
    fn any_name_multiname_returns_empty() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x2000, 0x1000);
        m.write_u64(0x2000 + MULTINAME_NAME_STRING_OFFSET, 0);
        let (name, _) = multiname_local_name(&mut m, 0x2000).unwrap();
        assert!(name.is_empty());
    }

    #[test]
    fn namespace_set_iteration_bounded() {
        let mut m = FakeLiveMemory::new(1 << 20);
        m.add_rw(0x3000, 0x4000);
        m.write_u64(0x3000 + NS_SET_COUNT_OFFSET, 10_000); // hostile count
        m.write_u64(0x3000 + NS_SET_FIRST_OFFSET, 0x3100);
        m.write_u64(0x3000 + NS_SET_FIRST_OFFSET + 8, 0x3200);
        let uris = namespace_set_uris(&mut m, 0x3000).unwrap();
        assert!(uris.len() <= MAX_NAMESPACES_PER_SET as usize);
    }
}
