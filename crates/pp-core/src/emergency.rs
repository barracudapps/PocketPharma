//! Emergency numbers per country and an offline "which country am I in?" guess.
//!
//! Data: `data/emergency.json` (nationally valid numbers, checked against
//! official sources; see its `_source`). The location guess compares the
//! position with reference towns of each country (nearest neighbour), so it
//! works without network; near a border it can be wrong, which is why the UI
//! always shows 112 first and lets the user pick the country.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct Service {
    /// general, ambulance, fire, police, poison, doctor_on_call, health_line,
    /// crisis, deaf, sea_rescue, mountain_rescue, child.
    pub kind: String,
    pub number: String,
    /// Language of a language-specific line (e.g. Belgian crisis lines).
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
    pub services: Vec<Service>,
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Directory {
    pub generic: String,
    pub countries: Vec<Country>,
}

/// Display order of the service kinds.
pub const KINDS: [&str; 12] = [
    "general",
    "ambulance",
    "fire",
    "police",
    "poison",
    "doctor_on_call",
    "health_line",
    "crisis",
    "child",
    "deaf",
    "sea_rescue",
    "mountain_rescue",
];

/// Beyond this distance from every reference town, no country is guessed.
const MAX_KM: f64 = 120.0;

pub fn directory() -> &'static Directory {
    static D: OnceLock<Directory> = OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(include_str!("../data/emergency.json")).expect("valid emergency.json")
    })
}

fn km(a: [f64; 2], b: [f64; 2]) -> f64 {
    let (la1, lo1, la2, lo2) = (
        a[0].to_radians(),
        a[1].to_radians(),
        b[0].to_radians(),
        b[1].to_radians(),
    );
    let h = ((la2 - la1) / 2.0).sin().powi(2)
        + la1.cos() * la2.cos() * ((lo2 - lo1) / 2.0).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().asin()
}

impl Directory {
    pub fn country(&self, code: &str) -> Option<&Country> {
        self.countries
            .iter()
            .find(|c| c.code.eq_ignore_ascii_case(code))
    }

    /// Nearest-town guess of the country at a position (None far from any town).
    pub fn locate(&self, lat: f64, lon: f64) -> Option<&Country> {
        let mut best: Option<(&Country, f64)> = None;
        for c in &self.countries {
            for p in &c.points {
                let d = km([lat, lon], *p);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((c, d));
                }
            }
        }
        best.filter(|(_, d)| *d <= MAX_KM).map(|(c, _)| c)
    }
}

impl Country {
    /// Services sorted in display order (stable within a kind).
    pub fn sorted_services(&self) -> Vec<&Service> {
        let mut v: Vec<&Service> = self.services.iter().collect();
        v.sort_by_key(|s| {
            KINDS
                .iter()
                .position(|k| *k == s.kind)
                .unwrap_or(KINDS.len())
        });
        v
    }
    /// First number of a kind.
    pub fn number(&self, kind: &str) -> Option<&str> {
        self.services
            .iter()
            .find(|s| s.kind == kind)
            .map(|s| s.number.as_str())
    }
}

/// `tel:` URI of a number as written ("070 245 245" -> "tel:070245245").
pub fn tel_uri(number: &str) -> String {
    let digits: String = number
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    format!("tel:{digits}")
}

/// Position formatted for a dispatcher: decimal degrees and degrees-minutes.
pub fn format_position(lat: f64, lon: f64) -> (String, String) {
    fn dm(v: f64, pos: char, neg: char) -> String {
        let h = if v >= 0.0 { pos } else { neg };
        let a = v.abs();
        let d = a.trunc();
        let m = (a - d) * 60.0;
        format!("{d:.0}° {m:.3}′ {h}")
    }
    (
        format!("{lat:.5}, {lon:.5}"),
        format!("{} {}", dm(lat, 'N', 'S'), dm(lon, 'E', 'W')),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_is_consistent() {
        let d = directory();
        assert_eq!(d.generic, "112");
        assert!(d.countries.len() >= 30);
        for c in &d.countries {
            assert!(
                c.number("general").is_some(),
                "{} has no general number",
                c.code
            );
            assert!(c.points.len() >= 5, "{} has too few points", c.code);
            for s in &c.services {
                assert!(
                    KINDS.contains(&s.kind.as_str()),
                    "{}: kind {}",
                    c.code,
                    s.kind
                );
                assert!(tel_uri(&s.number).len() >= 6, "{}: {}", c.code, s.number);
            }
        }
    }

    #[test]
    fn locates_capitals_and_border_towns() {
        let d = directory();
        let at = |lat, lon| d.locate(lat, lon).map(|c| c.code.as_str());
        assert_eq!(at(50.85, 4.35), Some("BE")); // Brussels
        assert_eq!(at(50.28, 4.50), Some("BE")); // Morialmé
        assert_eq!(at(48.86, 2.35), Some("FR")); // Paris
        assert_eq!(at(50.63, 3.06), Some("FR")); // Lille
        assert_eq!(at(52.37, 4.90), Some("NL")); // Amsterdam
        assert_eq!(at(52.52, 13.40), Some("DE")); // Berlin
        assert_eq!(at(49.61, 6.13), Some("LU")); // Luxembourg
        assert_eq!(at(46.95, 7.45), Some("CH")); // Bern
        assert_eq!(at(40.42, -3.70), Some("ES")); // Madrid
        assert_eq!(at(38.72, -9.14), Some("PT")); // Lisbon
        assert_eq!(at(41.90, 12.50), Some("IT")); // Rome
        assert_eq!(at(40.0, -30.0), None); // mid-Atlantic
    }

    #[test]
    fn helpers() {
        assert_eq!(tel_uri("070 245 245"), "tel:070245245");
        assert_eq!(tel_uri("+32 2 123"), "tel:+322123");
        let (dec, dms) = format_position(50.5, -4.25);
        assert_eq!(dec, "50.50000, -4.25000");
        assert_eq!(dms, "50° 30.000′ N 4° 15.000′ W");
    }
}
