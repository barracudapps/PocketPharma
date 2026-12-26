//! France: ANSM BDPM (Base de données publique des médicaments).

use crate::common::{clean, decode_text, norm_strength, Row};
use std::collections::{HashMap, HashSet};

pub const SOURCE: &str = "ANSM – Base de données publique des médicaments";
pub const LICENCE: &str = "Licence Ouverte / Open Licence (Etalab 1.0)";
pub const LICENCE_URL: &str = "https://github.com/etalab/licence-ouverte/blob/master/LO.md";
pub const BASE: &str = "https://base-donnees-publique.medicaments.gouv.fr/download/file/";
/// Ruptures et tensions d'approvisionnement (même licence, mis à jour en continu).
pub const DISPO_FILE: &str = "CIS_CIP_Dispo_Spec.txt";
pub const FILES: [&str; 4] = [
    "CIS_bdpm.txt",
    "CIS_CIP_bdpm.txt",
    "CIS_COMPO_bdpm.txt",
    "CIS_CPD_bdpm.txt",
];

fn lines(bytes: &[u8]) -> Vec<Vec<String>> {
    decode_text(bytes)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

/// Therapeutic fraction: `FT` in the current files (`ST` in the older spec); preferred over `SA`.
fn is_fraction(nature: &str) -> bool {
    nature == "FT" || nature == "ST"
}

fn is_rx_text(t: &str) -> bool {
    let t = t.to_lowercase();
    [
        "liste i",
        "liste ii",
        "stupéfiant",
        "stupefiant",
        "prescription",
        "hospitalier",
    ]
    .iter()
    .any(|k| t.contains(k))
}

/// Returns (rows, packs read).
pub fn parse(cis: &[u8], cip: &[u8], compo: &[u8], cpd: &[u8]) -> (Vec<Row>, usize) {
    // CIS -> (name, form)
    let mut products: HashMap<String, (String, String)> = HashMap::new();
    for c in lines(cis) {
        if c.len() >= 7 && c[6] == "Commercialisée" {
            products.insert(c[0].clone(), (c[1].clone(), c[2].clone()));
        }
    }
    let rx: HashSet<String> = lines(cpd)
        .into_iter()
        .filter(|c| c.len() >= 2 && is_rx_text(&c[1]))
        .map(|c| c[0].clone())
        .collect();

    // CIS -> link no -> (nature, name, strength); the therapeutic fraction wins over SA.
    let mut compo_map: HashMap<String, Vec<(String, String, String, String)>> = HashMap::new(); // cis -> [(link, nature, name, strength)]
    for c in lines(compo) {
        if c.len() < 8 {
            continue;
        }
        let list = compo_map.entry(c[0].clone()).or_default();
        let (link, nature) = (c[7].clone(), c[6].clone());
        if let Some(e) = list.iter_mut().find(|e| e.0 == link) {
            if is_fraction(&nature) && !is_fraction(&e.1) {
                *e = (link, nature, c[3].clone(), c[4].clone());
            }
        } else {
            list.push((link, nature, c[3].clone(), c[4].clone()));
        }
    }

    let mut rows = Vec::new();
    let mut read = 0;
    for c in lines(cip) {
        if c.len() < 7 {
            continue;
        }
        read += 1;
        let Some((name, form)) = products.get(&c[0]) else {
            continue;
        };
        let active = c[3].starts_with("Présentation active")
            && c[4].starts_with("Déclaration de commercialisation");
        let cip13 = &c[6];
        if !active || cip13.len() != 13 || !cip13.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let mut ingredients: Vec<String> = Vec::new();
        let mut strengths: Vec<String> = Vec::new();
        for (_, _, n, s) in compo_map.get(&c[0]).map(|v| v.as_slice()).unwrap_or(&[]) {
            let n = clean(n).to_lowercase();
            if n.is_empty() || ingredients.contains(&n) {
                continue;
            }
            ingredients.push(n);
            strengths.push(norm_strength(s));
        }
        let strength = if strengths.first().is_some_and(|s| !s.is_empty()) {
            strengths
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" + ")
        } else {
            String::new()
        };
        rows.push(Row {
            gtin14: format!("0{cip13}"),
            name: name.clone(),
            ingredients,
            strength,
            form_text: form.clone(),
            rx: rx.contains(&c[0]),
            leaflet: c[0].clone(),
            supply: String::new(),
        });
    }
    (rows, read)
}

fn fr_date(d: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(d.trim(), "%d/%m/%Y").ok()
}

/// Ajoute le statut d'approvisionnement de `CIS_CIP_Dispo_Spec` aux lignes :
/// colonnes CIS, CIP13 (vide = toutes les présentations), code statut
/// (1 rupture, 2 tension, 3 arrêt, 4 remise à disposition), libellé, date de
/// début, date de mise à jour, date de remise à disposition, lien ANSM.
/// Une ligne propre au CIP13 l'emporte ; sinon la plus récemment mise à jour.
/// Retourne le nombre de lignes du fichier lues.
pub fn apply_supply(rows: &mut [Row], dispo: &[u8], as_of: chrono::NaiveDate) -> usize {
    use pp_core::catalogue::{Supply, SupplyStatus};
    // clé (CIS ou CIP13) -> (propre au CIP, date MAJ, statut)
    let mut by_key: HashMap<String, (bool, Option<chrono::NaiveDate>, Supply)> = HashMap::new();
    let mut read = 0;
    for c in lines(dispo) {
        if c.len() < 8 {
            continue;
        }
        let status = match c[2].as_str() {
            "1" => SupplyStatus::Shortage,
            "2" => SupplyStatus::Tension,
            "3" => SupplyStatus::Stopped,
            "4" => SupplyStatus::Restored,
            _ => continue,
        };
        read += 1;
        let since = if status == SupplyStatus::Restored {
            fr_date(&c[6]).or_else(|| fr_date(&c[4]))
        } else {
            fr_date(&c[4])
        };
        let url = if c[7].starts_with("https://ansm.sante.fr/") {
            c[7].clone()
        } else {
            String::new()
        };
        let supply = Supply {
            status,
            since,
            until: None,
            as_of: Some(as_of),
            note: url,
        };
        let cip = c[1].trim();
        let (key, specific) = if cip.len() == 13 {
            (format!("0{cip}"), true)
        } else {
            (c[0].clone(), false)
        };
        let updated = fr_date(&c[5]);
        let better = match by_key.get(&key) {
            None => true,
            Some((_, u, _)) => updated > *u,
        };
        if better {
            by_key.insert(key, (specific, updated, supply));
        }
    }
    for r in rows.iter_mut() {
        let hit = by_key.get(&r.gtin14).or_else(|| by_key.get(&r.leaflet));
        if let Some((_, _, s)) = hit {
            r.supply = s.to_field();
        }
    }
    read
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixture() {
        let cis = "61266250\tDOLIPRANE 1000 mg, comprimé\tcomprimé\torale\tAutorisation active\tProcédure nationale\tCommercialisée\t01/01/2000\t\t\tSANOFI\tNon\r\n\
                   99999999\tOLD, comprimé\tcomprimé\torale\tAutorisation active\tx\tNon commercialisée\t01/01/2000\t\t\tX\tNon\r\n\
                   60000001\tTRAMADOL X 50 mg, gélule\tgélule\torale\tAutorisation active\tx\tCommercialisée\t01/01/2000\t\t\tX\tNon\r\n";
        let cip = "61266250\t3000001\tplaquette de 8 comprimés\tPrésentation active\tDéclaration de commercialisation\t16/03/2011\t3400930000019\toui\t100%\t1\t1\t1\t\n\
                   61266250\t3000002\tvieux\tPrésentation active\tArrêt de commercialisation\t16/03/2011\t3400930000026\toui\t100%\t1\t1\t1\t\n\
                   99999999\t3000003\tx\tPrésentation active\tDéclaration de commercialisation\t16/03/2011\t3400930000033\toui\t100%\t1\t1\t1\t\n\
                   60000001\t3000004\tx\tPrésentation active\tDéclaration de commercialisation\t16/03/2011\t3400930000040\toui\t100%\t1\t1\t1\t\n";
        let compo = "61266250\tcomprimé\t02202\tPARACÉTAMOL\t1000,00 mg\tun comprimé\tSA\t1\r\n\
                     61266250\tcomprimé\t02202\tPARACÉTAMOL (FRACTION)\t1000,00 mg\tun comprimé\tST\t1\r\n\
                     60000001\tgélule\t1\tTRAMADOL\t50 mg\tune gélule\tSA\t1\r\n";
        let cpd = "60000001\tliste I\r\n60000001\tx\r\n61266250\tréservé à l'usage professionnel DENTAIRE\r\n";
        let (rows, read) = parse(
            cis.as_bytes(),
            cip.as_bytes(),
            compo.as_bytes(),
            cpd.as_bytes(),
        );
        assert_eq!(read, 4);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].gtin14, "03400930000019");
        assert_eq!(rows[0].leaflet, "61266250");
        assert_eq!(rows[0].ingredients, vec!["paracétamol (fraction)"]);
        assert_eq!(rows[0].strength, "1000 mg");
        assert!(!rows[0].rx);
        assert!(rows[1].rx);
    }

    #[test]
    fn supply_from_dispo_spec() {
        let mut rows = vec![
            Row {
                gtin14: "03400930000019".into(),
                leaflet: "61266250".into(),
                ..Default::default()
            },
            Row {
                gtin14: "03400930000026".into(),
                leaflet: "61266250".into(),
                ..Default::default()
            },
            Row {
                gtin14: "03400930000033".into(),
                leaflet: "60000001".into(),
                ..Default::default()
            },
        ];
        // Extrait réel (format du 2026-12-26), CIS et CIP remplacés.
        let dispo = "61266250\t\t2\tTension d'approvisionnement\t22/12/2026\t22/12/2026\t\thttps://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments/x\r\n\
                     61266250\t3400930000026\t1\tRupture de stock\t01/12/2026\t02/12/2026\t\thttps://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments/y\r\n\
                     60000001\t\t4\tRemise \u{e0} disposition\t11/12/2026\t16/12/2026\t15/12/2026\thttp://evil.example/\r\n";
        let as_of = chrono::NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        // Fichier en Windows-1252, comme celui de la BDPM.
        let bytes: Vec<u8> = dispo.chars().map(|c| c as u32 as u8).collect();
        assert_eq!(apply_supply(&mut rows, &bytes, as_of), 3);
        assert_eq!(rows[0].supply, "T|2026-12-22||2026-12-26|https://ansm.sante.fr/disponibilites-des-produits-de-sante/medicaments/x");
        assert!(
            rows[1].supply.starts_with("R|2026-12-01|"),
            "the CIP-specific line wins"
        );
        assert_eq!(
            rows[2].supply, "D|2026-12-15||2026-12-26|",
            "restored: date of return, no non-ANSM link"
        );
    }

    #[test]
    fn windows_1252_is_decoded() {
        let bytes = b"1\tPARAC\xc9TAMOL\n";
        assert_eq!(lines(bytes)[0][1], "PARACÉTAMOL");
    }
}
