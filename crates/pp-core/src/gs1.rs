//! Barcode payload parsing.
//!
//! Since the EU Falsified Medicines Directive (2011/62/EU, Delegated Reg.
//! 2016/161) prescription packs carry a GS1 DataMatrix with GTIN (01),
//! expiry (17), batch (10) and serial number (21). Scanning it fills the form
//! almost entirely. Plain EAN-13 / GTIN-13 codes give only the product code.

use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanData {
    /// Normalised GTIN-14 (or the raw numeric code if not a GTIN).
    pub gtin: String,
    pub expiry: Option<NaiveDate>,
    pub batch: String,
    pub serial: String,
    /// National reimbursement code (AI 710-714: DE PZN, FR, ES, BR, PT).
    pub national_code: String,
    /// Non-GS1 payload (e.g. a PocketPharma share code in a QR).
    pub raw_text: Option<String>,
}

const GS: char = '\u{1d}';

/// Left-pad a numeric code to 14 digits (GTIN-14); returns None if not numeric.
pub fn to_gtin14(code: &str) -> Option<String> {
    let c = code.trim();
    if c.is_empty() || c.len() > 14 || !c.chars().all(|d| d.is_ascii_digit()) {
        return None;
    }
    Some(format!("{c:0>14}"))
}

pub fn same_product_code(a: &str, b: &str) -> bool {
    match (to_gtin14(a), to_gtin14(b)) {
        (Some(x), Some(y)) => x == y,
        _ => !a.is_empty() && a.trim() == b.trim(),
    }
}

/// GS1 mod-10 check digit validation for GTIN-8/12/13/14.
pub fn gtin_checksum_ok(code: &str) -> bool {
    let digits: Vec<u32> = match code
        .chars()
        .map(|c| c.to_digit(10))
        .collect::<Option<Vec<_>>>()
    {
        Some(d) if matches!(d.len(), 8 | 12 | 13 | 14) => d,
        _ => return false,
    };
    let (body, check) = digits.split_at(digits.len() - 1);
    let sum: u32 = body
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { d * 3 } else { *d })
        .sum();
    (10 - sum % 10) % 10 == check[0]
}

/// Spanish national code (CN, 6 digits) from a Spanish pack GTIN
/// (EAN-13 "847000" + CN + check digit). Used for the AEMPS CIMA photo look-up.
pub fn spanish_cn(gtin: &str) -> Option<String> {
    let g = to_gtin14(gtin)?;
    let e = &g[1..];
    (e.starts_with("847000") && gtin_checksum_ok(e)).then(|| e[6..12].to_string())
}

/// French CIP13 codes are GTINs starting with 3400.
pub fn cip13_from_gtin(gtin: &str) -> Option<String> {
    let g = to_gtin14(gtin)?;
    let c = &g[1..];
    c.starts_with("3400").then(|| c.to_string())
}

fn parse_expiry(yymmdd: &str) -> Option<NaiveDate> {
    if yymmdd.len() != 6 {
        return None;
    }
    let y: i32 = 2000 + yymmdd[0..2].parse::<i32>().ok()?;
    let m: u32 = yymmdd[2..4].parse().ok()?;
    let d: u32 = yymmdd[4..6].parse().ok()?;
    if d == 0 {
        // "00" means the last day of the month.
        let first_next = if m == 12 {
            NaiveDate::from_ymd_opt(y + 1, 1, 1)?
        } else {
            NaiveDate::from_ymd_opt(y, m + 1, 1)?
        };
        return first_next.pred_opt();
    }
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Fixed-length AIs (length of data, without the AI) that we may meet.
fn fixed_len(ai: &str) -> Option<usize> {
    match ai {
        "00" => Some(18),
        "01" | "02" => Some(14),
        "11" | "12" | "13" | "15" | "16" | "17" => Some(6),
        "20" => Some(2),
        _ => None,
    }
}

fn ai_len(rest: &str) -> usize {
    if rest.starts_with("71") {
        3
    } else {
        2
    }
}

/// Parse any barcode/QR text into structured data.
pub fn parse(payload: &str) -> ScanData {
    let mut s = payload.trim().to_string();
    for prefix in ["]d2", "]C1", "]Q3", "]e0"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
        }
    }
    // Some scanners render FNC1 as "<GS>" or "~1" text.
    s = s.replace("<GS>", "\u{1d}").replace("~1", "\u{1d}");
    let s = s.trim_start_matches(GS).to_string();

    let mut out = ScanData::default();

    // Human-readable form: (01)034...(17)261231(10)AB12
    if s.starts_with('(') {
        let mut rest = s.as_str();
        while let Some(stripped) = rest.strip_prefix('(') {
            let Some(close) = stripped.find(')') else {
                break;
            };
            let ai = &stripped[..close];
            let after = &stripped[close + 1..];
            let end = after.find('(').unwrap_or(after.len());
            apply(&mut out, ai, after[..end].trim());
            rest = &after[end..];
        }
        normalise(&mut out);
        return out;
    }

    // Plain numeric code (EAN-13, UPC, GTIN-14, CNK, PZN...)
    if s.chars().all(|c| c.is_ascii_digit()) && s.len() <= 14 {
        out.gtin = s.clone();
        normalise(&mut out);
        return out;
    }

    // Raw GS1 element string
    if s.starts_with("01") && s.len() >= 16 && s[2..16].chars().all(|c| c.is_ascii_digit()) {
        let mut rest = s.as_str();
        let mut guard = 0;
        while !rest.is_empty() && guard < 20 {
            guard += 1;
            rest = rest.trim_start_matches(GS);
            if rest.len() < 2 {
                break;
            }
            let al = ai_len(rest).min(rest.len());
            let ai = &rest[..al];
            let data_start = al;
            if let Some(n) = fixed_len(ai) {
                let end = (data_start + n).min(rest.len());
                apply(&mut out, ai, &rest[data_start..end]);
                rest = &rest[end..];
            } else {
                let tail = &rest[data_start..];
                let end = tail.find(GS).unwrap_or(tail.len());
                apply(&mut out, ai, &tail[..end]);
                rest = &tail[end..];
            }
        }
        normalise(&mut out);
        return out;
    }

    out.raw_text = Some(payload.trim().to_string());
    out
}

fn apply(out: &mut ScanData, ai: &str, data: &str) {
    match ai {
        "01" | "02" => out.gtin = data.to_string(),
        "17" => out.expiry = parse_expiry(data),
        "10" => out.batch = data.to_string(),
        "21" => out.serial = data.to_string(),
        "710" | "711" | "712" | "713" | "714" => out.national_code = data.to_string(),
        _ => {}
    }
}

fn normalise(out: &mut ScanData) {
    if let Some(g) = to_gtin14(&out.gtin) {
        out.gtin = g;
    }
}

/// Months until expiry, negative when expired (for display).
pub fn months_until(expiry: NaiveDate, today: NaiveDate) -> i32 {
    (expiry.year() - today.year()) * 12 + expiry.month() as i32 - today.month() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datamatrix_with_fnc1() {
        let d = parse("]d2010340093000001917261200\u{1d}10AB12C\u{1d}21XYZ987");
        assert_eq!(d.gtin, "03400930000019");
        assert_eq!(d.expiry, NaiveDate::from_ymd_opt(2026, 12, 31));
        assert_eq!(d.batch, "AB12C");
        assert_eq!(d.serial, "XYZ987");
        assert_eq!(cip13_from_gtin(&d.gtin).as_deref(), Some("3400930000019"));
    }

    #[test]
    fn datamatrix_serial_before_expiry() {
        let d = parse("01054123456789012112345678901234\u{1d}172703151099ABC");
        assert_eq!(d.serial, "12345678901234");
        assert_eq!(d.expiry, NaiveDate::from_ymd_opt(2027, 3, 15));
        assert_eq!(d.batch, "99ABC");
    }

    #[test]
    fn human_readable_and_ean() {
        let d = parse("(01)05412345678908(17)280131(10)L-77");
        assert_eq!(d.batch, "L-77");
        assert_eq!(d.expiry, NaiveDate::from_ymd_opt(2028, 1, 31));
        let e = parse("5412345678908");
        assert_eq!(e.gtin, "05412345678908");
        assert!(same_product_code("5412345678908", "05412345678908"));
        assert!(gtin_checksum_ok("4006381333931"));
        assert!(!gtin_checksum_ok("4006381333932"));
    }

    #[test]
    fn spanish_national_code() {
        // ASPIRINA C 400/240 mg, CN 712729 -> EAN 8470007127291
        assert_eq!(spanish_cn("08470007127291").as_deref(), Some("712729"));
        assert_eq!(spanish_cn("8470007127291").as_deref(), Some("712729"));
        assert_eq!(spanish_cn("03400930000019"), None);
        assert_eq!(spanish_cn("8470007127297"), None, "bad check digit");
    }

    #[test]
    fn non_gs1_is_raw() {
        let d = parse("PPS1.abcdef");
        assert_eq!(d.raw_text.as_deref(), Some("PPS1.abcdef"));
        assert!(d.gtin.is_empty());
    }
}
