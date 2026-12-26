//! Shared row type, TSV writer and text helpers.

use pp_core::catalogue::{form_code, guess_form, parse_strength_mg};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Row {
    /// 14-digit GTIN (or zero-padded national code, see the Italian source). Belgium lists
    /// several codes of one pack separated by commas (GTIN, then CNKs): the catalogue indexes
    /// each of them and `Product::gtin` is the first.
    pub gtin14: String,
    pub name: String,
    pub ingredients: Vec<String>,
    pub strength: String,
    /// Free-text pharmaceutical form; mapped through `guess_form`.
    pub form_text: String,
    pub rx: bool,
    /// Patient leaflet identifier (see `pp_core::catalogue::leaflet_url`), may be empty.
    pub leaflet: String,
    /// Official supply status (`pp_core::catalogue::Supply::to_field`), may be empty.
    pub supply: String,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub read: usize,
    pub kept: usize,
    pub rx: usize,
    pub with_strength_mg: usize,
    pub with_leaflet: usize,
    pub with_supply: usize,
}

pub struct Built {
    pub tsv: String,
    pub stats: Stats,
}

/// Remove tabs/newlines and collapse whitespace.
pub fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalise the leading number of a strength: "1,00 mg" -> "1 mg", "2,50 mg" -> "2,5 mg".
pub fn norm_strength(s: &str) -> String {
    let s = clean(s);
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.'))
        .unwrap_or(s.len());
    let (num, rest) = s.split_at(end);
    if num.is_empty() || !(num.contains(',') || num.contains('.')) {
        return s;
    }
    let sep = if num.contains(',') { ',' } else { '.' };
    let trimmed = num.trim_end_matches('0').trim_end_matches(sep);
    let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
    format!("{trimmed}{rest}")
}

/// Catalogue format: 2 = trailing `leaflet` column and `| country XX` in the header;
/// 3 = trailing `supply` column (official supply status).
pub const FORMAT: u32 = 3;

/// Build the TSV text (header + one line per unique-GTIN row).
pub fn build_tsv(
    rows: Vec<Row>,
    read: usize,
    source: &str,
    licence: &str,
    date: &str,
    country: &str,
) -> Built {
    let mut seen = HashSet::new();
    let mut body = String::new();
    let mut stats = Stats {
        read,
        ..Default::default()
    };
    for r in rows {
        // One or several 14-digit codes (comma separated, see `Row::gtin14`); a code already
        // taken by an earlier row is dropped, the row is dropped when no code is left.
        let codes: Vec<&str> = r
            .gtin14
            .split(',')
            .filter(|c| c.len() == 14 && c.bytes().all(|b| b.is_ascii_digit()))
            .filter(|c| seen.insert(c.to_string()))
            .collect();
        if codes.is_empty() {
            continue;
        }
        let ingredients: Vec<String> = r
            .ingredients
            .iter()
            .map(|i| clean(&i.replace(';', ",")))
            .filter(|i| !i.is_empty())
            .collect();
        let mg = parse_strength_mg(&r.strength);
        let mg_s = mg.map(|v| format!("{v}")).unwrap_or_default();
        body.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            codes.join(","),
            clean(&r.name),
            ingredients.join(";"),
            clean(&r.strength),
            form_code(guess_form(&r.form_text)),
            if r.rx { 1 } else { 0 },
            mg_s,
            clean(&r.leaflet),
            r.supply.replace(['\t', '\n', '\r'], " ")
        ));
        stats.with_leaflet += !r.leaflet.trim().is_empty() as usize;
        stats.with_supply += !r.supply.is_empty() as usize;
        stats.kept += 1;
        stats.rx += r.rx as usize;
        stats.with_strength_mg += mg.is_some() as usize;
    }
    let tsv = format!(
        "# {source} | {licence} | generated {date} | {} products | country {country}\n{body}",
        stats.kept
    );
    Built { tsv, stats }
}

pub fn deflate(tsv: &str) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(tsv.as_bytes(), 9)
}

/// Decode bytes as UTF-8 if valid (BOM stripped), otherwise Windows-1252.
pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// GS1 mod-10 check digit for a body without check digit.
pub fn gs1_check_digit(body: &str) -> u32 {
    let sum: u32 = body
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| (b - b'0') as u32 * if i % 2 == 0 { 3 } else { 1 })
        .sum();
    (10 - sum % 10) % 10
}

#[cfg(test)]
mod tests {
    use super::*;
    use pp_core::catalogue::Catalogue;
    use pp_core::gs1::gtin_checksum_ok;

    #[test]
    fn strength_normalisation() {
        assert_eq!(norm_strength("1,00 mg"), "1 mg");
        assert_eq!(norm_strength("2,50 mg"), "2,5 mg");
        assert_eq!(norm_strength("500 mg"), "500 mg");
        assert_eq!(norm_strength("100 mg"), "100 mg");
    }

    #[test]
    fn check_digit() {
        assert!(gtin_checksum_ok(&format!(
            "847000{}{}",
            "127296",
            gs1_check_digit("847000127296")
        )));
    }

    #[test]
    fn roundtrip_through_core() {
        let rows = vec![
            Row {
                gtin14: "03400930000019".into(),
                name: "DOLIPRANE 1000 mg, comprimé".into(),
                ingredients: vec!["paracétamol".into()],
                strength: "1000 mg".into(),
                form_text: "comprimé".into(),
                rx: false,
                leaflet: "61266250".into(),
                supply: String::new(),
            },
            Row {
                gtin14: "03400930000019".into(),
                name: "dup".into(),
                ingredients: vec![],
                strength: "".into(),
                form_text: "".into(),
                rx: false,
                leaflet: String::new(),
                supply: String::new(),
            },
            Row {
                gtin14: "08470007127296".into(),
                name: "IBUPROFENO\t400".into(),
                ingredients: vec!["ibuprofeno".into(), "x;y".into()],
                strength: "400 mg + 5 mg".into(),
                form_text: "COMPRIMIDO".into(),
                rx: true,
                leaflet: String::new(),
                supply: String::new(),
            },
        ];
        let b = build_tsv(rows, 3, "Src", "Lic", "2026-01-01", "FR");
        assert_eq!(b.stats.kept, 2);
        assert_eq!(b.stats.with_leaflet, 1);
        let c = Catalogue::from_deflated(&deflate(&b.tsv)).unwrap();
        assert_eq!(c.len(), 2);
        assert!(c
            .header
            .starts_with("Src | Lic | generated 2026-01-01 | 2 products"));
        let p = c.by_code("3400930000019").unwrap();
        assert_eq!(p.strength_mg, Some(1000.0));
        assert_eq!(p.name, "DOLIPRANE 1000 mg, comprimé");
        assert_eq!(c.country, "FR");
        assert_eq!(
            p.leaflet_url().as_deref(),
            Some("https://base-donnees-publique.medicaments.gouv.fr/medicament/61266250/extrait#tab-notice")
        );
        let q = c.by_code("08470007127296").unwrap();
        assert!(q.prescription_only);
        assert_eq!(q.ingredients, vec!["ibuprofeno", "x,y"]);
        assert_eq!(q.strength_mg, Some(400.0));
        assert_eq!((q.leaflet.as_str(), q.leaflet_url()), ("", None));
    }
}
