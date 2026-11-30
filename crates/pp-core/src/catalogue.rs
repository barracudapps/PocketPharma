//! Read-only medicine catalogue built from official open data (see
//! `tools/catalogue-builder` and `docs/technical/catalogue.md`).
//!
//! Shipped per country as a DEFLATE-compressed TSV:
//! `gtin14 \t name \t ingredients(;) \t strength \t form \t rx(0|1) \t strength_mg`
//! The first line is a `#` header with source and date.

use crate::model::{DosageForm, StockItem};
use crate::text::{fold, matches};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub gtin: String,
    pub name: String,
    pub ingredients: Vec<String>,
    pub strength: String,
    pub form: DosageForm,
    pub prescription_only: bool,
    pub strength_mg: Option<f64>,
}

impl Product {
    pub fn to_item(&self, now: chrono::NaiveDateTime) -> StockItem {
        let mut it = StockItem::new(self.name.clone(), now);
        it.gtin = self.gtin.clone();
        it.ingredients = self.ingredients.clone();
        it.strength = self.strength.clone();
        it.form = self.form;
        it.prescription_only = self.prescription_only;
        it.strength_mg = self.strength_mg;
        it
    }
}

#[derive(Debug, Default)]
pub struct Catalogue {
    pub header: String,
    products: Vec<Product>,
    folded: Vec<String>,
    by_gtin: HashMap<String, usize>,
}

pub fn form_code(f: DosageForm) -> &'static str {
    match f {
        DosageForm::Tablet => "tab",
        DosageForm::Capsule => "cap",
        DosageForm::Syrup => "syr",
        DosageForm::Drops => "drp",
        DosageForm::Sachet => "sac",
        DosageForm::Spray => "spr",
        DosageForm::Cream => "crm",
        DosageForm::Ointment => "oin",
        DosageForm::Gel => "gel",
        DosageForm::Suppository => "sup",
        DosageForm::Injection => "inj",
        DosageForm::Inhaler => "inh",
        DosageForm::Patch => "pat",
        DosageForm::Lozenge => "loz",
        DosageForm::EyeDrops => "eye",
        DosageForm::Other => "oth",
    }
}

pub fn form_from_code(c: &str) -> DosageForm {
    DosageForm::ALL
        .into_iter()
        .find(|f| form_code(*f) == c)
        .unwrap_or(DosageForm::Other)
}

/// Heuristic mapping of a free-text pharmaceutical form (FR/ES/IT/EN/NL/DE).
pub fn guess_form(text: &str) -> DosageForm {
    let t = fold(text);
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    if has(&[
        "collyre",
        "colirio",
        "collirio",
        "oogdruppel",
        "augentropf",
        "eye drop",
        "ophtalm",
        "oftalm",
    ]) {
        DosageForm::EyeDrops
    } else if has(&[
        "pastille",
        "comprime a sucer",
        "pastilla",
        "pastiglia",
        "zuigtablet",
        "lutschtablette",
        "lozenge",
    ]) {
        DosageForm::Lozenge
    } else if has(&["gelule", "capsul", "capsule", "kapsel"]) {
        DosageForm::Capsule
    } else if has(&["comprim", "tablet", "compress"]) {
        DosageForm::Tablet
    } else if has(&[
        "sirop",
        "jarabe",
        "sciroppo",
        "siroop",
        "sirup",
        "syrup",
        "solution buvable",
        "suspension buvable",
        "solucion oral",
        "suspension oral",
        "soluzione orale",
    ]) {
        DosageForm::Syrup
    } else if has(&["goutte", "gota", "gocce", "druppel", "tropfen", "drop"]) {
        DosageForm::Drops
    } else if has(&[
        "sachet",
        "sobre",
        "bustin",
        "granul",
        "poudre pour solution",
        "polvo para solucion oral",
    ]) {
        DosageForm::Sachet
    } else if has(&["inhal", "aerosol"]) {
        DosageForm::Inhaler
    } else if has(&["pulveris", "spray", "nebuli"]) {
        DosageForm::Spray
    } else if has(&["creme", "crema", "cream", "creme"]) {
        DosageForm::Cream
    } else if has(&["pommade", "pomada", "unguento", "zalf", "salbe", "ointment"]) {
        DosageForm::Ointment
    } else if has(&["gel"]) {
        DosageForm::Gel
    } else if has(&[
        "suppositoire",
        "supositorio",
        "supposta",
        "zetpil",
        "zapfchen",
        "suppositor",
    ]) {
        DosageForm::Suppository
    } else if has(&[
        "inject",
        "inyect",
        "iniett",
        "perfusion",
        "solution pour perfusion",
    ]) {
        DosageForm::Injection
    } else if has(&[
        "dispositif transdermique",
        "patch",
        "parche",
        "cerotto",
        "pleister",
        "pflaster",
    ]) {
        DosageForm::Patch
    } else {
        DosageForm::Other
    }
}

/// Parse "500 mg", "1 g", "2,5 mg/ml" -> mg per unit for solid forms.
pub fn parse_strength_mg(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".").to_lowercase();
    if s.contains('/') || s.contains('%') {
        return None;
    }
    let num: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ' ')
        .collect();
    let n: f64 = num.replace(' ', "").parse().ok()?;
    let unit = s[num.len()..].trim();
    match unit.split_whitespace().next()? {
        "mg" | "milligrammes" | "milligrammi" => Some(n),
        "g" | "gramme" | "grammes" | "gramos" => Some(n * 1000.0),
        "µg" | "mcg" | "microgrammes" | "microgramos" => Some(n / 1000.0),
        _ => None,
    }
}

impl Catalogue {
    pub fn from_tsv(tsv: &str) -> Self {
        let mut c = Catalogue::default();
        for line in tsv.lines() {
            if let Some(h) = line.strip_prefix('#') {
                c.header = h.trim().to_string();
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 6 {
                continue;
            }
            let p = Product {
                gtin: f[0].to_string(),
                name: f[1].to_string(),
                ingredients: f[2]
                    .split(';')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect(),
                strength: f[3].to_string(),
                form: form_from_code(f[4]),
                prescription_only: f[5] == "1",
                strength_mg: f.get(6).and_then(|x| x.parse().ok()),
            };
            if !p.gtin.is_empty() {
                c.by_gtin.insert(p.gtin.clone(), c.products.len());
            }
            c.folded
                .push(fold(&format!("{} {}", p.name, p.ingredients.join(" "))));
            c.products.push(p);
        }
        c
    }

    pub fn from_deflated(bytes: &[u8]) -> Option<Self> {
        let raw =
            miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, 512 * 1024 * 1024).ok()?;
        Some(Self::from_tsv(std::str::from_utf8(&raw).ok()?))
    }

    pub fn len(&self) -> usize {
        self.products.len()
    }
    pub fn is_empty(&self) -> bool {
        self.products.is_empty()
    }

    pub fn by_code(&self, code: &str) -> Option<&Product> {
        let g = crate::gs1::to_gtin14(code)?;
        self.by_gtin.get(&g).map(|i| &self.products[*i])
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<&Product> {
        let q = fold(query);
        if q.len() < 2 {
            return vec![];
        }
        self.folded
            .iter()
            .enumerate()
            .filter(|(_, f)| matches(f, &q))
            .take(limit)
            .map(|(i, _)| &self.products[i])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_lookup() {
        let tsv = "# test\n03400930000019\tDOLIPRANE 1000 mg, comprimé\tparacetamol\t1000 mg\ttab\t0\t1000\n08470007127296\tIBUPROFENO 400\tibuprofeno\t400 mg\ttab\t1\t400\n";
        let raw = miniz_oxide::deflate::compress_to_vec(tsv.as_bytes(), 6);
        let c = Catalogue::from_deflated(&raw).unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c.header, "test");
        assert_eq!(
            c.by_code("3400930000019").unwrap().strength_mg,
            Some(1000.0)
        );
        assert!(c.by_code("8470007127296").unwrap().prescription_only);
        assert_eq!(c.search("doli 1000", 5).len(), 1);
    }

    #[test]
    fn heuristics() {
        assert_eq!(guess_form("comprimé pelliculé"), DosageForm::Tablet);
        assert_eq!(guess_form("collyre en solution"), DosageForm::EyeDrops);
        assert_eq!(guess_form("JARABE"), DosageForm::Syrup);
        assert_eq!(parse_strength_mg("1 g"), Some(1000.0));
        assert_eq!(parse_strength_mg("2,5 mg"), Some(2.5));
        assert_eq!(parse_strength_mg("2 mg/ml"), None);
    }
}
