//! Read-only medicine catalogue built from official open data (see
//! `tools/catalogue-builder` and `docs/technical/catalogue.md`).
//!
//! Shipped per country as a DEFLATE-compressed TSV:
//! `gtin14 \t name \t ingredients(;) \t strength \t form \t rx(0|1) \t strength_mg \t leaflet`
//! The first line is a `#` header with source and date (format 2 adds `| country XX`).
//!
//! `leaflet` (format 2, optional: older files stop at `strength_mg`) is the source identifier
//! of the official patient leaflet, see [`leaflet_url`]:
//! FR = CIS code, ES = CIMA `nregistro`, IT = `<codice SIS>/<AIC6>`, BE = `<FR file id>/<NL file id>`.
//!
//! `supply` (format 3, optional) is the official supply status of the pack, see [`Supply`]:
//! FR = BDPM `CIS_CIP_Dispo_Spec`, ES = AEMPS CIMA `psuministro`.
//!
//! The first column may list several codes of one product separated by commas (Belgium: GTIN-14,
//! then the CNK codes left-padded to 14 digits); each one is a lookup key and `Product::gtin`
//! is the first.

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
    /// ISO country of the catalogue the product comes from ("FR", "ES", "IT", "BE"; "" if unknown).
    pub country: &'static str,
    /// Official supply status (shortage, tension…), when the agency lists one.
    pub supply: Option<Supply>,
}

/// Statut d'approvisionnement publié par l'autorité du pays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplyStatus {
    /// FR « Rupture de stock » (code 1).
    Shortage,
    /// FR « Tension d'approvisionnement » (code 2).
    Tension,
    /// FR « Arrêt de commercialisation » (code 3).
    Stopped,
    /// FR « Remise à disposition » (code 4).
    Restored,
    /// ES : problème d'approvisionnement signalé à l'AEMPS (CIMA `psuministro`).
    Problem,
}

impl SupplyStatus {
    pub fn letter(self) -> char {
        match self {
            Self::Shortage => 'R',
            Self::Tension => 'T',
            Self::Stopped => 'A',
            Self::Restored => 'D',
            Self::Problem => 'P',
        }
    }
    pub fn from_letter(c: &str) -> Option<Self> {
        Some(match c {
            "R" => Self::Shortage,
            "T" => Self::Tension,
            "A" => Self::Stopped,
            "D" => Self::Restored,
            "P" => Self::Problem,
            _ => return None,
        })
    }
    /// i18n key of the status label.
    pub fn key(self) -> &'static str {
        match self {
            Self::Shortage => "supply.shortage",
            Self::Tension => "supply.tension",
            Self::Stopped => "supply.stopped",
            Self::Restored => "supply.restored",
            Self::Problem => "supply.problem",
        }
    }
}

/// Colonne `supply` : `statut|depuis|jusqu'au|données du|note`, dates AAAA-MM-JJ
/// (vides si inconnues). `note` = page officielle (FR, ANSM) ou observation de l'AEMPS (ES).
#[derive(Debug, Clone, PartialEq)]
pub struct Supply {
    pub status: SupplyStatus,
    pub since: Option<chrono::NaiveDate>,
    pub until: Option<chrono::NaiveDate>,
    /// Date des données de l'autorité (date de construction du catalogue).
    pub as_of: Option<chrono::NaiveDate>,
    pub note: String,
}

impl Supply {
    pub fn parse(s: &str) -> Option<Self> {
        let mut f = s.trim().splitn(5, '|');
        let status = SupplyStatus::from_letter(f.next()?)?;
        let date = |x: Option<&str>| {
            x.and_then(|d| chrono::NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok())
        };
        Some(Self {
            status,
            since: date(f.next()),
            until: date(f.next()),
            as_of: date(f.next()),
            note: f.next().unwrap_or_default().trim().to_string(),
        })
    }

    pub fn to_field(&self) -> String {
        let d = |x: Option<chrono::NaiveDate>| x.map(|d| d.to_string()).unwrap_or_default();
        let note: String = self
            .note
            .chars()
            .map(|c| {
                if matches!(c, '\t' | '\n' | '\r') {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        format!(
            "{}|{}|{}|{}|{}",
            self.status.letter(),
            d(self.since),
            d(self.until),
            d(self.as_of),
            note.trim()
        )
    }

    /// Lien officiel à ouvrir (page ANSM), seulement s'il est en `https` sur un
    /// domaine de l'autorité.
    pub fn official_url(&self) -> Option<&str> {
        let n = self.note.as_str();
        (n.starts_with("https://ansm.sante.fr/") && !n.contains(char::is_whitespace)).then_some(n)
    }
}

impl Product {
    /// URL of the official patient leaflet (notice / prospecto / foglio illustrativo).
    pub fn leaflet_url(&self) -> Option<String> {
        leaflet_url(self.country, &self.leaflet)
    }

    /// Like [`Product::leaflet_url`], in the user's language when the source has several
    /// (Belgium: `"nl"` gives the Dutch leaflet, anything else the French one).
    pub fn leaflet_url_lang(&self, lang: &str) -> Option<String> {
        leaflet_url_lang(self.country, &self.leaflet, lang)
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

/// Belgian SAM v2 reuse licence (AFMPS, CBIP, INAMI, SPF Economie, 2023-06-08).
pub const SAM_LICENCE_URL_FR: &str =
    "https://www.inami.fgov.be/SiteCollectionDocuments/accord_licence_reutilisation_software_20230608.docx";
pub const SAM_LICENCE_URL_NL: &str =
    "https://www.inami.fgov.be/SiteCollectionDocuments/hergebuikerslicentieovereenkomst_software_20230608.docx";

/// SAM export version and date ("12757", "2026-12-01") read from a Belgian catalogue header
/// ("AFMPS/FAMHP – SAM v2 (export 12757 du 2026-12-01, XSD 5) | …"). The licence requires
/// both to be shown wherever SAM data is displayed.
pub fn sam_version(header: &str) -> Option<(String, String)> {
    let rest = &header[header.find("export ")? + 7..];
    let version: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let rest = &rest[rest.find(" du ")? + 4..];
    let date: String = rest.chars().take(10).collect();
    let ok = !version.is_empty() && date.len() == 10 && date.as_bytes()[4] == b'-';
    ok.then_some((version, date))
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

/// Catalogue country codes. `EU` is a pseudo-country: the supplements and parapharmacy
/// catalogue (Open Food Facts), shared by all users; it has no leaflet links.
pub fn country_code(cc: &str) -> Option<&'static str> {
    match cc.trim().to_ascii_uppercase().as_str() {
        "FR" => Some("FR"),
        "ES" => Some("ES"),
        "IT" => Some("IT"),
        "EU" => Some("EU"),
        "BE" => Some("BE"),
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
        } else if h.starts_with("Open Food Facts") {
            "EU"
        } else if h.starts_with("AFMPS") {
            "BE"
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
/// - BE (FAMHP/AFMPS SAM v2, `<FR file id>/<NL file id>`, 24 hex digits each, one side may be
///   empty): PDF from the FAMHP "pharma-status" service, French unless `lang` is `nl`
///   (see [`leaflet_url_lang`]).
pub fn leaflet_url(country: &str, id: &str) -> Option<String> {
    leaflet_url_lang(country, id, "")
}

/// [`leaflet_url`] with the user's language (`fr`, `nl`...), used where the source has one
/// leaflet per language.
pub fn leaflet_url_lang(country: &str, id: &str, lang: &str) -> Option<String> {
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
        "BE" => {
            let (fr, nl) = id.split_once('/')?;
            let hex = |s: &str| s.len() == 24 && s.bytes().all(|b| b.is_ascii_hexdigit());
            let (first, second) = if lang.trim().eq_ignore_ascii_case("nl") {
                (nl, fr)
            } else {
                (fr, nl)
            };
            [first, second]
                .into_iter()
                .find(|s| hex(s))
                .map(|f| format!("https://app.fagg-afmps.be/pharma-status/api/files/{f}"))
        }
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
                gtin: f[0].split(',').next().unwrap_or_default().to_string(),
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
                supply: f.get(8).and_then(|x| Supply::parse(x)),
            };
            // Several codes for one product (BE: GTIN, CNK...): `gtin` keeps the first.
            for code in f[0].split(',').filter(|s| !s.is_empty()) {
                c.by_gtin.insert(code.to_string(), c.products.len());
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

    /// Append the products of `other` whose GTIN is not already present (national catalogue
    /// first, supplements after). Products keep their own `country`.
    pub fn merge_missing(&mut self, other: Catalogue) {
        for (p, f) in other.products.into_iter().zip(other.folded) {
            if p.gtin.is_empty() || self.by_gtin.contains_key(&p.gtin) {
                continue;
            }
            self.by_gtin.insert(p.gtin.clone(), self.products.len());
            self.folded.push(f);
            self.products.push(p);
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

    /// Produit dont l'identifiant de notice officielle est `id`, dans le pays
    /// `country` (QR officiel d'une boîte). Belgique : `id` peut être l'un des
    /// deux fichiers `FR/NL`. Parcours linéaire : appelé une fois par scan.
    pub fn by_leaflet(&self, country: &str, id: &str) -> Option<&Product> {
        let id = id.trim();
        if id.is_empty() {
            return None;
        }
        self.products.iter().find(|p| {
            p.country.eq_ignore_ascii_case(country)
                && (p.leaflet.eq_ignore_ascii_case(id)
                    || (p.country == "BE"
                        && p.leaflet
                            .split('/')
                            .any(|half| half.eq_ignore_ascii_case(id))))
        })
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
    fn supply_column() {
        let tsv = "# S | L | generated 2026-12-26 | 2 products | country FR\n03400930000019\tA\tx\t\ttab\t0\t\t61266250\tR|2026-12-22||2026-12-26|https://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments/x\n03400930000026\tB\tx\t\ttab\t0\t\t61266251\t\n";
        let c = Catalogue::from_tsv(tsv);
        let s = c.by_code("3400930000019").unwrap().supply.clone().unwrap();
        assert_eq!(s.status, SupplyStatus::Shortage);
        assert_eq!(s.since, chrono::NaiveDate::from_ymd_opt(2026, 12, 22));
        assert_eq!(s.until, None);
        assert_eq!(s.as_of, chrono::NaiveDate::from_ymd_opt(2026, 12, 26));
        assert!(s.official_url().is_some());
        assert_eq!(Supply::parse(&s.to_field()), Some(s));
        assert!(c.by_code("3400930000026").unwrap().supply.is_none());
        let es =
            Supply::parse("P|2026-12-01|2027-02-01|2026-12-26|Existe otro medicamento").unwrap();
        assert_eq!(es.official_url(), None);
        assert_eq!(Supply::parse("Z|||"), None);
        let tricky = Supply {
            note: "a\tb\nc".into(),
            ..es
        };
        assert!(!tricky.to_field().contains('\t'));
    }

    #[test]
    fn several_codes_per_product() {
        let tsv = "# S | L | generated 2026-12-01 | 1 products | country BE\n05407010890013,00000004757811\tDafalgan Forte 1 g\tparacétamol\t1000 mg\ttab\t0\t1000\t655e0957e524702e9be51746/655e0962e524702e9be5174e\n";
        let c = Catalogue::from_tsv(tsv);
        assert_eq!((c.len(), c.country), (1, "BE"));
        for code in ["5407010890013", "4757811", "00000004757811"] {
            let p = c.by_code(code).unwrap();
            assert_eq!(p.gtin, "05407010890013");
        }
        assert_eq!(c.search("dafalgan", 5).len(), 1);
        // QR officiel AFMPS : l'un ou l'autre fichier de notice retrouve le produit.
        for id in ["655e0962e524702e9be5174e", "655E0957E524702E9BE51746"] {
            assert_eq!(c.by_leaflet("BE", id).unwrap().gtin, "05407010890013");
        }
        assert!(c.by_leaflet("FR", "655e0962e524702e9be5174e").is_none());
        assert!(c.by_leaflet("BE", "").is_none());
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
        assert_eq!(leaflet_url("DE", "61266250"), None);
        // Belgium: `<FR>/<NL>` file ids, French by default, fallback to the other language.
        let (fr, nl) = ("655e0957e524702e9be51746", "655e0962e524702e9be5174e");
        let base = "https://app.fagg-afmps.be/pharma-status/api/files/";
        assert_eq!(
            leaflet_url("BE", &format!("{fr}/{nl}")),
            Some(format!("{base}{fr}"))
        );
        assert_eq!(
            leaflet_url_lang("be", &format!("{fr}/{nl}"), "nl"),
            Some(format!("{base}{nl}"))
        );
        assert_eq!(
            leaflet_url_lang("BE", &format!("/{nl}"), "fr"),
            Some(format!("{base}{nl}"))
        );
        assert_eq!(
            leaflet_url_lang("BE", &format!("{fr}/"), "nl"),
            Some(format!("{base}{fr}"))
        );
        assert_eq!(leaflet_url("BE", "/"), None);
        assert_eq!(leaflet_url("BE", fr), None);
        assert_eq!(leaflet_url("BE", "../../x/12"), None);
        assert_eq!(country_from_header("AFMPS/FAMHP – SAM v2 | x"), "BE");
        assert_eq!(country_from_header("AIFA – x | CC BY 4.0"), "IT");
        assert_eq!(country_from_header("x | country fr"), "FR");
        assert_eq!(country_from_header("unknown"), "");
        assert_eq!(country_from_header("Open Food Facts – x | ODbL 1.0"), "EU");
        assert_eq!(country_from_header("x | country EU"), "EU");

        let mut a = Catalogue::from_tsv("# AIFA | x | country IT\n00000000000001\tA\t\t\toth\t0\n");
        let b = Catalogue::from_tsv("# Open Food Facts | ODbL 1.0 | country EU\n00000000000001\tDup\t\t\toth\t0\n00000000000002\tLactibiane\t\t\toth\t0\n");
        a.merge_missing(b);
        assert_eq!(a.len(), 2);
        assert_eq!(a.by_code("1").unwrap().name, "A");
        let l = a.by_code("2").unwrap();
        assert_eq!(
            (l.name.as_str(), l.country, l.leaflet_url()),
            ("Lactibiane", "EU", None)
        );
        assert_eq!(a.search("lactib", 5).len(), 1);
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

    #[test]
    fn sam_version_from_header() {
        let h = "# AFMPS/FAMHP – SAM v2 (export 12757 du 2026-12-01, XSD 5) | Licence | generated 2026-12-01 | 3 products | country BE";
        assert_eq!(sam_version(h), Some(("12757".into(), "2026-12-01".into())));
        assert_eq!(sam_version("# ANSM | x | country FR"), None);
    }
}
