//! Output helpers for the live backend.
//!
//! Addresses are never emitted as JSON numbers: every pointer renders as a
//! fixed-format lowercase-prefixed uppercase-hex string (`0x00007FF6_...` with
//! exactly 16 hex digits for x64 pointers).

/// Fixed 16-digit uppercase-hex rendering of a 64-bit pointer.
pub fn hex64(v: u64) -> String {
    format!("0x{v:016X}")
}

/// Fixed uppercase-hex rendering of a u32 (e.g. RVAs and offsets).
/// Kept as a formatting primitive and exercised by its unit test.
#[allow(dead_code)]
pub fn hex32(v: u32) -> String {
    format!("0x{v:08X}")
}

/// Convert a UNIX timestamp (seconds) to an ISO-8601 UTC string.
pub fn format_utc(secs: i64) -> String {
    // Howard Hinnant's civil-from-days algorithm.
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (hour, minute, second) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Serialize `value` to `out` (pretty or compact) with a trailing newline.
pub fn write_json(
    out: &std::path::Path,
    value: &serde_json::Value,
    pretty: bool,
) -> Result<(), std::io::Error> {
    let body = if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    };
    std::fs::write(out, format!("{body}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex64_is_fixed_16_digit_uppercase() {
        assert_eq!(hex64(0), "0x0000000000000000");
        assert_eq!(hex64(0x1219040), "0x0000000001219040");
        assert_eq!(hex64(0x7FF600000000), "0x00007FF600000000");
        assert_eq!(hex64(u64::MAX), "0xFFFFFFFFFFFFFFFF");
    }

    #[test]
    fn hex32_is_fixed_8_digit_uppercase() {
        assert_eq!(hex32(0), "0x00000000");
        assert_eq!(hex32(0xE42880), "0x00E42880");
    }

    #[test]
    fn format_utc_known_epochs() {
        // 1970-01-01T00:00:00Z
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        // 2000-01-01T00:00:00Z (946684800)
        assert_eq!(format_utc(946_684_800), "2000-01-01T00:00:00Z");
        // 2026-08-06T12:34:56Z = 1786019696
        assert_eq!(format_utc(1_786_019_696), "2026-08-06T12:34:56Z");
        // Leap year 2024-02-29T00:00:00Z (1709164800)
        assert_eq!(format_utc(1_709_164_800), "2024-02-29T00:00:00Z");
    }
}
