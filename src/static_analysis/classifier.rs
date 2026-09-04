//! Maps an AS3 type string to a Tamarin slot pool.
//!
//! Ported from `stratum-main/src/bot/dumper/swf_source/classifier.rs`.
//! Adapted: standalone crate path.

use crate::model::SlotKind;

pub fn classify_type(type_name: &str) -> SlotKind {
    match type_name.trim() {
        "Boolean" | "int" | "uint" => SlotKind::U32,
        "Number" => SlotKind::Double,
        _ => SlotKind::Atom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boolean_maps_to_u32() {
        assert_eq!(classify_type("Boolean"), SlotKind::U32);
    }
    #[test]
    fn int_and_uint_map_to_u32() {
        assert_eq!(classify_type("int"), SlotKind::U32);
        assert_eq!(classify_type("uint"), SlotKind::U32);
    }
    #[test]
    fn number_maps_to_double() {
        assert_eq!(classify_type("Number"), SlotKind::Double);
    }
    #[test]
    fn string_and_object_map_to_atom() {
        assert_eq!(classify_type("String"), SlotKind::Atom);
        assert_eq!(classify_type("Object"), SlotKind::Atom);
        assert_eq!(classify_type("*"), SlotKind::Atom);
    }
    #[test]
    fn vector_with_parameter_maps_to_atom() {
        assert_eq!(classify_type("Vector.<int>"), SlotKind::Atom);
        assert_eq!(
            classify_type("Vector.<\u{00a7}_-a3a\u{00a7}>"),
            SlotKind::Atom
        );
    }
    #[test]
    fn obfuscated_class_names_map_to_atom() {
        assert_eq!(classify_type("\u{00a7}_-a3a\u{00a7}"), SlotKind::Atom);
    }
    #[test]
    fn case_sensitive_int_vs_int() {
        assert_eq!(classify_type("int"), SlotKind::U32);
        assert_eq!(classify_type("Int"), SlotKind::Atom);
    }
}
