//! Belgium: FAMHP/AFMPS SAM v2 (Source Authentique des Médicaments), `AMP-*.xml` of the full
//! export (XSD 5), streamed because the file is more than 1 GB of XML.
//!
//! Model: an AMP (medicine) has components (form, ingredients) and AMPPs (packs). Every element
//! is versioned by `<Data from=".." to="..">`; only the entry valid on the build date is used.
//! A pack is kept when the AMP and the AMPP are `AUTHORIZED` and the pack is commercialised.
//!
//! Pack codes (all stored in the `gtin14` column, comma separated, see `common::build_tsv`):
//! the FMD GTIN-14 (`FMDProductCode`, only for packs in the scope of the Falsified Medicines
//! Directive) first, then every current CNK (`Dmpp` with `codeType="CNK"`, 7 digits) left-padded
//! with zeros to 14 digits, which is what `gs1::parse` produces for a scanned CNK barcode.
//!
//! Licence: SAM reuse licence of the managers (AFMPS, CBIP, INAMI, FPS Economy), see
//! `docs/technical/catalogue.md`. The licence imposes attribution rules on the app.

use crate::common::{clean, norm_strength, Row};
use crate::es::entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::io::BufRead;

pub const SOURCE_PREFIX: &str = "AFMPS/FAMHP – SAM v2";
pub const LICENCE: &str =
    "Licence de réutilisation SAM (AFMPS, CBIP, INAMI, SPF Économie, 2023-06-08)";
pub const LICENCE_URL: &str =
    "https://www.inami.fgov.be/SiteCollectionDocuments/accord_licence_reutilisation_software_20230608.docx";
pub const BASE: &str = "https://www.vas.ehealth.fgov.be/websamcivics/samcivics/download/";
/// XSD version of the export (4 is frozen, 6 is not published yet).
pub const XSD: u32 = 5;

pub fn version_url() -> String {
    format!("{BASE}samv2-full-getLastVersion?xsd={XSD}")
}

pub fn zip_url(version: u32) -> String {
    format!("{BASE}samv2-download?type=FULL&xsd={XSD}&version={version}")
}

/// Delivery modes (`DeliveryModus` code) that are free of prescription; everything else
/// (M1, M2, M3, M4x, TD, R1...) is prescription-only. Combined codes ("M3+M44") are
/// prescription-only as soon as one part is.
const FREE_MODES: [&str; 5] = ["FD", "TF", "O", "O1", "FO"];

fn is_rx(code: &str) -> bool {
    !code.split('+').all(|p| FREE_MODES.contains(&p.trim()))
}

#[derive(Default)]
struct Ing {
    kind: String,
    value: String,
    unit: String,
    /// `StrengthDescription` ("EQUAL 3.0000 g/ 100.0000 mL"), used when there is no `Strength`.
    desc: String,
    extra: String,
    fr: String,
    nl: String,
}

#[derive(Default)]
struct Pack {
    status: String,
    commercialised: bool,
    gtin: String,
    modus: String,
    leaflet_fr: String,
    leaflet_nl: String,
    cnks: Vec<String>,
    /// Problème d'approvisionnement en cours (`SupplyProblem` valide à la date de build) :
    /// (début, fin prévue, raison FR, raison NL).
    supply: Option<(String, String, String, String)>,
}

#[derive(Default)]
struct Amp {
    current: bool,
    status: String,
    homeopathic: bool,
    name_fr: String,
    name_nl: String,
    form_fr: String,
    form_nl: String,
    ingredients: Vec<Ing>,
    packs: Vec<Pack>,
}

fn valid(from: &str, to: &str, today: &str) -> bool {
    (from.is_empty() || from <= today) && (to.is_empty() || to >= today)
}

fn attr(e: &BytesStart, name: &str) -> String {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == name.as_bytes())
        .and_then(|a| {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
        .unwrap_or_default()
}

/// Leaflet file id from a link `https://app.fagg-afmps.be/pharma-status/api/files/<24 hex>`.
fn leaflet_id(url: &str) -> String {
    let id = url.trim().rsplit('/').next().unwrap_or("");
    if id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
        id.to_ascii_lowercase()
    } else {
        String::new()
    }
}

/// UCUM-ish unit of the export -> readable unit ("ug/mL" -> "µg/ml").
fn unit_label(u: &str) -> String {
    let u = if let Some(rest) = u.strip_prefix("ug") {
        format!("\u{b5}g{rest}")
    } else {
        u.to_string()
    };
    u.replace("mL", "ml")
        .replace("[iU]", "UI")
        .replace(['{', '}', '[', ']', '\''], "")
}

/// "1000.0000 ug/mL" -> "1000 µg/ml".
fn with_unit(s: &str) -> String {
    let s = s.trim();
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(s.len());
    let (num, unit) = s.split_at(end);
    norm_strength(&format!("{num} {}", unit_label(unit.trim())))
}

/// "EQUAL 3.0000 g/ 100.0000 mL" -> "3 g/100 ml" ("EQUAL 5 mg/ 1 mL" -> "5 mg/ml").
/// Other descriptions ("Quantum satis", free text) give `None`.
fn desc_strength(d: &str) -> Option<String> {
    let (num, den) = d.trim().strip_prefix("EQUAL ")?.split_once('/')?;
    let (num, den) = (with_unit(num), with_unit(den));
    let den = den.strip_prefix("1 ").unwrap_or(&den);
    (!num.is_empty() && !den.is_empty()).then(|| format!("{num}/{den}"))
}

/// Colonne `supply` d'un problème d'approvisionnement SAM.
fn supply_field(sp: &Option<(String, String, String, String)>, today: &str) -> String {
    use pp_core::catalogue::{Supply, SupplyStatus};
    let Some((from, end, fr, nl)) = sp else {
        return String::new();
    };
    let d = |x: &str| chrono::NaiveDate::parse_from_str(x.get(..10).unwrap_or(x), "%Y-%m-%d").ok();
    Supply {
        status: SupplyStatus::Problem,
        since: d(from),
        until: d(end),
        as_of: d(today),
        // Texte tel que publié (pas de traduction, comme l'exige la licence SAM).
        note: clean(if fr.is_empty() { nl } else { fr }),
    }
    .to_field()
}

fn finish(a: Amp, today: &str) -> (usize, Vec<Row>) {
    let read = a.packs.len();
    if !a.current || a.status != "AUTHORIZED" {
        return (read, vec![]);
    }
    let name = if a.name_fr.is_empty() {
        a.name_nl.clone()
    } else {
        a.name_fr.clone()
    };
    let mut ingredients: Vec<String> = Vec::new();
    let mut strengths: Vec<String> = Vec::new();
    for i in a
        .ingredients
        .iter()
        .filter(|i| i.kind == "ACTIVE_SUBSTANCE")
    {
        let n = clean(if i.fr.is_empty() { &i.nl } else { &i.fr }).to_lowercase();
        if n.is_empty() || ingredients.contains(&n) {
            continue;
        }
        ingredients.push(n);
        let s = if a.homeopathic {
            // Dilution ("5 CH"); the numeric strength of a homeopathic stock is meaningless.
            clean(&i.extra)
        } else if !i.value.is_empty() {
            with_unit(&format!("{} {}", i.value, i.unit))
        } else {
            desc_strength(&i.desc).unwrap_or_default()
        };
        if !s.is_empty() {
            strengths.push(s);
        }
    }
    let mut rows = Vec::new();
    for p in a.packs {
        if p.status != "AUTHORIZED" || !p.commercialised {
            continue;
        }
        let mut codes: Vec<String> = Vec::new();
        if p.gtin.len() == 14 && p.gtin.bytes().all(|b| b.is_ascii_digit()) {
            codes.push(p.gtin.clone());
        }
        for c in &p.cnks {
            let k = format!("{c:0>14}");
            if !codes.contains(&k) {
                codes.push(k);
            }
        }
        if codes.is_empty() || name.is_empty() {
            continue;
        }
        let leaflet = if p.leaflet_fr.is_empty() && p.leaflet_nl.is_empty() {
            String::new()
        } else {
            format!("{}/{}", p.leaflet_fr, p.leaflet_nl)
        };
        rows.push(Row {
            gtin14: codes.join(","),
            name: name.clone(),
            ingredients: ingredients.clone(),
            // Infusion/dialysis solutions list a dozen salts: no usable single strength.
            strength: if strengths.len() <= 4 {
                strengths.join(" + ")
            } else {
                String::new()
            },
            form_text: format!("{} {}", a.form_fr, a.form_nl),
            rx: is_rx(&p.modus),
            leaflet,
            supply: supply_field(&p.supply, today),
        });
    }
    (read, rows)
}

/// Path below the root element equals `p` (all `Data` levels on the way are valid).
fn at(stack: &[Level], p: &[&str]) -> bool {
    stack.len() == p.len() + 1
        && stack.iter().all(|l| l.ok)
        && stack[1..].iter().zip(p).all(|(l, n)| l.name == *n)
}

struct Level {
    name: String,
    /// False for a `Data` element that is not valid on the build date.
    ok: bool,
}

/// Streaming parser state.
struct Parser<'a> {
    today: &'a str,
    stack: Vec<Level>,
    amp: Option<Amp>,
    ing: Option<Ing>,
    pack: Option<Pack>,
    /// (CNK, a valid `Data` entry was seen)
    dmpp: Option<(String, bool)>,
    rows: Vec<Row>,
    read: usize,
    sam_id: String,
}

impl Parser<'_> {
    fn start(&mut self, e: &BytesStart) {
        let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
        let mut ok = true;
        if name == "Data" {
            ok = valid(&attr(e, "from"), &attr(e, "to"), self.today);
        }
        self.stack.push(Level { name, ok });
        if self.stack.len() == 1 {
            self.sam_id = attr(e, "SamId");
        } else if at(&self.stack, &["Amp"]) {
            self.amp = Some(Amp::default());
        } else if at(&self.stack, &["Amp", "Data"]) {
            if let Some(a) = self.amp.as_mut() {
                a.current = true;
            }
        } else if at(
            &self.stack,
            &["Amp", "AmpComponent", "RealActualIngredient"],
        ) {
            self.ing = Some(Ing::default());
        } else if at(
            &self.stack,
            &[
                "Amp",
                "AmpComponent",
                "RealActualIngredient",
                "Data",
                "Strength",
            ],
        ) {
            if let Some(i) = self.ing.as_mut() {
                i.unit = attr(e, "unit");
            }
        } else if at(&self.stack, &["Amp", "Ampp"]) {
            self.pack = Some(Pack::default());
        } else if at(&self.stack, &["Amp", "Ampp", "Commercialization", "Data"]) {
            if let Some(p) = self.pack.as_mut() {
                p.commercialised = true;
            }
        } else if at(&self.stack, &["Amp", "Ampp", "Data", "DeliveryModus"]) {
            if let Some(p) = self.pack.as_mut() {
                p.modus = attr(e, "code");
            }
        } else if at(&self.stack, &["Amp", "Ampp", "SupplyProblem", "Data"]) {
            if let Some(p) = self.pack.as_mut() {
                p.supply = Some((attr(e, "from"), String::new(), String::new(), String::new()));
            }
        } else if at(&self.stack, &["Amp", "Ampp", "Dmpp"]) {
            if attr(e, "codeType") == "CNK" {
                self.dmpp = Some((attr(e, "code"), false));
            }
        } else if at(&self.stack, &["Amp", "Ampp", "Dmpp", "Data"]) {
            if let Some(d) = self.dmpp.as_mut() {
                d.1 = true;
            }
        }
    }

    fn text(&mut self, v: &str) {
        let v = v.trim();
        if v.is_empty() {
            return;
        }
        if let Some(a) = self.amp.as_mut() {
            if at(&self.stack, &["Amp", "Data", "Status"]) {
                a.status = v.into();
            } else if at(&self.stack, &["Amp", "Data", "MedicineType"]) {
                a.homeopathic = v == "HOMEOPATHIC";
            } else if at(&self.stack, &["Amp", "Data", "Name", "Fr"]) {
                a.name_fr = clean(v);
            } else if at(&self.stack, &["Amp", "Data", "Name", "Nl"]) {
                a.name_nl = clean(v);
            } else if a.form_fr.is_empty()
                && at(
                    &self.stack,
                    &[
                        "Amp",
                        "AmpComponent",
                        "Data",
                        "PharmaceuticalForm",
                        "Name",
                        "Fr",
                    ],
                )
            {
                a.form_fr = clean(v);
            } else if a.form_nl.is_empty()
                && at(
                    &self.stack,
                    &[
                        "Amp",
                        "AmpComponent",
                        "Data",
                        "PharmaceuticalForm",
                        "Name",
                        "Nl",
                    ],
                )
            {
                a.form_nl = clean(v);
            }
        }
        if let Some(i) = self.ing.as_mut() {
            const D: [&str; 4] = ["Amp", "AmpComponent", "RealActualIngredient", "Data"];
            fn sub<'a>(s: &[&'a str]) -> Vec<&'a str> {
                [&D[..], s].concat()
            }
            if at(&self.stack, &sub(&["Type"])) {
                i.kind = v.into();
            } else if at(&self.stack, &sub(&["Strength"])) {
                i.value = v.into();
            } else if at(&self.stack, &sub(&["StrengthDescription"])) {
                i.desc = v.into();
            } else if at(&self.stack, &sub(&["AdditionalInformation"])) {
                i.extra = v.into();
            } else if at(&self.stack, &sub(&["Substance", "Name", "Fr"])) {
                i.fr = v.into();
            } else if at(&self.stack, &sub(&["Substance", "Name", "Nl"])) {
                i.nl = v.into();
            }
        }
        if let Some(p) = self.pack.as_mut() {
            if at(&self.stack, &["Amp", "Ampp", "Data", "Status"]) {
                p.status = v.into();
            } else if at(&self.stack, &["Amp", "Ampp", "Data", "FMDProductCode"]) {
                p.gtin = v.into();
            } else if at(&self.stack, &["Amp", "Ampp", "Data", "LeafletLink", "Fr"]) {
                p.leaflet_fr = leaflet_id(v);
            } else if at(&self.stack, &["Amp", "Ampp", "Data", "LeafletLink", "Nl"]) {
                p.leaflet_nl = leaflet_id(v);
            } else if let Some(sp) = p.supply.as_mut() {
                const S: [&str; 4] = ["Amp", "Ampp", "SupplyProblem", "Data"];
                if at(&self.stack, &[&S[..], &["ExpectedEndOn"]].concat()) {
                    sp.1 = v.into();
                } else if at(&self.stack, &[&S[..], &["Reason", "Fr"]].concat()) {
                    sp.2 = v.into();
                } else if at(&self.stack, &[&S[..], &["Reason", "Nl"]].concat()) {
                    sp.3 = v.into();
                }
            }
        }
    }

    fn end(&mut self) {
        if at(
            &self.stack,
            &["Amp", "AmpComponent", "RealActualIngredient"],
        ) {
            if let (Some(i), Some(a)) = (self.ing.take(), self.amp.as_mut()) {
                a.ingredients.push(i);
            }
        } else if at(&self.stack, &["Amp", "Ampp", "Dmpp"]) {
            if let (Some((code, true)), Some(p)) = (self.dmpp.take(), self.pack.as_mut()) {
                if code.len() == 7 && code.bytes().all(|b| b.is_ascii_digit()) {
                    p.cnks.push(code);
                }
            }
            self.dmpp = None;
        } else if at(&self.stack, &["Amp", "Ampp"]) {
            if let (Some(p), Some(a)) = (self.pack.take(), self.amp.as_mut()) {
                a.packs.push(p);
            }
        } else if at(&self.stack, &["Amp"]) {
            if let Some(a) = self.amp.take() {
                let (read, rows) = finish(a, self.today);
                self.read += read;
                self.rows.extend(rows);
            }
        }
        self.stack.pop();
    }
}

/// Returns (rows, packs read, SamId of the export). `today` is `YYYY-MM-DD`.
pub fn parse<R: BufRead>(src: R, today: &str) -> Result<(Vec<Row>, usize, String), String> {
    let mut rd = Reader::from_reader(src);
    rd.config_mut().expand_empty_elements = true;
    let mut buf = Vec::new();
    let mut p = Parser {
        today,
        stack: Vec::new(),
        amp: None,
        ing: None,
        pack: None,
        dmpp: None,
        rows: Vec::new(),
        read: 0,
        sam_id: String::new(),
    };
    let mut text = String::new();
    loop {
        match rd.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Start(e) => {
                text.clear();
                p.start(&e);
            }
            Event::Text(t) => text.push_str(&t.decode().map_err(|e| e.to_string())?),
            Event::GeneralRef(r) => text.push_str(&entity(&r.decode().map_err(|e| e.to_string())?)),
            Event::End(_) => {
                let t = std::mem::take(&mut text);
                p.text(&t);
                p.end();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok((p.rows, p.read, p.sam_id))
}

/// `E.20261201_140001` -> `2026-12-01`.
pub fn sam_date(sam_id: &str) -> Option<String> {
    let d = sam_id.strip_prefix("E.")?.get(..8)?;
    d.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..8]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::{build_tsv, deflate};
    use pp_core::catalogue::Catalogue;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<ns4:ExportActualMedicines xmlns="urn:a" xmlns:ns2="urn:core" xmlns:ns4="urn:export" xmlns:ns5="urn:ref" version="5.0" SamId="E.20261201_140001">
 <ns4:Amp vmpCode="1" code="SAM000001-00">
  <ns4:Data from="2020-01-01">
   <OfficialName>Dafalgan Forte 1 g</OfficialName><Status>AUTHORIZED</Status>
   <Name><ns2:Fr>Dafalgan Forte 1 g &amp; co</ns2:Fr><ns2:Nl>Dafalgan Forte 1 g</ns2:Nl></Name>
   <MedicineType>ALLOPATHIC</MedicineType>
   <ns4:Company actorNr="1"><ns4:Data from="2020-01-01"><Denomination>X</Denomination></ns4:Data></ns4:Company>
  </ns4:Data>
  <ns4:Data from="2019-01-01" to="2019-12-31"><Status>REVOKED</Status><Name><ns2:Fr>Old name</ns2:Fr></Name></ns4:Data>
  <ns4:AmpComponent sequenceNr="1">
   <ns4:Data from="2020-01-01"><ns4:PharmaceuticalForm code="85"><ns5:Name><ns2:Fr>Comprimé effervescent</ns2:Fr><ns2:Nl>Bruistablet</ns2:Nl></ns5:Name></ns4:PharmaceuticalForm>
    <Name><ns2:Fr>ignored</ns2:Fr></Name></ns4:Data>
   <ns4:RealActualIngredient rank="1">
    <ns4:Data from="2020-01-01"><Type>ACTIVE_SUBSTANCE</Type><Strength unit="mg">1000.0000</Strength>
     <ns4:Substance code="4"><ns5:Name><ns2:Fr>Paracétamol</ns2:Fr><ns2:Nl>Paracetamol</ns2:Nl></ns5:Name></ns4:Substance></ns4:Data>
   </ns4:RealActualIngredient>
   <ns4:RealActualIngredient rank="2">
    <ns4:Data from="2020-01-01"><Type>EXCIPIENT</Type><ns4:Substance code="5"><ns5:Name><ns2:Fr>Sorbitol</ns2:Fr></ns5:Name></ns4:Substance></ns4:Data>
   </ns4:RealActualIngredient>
  </ns4:AmpComponent>
  <ns4:Ampp ctiExtended="000001-01">
   <ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status>
    <LeafletLink><ns2:Fr>https://app.fagg-afmps.be/pharma-status/api/files/655E0957e524702e9be51746</ns2:Fr><ns2:Nl>https://app.fagg-afmps.be/pharma-status/api/files/655e0962e524702e9be5174e</ns2:Nl></LeafletLink>
    <FMDProductCode>05407010890013</FMDProductCode>
    <ns4:DeliveryModus code="TF"><ns5:Description><ns2:Fr>Délivrance libre</ns2:Fr></ns5:Description></ns4:DeliveryModus>
   </ns4:Data>
   <ns4:Commercialization><ns4:Data from="2020-02-01"/></ns4:Commercialization>
   <ns4:SupplyProblem><ns4:Data from="2026-11-20"><ExpectedEndOn>2027-01-31</ExpectedEndOn><ReportedOn>2026-11-19</ReportedOn>
    <Reason><ns2:Fr>Problème de production</ns2:Fr><ns2:Nl>Productieprobleem</ns2:Nl></Reason></ns4:Data></ns4:SupplyProblem>
   <ns4:Dmpp ProductId="a" deliveryEnvironment="P" code="4757811" codeType="CNK"><ns4:Data from="2020-01-01"><Price>3</Price></ns4:Data></ns4:Dmpp>
   <ns4:Dmpp ProductId="b" deliveryEnvironment="H" code="4757829" codeType="CNK"><ns4:Data from="2020-01-01" to="2021-01-01"/></ns4:Dmpp>
   <ns4:Dmpp ProductId="c" deliveryEnvironment="A" code="4757837" codeType="CNK"><ns4:Data from="2020-01-01"/></ns4:Dmpp>
  </ns4:Ampp>
  <ns4:Ampp ctiExtended="000001-02">
   <ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status><ns4:DeliveryModus code="M1"/></ns4:Data>
   <ns4:Dmpp ProductId="d" deliveryEnvironment="P" code="1111111" codeType="CNK"><ns4:Data from="2020-01-01"/></ns4:Dmpp>
  </ns4:Ampp>
 </ns4:Amp>
 <ns4:Amp code="SAM000002-00">
  <ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status><MedicineType>ALLOPATHIC</MedicineType><Name><ns2:Fr>Ibuprofen Test 400 mg</ns2:Fr></Name></ns4:Data>
  <ns4:AmpComponent sequenceNr="1">
   <ns4:Data from="2020-01-01"><ns4:PharmaceuticalForm code="1"><ns5:Name><ns2:Fr>Comprimé pelliculé</ns2:Fr></ns5:Name></ns4:PharmaceuticalForm></ns4:Data>
   <ns4:RealActualIngredient rank="1"><ns4:Data from="2020-01-01"><Type>ACTIVE_SUBSTANCE</Type><Strength unit="mg">400.0000</Strength>
    <ns4:Substance code="9"><ns5:Name><ns2:Fr>Ibuprofène</ns2:Fr></ns5:Name></ns4:Substance></ns4:Data></ns4:RealActualIngredient>
  </ns4:AmpComponent>
  <ns4:Ampp ctiExtended="000002-01">
   <ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status><FMDProductCode>05400000000015</FMDProductCode><ns4:DeliveryModus code="M44+M5"/></ns4:Data>
   <ns4:Commercialization><ns4:Data from="2020-01-01"/></ns4:Commercialization>
   <ns4:Dmpp ProductId="e" deliveryEnvironment="P" code="0046128" codeType="CNK"><ns4:Data from="2020-01-01"/></ns4:Dmpp>
  </ns4:Ampp>
 </ns4:Amp>
 <ns4:Amp code="SAM000003-00">
  <ns4:Data from="2020-01-01"><Status>REVOKED</Status><Name><ns2:Fr>Revoked</ns2:Fr></Name></ns4:Data>
  <ns4:Ampp><ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status></ns4:Data>
   <ns4:Commercialization><ns4:Data from="2020-01-01"/></ns4:Commercialization>
   <ns4:Dmpp code="2222222" codeType="CNK"><ns4:Data from="2020-01-01"/></ns4:Dmpp></ns4:Ampp>
 </ns4:Amp>
 <ns4:Amp code="SAM000004-00">
  <ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status><MedicineType>HOMEOPATHIC</MedicineType><Name><ns2:Fr>Arnica 5 CH</ns2:Fr></Name></ns4:Data>
  <ns4:AmpComponent sequenceNr="1">
   <ns4:Data from="2020-01-01"><ns4:PharmaceuticalForm code="239"><ns5:Name><ns2:Fr>Granules</ns2:Fr></ns5:Name></ns4:PharmaceuticalForm></ns4:Data>
   <ns4:RealActualIngredient rank="1"><ns4:Data from="2020-01-01"><Type>ACTIVE_SUBSTANCE</Type><Strength unit="%">1.0000</Strength><AdditionalInformation>5 CH</AdditionalInformation>
    <ns4:Substance code="9"><ns5:Name><ns2:Fr>Arnica Montana</ns2:Fr></ns5:Name></ns4:Substance></ns4:Data></ns4:RealActualIngredient>
  </ns4:AmpComponent>
  <ns4:Ampp><ns4:Data from="2020-01-01"><Status>AUTHORIZED</Status><ns4:DeliveryModus code="FD"/></ns4:Data>
   <ns4:Commercialization><ns4:Data from="2020-01-01"/></ns4:Commercialization>
   <ns4:Dmpp code="3333333" codeType="CNK"><ns4:Data from="2020-01-01"/></ns4:Dmpp></ns4:Ampp>
 </ns4:Amp>
</ns4:ExportActualMedicines>"#;

    #[test]
    fn parses_fixture() {
        let (rows, read, id) = parse(XML.as_bytes(), "2026-12-01").unwrap();
        assert_eq!(id, "E.20261201_140001");
        assert_eq!(sam_date(&id).as_deref(), Some("2026-12-01"));
        // 2 packs of Dafalgan + 1 ibuprofen + 1 revoked + 1 homeopathic
        assert_eq!(read, 5);
        // Dafalgan pack 2 is not commercialised, the revoked AMP is dropped.
        assert_eq!(rows.len(), 3);
        let d = &rows[0];
        // GTIN first, then the current CNKs (the hospital one expired in 2021).
        assert_eq!(d.gtin14, "05407010890013,00000004757811,00000004757837");
        assert_eq!(d.name, "Dafalgan Forte 1 g & co");
        assert_eq!(d.ingredients, vec!["paracétamol"]);
        assert_eq!(d.strength, "1000 mg");
        assert!(!d.rx);
        assert_eq!(
            d.leaflet,
            "655e0957e524702e9be51746/655e0962e524702e9be5174e"
        );
        // SupplyProblem valide à la date de build : raison FR telle que publiée.
        assert_eq!(
            d.supply,
            "P|2026-11-20|2027-01-31|2026-12-01|Problème de production"
        );
        assert!(rows[1].supply.is_empty());
        let i = &rows[1];
        assert_eq!(i.gtin14, "05400000000015,00000000046128");
        assert!(i.rx);
        assert_eq!(i.leaflet, "");
        let h = &rows[2];
        assert_eq!((h.strength.as_str(), h.rx), ("5 CH", false));
        // Same fixture, earlier date: the 2019 revoked name is the valid one -> nothing kept.
        assert!(parse(XML.as_bytes(), "2019-06-01").unwrap().0.is_empty());
    }

    #[test]
    fn rx_modes() {
        assert!(is_rx("M1") && is_rx("TD") && is_rx("M3+M44") && is_rx("R1+T"));
        assert!(!is_rx("FD") && !is_rx("TF") && !is_rx("O") && !is_rx("FO"));
    }

    #[test]
    fn strength_descriptions() {
        assert_eq!(
            desc_strength("EQUAL 3.0000 g/ 100.0000 mL").as_deref(),
            Some("3 g/100 ml")
        );
        assert_eq!(
            desc_strength("EQUAL 5.0000 mg/ 1.0000 mL").as_deref(),
            Some("5 mg/ml")
        );
        assert_eq!(
            desc_strength("EQUAL 25.0000 ug/ 0.5000 mL").as_deref(),
            Some("25 \u{b5}g/0.5 ml")
        );
        assert_eq!(desc_strength("Quantum satis"), None);
        assert_eq!(with_unit("1000.0000 mg"), "1000 mg");
        assert_eq!(with_unit("2.5000 ug/mL"), "2.5 \u{b5}g/ml");
    }

    #[test]
    fn units() {
        assert_eq!(unit_label("ug/mL"), "\u{b5}g/ml");
        assert_eq!(unit_label("[iU]/mL"), "UI/ml");
        assert_eq!(unit_label("ug/{dose}"), "\u{b5}g/dose");
    }

    #[test]
    fn lookups_by_gtin_and_cnk() {
        let (rows, read, _) = parse(XML.as_bytes(), "2026-12-01").unwrap();
        let b = build_tsv(rows, read, SOURCE_PREFIX, LICENCE, "2026-12-01", "BE");
        assert_eq!(b.stats.kept, 3);
        let c = Catalogue::from_deflated(&deflate(&b.tsv)).unwrap();
        assert_eq!(c.country, "BE");
        // One product per row (a search finds it once), any of its codes finds it.
        assert_eq!(c.len(), 3);
        assert_eq!(c.search("dafalgan", 10).len(), 1);
        for code in ["5407010890013", "05407010890013", "4757811", "4757837"] {
            let p = c.by_code(code).unwrap_or_else(|| panic!("{code}"));
            assert_eq!(p.name, "Dafalgan Forte 1 g & co");
            assert_eq!(p.strength_mg, Some(1000.0));
        }
        // What a scan of a CNK barcode produces (pp_core::gs1::parse) resolves too.
        let scan = pp_core::gs1::parse("0046128");
        let p = c.by_code(&scan.gtin).unwrap();
        assert_eq!(p.name, "Ibuprofen Test 400 mg");
        assert!(p.prescription_only);
        assert_eq!(p.gtin, "05400000000015");
        assert!(c.by_code("4757829").is_none());
        let url = c.by_code("4757811").unwrap().leaflet_url().unwrap();
        assert_eq!(
            url,
            "https://app.fagg-afmps.be/pharma-status/api/files/655e0957e524702e9be51746"
        );
    }
}
