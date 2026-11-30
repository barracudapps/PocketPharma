//! Tiny, dependency-free i18n: flat `key -> string` JSON catalogues embedded
//! at compile time. English is the reference and the fallback.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Fr,
    Nl,
    #[default]
    En,
    De,
    It,
    Pt,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 7] = [
        Lang::Fr,
        Lang::Nl,
        Lang::En,
        Lang::De,
        Lang::It,
        Lang::Pt,
        Lang::Es,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::Nl => "nl",
            Lang::En => "en",
            Lang::De => "de",
            Lang::It => "it",
            Lang::Pt => "pt",
            Lang::Es => "es",
        }
    }
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::Nl => "Nederlands",
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::It => "Italiano",
            Lang::Pt => "Português",
            Lang::Es => "Español",
        }
    }
    /// Best match for a BCP-47 tag such as "fr-BE" or "nl".
    pub fn from_tag(tag: &str) -> Lang {
        let p = tag.get(..2).unwrap_or("").to_ascii_lowercase();
        Lang::ALL
            .into_iter()
            .find(|l| l.code() == p)
            .unwrap_or(Lang::En)
    }
    fn source(self) -> &'static str {
        match self {
            Lang::Fr => include_str!("../locales/fr.json"),
            Lang::Nl => include_str!("../locales/nl.json"),
            Lang::En => include_str!("../locales/en.json"),
            Lang::De => include_str!("../locales/de.json"),
            Lang::It => include_str!("../locales/it.json"),
            Lang::Pt => include_str!("../locales/pt.json"),
            Lang::Es => include_str!("../locales/es.json"),
        }
    }
}

type Catalog = HashMap<String, String>;

fn catalogs() -> &'static HashMap<Lang, Catalog> {
    static C: OnceLock<HashMap<Lang, Catalog>> = OnceLock::new();
    C.get_or_init(|| {
        Lang::ALL
            .into_iter()
            .map(|l| {
                let c: Catalog = serde_json::from_str(l.source())
                    .unwrap_or_else(|e| panic!("invalid locale {}: {e}", l.code()));
                (l, c)
            })
            .collect()
    })
}

/// Translate `key`; falls back to English, then to the key itself.
pub fn t(lang: Lang, key: &str) -> &'static str {
    let c = catalogs();
    if let Some(s) = c.get(&lang).and_then(|m| m.get(key)) {
        return s.as_str();
    }
    if let Some(s) = c.get(&Lang::En).and_then(|m| m.get(key)) {
        return s.as_str();
    }
    // Leak once per unknown key: makes missing strings visible, never crashes.
    Box::leak(key.to_string().into_boxed_str())
}

/// Translate and substitute `{name}` placeholders.
pub fn tf(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(lang, key).to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

pub fn keys(lang: Lang) -> Vec<&'static str> {
    let mut k: Vec<&str> = catalogs()[&lang].keys().map(|s| s.as_str()).collect();
    k.sort_unstable();
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_exactly_the_reference_keys() {
        let reference = keys(Lang::En);
        for l in Lang::ALL {
            let k = keys(l);
            let missing: Vec<_> = reference.iter().filter(|x| !k.contains(x)).collect();
            let extra: Vec<_> = k.iter().filter(|x| !reference.contains(x)).collect();
            assert!(missing.is_empty(), "{}: missing {missing:?}", l.code());
            assert!(extra.is_empty(), "{}: extra {extra:?}", l.code());
        }
    }

    #[test]
    fn placeholders_are_preserved_in_every_language() {
        for key in keys(Lang::En) {
            let en = t(Lang::En, key);
            let mut ph: Vec<&str> = en
                .match_indices('{')
                .map(|(i, _)| &en[i..en[i..].find('}').map(|j| i + j + 1).unwrap_or(en.len())])
                .collect();
            ph.sort_unstable();
            for l in Lang::ALL {
                let s = t(l, key);
                for p in &ph {
                    assert!(
                        s.contains(p),
                        "{} / {key}: placeholder {p} missing",
                        l.code()
                    );
                }
                assert!(!s.trim().is_empty(), "{} / {key} empty", l.code());
            }
        }
    }

    #[test]
    fn tag_parsing() {
        assert_eq!(Lang::from_tag("fr-BE"), Lang::Fr);
        assert_eq!(Lang::from_tag("pt_PT"), Lang::Pt);
        assert_eq!(Lang::from_tag("xx"), Lang::En);
    }
}
