//! Italy: AIFA open data (confezioni.csv).
//!
//! Italian packs only carry the 9-digit AIC code. We store it left-padded with zeros to 14
//! digits, which is exactly how the app normalises numeric codes (`gs1::to_gtin14`), so a scan or
//! manual entry of the AIC resolves to the same key. (Real EAN barcodes of Italian boxes are
//! not part of the open data.)

use crate::common::{clean, decode_text, Row};

pub const SOURCE: &str = "AIFA – Agenzia Italiana del Farmaco, open data";
pub const LICENCE: &str = "CC BY 4.0";
pub const LICENCE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
pub const URL: &str = "https://drive.aifa.gov.it/farmaci/confezioni.csv";

/// Strength at the start of the pack description's first segment ("500 MG COMPRESSE-10 ..."),
/// or after a short leading word ("BAMBINI 250 MG SUPPOSTE"). Returns e.g. "500 mg".
pub fn strength_from_description(d: &str) -> String {
    let first = d.split(" - ").next().unwrap_or(d);
    let first = first.split('-').next().unwrap_or(first);
    let words: Vec<&str> = first.split_whitespace().take(4).collect();
    for (i, w) in words.iter().enumerate() {
        let n = w.replace(',', ".");
        if n.is_empty()
            || !n.chars().all(|c| c.is_ascii_digit() || c == '.')
            || !n.chars().next().is_some_and(|c| c.is_ascii_digit())
        {
            continue;
        }
        let Some(unit) = words.get(i + 1) else {
            continue;
        };
        let u = unit.to_lowercase();
        let u = u.trim_end_matches(',');
        let ok = matches!(u, "mg" | "mcg" | "µg" | "ui" | "u.i.") || (u == "g" && i == 0);
        if ok {
            let u = if u == "ui" || u == "u.i." {
                "UI".to_string()
            } else {
                u.to_string()
            };
            return format!("{} {}", w.trim_end_matches(','), u);
        }
    }
    String::new()
}

/// Leaflet id `<codice SIS>/<AIC6>` (the company code of the open data is the AIFA SIS code).
fn leaflet_id(ditta: &str, farmaco: &str, aic: &str) -> String {
    let sis = ditta.trim().trim_start_matches('0');
    let farmaco = farmaco.trim();
    let aic6 = if farmaco.is_empty() {
        aic.get(..6).unwrap_or("")
    } else {
        farmaco
    };
    if sis.is_empty()
        || !sis.bytes().all(|b| b.is_ascii_digit())
        || aic6.is_empty()
        || aic6.len() > 6
        || !aic6.bytes().all(|b| b.is_ascii_digit())
    {
        return String::new();
    }
    format!("{sis}/{aic6:0>6}")
}

/// Returns (rows, rows read).
pub fn parse(bytes: &[u8]) -> Result<(Vec<Row>, usize), String> {
    let text = decode_text(bytes);
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().ok_or("empty file")?.split(';').collect();
    let col = |n: &str| {
        header
            .iter()
            .position(|h| h.trim() == n)
            .ok_or(format!("missing column {n}"))
    };
    let (c_farmaco, c_ditta) = (col("COD_FARMACO")?, col("CODICE_DITTA")?);
    let (c_aic, c_den, c_desc, c_stat, c_forma, c_pa) = (
        col("CODICE_AIC")?,
        col("DENOMINAZIONE")?,
        col("DESCRIZIONE")?,
        col("STATO_AMMINISTRATIVO")?,
        col("FORMA")?,
        col("PA_ASSOCIATI")?,
    );
    let (mut rows, mut read) = (Vec::new(), 0);
    for l in lines {
        let f: Vec<&str> = l.split(';').collect();
        if f.len() < header.len() - 1 {
            continue;
        }
        read += 1;
        let aic = f[c_aic].trim();
        if !f[c_stat].trim().eq_ignore_ascii_case("Autorizzata")
            || aic.is_empty()
            || !aic.bytes().all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let desc = clean(f[c_desc]);
        let name = if desc.is_empty() {
            clean(f[c_den])
        } else {
            format!("{} - {}", clean(f[c_den]), desc)
        };
        let ingredients = f[c_pa]
            .split('/')
            .map(|s| clean(s).to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        rows.push(Row {
            gtin14: format!("{aic:0>14}"),
            name,
            ingredients,
            strength: strength_from_description(&desc),
            form_text: clean(f[c_forma])
                .to_lowercase()
                .replace("compressa", "compresse"),
            rx: false,
            leaflet: leaflet_id(f[c_ditta], f[c_farmaco], aic),
            supply: String::new(),
        });
    }
    Ok((rows, read))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture() {
        let csv = "CODICE_AIC;COD_FARMACO;COD_CONFEZIONE;DENOMINAZIONE;DESCRIZIONE;CODICE_DITTA;RAGIONE_SOCIALE;STATO_AMMINISTRATIVO;TIPO_PROCEDURA;FORMA;CODICE_ATC;PA_ASSOCIATI;LINK\n\
012745028;012745;028;TACHIPIRINA;500 MG COMPRESSE-10 COMPRESSE;219;ACRAF;Autorizzata;Procedura Nazionale;Compressa;N02BE01;PARACETAMOLO;\n\
012745042;012745;042;TACHIPIRINA;BAMBINI 250 MG SUPPOSTE- 10 SUPPOSTE;219;ACRAF;Autorizzata;Procedura Nazionale;Supposta;N02BE01;PARACETAMOLO;\n\
000527034;000527;034;MAGNESIA;FLACONE 115 G;3399;SELLA;Autorizzata;Procedura Nazionale;Polvere effervescente;A02AA04;MAGNESIO IDROSSIDO;\n\
000999001;000999;001;VECCHIO;500 MG COMPRESSE;1;X;Sospesa;Procedura Nazionale;Compressa;N02;X;\n";
        let (rows, read) = parse(csv.as_bytes()).unwrap();
        assert_eq!(read, 4);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].gtin14, "00000012745028");
        assert_eq!(rows[0].strength, "500 mg");
        assert_eq!(rows[1].strength, "250 mg");
        assert_eq!(rows[2].strength, "");
        assert_eq!(rows[0].ingredients, vec!["paracetamolo"]);
        assert_eq!(rows[0].leaflet, "219/012745");
        assert_eq!(rows[2].leaflet, "3399/000527");
    }
}
