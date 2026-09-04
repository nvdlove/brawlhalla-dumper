//! Typed errors for AVM2 ABC parsing.

use std::fmt;

/// Errors produced while parsing an ABC file.
#[allow(dead_code)] // full typed variant set; some variants await future raising sites
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbcError {
    UnexpectedEof {
        offset: usize,
        context: &'static str,
        needed: usize,
        remaining: usize,
    },
    InvalidU30 {
        offset: usize,
        context: &'static str,
        reason: String,
    },
    InvalidPoolIndex {
        offset: usize,
        pool: &'static str,
        index: u32,
        len: usize,
    },
    UnknownNamespaceKind {
        offset: usize,
        kind: u8,
    },
    UnknownMultinameKind {
        offset: usize,
        kind: u8,
        index: u32,
        block: usize,
    },
    InvalidTraitKind {
        offset: usize,
        kind: u8,
    },
    InvalidMethodIndex {
        offset: usize,
        index: u32,
        count: usize,
    },
    ClassCountMismatch {
        instances: usize,
        classes: usize,
    },
    InheritanceCycle {
        class: String,
    },
    ResourceLimit {
        what: &'static str,
        limit: usize,
    },
    UnsupportedVersion {
        offset: usize,
        major: u16,
        minor: u16,
    },
    TrailingBytes {
        offset: usize,
        remaining: usize,
    },
    InvalidUtf8 {
        index: u32,
    },
}

impl fmt::Display for AbcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbcError::UnexpectedEof { offset, context, needed, remaining } => write!(
                f,
                "unexpected eof at 0x{offset:x} in {context}: needed {needed} bytes, {remaining} remaining"
            ),
            AbcError::InvalidU30 { offset, context, reason } => {
                write!(f, "invalid u30 at 0x{offset:x} in {context}: {reason}")
            }
            AbcError::InvalidPoolIndex { offset, pool, index, len } => write!(
                f,
                "invalid {pool} pool index {index} at 0x{offset:x} (pool has {len} entries)"
            ),
            AbcError::UnknownNamespaceKind { offset, kind } => {
                write!(f, "unknown namespace kind {kind} at 0x{offset:x}")
            }
            AbcError::UnknownMultinameKind { offset, kind, index, block } => write!(
                f,
                "unknown multiname kind {kind} at 0x{offset:x} (multiname index {index}, abc block {block})"
            ),
            AbcError::InvalidTraitKind { offset, kind } => {
                write!(f, "invalid trait kind {kind} at 0x{offset:x}")
            }
            AbcError::InvalidMethodIndex { offset, index, count } => write!(
                f,
                "invalid method index {index} at 0x{offset:x} (method count {count})"
            ),
            AbcError::ClassCountMismatch { instances, classes } => write!(
                f,
                "class count mismatch: {instances} instance info records vs {classes} class info records"
            ),
            AbcError::InheritanceCycle { class } => {
                write!(f, "inheritance cycle detected involving {class}")
            }
            AbcError::ResourceLimit { what, limit } => {
                write!(f, "resource limit exceeded for {what}: limit {limit}")
            }
            AbcError::UnsupportedVersion { offset, major, minor } => write!(
                f,
                "unsupported abc version {major}.{minor} at 0x{offset:x}"
            ),
            AbcError::TrailingBytes { offset, remaining } => write!(
                f,
                "trailing bytes after abc end: {remaining} bytes at 0x{offset:x}"
            ),
            AbcError::InvalidUtf8 { index } => {
                write!(f, "invalid utf8 in string pool at index {index}")
            }
        }
    }
}

impl std::error::Error for AbcError {}
