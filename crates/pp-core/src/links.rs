//! Liens sortants issus d'un scan : QR officiels et liens « chercher ce code sur… ».
//!
//! - Un QR de boîte ou de notice qui mène à un domaine officiel vérifié
//!   (liste blanche d'hôtes exacts, `https` seulement) propose « Ouvrir la
//!   notice officielle ». Tout autre QR est affiché et rien ne s'ouvre sans
//!   confirmation (protection contre l'hameçonnage).
//! - Les liens vers des pharmacies en ligne sont des liens profonds texte,
//!   ouverts par l'utilisateur dans son navigateur : seul le code part, aucune
//!   donnée n'est lue ni embarquée, pas d'affiliation ni de suivi.
//!
//! Voir `docs/technical/links.md` (sources et dates de vérification).

use crate::gs1::{NationalScheme, ScanData};

/// Hôte officiel reconnu dans un QR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficialHost {
    pub host: &'static str,
    /// Pays (ISO 3166 alpha-2) ou "EU".
    pub country: &'static str,
    /// Autorité qui publie le site.
    pub agency: &'static str,
}

/// Liste blanche des hôtes officiels (comparaison exacte, après analyse de l'URL).
pub const OFFICIAL_HOSTS: &[OfficialHost] = &[
    OfficialHost {
        host: "cima.aemps.es",
        country: "ES",
        agency: "AEMPS – CIMA",
    },
    OfficialHost {
        host: "base-donnees-publique.medicaments.gouv.fr",
        country: "FR",
        agency: "ANSM – Base de données publique des médicaments",
    },
    OfficialHost {
        host: "app.fagg-afmps.be",
        country: "BE",
        agency: "AFMPS / FAGG",
    },
    OfficialHost {
        host: "api.aifa.gov.it",
        country: "IT",
        agency: "AIFA",
    },
    OfficialHost {
        host: "www.ema.europa.eu",
        country: "EU",
        agency: "European Medicines Agency",
    },
];

/// Ce que l'URL officielle permet de déduire pour rattacher le médicament.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deduced {
    /// GTIN de la boîte (CIMA `/cima/gtin/<GTIN>`).
    Gtin(String),
    /// Identifiant de notice du catalogue (`Product::leaflet`, ou une moitié
    /// `FR/NL` pour la Belgique) dans le pays de l'hôte.
    Leaflet(String),
}

/// Résultat du classement d'un texte de QR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrTarget {
    /// URL `https` d'un hôte officiel de la liste blanche.
    Official {
        url: String,
        host: OfficialHost,
        deduced: Option<Deduced>,
    },
    /// Autre URL web : à afficher, ouverture seulement après confirmation.
    OtherUrl(String),
    /// Pas une URL web.
    NotUrl,
}

/// Découpe une URL absolue en (schéma, hôte, chemin+requête). Refuse les
/// identifiants (`user@`), les ports non standard et les caractères de contrôle.
fn split_url(text: &str) -> Option<(String, String, String)> {
    let t = text.trim();
    if t.is_empty() || t.len() > 2048 || t.chars().any(|c| c.is_control() || c == ' ') {
        return None;
    }
    let (scheme, rest) = t.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return None;
    }
    let host = match authority.rsplit_once(':') {
        Some((h, "443")) if scheme == "https" => h,
        Some((h, "80")) if scheme == "http" => h,
        Some(_) => return None,
        None => authority,
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return None;
    }
    Some((scheme, host, rest[end..].to_string()))
}

/// Classe le texte d'un QR (sans jamais suivre de redirection).
pub fn classify_qr(text: &str) -> QrTarget {
    let Some((scheme, host, path)) = split_url(text) else {
        return QrTarget::NotUrl;
    };
    let url = text.trim().to_string();
    if scheme == "https" {
        if let Some(h) = OFFICIAL_HOSTS.iter().find(|h| h.host == host) {
            return QrTarget::Official {
                url,
                host: *h,
                deduced: deduce(h.country, &path),
            };
        }
    }
    QrTarget::OtherUrl(url)
}

/// Segment qui suit `marker` dans le chemin (sans requête ni ancre).
fn segment_after<'a>(path: &'a str, marker: &str) -> Option<&'a str> {
    let p = path.split(['?', '#']).next().unwrap_or("");
    let i = p.find(marker)?;
    let seg = p[i + marker.len()..].split('/').next()?;
    (!seg.is_empty()).then_some(seg)
}

fn query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let q = path.split_once('?')?.1.split('#').next()?;
    q.split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty())
}

fn deduce(country: &str, path: &str) -> Option<Deduced> {
    let alnum = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric());
    match country {
        "ES" => {
            if let Some(g) = segment_after(path, "/cima/gtin/") {
                return crate::gs1::to_gtin14(g).map(Deduced::Gtin);
            }
            segment_after(path, "/dochtml/p/")
                .or_else(|| segment_after(path, "/pdfs/es/p/"))
                .or_else(|| query_param(path, "nregistro"))
                .filter(|n| alnum(n))
                .map(|n| Deduced::Leaflet(n.to_string()))
        }
        "FR" => segment_after(path, "/medicament/")
            .or_else(|| query_param(path, "specid"))
            .filter(|c| c.len() == 8 && c.chars().all(|d| d.is_ascii_digit()))
            .map(|c| Deduced::Leaflet(c.to_string())),
        "BE" => segment_after(path, "/api/files/")
            .filter(|id| id.len() == 24 && id.chars().all(|c| c.is_ascii_hexdigit()))
            .map(|id| Deduced::Leaflet(id.to_ascii_lowercase())),
        "IT" => {
            let sis = segment_after(path, "/organizzazione/")?;
            let aic6 = segment_after(path, "/farmaci/")?;
            (sis.chars().all(|c| c.is_ascii_digit()) && aic6.chars().all(|c| c.is_ascii_digit()))
                .then(|| Deduced::Leaflet(format!("{sis}/{aic6}")))
        }
        _ => None,
    }
}

// ------------------------------------------------------------ pharmacies

/// Type de code qu'un site sait chercher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeType {
    /// Belgique, CNK à 7 chiffres.
    Cnk,
    /// Allemagne, PZN à 8 chiffres.
    Pzn,
    /// Italie, AIC à 9 chiffres.
    Aic,
}

/// Lien profond « chercher ce code sur… », vérifié à la main.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PharmacyLink {
    /// Nom du site, affiché en texte (jamais de logo).
    pub site: &'static str,
    pub country: &'static str,
    pub code: CodeType,
    /// Modèle d'URL ; `{code}` est remplacé par le code (chiffres seulement).
    pub template: &'static str,
    /// Date de la dernière vérification (le modèle a renvoyé le bon produit).
    pub checked: &'static str,
}

/// Table de configuration, documentée dans `docs/technical/links.md`.
/// Seuls les sites dont le modèle a été rouvert le 2026-12-26 (robots.txt
/// respecté, bon produit affiché, aucun paramètre de suivi) y figurent.
pub const PHARMACY_LINKS: &[PharmacyLink] = &[
    PharmacyLink {
        site: "aponeo.de",
        country: "DE",
        code: CodeType::Pzn,
        template: "https://www.aponeo.de/suche/?s={code}",
        checked: "2026-12-26",
    },
    PharmacyLink {
        site: "amicafarmacia.com",
        country: "IT",
        code: CodeType::Aic,
        template: "https://www.amicafarmacia.com/search?q={code}",
        checked: "2026-12-26",
    },
];

/// Code du type demandé, déduit d'un scan ou d'un code saisi.
pub fn code_of(kind: CodeType, data: &ScanData) -> Option<String> {
    let digits = |s: &str, n: usize| s.len() == n && s.chars().all(|c| c.is_ascii_digit());
    match kind {
        CodeType::Pzn => (data.national_scheme == Some(NationalScheme::Pzn)
            && digits(&data.national_code, 8))
        .then(|| data.national_code.clone())
        .or_else(|| crate::gs1::pzn_from_gtin(&data.gtin)),
        CodeType::Aic => (data.national_scheme == Some(NationalScheme::Aic)
            && digits(&data.national_code, 9))
        .then(|| data.national_code.clone())
        .or_else(|| {
            // Clé enregistrée sur la fiche : AIC complété à 14 chiffres.
            let g = crate::gs1::to_gtin14(&data.gtin)?;
            (g.starts_with("00000") && crate::gs1::aic_check_ok(&g[5..]))
                .then(|| g[5..].to_string())
        }),
        CodeType::Cnk => {
            // Un CNK scanné est un code à 7 chiffres, complété à 14 par des zéros.
            let g = crate::gs1::to_gtin14(&data.gtin)?;
            (data.kind == crate::gs1::CodeKind::Plain && g.starts_with("0000000"))
                .then(|| g[7..].to_string())
        }
    }
}

/// Liens proposés pour ce scan, seulement ceux du pays choisi.
pub fn pharmacy_links(country: &str, data: &ScanData) -> Vec<(&'static str, String)> {
    PHARMACY_LINKS
        .iter()
        .filter(|l| l.country.eq_ignore_ascii_case(country))
        .filter_map(|l| code_of(l.code, data).map(|c| (l.site, l.template.replace("{code}", &c))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gs1::parse;

    #[test]
    fn official_hosts_only_exact_https() {
        let t = classify_qr("https://cima.aemps.es/cima/dochtml/p/62478/P_62478.html");
        match t {
            QrTarget::Official { host, deduced, .. } => {
                assert_eq!(host.country, "ES");
                assert_eq!(deduced, Some(Deduced::Leaflet("62478".into())));
            }
            other => panic!("{other:?}"),
        }
        // Mêmes noms, mais pas le même hôte : jamais « officiel ».
        for bad in [
            "http://cima.aemps.es/cima/dochtml/p/1/P_1.html",
            "https://cima.aemps.es.evil.example/x",
            "https://evil.example/cima.aemps.es",
            "https://cima.aemps.es@evil.example/",
            "https://cima.aemps.es:8443/",
            "https://xn--cima-aemps-es.example/",
        ] {
            assert!(
                !matches!(classify_qr(bad), QrTarget::Official { .. }),
                "{bad}"
            );
        }
        assert!(matches!(
            classify_qr("HTTPS://CIMA.AEMPS.ES/cima/publico/home.html"),
            QrTarget::Official { .. }
        ));
        assert!(matches!(
            classify_qr("https://cima.aemps.es:443/"),
            QrTarget::Official { .. }
        ));
    }

    #[test]
    fn deduce_codes() {
        let gtin = classify_qr("https://cima.aemps.es/cima/gtin/08470007127291");
        assert!(
            matches!(gtin, QrTarget::Official { deduced: Some(Deduced::Gtin(ref g)), .. } if g == "08470007127291")
        );
        let fr = classify_qr("https://base-donnees-publique.medicaments.gouv.fr/medicament/60234100/extrait#tab-notice");
        assert!(
            matches!(fr, QrTarget::Official { deduced: Some(Deduced::Leaflet(ref c)), .. } if c == "60234100")
        );
        let fr_old = classify_qr(
            "https://base-donnees-publique.medicaments.gouv.fr/extrait.php?specid=60234100",
        );
        assert!(matches!(
            fr_old,
            QrTarget::Official {
                deduced: Some(Deduced::Leaflet(_)),
                ..
            }
        ));
        let be = classify_qr(
            "https://app.fagg-afmps.be/pharma-status/api/files/0123456789ABCDEF01234567",
        );
        assert!(
            matches!(be, QrTarget::Official { deduced: Some(Deduced::Leaflet(ref c)), .. } if c == "0123456789abcdef01234567")
        );
        let it = classify_qr("https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/1234/farmaci/012745/stampati?ts=FI");
        assert!(
            matches!(it, QrTarget::Official { deduced: Some(Deduced::Leaflet(ref c)), .. } if c == "1234/012745")
        );
        let ema = classify_qr("https://www.ema.europa.eu/en/medicines/human/EPAR/x");
        assert!(matches!(ema, QrTarget::Official { deduced: None, .. }));
    }

    #[test]
    fn other_urls_and_text() {
        assert_eq!(
            classify_qr("https://example.com/notice"),
            QrTarget::OtherUrl("https://example.com/notice".into())
        );
        assert_eq!(classify_qr("PPS1.abcdef"), QrTarget::NotUrl);
        assert_eq!(classify_qr("javascript:alert(1)"), QrTarget::NotUrl);
        assert_eq!(classify_qr("https://exa mple.com"), QrTarget::NotUrl);
    }

    #[test]
    fn codes_for_links() {
        assert_eq!(
            code_of(CodeType::Pzn, &parse("-05020875")).as_deref(),
            Some("05020875")
        );
        assert_eq!(
            code_of(CodeType::Pzn, &parse("(01)04150123456782")).as_deref(),
            Some("12345678")
        );
        assert_eq!(
            code_of(CodeType::Aic, &parse("A012745168")).as_deref(),
            Some("012745168")
        );
        assert_eq!(
            code_of(CodeType::Cnk, &parse("0039347")).as_deref(),
            Some("0039347")
        );
        assert_eq!(code_of(CodeType::Cnk, &parse("5412345678908")), None);
        assert_eq!(code_of(CodeType::Pzn, &parse("5412345678908")), None);
    }

    #[test]
    fn links_are_plain_and_per_country() {
        for l in PHARMACY_LINKS {
            assert!(l.template.starts_with("https://"), "{}", l.site);
            assert_eq!(l.template.matches("{code}").count(), 1, "{}", l.site);
            for bad in ["utm_", "affil", "ref=", "partner", "awin", "gclid"] {
                assert!(
                    !l.template.to_ascii_lowercase().contains(bad),
                    "{} {bad}",
                    l.site
                );
            }
            assert!(pharmacy_links("XX", &parse("-05020875")).is_empty());
        }
        assert_eq!(
            pharmacy_links("de", &parse("-14190180")),
            vec![(
                "aponeo.de",
                "https://www.aponeo.de/suche/?s=14190180".to_string()
            )]
        );
        assert!(
            pharmacy_links("BE", &parse("-14190180")).is_empty(),
            "wrong country"
        );
        assert_eq!(pharmacy_links("IT", &parse("A012745168")).len(), 1);
    }
}
