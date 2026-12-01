//! Read-only medicine catalogue built from official open data (see
//! `tools/catalogue-builder` and `docs/technical/catalogue.md`).
//!
//! Shipped per country as a DEFLATE-compressed TSV:
//! `gtin14 \t name \t ingredients(;) \t strength \t form \t rx(0|1) \t strength_mg \t leaflet`
//! The first line is a `#` header with source and date (format 2 adds `| country XX`).
//!
//! `leaflet` (format 2, optional: older files stop at `strength_mg`) is the source identifier
//! of the official patient leaflet, see [`leaflet_url`]:
//! FR = CIS code, ES = CIMA `nregistro`, IT = `<codice SIS>/<AIC6>`.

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
    /// Source identifier of the official patient leaflet (empty when unknown).
    pub leaflet: String,
    /// ISO country of the catalogue the product comes from ("FR", "ES", "IT"; "" if unknown).
    pub country: &'static str,
}

impl Product {
    /// URL of the official patient leaflet (notice / prospecto / foglio illustrativo).
    pub fn leaflet_url(&self) -> Option<String> {
        leaflet_url(self.country, &self.leaflet)
    }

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
    /// ISO country ("FR", "ES", "IT") read from the header; "" if unknown.
    pub country: &'static str,
    products: Vec<Product>,
    folded: Vec<String>,
    by_gtin: HashMap<String, usize>,
}

/// Countries whose leaflet links are known.
pub fn country_code(cc: &str) -> Option<&'static str> {
    match cc.trim().to_ascii_uppercase().as_str() {
        "FR" => Some("FR"),
        "ES" => Some("ES"),
        "IT" => Some("IT"),
        _ => None,
    }
}

/// Country from a catalogue header: explicit `| country XX` (format 2), otherwise the source.
fn country_from_header(h: &str) -> &'static str {
    let explicit = h
        .split('|')
        .find_map(|p| p.trim().strip_prefix("country "))
        .and_then(country_code);
    explicit.unwrap_or_else(|| {
        let h = h.trim_start();
        if h.starts_with("ANSM") {
            "FR"
        } else if h.starts_with("AEMPS") {
            "ES"
        } else if h.starts_with("AIFA") {
            "IT"
        } else {
            ""
        }
    })
}

fn digits(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

fn alnum(s: &str, max: usize) -> bool {
    (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Official patient leaflet URL for a catalogue `leaflet` identifier.
/// - FR (ANSM BDPM, CIS code): `…/medicament/<CIS>/extrait#tab-notice`
/// - ES (AEMPS CIMA, nregistro): `…/cima/dochtml/p/<nregistro>/P_<nregistro>.html`; parallel
///   imports (`…IP1`, non-numeric nregistro) only have the PDF `…/cima/pdfs/es/p/<n>/<n>_p.pdf`
/// - IT (AIFA Banca dati farmaci, `<SIS>/<AIC6>`): PDF from the AIFA "stampati" service.
pub fn leaflet_url(country: &str, id: &str) -> Option<String> {
    let id = id.trim();
    match country_code(country)? {
        "FR" if digits(id, 8, 8) => Some(format!(
            "https://base-donnees-publique.medicaments.gouv.fr/medicament/{id}/extrait#tab-notice"
        )),
        "ES" if digits(id, 1, 12) => Some(format!(
            "https://cima.aemps.es/cima/dochtml/p/{id}/P_{id}.html"
        )),
        "ES" if alnum(id, 24) => Some(format!(
            "https://cima.aemps.es/cima/pdfs/es/p/{id}/{id}_p.pdf"
        )),
        "IT" => {
            let (sis, aic6) = id.split_once('/')?;
            (digits(sis, 1, 8) && digits(aic6, 6, 6)).then(|| {
                format!(
                    "https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/{sis}/farmaci/{aic6}/stampati?ts=FI"
                )
            })
        }
        _ => None,
    }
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
                c.country = country_from_header(&c.header);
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
                leaflet: f.get(7).map(|x| x.trim().to_string()).unwrap_or_default(),
                country: c.country,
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

    /// Override the country (e.g. for an old file whose header does not name it).
    pub fn set_country(&mut self, cc: &str) {
        self.country = country_code(cc).unwrap_or("");
        for p in &mut self.products {
            p.country = self.country;
        }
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
    fn leaflet_column_is_optional() {
        // Format 1 (no leaflet column, no country token): country guessed from the source.
        let old = "# ANSM – Base | Licence | generated 2026-11-30 | 1 products\n03400930000019\tDOLIPRANE\tparacetamol\t1000 mg\ttab\t0\t1000\n";
        let c = Catalogue::from_tsv(old);
        let p = c.by_code("3400930000019").unwrap();
        assert_eq!((c.country, p.country, p.leaflet.as_str()), ("FR", "FR", ""));
        assert_eq!(p.strength_mg, Some(1000.0));
        assert_eq!(p.leaflet_url(), None);

        // Format 2: trailing leaflet column (also with an empty strength_mg) + country token.
        let new = "# Src | Lic | generated 2026-12-01 | 2 products | country ES\n08470007127296\tIBUPROFENO 400\tibuprofeno\t400 mg\ttab\t1\t400\t75395\n08470006000006\tX\t\t\toth\t0\t\t1171251010\n";
        let c = Catalogue::from_tsv(new);
        assert_eq!(c.country, "ES");
        let p = c.by_code("8470007127296").unwrap();
        assert_eq!(p.leaflet, "75395");
        assert_eq!(p.strength_mg, Some(400.0));
        assert_eq!(
            p.leaflet_url().as_deref(),
            Some("https://cima.aemps.es/cima/dochtml/p/75395/P_75395.html")
        );
        let q = c.by_code("08470006000006").unwrap();
        assert_eq!((q.strength_mg, q.leaflet.as_str()), (None, "1171251010"));

        let mut c = Catalogue::from_tsv(old);
        c.set_country("it");
        assert_eq!(c.by_code("3400930000019").unwrap().country, "IT");
        // A product still converts to a stock item.
        let now = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        assert_eq!(p.to_item(now).gtin, "08470007127296");
    }

    #[test]
    fn leaflet_urls() {
        assert_eq!(
            leaflet_url("FR", "61266250").as_deref(),
            Some("https://base-donnees-publique.medicaments.gouv.fr/medicament/61266250/extrait#tab-notice")
        );
        assert_eq!(
            leaflet_url("es", "1171251010").as_deref(),
            Some("https://cima.aemps.es/cima/dochtml/p/1171251010/P_1171251010.html")
        );
        assert_eq!(
            leaflet_url("IT", "219/012745").as_deref(),
            Some("https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/219/farmaci/012745/stampati?ts=FI")
        );
        assert_eq!(
            leaflet_url("ES", "3400935557506IP1").as_deref(),
            Some("https://cima.aemps.es/cima/pdfs/es/p/3400935557506IP1/3400935557506IP1_p.pdf")
        );
        assert_eq!(leaflet_url("FR", ""), None);
        assert_eq!(leaflet_url("FR", "6126625"), None);
        assert_eq!(leaflet_url("ES", "75395/../x"), None);
        assert_eq!(leaflet_url("IT", "012745"), None);
        assert_eq!(leaflet_url("IT", "219/12745"), None);
        assert_eq!(leaflet_url("BE", "61266250"), None);
        assert_eq!(country_from_header("AIFA – x | CC BY 4.0"), "IT");
        assert_eq!(country_from_header("x | country fr"), "FR");
        assert_eq!(country_from_header("unknown"), "");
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
