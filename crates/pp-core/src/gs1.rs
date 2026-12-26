//! Barcode payload parsing.
//!
//! Since the EU Falsified Medicines Directive (2011/62/EU, Delegated Reg.
//! 2016/161) prescription packs carry a GS1 DataMatrix with GTIN (01),
//! expiry (17), batch (10) and serial number (21). Scanning it fills the form
//! almost entirely. Plain EAN-13 / GTIN-13 codes give only the product code.
//!
//! Also read (sources in `docs/technical/catalogue.md`):
//! - the German IFA/ASC DataMatrix (ISO/IEC 15434 format 06, PPN in `9N`);
//! - the German PZN in Code 39 (`-` + 8 digits) and inside an NTIN `04150…`;
//! - the Italian AIC: GS1 AI 716, Code 32 (base 32) of the "bollino", `A` + 9 digits.

use chrono::{Datelike, NaiveDate};

/// What kind of symbol the payload came from (drives the explanation shown).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CodeKind {
    /// Plain numeric code (EAN-13, UPC, GTIN, CNK, AIC typed in…).
    #[default]
    Plain,
    /// GS1 element string (DataMatrix of the EU Falsified Medicines Directive).
    Gs1,
    /// German IFA/ASC DataMatrix (PPN).
    IfaPpn,
    /// German PZN read from its Code 39 bar code.
    PznCode39,
    /// Italian "bollino": AIC in Code 32 or `A` + 9 digits.
    ItalianCode32,
    /// Not a medicine code (QR with a URL, share code…).
    Text,
}

/// National health reimbursement number scheme (GS1 AI 710-716 and friends).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NationalScheme {
    /// Germany, Pharmazentralnummer (AI 710, PPN, NTIN, Code 39).
    Pzn,
    /// France, CIP (AI 711).
    Cip,
    /// Spain, Código Nacional (AI 712).
    Cn,
    /// Brazil, DRN (AI 713).
    Drn,
    /// Portugal, AIM registration number (AI 714).
    Aim,
    /// United States, NDC (AI 715).
    Ndc,
    /// Italy, AIC (AI 716, Code 32, bollino).
    Aic,
    /// Costa Rica, Sanitary Register Number (AI 717).
    Srn,
}

impl NationalScheme {
    /// Short label printed next to the number ("PZN 12345678").
    pub fn label(self) -> &'static str {
        match self {
            Self::Pzn => "PZN",
            Self::Cip => "CIP",
            Self::Cn => "CN",
            Self::Drn => "DRN",
            Self::Aim => "AIM",
            Self::Ndc => "NDC",
            Self::Aic => "AIC",
            Self::Srn => "SRN",
        }
    }
    /// Country (ISO 3166 alpha-2) of the scheme, when there is one.
    pub fn country(self) -> Option<&'static str> {
        match self {
            Self::Pzn => Some("DE"),
            Self::Cip => Some("FR"),
            Self::Cn => Some("ES"),
            Self::Drn => Some("BR"),
            Self::Aim => Some("PT"),
            Self::Ndc => Some("US"),
            Self::Aic => Some("IT"),
            Self::Srn => Some("CR"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanData {
    /// Normalised GTIN-14 (or the raw numeric code if not a GTIN). For a German
    /// PZN without GTIN, the NTIN `04150…` built from it (stable product key).
    pub gtin: String,
    pub expiry: Option<NaiveDate>,
    pub batch: String,
    pub serial: String,
    /// National reimbursement code (AI 710-717, PPN, Code 39, Code 32).
    pub national_code: String,
    pub national_scheme: Option<NationalScheme>,
    pub kind: CodeKind,
    /// Non-GS1 payload (e.g. a PocketPharma share code in a QR).
    pub raw_text: Option<String>,
}

const GS: char = '\u{1d}';
const RS: char = '\u{1e}';
const EOT: char = '\u{04}';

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

// ---------------------------------------------------------------- Allemagne

/// Clé de la PZN à 8 chiffres : chiffres 1 à 7 pondérés 1 à 7, somme modulo 11
/// (un reste de 10 n'est jamais attribué).
pub fn pzn_check_ok(pzn: &str) -> bool {
    let d: Vec<u32> = match pzn.chars().map(|c| c.to_digit(10)).collect() {
        Some(d) => d,
        None => return false,
    };
    if d.len() != 8 {
        return false;
    }
    let sum: u32 = d[..7].iter().zip(1..).map(|(x, w)| x * w).sum();
    let check = sum % 11;
    check != 10 && check == d[7]
}

/// Clé à 2 chiffres de la PPN (IFA) : codes ASCII des caractères pondérés à
/// partir de 2, somme modulo 97.
fn ppn_check(body: &str) -> u32 {
    body.bytes()
        .zip(2u32..)
        .map(|(b, w)| u32::from(b) * w)
        .sum::<u32>()
        % 97
}

/// PZN contenue dans une PPN `11` + PZN + 2 chiffres de contrôle.
pub fn pzn_from_ppn(ppn: &str) -> Option<String> {
    let p = ppn.trim();
    if p.len() != 12 || !p.starts_with("11") || !p.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let check: u32 = p[10..].parse().ok()?;
    let pzn = &p[2..10];
    (ppn_check(&p[..10]) == check && pzn_check_ok(pzn)).then(|| pzn.to_string())
}

/// NTIN (GTIN-14 réservé à l'IFA) d'une PZN : `0` `4150` + PZN + clé GS1.
pub fn ntin_from_pzn(pzn: &str) -> Option<String> {
    if !pzn_check_ok(pzn) {
        return None;
    }
    let body = format!("04150{pzn}");
    (0..10)
        .map(|c| format!("{body}{c}"))
        .find(|g| gtin_checksum_ok(g))
}

/// PZN d'un NTIN `04150` + PZN + clé.
pub fn pzn_from_gtin(gtin: &str) -> Option<String> {
    let g = to_gtin14(gtin)?;
    let pzn = &g[5..13];
    (g.starts_with("04150") && gtin_checksum_ok(&g) && pzn_check_ok(pzn)).then(|| pzn.to_string())
}

// ---------------------------------------------------------------- Italie

const CODE32: &[u8; 32] = b"0123456789BCDFGHJKLMNPQRSTUVWXYZ";

/// Clé de l'AIC (9e chiffre) : 8 premiers chiffres pondérés 1, 2, 1, 2…,
/// somme des chiffres de chaque produit, modulo 10.
pub fn aic_check_ok(aic: &str) -> bool {
    let d: Vec<u32> = match aic.chars().map(|c| c.to_digit(10)).collect() {
        Some(d) => d,
        None => return false,
    };
    if d.len() != 9 || d[0] != 0 {
        return false;
    }
    let sum: u32 = d[..8]
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let p = if i % 2 == 1 { x * 2 } else { *x };
            p / 10 + p % 10
        })
        .sum();
    sum % 10 == d[8]
}

/// AIC à 9 chiffres d'un Code 32 (6 caractères en base 32, sans voyelles).
pub fn aic_from_code32(code: &str) -> Option<String> {
    let c = code.trim().to_ascii_uppercase();
    if c.len() != 6 {
        return None;
    }
    let mut n: u64 = 0;
    for b in c.bytes() {
        let v = CODE32.iter().position(|&x| x == b)? as u64;
        n = n * 32 + v;
    }
    let aic = format!("{n:0>9}");
    (aic.len() == 9 && aic_check_ok(&aic)).then_some(aic)
}

/// Code 32 (6 caractères) d'un AIC à 9 chiffres.
pub fn code32_from_aic(aic: &str) -> Option<String> {
    if !aic_check_ok(aic) {
        return None;
    }
    let mut n: u64 = aic.parse().ok()?;
    let mut out = [b'0'; 6];
    for slot in out.iter_mut().rev() {
        *slot = CODE32[(n % 32) as usize];
        n /= 32;
    }
    String::from_utf8(out.to_vec()).ok()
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

/// Retire l'identifiant de symbologie AIM (`]d2`, `]A0`…) ; indique si c'est
/// du Code 39 (`]A…`), seul cas où un Code 32 italien purement numérique est sûr.
fn strip_symbology(s: &str) -> (&str, bool) {
    let b = s.as_bytes();
    if b.len() >= 3 && b[0] == b']' && b[1].is_ascii_alphabetic() && b[2].is_ascii_alphanumeric() {
        return (&s[3..], b[1] == b'A');
    }
    (s, false)
}

/// Parse any barcode/QR text into structured data.
pub fn parse(payload: &str) -> ScanData {
    let (stripped, code39) = strip_symbology(payload.trim());
    // Some scanners render FNC1 as "<GS>" or "~1" text, and ISO 15434 separators as text.
    let s = stripped
        .replace("<GS>", "\u{1d}")
        .replace("~1", "\u{1d}")
        .replace("<RS>", "\u{1e}")
        .replace("<EOT>", "\u{04}");
    let s = s.trim_start_matches(GS).to_string();

    let mut out = ScanData::default();

    // Germany: IFA/ASC DataMatrix "[)>" RS "06" GS "9N<PPN>" GS "1T<lot>"...
    if s.starts_with("[)>") {
        if let Some(d) = parse_ifa(&s) {
            return d;
        }
    }

    // Germany: PZN in Code 39 ("-12345678"), or typed "PZN 12345678".
    if let Some(pzn) = pzn_from_text(&s, code39) {
        out.kind = CodeKind::PznCode39;
        out.gtin = ntin_from_pzn(&pzn).unwrap_or_default();
        out.national_code = pzn;
        out.national_scheme = Some(NationalScheme::Pzn);
        return out;
    }

    // Italy: bollino in Code 32 ("009CVD") or "A" + AIC.
    if let Some(aic) = aic_from_text(&s, code39) {
        out.kind = CodeKind::ItalianCode32;
        out.gtin = format!("{aic:0>14}");
        out.national_code = aic;
        out.national_scheme = Some(NationalScheme::Aic);
        return out;
    }

    // Human-readable form: (01)034...(17)261231(10)AB12
    if s.starts_with('(') {
        out.kind = CodeKind::Gs1;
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

    // Plain numeric code (EAN-13, UPC, GTIN-14, CNK, PZN, AIC...)
    if s.chars().all(|c| c.is_ascii_digit()) && !s.is_empty() && s.len() <= 14 {
        out.gtin = s.clone();
        // Un AIC à 9 chiffres valide (saisi ou lu en Code 39) est aussi le code national.
        if s.len() == 9 && aic_check_ok(&s) {
            out.national_code = s.clone();
            out.national_scheme = Some(NationalScheme::Aic);
        }
        normalise(&mut out);
        return out;
    }

    // Raw GS1 element string
    if s.starts_with("01") && s.len() >= 16 && s[2..16].chars().all(|c| c.is_ascii_digit()) {
        out.kind = CodeKind::Gs1;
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

    out.kind = CodeKind::Text;
    out.raw_text = Some(payload.trim().to_string());
    out
}

/// DataMatrix IFA/ASC (ISO/IEC 15434 format 06, identifiants ANSI MH10.8.2) :
/// `9N` PPN, `1T` lot, `D` péremption AAMMJJ, `S` série, `16D` fabrication,
/// `8P` GTIN. Ordre libre, champs séparés par GS.
fn parse_ifa(s: &str) -> Option<ScanData> {
    let body = s.strip_prefix("[)>")?.trim_start_matches(RS);
    let body = body.strip_prefix("06")?;
    let mut out = ScanData {
        kind: CodeKind::IfaPpn,
        ..Default::default()
    };
    let mut ppn = String::new();
    for f in body.split([GS, RS, EOT]).filter(|f| !f.is_empty()) {
        if let Some(v) = f.strip_prefix("9N") {
            ppn = v.trim().to_string();
        } else if let Some(v) = f.strip_prefix("8P") {
            out.gtin = v.trim().to_string();
        } else if let Some(v) = f.strip_prefix("1T") {
            out.batch = v.to_string();
        } else if f.starts_with("16D") {
            // Date de fabrication : non utilisée.
        } else if let Some(v) = f.strip_prefix('D') {
            out.expiry = parse_expiry(v);
        } else if let Some(v) = f.strip_prefix('S') {
            out.serial = v.to_string();
        }
    }
    if let Some(pzn) = pzn_from_ppn(&ppn) {
        if out.gtin.is_empty() {
            out.gtin = ntin_from_pzn(&pzn).unwrap_or_default();
        }
        out.national_code = pzn;
        out.national_scheme = Some(NationalScheme::Pzn);
    }
    if out.gtin.is_empty() && out.batch.is_empty() && out.expiry.is_none() {
        return None;
    }
    normalise(&mut out);
    Some(out)
}

/// PZN lue en Code 39 (`-` + 8 chiffres, ou 7 chiffres d'une ancienne PZN)
/// ou saisie (`PZN 12345678`, `PZN: …`). Clé vérifiée.
fn pzn_from_text(s: &str, code39: bool) -> Option<String> {
    let t = s.trim();
    let (digits, explicit) = if let Some(r) = t.strip_prefix('-') {
        (r, true)
    } else if let Some(r) = t.strip_prefix("PZN").or_else(|| t.strip_prefix("pzn")) {
        (r.trim_start_matches([':', '-', ' ']), true)
    } else {
        (t, code39)
    };
    if !explicit || !matches!(digits.len(), 7 | 8) || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let pzn = format!("{digits:0>8}");
    pzn_check_ok(&pzn).then_some(pzn)
}

/// AIC d'un bollino italien : `A` + 9 chiffres, ou Code 32 sur 6 caractères
/// (avec une lettre, ou lu comme Code 39).
fn aic_from_text(s: &str, code39: bool) -> Option<String> {
    let t = s.trim();
    if let Some(r) = t.strip_prefix(['A', 'a']) {
        if r.len() == 9 && aic_check_ok(r) {
            return Some(r.to_string());
        }
    }
    if t.len() == 6 && (code39 || t.chars().any(|c| c.is_ascii_alphabetic())) {
        return aic_from_code32(t);
    }
    if code39 && t.len() == 9 && aic_check_ok(t) {
        return Some(t.to_string());
    }
    None
}

fn apply(out: &mut ScanData, ai: &str, data: &str) {
    let scheme = match ai {
        "01" | "02" => {
            out.gtin = data.to_string();
            return;
        }
        "17" => {
            out.expiry = parse_expiry(data);
            return;
        }
        "10" => {
            out.batch = data.to_string();
            return;
        }
        "21" => {
            out.serial = data.to_string();
            return;
        }
        "710" => NationalScheme::Pzn,
        "711" => NationalScheme::Cip,
        "712" => NationalScheme::Cn,
        "713" => NationalScheme::Drn,
        "714" => NationalScheme::Aim,
        "715" => NationalScheme::Ndc,
        "716" => NationalScheme::Aic,
        "717" => NationalScheme::Srn,
        _ => return,
    };
    out.national_code = data.to_string();
    out.national_scheme = Some(scheme);
}

fn normalise(out: &mut ScanData) {
    if let Some(g) = to_gtin14(&out.gtin) {
        out.gtin = g;
    }
    // NTIN allemand : la PZN est dans le GTIN.
    if out.national_code.is_empty() {
        if let Some(pzn) = pzn_from_gtin(&out.gtin) {
            out.national_code = pzn;
            out.national_scheme = Some(NationalScheme::Pzn);
        }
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
    fn italian_datamatrix_ai_716() {
        // Exemple officiel, Gazzetta Ufficiale n. 84 du 2025-04-10, allegato A.
        let d = parse(concat!(
            "]d20108032089001236",
            "2101234567890\u{1d}",
            "1727103010112345678\u{1d}",
            "716098765432"
        ));
        assert_eq!(d.kind, CodeKind::Gs1);
        assert_eq!(d.gtin, "08032089001236");
        assert_eq!(d.serial, "01234567890");
        assert_eq!(d.expiry, NaiveDate::from_ymd_opt(2027, 10, 30));
        assert_eq!(d.batch, "112345678");
        assert_eq!(d.national_code, "098765432");
        assert_eq!(d.national_scheme, Some(NationalScheme::Aic));
    }

    #[test]
    fn ai_714_715_717() {
        let pt = parse("(01)05601234567893(714)5440987");
        assert_eq!(pt.national_scheme, Some(NationalScheme::Aim));
        assert_eq!(pt.national_code, "5440987");
        let us = parse("0100312345678906\u{1d}7150312345678");
        assert_eq!(us.national_scheme, Some(NationalScheme::Ndc));
        let other = parse("(01)05601234567893(717)1234");
        assert_eq!(other.national_scheme, Some(NationalScheme::Srn));
        assert_eq!(other.national_code, "1234");
    }

    #[test]
    fn pzn_and_ppn_check_digits() {
        // Exemples de l'ABDA (FAQ securPharm, 3.6) et pages produits réelles.
        assert!(pzn_check_ok("12345678"));
        assert!(pzn_check_ok("05020875"));
        assert!(pzn_check_ok("14190180"));
        assert!(!pzn_check_ok("12345670"));
        assert_eq!(pzn_from_ppn("111234567842").as_deref(), Some("12345678"));
        // Exemple IFA (« Technical Information regarding PZN Coding ») : somme 3409, clé 14.
        assert_eq!(pzn_from_ppn("110375286414").as_deref(), Some("03752864"));
        assert!(pzn_check_ok("27580899"));
        assert_eq!(pzn_from_ppn("111234567843"), None, "bad PPN check");
        assert_eq!(ntin_from_pzn("12345678").as_deref(), Some("04150123456782"));
        assert_eq!(pzn_from_gtin("04150123456782").as_deref(), Some("12345678"));
        assert_eq!(pzn_from_gtin("03400930000019"), None);
    }

    #[test]
    fn german_ifa_datamatrix() {
        let d = parse("[)>\u{1e}06\u{1d}9N111234567842\u{1d}1T1A234B5\u{1d}D261231\u{1d}S1234567890123456\u{1e}\u{04}");
        assert_eq!(d.kind, CodeKind::IfaPpn);
        assert_eq!(d.national_code, "12345678");
        assert_eq!(d.national_scheme, Some(NationalScheme::Pzn));
        assert_eq!(d.gtin, "04150123456782", "NTIN as stable product key");
        assert_eq!(d.batch, "1A234B5");
        assert_eq!(d.expiry, NaiveDate::from_ymd_opt(2026, 12, 31));
        assert_eq!(d.serial, "1234567890123456");
        assert!(d.raw_text.is_none());
        // Ordre différent, péremption en fin de mois, préfixe AIM et séparateurs en texte.
        let e = parse(
            "]d1[)><RS>06<GS>S99<GS>D270600<GS>9N111234567842<GS>16D20250101<GS>1TX1<RS><EOT>",
        );
        assert_eq!(e.national_code, "12345678");
        assert_eq!(e.expiry, NaiveDate::from_ymd_opt(2027, 6, 30));
        assert_eq!(e.batch, "X1");
        assert_eq!(e.serial, "99");
    }

    #[test]
    fn german_ntin_datamatrix() {
        // GS1 Germany, NTIN Guideline : (01)04150123456782(17)150101(10)ABC1234567(21)123456789012
        let d = parse("(01)04150123456782(17)150101(10)ABC1234567(21)123456789012");
        assert_eq!(d.national_code, "12345678");
        assert_eq!(d.national_scheme, Some(NationalScheme::Pzn));
        assert_eq!(d.batch, "ABC1234567");
        assert_eq!(d.serial, "123456789012");
    }

    #[test]
    fn german_pzn_code39() {
        for input in [
            "-05020875",
            "]A0-05020875",
            "PZN 05020875",
            "PZN: 05020875",
            "]A005020875",
            "-5020875",
        ] {
            let d = parse(input);
            assert_eq!(d.kind, CodeKind::PznCode39, "{input}");
            assert_eq!(d.national_code, "05020875", "{input}");
            assert_eq!(pzn_from_gtin(&d.gtin).as_deref(), Some("05020875"));
        }
        assert_eq!(parse("-05020876").kind, CodeKind::Text, "bad PZN check");
        // Sans Code 39 ni « - », 8 chiffres restent un EAN-8 / code simple.
        assert_eq!(parse("05020875").kind, CodeKind::Plain);
    }

    #[test]
    fn italian_code32() {
        // python-stdnum (stdnum/it/aic.py) : 000307052 <-> 009CVD.
        assert!(aic_check_ok("000307052"));
        assert!(aic_check_ok("012745168"));
        assert!(!aic_check_ok("012745169"));
        assert_eq!(aic_from_code32("009CVD").as_deref(), Some("000307052"));
        assert_eq!(code32_from_aic("000307052").as_deref(), Some("009CVD"));
        let d = parse("]A0009CVD");
        assert_eq!(d.kind, CodeKind::ItalianCode32);
        assert_eq!(d.national_code, "000307052");
        assert_eq!(d.gtin, "00000000307052", "same key as the AIFA catalogue");
        assert_eq!(parse("009cvd").national_code, "000307052");
        let a = parse("A012745168");
        assert_eq!(a.national_scheme, Some(NationalScheme::Aic));
        assert_eq!(a.gtin, "00000012745168");
        // Code 32 d'un AIC réel, aller-retour.
        let c = code32_from_aic("012745168").unwrap();
        assert_eq!(parse(&format!("]A0{c}")).national_code, "012745168");
        // 6 chiffres sans Code 39 : CN espagnol saisi, pas un Code 32.
        assert_eq!(parse("712729").kind, CodeKind::Plain);
        assert_eq!(
            parse("012745168").national_scheme,
            Some(NationalScheme::Aic)
        );
    }

    #[test]
    fn non_gs1_is_raw() {
        let d = parse("PPS1.abcdef");
        assert_eq!(d.raw_text.as_deref(), Some("PPS1.abcdef"));
        assert!(d.gtin.is_empty());
    }
}
