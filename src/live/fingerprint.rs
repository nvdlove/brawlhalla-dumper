//! Runtime fingerprint document model.
//!
//! The fingerprint records process + AIR module identity only — no game
//! objects. All addresses render as fixed-format hex strings.

use crate::live::output::hex64;
use serde_json::{json, Value};

/// Other loaded modules captured at fingerprint time (name/base/size only).
#[derive(Debug, Clone)]
pub struct OtherModule {
    pub name: String,
    pub base: u64,
    pub size: u64,
}

/// Comparison of the on-disk PE vs the loaded executable image.
#[derive(Debug, Clone)]
pub struct LoadedPeValidation {
    pub mz_ok: bool,
    pub pe_ok: bool,
    pub machine_match: bool,
    pub size_of_image_match: bool,
    pub timestamp_match: bool,
    pub discrepancies: Vec<String>,
}

impl LoadedPeValidation {
    pub fn to_json(&self) -> Value {
        json!({
            "mz_ok": self.mz_ok,
            "pe_ok": self.pe_ok,
            "machine_match": self.machine_match,
            "size_of_image_match": self.size_of_image_match,
            "timestamp_match": self.timestamp_match,
            "discrepancies": self.discrepancies,
        })
    }
}

/// Pure comparison of disk vs loaded PE headers. A missing or unparsable
/// loaded header is a discrepancy, never a silent pass.
pub fn compare_pe(
    disk: Option<crate::live::pe::PeHeader>,
    loaded: Option<crate::live::pe::PeHeader>,
) -> LoadedPeValidation {
    let mut discrepancies = Vec::new();
    let (mz_ok, pe_ok, machine_match, size_of_image_match, timestamp_match);
    match (disk, loaded) {
        (Some(d), Some(l)) => {
            mz_ok = l.mz_ok;
            pe_ok = l.pe_ok;
            machine_match = d.machine == l.machine;
            size_of_image_match = d.size_of_image == l.size_of_image;
            timestamp_match = d.timestamp == l.timestamp;
            if !l.mz_ok {
                discrepancies.push("loaded image lacks MZ signature".into());
            }
            if !l.pe_ok {
                discrepancies.push("loaded image lacks PE signature".into());
            }
            if !machine_match {
                discrepancies.push(format!(
                    "machine mismatch: disk 0x{:X} vs loaded 0x{:X}",
                    d.machine, l.machine
                ));
            }
            if !size_of_image_match {
                discrepancies.push(format!(
                    "SizeOfImage mismatch: disk 0x{:X} vs loaded 0x{:X}",
                    d.size_of_image, l.size_of_image
                ));
            }
            if !timestamp_match {
                discrepancies.push(format!(
                    "PE timestamp mismatch: disk 0x{:X} vs loaded 0x{:X}",
                    d.timestamp, l.timestamp
                ));
            }
        }
        (Some(_), None) => {
            mz_ok = false;
            pe_ok = false;
            machine_match = false;
            size_of_image_match = false;
            timestamp_match = false;
            discrepancies.push("loaded executable PE header could not be read".into());
        }
        (None, Some(l)) => {
            mz_ok = l.mz_ok;
            pe_ok = l.pe_ok;
            machine_match = false;
            size_of_image_match = false;
            timestamp_match = false;
            discrepancies.push("disk PE header could not be parsed".into());
        }
        (None, None) => {
            mz_ok = false;
            pe_ok = false;
            machine_match = false;
            size_of_image_match = false;
            timestamp_match = false;
            discrepancies.push("neither disk nor loaded PE header could be parsed".into());
        }
    }
    LoadedPeValidation {
        mz_ok,
        pe_ok,
        machine_match,
        size_of_image_match,
        timestamp_match,
        discrepancies,
    }
}

/// Process identity portion of the fingerprint.
#[derive(Debug, Clone)]
pub struct ProcessDoc {
    pub pid: u32,
    pub start_time: String,
    pub architecture: String,
    pub machine_raw: u32,
    pub native_machine_raw: u32,
    pub pointer_width: u32,
    pub executable_path: String,
    pub executable_basename: String,
    pub file_size: u64,
    pub exe_sha256: String,
    pub pe_machine: u32,
    pub pe_timestamp: u32,
    pub size_of_image: u32,
    pub file_version: String,
    pub loaded_pe_validation: LoadedPeValidation,
}

impl ProcessDoc {
    pub fn to_json(&self) -> Value {
        json!({
            "pid": self.pid,
            "start_time": self.start_time,
            "architecture": self.architecture,
            "machine_raw": self.machine_raw,
            "native_machine_raw": self.native_machine_raw,
            "pointer_width": self.pointer_width,
            "executable_path": self.executable_path,
            "executable_basename": self.executable_basename,
            "file_size": self.file_size,
            "exe_sha256": self.exe_sha256,
            "pe_machine": self.pe_machine,
            "pe_timestamp": self.pe_timestamp,
            "size_of_image": self.size_of_image,
            "file_version": self.file_version,
            "loaded_pe_validation": self.loaded_pe_validation.to_json(),
        })
    }
}

/// Adobe AIR module identity portion of the fingerprint.
#[derive(Debug, Clone)]
pub struct AirDoc {
    pub module_name: String,
    pub module_path: String,
    pub module_base: u64,
    pub module_size: u64,
    pub toolhelp_module_size: u64,
    pub file_size: u64,
    pub sha256: String,
    pub pe_machine: u32,
    pub pe_timestamp: u32,
    pub size_of_image: u32,
    pub file_version: String,
    /// Toolhelp `modBaseSize` vs PE `SizeOfImage` cross-check (explicitly
    /// reported rather than hidden, per the Phase 3B spec).
    pub size_cross_check_match: bool,
}

impl AirDoc {
    pub fn to_json(&self) -> Value {
        json!({
            "module_name": self.module_name,
            "module_path": self.module_path,
            "module_base": hex64(self.module_base),
            "module_size": self.module_size,
            "toolhelp_module_size": self.toolhelp_module_size,
            "file_size": self.file_size,
            "sha256": self.sha256,
            "pe_machine": self.pe_machine,
            "pe_timestamp": self.pe_timestamp,
            "size_of_image": self.size_of_image,
            "file_version": self.file_version,
            "size_cross_check": {
                "toolhelp_module_size": self.toolhelp_module_size,
                "pe_size_of_image": self.size_of_image,
                "match": self.size_cross_check_match,
            },
        })
    }
}

/// The full runtime fingerprint document.
#[derive(Debug, Clone)]
pub struct FingerprintDoc {
    pub captured_at_utc: String,
    pub process: ProcessDoc,
    pub air: AirDoc,
    pub other_modules: Vec<OtherModule>,
    pub anchor_profile: String,
    pub anchor_profile_status: String,
    pub read_budget_limit: u64,
    pub read_budget_actual: u64,
}

impl FingerprintDoc {
    pub fn to_json(&self) -> Value {
        json!({
            "schema_version": "1",
            "captured_at_utc": self.captured_at_utc,
            "process": self.process.to_json(),
            "air": self.air.to_json(),
            "other_modules": self
                .other_modules
                .iter()
                .map(|m| json!({
                    "name": m.name,
                    "base": hex64(m.base),
                    "size": m.size,
                }))
                .collect::<Vec<_>>(),
            "anchor_profile": self.anchor_profile,
            "anchor_profile_status": self.anchor_profile_status,
            "read_budget": {
                "limit_bytes": self.read_budget_limit,
                "actual_bytes_read": self.read_budget_actual,
            },
        })
    }
}

/// The `live modules.json` document (all loaded modules, name/base/size).
#[derive(Debug, Clone)]
pub struct ModulesDoc {
    pub captured_at_utc: String,
    pub pid: u32,
    pub modules: Vec<(String, String, u64, u64)>, // name, path, base, size
}

impl ModulesDoc {
    pub fn to_json(&self) -> Value {
        json!({
            "schema_version": "1",
            "captured_at_utc": self.captured_at_utc,
            "pid": self.pid,
            "modules": self
                .modules
                .iter()
                .map(|(name, path, base, size)| json!({
                    "name": name,
                    "path": path,
                    "base": hex64(*base),
                    "size": size,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::pe::{parse_pe, PeHeader};

    fn dummy_pe(machine: u16, timestamp: u32, size: u32) -> Option<PeHeader> {
        Some(PeHeader {
            mz_ok: true,
            pe_ok: true,
            machine,
            number_of_sections: 0,
            timestamp,
            size_of_image: size,
        })
    }

    #[test]
    fn compare_pe_matching_headers_no_discrepancies() {
        let disk = dummy_pe(0x8664, 0x5A1B2C3D, 0x400000);
        let loaded = dummy_pe(0x8664, 0x5A1B2C3D, 0x400000);
        let v = compare_pe(disk, loaded);
        assert!(
            v.mz_ok && v.pe_ok && v.machine_match && v.size_of_image_match && v.timestamp_match
        );
        assert!(v.discrepancies.is_empty());
    }

    #[test]
    fn compare_pe_reports_mismatches() {
        let disk = dummy_pe(0x8664, 0x5A1B2C3D, 0x400000);
        let loaded = dummy_pe(0x8664, 0xDEADBEEF, 0x300000);
        let v = compare_pe(disk, loaded);
        assert!(v.machine_match);
        assert!(!v.timestamp_match);
        assert!(!v.size_of_image_match);
        assert_eq!(v.discrepancies.len(), 2);
    }

    #[test]
    fn compare_pe_missing_loaded_is_a_discrepancy() {
        let disk = dummy_pe(0x8664, 0, 0x1000);
        let v = compare_pe(disk, None);
        assert!(!v.pe_ok);
        assert_eq!(v.discrepancies.len(), 1);
    }

    #[test]
    fn parse_pe_round_trip_into_fingerprint_field() {
        let mut data = vec![0u8; 0x1000];
        data[0] = b'M';
        data[1] = b'Z';
        data[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        data[0x80..0x84].copy_from_slice(b"PE\0\0");
        data[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        data[0x86..0x88].copy_from_slice(&0x0007u16.to_le_bytes());
        data[0x88..0x8C].copy_from_slice(&0x5A1B2C3Du32.to_le_bytes());
        // SizeOfImage at optional-header offset 0x38 (0x80 + 0x18 + 0x38).
        data[0xD0..0xD4].copy_from_slice(&0x400000u32.to_le_bytes());
        let h = parse_pe(&data).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert_eq!(h.number_of_sections, 7);
        assert_eq!(h.size_of_image, 0x400000);
    }

    #[test]
    fn fingerprint_json_renders_hex_addresses() {
        let doc = FingerprintDoc {
            captured_at_utc: "2026-08-06T12:00:00Z".to_string(),
            process: ProcessDoc {
                pid: 17208,
                start_time: "2026-08-06T11:00:00Z".to_string(),
                architecture: "x86_64".to_string(),
                machine_raw: 0x8664,
                native_machine_raw: 0x8664,
                pointer_width: 64,
                executable_path: "C:\\Brawlhalla.exe".to_string(),
                executable_basename: "Brawlhalla.exe".to_string(),
                file_size: 1000,
                exe_sha256: "ab".repeat(32),
                pe_machine: 0x8664,
                pe_timestamp: 1,
                size_of_image: 0x400000,
                file_version: String::new(),
                loaded_pe_validation: compare_pe(None, None),
            },
            air: AirDoc {
                module_name: "Adobe AIR.dll".to_string(),
                module_path: "C:\\AIR\\Adobe AIR.dll".to_string(),
                module_base: 0x7FF600000000,
                module_size: 0x2000000,
                toolhelp_module_size: 0x2000000,
                file_size: 1000,
                sha256: "cd".repeat(32),
                pe_machine: 0x8664,
                pe_timestamp: 1,
                size_of_image: 0x2000000,
                file_version: String::new(),
                size_cross_check_match: true,
            },
            other_modules: vec![OtherModule {
                name: "kernel32.dll".to_string(),
                base: 0x7FF700000000,
                size: 0x100000,
            }],
            anchor_profile: "cd".repeat(32),
            anchor_profile_status: "unknown_build".to_string(),
            read_budget_limit: 1 << 20,
            read_budget_actual: 4096,
        };
        let v = doc.to_json();
        assert_eq!(v["air"]["module_base"], json!("0x00007FF600000000"));
        assert_eq!(v["other_modules"][0]["base"], json!("0x00007FF700000000"));
        assert_eq!(v["schema_version"], json!("1"));
        assert_eq!(v["process"]["pid"], json!(17208));
        assert_eq!(v["read_budget"]["limit_bytes"], json!(1 << 20));
        assert_eq!(v["read_budget"]["actual_bytes_read"], json!(4096));
    }
}
