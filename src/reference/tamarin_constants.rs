//! Parse generated Tamarin constant definitions from the donor Rust file.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TamarinRef {
    pub constants_parsed: usize,
    pub constants_categorized: usize,
    pub constants_unknown: usize,
    pub constants: Vec<TamarinConstant>,
    pub parse_warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TamarinConstant {
    pub symbol: String,
    pub value: usize,
    pub hex: String,
    pub category: String,
    pub source_line: usize,
    pub comment: String,
    pub status: String,
}

pub fn parse_tamarin_constants(path: &Path) -> Result<TamarinRef, crate::error::DumperError> {
    let raw = std::fs::read_to_string(path)?;
    let mut constants = Vec::new();
    let mut warnings = Vec::new();
    let prev_comment = String::new();

    // Match `pub const SYMBOL: usize = VALUE;` with optional preceding doc comment
    let const_re = regex::Regex::new(
        r"(?m)(?:^\s*///\s*(.*?)\s*$\n)?^\s*pub\s+const\s+(\w+)\s*:\s*usize\s*=\s*(0x[0-9A-Fa-f]+|\d+)\s*;"
    ).unwrap();

    for (line_num, cap) in const_re.captures_iter(&raw).enumerate() {
        let comment = cap
            .get(1)
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        let symbol = cap.get(2).unwrap().as_str().to_string();
        let val_str = cap.get(3).unwrap().as_str();
        let value = if val_str.starts_with("0x") || val_str.starts_with("0X") {
            usize::from_str_radix(
                val_str.trim_start_matches("0x").trim_start_matches("0X"),
                16,
            )
            .unwrap_or(0)
        } else {
            val_str.parse::<usize>().unwrap_or(0)
        };
        let hex = format!("0x{:X}", value);

        let category = classify_constant(&symbol, &comment);
        if category == "unknown_numeric_constant" {
            warnings.push(format!(
                "line {}: uncategorized constant {}",
                line_num + 1,
                symbol
            ));
        }

        constants.push(TamarinConstant {
            symbol,
            value,
            hex,
            category,
            source_line: line_num + 1,
            comment,
            status: "reference_only".into(),
        });
    }

    // Also parse prev_comment + const pattern
    let _ = prev_comment;

    let categorized = constants
        .iter()
        .filter(|c| c.category != "unknown_numeric_constant")
        .count();
    let unknown = constants.len().saturating_sub(categorized);

    Ok(TamarinRef {
        constants_parsed: constants.len(),
        constants_categorized: categorized,
        constants_unknown: unknown,
        constants,
        parse_warnings: warnings,
    })
}

fn classify_constant(symbol: &str, comment: &str) -> String {
    let sym = symbol.to_lowercase();
    let comm = comment.to_lowercase();

    if sym.contains("size") || sym.contains("sizeof") || sym.contains("length") {
        return "structure_size".into();
    }
    if sym.contains("offset")
        || sym.contains("_off_")
        || sym.contains("_ofs_")
        || comm.contains("offset")
    {
        // Distinguish object_field_offset vs module_rva
        if sym.contains("rva")
            || sym.contains("_addr")
            || comm.contains("rva")
            || comm.contains("address")
        {
            return "module_rva".into();
        }
        return "object_field_offset".into();
    }
    if sym.contains("rva")
        || sym.contains("_addr")
        || sym.contains("ptr")
        || sym.contains("address")
    {
        return "module_rva".into();
    }
    if sym.contains("vtable") || sym.contains("vftable") {
        if sym.contains("slot") || sym.contains("_idx") {
            return "vtable_slot".into();
        }
        return "vtable_rva".into();
    }
    if sym.contains("slot") || sym.contains("_idx") || sym.contains("abc_") {
        return "abc_slot_id".into();
    }
    if sym.contains("stride") || sym.contains("stride") {
        return "array_stride".into();
    }
    if sym.contains("disp") || sym.contains("jmp") || sym.contains("call") {
        return "instruction_displacement".into();
    }
    "unknown_numeric_constant".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_constants_from_rust_source() {
        let src = r#"
/// Size of ScriptObject header
pub const SCRIPT_OBJECT_HEADER_SIZE: usize = 0x20;
/// Offset to the damage field
pub const DAMAGE_OFFSET: usize = 0x5D8;
/// RVA of AvmCore::atomToScriptObject
pub const ATOM_TO_SO_RVA: usize = 0x1A2B3C;
pub const UNKNOWN_VALUE: usize = 42;
"#;
        let tmp = std::env::temp_dir().join("test_tamarin_consts.rs");
        std::fs::write(&tmp, src).unwrap();
        let result = parse_tamarin_constants(&tmp).unwrap();
        assert_eq!(result.constants_parsed, 4);
        assert!(result.constants_categorized >= 3);
        let sizes: Vec<_> = result
            .constants
            .iter()
            .filter(|c| c.category == "structure_size")
            .collect();
        assert_eq!(
            sizes.len(),
            1,
            "SCRIPT_OBJECT_HEADER_SIZE should be structure_size"
        );
        let offsets: Vec<_> = result
            .constants
            .iter()
            .filter(|c| c.category == "object_field_offset")
            .collect();
        assert_eq!(
            offsets.len(),
            1,
            "DAMAGE_OFFSET should be object_field_offset"
        );
        let rvas: Vec<_> = result
            .constants
            .iter()
            .filter(|c| c.category == "module_rva")
            .collect();
        assert_eq!(rvas.len(), 1, "ATOM_TO_SO_RVA should be module_rva");
    }

    #[test]
    fn empty_file_returns_zero() {
        let tmp = std::env::temp_dir().join("test_empty_tamarin.rs");
        std::fs::write(&tmp, "// nothing here\n").unwrap();
        let result = parse_tamarin_constants(&tmp).unwrap();
        assert_eq!(result.constants_parsed, 0);
    }
}
