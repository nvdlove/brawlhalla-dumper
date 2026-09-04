//! Exact-build ObjectVectorObject / AtomList decoding for Phase 3D.
//!
//! Current AIR x64 layout is pinned from both Tamarin source and current-build
//! machine code. This build has DEBUGGER vector fields enabled, so the embedded
//! AtomList begins at +0x38 rather than immediately after VectorBaseObject.

use crate::live::memory::LiveMemory;
use crate::live::output::hex64;
use crate::live::runtime::instances::{
    decode_object_atom, CheckJson, CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA,
    SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
};
use crate::live::runtime::probe::{Check, ModuleBounds};
use serde::Serialize;

pub const CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA: u64 = 0xD65CF0;
pub const CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA: u64 = 0xD442C8;
pub const CURRENT_VECTOR_SMASH_SECRET_RVA: u64 = 0x120B710;
pub const VECTOR_DEBUG_CREATED_OFFSET: u64 = 0x30;
pub const VECTOR_ATOM_LIST_DATA_OFFSET: u64 = 0x38;
pub const VECTOR_ATOM_LIST_LEN_OFFSET: u64 = 0x40;
pub const TRACED_LIST_COOKIE_OFFSET: u64 = 0x08;
pub const TRACED_LIST_ENTRIES_OFFSET: u64 = 0x10;
pub const ENTITY_GAME_OFFSET: u64 = 0x518;
pub const MAX_ENTITY_VECTOR_ENTRIES: u32 = 64;

fn read_u32(mem: &mut dyn LiveMemory, addr: u64) -> Option<u32> {
    let mut b = [0u8; 4];
    mem.read_exact(addr, &mut b).ok()?;
    Some(u32::from_le_bytes(b))
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityVectorEntry {
    pub index: u32,
    pub atom: String,
    pub object_address: Option<String>,
    pub status: String,
    pub checks: Vec<CheckJson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityVectorSnapshot {
    pub vector_address: String,
    pub status: String,
    pub length: Option<u32>,
    pub data_address: Option<String>,
    pub entries: Vec<EntityVectorEntry>,
    pub checks: Vec<CheckJson>,
}

pub fn validate_entity_object(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    object: u64,
    expected_entity_vtable: u64,
    entity_instance_size: u32,
    expected_game: u64,
) -> (Vec<Check>, bool) {
    let mut checks = Vec::new();
    let canonical = object != 0 && object <= 0x7FFF_FFFF_FFFF && object.is_multiple_of(8);
    checks.push(Check::new(
        "entity_object_canonical_aligned",
        canonical,
        hex64(object),
    ));

    let span_ok = canonical && mem.is_readable_span(object, entity_instance_size as usize);
    checks.push(Check::new(
        "entity_instance_span_readable",
        span_ok,
        format!("{}..+0x{:X}", hex64(object), entity_instance_size),
    ));

    let expected_native = air.base.checked_add(CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
    let observed_native = if span_ok {
        mem.read_u64(object).ok()
    } else {
        None
    };
    let native_match = expected_native
        .zip(observed_native)
        .map(|(e, o)| air.contains(e, 8) && e == o)
        .unwrap_or(false);
    checks.push(Check::new(
        "entity_native_scriptobject_vptr_exact",
        native_match,
        format!(
            "observed={} expected={}",
            observed_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let observed_avm = if span_ok {
        mem.read_u64(object + SCRIPT_OBJECT_AVM_VTABLE_OFFSET).ok()
    } else {
        None
    };
    let avm_match = observed_avm == Some(expected_entity_vtable);
    checks.push(Check::new(
        "entity_avm_vtable_exact",
        avm_match,
        format!(
            "observed={} expected={}",
            observed_avm
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(expected_entity_vtable)
        ),
    ));

    let observed_game = if span_ok {
        mem.read_u64(object + ENTITY_GAME_OFFSET).ok()
    } else {
        None
    };
    let game_match = observed_game == Some(expected_game);
    checks.push(Check::new(
        "entity_game_backref_exact",
        game_match,
        format!(
            "observed={} expected={}",
            observed_game
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            hex64(expected_game)
        ),
    ));

    (
        checks,
        canonical && span_ok && native_match && avm_match && game_match,
    )
}

pub fn inspect_entity_vector(
    mem: &mut dyn LiveMemory,
    air: &ModuleBounds,
    vector_address: u64,
    expected_entity_vtable: u64,
    entity_instance_size: u32,
    expected_game: u64,
) -> EntityVectorSnapshot {
    let mut checks = Vec::new();
    let mut entries = Vec::new();

    let vector_span_ok = vector_address != 0 && mem.is_readable_span(vector_address, 0x48);
    checks.push(Check::new(
        "object_vector_header_readable",
        vector_span_ok,
        format!("{}..+0x48", hex64(vector_address)),
    ));
    if !vector_span_ok {
        return EntityVectorSnapshot {
            vector_address: hex64(vector_address),
            status: "invalid".into(),
            length: None,
            data_address: None,
            entries,
            checks: checks.into_iter().map(Into::into).collect(),
        };
    }

    let expected_vector_native = air.base.checked_add(CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA);
    let observed_vector_native = mem.read_u64(vector_address).ok();
    let vector_native_match = expected_vector_native
        .zip(observed_vector_native)
        .map(|(e, o)| air.contains(e, 8) && e == o)
        .unwrap_or(false);
    checks.push(Check::new(
        "object_vector_native_vptr_exact_current_build",
        vector_native_match,
        format!(
            "observed={} expected={}",
            observed_vector_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_vector_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let mut created = [0u8; 1];
    let created_ok = mem
        .read_exact(vector_address + VECTOR_DEBUG_CREATED_OFFSET, &mut created)
        .map(|_| created[0] == 1)
        .unwrap_or(false);
    checks.push(Check::new(
        "object_vector_debug_created",
        created_ok,
        format!("value={}", created[0]),
    ));

    let data = mem
        .read_u64(vector_address + VECTOR_ATOM_LIST_DATA_OFFSET)
        .ok();
    let len = read_u32(mem, vector_address + VECTOR_ATOM_LIST_LEN_OFFSET);
    let len_sane = len.map(|n| n <= MAX_ENTITY_VECTOR_ENTRIES).unwrap_or(false);
    checks.push(Check::new(
        "object_vector_length_sane",
        len_sane,
        len.map(|n| n.to_string())
            .unwrap_or_else(|| "unreadable".into()),
    ));

    let Some(data_address) = data.filter(|p| *p != 0) else {
        checks.push(Check::new(
            "object_vector_data_nonzero",
            false,
            data.map(hex64).unwrap_or_else(|| "unreadable".into()),
        ));
        return EntityVectorSnapshot {
            vector_address: hex64(vector_address),
            status: "invalid".into(),
            length: len,
            data_address: data.map(hex64),
            entries,
            checks: checks.into_iter().map(Into::into).collect(),
        };
    };
    checks.push(Check::new(
        "object_vector_data_nonzero",
        true,
        hex64(data_address),
    ));

    let Some(length) = len.filter(|_| len_sane) else {
        return EntityVectorSnapshot {
            vector_address: hex64(vector_address),
            status: "invalid".into(),
            length: len,
            data_address: Some(hex64(data_address)),
            entries,
            checks: checks.into_iter().map(Into::into).collect(),
        };
    };

    let entries_bytes = (length as usize).saturating_mul(8);
    let backing_span = TRACED_LIST_ENTRIES_OFFSET as usize + entries_bytes;
    let backing_readable = mem.is_readable_span(data_address, backing_span.max(0x10));
    checks.push(Check::new(
        "object_vector_backing_span_readable",
        backing_readable,
        format!("{}..+0x{:X}", hex64(data_address), backing_span.max(0x10)),
    ));

    let expected_backing_native = air
        .base
        .checked_add(CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA);
    let observed_backing_native = if backing_readable {
        mem.read_u64(data_address).ok()
    } else {
        None
    };
    let backing_native_match = expected_backing_native
        .zip(observed_backing_native)
        .map(|(e, o)| air.contains(e, 8) && e == o)
        .unwrap_or(false);
    checks.push(Check::new(
        "object_vector_backing_native_vptr_exact_current_build",
        backing_native_match,
        format!(
            "observed={} expected={}",
            observed_backing_native
                .map(hex64)
                .unwrap_or_else(|| "unreadable".into()),
            expected_backing_native
                .map(hex64)
                .unwrap_or_else(|| "overflow".into())
        ),
    ));

    let secret = air
        .base
        .checked_add(CURRENT_VECTOR_SMASH_SECRET_RVA)
        .and_then(|a| read_u32(mem, a));
    let cookie = if backing_readable {
        read_u32(mem, data_address + TRACED_LIST_COOKIE_OFFSET)
    } else {
        None
    };
    let cookie_match = secret
        .zip(cookie)
        .map(|(s, c)| c == (s ^ length))
        .unwrap_or(false);
    checks.push(Check::new(
        "object_vector_smash_cookie_matches_length",
        cookie_match,
        format!(
            "cookie={} secret={} len={}",
            cookie
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "unreadable".into()),
            secret
                .map(|v| format!("0x{v:08X}"))
                .unwrap_or_else(|| "unreadable".into()),
            length
        ),
    ));

    let header_valid = vector_native_match
        && created_ok
        && len_sane
        && backing_readable
        && backing_native_match
        && cookie_match;
    if !header_valid {
        return EntityVectorSnapshot {
            vector_address: hex64(vector_address),
            status: "invalid".into(),
            length: Some(length),
            data_address: Some(hex64(data_address)),
            entries,
            checks: checks.into_iter().map(Into::into).collect(),
        };
    }

    let mut all_entries_valid = true;
    for index in 0..length {
        let atom_address = data_address + TRACED_LIST_ENTRIES_OFFSET + u64::from(index) * 8;
        let atom = mem.read_u64(atom_address).unwrap_or(0);
        if atom == 1 {
            entries.push(EntityVectorEntry {
                index,
                atom: hex64(atom),
                object_address: None,
                status: "typed_null".into(),
                checks: Vec::new(),
            });
            continue;
        }
        let Some(object) = decode_object_atom(atom) else {
            all_entries_valid = false;
            entries.push(EntityVectorEntry {
                index,
                atom: hex64(atom),
                object_address: None,
                status: "invalid_atom".into(),
                checks: Vec::new(),
            });
            continue;
        };
        let (entry_checks, ok) = validate_entity_object(
            mem,
            air,
            object,
            expected_entity_vtable,
            entity_instance_size,
            expected_game,
        );
        if !ok {
            all_entries_valid = false;
        }
        entries.push(EntityVectorEntry {
            index,
            atom: hex64(atom),
            object_address: Some(hex64(object)),
            status: if ok {
                "validated_entity"
            } else {
                "invalid_entity"
            }
            .into(),
            checks: entry_checks.into_iter().map(Into::into).collect(),
        });
    }

    EntityVectorSnapshot {
        vector_address: hex64(vector_address),
        status: if !all_entries_valid {
            "invalid_entries"
        } else if length == 0 {
            "validated_empty"
        } else {
            "validated"
        }
        .into(),
        length: Some(length),
        data_address: Some(hex64(data_address)),
        entries,
        checks: checks.into_iter().map(Into::into).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::memory::FakeLiveMemory;

    const AIR_BASE: u64 = 0x0000_7FF6_0000_0000;
    const AIR_SIZE: u64 = 0x0130_0000;
    const VECTOR: u64 = 0x0000_4000_0010_0000;
    const DATA: u64 = 0x0000_4000_0020_0000;
    const ENTITY: u64 = 0x0000_4000_0030_0000;
    const ENTITY_VTABLE: u64 = 0x0000_4000_0040_0000;
    const GAME: u64 = 0x0000_4000_0050_0000;
    const SECRET: u32 = 0x2DAC_71EA;

    fn world(length: u32) -> (FakeLiveMemory, ModuleBounds) {
        let mut m = FakeLiveMemory::new(16 << 20);
        m.add_rx(AIR_BASE, AIR_SIZE);
        m.add_rw(0x0000_4000_0000_0000, 0x0060_0000);
        m.write_u64(VECTOR, AIR_BASE + CURRENT_OBJECT_VECTOR_CPP_VTABLE_RVA);
        m.write_u64(
            VECTOR + SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
            0x0000_4000_0008_0000,
        );
        m.write(VECTOR + VECTOR_DEBUG_CREATED_OFFSET, &[1]);
        m.write_u64(VECTOR + VECTOR_ATOM_LIST_DATA_OFFSET, DATA);
        m.write_u32(VECTOR + VECTOR_ATOM_LIST_LEN_OFFSET, length);
        m.write_u64(DATA, AIR_BASE + CURRENT_TRACED_ATOM_LIST_CPP_VTABLE_RVA);
        m.write_u32(DATA + TRACED_LIST_COOKIE_OFFSET, SECRET ^ length);
        m.write_u32(AIR_BASE + CURRENT_VECTOR_SMASH_SECRET_RVA, SECRET);
        (
            m,
            ModuleBounds {
                base: AIR_BASE,
                size: AIR_SIZE,
            },
        )
    }

    #[test]
    fn validates_empty_current_build_entity_vector() {
        let (mut m, air) = world(0);
        let v = inspect_entity_vector(&mut m, &air, VECTOR, ENTITY_VTABLE, 0x638, GAME);
        assert_eq!(v.status, "validated_empty");
        assert_eq!(v.length, Some(0));
        assert!(v.entries.is_empty());
    }

    #[test]
    fn decodes_tagged_entity_and_checks_game_backref() {
        let (mut m, air) = world(1);
        m.write_u64(DATA + TRACED_LIST_ENTRIES_OFFSET, ENTITY | 1);
        m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(ENTITY + SCRIPT_OBJECT_AVM_VTABLE_OFFSET, ENTITY_VTABLE);
        m.write_u64(ENTITY + ENTITY_GAME_OFFSET, GAME);

        let v = inspect_entity_vector(&mut m, &air, VECTOR, ENTITY_VTABLE, 0x638, GAME);
        assert_eq!(v.status, "validated");
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.entries[0].status, "validated_entity");
        assert_eq!(v.entries[0].object_address, Some(hex64(ENTITY)));
    }

    #[test]
    fn typed_null_entry_is_structurally_valid() {
        let (mut m, air) = world(1);
        m.write_u64(DATA + TRACED_LIST_ENTRIES_OFFSET, 1);
        let v = inspect_entity_vector(&mut m, &air, VECTOR, ENTITY_VTABLE, 0x638, GAME);
        assert_eq!(v.status, "validated");
        assert_eq!(v.entries[0].status, "typed_null");
    }

    #[test]
    fn rejects_bad_smash_cookie() {
        let (mut m, air) = world(0);
        m.write_u32(DATA + TRACED_LIST_COOKIE_OFFSET, 0x1234_5678);
        let v = inspect_entity_vector(&mut m, &air, VECTOR, ENTITY_VTABLE, 0x638, GAME);
        assert_eq!(v.status, "invalid");
    }

    #[test]
    fn rejects_wrong_entity_avm_vtable() {
        let (mut m, air) = world(1);
        m.write_u64(DATA + TRACED_LIST_ENTRIES_OFFSET, ENTITY | 1);
        m.write_u64(ENTITY, AIR_BASE + CURRENT_SCRIPT_OBJECT_CPP_VTABLE_RVA);
        m.write_u64(
            ENTITY + SCRIPT_OBJECT_AVM_VTABLE_OFFSET,
            ENTITY_VTABLE + 0x100,
        );
        m.write_u64(ENTITY + ENTITY_GAME_OFFSET, GAME);
        let v = inspect_entity_vector(&mut m, &air, VECTOR, ENTITY_VTABLE, 0x638, GAME);
        assert_eq!(v.status, "invalid_entries");
        assert_eq!(v.entries[0].status, "invalid_entity");
    }
}
