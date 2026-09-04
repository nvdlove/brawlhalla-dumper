//! Trait parsing for all seven trait kinds and the Final/Override/Metadata
//! attributes.

use super::error::AbcError;
use super::model::{Trait, TraitKind};
use super::reader::Reader;

pub const MAX_TRAITS_PER_OWNER: usize = 1 << 16;

/// Parse `count` traits starting at the current position.
pub fn parse_traits(
    r: &mut Reader<'_>,
    count: u32,
    start_index: usize,
) -> Result<Vec<Trait>, AbcError> {
    if count as usize > MAX_TRAITS_PER_OWNER {
        return Err(AbcError::ResourceLimit {
            what: "traits per owner",
            limit: MAX_TRAITS_PER_OWNER,
        });
    }
    let mut traits = Vec::with_capacity(count as usize);
    for i in 0..count {
        traits.push(parse_trait(r, start_index + i as usize)?);
    }
    Ok(traits)
}

/// Parse a single trait.
pub fn parse_trait(r: &mut Reader<'_>, trait_index: usize) -> Result<Trait, AbcError> {
    let name = r.read_u30()?;
    let kind_byte = r.read_u8()?;
    let kind = kind_byte & 0x0F;
    let attributes = kind_byte >> 4;
    let kind_enum = TraitKind::from_byte(kind).ok_or(AbcError::InvalidTraitKind {
        offset: r.position() - 1,
        kind,
    })?;

    let mut t = Trait {
        name,
        kind: kind_enum,
        attributes,
        trait_index,
        slot_id: 0,
        type_index: 0,
        vindex: 0,
        vkind: 0,
        disp_id: 0,
        method_index: 0,
        class_index: 0,
        function_index: 0,
        metadata: Vec::new(),
    };

    match kind_enum {
        TraitKind::Slot | TraitKind::Const => {
            t.slot_id = r.read_u30()?;
            t.type_index = r.read_u30()?;
            t.vindex = r.read_u30()?;
            if t.vindex != 0 {
                t.vkind = r.read_u8()?;
            }
        }
        TraitKind::Method | TraitKind::Getter | TraitKind::Setter => {
            t.disp_id = r.read_u30()?;
            t.method_index = r.read_u30()?;
        }
        TraitKind::Class => {
            t.slot_id = r.read_u30()?;
            t.class_index = r.read_u30()?;
        }
        TraitKind::Function => {
            t.slot_id = r.read_u30()?;
            t.function_index = r.read_u30()?;
        }
    }

    if attributes & Trait::ATTR_METADATA != 0 {
        let meta_count = r.read_u30()?;
        if meta_count as usize > MAX_TRAITS_PER_OWNER {
            return Err(AbcError::ResourceLimit {
                what: "trait metadata count",
                limit: MAX_TRAITS_PER_OWNER,
            });
        }
        for _ in 0..meta_count {
            t.metadata.push(r.read_u30()?);
        }
    }

    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u30(v: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut v = v;
        loop {
            let b = (v & 0x7F) as u8;
            v >>= 7;
            if v != 0 {
                out.push(b | 0x80);
            } else {
                out.push(b);
                break;
            }
        }
        out
    }

    #[test]
    fn parses_slot_trait() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(6)); // name
        bytes.push(0x00); // kind 0 Slot
        bytes.extend_from_slice(&u30(3)); // slot_id
        bytes.extend_from_slice(&u30(4)); // type
        bytes.extend_from_slice(&u30(0)); // vindex
        let mut r = Reader::new(&bytes, "test");
        let t = parse_trait(&mut r, 0).unwrap();
        assert_eq!(t.kind, TraitKind::Slot);
        assert_eq!(t.name, 6);
        assert_eq!(t.slot_id, 3);
        assert_eq!(t.type_index, 4);
        assert_eq!(t.vindex, 0);
    }

    #[test]
    fn parses_const_trait_with_default_value() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(7));
        bytes.push(0x06); // kind 6 Const
        bytes.extend_from_slice(&u30(1)); // slot_id
        bytes.extend_from_slice(&u30(3)); // type
        bytes.extend_from_slice(&u30(1)); // vindex != 0
        bytes.push(0x03); // value kind
        let mut r = Reader::new(&bytes, "test");
        let t = parse_trait(&mut r, 1).unwrap();
        assert_eq!(t.kind, TraitKind::Const);
        assert_eq!(t.vindex, 1);
        assert_eq!(t.vkind, 0x03);
    }

    #[test]
    fn parses_class_trait() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(1));
        bytes.push(0x04); // kind 4 Class
        bytes.extend_from_slice(&u30(1)); // slot_id
        bytes.extend_from_slice(&u30(0)); // class_index
        let mut r = Reader::new(&bytes, "test");
        let t = parse_trait(&mut r, 2).unwrap();
        assert_eq!(t.kind, TraitKind::Class);
        assert_eq!(t.class_index, 0);
    }

    #[test]
    fn parses_method_and_getter_traits() {
        for kind in [1u8, 2, 3] {
            let mut bytes = Vec::new();
            bytes.extend_from_slice(&u30(9));
            bytes.push(kind);
            bytes.extend_from_slice(&u30(0)); // disp_id
            bytes.extend_from_slice(&u30(5)); // method_index
            let mut r = Reader::new(&bytes, "test");
            let t = parse_trait(&mut r, 3).unwrap();
            assert_eq!(t.method_index, 5);
            assert_eq!(t.disp_id, 0);
        }
    }

    #[test]
    fn parses_function_trait() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(10));
        bytes.push(0x05); // kind 5 Function
        bytes.extend_from_slice(&u30(0)); // slot_id
        bytes.extend_from_slice(&u30(2)); // function
        let mut r = Reader::new(&bytes, "test");
        let t = parse_trait(&mut r, 4).unwrap();
        assert_eq!(t.kind, TraitKind::Function);
        assert_eq!(t.function_index, 2);
    }

    #[test]
    fn parses_metadata_attribute() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(11));
        bytes.push(0x40); // attrs Metadata (0x40 in high nibble) + kind Slot
        bytes.extend_from_slice(&u30(1)); // slot_id
        bytes.extend_from_slice(&u30(3)); // type
        bytes.extend_from_slice(&u30(0)); // vindex
        bytes.extend_from_slice(&u30(2)); // metadata count
        bytes.extend_from_slice(&u30(0)); // meta idx
        bytes.extend_from_slice(&u30(1)); // meta idx
        let mut r = Reader::new(&bytes, "test");
        let t = parse_trait(&mut r, 5).unwrap();
        assert_eq!(t.attributes, Trait::ATTR_METADATA);
        assert_eq!(t.metadata, vec![0, 1]);
    }

    #[test]
    fn invalid_trait_kind_is_structured_error() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&u30(1));
        bytes.push(0x07); // kind 7 is invalid
        let mut r = Reader::new(&bytes, "test");
        let err = parse_trait(&mut r, 0).unwrap_err();
        assert!(matches!(err, AbcError::InvalidTraitKind { .. }));
    }
}
