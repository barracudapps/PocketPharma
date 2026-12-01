//! Official addresses per country: where a patient reports a side effect to
//! the national medicines agency, and the public medicines database (leaflets).
//! Data: `data/pharmacovigilance.json` (see its `_source`).

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct Agency {
    pub authority: String,
    pub report_url: String,
    #[serde(default)]
    pub medicines_db_url: Option<String>,
    /// Language-specific versions of the report form (e.g. Belgium: "nl").
    #[serde(default)]
    pub report_url_lang: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Eu {
    pub report_info_url: String,
    pub eu_db_url: String,
}

#[derive(Debug, Deserialize)]
pub struct Data {
    pub eu: Eu,
    pub countries: HashMap<String, Agency>,
}

pub fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(include_str!("../data/pharmacovigilance.json"))
            .expect("valid pharmacovigilance.json")
    })
}

/// Agency of a country (ISO code, any case).
pub fn agency(country: &str) -> Option<&'static Agency> {
    data().countries.get(&country.to_ascii_uppercase())
}

/// Where to report a side effect: the national form, else the EMA page.
pub fn report_url(country: &str) -> &'static str {
    agency(country)
        .map(|a| a.report_url.as_str())
        .unwrap_or(data().eu.report_info_url.as_str())
}

/// Report form in the user's language when the country has several.
pub fn report_url_for(country: &str, lang: &str) -> &'static str {
    agency(country)
        .and_then(|a| a.report_url_lang.get(lang))
        .map(|s| s.as_str())
        .unwrap_or_else(|| report_url(country))
}

/// Public medicines database of a country, else the EMA search.
pub fn medicines_db_url(country: &str) -> &'static str {
    agency(country)
        .and_then(|a| a.medicines_db_url.as_deref())
        .unwrap_or(data().eu.eu_db_url.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_emergency_countries_with_https() {
        for c in &crate::emergency::directory().countries {
            let a = agency(&c.code).unwrap_or_else(|| panic!("no agency for {}", c.code));
            assert!(a.report_url.starts_with("https://"), "{}", c.code);
            if let Some(u) = &a.medicines_db_url {
                assert!(u.starts_with("https://"), "{}", c.code);
            }
        }
        assert!(report_url("zz").starts_with("https://"));
        assert!(medicines_db_url("be").starts_with("https://"));
        assert!(report_url_for("BE", "nl").contains("eenbijwerkingmelden"));
        assert_eq!(report_url_for("BE", "fr"), report_url("BE"));
    }
}
