//! Spain: AEMPS Nomenclátor de prescripción (Prescripcion.xml + dictionaries).
//!
//! National code (CN, 6 digits) -> EAN-13 `847000` + CN + check digit; gtin14 = `0` + EAN-13.

use crate::common::{clean, gs1_check_digit, norm_strength, Row};
use pp_core::catalogue::guess_form;
use pp_core::model::DosageForm;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::io::BufRead;

pub const SOURCE_PREFIX: &str = "AEMPS – Nomenclátor de prescripción / CIMA";
pub const LICENCE: &str = "Reutilización con cita de la fuente (Aviso legal AEMPS)";
pub const LICENCE_URL: &str = "https://www.aemps.gob.es/aviso-legal/";
pub const ZIP_URL: &str = "https://listadomedicamentos.aemps.gob.es/prescripcion.zip";

pub fn ean13_from_cn(cn: &str) -> Option<String> {
    if cn.len() != 6 || !cn.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let body = format!("847000{cn}");
    let d = gs1_check_digit(&body);
    Some(format!("{body}{d}"))
}

/// Parse a simple dictionary: rows containing `key_tag` then `val_tag`.
pub fn parse_dict<R: BufRead>(
    src: R,
    key_tag: &str,
    val_tag: &str,
) -> Result<HashMap<String, String>, String> {
    let mut rd = Reader::from_reader(src);
    let (mut buf, mut cur, mut key) = (Vec::new(), String::new(), String::new());
    let mut text = String::new();
    let mut map = HashMap::new();
    loop {
        match rd.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Start(e) => {
                cur = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.decode().map_err(|e| e.to_string())?),
            Event::GeneralRef(r) => text.push_str(&entity(&r.decode().map_err(|e| e.to_string())?)),
            Event::End(_) => {
                let v = text.trim().to_string();
                if cur == key_tag {
                    key = v;
                } else if cur == val_tag && !key.is_empty() {
                    map.insert(std::mem::take(&mut key), v);
                }
                cur.clear();
                text.clear();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(map)
}

#[derive(Default)]
struct Pa {
    code: String,
    dose: String,
    unit: String,
}

#[derive(Default)]
struct Pack {
    cn: String,
    nregistro: String,
    has_leaflet: bool,
    name: String,
    comercializado: bool,
    receta: bool,
    special: bool,
    forma: String,
    pas: Vec<Pa>,
}

/// Returns (rows, packs read, listing date).
pub fn parse<R: BufRead>(
    src: R,
    pa_names: &HashMap<String, String>,
    forms: &HashMap<String, String>,
) -> Result<(Vec<Row>, usize, String), String> {
    let mut rd = Reader::from_reader(src);
    let mut buf = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut cur: Option<Pack> = None;
    let mut pa: Option<Pa> = None;
    let mut rows = Vec::new();
    let mut read = 0;
    let mut date = String::new();
    let mut text = String::new();
    loop {
        match rd.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Start(e) => {
                let n = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                match n.as_str() {
                    "prescription" => cur = Some(Pack::default()),
                    "composicion_pa" => pa = Some(Pa::default()),
                    _ => {}
                }
                stack.push(n);
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.decode().map_err(|e| e.to_string())?),
            Event::GeneralRef(r) => text.push_str(&entity(&r.decode().map_err(|e| e.to_string())?)),
            Event::End(_) => {
                let v = std::mem::take(&mut text);
                let v = v.trim();
                match (stack.last().map(String::as_str), cur.as_mut()) {
                    (Some("listprescriptiondate"), _) => date = v.to_string(),
                    (Some(tag), Some(c)) => match tag {
                        "cod_nacion" => c.cn = v.to_string(),
                        "nro_definitivo" => c.nregistro = v.to_string(),
                        // "No Disponible" when CIMA has no leaflet for the product.
                        "url_prosp" => c.has_leaflet = v.starts_with("http"),
                        "des_nomco" => c.name = v.to_string(),
                        "sw_comercializado" => c.comercializado = v == "1",
                        "sw_receta" => c.receta = v == "1",
                        "sw_psicotropo" | "sw_estupefaciente" => c.special |= v == "1",
                        "cod_forfar_simplificada" => c.forma = v.to_string(),
                        "cod_principio_activo" => {
                            if let Some(p) = pa.as_mut() {
                                p.code = v.to_string()
                            }
                        }
                        "dosis_pa" => {
                            if let Some(p) = pa.as_mut() {
                                p.dose = v.to_string()
                            }
                        }
                        "unidad_dosis_pa" => {
                            if let Some(p) = pa.as_mut() {
                                p.unit = v.to_string()
                            }
                        }
                        _ => {}
                    },
                    _ => {}
                }
                match stack.pop().as_deref() {
                    Some("composicion_pa") => {
                        if let (Some(p), Some(c)) = (pa.take(), cur.as_mut()) {
                            c.pas.push(p);
                        }
                    }
                    Some("prescription") => {
                        if let Some(c) = cur.take() {
                            read += 1;
                            if let Some(r) = finish(c, pa_names, forms) {
                                rows.push(r);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok((rows, read, date))
}

fn finish(
    c: Pack,
    pa_names: &HashMap<String, String>,
    forms: &HashMap<String, String>,
) -> Option<Row> {
    if !c.comercializado {
        return None;
    }
    let ean = ean13_from_cn(&c.cn)?;
    let mut ingredients = Vec::new();
    let mut strengths = Vec::new();
    for p in &c.pas {
        let Some(n) = pa_names.get(&p.code) else {
            continue;
        };
        let n = clean(n).to_lowercase();
        if ingredients.contains(&n) {
            continue;
        }
        ingredients.push(n);
        if !p.dose.is_empty() {
            strengths.push(norm_strength(&format!("{} {}", p.dose, p.unit)));
        }
    }
    // Simplified form dictionary first; the product name is only a fallback hint.
    let form_text = match forms.get(&c.forma) {
        Some(f) if guess_form(f) != DosageForm::Other => f.clone(),
        _ => c.name.clone(),
    };
    Some(Row {
        gtin14: format!("0{ean}"),
        name: c.name,
        ingredients,
        strength: strengths.join(" + "),
        form_text,
        rx: c.receta || c.special,
        // Numeric nregistro, or alphanumeric for parallel imports ("3400935557506IP1").
        leaflet: if c.has_leaflet
            && !c.nregistro.is_empty()
            && c.nregistro.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            c.nregistro
        } else {
            String::new()
        },
        supply: String::new(),
    })
}

/// Problèmes d'approvisionnement de l'AEMPS (CIMA REST `psuministro`, paginé).
pub const PSUM_URL: &str = "https://cima.aemps.es/cima/rest/psuministro";

fn ms_date(v: &serde_json::Value) -> Option<chrono::NaiveDate> {
    chrono::DateTime::from_timestamp_millis(v.as_i64()?)
        // Les dates CIMA sont des minuits heure de Madrid : +2 h évite la veille en UTC.
        .map(|d| (d + chrono::Duration::hours(2)).date_naive())
}

/// Ajoute les problèmes d'approvisionnement actifs (`activo`) aux lignes, par CN
/// (6 chiffres dans l'EAN `847000` + CN + clé). Retourne le nombre d'entrées actives.
pub fn apply_supply(
    rows: &mut [Row],
    pages: &[serde_json::Value],
    as_of: chrono::NaiveDate,
) -> usize {
    use pp_core::catalogue::{Supply, SupplyStatus};
    let mut by_cn: std::collections::HashMap<String, Supply> = std::collections::HashMap::new();
    for r in pages
        .iter()
        .filter_map(|p| p["resultados"].as_array())
        .flatten()
    {
        if r["activo"].as_bool() != Some(true) {
            continue;
        }
        let Some(cn) = r["cn"].as_str().map(str::trim) else {
            continue;
        };
        if cn.len() != 6 || !cn.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        by_cn.insert(
            cn.to_string(),
            Supply {
                status: SupplyStatus::Problem,
                since: ms_date(&r["fini"]),
                until: ms_date(&r["ffin"]),
                as_of: Some(as_of),
                note: crate::common::clean(r["observ"].as_str().unwrap_or_default()),
            },
        );
    }
    for row in rows.iter_mut() {
        if let Some(s) = pp_core::gs1::spanish_cn(&row.gtin14).and_then(|cn| by_cn.get(&cn)) {
            row.supply = s.to_field();
        }
    }
    by_cn.len()
}

/// Resolve an XML entity reference name (`amp`, `#233`, `#xE9`...).
pub(crate) fn entity(name: &str) -> String {
    match name {
        "amp" => "&".into(),
        "lt" => "<".into(),
        "gt" => ">".into(),
        "quot" => "\"".into(),
        "apos" => "'".into(),
        n => n
            .strip_prefix("#x")
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .or_else(|| n.strip_prefix('#').and_then(|d| d.parse().ok()))
            .and_then(char::from_u32)
            .map(String::from)
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supply_from_psuministro() {
        // Forme réelle de la réponse du 2026-12-26 (page 1), CN de l'Aspirina C.
        let page: serde_json::Value = serde_json::from_str(r#"{"totalFilas":2,"pagina":1,"tamanioPagina":200,"resultados":[
            {"cn":"712729","nombre":"X","tipoProblemaSuministro":5,"fini":1797980400000,"ffin":1802386800000,"activo":true,"observ":"Existe/n otro/s medicamento/s con el mismo principio activo."},
            {"cn":"700331","nombre":"Y","tipoProblemaSuministro":5,"fini":1797980400000,"activo":false,"observ":""}]}"#).unwrap();
        let mut rows = vec![
            Row {
                gtin14: "08470007127291".into(),
                ..Default::default()
            },
            Row {
                gtin14: "08470007003311".into(),
                ..Default::default()
            },
        ];
        let as_of = chrono::NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        assert_eq!(apply_supply(&mut rows, &[page], as_of), 1);
        let s = pp_core::catalogue::Supply::parse(&rows[0].supply).unwrap();
        assert_eq!(s.since, chrono::NaiveDate::from_ymd_opt(2026, 12, 23));
        assert_eq!(s.until, chrono::NaiveDate::from_ymd_opt(2027, 2, 12));
        assert!(s.note.starts_with("Existe"));
        assert!(rows[1].supply.is_empty(), "inactive entries are ignored");
    }
    use pp_core::gs1::gtin_checksum_ok;

    #[test]
    fn ean_from_cn() {
        let e = ean13_from_cn("600000").unwrap();
        assert_eq!(e.len(), 13);
        assert!(e.starts_with("847000600000"));
        assert!(gtin_checksum_ok(&e));
        assert!(gtin_checksum_ok(&format!("0{e}")));
        assert!(ean13_from_cn("12").is_none());
    }

    #[test]
    fn parses_fixture() {
        let dict = r#"<?xml version="1.0"?><d xmlns="x"><principiosactivos><nroprincipioactivo>160</nroprincipioactivo><codigoprincipioactivo>A</codigoprincipioactivo><principioactivo>IBUPROFENO</principioactivo></principiosactivos></d>"#;
        let names = parse_dict(dict.as_bytes(), "nroprincipioactivo", "principioactivo").unwrap();
        assert_eq!(names["160"], "IBUPROFENO");
        let xml = r#"<?xml version="1.0"?><aemps_prescripcion xmlns="x"><header><listprescriptiondate>2026-11-30</listprescriptiondate></header>
<prescription><cod_nacion>600000</cod_nacion><nro_definitivo>66337</nro_definitivo><des_nomco>IBUPROFENO X 400 mg COMPRIMIDOS</des_nomco><sw_receta>1</sw_receta><sw_comercializado>1</sw_comercializado><url_prosp>https://cima.aemps.es/cima/pdfs/es/p/66337/66337_p.pdf</url_prosp>
<formasfarmaceuticas><cod_forfar_simplificada>10</cod_forfar_simplificada><composicion_pa><cod_principio_activo>160</cod_principio_activo><dosis_pa>400</dosis_pa><unidad_dosis_pa>mg</unidad_dosis_pa></composicion_pa></formasfarmaceuticas></prescription>
<prescription><cod_nacion>600017</cod_nacion><des_nomco>NO COMERC</des_nomco><sw_comercializado>0</sw_comercializado></prescription></aemps_prescripcion>"#;
        let forms = HashMap::from([("10".to_string(), "COMPRIMIDO".to_string())]);
        let (rows, read, date) = parse(xml.as_bytes(), &names, &forms).unwrap();
        assert_eq!((read, rows.len(), date.as_str()), (2, 1, "2026-11-30"));
        assert!(gtin_checksum_ok(&rows[0].gtin14));
        assert_eq!(rows[0].strength, "400 mg");
        assert_eq!(rows[0].ingredients, vec!["ibuprofeno"]);
        assert!(rows[0].rx);
        assert_eq!(rows[0].leaflet, "66337");
    }

    #[test]
    fn entities_are_resolved() {
        let xml = "<root><row><k>1</k><v>A &amp; B &#233;t&#xE9;</v></row></root>";
        let m = parse_dict(xml.as_bytes(), "k", "v").unwrap();
        assert_eq!(m["1"], "A & B été");
    }
}
