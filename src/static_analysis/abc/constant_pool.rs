//! Constant pool parsing with correct index-zero semantics.
//!
//! ABC constant-pool counts include reserved index 0. Therefore a nonzero
//! count `N` carries exactly `N-1` stored entries; count 0 carries none.
//! Index 0 remains implicit (`0`, `NaN`, empty string/namespace/set, `Any`).

use super::error::AbcError;
use super::model::{ConstantPool, Multiname, NamespaceInfo};
use super::reader::Reader;

/// Resource limits for constant pools.
pub const MAX_POOL_ENTRIES: usize = 1 << 22;

fn check_pool_count(count: u32, what: &'static str) -> Result<(), AbcError> {
    if count as usize > MAX_POOL_ENTRIES {
        return Err(AbcError::ResourceLimit {
            what,
            limit: MAX_POOL_ENTRIES,
        });
    }
    Ok(())
}

/// Parse the constant pools, ending positioned after the multiname pool.
pub fn parse_constant_pools(r: &mut Reader<'_>) -> Result<ConstantPool, AbcError> {
    // cpool_int
    let int_count = r.read_u30()?;
    check_pool_count(int_count, "int pool")?;
    let mut ints = vec![0i32];
    for _ in 1..int_count {
        ints.push(r.read_s32_encoded()?);
    }

    // cpool_uint
    let uint_count = r.read_u30()?;
    check_pool_count(uint_count, "uint pool")?;
    let mut uints = vec![0u32];
    for _ in 1..uint_count {
        uints.push(r.read_u32_encoded()?);
    }

    // cpool_double
    let double_count = r.read_u30()?;
    check_pool_count(double_count, "double pool")?;
    let mut doubles = vec![f64::NAN];
    for _ in 1..double_count {
        doubles.push(r.read_f64_le()?);
    }

    // cpool_string
    let string_count = r.read_u30()?;
    check_pool_count(string_count, "string pool")?;
    let mut strings = vec![String::new()];
    for _ in 1..string_count {
        let bytes = r.read_length_prefixed_bytes()?;
        match std::str::from_utf8(bytes) {
            Ok(s) => strings.push(s.to_string()),
            Err(_) => {
                return Err(AbcError::InvalidUtf8 {
                    index: strings.len() as u32,
                })
            }
        }
    }

    // cpool_namespace
    let ns_count = r.read_u30()?;
    check_pool_count(ns_count, "namespace pool")?;
    let mut namespaces = vec![NamespaceInfo {
        kind: 0,
        name_index: 0,
    }];
    for _ in 1..ns_count {
        let kind = r.read_u8()?;
        let name_index = r.read_u30()?;
        if name_index as usize >= strings.len() {
            return Err(AbcError::InvalidPoolIndex {
                offset: r.position(),
                pool: "string (namespace name)",
                index: name_index,
                len: strings.len(),
            });
        }
        namespaces.push(NamespaceInfo { kind, name_index });
    }

    // cpool_namespace_set
    let ns_set_count = r.read_u30()?;
    check_pool_count(ns_set_count, "namespace_set pool")?;
    let mut namespace_sets = vec![Vec::new()];
    for _ in 1..ns_set_count {
        let member_count = r.read_u30()?;
        check_pool_count(member_count, "namespace_set members")?;
        let mut set = Vec::with_capacity(member_count as usize);
        for _ in 0..member_count {
            let idx = r.read_u30()?;
            if idx as usize >= namespaces.len() {
                return Err(AbcError::InvalidPoolIndex {
                    offset: r.position(),
                    pool: "namespace",
                    index: idx,
                    len: namespaces.len(),
                });
            }
            set.push(idx);
        }
        namespace_sets.push(set);
    }

    // cpool_multiname
    let mn_count = r.read_u30()?;
    check_pool_count(mn_count, "multiname pool")?;
    let mut multinames = vec![Multiname::Any];
    for _ in 1..mn_count {
        multinames.push(super::multiname::parse_multiname(
            r,
            multinames.len() as u32,
        )?);
    }

    Ok(ConstantPool {
        ints,
        uints,
        doubles,
        strings,
        namespaces,
        namespace_sets,
        multinames,
    })
}
