//! Deterministic build identity for a PE target binary.
//!
//! Contract: given the raw bytes of a PE file (or a path to one), produce a
//! [`BuildIdentity`] whose `build_id` string is a pure function of the file
//! contents — same file, same id, on any machine, forever:
//!
//! ```text
//! brawlhalla-<arch>-<pe_timestamp_hex>-<sha256_first12>
//! e.g. brawlhalla-x64-6566aaaa-0123abcdef45
//! ```
//!
//! This module intentionally parses only *header-level* PE structure (DOS
//! header, NT signature, COFF header, optional header magic + image base +
//! entry RVA, and the section table). Full PE intelligence (imports,
//! exports, relocations, rich metadata) is the `pe` module's job.
//!
//! Pure functions operate on byte slices; `identify_path` is the only
//! filesystem-touching entry point. No network, no process access.

use crate::error::BhError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

const DOS_MAGIC: &[u8; 2] = b"MZ";
const NT_MAGIC: &[u8; 4] = b"PE\0\0";
const E_LFANEW_OFFSET: usize = 0x3C;
const COFF_HEADER_LEN: usize = 20;
const OPTIONAL_MAGIC_PE32: u16 = 0x10B;
const OPTIONAL_MAGIC_PE32_PLUS: u16 = 0x20B;
const SECTION_HEADER_LEN: usize = 40;
/// Sanity cap so a corrupt section count cannot drive a huge loop.
const MAX_SECTIONS: usize = 96;

const MACHINE_X86: u16 = 0x014C;
const MACHINE_X64: u16 = 0x8664;
const MACHINE_ARM64: u16 = 0xAA64;

/// Minimal per-section summary (header-level only).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SectionSummary {
    pub name: String,
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub raw_size: u32,
    pub characteristics: u32,
}

/// Header-level PE facts needed for build identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PeHeaders {
    /// Raw COFF `Machine` value (e.g. 0x8664 for x64).
    pub machine: u16,
    /// Normalized architecture token used in the build id (`x64`, ...).
    pub arch: String,
    /// COFF `TimeDateStamp`.
    pub pe_timestamp: u32,
    /// Optional-header `ImageBase` (u32 for PE32, u64 for PE32+).
    pub image_base: u64,
    /// Optional-header `AddressOfEntryPoint` (RVA).
    pub entry_rva: u32,
    /// True when the optional header magic is PE32+ (0x20B).
    pub pe32_plus: bool,
    pub sections: Vec<SectionSummary>,
}

/// Deterministic identity of one target binary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuildIdentity {
    /// Path as supplied by the caller (display form; not part of the id).
    pub path: String,
    /// Bare file name (not part of the id).
    pub filename: String,
    /// File size in bytes.
    pub size: u64,
    /// Lowercase hex SHA-256 of the full file contents.
    pub sha256: String,
    /// Raw COFF machine value.
    pub machine: u16,
    /// Normalized architecture token.
    pub arch: String,
    /// COFF `TimeDateStamp` (raw value).
    pub pe_timestamp: u32,
    pub image_base: u64,
    pub entry_rva: u32,
    pub sections: Vec<SectionSummary>,
    /// The deterministic id: `brawlhalla-<arch>-<ts_hex>-<sha12>`.
    pub build_id: String,
}

fn read_u16(bytes: &[u8], off: usize, what: &str) -> Result<u16, BhError> {
    let s = bytes
        .get(off..off + 2)
        .ok_or_else(|| BhError::Parse(format!("truncated PE: {what} at offset 0x{off:x}")))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(bytes: &[u8], off: usize, what: &str) -> Result<u32, BhError> {
    let s = bytes
        .get(off..off + 4)
        .ok_or_else(|| BhError::Parse(format!("truncated PE: {what} at offset 0x{off:x}")))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u64(bytes: &[u8], off: usize, what: &str) -> Result<u64, BhError> {
    let s = bytes
        .get(off..off + 8)
        .ok_or_else(|| BhError::Parse(format!("truncated PE: {what} at offset 0x{off:x}")))?;
    Ok(u64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

/// Normalize a COFF machine value to the architecture token used in ids.
pub fn arch_token(machine: u16) -> String {
    match machine {
        MACHINE_X64 => "x64".to_string(),
        MACHINE_X86 => "x86".to_string(),
        MACHINE_ARM64 => "arm64".to_string(),
        other => format!("m{other:04x}"),
    }
}

/// Build the deterministic id string from already-computed parts.
///
/// Pure and total: `pe_timestamp` renders as 8 lowercase hex digits and the
/// SHA-256 contributes its first 12 lowercase hex characters.
pub fn build_id_string(arch: &str, pe_timestamp: u32, sha256: &str) -> String {
    let short: String = sha256.chars().take(12).collect();
    format!("brawlhalla-{arch}-{pe_timestamp:08x}-{short}")
}

/// SHA-256 of a byte slice as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Parse the header-level PE structure out of a byte slice.
///
/// Errors are `BhError::Parse` with a precise truncation/format detail.
pub fn parse_pe_headers(bytes: &[u8]) -> Result<PeHeaders, BhError> {
    if bytes.len() < E_LFANEW_OFFSET + 4 {
        return Err(BhError::Parse(format!(
            "not a PE: file is {} bytes, smaller than the DOS header",
            bytes.len()
        )));
    }
    if &bytes[0..2] != DOS_MAGIC {
        return Err(BhError::Parse("not a PE: missing MZ magic".into()));
    }
    let pe_off = read_u32(bytes, E_LFANEW_OFFSET, "e_lfanew")? as usize;
    let sig = bytes
        .get(pe_off..pe_off + 4)
        .ok_or_else(|| BhError::Parse(format!("truncated PE: NT signature at 0x{pe_off:x}")))?;
    if sig != NT_MAGIC {
        return Err(BhError::Parse(format!(
            "not a PE: bad NT signature at 0x{pe_off:x}"
        )));
    }
    let coff = pe_off + 4;
    let machine = read_u16(bytes, coff, "COFF machine")?;
    let num_sections = read_u16(bytes, coff + 2, "COFF section count")? as usize;
    let pe_timestamp = read_u32(bytes, coff + 4, "COFF timestamp")?;
    let size_optional = read_u16(bytes, coff + 16, "COFF optional header size")? as usize;
    if num_sections > MAX_SECTIONS {
        return Err(BhError::Parse(format!(
            "implausible PE section count {num_sections} (cap {MAX_SECTIONS})"
        )));
    }

    let opt = coff + COFF_HEADER_LEN;
    let magic = read_u16(bytes, opt, "optional header magic")?;
    let (pe32_plus, image_base) = match magic {
        OPTIONAL_MAGIC_PE32 => (false, read_u32(bytes, opt + 28, "PE32 image base")? as u64),
        OPTIONAL_MAGIC_PE32_PLUS => (true, read_u64(bytes, opt + 24, "PE32+ image base")?),
        other => {
            return Err(BhError::Parse(format!(
                "unknown optional header magic 0x{other:04x}"
            )))
        }
    };
    let entry_rva = read_u32(bytes, opt + 16, "entry point RVA")?;

    let mut sections = Vec::with_capacity(num_sections);
    let table = opt + size_optional;
    for i in 0..num_sections {
        let s = table + i * SECTION_HEADER_LEN;
        let name_raw = bytes
            .get(s..s + 8)
            .ok_or_else(|| BhError::Parse(format!("truncated PE: section {i} name at 0x{s:x}")))?;
        let name = String::from_utf8_lossy(name_raw)
            .trim_end_matches('\0')
            .to_string();
        sections.push(SectionSummary {
            name,
            virtual_size: read_u32(bytes, s + 8, "section virtual size")?,
            virtual_address: read_u32(bytes, s + 12, "section virtual address")?,
            raw_size: read_u32(bytes, s + 16, "section raw size")?,
            characteristics: read_u32(bytes, s + 36, "section characteristics")?,
        });
    }

    Ok(PeHeaders {
        machine,
        arch: arch_token(machine),
        pe_timestamp,
        image_base,
        entry_rva,
        pe32_plus,
        sections,
    })
}

/// Identify a PE from its bytes. `path` is used for display fields only;
/// the deterministic id depends solely on `bytes`.
pub fn identify_bytes(bytes: &[u8], path: &Path) -> Result<BuildIdentity, BhError> {
    let headers = parse_pe_headers(bytes)?;
    let sha256 = sha256_hex(bytes);
    let build_id = build_id_string(&headers.arch, headers.pe_timestamp, &sha256);
    Ok(BuildIdentity {
        path: path.display().to_string(),
        filename: path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: bytes.len() as u64,
        sha256,
        machine: headers.machine,
        arch: headers.arch,
        pe_timestamp: headers.pe_timestamp,
        image_base: headers.image_base,
        entry_rva: headers.entry_rva,
        sections: headers.sections,
        build_id,
    })
}

/// Identify a PE file on disk (read-only).
pub fn identify_path(path: &Path) -> Result<BuildIdentity, BhError> {
    let bytes = std::fs::read(path)?;
    identify_bytes(&bytes, path)
}

/// CLI arguments for the `fingerprint` subcommand.
///
/// The target PE comes from the global `--input`; `--output` selects an
/// optional JSON artifact destination (envelope-wrapped, atomically
/// written), otherwise the identity is printed to stdout.
#[derive(Debug, Clone, clap::Args)]
pub struct FingerprintArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Run the `fingerprint` subcommand: compute and emit the build identity.
pub fn run_fingerprint(args: &FingerprintArgs) -> Result<(), BhError> {
    let globals = &args.globals;
    let input = globals.input.clone().ok_or_else(|| BhError::InvalidInput {
        reason: "fingerprint requires --input <pe-file>".into(),
    })?;
    let identity = identify_path(&input)?;
    let env = crate::core::envelope::ArtifactEnvelope::new(identity.clone())
        .with_build_id(identity.build_id.clone())
        .with_target_sha256(identity.sha256.clone());

    if let Some(out) = &globals.output {
        crate::core::envelope::write_json_atomic(out, &env, true)?;
        if !globals.quiet {
            println!("fingerprint: {} -> {}", identity.build_id, out.display());
        }
    } else if globals.json {
        println!("{}", serde_json::to_string_pretty(&env)?);
    } else if !globals.quiet {
        println!("{}", identity.build_id);
        println!("  sha256:       {}", identity.sha256);
        println!(
            "  machine:      {} (0x{:04x})",
            identity.arch, identity.machine
        );
        println!("  pe_timestamp: 0x{:08x}", identity.pe_timestamp);
        println!("  image_base:   0x{:x}", identity.image_base);
        println!("  entry_rva:    0x{:x}", identity.entry_rva);
        println!("  sections:     {}", identity.sections.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal well-formed PE32+ image with one `.text` section.
    fn synthetic_pe64() -> Vec<u8> {
        let mut b = vec![0u8; 0x400];
        b[0..2].copy_from_slice(b"MZ");
        b[E_LFANEW_OFFSET..E_LFANEW_OFFSET + 4].copy_from_slice(&0x80u32.to_le_bytes());
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        let coff = 0x84;
        b[coff..coff + 2].copy_from_slice(&MACHINE_X64.to_le_bytes());
        b[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes()); // 1 section
        b[coff + 4..coff + 8].copy_from_slice(&0x6566_AAAAu32.to_le_bytes()); // timestamp
        b[coff + 16..coff + 18].copy_from_slice(&0xF0u16.to_le_bytes()); // size of optional
        let opt = coff + COFF_HEADER_LEN;
        b[opt..opt + 2].copy_from_slice(&OPTIONAL_MAGIC_PE32_PLUS.to_le_bytes());
        b[opt + 16..opt + 20].copy_from_slice(&0x1000u32.to_le_bytes()); // entry RVA
        b[opt + 24..opt + 32].copy_from_slice(&0x1_4000_0000u64.to_le_bytes()); // image base
        let sec = opt + 0xF0;
        b[sec..sec + 5].copy_from_slice(b".text");
        b[sec + 8..sec + 12].copy_from_slice(&0x200u32.to_le_bytes()); // virtual size
        b[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes()); // virtual address
        b[sec + 16..sec + 20].copy_from_slice(&0x200u32.to_le_bytes()); // raw size
        b[sec + 36..sec + 40].copy_from_slice(&0x6000_0020u32.to_le_bytes()); // characteristics
        b
    }

    #[test]
    fn parses_synthetic_pe64_headers() {
        let h = parse_pe_headers(&synthetic_pe64()).unwrap();
        assert_eq!(h.machine, MACHINE_X64);
        assert_eq!(h.arch, "x64");
        assert!(h.pe32_plus);
        assert_eq!(h.pe_timestamp, 0x6566_AAAA);
        assert_eq!(h.image_base, 0x1_4000_0000);
        assert_eq!(h.entry_rva, 0x1000);
        assert_eq!(h.sections.len(), 1);
        assert_eq!(h.sections[0].name, ".text");
        assert_eq!(h.sections[0].virtual_address, 0x1000);
        assert_eq!(h.sections[0].characteristics, 0x6000_0020);
    }

    #[test]
    fn build_id_is_deterministic_and_formatted() {
        let bytes = synthetic_pe64();
        let a = identify_bytes(&bytes, Path::new("Brawlhalla.exe")).unwrap();
        let b = identify_bytes(&bytes, Path::new("copy.exe")).unwrap();
        assert_eq!(a.build_id, b.build_id, "id must not depend on the path");
        let re = regex_lite_id_check(&a.build_id);
        assert!(re, "unexpected id shape: {}", a.build_id);
        assert_eq!(a.sha256.len(), 64);
        assert_eq!(a.size, 0x400);
        assert_eq!(a.filename, "Brawlhalla.exe");
        let expected = build_id_string("x64", 0x6566_AAAA, &a.sha256);
        assert_eq!(a.build_id, expected);
    }

    fn regex_lite_id_check(id: &str) -> bool {
        // brawlhalla-x64-6566aaaa-<12 lowercase hex>
        let parts: Vec<&str> = id.split('-').collect();
        parts.len() == 4
            && parts[0] == "brawlhalla"
            && parts[1] == "x64"
            && parts[2] == "6566aaaa"
            && parts[3].len() == 12
            && parts[3]
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    }

    #[test]
    fn rejects_non_pe_and_truncated_inputs() {
        assert!(parse_pe_headers(&[]).is_err());
        assert!(parse_pe_headers(b"MZ").is_err());
        let mut bad = synthetic_pe64();
        bad[0] = b'N';
        assert!(parse_pe_headers(&bad).is_err());
        let mut bad_sig = synthetic_pe64();
        bad_sig[0x80] = b'X';
        assert!(parse_pe_headers(&bad_sig).is_err());
        let truncated = &synthetic_pe64()[..0x100];
        assert!(parse_pe_headers(truncated).is_err());
    }

    #[test]
    fn rejects_implausible_section_count() {
        let mut b = synthetic_pe64();
        b[0x86..0x88].copy_from_slice(&900u16.to_le_bytes());
        assert!(parse_pe_headers(&b).is_err());
    }

    #[test]
    fn arch_tokens_cover_known_machines() {
        assert_eq!(arch_token(0x8664), "x64");
        assert_eq!(arch_token(0x014C), "x86");
        assert_eq!(arch_token(0xAA64), "arm64");
        assert_eq!(arch_token(0x1234), "m1234");
    }

    #[test]
    fn identifies_real_pe_on_disk() {
        let dir = std::env::temp_dir().join(format!(
            "bh_build_id_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.exe");
        std::fs::write(&p, synthetic_pe64()).unwrap();
        let id = identify_path(&p).unwrap();
        assert_eq!(id.machine, MACHINE_X64);
        assert!(id.build_id.starts_with("brawlhalla-x64-6566aaaa-"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
