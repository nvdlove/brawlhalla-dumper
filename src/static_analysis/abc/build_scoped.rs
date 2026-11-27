//! Exact-build semantic mappings recovered from runtime-extracted ABC data.
//!
//! These mappings are deliberately fail-closed: an obfuscated QName is only
//! promoted when both the exact ABC SHA-256 and its independently recovered
//! structural fingerprint agree. A different game update therefore receives
//! no inherited semantic name until it is revalidated.

use super::layout::{AbcClassLayout, PoolKind};
use serde::{Deserialize, Serialize};

pub const CURRENT_GAMEPLAY_ABC_SHA256: &str =
    "ee6e68d4facef7f36bfbeb98a3759c9dfe4ddba09b83ef9feebcd925c341ce7e";
pub const CURRENT_ENTITY_QNAME: &str = "_-C1c";
pub const CURRENT_GAME_TYPE_QNAME: &str = "_-76G";
pub const CURRENT_CAMERA_CONTROLLER_QNAME: &str = "_-W1X";
pub const SCRAMBLED_GAMEPLAY_ABC_SHA256: &str =
    "ada232fbc14bbb5c9e8bdc2fc656ba1dc60d24f362429e2aade9d82ce2c2d0e6";
pub const SCRAMBLED_ENTITY_QNAME: &str = "_-T13";
pub const SCRAMBLED_GAME_TYPE_QNAME: &str = "_-P1t";
pub const SCRAMBLED_CAMERA_CONTROLLER_QNAME: &str = "_-H66";

/// Build 25942757. Unlike the two builds above, most gameplay classes carry their
/// real names here (`Entity`, `PowerType`, `HeroType`, ...), so the mapping is a
/// direct name match validated by the live-verified layout fingerprint.
pub const BUILD_25942757_GAMEPLAY_ABC_SHA256: &str =
    "7d308423eaebcc82dfdda4ecc0e57d3abe78569534023aa7f9d776f626356db9";
pub const BUILD_25942757_ENTITY_QNAME: &str = "Entity";
pub const BUILD_25942757_GAME_TYPE_QNAME: &str = "_-h3U";
/// CameraController is still obfuscated. Identified structurally, not by name:
/// the only class holding a `flash.geom::Point` at +0x48, a
/// `flash.geom::Rectangle` at +0x68 and two `Number`s at +0x98/+0xA8.
pub const BUILD_25942757_CAMERA_QNAME: &str = "_-Ky";

/// Build 26796548: the ABC was re-scrambled from 25942757 while the Adobe AIR
/// runtime stayed byte-identical. Entity keeps its real name and pool shape
/// (0x638; 175/72/35) but its u32 pool was permuted, so Entity field offsets come
/// from `ENTITY_LAYOUT_8771A971`, not 25942757. GameType and CameraController are
/// re-obfuscated AND their short scrambled qnames collide across ABC blocks, so
/// both are located by structural fingerprint rather than qname. GameType roots
/// are unchanged (roster 0x598, localEntity 0x620, instance_size 0x718).
pub const BUILD_8771A971_GAMEPLAY_ABC_SHA256: &str =
    "8771a9711717d9a3b32afd0c2f6424fd945ae235c012df87752361690d423e82";
pub const BUILD_8771A971_ENTITY_QNAME: &str = "Entity";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmedClassMapping {
    pub semantic_name: String,
    pub runtime_qname: String,
    pub status: String,
    pub abc_sha256: String,
    pub evidence: Vec<String>,
}

pub fn confirmed_mappings(
    input_sha256: &str,
    classes: &[AbcClassLayout],
) -> Vec<ConfirmedClassMapping> {
    if input_sha256.eq_ignore_ascii_case(SCRAMBLED_GAMEPLAY_ABC_SHA256) {
        return confirmed_mappings_scrambled(classes);
    }

    if input_sha256.eq_ignore_ascii_case(BUILD_25942757_GAMEPLAY_ABC_SHA256) {
        return confirmed_mappings_25942757(classes);
    }

    if input_sha256.eq_ignore_ascii_case(BUILD_8771A971_GAMEPLAY_ABC_SHA256) {
        return confirmed_mappings_8771a971(classes);
    }

    if !input_sha256.eq_ignore_ascii_case(CURRENT_GAMEPLAY_ABC_SHA256) {
        return Vec::new();
    }

    let Some(entity) = classes.iter().find(|c| c.qname == CURRENT_ENTITY_QNAME) else {
        return Vec::new();
    };
    if !entity_fingerprint_matches(entity) || !has_game_entity_relationship(classes) {
        return Vec::new();
    }

    let mut mappings = vec![ConfirmedClassMapping {
        semantic_name: "Entity".to_string(),
        runtime_qname: CURRENT_ENTITY_QNAME.to_string(),
        status: "confirmed_for_build".to_string(),
        abc_sha256: CURRENT_GAMEPLAY_ABC_SHA256.to_string(),
        evidence: vec![
            "exact runtime-extracted ABC SHA-256 match".to_string(),
            "super=Object; fields=282; instance_size=0x638".to_string(),
            "pool fingerprint u32=175 atom=72 double=35".to_string(),
            "Number slot at 0x5D8".to_string(),
            "u32 slots at 0x170/0x1B0/0x238/0x23C/0x25C".to_string(),
            "peer class contains both Vector.<_-C1c> and scalar _-C1c".to_string(),
        ],
    }];

    if let Some(game_type) = classes.iter().find(|c| c.qname == CURRENT_GAME_TYPE_QNAME) {
        if game_type_fingerprint_matches(entity, game_type) {
            mappings.push(ConfirmedClassMapping {
                semantic_name: "GameType".to_string(),
                runtime_qname: CURRENT_GAME_TYPE_QNAME.to_string(),
                status: "confirmed_for_build".to_string(),
                abc_sha256: CURRENT_GAMEPLAY_ABC_SHA256.to_string(),
                evidence: vec![
                    "confirmed Entity has atom field at 0x518 declared as _-76G".to_string(),
                    "super=Object; fields=294; instance_size=0x6F0".to_string(),
                    "pool fingerprint u32=152 atom=140 double=2".to_string(),
                    "Vector.<_-C1c> at 0x580 and scalar _-C1c at 0x600".to_string(),
                ],
            });

            if let Some(camera) = classes
                .iter()
                .find(|c| c.qname == CURRENT_CAMERA_CONTROLLER_QNAME)
            {
                if camera_controller_fingerprint_matches(camera) {
                    mappings.push(ConfirmedClassMapping {
                        semantic_name: "CameraController".to_string(),
                        runtime_qname: CURRENT_CAMERA_CONTROLLER_QNAME.to_string(),
                        status: "confirmed_for_build".to_string(),
                        abc_sha256: CURRENT_GAMEPLAY_ABC_SHA256.to_string(),
                        evidence: vec![
                            "unique class shape: fields=26; instance_size=0xD8; pools 6/10/10"
                                .to_string(),
                            "Vector.<_-C1c> Entity collection at 0x60".to_string(),
                            "confirmed GameType _-76G field at 0x80".to_string(),
                            "Rectangle anchors at 0x40/0x50/0x68/0x70/0x78 and Number at 0xD0"
                                .to_string(),
                        ],
                    });
                }
            }
        }
    }

    mappings
}

fn confirmed_mappings_scrambled(classes: &[AbcClassLayout]) -> Vec<ConfirmedClassMapping> {
    let Some(entity) = classes.iter().find(|c| c.qname == SCRAMBLED_ENTITY_QNAME) else {
        return Vec::new();
    };
    let Some(game_type) = classes
        .iter()
        .find(|c| c.qname == SCRAMBLED_GAME_TYPE_QNAME)
    else {
        return Vec::new();
    };
    let entity_ok = entity.super_qname.as_deref() == Some("Object")
        && entity.class_index == 147
        && entity.fields.len() == 282
        && entity.u32_count == 175
        && entity.atom_count == 72
        && entity.double_count == 35
        && entity.instance_size == 0x638
        && has_field(entity, 0x5D8, "Number", PoolKind::Double)
        && has_field(entity, 0x258, "uint", PoolKind::U32)
        && has_field(entity, 0x25C, "uint", PoolKind::U32)
        && has_field(entity, 0x264, "uint", PoolKind::U32)
        && has_field(entity, 0x268, "uint", PoolKind::U32)
        && has_field(entity, 0x518, SCRAMBLED_GAME_TYPE_QNAME, PoolKind::Atom);
    let game_ok = game_type.super_qname.as_deref() == Some("Object")
        && game_type.class_index == 164
        && game_type.fields.len() == 294
        && game_type.u32_count == 152
        && game_type.atom_count == 140
        && game_type.double_count == 2
        && game_type.instance_size == 0x6F0
        && has_field(
            game_type,
            0x580,
            "__AS3__.vec::Vector.<_-T13>",
            PoolKind::Atom,
        )
        && has_field(game_type, 0x600, SCRAMBLED_ENTITY_QNAME, PoolKind::Atom);
    if !entity_ok || !game_ok {
        return Vec::new();
    }

    let mut mappings = vec![
        ConfirmedClassMapping {
            semantic_name: "Entity".to_string(),
            runtime_qname: SCRAMBLED_ENTITY_QNAME.to_string(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: SCRAMBLED_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact scrambled runtime-extracted ABC SHA-256 match".to_string(),
                "class_index=147; fields=282; instance_size=0x638; pools=175/72/35".to_string(),
                "live-proven scrambled Entity slots at 0x258/0x25C/0x264/0x268 and Number at 0x5D8"
                    .to_string(),
                "GameType back-reference at 0x518 declares _-P1t".to_string(),
            ],
        },
        ConfirmedClassMapping {
            semantic_name: "GameType".to_string(),
            runtime_qname: SCRAMBLED_GAME_TYPE_QNAME.to_string(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: SCRAMBLED_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact scrambled runtime-extracted ABC SHA-256 match".to_string(),
                "class_index=164; fields=294; instance_size=0x6F0; pools=152/140/2".to_string(),
                "Vector.<_-T13> at 0x580 and scalar _-T13 at 0x600".to_string(),
            ],
        },
    ];

    if let Some(camera) = classes
        .iter()
        .find(|c| c.qname == SCRAMBLED_CAMERA_CONTROLLER_QNAME)
    {
        let camera_ok = camera.super_qname.as_deref() == Some("Object")
            && camera.class_index == 55
            && camera.fields.len() == 26
            && camera.u32_count == 6
            && camera.atom_count == 10
            && camera.double_count == 10
            && camera.instance_size == 0xD8
            && has_field(camera, 0x60, "__AS3__.vec::Vector.<_-T13>", PoolKind::Atom)
            && has_field(camera, 0x80, SCRAMBLED_GAME_TYPE_QNAME, PoolKind::Atom)
            && [0x40, 0x50, 0x68, 0x70, 0x78]
                .into_iter()
                .all(|offset| has_field(camera, offset, "flash.geom::Rectangle", PoolKind::Atom))
            && has_field(camera, 0xD0, "Number", PoolKind::Double);
        if camera_ok {
            mappings.push(ConfirmedClassMapping {
                semantic_name: "CameraController".to_string(),
                runtime_qname: SCRAMBLED_CAMERA_CONTROLLER_QNAME.to_string(),
                status: "confirmed_for_build".to_string(),
                abc_sha256: SCRAMBLED_GAMEPLAY_ABC_SHA256.to_string(),
                evidence: vec![
                    "exact scrambled runtime-extracted ABC SHA-256 match".to_string(),
                    "class_index=55; fields=26; instance_size=0xD8; pools=6/10/10".to_string(),
                    "Vector.<_-T13> at 0x60 and GameType _-P1t at 0x80".to_string(),
                    "Rectangle anchors and trailing Number layout unchanged".to_string(),
                ],
            });
        }
    }
    mappings
}

fn entity_fingerprint_matches(class: &AbcClassLayout) -> bool {
    let actual_u32 = class
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::U32)
        .count();
    let actual_atom = class
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Atom)
        .count();
    let actual_double = class
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Double)
        .count();

    class.super_qname.as_deref() == Some("Object")
        && class.fields.len() == 282
        && class.u32_count == 175
        && class.atom_count == 72
        && class.double_count == 35
        && actual_u32 == 175
        && actual_atom == 72
        && actual_double == 35
        && class.instance_size == 0x638
        && has_field(class, 0x5D8, "Number", PoolKind::Double)
        && [0x170, 0x1B0, 0x238, 0x23C, 0x25C]
            .into_iter()
            .all(|offset| has_field(class, offset, "uint", PoolKind::U32))
}

fn game_type_fingerprint_matches(entity: &AbcClassLayout, game_type: &AbcClassLayout) -> bool {
    let actual_u32 = game_type
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::U32)
        .count();
    let actual_atom = game_type
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Atom)
        .count();
    let actual_double = game_type
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Double)
        .count();

    game_type.super_qname.as_deref() == Some("Object")
        && game_type.fields.len() == 294
        && game_type.u32_count == 152
        && game_type.atom_count == 140
        && game_type.double_count == 2
        && actual_u32 == 152
        && actual_atom == 140
        && actual_double == 2
        && game_type.instance_size == 0x6F0
        && has_field(entity, 0x518, CURRENT_GAME_TYPE_QNAME, PoolKind::Atom)
        && has_field(
            game_type,
            0x580,
            "__AS3__.vec::Vector.<_-C1c>",
            PoolKind::Atom,
        )
        && has_field(game_type, 0x600, CURRENT_ENTITY_QNAME, PoolKind::Atom)
}

fn camera_controller_fingerprint_matches(camera: &AbcClassLayout) -> bool {
    let actual_u32 = camera
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::U32)
        .count();
    let actual_atom = camera
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Atom)
        .count();
    let actual_double = camera
        .fields
        .iter()
        .filter(|f| f.pool_kind == PoolKind::Double)
        .count();

    camera.super_qname.as_deref() == Some("Object")
        && camera.fields.len() == 26
        && camera.u32_count == 6
        && camera.atom_count == 10
        && camera.double_count == 10
        && actual_u32 == 6
        && actual_atom == 10
        && actual_double == 10
        && camera.instance_size == 0xD8
        && has_field(camera, 0x60, "__AS3__.vec::Vector.<_-C1c>", PoolKind::Atom)
        && has_field(camera, 0x80, CURRENT_GAME_TYPE_QNAME, PoolKind::Atom)
        && [0x40, 0x50, 0x68, 0x70, 0x78]
            .into_iter()
            .all(|offset| has_field(camera, offset, "flash.geom::Rectangle", PoolKind::Atom))
        && has_field(camera, 0xD0, "Number", PoolKind::Double)
}

fn has_field(class: &AbcClassLayout, offset: usize, declared_type: &str, kind: PoolKind) -> bool {
    class
        .fields
        .iter()
        .any(|f| f.byte_offset == offset && f.declared_type == declared_type && f.pool_kind == kind)
}

fn has_game_entity_relationship(classes: &[AbcClassLayout]) -> bool {
    classes.iter().any(|class| {
        if class.qname == CURRENT_ENTITY_QNAME {
            return false;
        }
        let has_scalar = class
            .fields
            .iter()
            .any(|f| f.declared_type == CURRENT_ENTITY_QNAME);
        let has_vector = class.fields.iter().any(|f| {
            f.declared_type.contains("Vector.<") && f.declared_type.contains(CURRENT_ENTITY_QNAME)
        });
        has_scalar && has_vector
    })
}

/// Build 25942757: Entity carries its real name, GameType is still obfuscated.
/// Validation is the live-verified layout fingerprint, not the SHA alone.
fn confirmed_mappings_25942757(classes: &[AbcClassLayout]) -> Vec<ConfirmedClassMapping> {
    let Some(entity) = classes
        .iter()
        .find(|c| c.qname == BUILD_25942757_ENTITY_QNAME)
    else {
        return Vec::new();
    };
    let Some(game_type) = classes
        .iter()
        .find(|c| c.qname == BUILD_25942757_GAME_TYPE_QNAME)
    else {
        return Vec::new();
    };

    let entity_ok = entity.instance_size == 0x638
        && entity.u32_count == 175
        && entity.atom_count == 72
        && entity.double_count == 35;
    let game_ok = game_type.instance_size == 0x718
        && has_field(
            game_type,
            0x598,
            "__AS3__.vec::Vector.<Entity>",
            PoolKind::Atom,
        )
        && has_field(game_type, 0x620, "Entity", PoolKind::Atom);

    let Some(camera) = classes
        .iter()
        .find(|c| c.qname == BUILD_25942757_CAMERA_QNAME)
    else {
        return Vec::new();
    };
    let camera_ok = has_field(camera, 0x48, "flash.geom::Point", PoolKind::Atom)
        && has_field(camera, 0x68, "flash.geom::Rectangle", PoolKind::Atom)
        && has_field(camera, 0x98, "Number", PoolKind::Double)
        && has_field(camera, 0xA8, "Number", PoolKind::Double);

    if !entity_ok || !game_ok || !camera_ok {
        return Vec::new();
    }

    vec![
        ConfirmedClassMapping {
            semantic_name: "Entity".to_string(),
            runtime_qname: BUILD_25942757_ENTITY_QNAME.to_string(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_25942757_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (7d308423...)".to_string(),
                "class is named Entity directly; instance_size=0x638; pools=175/72/35".to_string(),
                "live-verified against the running process".to_string(),
            ],
        },
        ConfirmedClassMapping {
            semantic_name: "GameType".to_string(),
            runtime_qname: BUILD_25942757_GAME_TYPE_QNAME.to_string(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_25942757_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (7d308423...)".to_string(),
                "instance_size=0x718".to_string(),
                "roster Vector.<Entity> at 0x598 and local Entity at 0x620".to_string(),
                "live-verified: probe walks both entities from these slots".to_string(),
            ],
        },
        ConfirmedClassMapping {
            semantic_name: "CameraController".to_string(),
            runtime_qname: BUILD_25942757_CAMERA_QNAME.to_string(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_25942757_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (7d308423...)".to_string(),
                "structural identity: flash.geom::Point at 0x48".to_string(),
                "flash.geom::Rectangle at 0x68; Number screen w/h at 0x98/0xA8".to_string(),
                "live-verified: camera reachable at GameType+0x660, screen 1276x601".to_string(),
            ],
        },
    ]
}

/// Build 26796548 (gameplay ABC 8771a971...). Entity keeps its real name and pool
/// shape. GameType and CameraController are re-scrambled and their short qnames
/// collide across ABC blocks, so they are matched by structural fingerprint
/// (instance size + typed root slots), and the matched qname is carried forward as
/// the runtime qname. Class identity only: Entity field offsets are build-scoped
/// in `ENTITY_LAYOUT_8771A971`.
fn confirmed_mappings_8771a971(classes: &[AbcClassLayout]) -> Vec<ConfirmedClassMapping> {
    // Entity: real name, same pool shape as 25942757 (field order differs).
    let Some(entity) = classes.iter().find(|c| {
        c.qname == BUILD_8771A971_ENTITY_QNAME
            && c.super_qname.as_deref() == Some("Object")
            && c.instance_size == 0x638
            && c.u32_count == 175
            && c.atom_count == 72
            && c.double_count == 35
    }) else {
        return Vec::new();
    };

    // GameType: qname collides, so match the unique roster relationship + size.
    let Some(game_type) = classes.iter().find(|c| {
        c.super_qname.as_deref() == Some("Object")
            && c.instance_size == 0x718
            && has_field(c, 0x598, "__AS3__.vec::Vector.<Entity>", PoolKind::Atom)
            && has_field(c, 0x620, "Entity", PoolKind::Atom)
    }) else {
        return Vec::new();
    };

    // Entity must carry the GameType back-reference at 0x518 for this exact GameType.
    if !has_field(entity, 0x518, &game_type.qname, PoolKind::Atom) {
        return Vec::new();
    }

    // CameraController: unique 26-field 0xD8 shape with the Point/Rectangle/Number
    // anchors plus the Entity vector and GameType reference.
    let Some(camera) = classes.iter().find(|c| {
        c.super_qname.as_deref() == Some("Object")
            && c.fields.len() == 26
            && c.instance_size == 0xD8
            && has_field(c, 0x48, "flash.geom::Point", PoolKind::Atom)
            && has_field(c, 0x68, "flash.geom::Rectangle", PoolKind::Atom)
            && has_field(c, 0x98, "Number", PoolKind::Double)
            && has_field(c, 0xA8, "Number", PoolKind::Double)
            && has_field(c, 0x60, "__AS3__.vec::Vector.<Entity>", PoolKind::Atom)
            && has_field(c, 0x80, &game_type.qname, PoolKind::Atom)
    }) else {
        return Vec::new();
    };

    vec![
        ConfirmedClassMapping {
            semantic_name: "Entity".to_string(),
            runtime_qname: entity.qname.clone(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_8771A971_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (8771a971...)".to_string(),
                "class is named Entity directly; instance_size=0x638; pools=175/72/35".to_string(),
                "GameType back-reference at 0x518".to_string(),
            ],
        },
        ConfirmedClassMapping {
            semantic_name: "GameType".to_string(),
            runtime_qname: game_type.qname.clone(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_8771A971_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (8771a971...)".to_string(),
                "scrambled qname collides; matched structurally: instance_size=0x718".to_string(),
                "roster Vector.<Entity> at 0x598 and local Entity at 0x620".to_string(),
            ],
        },
        ConfirmedClassMapping {
            semantic_name: "CameraController".to_string(),
            runtime_qname: camera.qname.clone(),
            status: "confirmed_for_build".to_string(),
            abc_sha256: BUILD_8771A971_GAMEPLAY_ABC_SHA256.to_string(),
            evidence: vec![
                "exact runtime-extracted ABC SHA-256 match (8771a971...)".to_string(),
                "unique 26-field 0xD8 shape; Point@0x48, Rectangle@0x68, Number@0x98/0xA8"
                    .to_string(),
                "Vector.<Entity> at 0x60 and GameType reference at 0x80".to_string(),
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::abc::layout::AbcFieldLayout;

    fn field(offset: usize, declared_type: &str, kind: PoolKind) -> AbcFieldLayout {
        AbcFieldLayout {
            name: format!("f_{offset:x}"),
            qname: format!("C.f_{offset:x}"),
            declared_type: declared_type.to_string(),
            trait_index: 0,
            abc_slot_id: 0,
            pool_kind: kind,
            pool_index: 0,
            byte_offset: offset,
            byte_offset_hex: format!("0x{offset:X}"),
            byte_offset_category: "object_field_offset".to_string(),
            trait_kind: "slot".to_string(),
            abc_block_index: 0,
            class_index: 0,
        }
    }

    fn class(qname: &str, fields: Vec<AbcFieldLayout>) -> AbcClassLayout {
        AbcClassLayout {
            qname: qname.to_string(),
            super_qname: Some("Object".to_string()),
            interfaces: Vec::new(),
            instance_flags: 0,
            protected_namespace: None,
            instance_initializer: 0,
            class_initializer: 0,
            abc_block_index: 0,
            class_index: 0,
            fields,
            u32_count: 0,
            atom_count: 0,
            double_count: 0,
            u32_start: "0x20".to_string(),
            atom_start: "0x0".to_string(),
            double_start: "0x0".to_string(),
            instance_size: 0,
            instance_size_hex: "0x0".to_string(),
            size_confidence: "computed".to_string(),
            warnings: Vec::new(),
        }
    }

    fn exact_entity() -> AbcClassLayout {
        let mut fields = (0..175)
            .map(|i| field(0x20 + i * 4, "uint", PoolKind::U32))
            .collect::<Vec<_>>();
        fields.extend((0..72).map(|i| field(0x300 + i * 8, "Object", PoolKind::Atom)));
        fields.extend((0..35).map(|i| field(0x500 + i * 8, "Number", PoolKind::Double)));
        if let Some(game_ref) = fields
            .iter_mut()
            .find(|f| f.byte_offset == 0x518 && f.pool_kind == PoolKind::Atom)
        {
            game_ref.declared_type = CURRENT_GAME_TYPE_QNAME.to_string();
        }

        let mut c = class(CURRENT_ENTITY_QNAME, fields);
        c.u32_count = 175;
        c.atom_count = 72;
        c.double_count = 35;
        c.instance_size = 0x638;
        c.instance_size_hex = "0x638".to_string();
        c
    }

    fn relationship_class() -> AbcClassLayout {
        class(
            CURRENT_GAME_TYPE_QNAME,
            vec![
                field(0x580, "__AS3__.vec::Vector.<_-C1c>", PoolKind::Atom),
                field(0x600, CURRENT_ENTITY_QNAME, PoolKind::Atom),
            ],
        )
    }

    fn exact_game_type() -> AbcClassLayout {
        let mut fields = (0..152)
            .map(|i| field(0x20 + i * 4, "uint", PoolKind::U32))
            .collect::<Vec<_>>();
        fields.extend((0..140).map(|i| field(0x280 + i * 8, "Object", PoolKind::Atom)));
        fields.extend((0..2).map(|i| field(0x6E0 + i * 8, "Number", PoolKind::Double)));
        for (offset, ty) in [
            (0x580, "__AS3__.vec::Vector.<_-C1c>"),
            (0x600, CURRENT_ENTITY_QNAME),
        ] {
            if let Some(f) = fields
                .iter_mut()
                .find(|f| f.byte_offset == offset && f.pool_kind == PoolKind::Atom)
            {
                f.declared_type = ty.to_string();
            }
        }

        let mut c = class(CURRENT_GAME_TYPE_QNAME, fields);
        c.u32_count = 152;
        c.atom_count = 140;
        c.double_count = 2;
        c.instance_size = 0x6F0;
        c.instance_size_hex = "0x6F0".to_string();
        c
    }

    fn exact_camera_controller() -> AbcClassLayout {
        let mut fields = (0..6)
            .map(|i| field(0x20 + i * 4, "uint", PoolKind::U32))
            .collect::<Vec<_>>();
        fields.extend((0..10).map(|i| field(0x38 + i * 8, "Object", PoolKind::Atom)));
        fields.extend((0..10).map(|i| field(0x88 + i * 8, "Number", PoolKind::Double)));
        for (offset, ty) in [
            (0x40, "flash.geom::Rectangle"),
            (0x50, "flash.geom::Rectangle"),
            (0x60, "__AS3__.vec::Vector.<_-C1c>"),
            (0x68, "flash.geom::Rectangle"),
            (0x70, "flash.geom::Rectangle"),
            (0x78, "flash.geom::Rectangle"),
            (0x80, CURRENT_GAME_TYPE_QNAME),
        ] {
            if let Some(f) = fields
                .iter_mut()
                .find(|f| f.byte_offset == offset && f.pool_kind == PoolKind::Atom)
            {
                f.declared_type = ty.to_string();
            }
        }

        let mut c = class(CURRENT_CAMERA_CONTROLLER_QNAME, fields);
        c.u32_count = 6;
        c.atom_count = 10;
        c.double_count = 10;
        c.instance_size = 0xD8;
        c.instance_size_hex = "0xD8".to_string();
        c
    }

    #[test]
    fn exact_build_and_fingerprint_promote_entity() {
        let mappings = confirmed_mappings(
            CURRENT_GAMEPLAY_ABC_SHA256,
            &[exact_entity(), relationship_class()],
        );
        assert_eq!(mappings.len(), 1);
        assert_eq!(mappings[0].semantic_name, "Entity");
        assert_eq!(mappings[0].runtime_qname, CURRENT_ENTITY_QNAME);
        assert_eq!(mappings[0].status, "confirmed_for_build");
    }

    #[test]
    fn exact_build_and_fingerprint_promote_game_type() {
        let mappings = confirmed_mappings(
            CURRENT_GAMEPLAY_ABC_SHA256,
            &[exact_entity(), exact_game_type()],
        );
        assert_eq!(mappings.len(), 2);
        assert_eq!(mappings[0].semantic_name, "Entity");
        assert_eq!(mappings[1].semantic_name, "GameType");
        assert_eq!(mappings[1].runtime_qname, CURRENT_GAME_TYPE_QNAME);
        assert_eq!(mappings[1].status, "confirmed_for_build");
    }

    #[test]
    fn exact_build_and_fingerprint_promote_camera_controller() {
        let mappings = confirmed_mappings(
            CURRENT_GAMEPLAY_ABC_SHA256,
            &[exact_entity(), exact_game_type(), exact_camera_controller()],
        );
        assert_eq!(mappings.len(), 3);
        assert_eq!(mappings[2].semantic_name, "CameraController");
        assert_eq!(mappings[2].runtime_qname, CURRENT_CAMERA_CONTROLLER_QNAME);
        assert_eq!(mappings[2].status, "confirmed_for_build");
    }

    #[test]
    fn changed_hash_fails_closed() {
        let mappings = confirmed_mappings(
            "0000000000000000000000000000000000000000000000000000000000000000",
            &[exact_entity(), relationship_class()],
        );
        assert!(mappings.is_empty());
    }

    #[test]
    fn missing_relationship_fails_closed() {
        let mappings = confirmed_mappings(CURRENT_GAMEPLAY_ABC_SHA256, &[exact_entity()]);
        assert!(mappings.is_empty());
    }
}

#[cfg(test)]
mod update_regressions {
    use super::*;
    #[test]
    fn exact_current_and_scrambled_layouts_retain_all_three_semantic_roots() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/build_scoped_layouts.json"
        ))
        .unwrap();
        for (key, hash) in [
            ("current", BUILD_25942757_GAMEPLAY_ABC_SHA256),
            ("scrambled", SCRAMBLED_GAMEPLAY_ABC_SHA256),
        ] {
            let classes: Vec<AbcClassLayout> =
                serde_json::from_value(fixture[key].clone()).unwrap();
            let mappings = confirmed_mappings(hash, &classes);
            assert_eq!(mappings.len(), 3, "{key}: {mappings:?}");
            assert!(confirmed_mappings(&"0".repeat(64), &classes).is_empty());
        }
    }
}
