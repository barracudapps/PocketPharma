//! Side effects of the knowledge-base ingredients, in plain language.
//!
//! Data: `data/side_effects.json`, taken from section 4.8 of the SmPCs and
//! section 4 of the patient leaflets (see its `_source`). Frequencies use the
//! EMA/MedDRA bands. Texts are in the locale files: `se.<effect>` (plain name
//! with the signs to notice) and `se.<effect>.action` for serious effects.
//! General information: the app never links a symptom to a medicine.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::kb::kb;
use crate::model::StockItem;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freq {
    VeryCommon,
    Common,
    Uncommon,
    Rare,
    VeryRare,
    Unknown,
}

impl Freq {
    /// i18n key of the band label ("up to 1 person in 10").
    pub fn key(self) -> &'static str {
        match self {
            Freq::VeryCommon => "se.freq.very_common",
            Freq::Common => "se.freq.common",
            Freq::Uncommon => "se.freq.uncommon",
            Freq::Rare => "se.freq.rare",
            Freq::VeryRare => "se.freq.very_rare",
            Freq::Unknown => "se.freq.unknown",
        }
    }
    /// 0..=4 filled bars for the visual scale (unknown = 0).
    pub fn bars(self) -> u8 {
        match self {
            Freq::VeryCommon => 5,
            Freq::Common => 4,
            Freq::Uncommon => 3,
            Freq::Rare => 2,
            Freq::VeryRare => 1,
            Freq::Unknown => 0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Effect {
    pub effect: String,
    pub freq: Freq,
    pub serious: bool,
}

#[derive(Debug, Deserialize)]
struct Data {
    ingredients: HashMap<String, Vec<Effect>>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(include_str!("../data/side_effects.json"))
            .expect("valid side_effects.json")
    })
}

/// Effects of a knowledge-base ingredient: serious first, then by frequency.
pub fn of_ingredient(id: &str) -> Vec<Effect> {
    let mut v = data().ingredients.get(id).cloned().unwrap_or_default();
    v.sort_by_key(|e| (!e.serious, e.freq));
    v
}

/// (ingredient id, effects) for every knowledge-base ingredient of an item.
pub fn of_item(item: &StockItem) -> Vec<(String, Vec<Effect>)> {
    kb().ingredients_of_item(item)
        .into_iter()
        .map(|i| (i.id.clone(), of_ingredient(&i.id)))
        .filter(|(_, e)| !e.is_empty())
        .collect()
}

/// Every effect id used (for pickers and translation checks).
pub fn all_effects() -> Vec<String> {
    let mut v: Vec<String> = data()
        .ingredients
        .values()
        .flatten()
        .map(|e| e.effect.clone())
        .collect();
    v.sort();
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{t, Lang};

    #[test]
    fn every_kb_ingredient_has_effects() {
        for ing in &kb().ingredients {
            assert!(
                !of_ingredient(&ing.id).is_empty(),
                "no side effects for {}",
                ing.id
            );
        }
    }

    #[test]
    fn every_effect_is_translated() {
        for lang in Lang::ALL {
            for k in [
                "se.freq.very_common",
                "se.freq.common",
                "se.freq.uncommon",
                "se.freq.rare",
                "se.freq.very_rare",
                "se.freq.unknown",
            ] {
                assert_ne!(t(lang, k), k);
            }
            for e in all_effects() {
                let k = format!("se.{e}");
                assert_ne!(t(lang, &k), k, "{lang:?} missing {k}");
            }
            for e in data().ingredients.values().flatten().filter(|e| e.serious) {
                let k = format!("se.{}.action", e.effect);
                assert_ne!(t(lang, &k), k, "{lang:?} missing {k}");
            }
        }
    }

    #[test]
    fn serious_first() {
        let v = of_ingredient("ibuprofen");
        let first_mild = v.iter().position(|e| !e.serious).unwrap_or(v.len());
        assert!(v[first_mild..].iter().all(|e| !e.serious));
    }
}
