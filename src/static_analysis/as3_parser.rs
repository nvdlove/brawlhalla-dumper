//! AS3 source-file parser.
//!
//! Ported from `stratum-main/src/bot/dumper/swf_source/parser.rs`.
//! Adapted: removed Stratum coupling, standalone crate paths.

use regex::Regex;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassSource {
    pub qname: String,
    pub super_qname: Option<String>,
    pub implements: Vec<String>,
    pub class_line: usize,
    pub fields: Vec<FieldSource>,
    pub methods: Vec<MethodSource>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSource {
    pub name: String,
    pub type_name: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodSource {
    pub name: String,
    pub line: usize,
}

#[derive(Debug)]
pub enum ParseError {
    #[allow(dead_code)]
    Io(std::io::Error),
    Regex(regex::Error),
    NoClassFound,
    InvariantViolation(&'static str),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Io(e) => write!(f, "io error: {e}"),
            ParseError::Regex(e) => write!(f, "regex error: {e}"),
            ParseError::NoClassFound => write!(f, "no `public class` declaration found"),
            ParseError::InvariantViolation(msg) => write!(f, "parse invariant violated: {msg}"),
        }
    }
}
impl std::error::Error for ParseError {}

impl From<regex::Error> for ParseError {
    fn from(e: regex::Error) -> Self {
        ParseError::Regex(e)
    }
}

#[allow(dead_code)]
pub fn parse_as3_file(path: &Path) -> Result<ClassSource, ParseError> {
    let body = std::fs::read_to_string(path).map_err(ParseError::Io)?;
    parse_as3_source(&body)
}

pub fn parse_as3_source(body: &str) -> Result<ClassSource, ParseError> {
    let class_re = Regex::new(
        r"public\s+(?:final\s+|dynamic\s+)?class\s+(\S+?)(?:\s+extends\s+(\S+?))?(?:\s+implements\s+([^{]+?))?\s*\{",
    )?;

    let class_cap = class_re.captures(body).ok_or(ParseError::NoClassFound)?;
    let qname = class_cap
        .get(1)
        .ok_or(ParseError::InvariantViolation(
            "class regex group 1 (name) is required",
        ))?
        .as_str()
        .to_string();
    let super_qname = class_cap.get(2).map(|m| m.as_str().to_string());
    let implements = class_cap
        .get(3)
        .map(|m| {
            m.as_str()
                .split(',')
                .map(|s| s.trim().to_string())
                .collect()
        })
        .unwrap_or_default();
    let class_line = byte_offset_to_line(
        body,
        class_cap
            .get(0)
            .ok_or(ParseError::InvariantViolation(
                "class regex group 0 required",
            ))?
            .start(),
    );

    let header_end = class_cap
        .get(0)
        .ok_or(ParseError::InvariantViolation(
            "class regex group 0 required",
        ))?
        .end();
    let body_end = match find_matching_close_brace(body, header_end) {
        Some(idx) => idx,
        None => body.len(),
    };
    let class_body = &body[header_end..body_end];

    let field_re = Regex::new(
        r"(?:public|protected|private)\s+var\s+(\S+?)\s*:\s*([^;=\s][^;=]*?)\s*(?:;|=)",
    )?;
    let static_var_re = Regex::new(r"(?:public|protected|private)\s+static\s+var\s")?;
    let method_re =
        Regex::new(r"(?:public|protected|private)\s+function\s+(?:(get|set)\s+)?(\S+?)\s*\(")?;
    let static_method_re = Regex::new(r"(?:public|protected|private)\s+static\s+function\s")?;

    let mut fields = Vec::new();
    for cap in field_re.captures_iter(class_body) {
        let whole_match = cap.get(0).ok_or(ParseError::InvariantViolation(
            "field regex group 0 required",
        ))?;
        let absolute_start = header_end + whole_match.start();
        let line_start = body[..absolute_start]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let line_text = &body[line_start..absolute_start + whole_match.len()];
        if static_var_re.is_match(line_text) {
            continue;
        }
        let name = cap
            .get(1)
            .ok_or(ParseError::InvariantViolation(
                "field regex group 1 required",
            ))?
            .as_str()
            .to_string();
        let type_name = cap
            .get(2)
            .ok_or(ParseError::InvariantViolation(
                "field regex group 2 required",
            ))?
            .as_str()
            .trim()
            .to_string();
        let line = byte_offset_to_line(body, absolute_start);
        fields.push(FieldSource {
            name,
            type_name,
            line,
        });
    }

    let mut methods = Vec::new();
    for cap in method_re.captures_iter(class_body) {
        let whole_match = cap.get(0).ok_or(ParseError::InvariantViolation(
            "method regex group 0 required",
        ))?;
        let absolute_start = header_end + whole_match.start();
        let line_start = body[..absolute_start]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let line_text = &body[line_start..absolute_start + whole_match.len()];
        if static_method_re.is_match(line_text) {
            continue;
        }
        let accessor = cap.get(1).map(|m| m.as_str());
        let raw_name = cap
            .get(2)
            .ok_or(ParseError::InvariantViolation(
                "method regex group 2 required",
            ))?
            .as_str();
        let name = match accessor {
            Some(kw) => format!("{kw} {raw_name}"),
            None => raw_name.to_string(),
        };
        let line = byte_offset_to_line(body, absolute_start);
        methods.push(MethodSource { name, line });
    }

    Ok(ClassSource {
        qname,
        super_qname,
        implements,
        class_line,
        fields,
        methods,
    })
}

fn byte_offset_to_line(body: &str, byte_offset: usize) -> usize {
    body[..byte_offset].bytes().filter(|&b| b == b'\n').count() + 1
}

fn find_matching_close_brace(body: &str, start: usize) -> Option<usize> {
    let bytes = body.as_bytes();
    let mut depth = 1i32;
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_class() -> Result<(), ParseError> {
        let src = "package { public class Foo { } }";
        let cs = parse_as3_source(src)?;
        assert_eq!(cs.qname, "Foo");
        assert_eq!(cs.super_qname, None);
        assert!(cs.implements.is_empty());
        Ok(())
    }

    #[test]
    fn parses_class_with_extends() -> Result<(), ParseError> {
        let src = "package { public class Foo extends Bar { } }";
        let cs = parse_as3_source(src)?;
        assert_eq!(cs.qname, "Foo");
        assert_eq!(cs.super_qname.as_deref(), Some("Bar"));
        Ok(())
    }

    #[test]
    fn parses_class_with_implements() -> Result<(), ParseError> {
        let src = "package { public class Foo implements IFoo, IBar { } }";
        let cs = parse_as3_source(src)?;
        assert_eq!(cs.implements, vec!["IFoo", "IBar"]);
        Ok(())
    }

    #[test]
    fn parses_obfuscated_class_name() -> Result<(), ParseError> {
        let src = "package { public class \u{00a7}_-6N\u{00a7} { } }";
        let cs = parse_as3_source(src)?;
        assert_eq!(cs.qname, "\u{00a7}_-6N\u{00a7}");
        Ok(())
    }

    #[test]
    fn extracts_instance_fields_skipping_statics() -> Result<(), ParseError> {
        let src = "package {
    public class Foo {
        public static var ignored:int;
        public var a:Boolean;
        public var b:String;
        public var c:Vector.<Int>;
    }
}";
        let cs = parse_as3_source(src)?;
        let names: Vec<&str> = cs.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["a", "b", "c"]);
        Ok(())
    }

    #[test]
    fn no_class_returns_error() {
        let src = "package { import flash.utils.ByteArray; }";
        assert!(matches!(
            parse_as3_source(src),
            Err(ParseError::NoClassFound)
        ));
    }

    #[test]
    fn methods_excluding_static_are_extracted() -> Result<(), ParseError> {
        let src = "package {
    public class Foo {
        public function bar() {}
        public static function baz() {}
        public function get prop() { return 1; }
    }
}";
        let cs = parse_as3_source(src)?;
        let names: Vec<&str> = cs.methods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, vec!["bar", "get prop"]);
        Ok(())
    }

    #[test]
    fn fields_in_inner_classes_are_excluded() -> Result<(), ParseError> {
        let src = "package { public class Outer { public var a:Boolean; } }\nclass Inner { public var inner_field:int; }";
        let cs = parse_as3_source(src)?;
        assert_eq!(cs.fields.len(), 1);
        assert_eq!(cs.fields[0].name, "a");
        Ok(())
    }
}
