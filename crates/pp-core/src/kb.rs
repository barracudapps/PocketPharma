//! Self-medication helper ("what could I take for...?").
//!
//! This is *general information*, not a diagnosis: it lists active ingredients
//! that public leaflets of non-prescription products mention for a symptom,
//! filters out those the user's situation contra-indicates, flags emergencies
//! and tells whether a matching product is already in the cabinet. Every
//! result screen carries the "ask a pharmacist or doctor" warning.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use crate::i18n::{t, Lang};
use crate::model::{Person, StockItem};
use crate::text::{fold, matches};

#[derive(Debug, Clone, Deserialize)]
pub struct Symptom {
    pub id: String,
    pub ingredients: Vec<String>,
    pub emergency: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Ingredient {
    pub id: String,
    pub aliases: Vec<String>,
    pub atc: String,
    /// Minimum age in years for self-medication.
    pub min_age: u32,
    pub max_daily_mg_adult: Option<f64>,
    pub warnings: Vec<String>,
    pub avoid_if: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Kb {
    pub symptoms: Vec<Symptom>,
    pub ingredients: Vec<Ingredient>,
    pub conditions: Vec<String>,
}

pub fn kb() -> &'static Kb {
    static K: OnceLock<Kb> = OnceLock::new();
    K.get_or_init(|| serde_json::from_str(include_str!("../data/kb.json")).expect("valid kb.json"))
}

impl Kb {
    pub fn ingredient(&self, id: &str) -> Option<&Ingredient> {
        self.ingredients.iter().find(|i| i.id == id)
    }
    pub fn symptom(&self, id: &str) -> Option<&Symptom> {
        self.symptoms.iter().find(|s| s.id == id)
    }

    /// Conditions the user can declare (derived ones are hidden).
    pub fn user_conditions(&self) -> impl Iterator<Item = &str> {
        self.conditions
            .iter()
            .map(|s| s.as_str())
            .filter(|c| !matches!(*c, "child" | "asthma_nsaid"))
    }

    /// Free-text symptom search in the user's language (and English as a fallback).
    pub fn search_symptoms(&self, lang: Lang, query: &str) -> Vec<&Symptom> {
        let q = fold(query);
        if q.is_empty() {
            return self.symptoms.iter().collect();
        }
        self.symptoms
            .iter()
            .filter(|s| {
                let k = format!("sym.{}", s.id);
                let kw = format!("sym.{}.keywords", s.id);
                [t(lang, &k), t(lang, &kw), t(Lang::En, &k)]
                    .iter()
                    .any(|txt| matches(&fold(txt), &q))
            })
            .collect()
    }

    /// Which knowledge-base ingredient does a stock item contain?
    pub fn ingredients_of_item(&self, item: &StockItem) -> Vec<&Ingredient> {
        let hay = item.search_text();
        self.ingredients
            .iter()
            .filter(|ing| {
                item.ingredients
                    .iter()
                    .any(|i| fold(i) == fold(&ing.id.replace('_', " ")))
                    || ing.aliases.iter().any(|a| {
                        let a = fold(a);
                        !a.is_empty() && hay.contains(&a)
                    })
            })
            .collect()
    }
}

/// Drug families a user may write as an allergy ("penicillin", "NSAID"...),
/// with the folded fragments that identify a member in an ingredient name.
const FAMILIES: &[(&[&str], &[&str])] = &[
    (
        &[
            "penicilline",
            "penicillin",
            "penicilina",
            "penicillina",
            "penicilinas",
            "penicillines",
            "penicillins",
            "penicillinen",
            "penicilline allergie",
            "betalactamine",
            "betalactamines",
            "beta lactam",
            "beta lactamine",
        ],
        &["cillin", "cilin", "penicil"],
    ),
    (
        &[
            "ains",
            "nsaid",
            "nsaids",
            "aine",
            "aines",
            "fans",
            "nsar",
            "nsaids allergy",
            "anti inflammatoire",
            "anti inflammatoires",
            "anti inflammatory",
            "antiinflammatoire",
            "antiinflamatorio",
            "antiinflamatorios",
            "antinfiammatorio",
            "antinfiammatori",
            "ontstekingsremmer",
            "ontstekingsremmers",
            "entzundungshemmer",
            "rheumamittel",
            "anti inflamatorio",
            "anti inflamatorios",
            "anti inflamatorios nao esteroides",
        ],
        &[
            "ibuprof",
            "ketoprof",
            "naprox",
            "diclofen",
            "acetylsalicyl",
            "acetilsalicil",
            "aspirin",
            "celecox",
            "etoricox",
            "indomet",
            "piroxicam",
            "meloxicam",
            "dexketoprof",
            "flurbiprof",
            "nimesul",
            "aceclofen",
            "mefenam",
        ],
    ),
    (
        &[
            "sulfamide",
            "sulfamides",
            "sulfonamide",
            "sulfonamides",
            "sulfa",
            "sulfamidas",
        ],
        &["sulfa", "sulfameth", "sulfadiaz", "sulfasal"],
    ),
];

/// Does a free-text allergy ("pénicilline", "ibuprofène", "aspirin"...) concern
/// this item? Matches the name or ingredients directly, the knowledge-base
/// aliases of the item's ingredients, and a few well-known drug families.
pub fn allergy_matches(allergy: &str, item: &StockItem) -> bool {
    let a = fold(allergy);
    if a.chars().count() < 3 {
        return false;
    }
    let hay = item.search_text();
    if hay.split(' ').any(|w| w.starts_with(&a)) || (a.len() >= 5 && hay.contains(&a)) {
        return true;
    }
    let k = kb();
    let ings = k.ingredients_of_item(item);
    if ings.iter().any(|i| {
        fold(&i.id.replace('_', " ")).starts_with(&a)
            || i.aliases.iter().any(|al| {
                let al = fold(al);
                !al.is_empty()
                    && (al == a || al.starts_with(&a) || a.starts_with(&al) && al.len() >= 5)
            })
    }) {
        return true;
    }
    FAMILIES.iter().any(|(names, frags)| {
        names.iter().any(|n| fold(n) == a) && frags.iter().any(|f| hay.contains(f))
    })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Situation {
    pub age_years: Option<u32>,
    pub conditions: Vec<String>,
}

impl Situation {
    pub fn for_person(p: Option<&Person>, today: NaiveDate, conditions: Vec<String>) -> Self {
        Self {
            age_years: p.and_then(|p| p.age_years(today)),
            conditions,
        }
    }
    fn has(&self, c: &str) -> bool {
        if c == "child" {
            return self.age_years.is_some_and(|a| a < 16);
        }
        if c == "asthma_nsaid" {
            return self.conditions.iter().any(|x| x == "asthma");
        }
        self.conditions.iter().any(|x| x == c)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Suggestion {
    pub ingredient_id: String,
    /// Reasons it should NOT be used without advice (condition / age keys).
    pub blocked_by: Vec<String>,
    pub warnings: Vec<String>,
    /// Ids of non-expired items in the cabinet containing it.
    pub in_stock: Vec<String>,
    pub max_daily_mg_adult: Option<f64>,
    pub min_age: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Advice {
    /// At least one selected symptom is an emergency: call 112.
    pub emergency: bool,
    pub suggestions: Vec<Suggestion>,
}

pub fn advise(
    symptom_ids: &[String],
    situation: &Situation,
    items: &[StockItem],
    today: NaiveDate,
) -> Advice {
    let k = kb();
    let mut emergency = false;
    let mut order: Vec<&str> = vec![];
    for sid in symptom_ids {
        if let Some(s) = k.symptom(sid) {
            emergency |= s.emergency;
            for i in &s.ingredients {
                if !order.contains(&i.as_str()) {
                    order.push(i);
                }
            }
        }
    }
    if emergency {
        return Advice {
            emergency,
            suggestions: vec![],
        };
    }
    // Ingredients relevant to several selected symptoms come first.
    order.sort_by_key(|id| {
        std::cmp::Reverse(
            symptom_ids
                .iter()
                .filter(|s| {
                    k.symptom(s)
                        .is_some_and(|s| s.ingredients.iter().any(|i| i == id))
                })
                .count(),
        )
    });
    let suggestions = order
        .into_iter()
        .filter_map(|id| k.ingredient(id))
        .map(|ing| {
            let mut blocked_by: Vec<String> = ing
                .avoid_if
                .iter()
                .filter(|c| situation.has(c))
                .cloned()
                .collect();
            if situation.age_years.is_some_and(|a| a < ing.min_age)
                && !blocked_by.iter().any(|b| b == "child")
            {
                blocked_by.push("min_age".into());
            }
            let in_stock = items
                .iter()
                .filter(|it| !it.is_expired(today) && it.quantity > 0.0)
                .filter(|it| k.ingredients_of_item(it).iter().any(|x| x.id == ing.id))
                .map(|it| it.id.clone())
                .collect();
            Suggestion {
                ingredient_id: ing.id.clone(),
                blocked_by,
                warnings: ing.warnings.clone(),
                in_stock,
                max_daily_mg_adult: ing.max_daily_mg_adult,
                min_age: ing.min_age,
            }
        })
        .collect::<Vec<_>>();
    let mut suggestions = suggestions;
    // Safe-for-you first, then in stock first.
    suggestions.sort_by_key(|s| (!s.blocked_by.is_empty(), s.in_stock.is_empty()));
    Advice {
        emergency,
        suggestions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::StockItem;

    fn now() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 5, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    #[test]
    fn kb_is_consistent() {
        let k = kb();
        for s in &k.symptoms {
            for i in &s.ingredients {
                assert!(k.ingredient(i).is_some(), "symptom {} -> unknown {i}", s.id);
            }
            assert_eq!(s.emergency, s.ingredients.is_empty(), "{}", s.id);
        }
        for i in &k.ingredients {
            for c in &i.avoid_if {
                assert!(k.conditions.contains(c), "{} unknown condition {c}", i.id);
            }
        }
        // every text the UI will need exists in English
        for s in &k.symptoms {
            for suffix in ["", ".keywords", ".red_flags"] {
                let key = format!("sym.{}{suffix}", s.id);
                assert_ne!(t(Lang::En, &key), key, "missing {key}");
            }
        }
        for i in &k.ingredients {
            let key = format!("ing.{}", i.id);
            assert_ne!(t(Lang::En, &key), key, "missing {key}");
            for w in &i.warnings {
                let key = format!("warn.{w}");
                assert_ne!(t(Lang::En, &key), key, "missing {key}");
            }
        }
        for c in &k.conditions {
            let key = format!("cond.{c}");
            assert_ne!(t(Lang::En, &key), key, "missing {key}");
        }
    }

    #[test]
    fn advice_filters_and_finds_stock() {
        let mut doli = StockItem::new("Doliprane 1000 mg", now());
        doli.quantity = 8.0;
        let mut expired = StockItem::new("Nurofen 400", now());
        expired.quantity = 10.0;
        expired.expiry = NaiveDate::from_ymd_opt(2025, 1, 1);
        let items = vec![doli.clone(), expired];
        let sit = Situation {
            age_years: Some(30),
            conditions: vec!["pregnancy".into()],
        };
        let a = advise(&["fever".into()], &sit, &items, now().date());
        assert!(!a.emergency);
        let para = a
            .suggestions
            .iter()
            .find(|s| s.ingredient_id == "paracetamol")
            .unwrap();
        assert_eq!(para.in_stock, vec![doli.id]);
        assert!(para.blocked_by.is_empty());
        let ibu = a
            .suggestions
            .iter()
            .find(|s| s.ingredient_id == "ibuprofen")
            .unwrap();
        assert!(ibu.blocked_by.contains(&"pregnancy".to_string()));
        assert!(ibu.in_stock.is_empty(), "expired box must not count");
        assert_eq!(a.suggestions[0].ingredient_id, "paracetamol");
    }

    #[test]
    fn children_and_emergencies() {
        let sit = Situation {
            age_years: Some(8),
            conditions: vec![],
        };
        let a = advise(&["headache".into()], &sit, &[], now().date());
        let asa = a
            .suggestions
            .iter()
            .find(|s| s.ingredient_id == "acetylsalicylic_acid")
            .unwrap();
        assert!(!asa.blocked_by.is_empty());
        let e = advise(
            &["headache".into(), "chest_pain".into()],
            &sit,
            &[],
            now().date(),
        );
        assert!(e.emergency && e.suggestions.is_empty());
    }

    #[test]
    fn symptom_search_is_multilingual() {
        let k = kb();
        let fr = k.search_symptoms(Lang::Fr, "fievre");
        assert!(fr.iter().any(|s| s.id == "fever"));
        let en = k.search_symptoms(Lang::Nl, "fever");
        assert!(en.iter().any(|s| s.id == "fever"));
    }

    #[test]
    fn allergies() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let mut amox = StockItem::new("Amoxicilline Sandoz 500 mg", now);
        amox.ingredients = vec!["amoxicilline".into()];
        let mut nuro = StockItem::new("Nurofen 400", now);
        nuro.ingredients = vec!["ibuprofène".into()];
        let mut aspro = StockItem::new("Aspro 500", now);
        aspro.ingredients = vec!["acide acétylsalicylique".into()];
        let doli = StockItem::new("Doliprane 1000", now);
        assert!(allergy_matches("Pénicilline", &amox));
        assert!(allergy_matches("amoxicilline", &amox));
        assert!(allergy_matches("AINS", &nuro));
        assert!(allergy_matches("ibuprofen", &nuro));
        assert!(allergy_matches("aspirine", &aspro));
        assert!(allergy_matches("NSAID", &aspro));
        assert!(!allergy_matches("pénicilline", &nuro));
        assert!(!allergy_matches("AINS", &doli));
        assert!(!allergy_matches("arachides", &doli));
        assert!(!allergy_matches("ab", &doli));
    }
}
