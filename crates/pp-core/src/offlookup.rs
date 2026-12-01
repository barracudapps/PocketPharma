//! Optional online product look-up on Open Food Facts / Open Products Facts /
//! Open Beauty Facts (non-profit, servers in France, data under ODbL).
//!
//! Pure helpers only: building the request URLs and parsing the JSON answer.
//! The network call itself lives in the UI bridge and only happens after the
//! user's explicit consent; the only data sent is the barcode number.

use serde::Deserialize;

/// Source credit to keep with any value coming from this look-up.
pub const SOURCE: &str = "Open Food Facts (ODbL)";

/// The three sister databases, tried in this order.
pub const HOSTS: [&str; 3] = [
    "world.openfoodfacts.org",
    "world.openproductsfacts.org",
    "world.openbeautyfacts.org",
];

/// Fields requested from the API (keeps the answer small).
pub const FIELDS: &str = "product_name,product_name_fr,product_name_nl,product_name_en,product_name_de,product_name_it,product_name_pt,product_name_es,brands,quantity,categories_tags";

/// EAN-13 (digits only, valid checksum) for a scanned code, or `None`.
pub fn ean13(code: &str) -> Option<String> {
    if code.trim().len() < 8 {
        return None; // national codes (CNK, CN, PZN...) are not product barcodes
    }
    let g = crate::gs1::to_gtin14(code)?;
    let e = g.strip_prefix('0')?;
    (e.len() == 13 && crate::gs1::gtin_checksum_ok(e)).then(|| e.to_string())
}

/// API URL for one database host and one EAN-13.
pub fn api_url(host: &str, ean13: &str) -> String {
    format!("https://{host}/api/v2/product/{ean13}.json?fields={FIELDS}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub brand: String,
    pub quantity: String,
}

impl Found {
    /// "Name – Brand – 30 sachets" (brand omitted when already in the name).
    pub fn display_name(&self) -> String {
        let mut parts = vec![self.name.clone()];
        if !self.brand.is_empty()
            && !self
                .name
                .to_lowercase()
                .contains(&self.brand.to_lowercase())
        {
            parts.push(self.brand.clone());
        }
        if !self.quantity.is_empty() {
            parts.push(self.quantity.clone());
        }
        parts.join(" – ")
    }
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    status: i64,
    product: Option<serde_json::Value>,
}

fn text(p: &serde_json::Value, key: &str) -> String {
    p.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default()
}

/// Parse an API answer. `lang` is the UI language code ("fr", "nl"...).
/// Returns `None` when the product is unknown or has no usable name.
pub fn parse(json: &str, lang: &str) -> Option<Found> {
    let a: Answer = serde_json::from_str(json).ok()?;
    if a.status != 1 {
        return None;
    }
    let p = a.product?;
    let name = [
        text(&p, &format!("product_name_{lang}")),
        text(&p, "product_name"),
        text(&p, "product_name_fr"),
        text(&p, "product_name_en"),
    ]
    .into_iter()
    .find(|s| !s.is_empty())?;
    let brand = text(&p, "brands")
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    Some(Found {
        name,
        brand,
        quantity: text(&p, "quantity"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{"code":"3401560000000","status":1,"status_verbose":"product found",
      "product":{"product_name":"Lactibiane Tolerance","product_name_nl":"  Lactibiane  Tolerantie ",
      "brands":"PiLeJe,Autre","quantity":"30 sachets","categories_tags":["en:dietary-supplements"]}}"#;

    #[test]
    fn parses_localised_name() {
        let f = parse(FIXTURE, "nl").unwrap();
        assert_eq!(f.name, "Lactibiane Tolerantie");
        assert_eq!(f.brand, "PiLeJe");
        assert_eq!(
            f.display_name(),
            "Lactibiane Tolerantie – PiLeJe – 30 sachets"
        );
        let f = parse(FIXTURE, "fr").unwrap();
        assert_eq!(f.name, "Lactibiane Tolerance");
    }

    #[test]
    fn unknown_or_nameless_is_none() {
        assert!(parse(r#"{"status":0,"status_verbose":"product not found"}"#, "fr").is_none());
        assert!(parse(r#"{"status":1,"product":{"brands":"X"}}"#, "fr").is_none());
        assert!(parse("not json", "fr").is_none());
    }

    #[test]
    fn brand_not_repeated() {
        let f = Found {
            name: "PiLeJe Lactibiane".into(),
            brand: "PiLeJe".into(),
            quantity: String::new(),
        };
        assert_eq!(f.display_name(), "PiLeJe Lactibiane");
    }

    #[test]
    fn ean_and_url() {
        assert_eq!(ean13("4006381333931").as_deref(), Some("4006381333931"));
        assert_eq!(ean13("4006381333932"), None);
        assert_eq!(ean13("123"), None);
        assert!(api_url(HOSTS[0], "4006381333931").starts_with(
            "https://world.openfoodfacts.org/api/v2/product/4006381333931.json?fields="
        ));
    }
}
