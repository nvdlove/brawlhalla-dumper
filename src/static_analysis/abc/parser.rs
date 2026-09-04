//! ABC file parsing: version header, constant pools, methods, metadata,
//! instance/class/script info, and method bodies — all strictly bounded.

use super::constant_pool::parse_constant_pools;
use super::error::AbcError;
use super::model::{
    AbcFile, ClassInfo, ExceptionInfo, InstanceInfo, MetadataInfo, MethodBody, MethodInfo,
    ScriptInfo,
};
use super::reader::Reader;
use super::traits::parse_traits;

pub const MAX_METHODS: usize = 1 << 20;
pub const MAX_CLASSES: usize = 1 << 20;
pub const MAX_METADATA: usize = 1 << 20;
pub const MAX_SCRIPTS: usize = 1 << 20;
pub const MAX_BODIES: usize = 1 << 20;
pub const MAX_CODE_LENGTH: usize = 1 << 26;
pub const MAX_EXCEPTIONS: usize = 1 << 16;

/// Supported ABC major versions. Minor versions are informational.
pub const SUPPORTED_MAJOR_VERSIONS: &[u16] = &[46, 47];

/// Fill the block index into UnknownMultinameKind errors raised while
/// parsing the multiname pool (the pool parser does not know its block).
fn annotate_block(e: AbcError, block: usize) -> AbcError {
    match e {
        AbcError::UnknownMultinameKind {
            offset,
            kind,
            index,
            block: 0,
        } => AbcError::UnknownMultinameKind {
            offset,
            kind,
            index,
            block,
        },
        other => other,
    }
}

/// Parse a complete ABC block using standards-strict U30 encodings.
pub fn parse_abc(data: &[u8], block_index: usize) -> Result<AbcFile, AbcError> {
    parse_abc_impl(data, block_index, false)
}

/// Parse an ABC block using the AIR runtime's compatibility behavior for
/// overlong U30 encodings. All normal bounds and 30-bit limits remain active.
pub fn parse_abc_runtime_compatible(data: &[u8], block_index: usize) -> Result<AbcFile, AbcError> {
    parse_abc_impl(data, block_index, true)
}

fn parse_abc_impl(
    data: &[u8],
    block_index: usize,
    allow_overlong_u30: bool,
) -> Result<AbcFile, AbcError> {
    let mut r = Reader::new(data, "abc header");
    r.set_allow_overlong_u30(allow_overlong_u30);
    let minor_version = r.read_u16_le()?;
    let major_version = r.read_u16_le()?;
    if !SUPPORTED_MAJOR_VERSIONS.contains(&major_version) {
        return Err(AbcError::UnsupportedVersion {
            offset: 2,
            major: major_version,
            minor: minor_version,
        });
    }

    r.set_context("abc constant pool");
    let constant_pool = parse_constant_pools(&mut r).map_err(|e| annotate_block(e, block_index))?;

    r.set_context("abc methods");
    let method_count = r.read_u30()?;
    if method_count as usize > MAX_METHODS {
        return Err(AbcError::ResourceLimit {
            what: "method count",
            limit: MAX_METHODS,
        });
    }
    let mut methods = Vec::with_capacity(method_count as usize);
    for _ in 0..method_count {
        methods.push(parse_method(&mut r)?);
    }

    r.set_context("abc metadata");
    let metadata_count = r.read_u30()?;
    if metadata_count as usize > MAX_METADATA {
        return Err(AbcError::ResourceLimit {
            what: "metadata count",
            limit: MAX_METADATA,
        });
    }
    let mut metadata = Vec::with_capacity(metadata_count as usize);
    for _ in 0..metadata_count {
        let name = r.read_u30()?;
        let item_count = r.read_u30()?;
        if item_count as usize > MAX_METADATA {
            return Err(AbcError::ResourceLimit {
                what: "metadata item count",
                limit: MAX_METADATA,
            });
        }
        let mut items = Vec::with_capacity(item_count as usize);
        for _ in 0..item_count {
            let key = r.read_u30()?;
            let value = r.read_u30()?;
            items.push((key, value));
        }
        metadata.push(MetadataInfo { name, items });
    }

    r.set_context("abc instances");
    let class_count = r.read_u30()?;
    if class_count as usize > MAX_CLASSES {
        return Err(AbcError::ResourceLimit {
            what: "class count",
            limit: MAX_CLASSES,
        });
    }
    let mut instances = Vec::with_capacity(class_count as usize);
    for _ in 0..class_count {
        instances.push(parse_instance(&mut r, methods.len())?);
    }

    r.set_context("abc classes");
    let mut classes = Vec::with_capacity(class_count as usize);
    for _ in 0..class_count {
        let cinit = r.read_u30()?;
        if cinit as usize >= methods.len() {
            return Err(AbcError::InvalidMethodIndex {
                offset: r.position(),
                index: cinit,
                count: methods.len(),
            });
        }
        let trait_count = r.read_u30()?;
        let traits = parse_traits(&mut r, trait_count, 0)?;
        classes.push(ClassInfo { cinit, traits });
    }
    if instances.len() != classes.len() {
        return Err(AbcError::ClassCountMismatch {
            instances: instances.len(),
            classes: classes.len(),
        });
    }

    r.set_context("abc scripts");
    let script_count = r.read_u30()?;
    if script_count as usize > MAX_SCRIPTS {
        return Err(AbcError::ResourceLimit {
            what: "script count",
            limit: MAX_SCRIPTS,
        });
    }
    let mut scripts = Vec::with_capacity(script_count as usize);
    for _ in 0..script_count {
        let init = r.read_u30()?;
        if init as usize >= methods.len() {
            return Err(AbcError::InvalidMethodIndex {
                offset: r.position(),
                index: init,
                count: methods.len(),
            });
        }
        let trait_count = r.read_u30()?;
        let traits = parse_traits(&mut r, trait_count, 0)?;
        scripts.push(ScriptInfo { init, traits });
    }

    r.set_context("abc method bodies");
    let body_count = r.read_u30()?;
    if body_count as usize > MAX_BODIES {
        return Err(AbcError::ResourceLimit {
            what: "method body count",
            limit: MAX_BODIES,
        });
    }
    let mut method_bodies = Vec::with_capacity(body_count as usize);
    for _ in 0..body_count {
        method_bodies.push(parse_method_body(&mut r, methods.len())?);
    }

    // The ABC file is fully consumed when the body section ends.
    if r.remaining() > 0 {
        return Err(AbcError::TrailingBytes {
            offset: r.position(),
            remaining: r.remaining(),
        });
    }

    Ok(AbcFile {
        minor_version,
        major_version,
        constant_pool,
        methods,
        metadata,
        instances,
        classes,
        scripts,
        method_bodies,
    })
}

fn parse_method(r: &mut Reader<'_>) -> Result<MethodInfo, AbcError> {
    let param_count = r.read_u30()?;
    if param_count as usize > MAX_METHODS {
        return Err(AbcError::ResourceLimit {
            what: "param count",
            limit: MAX_METHODS,
        });
    }
    let return_type = r.read_u30()?;
    let mut param_types = Vec::with_capacity(param_count as usize);
    for _ in 0..param_count {
        param_types.push(r.read_u30()?);
    }
    let name = r.read_u30()?;
    let flags = r.read_u8()?;
    let mut optional = Vec::new();
    if flags & MethodInfo::HAS_OPTIONAL != 0 {
        let opt_count = r.read_u30()?;
        if opt_count as usize > MAX_METHODS {
            return Err(AbcError::ResourceLimit {
                what: "optional param count",
                limit: MAX_METHODS,
            });
        }
        for _ in 0..opt_count {
            let value_index = r.read_u30()?;
            let value_kind = r.read_u8()?;
            optional.push(super::model::OptionParam {
                value_index,
                value_kind,
            });
        }
    }
    let mut param_names = Vec::new();
    if flags & MethodInfo::HAS_PARAM_NAMES != 0 {
        for _ in 0..param_count {
            param_names.push(r.read_u30()?);
        }
    }
    Ok(MethodInfo {
        param_count,
        return_type,
        param_types,
        name,
        flags,
        optional,
        param_names,
    })
}

fn parse_instance(r: &mut Reader<'_>, method_count: usize) -> Result<InstanceInfo, AbcError> {
    let name = r.read_u30()?;
    let super_name = r.read_u30()?;
    let flags = r.read_u8()?;
    let protected_ns = if flags & InstanceInfo::CLASS_PROTECTED_NS != 0 {
        Some(r.read_u30()?)
    } else {
        None
    };
    let interface_count = r.read_u30()?;
    if interface_count as usize > MAX_CLASSES {
        return Err(AbcError::ResourceLimit {
            what: "interface count",
            limit: MAX_CLASSES,
        });
    }
    let mut interfaces = Vec::with_capacity(interface_count as usize);
    for _ in 0..interface_count {
        interfaces.push(r.read_u30()?);
    }
    let iinit = r.read_u30()?;
    if iinit as usize >= method_count {
        return Err(AbcError::InvalidMethodIndex {
            offset: r.position(),
            index: iinit,
            count: method_count,
        });
    }
    let trait_count = r.read_u30()?;
    let traits = parse_traits(r, trait_count, 0)?;
    Ok(InstanceInfo {
        name,
        super_name,
        flags,
        protected_ns,
        interfaces,
        iinit,
        traits,
    })
}

fn parse_method_body(r: &mut Reader<'_>, method_count: usize) -> Result<MethodBody, AbcError> {
    let method = r.read_u30()?;
    if method as usize >= method_count {
        return Err(AbcError::InvalidMethodIndex {
            offset: r.position(),
            index: method,
            count: method_count,
        });
    }
    let max_stack = r.read_u30()?;
    let local_count = r.read_u30()?;
    let init_scope_depth = r.read_u30()?;
    let max_scope_depth = r.read_u30()?;
    let code_length = r.read_u30()?;
    if code_length as usize > MAX_CODE_LENGTH {
        return Err(AbcError::ResourceLimit {
            what: "method body code length",
            limit: MAX_CODE_LENGTH,
        });
    }
    let code = r.read_bytes(code_length as usize)?.to_vec();
    let exception_count = r.read_u30()?;
    if exception_count as usize > MAX_EXCEPTIONS {
        return Err(AbcError::ResourceLimit {
            what: "exception count",
            limit: MAX_EXCEPTIONS,
        });
    }
    let mut exceptions = Vec::with_capacity(exception_count as usize);
    for _ in 0..exception_count {
        exceptions.push(ExceptionInfo {
            from: r.read_u30()?,
            to: r.read_u30()?,
            target: r.read_u30()?,
            exc_type: r.read_u30()?,
            var_name: r.read_u30()?,
        });
    }
    let trait_count = r.read_u30()?;
    let traits = parse_traits(r, trait_count, 0)?;
    Ok(MethodBody {
        method,
        max_stack,
        local_count,
        init_scope_depth,
        max_scope_depth,
        code_length,
        code,
        exceptions,
        traits,
    })
}
