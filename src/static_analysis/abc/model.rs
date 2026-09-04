//! AVM2 ABC structural model produced by the parser.
//!
//! These types are parse output only — JSON emission happens in the layout /
//! dump layer so byte parsing stays separate from serialization.
#![allow(dead_code)] // parse artifact: fields preserved for tests and consumers

#[derive(Debug, Clone)]
pub struct AbcFile {
    pub minor_version: u16,
    pub major_version: u16,
    pub constant_pool: ConstantPool,
    pub methods: Vec<MethodInfo>,
    pub metadata: Vec<MetadataInfo>,
    pub instances: Vec<InstanceInfo>,
    pub classes: Vec<ClassInfo>,
    pub scripts: Vec<ScriptInfo>,
    pub method_bodies: Vec<MethodBody>,
}

#[derive(Debug, Clone, Default)]
pub struct ConstantPool {
    /// Index 0 is the implicit zero entry.
    pub ints: Vec<i32>,
    /// Index 0 is the implicit zero entry.
    pub uints: Vec<u32>,
    /// Index 0 is the implicit NaN entry.
    pub doubles: Vec<f64>,
    /// Index 0 is the implicit empty string.
    pub strings: Vec<String>,
    /// Index 0 is the implicit empty namespace.
    pub namespaces: Vec<NamespaceInfo>,
    /// Index 0 is the implicit empty set.
    pub namespace_sets: Vec<Vec<u32>>,
    /// Index 0 is the implicit `Any` multiname.
    pub multinames: Vec<Multiname>,
}

impl ConstantPool {
    pub fn string(&self, index: u32) -> Option<&str> {
        self.strings.get(index as usize).map(|s| s.as_str())
    }
    pub fn namespace(&self, index: u32) -> Option<&NamespaceInfo> {
        self.namespaces.get(index as usize)
    }
    pub fn multiname(&self, index: u32) -> Option<&Multiname> {
        self.multinames.get(index as usize)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NamespaceInfo {
    pub kind: u8,
    pub name_index: u32,
}

// Variants deliberately mirror the AVM2 spec names (MultinameN, MultinameLA, ...).
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq)]
pub enum Multiname {
    /// Pool index 0.
    Any,
    QName {
        ns: u32,
        name: u32,
    },
    QNameA {
        ns: u32,
        name: u32,
    },
    RTQName {
        name: u32,
    },
    RTQNameA {
        name: u32,
    },
    RTQNameL,
    RTQNameLA,
    MultinameN {
        ns_set: u32,
        name: u32,
    },
    MultinameNA {
        ns_set: u32,
        name: u32,
    },
    MultinameL {
        ns_set: u32,
    },
    MultinameLA {
        ns_set: u32,
    },
    TypeName {
        qname: u32,
        params: Vec<u32>,
    },
}

impl Multiname {
    pub fn kind_byte(&self) -> u8 {
        match self {
            Multiname::Any => 0,
            Multiname::QName { .. } => 0x07,
            Multiname::QNameA { .. } => 0x0D,
            Multiname::RTQName { .. } => 0x0F,
            Multiname::RTQNameA { .. } => 0x10,
            Multiname::RTQNameL => 0x11,
            Multiname::RTQNameLA => 0x12,
            Multiname::MultinameN { .. } => 0x09,
            Multiname::MultinameNA { .. } => 0x0E,
            Multiname::MultinameL { .. } => 0x1B,
            Multiname::MultinameLA { .. } => 0x1C,
            Multiname::TypeName { .. } => 0x1D,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MethodInfo {
    pub param_count: u32,
    pub return_type: u32,
    pub param_types: Vec<u32>,
    pub name: u32,
    pub flags: u8,
    pub optional: Vec<OptionParam>,
    pub param_names: Vec<u32>,
}

impl MethodInfo {
    pub const NEED_ARGUMENTS: u8 = 0x01;
    pub const NEED_ACTIVATION: u8 = 0x02;
    pub const NEED_REST: u8 = 0x04;
    pub const HAS_OPTIONAL: u8 = 0x08;
    pub const SET_DXNS: u8 = 0x40;
    pub const HAS_PARAM_NAMES: u8 = 0x80;
}

#[derive(Debug, Clone)]
pub struct OptionParam {
    pub value_index: u32,
    pub value_kind: u8,
}

#[derive(Debug, Clone)]
pub struct MetadataInfo {
    pub name: u32,
    pub items: Vec<(u32, u32)>, // (key index, value index)
}

#[derive(Debug, Clone)]
pub struct InstanceInfo {
    pub name: u32,
    pub super_name: u32,
    pub flags: u8,
    pub protected_ns: Option<u32>,
    pub interfaces: Vec<u32>,
    pub iinit: u32,
    pub traits: Vec<Trait>,
}

impl InstanceInfo {
    pub const CLASS_SEALED: u8 = 0x01;
    pub const CLASS_FINAL: u8 = 0x02;
    pub const CLASS_INTERFACE: u8 = 0x04;
    pub const CLASS_PROTECTED_NS: u8 = 0x08;
}

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub cinit: u32,
    pub traits: Vec<Trait>,
}

#[derive(Debug, Clone)]
pub struct ScriptInfo {
    pub init: u32,
    pub traits: Vec<Trait>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraitKind {
    Slot,
    Method,
    Getter,
    Setter,
    Class,
    Function,
    Const,
}

impl TraitKind {
    pub fn from_byte(kind: u8) -> Option<TraitKind> {
        match kind {
            0 => Some(TraitKind::Slot),
            1 => Some(TraitKind::Method),
            2 => Some(TraitKind::Getter),
            3 => Some(TraitKind::Setter),
            4 => Some(TraitKind::Class),
            5 => Some(TraitKind::Function),
            6 => Some(TraitKind::Const),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            TraitKind::Slot => "slot",
            TraitKind::Method => "method",
            TraitKind::Getter => "getter",
            TraitKind::Setter => "setter",
            TraitKind::Class => "class",
            TraitKind::Function => "function",
            TraitKind::Const => "const",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Trait {
    pub name: u32,
    pub kind: TraitKind,
    /// High nibble of the kind byte.
    pub attributes: u8,
    /// Order of this trait within its owner.
    pub trait_index: usize,
    // Slot/Const payload
    pub slot_id: u32,
    pub type_index: u32,
    pub vindex: u32,
    pub vkind: u8,
    // Method/Getter/Setter payload
    pub disp_id: u32,
    pub method_index: u32,
    // Class/Function payload
    pub class_index: u32,
    pub function_index: u32,
    // Metadata attribute payload
    pub metadata: Vec<u32>,
}

impl Trait {
    pub const ATTR_FINAL: u8 = 0x01;
    pub const ATTR_OVERRIDE: u8 = 0x02;
    pub const ATTR_METADATA: u8 = 0x04;

    pub fn is_field_trait(&self) -> bool {
        matches!(self.kind, TraitKind::Slot | TraitKind::Const)
    }
}

#[derive(Debug, Clone)]
pub struct MethodBody {
    pub method: u32,
    pub max_stack: u32,
    pub local_count: u32,
    pub init_scope_depth: u32,
    pub max_scope_depth: u32,
    pub code_length: u32,
    pub code: Vec<u8>,
    pub exceptions: Vec<ExceptionInfo>,
    pub traits: Vec<Trait>,
}

#[derive(Debug, Clone)]
pub struct ExceptionInfo {
    pub from: u32,
    pub to: u32,
    pub target: u32,
    pub exc_type: u32,
    pub var_name: u32,
}
