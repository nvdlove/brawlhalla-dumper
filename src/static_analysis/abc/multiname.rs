//! Multiname decoding.
//!
//! Supported kinds: QName (0x07), QNameA (0x0D), RTQName (0x0F), RTQNameA
//! (0x10), RTQNameL (0x11), RTQNameLA (0x12), Multiname (0x09), MultinameA
//! (0x0E), MultinameL (0x1B), MultinameLA (0x1C), TypeName (0x1D).
//!
//! Unknown kinds return a structured error carrying kind, index, and offset.

use super::error::AbcError;
use super::model::Multiname;
use super::reader::Reader;

pub const MAX_TYPENAME_PARAMS: usize = 1 << 16;

/// Parse a single multiname. `index` is the multiname pool index (>= 1).
pub fn parse_multiname(r: &mut Reader<'_>, index: u32) -> Result<Multiname, AbcError> {
    let offset = r.position();
    let kind = r.read_u8()?;
    let result = match kind {
        0x07 => Multiname::QName {
            ns: r.read_u30()?,
            name: r.read_u30()?,
        },
        0x0D => Multiname::QNameA {
            ns: r.read_u30()?,
            name: r.read_u30()?,
        },
        0x0F => Multiname::RTQName {
            name: r.read_u30()?,
        },
        0x10 => Multiname::RTQNameA {
            name: r.read_u30()?,
        },
        0x11 => Multiname::RTQNameL,
        0x12 => Multiname::RTQNameLA,
        0x09 => Multiname::MultinameN {
            name: r.read_u30()?,
            ns_set: r.read_u30()?,
        },
        0x0E => Multiname::MultinameNA {
            name: r.read_u30()?,
            ns_set: r.read_u30()?,
        },
        0x1B => Multiname::MultinameL {
            ns_set: r.read_u30()?,
        },
        0x1C => Multiname::MultinameLA {
            ns_set: r.read_u30()?,
        },
        0x1D => {
            let qname = r.read_u30()?;
            let param_count = r.read_u30()?;
            if param_count as usize > MAX_TYPENAME_PARAMS {
                return Err(AbcError::ResourceLimit {
                    what: "typename parameters",
                    limit: MAX_TYPENAME_PARAMS,
                });
            }
            let mut params = Vec::with_capacity(param_count as usize);
            for _ in 0..param_count {
                params.push(r.read_u30()?);
            }
            Multiname::TypeName { qname, params }
        }
        other => {
            return Err(AbcError::UnknownMultinameKind {
                offset,
                kind: other,
                index,
                block: 0, // filled in by the parser wrapper when known
            });
        }
    };
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(mn: &Multiname) -> Vec<u8> {
        let mut out = Vec::new();
        let push = |out: &mut Vec<u8>, v: u32| {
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
        };
        match mn {
            Multiname::QName { ns, name } => {
                out.push(0x07);
                push(&mut out, *ns);
                push(&mut out, *name);
            }
            Multiname::MultinameN { name, ns_set } => {
                out.push(0x09);
                push(&mut out, *name);
                push(&mut out, *ns_set);
            }
            Multiname::RTQNameL => out.push(0x11),
            Multiname::TypeName { qname, params } => {
                out.push(0x1D);
                push(&mut out, *qname);
                push(&mut out, params.len() as u32);
                for p in params {
                    push(&mut out, *p);
                }
            }
            other => panic!("uncovered encode kind {:?}", other.kind_byte()),
        };
        out
    }

    #[test]
    fn parses_qname() {
        let bytes = encode(&Multiname::QName { ns: 1, name: 5 });
        let mut r = Reader::new(&bytes, "test");
        let mn = parse_multiname(&mut r, 3).unwrap();
        assert_eq!(mn, Multiname::QName { ns: 1, name: 5 });
    }

    #[test]
    fn parses_typename_with_params() {
        let mn = Multiname::TypeName {
            qname: 1,
            params: vec![3, 4],
        };
        let bytes = encode(&mn);
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(parse_multiname(&mut r, 7).unwrap(), mn);
    }

    #[test]
    fn parses_multiname_n_and_rtqname_l() {
        let bytes = encode(&Multiname::MultinameN { name: 2, ns_set: 1 });
        let mut r = Reader::new(&bytes, "test");
        assert_eq!(
            parse_multiname(&mut r, 4).unwrap(),
            Multiname::MultinameN { name: 2, ns_set: 1 }
        );
        let mut r = Reader::new(&[0x11], "test");
        assert_eq!(parse_multiname(&mut r, 5).unwrap(), Multiname::RTQNameL);
    }

    #[test]
    fn unknown_kind_is_structured_error() {
        // Advance past a leading byte so the offending kind byte sits at
        // offset 1, proving the error carries the true byte offset.
        let mut r = Reader::new(&[0xAA, 0x1E], "test");
        r.read_u8().unwrap();
        let err = parse_multiname(&mut r, 9).unwrap_err();
        match err {
            AbcError::UnknownMultinameKind {
                kind,
                index,
                offset,
                ..
            } => {
                assert_eq!(kind, 0x1E);
                assert_eq!(index, 9);
                assert_eq!(offset, 1);
            }
            other => panic!("unexpected error {other:?}"),
        }
    }

    #[test]
    fn truncated_typename_is_eof() {
        let mut r = Reader::new(&[0x1D, 0x01, 0x05, 0x01], "test"); // 5 params but only 1 given
        let err = parse_multiname(&mut r, 10).unwrap_err();
        assert!(matches!(err, AbcError::UnexpectedEof { .. }));
    }
}
