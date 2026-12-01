//! Weight-based dose calculation (MDR class IIa software function, see
//! `docs/compliance/mdr-intended-purpose.md`).
//!
//! Everything here is deliberately conservative:
//!
//! * the calculation is **refused** (with a reason, never a guess) when an input is
//!   missing, outdated or outside the range the data was written for;
//! * every figure is rounded **down**, never up;
//! * the result carries an [`Explanation`]: the inputs used, the rule and its source.
//!
//! The figures come from `data/dosing.json` (see [`DosingTable`]); this module holds no
//! clinical value of its own.
//!
//! Conventions
//! * Weight bands are half-open `[min_kg, max_kg)`; `applies.min_weight_kg` and
//!   `applies.max_weight_kg` are inclusive bounds of the validity range.
//! * The adult rule is used from `adult.from_weight_kg` (default 50 kg) upwards, whatever
//!   the age; below it, a matching band wins over the per-kg rule.
//! * The weight used is the latest one dated on or before the reference day. It must be at
//!   most 3 months old for a child (under 12, or unknown age and under 50 kg) and 12
//!   months old for an adult.

use chrono::{Duration, Months, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde::{Deserialize, Deserializer, Serialize};
use std::sync::OnceLock;

use crate::i18n::{t, tf, Lang};
use crate::kb::kb;
use crate::model::{DosageForm, Frequency, IntakeStatus, Person, StockItem, Vault};
use crate::text::fold;

/// Under this age (years) a person is dosed as a child and the weight must be recent.
pub const CHILD_UNDER_YEARS: u32 = 12;
/// Default weight from which the adult rule is used.
pub const DEFAULT_ADULT_FROM_KG: f64 = 50.0;
/// A child's weight older than this (months) is refused.
pub const CHILD_WEIGHT_MAX_MONTHS: u32 = 3;
/// An adult's weight older than this (months) is refused.
pub const ADULT_WEIGHT_MAX_MONTHS: u32 = 12;

fn null_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

// ───────────────────────────── data ─────────────────────────────

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PerKg {
    pub dose_mg_per_kg: Option<f64>,
    pub dose_mg_per_kg_min: Option<f64>,
    pub interval_h_min: Option<f64>,
    pub max_doses_per_day: Option<u32>,
    pub max_mg_per_kg_day: Option<f64>,
    pub max_mg_day_cap: Option<f64>,
    pub max_single_mg_cap: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Applies {
    pub min_weight_kg: Option<f64>,
    pub max_weight_kg: Option<f64>,
    pub min_age_months: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Adult {
    pub from_weight_kg: Option<f64>,
    /// The adult rule starts strictly above `from_weight_kg`.
    #[serde(default, deserialize_with = "null_default")]
    pub from_weight_exclusive: bool,
    /// The adult rule needs this age too (a light adult or a heavy child use the other rules).
    pub from_age_years: Option<u32>,
    pub dose_mg: Option<f64>,
    pub dose_mg_max: Option<f64>,
    pub interval_h_min: Option<f64>,
    pub max_doses_per_day: Option<u32>,
    /// Number of doses per day when each one is `dose_mg_max`.
    pub max_doses_per_day_at_dose_max: Option<u32>,
    pub max_mg_day: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Band {
    pub min_kg: Option<f64>,
    pub max_kg: Option<f64>,
    #[serde(default, deserialize_with = "null_default")]
    pub age_hint: String,
    /// The band starts strictly above `min_kg`.
    #[serde(default, deserialize_with = "null_default")]
    pub min_kg_exclusive: bool,
    #[serde(default, deserialize_with = "null_default")]
    pub max_kg_exclusive: bool,
    pub dose_mg: Option<f64>,
    pub interval_h_min: Option<f64>,
    pub max_per_day: Option<u32>,
}

/// Another source that says the same (or something slightly different): not used in
/// the calculation.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct CrossCheck {
    #[serde(default, deserialize_with = "null_default")]
    pub url: String,
    #[serde(default, deserialize_with = "null_default")]
    pub source: String,
}

/// How a condition (pregnancy, kidney...) changes the advice, from mild to strict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// The dose is still computed, with a warning.
    Caution,
    /// No dose is computed: not advised without a professional's opinion.
    Avoid,
    /// No dose is computed: must not be used.
    Contraindicated,
}

impl Effect {
    pub fn key(self) -> &'static str {
        match self {
            Effect::Caution => "dose.effect.caution",
            Effect::Avoid => "dose.effect.avoid",
            Effect::Contraindicated => "dose.effect.contraindicated",
        }
    }
    fn parse(s: &str) -> Option<Effect> {
        match s.trim() {
            "caution" => Some(Effect::Caution),
            "avoid" => Some(Effect::Avoid),
            "contraindicated" => Some(Effect::Contraindicated),
            _ => None,
        }
    }
}

/// A note of the data file: either plain text (or a locale key) or a rule that depends
/// on the person's condition. Written as `"pregnancy_t3:contraindicated"` or as an object
/// `{"when": ..., "effect": ..., "text_key": ...}`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Note {
    Text(String),
    Rule {
        when: String,
        effect: String,
        #[serde(default)]
        text_key: Option<String>,
    },
}

const CONDITIONS: [&str; 11] = [
    "pregnancy",
    "pregnancy_t1",
    "pregnancy_t2",
    "pregnancy_t3",
    "breastfeeding",
    "kidney_mild",
    "kidney_moderate",
    "kidney_severe",
    "liver_mild",
    "liver_moderate",
    "liver_severe",
];

/// A condition rule extracted from the notes.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionRule {
    pub when: String,
    pub effect: Effect,
    pub text_key: Option<String>,
}

impl Note {
    fn as_rule(&self) -> Option<ConditionRule> {
        match self {
            Note::Rule {
                when,
                effect,
                text_key,
            } => {
                let e = Effect::parse(effect)?;
                CONDITIONS.contains(&when.as_str()).then(|| ConditionRule {
                    when: when.clone(),
                    effect: e,
                    text_key: text_key.clone().filter(|k| !k.is_empty()),
                })
            }
            Note::Text(s) => {
                let (w, e) = s.split_once(':')?;
                let e = Effect::parse(e)?;
                CONDITIONS.contains(&w.trim()).then(|| ConditionRule {
                    when: w.trim().to_string(),
                    effect: e,
                    text_key: None,
                })
            }
        }
    }
    fn as_text(&self) -> Option<&str> {
        match self {
            Note::Text(s) if self.as_rule().is_none() && !s.trim().is_empty() => Some(s.trim()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct IngredientRule {
    pub id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub route: String,
    pub per_kg: Option<PerKg>,
    pub applies: Option<Applies>,
    pub adult: Option<Adult>,
    #[serde(default, deserialize_with = "null_default")]
    pub bands: Vec<Band>,
    #[serde(default, deserialize_with = "null_default")]
    pub notes: Vec<Note>,
    #[serde(default, deserialize_with = "null_default")]
    pub source_url: String,
    #[serde(default, deserialize_with = "null_default")]
    pub source: String,
    #[serde(default, deserialize_with = "null_default")]
    pub cross_checks: Vec<CrossCheck>,
}

impl IngredientRule {
    /// Condition rules of the notes, then those implied by the knowledge base's
    /// "ask for advice" conditions (`avoid_if`): pregnancy -> avoid, kidney or liver
    /// disease -> caution when mild, avoid from moderate. Explicit notes come first, so
    /// their text key wins for the same condition and effect.
    pub fn condition_rules(&self) -> Vec<ConditionRule> {
        let mut v: Vec<ConditionRule> = self.notes.iter().filter_map(Note::as_rule).collect();
        if let Some(ing) = kb().ingredient(&self.id) {
            let mut add = |when: &str, effect: Effect| {
                if !v.iter().any(|r| r.when == when && r.effect == effect) {
                    v.push(ConditionRule {
                        when: when.into(),
                        effect,
                        text_key: None,
                    });
                }
            };
            for c in &ing.avoid_if {
                match c.as_str() {
                    "pregnancy" => add("pregnancy", Effect::Avoid),
                    "breastfeeding" => add("breastfeeding", Effect::Avoid),
                    "kidney_disease" => {
                        add("kidney_mild", Effect::Caution);
                        add("kidney_moderate", Effect::Avoid);
                    }
                    "liver_disease" => {
                        add("liver_mild", Effect::Caution);
                        add("liver_moderate", Effect::Avoid);
                    }
                    _ => {}
                }
            }
        }
        v
    }
    /// Informational notes (plain text or locale keys), condition rules excluded.
    pub fn info_notes(&self) -> Vec<String> {
        self.notes
            .iter()
            .filter_map(|n| n.as_text().map(str::to_string))
            .collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct DosingTable {
    #[serde(rename = "_source", default, deserialize_with = "null_default")]
    pub source_note: String,
    #[serde(default, deserialize_with = "null_default")]
    pub ingredients: Vec<IngredientRule>,
}

impl DosingTable {
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
    /// First entry of an ingredient (whatever its route).
    pub fn rule(&self, id: &str) -> Option<&IngredientRule> {
        self.ingredients.iter().find(|r| r.id == id)
    }
    /// The entry of an ingredient for a route ("oral", "rectal"...); an entry without a
    /// route fits any.
    pub fn rule_for(&self, id: &str, route: &str) -> Option<&IngredientRule> {
        self.ingredients
            .iter()
            .find(|r| r.id == id && (r.route.is_empty() || r.route == route))
    }
}

/// The dosing data bundled with the app.
pub fn table() -> &'static DosingTable {
    static T: OnceLock<DosingTable> = OnceLock::new();
    T.get_or_init(|| {
        DosingTable::from_json(include_str!("../data/dosing.json")).expect("valid dosing.json")
    })
}

// ───────────────────────────── refusals ─────────────────────────────

/// Why no dose is given. Each reason has a locale key (`dose.refuse.*`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Refusal {
    /// The medicine has no entry in the dosing data.
    NoDosingData,
    /// Several active ingredients: the app computes nothing for combinations.
    CombinationProduct,
    /// Cream, spray, drops...: a dose in mg per unit does not apply.
    UnsupportedForm,
    /// The strength per tablet / per ml is unknown or unreadable.
    UnitStrengthUnknown,
    /// Strength text and "mg per unit" disagree.
    UnitStrengthAmbiguous,
    /// No weight recorded.
    WeightMissing,
    /// A weight without a date (older versions): enter it again.
    WeightUndated,
    /// The latest weight is too old.
    WeightOutdated {
        date: NaiveDate,
        days: i64,
        max_months: u32,
    },
    /// Needed, but the birth date is missing.
    AgeUnknown,
    BelowMinAge {
        age_months: u32,
        min_months: u32,
    },
    BelowMinWeight {
        kg: f64,
        min_kg: f64,
    },
    AboveMaxWeight {
        kg: f64,
        max_kg: f64,
    },
    /// The data holds no rule for this weight.
    NoRuleForWeight,
    /// One dose would be smaller than the smallest practical unit.
    DoseBelowPracticalUnit,
    /// A declared condition (pregnancy, kidney, liver...) forbids or discourages it.
    Condition {
        when: String,
        effect: Effect,
        text_key: Option<String>,
    },
}

impl Refusal {
    pub fn key(&self) -> &'static str {
        match self {
            Refusal::NoDosingData => "dose.refuse.no_data",
            Refusal::CombinationProduct => "dose.refuse.combination",
            Refusal::UnsupportedForm => "dose.refuse.form",
            Refusal::UnitStrengthUnknown => "dose.refuse.strength",
            Refusal::UnitStrengthAmbiguous => "dose.refuse.strength_ambiguous",
            Refusal::WeightMissing => "dose.refuse.weight_missing",
            Refusal::WeightUndated => "dose.refuse.weight_undated",
            Refusal::WeightOutdated { .. } => "dose.refuse.weight_outdated",
            Refusal::AgeUnknown => "dose.refuse.age_unknown",
            Refusal::BelowMinAge { .. } => "dose.refuse.min_age",
            Refusal::BelowMinWeight { .. } => "dose.refuse.min_weight",
            Refusal::AboveMaxWeight { .. } => "dose.refuse.max_weight",
            Refusal::NoRuleForWeight => "dose.refuse.no_rule",
            Refusal::DoseBelowPracticalUnit => "dose.refuse.too_small",
            Refusal::Condition { .. } => "dose.refuse.condition",
        }
    }
    /// Values for the placeholders of [`Refusal::key`]'s text.
    pub fn args(&self) -> Vec<(String, String)> {
        let f = |x: f64| fmt_num(x);
        match self {
            Refusal::WeightOutdated {
                date,
                days,
                max_months,
            } => vec![
                ("date".into(), date.to_string()),
                ("days".into(), days.to_string()),
                ("months".into(), max_months.to_string()),
            ],
            Refusal::BelowMinAge {
                age_months,
                min_months,
            } => vec![
                ("age".into(), age_months.to_string()),
                ("min".into(), min_months.to_string()),
            ],
            Refusal::BelowMinWeight { kg, min_kg } => {
                vec![("kg".into(), f(*kg)), ("min".into(), f(*min_kg))]
            }
            Refusal::AboveMaxWeight { kg, max_kg } => {
                vec![("kg".into(), f(*kg)), ("max".into(), f(*max_kg))]
            }
            _ => vec![],
        }
    }
    /// The explanation in the user's language. `fmt_date` formats a date for display.
    pub fn message(&self, lang: Lang, fmt_date: impl Fn(NaiveDate) -> String) -> String {
        match self {
            Refusal::Condition {
                when,
                effect,
                text_key,
            } => {
                if let Some(k) = text_key.as_deref().filter(|k| t(lang, k) != *k) {
                    return t(lang, k).to_string();
                }
                tf(
                    lang,
                    self.key(),
                    &[
                        ("condition", t(lang, &format!("dose.when.{when}"))),
                        ("effect", t(lang, effect.key())),
                    ],
                )
            }
            Refusal::WeightOutdated {
                date,
                days,
                max_months,
            } => tf(
                lang,
                self.key(),
                &[
                    ("date", &fmt_date(*date)),
                    ("days", &days.to_string()),
                    ("months", &max_months.to_string()),
                ],
            ),
            _ => {
                let args = self.args();
                let refs: Vec<(&str, &str)> =
                    args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                tf(lang, self.key(), &refs)
            }
        }
    }
    /// True for refusals that mean "do not use" rather than "missing data".
    pub fn is_contraindication(&self) -> bool {
        matches!(
            self,
            Refusal::Condition {
                effect: Effect::Contraindicated,
                ..
            }
        )
    }
}

fn fmt_num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x:.1}")
    }
}

// ───────────────────────── conditions ─────────────────────────

/// A condition of the person that matches a rule of the data.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConditionHit {
    pub when: String,
    pub effect: Effect,
    pub text_key: Option<String>,
}

impl ConditionHit {
    /// Locale key naming the condition ("pregnancy, 3rd trimester").
    pub fn label_key(&self) -> String {
        format!("dose.when.{}", self.when)
    }
}

/// Does the person match the condition token of a rule? Unknown trimester (pregnant
/// without a due date) matches every trimester: the strictest reading applies.
pub fn condition_matches(p: &Person, when: &str, on: NaiveDate) -> bool {
    match when {
        "pregnancy" => p.pregnant,
        "pregnancy_t1" | "pregnancy_t2" | "pregnancy_t3" => {
            if !p.pregnant {
                return false;
            }
            let Some(w) = p.pregnancy_weeks(on) else {
                return true;
            };
            match when {
                "pregnancy_t1" => w < 14,
                "pregnancy_t2" => (14..28).contains(&w),
                _ => w >= 28,
            }
        }
        "breastfeeding" => p.breastfeeding,
        "kidney_mild" => p.kidney.level() >= 1,
        "kidney_moderate" => p.kidney.level() >= 2,
        "kidney_severe" => p.kidney.level() >= 3,
        "liver_mild" => p.liver.level() >= 1,
        "liver_moderate" => p.liver.level() >= 2,
        "liver_severe" => p.liver.level() >= 3,
        _ => false,
    }
}

/// Condition rules of an ingredient that apply to this person, most severe first.
pub fn condition_hits(p: &Person, rule: &IngredientRule, on: NaiveDate) -> Vec<ConditionHit> {
    let mut v: Vec<ConditionHit> = rule
        .condition_rules()
        .into_iter()
        .filter(|r| condition_matches(p, &r.when, on))
        .map(|r| ConditionHit {
            when: r.when,
            effect: r.effect,
            text_key: r.text_key,
        })
        .collect();
    v.sort_by(|a, b| b.effect.cmp(&a.effect).then(a.when.cmp(&b.when)));
    v
}

// ───────────────────────── strengths and units ─────────────────────────

/// How one unit of the medicine is counted and how finely it can be divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitKind {
    /// Tablet: may be halved.
    Tablet,
    /// Capsule, sachet, suppository, lozenge: whole units only.
    Whole,
    /// Liquid, counted in ml, measured to 0.5 ml.
    Millilitre,
}

impl UnitKind {
    pub fn step(self) -> f64 {
        match self {
            UnitKind::Tablet | UnitKind::Millilitre => 0.5,
            UnitKind::Whole => 1.0,
        }
    }
}

/// "120 mg/5 ml", "2,5 mg / ml", "1 g/100 ml" -> mg per ml (24, 2.5, 10).
pub fn parse_mg_per_ml(s: &str) -> Option<f64> {
    let s = s.trim().to_lowercase().replace(',', ".");
    let (left, right) = s.split_once('/')?;
    let mg = crate::catalogue::parse_strength_mg(left)?;
    let right = right.trim();
    let num: String = right
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let rest = right[num.len()..].trim();
    let n: f64 = if num.is_empty() {
        1.0
    } else {
        num.parse().ok()?
    };
    let unit = rest.split_whitespace().next().unwrap_or("");
    let ml = match unit {
        "ml" | "millilitre" | "millilitres" | "milliliter" | "milliliters" | "millilitro"
        | "millilitri" | "milliliter." => n,
        "l" | "litre" | "liter" => n * 1000.0,
        _ => return None,
    };
    (n > 0.0 && ml > 0.0 && mg > 0.0).then(|| mg / ml)
}

/// mg of active ingredient in one unit (tablet, capsule, ml...) and how the unit counts.
/// Refuses when it is unknown, unreadable or contradictory.
pub fn unit_strength(item: &StockItem) -> Result<(f64, UnitKind), Refusal> {
    let positive = |x: Option<f64>| x.filter(|x| x.is_finite() && *x > 0.0);
    match item.form {
        DosageForm::Tablet => solid(item, UnitKind::Tablet),
        DosageForm::Capsule
        | DosageForm::Lozenge
        | DosageForm::Sachet
        | DosageForm::Suppository => solid(item, UnitKind::Whole),
        DosageForm::Syrup => {
            let from_text = positive(parse_mg_per_ml(&item.strength));
            match (from_text, positive(item.strength_mg)) {
                (Some(t), Some(m)) if (t - m).abs() > t * 0.01 => {
                    Err(Refusal::UnitStrengthAmbiguous)
                }
                (Some(t), _) => Ok((t, UnitKind::Millilitre)),
                // "mg per unit" alone is not enough for a liquid: per ml or per 5 ml?
                (None, _) => Err(Refusal::UnitStrengthUnknown),
            }
        }
        _ => Err(Refusal::UnsupportedForm),
    }
}

fn solid(item: &StockItem, kind: UnitKind) -> Result<(f64, UnitKind), Refusal> {
    let mg = item
        .strength_mg
        .or_else(|| crate::catalogue::parse_strength_mg(&item.strength))
        .filter(|x| x.is_finite() && *x > 0.0)
        .ok_or(Refusal::UnitStrengthUnknown)?;
    Ok((mg, kind))
}

fn floor_to(x: f64, step: f64) -> f64 {
    // The epsilon only absorbs binary floating-point error (e.g. 0.1 * 3).
    ((x / step) + 1e-9).floor() * step
}

// ───────────────────────── ingredient resolution ─────────────────────────

/// Ingredient identifiers of an item: knowledge-base ids plus the declared names that
/// the knowledge base does not know (folded, spaces as underscores).
fn candidate_ids(item: &StockItem) -> Vec<String> {
    let k = kb();
    let found = k.ingredients_of_item(item);
    let mut ids: Vec<String> = found.iter().map(|i| i.id.clone()).collect();
    for raw in &item.ingredients {
        let f = fold(raw);
        if f.is_empty() {
            continue;
        }
        let covered = found.iter().any(|i| {
            fold(&i.id.replace('_', " ")) == f
                || i.aliases.iter().any(|a| {
                    let a = fold(a);
                    !a.is_empty() && f.contains(&a)
                })
        });
        let id = f.replace(' ', "_");
        if !covered && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// The single active ingredient id of an item (None for combinations or unknown).
pub fn item_ingredient_id(item: &StockItem) -> Option<String> {
    let mut ids = candidate_ids(item);
    (ids.len() == 1).then(|| ids.remove(0))
}

/// Route by which a dosage form is taken, to pick the matching entry of the data.
pub fn route_of(form: DosageForm) -> &'static str {
    match form {
        DosageForm::Suppository => "rectal",
        _ => "oral",
    }
}

/// The dosing rule that applies to an item.
pub fn rule_for_item<'a>(
    item: &StockItem,
    table: &'a DosingTable,
) -> Result<&'a IngredientRule, Refusal> {
    let ids = candidate_ids(item);
    match ids.as_slice() {
        [] => Err(Refusal::NoDosingData),
        [one] => table
            .rule_for(one, route_of(item.form))
            .ok_or(Refusal::NoDosingData),
        _ => Err(Refusal::CombinationProduct),
    }
}

// ───────────────────────── limits (per ingredient, in mg) ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    PerKg,
    Band,
    Adult,
}

/// The inputs and rules behind a result, so that the user (and an auditor) can check it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Explanation {
    pub ingredient: String,
    pub rule_kind: RuleKind,
    pub weight_kg: f64,
    pub weight_date: NaiveDate,
    pub age_months: Option<u32>,
    pub reference_day: NaiveDate,
    /// mg per kg per dose actually used (per-kg rule only): (min, max).
    pub per_kg: Option<(f64, f64)>,
    /// Limits that lowered the result: "max_single_mg_cap", "max_mg_day_cap", "max_mg_per_kg_day".
    pub caps_applied: Vec<&'static str>,
    pub source: String,
    pub source_url: String,
    /// Informational notes of the data (text or locale keys).
    pub notes: Vec<String>,
    /// mg per unit of the item, filled in by [`dose_for`].
    pub strength_mg_per_unit: Option<f64>,
}

/// Per-dose and per-day limits of one ingredient for one person, in mg.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Limits {
    pub dose_mg_min: f64,
    pub dose_mg_max: f64,
    pub interval_h_min: Option<f64>,
    /// Most doses in 24 h (the stricter of the interval, the data and the daily mg).
    pub max_doses_per_day: Option<u32>,
    /// Most doses in 24 h when each one is `dose_mg_max` (None when the range is a point).
    pub max_doses_at_dose_max: Option<u32>,
    pub max_mg_per_day: Option<f64>,
    pub cautions: Vec<ConditionHit>,
    pub explanation: Explanation,
}

fn resolve_weight(
    p: &Person,
    on: NaiveDate,
) -> Result<(crate::model::Measurement, Option<u32>), Refusal> {
    let Some(m) = p.weight_on(on) else {
        return Err(if p.weights.is_empty() && p.weight_kg.is_some() {
            Refusal::WeightUndated
        } else {
            Refusal::WeightMissing
        });
    };
    if !m.value.is_finite() || m.value <= 0.0 || m.value >= 500.0 {
        return Err(Refusal::WeightMissing);
    }
    let age_years = p.age_years(on);
    let child = match age_years {
        Some(a) => a < CHILD_UNDER_YEARS,
        None => m.value < DEFAULT_ADULT_FROM_KG,
    };
    let months = if child {
        CHILD_WEIGHT_MAX_MONTHS
    } else {
        ADULT_WEIGHT_MAX_MONTHS
    };
    let limit = m.date.checked_add_months(Months::new(months));
    if limit.is_none_or(|l| l < on) {
        return Err(Refusal::WeightOutdated {
            date: m.date,
            days: (on - m.date).num_days(),
            max_months: months,
        });
    }
    Ok((m, p.age_months(on)))
}

/// Does the weight fall in the band? (`min_kg <= w <= max_kg`, either end strict on request.)
fn band_matches(b: &Band, w: f64) -> bool {
    let lo = match b.min_kg {
        None => true,
        Some(m) if b.min_kg_exclusive => w > m,
        Some(m) => w >= m,
    };
    let hi = match b.max_kg {
        None => true,
        Some(m) if b.max_kg_exclusive => w < m,
        Some(m) => w <= m,
    };
    lo && hi
}

/// Is the weight under the start of the band?
fn below_band(b: &Band, w: f64) -> bool {
    match b.min_kg {
        None => false,
        Some(m) if b.min_kg_exclusive => w <= m,
        Some(m) => w < m,
    }
}

/// Per-dose and per-day limits of an ingredient for a person on a given day.
pub fn limits_at(p: &Person, rule: &IngredientRule, on: NaiveDate) -> Result<Limits, Refusal> {
    // 1. Declared conditions first: they are the strongest message.
    let mut cautions = vec![];
    for h in condition_hits(p, rule, on) {
        if h.effect >= Effect::Avoid {
            return Err(Refusal::Condition {
                when: h.when,
                effect: h.effect,
                text_key: h.text_key,
            });
        }
        cautions.push(h);
    }
    // 2. Weight, age, and whether the adult rule applies.
    let (m, age_months) = resolve_weight(p, on)?;
    let w = m.value;
    let age_years = p.age_years(on);
    let mut adult = None;
    if let Some(ad) = &rule.adult {
        let from = ad.from_weight_kg.unwrap_or(DEFAULT_ADULT_FROM_KG);
        let heavy = if ad.from_weight_exclusive {
            w > from
        } else {
            w >= from
        };
        if heavy {
            match (ad.from_age_years, age_years) {
                (None, _) => adult = Some(ad),
                (Some(_), None) => return Err(Refusal::AgeUnknown),
                (Some(min), Some(a)) if a >= min => adult = Some(ad),
                _ => {} // heavy but young: the child rules decide
            }
        }
    }
    // 3. Validity range. The upper weight limit belongs to the child rules.
    if let Some(a) = &rule.applies {
        if let Some(min) = a.min_weight_kg {
            if w < min {
                return Err(Refusal::BelowMinWeight { kg: w, min_kg: min });
            }
        }
        if let Some(max) = a.max_weight_kg {
            if adult.is_none() && w > max {
                return Err(Refusal::AboveMaxWeight { kg: w, max_kg: max });
            }
        }
        if let Some(min) = a.min_age_months {
            match age_months {
                None => return Err(Refusal::AgeUnknown),
                Some(am) if am < min => {
                    return Err(Refusal::BelowMinAge {
                        age_months: am,
                        min_months: min,
                    })
                }
                _ => {}
            }
        }
    }
    // 4. Rule: adult, else a band, else the per-kg calculation.
    let pk = rule.per_kg.as_ref();
    let pk_hi = pk.and_then(|k| k.dose_mg_per_kg.or(k.dose_mg_per_kg_min));
    let kind;
    let mut lo;
    let mut hi;
    let interval;
    let mut max_doses;
    let mut at_max = None;
    let mut max_day;
    let mut per_kg_used = None;
    let mut caps: Vec<&'static str> = vec![];
    if let Some(ad) = adult {
        let dose = ad
            .dose_mg
            .or(ad.dose_mg_max)
            .ok_or(Refusal::NoRuleForWeight)?;
        kind = RuleKind::Adult;
        lo = dose;
        hi = ad.dose_mg_max.unwrap_or(dose).max(dose);
        interval = ad.interval_h_min;
        max_doses = ad.max_doses_per_day;
        at_max = ad.max_doses_per_day_at_dose_max;
        max_day = ad.max_mg_day;
    } else {
        let usable: Vec<&Band> = rule.bands.iter().filter(|b| b.dose_mg.is_some()).collect();
        let band = usable.iter().find(|b| band_matches(b, w));
        // Under every band the per-kg calculation applies; between or above bands the data
        // has no rule: no dose.
        let per_kg_ok = band.is_none() && usable.iter().all(|b| below_band(b, w));
        if let Some(b) = band {
            let dose = b.dose_mg.unwrap_or_default();
            kind = RuleKind::Band;
            lo = dose;
            hi = dose;
            interval = b.interval_h_min.or(pk.and_then(|k| k.interval_h_min));
            max_doses = b.max_per_day;
            max_day = b.max_per_day.map(|n| n as f64 * dose);
        } else if let (true, Some(k), Some(hi_kg)) = (per_kg_ok, pk, pk_hi) {
            let lo_kg = k.dose_mg_per_kg_min.unwrap_or(hi_kg).min(hi_kg);
            kind = RuleKind::PerKg;
            per_kg_used = Some((lo_kg, hi_kg));
            lo = lo_kg * w;
            hi = hi_kg * w;
            interval = k.interval_h_min;
            max_doses = k.max_doses_per_day;
            max_day = max_doses.map(|n| n as f64 * hi);
        } else {
            return Err(Refusal::NoRuleForWeight);
        }
        // The per-kg block's ceilings also bound a band: the stricter limit wins.
        if let Some(k) = pk {
            if let Some(cap) = k.max_single_mg_cap {
                if hi > cap {
                    hi = cap;
                    caps.push("max_single_mg_cap");
                }
                lo = lo.min(hi);
            }
            let mut best = max_day;
            let mut winner = None;
            for (v, name) in [
                (k.max_mg_per_kg_day.map(|x| x * w), "max_mg_per_kg_day"),
                (k.max_mg_day_cap, "max_mg_day_cap"),
            ] {
                if let Some(v) = v {
                    if best.is_none_or(|cur| v < cur) {
                        best = Some(v);
                        winner = Some(name);
                    }
                }
            }
            max_day = best;
            caps.extend(winner);
        }
    }
    if !(hi.is_finite() && hi > 0.0) {
        return Err(Refusal::NoRuleForWeight);
    }
    // 5. Number of doses: the interval, the data and the daily mg all limit it.
    if max_doses.is_none() {
        max_doses = interval
            .filter(|i| *i > 0.0)
            .map(|i| (24.0 / i).floor() as u32);
    }
    if let Some(day) = max_day {
        let by_mg = |dose: f64| (day / dose + 1e-9).floor() as u32;
        let n = by_mg(if adult.is_some() { lo } else { hi });
        if n == 0 {
            return Err(Refusal::NoRuleForWeight);
        }
        max_doses = Some(max_doses.map_or(n, |m| m.min(n)));
        if adult.is_none() {
            // Fewer doses than the leaflet table when the weight-based ceiling is lower.
            max_day = Some(day.min(max_doses.unwrap_or(n) as f64 * hi));
        }
        if at_max.is_none() && hi > lo + 1e-9 {
            at_max = Some(by_mg(hi).min(max_doses.unwrap_or(u32::MAX)));
        }
    }
    Ok(Limits {
        dose_mg_min: lo.min(hi),
        dose_mg_max: hi,
        interval_h_min: interval,
        max_doses_per_day: max_doses,
        max_doses_at_dose_max: at_max,
        // Never rounded up: whole mg, downwards.
        max_mg_per_day: max_day.map(f64::floor),
        cautions,
        explanation: Explanation {
            ingredient: rule.id.clone(),
            rule_kind: kind,
            weight_kg: m.value,
            weight_date: m.date,
            age_months,
            reference_day: on,
            per_kg: per_kg_used,
            caps_applied: caps,
            source: rule.source.clone(),
            source_url: rule.source_url.clone(),
            notes: rule.info_notes(),
            strength_mg_per_unit: None,
        },
    })
}

// ───────────────────────── dose for an item ─────────────────────────

/// A computed dose for one person and one medicine. Doses are rounded down to the
/// smallest practical unit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoseAdvice {
    pub ingredient: String,
    pub unit: UnitKind,
    pub strength_mg_per_unit: f64,
    pub units_min: f64,
    pub units_max: f64,
    /// What the rounded units contain, in mg.
    pub mg_min: f64,
    pub mg_max: f64,
    pub interval_h_min: Option<f64>,
    pub max_doses_per_day: Option<u32>,
    pub max_doses_at_dose_max: Option<u32>,
    pub max_mg_per_day: Option<f64>,
    pub max_units_per_day: Option<f64>,
    pub cautions: Vec<ConditionHit>,
    pub explanation: Explanation,
}

/// Dose of `item` for `person` on day `on`, or the reason why none is given.
pub fn dose_for(
    person: &Person,
    item: &StockItem,
    on: NaiveDate,
    table: &DosingTable,
) -> Result<DoseAdvice, Refusal> {
    let rule = rule_for_item(item, table)?;
    let (s, unit) = unit_strength(item)?;
    let limits = limits_at(person, rule, on)?;
    let step = unit.step();
    let hi_units = floor_to(limits.dose_mg_max / s, step);
    if hi_units < step {
        return Err(Refusal::DoseBelowPracticalUnit);
    }
    let lo_units = floor_to(limits.dose_mg_min / s, step).clamp(step, hi_units);
    let mut explanation = limits.explanation;
    explanation.strength_mg_per_unit = Some(s);
    Ok(DoseAdvice {
        ingredient: rule.id.clone(),
        unit,
        strength_mg_per_unit: s,
        units_min: lo_units,
        units_max: hi_units,
        mg_min: lo_units * s,
        mg_max: hi_units * s,
        interval_h_min: limits.interval_h_min,
        max_doses_per_day: limits.max_doses_per_day,
        max_doses_at_dose_max: limits.max_doses_at_dose_max,
        max_mg_per_day: limits.max_mg_per_day,
        max_units_per_day: limits.max_mg_per_day.map(|m| floor_to(m / s, step)),
        cautions: limits.cautions,
        explanation,
    })
}

// ───────────────────────── regimen check ─────────────────────────

/// Something about a planned regimen that exceeds the computed limits.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "issue", rename_all = "snake_case")]
pub enum RegimenIssue {
    DoseAboveMax { dose: f64, max: f64 },
    TooManyPerDay { per_day: u32, max: u32 },
    DailyMgOver { mg: f64, max: f64 },
    IntervalTooShort { hours: f64, min_hours: f64 },
}

impl RegimenIssue {
    pub fn key(&self) -> &'static str {
        match self {
            RegimenIssue::DoseAboveMax { .. } => "dose.issue.dose_above",
            RegimenIssue::TooManyPerDay { .. } => "dose.issue.too_many",
            RegimenIssue::DailyMgOver { .. } => "dose.issue.daily_over",
            RegimenIssue::IntervalTooShort { .. } => "dose.issue.interval",
        }
    }
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            RegimenIssue::DoseAboveMax { dose, max } => {
                vec![
                    ("dose".into(), fmt_num(*dose)),
                    ("max".into(), fmt_num(*max)),
                ]
            }
            RegimenIssue::TooManyPerDay { per_day, max } => vec![
                ("n".into(), per_day.to_string()),
                ("max".into(), max.to_string()),
            ],
            RegimenIssue::DailyMgOver { mg, max } => {
                vec![("mg".into(), fmt_num(*mg)), ("max".into(), fmt_num(*max))]
            }
            RegimenIssue::IntervalTooShort { hours, min_hours } => vec![
                ("hours".into(), fmt_num(*hours)),
                ("min".into(), fmt_num(*min_hours)),
            ],
        }
    }
}

fn minutes(t: NaiveTime) -> i64 {
    (t.hour() * 60 + t.minute()) as i64
}

/// Doses per day and the shortest gap (hours) between two doses of a frequency.
pub fn frequency_profile(f: &Frequency) -> (u32, Option<f64>) {
    let from_times = |times: &[NaiveTime]| {
        let mut m: Vec<i64> = times.iter().map(|t| minutes(*t)).collect();
        m.sort_unstable();
        m.dedup();
        let n = m.len() as u32;
        if m.len() < 2 {
            return (n, None);
        }
        let mut gap = m[0] + 24 * 60 - m[m.len() - 1];
        for w in m.windows(2) {
            gap = gap.min(w[1] - w[0]);
        }
        (n, Some(gap as f64 / 60.0))
    };
    match f {
        Frequency::Daily { times } | Frequency::Weekly { times, .. } => from_times(times),
        Frequency::EveryHours { hours, start_time } => {
            let h = (*hours).clamp(1, 24) as i64;
            let mut times = vec![];
            let mut m = minutes(*start_time);
            while m < 24 * 60 {
                times.push(NaiveTime::from_hms_opt((m / 60) as u32, (m % 60) as u32, 0).unwrap());
                m += h * 60;
            }
            let (n, gap) = from_times(&times);
            (n, gap.or(Some(h as f64)).map(|g| g.min(h as f64)))
        }
        Frequency::AsNeeded {
            min_interval_hours,
            max_per_day,
        } => (*max_per_day, Some(*min_interval_hours as f64)),
    }
}

/// Compare a planned regimen (`dose` units per intake) with the computed limits.
/// Returns the reason why it cannot be checked when the dose is refused.
pub fn check_regimen(
    person: &Person,
    item: &StockItem,
    dose: f64,
    freq: &Frequency,
    on: NaiveDate,
    table: &DosingTable,
) -> Result<Vec<RegimenIssue>, Refusal> {
    let advice = dose_for(person, item, on, table)?;
    let mut out = vec![];
    if dose > advice.units_max + 1e-9 {
        out.push(RegimenIssue::DoseAboveMax {
            dose,
            max: advice.units_max,
        });
    }
    let (per_day, gap) = frequency_profile(freq);
    if let Some(max) = advice.max_doses_per_day {
        if per_day > max {
            out.push(RegimenIssue::TooManyPerDay { per_day, max });
        }
    }
    if let Some(max) = advice.max_mg_per_day {
        let mg = per_day as f64 * dose * advice.strength_mg_per_unit;
        if mg > max + 1e-9 {
            out.push(RegimenIssue::DailyMgOver { mg, max });
        }
    }
    if let (Some(min), Some(g)) = (advice.interval_h_min, gap) {
        if per_day > 1 && g + 1e-9 < min {
            out.push(RegimenIssue::IntervalTooShort {
                hours: g,
                min_hours: min,
            });
        }
    }
    Ok(out)
}

// ───────────────────────── intakes ─────────────────────────

/// Taken intakes of one person for one ingredient in `(since, until]`, with the mg
/// each one contained (None when the item's strength is unusable).
pub fn ingredient_intakes(
    v: &Vault,
    person_id: &str,
    ingredient: &str,
    since: NaiveDateTime,
    until: NaiveDateTime,
) -> Vec<(NaiveDateTime, Option<f64>)> {
    let mut out: Vec<(NaiveDateTime, Option<f64>)> = v
        .intakes
        .iter()
        .filter(|i| {
            i.person_id == person_id
                && i.status == IntakeStatus::Taken
                && i.at > since
                && i.at <= until
        })
        .filter_map(|i| {
            let item = i.item_id.as_deref().and_then(|id| v.pharmacy.item(id))?;
            (item_ingredient_id(item).as_deref() == Some(ingredient)).then(|| {
                let mg = unit_strength(item).ok().map(|(s, _)| s * i.amount);
                (i.at, mg)
            })
        })
        .collect();
    out.sort_by_key(|x| x.0);
    out
}

/// A problem found when recording an intake.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "issue", rename_all = "snake_case")]
pub enum IntakeIssue {
    /// Less than the minimum interval since the previous dose.
    TooSoon { since_min: i64, min_hours: f64 },
    /// More than the computed single dose.
    AboveSingleDose { amount: f64, max: f64 },
    /// The last 24 h would exceed the computed daily maximum.
    DailyMaxExceeded { mg: f64, max_mg: f64 },
}

impl IntakeIssue {
    pub fn key(&self) -> &'static str {
        match self {
            IntakeIssue::TooSoon { .. } => "dose.intake.too_soon",
            IntakeIssue::AboveSingleDose { .. } => "dose.intake.above_single",
            IntakeIssue::DailyMaxExceeded { .. } => "dose.intake.daily_max",
        }
    }
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            IntakeIssue::TooSoon {
                since_min,
                min_hours,
            } => vec![
                ("since".into(), duration_text(*since_min)),
                ("min".into(), fmt_num(*min_hours)),
            ],
            IntakeIssue::AboveSingleDose { amount, max } => {
                vec![
                    ("amount".into(), fmt_num(*amount)),
                    ("max".into(), fmt_num(*max)),
                ]
            }
            IntakeIssue::DailyMaxExceeded { mg, max_mg } => {
                vec![
                    ("mg".into(), fmt_num(*mg)),
                    ("max".into(), fmt_num(*max_mg)),
                ]
            }
        }
    }
}

fn fill(lang: Lang, key: &str, args: Vec<(String, String)>) -> String {
    let refs: Vec<(&str, &str)> = args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    tf(lang, key, &refs)
}

impl RegimenIssue {
    pub fn message(&self, lang: Lang) -> String {
        fill(lang, self.key(), self.args())
    }
}

impl IntakeIssue {
    pub fn message(&self, lang: Lang) -> String {
        fill(lang, self.key(), self.args())
    }
}

/// "2 h 05" / "35 min".
pub fn duration_text(minutes: i64) -> String {
    if minutes < 60 {
        format!("{minutes} min")
    } else {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    }
}

/// What to warn about before recording `amount` units of `item` for a person at `at`.
/// Empty when everything is fine **or** when no dose can be computed for this person.
pub fn intake_issues(
    v: &Vault,
    person_id: &str,
    item: &StockItem,
    amount: f64,
    at: NaiveDateTime,
    table: &DosingTable,
) -> Vec<IntakeIssue> {
    let Some(person) = v.person(person_id) else {
        return vec![];
    };
    let Ok(advice) = dose_for(person, item, at.date(), table) else {
        return vec![];
    };
    let mut out = vec![];
    if amount > advice.units_max + 1e-9 {
        out.push(IntakeIssue::AboveSingleDose {
            amount,
            max: advice.units_max,
        });
    }
    let prev = ingredient_intakes(
        v,
        person_id,
        &advice.ingredient,
        at - Duration::hours(24),
        at,
    );
    if let (Some(min_h), Some((last, _))) = (advice.interval_h_min, prev.last()) {
        let since = (at - *last).num_minutes();
        if (since as f64) < min_h * 60.0 {
            out.push(IntakeIssue::TooSoon {
                since_min: since,
                min_hours: min_h,
            });
        }
    }
    if let Some(max) = advice.max_mg_per_day {
        let total: f64 = prev.iter().filter_map(|(_, mg)| *mg).sum::<f64>()
            + amount * advice.strength_mg_per_unit;
        if total > max + 1e-9 {
            out.push(IntakeIssue::DailyMaxExceeded {
                mg: total,
                max_mg: max,
            });
        }
    }
    out
}

// ───────────────────────────── tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn today() -> NaiveDate {
        d(2026, 6, 10)
    }
    fn at(h: u32, m: u32) -> NaiveDateTime {
        today().and_hms_opt(h, m, 0).unwrap()
    }

    const TABLE: &str = r#"{
      "_source": "test",
      "ingredients": [
        {
          "id": "paracetamol",
          "route": "oral",
          "per_kg": {"dose_mg_per_kg": 15, "dose_mg_per_kg_min": 10, "interval_h_min": 6,
                     "max_doses_per_day": 4, "max_mg_per_kg_day": 60, "max_mg_day_cap": 3000,
                     "max_single_mg_cap": 1000},
          "applies": {"min_weight_kg": 6, "max_weight_kg": 200, "min_age_months": 3},
          "adult": {"from_weight_kg": 50, "dose_mg": 500, "dose_mg_max": 1000,
                    "interval_h_min": 6, "max_mg_day": 3000},
          "bands": [],
          "notes": ["liver_severe:contraindicated", "kidney_severe:caution", "hello"],
          "source_url": "https://example.org/p", "source": "test source"
        },
        {
          "id": "ibuprofen",
          "per_kg": {"dose_mg_per_kg": 10, "dose_mg_per_kg_min": 7.5, "interval_h_min": 6,
                     "max_doses_per_day": 3, "max_mg_per_kg_day": 30, "max_mg_day_cap": 1200,
                     "max_single_mg_cap": 400},
          "applies": {"min_weight_kg": 6, "min_age_months": 3},
          "adult": {"from_weight_kg": 50, "dose_mg": 200, "dose_mg_max": 400,
                    "interval_h_min": 6, "max_mg_day": 1200},
          "notes": ["pregnancy:avoid", "pregnancy_t3:contraindicated", "breastfeeding:caution",
                    {"when": "kidney_moderate", "effect": "avoid", "text_key": "dose.note.kidney"}]
        },
        {
          "id": "banded",
          "bands": [
            {"min_kg": 6, "max_kg": 10, "age_hint": "3-12 m", "dose_mg": 60, "interval_h_min": 6, "max_per_day": 4},
            {"min_kg": 10, "min_kg_exclusive": true, "max_kg": 20, "dose_mg": 120, "interval_h_min": 6, "max_per_day": 4},
            {"min_kg": 20, "min_kg_exclusive": true, "dose_mg": 250, "interval_h_min": 8, "max_per_day": 3}
          ],
          "applies": {"min_weight_kg": 6}
        },
        {
          "id": "nulls",
          "route": null, "notes": null, "bands": null, "source": null,
          "per_kg": {"dose_mg_per_kg": 5}
        }
      ]
    }"#;

    fn table() -> DosingTable {
        DosingTable::from_json(TABLE).unwrap()
    }

    fn child(weight: f64, weight_date: NaiveDate, age_years: i32, age_months_extra: u32) -> Person {
        let birth = today()
            .checked_sub_months(Months::new(age_years as u32 * 12 + age_months_extra))
            .unwrap();
        let mut p = Person {
            id: "c".into(),
            name: "Child".into(),
            birth_date: Some(birth),
            ..Default::default()
        };
        p.record_weight(weight_date, weight);
        p
    }

    fn item(name: &str, ing: &str, strength: &str, mg: Option<f64>, form: DosageForm) -> StockItem {
        let mut i = StockItem::new(name, at(8, 0));
        i.ingredients = vec![ing.into()];
        i.strength = strength.into();
        i.strength_mg = mg;
        i.form = form;
        i.quantity = 10.0;
        i
    }
    fn para_tab(mg: f64) -> StockItem {
        item(
            "Doliprane",
            "paracetamol",
            &format!("{mg} mg"),
            Some(mg),
            DosageForm::Tablet,
        )
    }
    fn para_syrup() -> StockItem {
        item(
            "Paracetamol sirop",
            "paracetamol",
            "120 mg/5 ml",
            None,
            DosageForm::Syrup,
        )
    }

    #[test]
    fn bundled_data_is_valid() {
        let t = super::table();
        assert!(!t.source_note.is_empty());
        for id in ["paracetamol", "ibuprofen", "loratadine", "dimenhydrinate"] {
            assert!(t.rule(id).is_some(), "{id}");
        }
        assert!(t.rule_for("paracetamol", "rectal").is_some());
        // every id is known to the knowledge base
        for r in &t.ingredients {
            assert!(kb().ingredient(&r.id).is_some(), "{}", r.id);
        }
    }

    #[test]
    fn null_and_missing_fields_are_tolerated() {
        let t = table();
        let r = t.rule("nulls").unwrap();
        assert!(r.notes.is_empty() && r.bands.is_empty() && r.route.is_empty());
        let p = child(20.0, today(), 6, 0);
        let l = limits_at(&p, r, today()).unwrap();
        assert_eq!(l.dose_mg_max, 100.0);
        assert_eq!(l.dose_mg_min, 100.0); // no min: same value
    }

    // ── strengths ──

    #[test]
    fn mg_per_ml_parsing() {
        assert_eq!(parse_mg_per_ml("120 mg/5 ml"), Some(24.0));
        assert_eq!(parse_mg_per_ml("120mg/5ml"), Some(24.0));
        assert_eq!(parse_mg_per_ml("250 mg / 5 mL"), Some(50.0));
        assert_eq!(parse_mg_per_ml("2,5 mg/ml"), Some(2.5));
        assert_eq!(parse_mg_per_ml("1 g/100 ml"), Some(10.0));
        assert_eq!(parse_mg_per_ml("100 mg/ml"), Some(100.0));
        assert_eq!(parse_mg_per_ml("500 mg"), None);
        assert_eq!(parse_mg_per_ml("2 %"), None);
        assert_eq!(parse_mg_per_ml("120 mg/5 tablets"), None);
        assert_eq!(parse_mg_per_ml("120 mg/0 ml"), None);
        assert_eq!(parse_mg_per_ml(""), None);
    }

    #[test]
    fn unit_strength_rules() {
        assert_eq!(
            unit_strength(&para_tab(500.0)),
            Ok((500.0, UnitKind::Tablet))
        );
        let mut c = para_tab(500.0);
        c.form = DosageForm::Capsule;
        assert_eq!(unit_strength(&c), Ok((500.0, UnitKind::Whole)));
        // from the text when "mg per unit" is empty
        let mut t = para_tab(500.0);
        t.strength_mg = None;
        t.strength = "1 g".into();
        assert_eq!(unit_strength(&t), Ok((1000.0, UnitKind::Tablet)));
        t.strength = "".into();
        assert_eq!(unit_strength(&t), Err(Refusal::UnitStrengthUnknown));
        t.strength_mg = Some(0.0);
        assert_eq!(unit_strength(&t), Err(Refusal::UnitStrengthUnknown));
        assert_eq!(
            unit_strength(&para_syrup()),
            Ok((24.0, UnitKind::Millilitre))
        );
        // syrup: "mg per unit" alone is ambiguous (per ml or per 5 ml)
        let mut s = para_syrup();
        s.strength = String::new();
        s.strength_mg = Some(120.0);
        assert_eq!(unit_strength(&s), Err(Refusal::UnitStrengthUnknown));
        // text and field disagree
        let mut s = para_syrup();
        s.strength_mg = Some(120.0);
        assert_eq!(unit_strength(&s), Err(Refusal::UnitStrengthAmbiguous));
        s.strength_mg = Some(24.0);
        assert!(unit_strength(&s).is_ok());
        let mut cream = para_tab(500.0);
        cream.form = DosageForm::Cream;
        assert_eq!(unit_strength(&cream), Err(Refusal::UnsupportedForm));
        let mut drops = para_tab(500.0);
        drops.form = DosageForm::Drops;
        assert_eq!(unit_strength(&drops), Err(Refusal::UnsupportedForm));
    }

    // ── ingredient resolution ──

    #[test]
    fn ingredient_resolution() {
        let t = table();
        assert_eq!(
            rule_for_item(&para_tab(500.0), &t).unwrap().id,
            "paracetamol"
        );
        // accented / alias
        let mut a = para_tab(500.0);
        a.ingredients = vec!["Paracétamol".into()];
        assert_eq!(rule_for_item(&a, &t).unwrap().id, "paracetamol");
        let mut brand = StockItem::new("Dafalgan 500", at(8, 0));
        brand.strength_mg = Some(500.0);
        assert_eq!(rule_for_item(&brand, &t).unwrap().id, "paracetamol");
        // combination
        let mut combo = para_tab(500.0);
        combo.ingredients = vec!["paracetamol".into(), "codeine".into()];
        assert_eq!(rule_for_item(&combo, &t), Err(Refusal::CombinationProduct));
        let mut combo2 = para_tab(500.0);
        combo2.ingredients = vec!["paracetamol".into(), "ibuprofen".into()];
        assert_eq!(rule_for_item(&combo2, &t), Err(Refusal::CombinationProduct));
        // unknown
        let u = item(
            "Vitamin",
            "vitamin c",
            "500 mg",
            Some(500.0),
            DosageForm::Tablet,
        );
        assert_eq!(rule_for_item(&u, &t), Err(Refusal::NoDosingData));
        let none = StockItem::new("Mystery", at(8, 0));
        assert_eq!(rule_for_item(&none, &t), Err(Refusal::NoDosingData));
        // an ingredient only known to the dosing table
        let b = item("X", "banded", "250 mg", Some(250.0), DosageForm::Tablet);
        assert_eq!(rule_for_item(&b, &t).unwrap().id, "banded");
    }

    // ── per-kg calculation ──

    #[test]
    fn per_kg_syrup_20kg() {
        let p = child(20.0, today(), 6, 0);
        let a = dose_for(&p, &para_syrup(), today(), &table()).unwrap();
        // 10..15 mg/kg of 20 kg = 200..300 mg; 24 mg/ml -> 8.33 ml..12.5 ml -> 8..12.5 ml
        assert_eq!(a.unit, UnitKind::Millilitre);
        assert_eq!(a.units_min, 8.0);
        assert_eq!(a.units_max, 12.5);
        assert_eq!(a.mg_min, 192.0);
        assert_eq!(a.mg_max, 300.0);
        assert_eq!(a.interval_h_min, Some(6.0));
        assert_eq!(a.max_doses_per_day, Some(4));
        // min(60*20 = 1200, cap 3000) = 1200 mg -> 50 ml
        assert_eq!(a.max_mg_per_day, Some(1200.0));
        assert_eq!(a.max_units_per_day, Some(50.0));
        assert_eq!(a.explanation.rule_kind, RuleKind::PerKg);
        assert_eq!(a.explanation.weight_kg, 20.0);
        assert_eq!(a.explanation.per_kg, Some((10.0, 15.0)));
        assert_eq!(a.explanation.source, "test source");
        assert_eq!(a.explanation.source_url, "https://example.org/p");
        assert_eq!(a.explanation.strength_mg_per_unit, Some(24.0));
        assert_eq!(a.explanation.notes, vec!["hello".to_string()]);
        // 4 doses of 300 mg are exactly the 60 mg/kg/day: no cap lowered anything
        assert!(a.explanation.caps_applied.is_empty());
    }

    #[test]
    fn never_rounds_up() {
        let p = child(7.0, today(), 1, 0);
        // 105 mg max / 24 per ml = 4.375 ml -> 4.0 ml (0.5 ml step, down)
        let a = dose_for(&p, &para_syrup(), today(), &table()).unwrap();
        assert_eq!(a.units_max, 4.0);
        assert!(a.mg_max <= 105.0);
        assert!(a.mg_min <= 70.0 + 1e-9);
        // tablets of 500 mg for 20 kg: 300 mg max -> 0.6 tablet -> half tablet
        let p = child(20.0, today(), 6, 0);
        let a = dose_for(&p, &para_tab(500.0), today(), &table()).unwrap();
        assert_eq!((a.units_min, a.units_max), (0.5, 0.5));
        assert_eq!(a.mg_max, 250.0);
        // 1000 mg tablets for 20 kg: 300 mg < half tablet -> refused
        assert_eq!(
            dose_for(&p, &para_tab(1000.0), today(), &table()).unwrap_err(),
            Refusal::DoseBelowPracticalUnit
        );
        // capsules cannot be halved
        let mut cap = para_tab(250.0);
        cap.form = DosageForm::Capsule;
        let a = dose_for(&p, &cap, today(), &table()).unwrap();
        assert_eq!((a.units_min, a.units_max), (1.0, 1.0)); // 200..300 -> 0.8..1.2 -> floor 1
        let mut cap = para_tab(500.0);
        cap.form = DosageForm::Capsule;
        assert_eq!(
            dose_for(&p, &cap, today(), &table()).unwrap_err(),
            Refusal::DoseBelowPracticalUnit
        );
    }

    #[test]
    fn floating_point_error_does_not_lose_a_unit() {
        // 3 * 0.1 style error: 30 mg/kg * 10 kg = 300 mg exactly 2 tablets of 150
        let p = child(10.0, today(), 2, 0);
        let mut it = para_tab(150.0);
        it.strength_mg = Some(150.0);
        let a = dose_for(&p, &it, today(), &table()).unwrap();
        assert_eq!(a.units_max, 1.0); // 150 mg exactly = 1 tablet
    }

    #[test]
    fn caps_apply() {
        // 70 kg child-weight (age 11) would give 1050 mg: capped to 1000 single; but the
        // person is >= 50 kg so the adult rule is used instead.
        let p = child(70.0, today(), 11, 0);
        let a = dose_for(&p, &para_tab(500.0), today(), &table()).unwrap();
        assert_eq!(a.explanation.rule_kind, RuleKind::Adult);
        // per-kg only table: caps
        let t = DosingTable::from_json(
            r#"{"ingredients":[{"id":"paracetamol","per_kg":{"dose_mg_per_kg":15,
            "max_single_mg_cap":600,"max_mg_per_kg_day":60,"max_mg_day_cap":1500,"max_doses_per_day":4}}]}"#,
        )
        .unwrap();
        let p = child(49.0, today(), 11, 0);
        let l = limits_at(&p, t.rule("paracetamol").unwrap(), today()).unwrap();
        assert_eq!(l.dose_mg_max, 600.0); // 735 -> capped
        assert!(l.explanation.caps_applied.contains(&"max_single_mg_cap"));
        assert!(l.explanation.caps_applied.contains(&"max_mg_day_cap"));
        // the daily cap is 1500 mg, but whole doses of 600 mg: 2 doses (1200 mg)
        assert_eq!(l.max_doses_per_day, Some(2));
        assert_eq!(l.max_mg_per_day, Some(1200.0));
    }

    #[test]
    fn daily_max_falls_back_to_doses_times_dose() {
        let t = DosingTable::from_json(
            r#"{"ingredients":[{"id":"paracetamol","per_kg":{"dose_mg_per_kg":10,"max_doses_per_day":3}}]}"#,
        )
        .unwrap();
        let p = child(20.0, today(), 6, 0);
        let l = limits_at(&p, t.rule("paracetamol").unwrap(), today()).unwrap();
        assert_eq!(l.max_mg_per_day, Some(600.0));
        assert_eq!(l.max_doses_per_day, Some(3));
        assert_eq!(l.interval_h_min, None);
    }

    // ── edges: adult switch, bands ──

    #[test]
    fn adult_switch_at_exactly_50_kg() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        let p49 = child(49.9, today(), 11, 0);
        let l = limits_at(&p49, rule, today()).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::PerKg);
        assert!((l.dose_mg_max - 748.5).abs() < 1e-9);
        let p50 = child(50.0, today(), 11, 0);
        let l = limits_at(&p50, rule, today()).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::Adult);
        assert_eq!((l.dose_mg_min, l.dose_mg_max), (500.0, 1000.0));
        assert_eq!(l.max_mg_per_day, Some(3000.0));
        assert_eq!(l.max_doses_per_day, Some(4)); // 24 / 6
                                                  // an adult
        let mut a = Person {
            birth_date: Some(d(1980, 1, 1)),
            ..Default::default()
        };
        a.record_weight(today(), 80.0);
        let l = limits_at(&a, rule, today()).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::Adult);
    }

    #[test]
    fn band_edges_are_inclusive_unless_exclusive() {
        let t = table();
        let rule = t.rule("banded").unwrap();
        let at_kg = |kg: f64| {
            let p = child(kg, today(), 5, 0);
            limits_at(&p, rule, today())
        };
        assert_eq!(at_kg(6.0).unwrap().dose_mg_max, 60.0); // min inclusive
        assert_eq!(at_kg(9.99).unwrap().dose_mg_max, 60.0);
        assert_eq!(at_kg(10.0).unwrap().dose_mg_max, 60.0); // max inclusive...
        assert_eq!(at_kg(10.01).unwrap().dose_mg_max, 120.0); // ...next min exclusive
        assert_eq!(at_kg(19.9).unwrap().dose_mg_max, 120.0);
        assert_eq!(at_kg(20.0).unwrap().dose_mg_max, 120.0);
        assert_eq!(at_kg(20.01).unwrap().dose_mg_max, 250.0);
        assert_eq!(at_kg(80.0).unwrap().dose_mg_max, 250.0); // open ended band
        assert_eq!(
            at_kg(5.9).unwrap_err(),
            Refusal::BelowMinWeight {
                kg: 5.9,
                min_kg: 6.0
            }
        );
        let l = at_kg(12.0).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::Band);
        assert_eq!(l.max_doses_per_day, Some(4));
        assert_eq!(l.max_mg_per_day, Some(480.0));
        assert_eq!(l.max_doses_per_day, Some(4));
        assert_eq!(l.interval_h_min, Some(6.0));
        assert_eq!(at_kg(25.0).unwrap().interval_h_min, Some(8.0));
        assert_eq!(at_kg(25.0).unwrap().max_mg_per_day, Some(750.0));
    }

    #[test]
    fn no_rule_for_weight() {
        let t = DosingTable::from_json(
            r#"{"ingredients":[{"id":"x","bands":[{"min_kg":10,"max_kg":20,"dose_mg":100}]}]}"#,
        )
        .unwrap();
        let p = child(25.0, today(), 6, 0);
        assert_eq!(
            limits_at(&p, t.rule("x").unwrap(), today()).unwrap_err(),
            Refusal::NoRuleForWeight
        );
    }

    // ── applies range ──

    #[test]
    fn applies_weight_range_edges() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        assert!(limits_at(&child(6.0, today(), 1, 0), rule, today()).is_ok());
        assert_eq!(
            limits_at(&child(5.9, today(), 1, 0), rule, today()).unwrap_err(),
            Refusal::BelowMinWeight {
                kg: 5.9,
                min_kg: 6.0
            }
        );
        // The upper limit belongs to the child rules: without an adult block it applies.
        let t2 = DosingTable::from_json(
            r#"{"ingredients":[{"id":"x","per_kg":{"dose_mg_per_kg":10},"applies":{"max_weight_kg":200}}]}"#,
        )
        .unwrap();
        let x = t2.rule("x").unwrap();
        let mut heavy = Person {
            birth_date: Some(d(1980, 1, 1)),
            ..Default::default()
        };
        heavy.record_weight(today(), 200.0);
        assert!(limits_at(&heavy, x, today()).is_ok());
        heavy.record_weight(today(), 200.1);
        assert_eq!(
            limits_at(&heavy, x, today()).unwrap_err(),
            Refusal::AboveMaxWeight {
                kg: 200.1,
                max_kg: 200.0
            }
        );
        // with an adult block, a heavy adult is simply an adult
        assert!(limits_at(&heavy, rule, today()).is_ok());
    }

    #[test]
    fn minimum_age_edges() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        // 3 months exactly: allowed; 2 months 30 days: refused
        let p = child(6.0, today(), 0, 3);
        assert_eq!(p.age_months(today()), Some(3));
        assert!(limits_at(&p, rule, today()).is_ok());
        let mut young = child(6.0, today(), 0, 3);
        young.birth_date = Some(today() - Duration::days(89)); // 2 months and ~30 days
        assert_eq!(young.age_months(today()), Some(2));
        assert_eq!(
            limits_at(&young, rule, today()).unwrap_err(),
            Refusal::BelowMinAge {
                age_months: 2,
                min_months: 3
            }
        );
        // no birth date but a minimum age: refused
        let mut nobirth = child(20.0, today(), 6, 0);
        nobirth.birth_date = None;
        assert_eq!(
            limits_at(&nobirth, rule, today()).unwrap_err(),
            Refusal::AgeUnknown
        );
        // a rule without a minimum age works without a birth date
        let t2 = DosingTable::from_json(
            r#"{"ingredients":[{"id":"x","per_kg":{"dose_mg_per_kg":10}}]}"#,
        )
        .unwrap();
        assert!(limits_at(&nobirth, t2.rule("x").unwrap(), today()).is_ok());
    }

    // ── weight freshness ──

    #[test]
    fn weight_missing_undated_and_invalid() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        let mut p = Person {
            birth_date: Some(d(2020, 1, 1)),
            ..Default::default()
        };
        assert_eq!(
            limits_at(&p, rule, today()).unwrap_err(),
            Refusal::WeightMissing
        );
        p.weight_kg = Some(20.0); // legacy, no history
        assert_eq!(
            limits_at(&p, rule, today()).unwrap_err(),
            Refusal::WeightUndated
        );
        p.weights = vec![Measurement {
            date: today(),
            value: 0.0,
        }];
        assert_eq!(
            limits_at(&p, rule, today()).unwrap_err(),
            Refusal::WeightMissing
        );
        // a weight dated after the reference day is ignored
        let mut f = child(20.0, today() + Duration::days(1), 6, 0);
        assert_eq!(
            limits_at(&f, rule, today()).unwrap_err(),
            Refusal::WeightMissing
        );
        f.record_weight(today(), 21.0);
        assert!(limits_at(&f, rule, today()).is_ok());
    }

    #[test]
    fn child_weight_must_be_at_most_three_months_old() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        // measured 2026-03-10: exactly 3 months before 2026-06-10 -> still fine
        assert!(limits_at(&child(20.0, d(2026, 3, 10), 6, 0), rule, today()).is_ok());
        // one day older -> refused
        let e = limits_at(&child(20.0, d(2026, 3, 9), 6, 0), rule, today()).unwrap_err();
        assert_eq!(
            e,
            Refusal::WeightOutdated {
                date: d(2026, 3, 9),
                days: 93,
                max_months: 3
            }
        );
        // the latest weight counts, not the oldest
        let mut p = child(20.0, d(2025, 1, 1), 6, 0);
        p.record_weight(d(2026, 5, 1), 21.0);
        assert!(limits_at(&p, rule, today()).is_ok());
    }

    #[test]
    fn adult_weight_may_be_up_to_twelve_months_old() {
        let t = table();
        let rule = t.rule("paracetamol").unwrap();
        let mut a = Person {
            birth_date: Some(d(1980, 1, 1)),
            ..Default::default()
        };
        a.record_weight(d(2025, 6, 10), 80.0);
        assert!(limits_at(&a, rule, today()).is_ok());
        a.record_weight(d(2025, 6, 9), 80.0);
        a.remove_weight(d(2025, 6, 10));
        let e = limits_at(&a, rule, today()).unwrap_err();
        assert!(matches!(e, Refusal::WeightOutdated { max_months: 12, .. }));
    }

    #[test]
    fn unknown_age_is_treated_strictly_when_light() {
        let t = table();
        let rule = t.rule("nulls").unwrap();
        let mut p = Person::default();
        p.record_weight(d(2026, 1, 1), 30.0); // 5 months old, light, unknown age
        assert!(matches!(
            limits_at(&p, rule, today()).unwrap_err(),
            Refusal::WeightOutdated { max_months: 3, .. }
        ));
        let mut q = Person::default();
        q.record_weight(d(2026, 1, 1), 80.0); // heavy, unknown age: adult rule (12 months)
        assert!(limits_at(&q, rule, today()).is_ok());
    }

    #[test]
    fn leap_day_weight_date() {
        let t = table();
        let rule = t.rule("nulls").unwrap();
        let mut p = child(20.0, d(2024, 2, 29), 6, 0);
        p.birth_date = Some(d(2020, 1, 1));
        // 3 months after 29 Feb is 29 May; valid on 29 May, outdated on 30 May
        assert!(limits_at(&p, rule, d(2024, 5, 29)).is_ok());
        assert!(limits_at(&p, rule, d(2024, 5, 30)).is_err());
    }

    // ── conditions ──

    #[test]
    fn pregnancy_rules() {
        let t = table();
        let rule = t.rule("ibuprofen").unwrap();
        let mut p = Person {
            birth_date: Some(d(1990, 1, 1)),
            sex: Sex::Female,
            pregnant: true,
            ..Default::default()
        };
        p.record_weight(today(), 65.0);
        // unknown trimester: strictest reading -> contraindicated
        let e = limits_at(&p, rule, today()).unwrap_err();
        assert!(e.is_contraindication());
        assert!(matches!(
            e,
            Refusal::Condition { ref when, effect: Effect::Contraindicated, .. } if when == "pregnancy_t3"
        ));
        // due in 30 weeks -> ~10 weeks pregnant: "avoid" (pregnancy:avoid)
        p.pregnancy_due = Some(today() + Duration::weeks(30));
        assert_eq!(p.pregnancy_weeks(today()), Some(10));
        let e = limits_at(&p, rule, today()).unwrap_err();
        assert!(matches!(
            e,
            Refusal::Condition {
                effect: Effect::Avoid,
                ..
            }
        ));
        assert!(!e.is_contraindication());
        // third trimester: weeks >= 28 -> due in 12 weeks
        p.pregnancy_due = Some(today() + Duration::weeks(12));
        assert_eq!(p.pregnancy_weeks(today()), Some(28));
        assert!(limits_at(&p, rule, today())
            .unwrap_err()
            .is_contraindication());
        // due in 13 weeks: 27 weeks -> not 3rd trimester
        p.pregnancy_due = Some(today() + Duration::weeks(13));
        assert!(!condition_matches(&p, "pregnancy_t3", today()));
        assert!(condition_matches(&p, "pregnancy_t2", today()));
        // paracetamol has no pregnancy rule
        assert!(limits_at(&p, t.rule("paracetamol").unwrap(), today()).is_ok());
        // not pregnant: fine
        p.pregnant = false;
        assert!(limits_at(&p, rule, today()).is_ok());
    }

    #[test]
    fn breastfeeding_warns_but_still_computes() {
        let t = table();
        let rule = t.rule("ibuprofen").unwrap();
        let mut p = child(70.0, today(), 30, 0);
        p.breastfeeding = true;
        let l = limits_at(&p, rule, today()).unwrap();
        assert_eq!(l.cautions.len(), 1);
        assert_eq!(l.cautions[0].effect, Effect::Caution);
        assert_eq!(l.cautions[0].label_key(), "dose.when.breastfeeding");
        let a = dose_for(
            &p,
            &item(
                "Nurofen",
                "ibuprofen",
                "200 mg",
                Some(200.0),
                DosageForm::Tablet,
            ),
            today(),
            &t,
        )
        .unwrap();
        assert_eq!(a.cautions.len(), 1);
    }

    #[test]
    fn kidney_and_liver_levels_are_or_worse() {
        let t = table();
        let ibu = t.rule("ibuprofen").unwrap();
        let mut p = child(70.0, today(), 30, 0);
        p.kidney = Impairment::Mild;
        assert!(limits_at(&p, ibu, today()).is_ok());
        p.kidney = Impairment::Moderate;
        let e = limits_at(&p, ibu, today()).unwrap_err();
        // object form carries its own text key
        assert!(
            matches!(e, Refusal::Condition { ref text_key, effect: Effect::Avoid, .. } if text_key.as_deref() == Some("dose.note.kidney"))
        );
        p.kidney = Impairment::Severe;
        assert!(matches!(
            limits_at(&p, ibu, today()).unwrap_err(),
            Refusal::Condition {
                effect: Effect::Avoid,
                ..
            }
        ));
        // unknown / none: no rule
        p.kidney = Impairment::Unknown;
        assert!(limits_at(&p, ibu, today()).is_ok());
        p.kidney = Impairment::None;
        assert!(limits_at(&p, ibu, today()).is_ok());
        // liver
        let para = t.rule("paracetamol").unwrap();
        p.liver = Impairment::Severe;
        assert!(limits_at(&p, para, today())
            .unwrap_err()
            .is_contraindication());
        // the knowledge base asks for advice in liver disease: avoid from moderate, caution before
        p.liver = Impairment::Moderate;
        assert!(matches!(
            limits_at(&p, para, today()).unwrap_err(),
            Refusal::Condition {
                effect: Effect::Avoid,
                ..
            }
        ));
        p.liver = Impairment::Mild;
        assert_eq!(limits_at(&p, para, today()).unwrap().cautions.len(), 1);
    }

    #[test]
    fn most_severe_condition_wins() {
        let t = table();
        let rule = t.rule("ibuprofen").unwrap();
        let mut p = child(70.0, today(), 30, 0);
        p.pregnant = true;
        p.pregnancy_due = Some(today() + Duration::weeks(4));
        p.kidney = Impairment::Moderate;
        let hits = condition_hits(&p, rule, today());
        assert_eq!(hits[0].effect, Effect::Contraindicated);
        assert!(hits.len() >= 3);
    }

    // ── item level and refusal order ──

    #[test]
    fn refusals_of_dose_for() {
        let t = table();
        let p = child(20.0, today(), 6, 0);
        let mut cream = para_tab(500.0);
        cream.form = DosageForm::Cream;
        assert_eq!(
            dose_for(&p, &cream, today(), &t).unwrap_err(),
            Refusal::UnsupportedForm
        );
        let mut nostrength = para_tab(500.0);
        nostrength.strength_mg = None;
        nostrength.strength = String::new();
        assert_eq!(
            dose_for(&p, &nostrength, today(), &t).unwrap_err(),
            Refusal::UnitStrengthUnknown
        );
        let noweight = Person {
            birth_date: p.birth_date,
            ..Default::default()
        };
        assert_eq!(
            dose_for(&noweight, &para_tab(500.0), today(), &t).unwrap_err(),
            Refusal::WeightMissing
        );
        // Refusal keys exist in every locale
        for r in [
            Refusal::NoDosingData,
            Refusal::CombinationProduct,
            Refusal::UnsupportedForm,
            Refusal::UnitStrengthUnknown,
            Refusal::UnitStrengthAmbiguous,
            Refusal::WeightMissing,
            Refusal::WeightUndated,
            Refusal::WeightOutdated {
                date: today(),
                days: 1,
                max_months: 3,
            },
            Refusal::AgeUnknown,
            Refusal::BelowMinAge {
                age_months: 1,
                min_months: 3,
            },
            Refusal::BelowMinWeight {
                kg: 1.0,
                min_kg: 2.0,
            },
            Refusal::AboveMaxWeight {
                kg: 3.0,
                max_kg: 2.0,
            },
            Refusal::NoRuleForWeight,
            Refusal::DoseBelowPracticalUnit,
            Refusal::Condition {
                when: "pregnancy".into(),
                effect: Effect::Avoid,
                text_key: None,
            },
        ] {
            for l in Lang::ALL {
                assert_ne!(crate::t(l, r.key()), r.key(), "{} {}", l.code(), r.key());
            }
        }
    }

    // ── regimen check ──

    #[test]
    fn frequency_profiles() {
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        assert_eq!(
            frequency_profile(&Frequency::Daily {
                times: vec![t(8, 0)]
            }),
            (1, None)
        );
        assert_eq!(
            frequency_profile(&Frequency::Daily {
                times: vec![t(8, 0), t(20, 0)]
            }),
            (2, Some(12.0))
        );
        assert_eq!(
            frequency_profile(&Frequency::Daily {
                times: vec![t(8, 0), t(10, 0), t(20, 0)]
            }),
            (3, Some(2.0))
        );
        // wrap-around gap: 22:00 -> 06:00 = 8 h
        assert_eq!(
            frequency_profile(&Frequency::Daily {
                times: vec![t(6, 0), t(14, 0), t(22, 0)]
            }),
            (3, Some(8.0))
        );
        assert_eq!(
            frequency_profile(&Frequency::Daily {
                times: vec![t(23, 0), t(1, 0)]
            }),
            (2, Some(2.0))
        );
        // the schedule restarts at the start time every day: 06:00, 12:00, 18:00
        assert_eq!(
            frequency_profile(&Frequency::EveryHours {
                hours: 6,
                start_time: t(6, 0)
            }),
            (3, Some(6.0))
        );
        assert_eq!(
            frequency_profile(&Frequency::EveryHours {
                hours: 6,
                start_time: t(0, 0)
            }),
            (4, Some(6.0))
        );
        // 8 h from 08:00: 08:00, 16:00 then next day 08:00 -> gap 8 h inside, 16 wrap
        assert_eq!(
            frequency_profile(&Frequency::EveryHours {
                hours: 8,
                start_time: t(8, 0)
            }),
            (2, Some(8.0))
        );
        assert_eq!(
            frequency_profile(&Frequency::AsNeeded {
                min_interval_hours: 4,
                max_per_day: 5
            }),
            (5, Some(4.0))
        );
    }

    #[test]
    fn regimen_check_flags_excess() {
        let tb = table();
        let p = child(20.0, today(), 6, 0);
        let syrup = para_syrup();
        let t = |h| NaiveTime::from_hms_opt(h, 0, 0).unwrap();
        // 10 ml 4x/day = 960 mg: within 1200 and 4 doses
        let ok = check_regimen(
            &p,
            &syrup,
            10.0,
            &Frequency::EveryHours {
                hours: 6,
                start_time: t(6),
            },
            today(),
            &tb,
        )
        .unwrap();
        assert!(ok.is_empty(), "{ok:?}");
        // 15 ml (360 mg) is above the 12.5 ml maximum
        let issues = check_regimen(
            &p,
            &syrup,
            15.0,
            &Frequency::EveryHours {
                hours: 6,
                start_time: t(6),
            },
            today(),
            &tb,
        )
        .unwrap();
        assert!(issues.contains(&RegimenIssue::DoseAboveMax {
            dose: 15.0,
            max: 12.5
        }));
        // exactly at the maximum: fine
        let at_max = check_regimen(
            &p,
            &syrup,
            12.5,
            &Frequency::Daily {
                times: vec![t(8), t(14), t(20)],
            },
            today(),
            &tb,
        )
        .unwrap();
        assert!(at_max.is_empty(), "{at_max:?}");
        // 6 doses a day: too many, daily over, interval too short
        let issues = check_regimen(
            &p,
            &syrup,
            10.0,
            &Frequency::Daily {
                times: (6..=11).map(t).collect(),
            },
            today(),
            &tb,
        )
        .unwrap();
        assert!(issues
            .iter()
            .any(|i| matches!(i, RegimenIssue::TooManyPerDay { per_day: 6, max: 4 })));
        assert!(issues
            .iter()
            .any(|i| matches!(i, RegimenIssue::DailyMgOver { .. })));
        assert!(issues
            .iter()
            .any(|i| matches!(i, RegimenIssue::IntervalTooShort { .. })));
        // as needed with min interval 4 h < 6 h
        let issues = check_regimen(
            &p,
            &syrup,
            10.0,
            &Frequency::AsNeeded {
                min_interval_hours: 4,
                max_per_day: 3,
            },
            today(),
            &tb,
        )
        .unwrap();
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].key(), "dose.issue.interval");
        // refused dose -> reason, not an empty list
        let noweight = Person::default();
        assert_eq!(
            check_regimen(
                &noweight,
                &syrup,
                5.0,
                &Frequency::Daily { times: vec![t(8)] },
                today(),
                &tb
            )
            .unwrap_err(),
            Refusal::WeightMissing
        );
    }

    // ── intakes ──

    fn vault_with(child: Person, item: StockItem) -> (Vault, String, String) {
        let mut v = Vault::new(ProfileKind::Personal, "Parent", Lang::En, at(0, 0));
        let (pid, iid) = (child.id.clone(), item.id.clone());
        v.people.push(child);
        v.pharmacy.items.push(item);
        (v, pid, iid)
    }
    fn take(v: &mut Vault, pid: &str, iid: &str, when: NaiveDateTime, amount: f64) {
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: None,
            person_id: pid.into(),
            item_id: Some(iid.into()),
            scheduled: None,
            at: when,
            amount,
            status: IntakeStatus::Taken,
        });
    }

    #[test]
    fn intake_issues_too_soon_and_daily() {
        let tb = table();
        let (mut v, pid, iid) = vault_with(child(20.0, today(), 6, 0), para_syrup());
        let it = v.pharmacy.items[0].clone();
        assert!(intake_issues(&v, &pid, &it, 10.0, at(8, 0), &tb).is_empty());
        take(&mut v, &pid, &iid, at(8, 0), 10.0);
        // 5 h 59 later: too soon
        let issues = intake_issues(&v, &pid, &it, 10.0, at(13, 59), &tb);
        assert_eq!(
            issues,
            vec![IntakeIssue::TooSoon {
                since_min: 359,
                min_hours: 6.0
            }]
        );
        // exactly 6 h: fine
        assert!(intake_issues(&v, &pid, &it, 10.0, at(14, 0), &tb).is_empty());
        // above single dose
        let issues = intake_issues(&v, &pid, &it, 13.0, at(14, 0), &tb);
        assert!(issues
            .iter()
            .any(|i| matches!(i, IntakeIssue::AboveSingleDose { .. })));
        // daily maximum: 1200 mg = 50 ml; already 10 ml + 12.5 * 3 + 12.5 > 50 ml
        take(&mut v, &pid, &iid, at(14, 0), 12.5);
        take(&mut v, &pid, &iid, at(20, 0), 12.5);
        take(
            &mut v,
            &pid,
            &iid,
            today().succ_opt().unwrap().and_hms_opt(2, 0, 0).unwrap(),
            12.5,
        );
        let next = today().succ_opt().unwrap().and_hms_opt(7, 0, 0).unwrap();
        // within 24 h of 08:00? 07:00 next day: 23 h after the first dose -> 47.5 ml + 10 = 57.5 > 50
        let issues = intake_issues(&v, &pid, &it, 10.0, next, &tb);
        assert!(
            issues
                .iter()
                .any(|i| matches!(i, IntakeIssue::DailyMaxExceeded { .. })),
            "{issues:?}"
        );
        // no weight -> no judgement
        let (v2, p2, _) = vault_with(
            Person {
                id: "z".into(),
                ..Default::default()
            },
            para_syrup(),
        );
        assert!(intake_issues(&v2, &p2, &it, 100.0, at(8, 0), &tb).is_empty());
        // unknown person
        assert!(intake_issues(&v, "nobody", &it, 100.0, at(8, 0), &tb).is_empty());
    }

    #[test]
    fn ingredient_intakes_ignore_other_ingredients_and_skipped() {
        let (mut v, pid, iid) = vault_with(child(20.0, today(), 6, 0), para_syrup());
        let ibu = item(
            "Ibu",
            "ibuprofen",
            "400 mg",
            Some(400.0),
            DosageForm::Tablet,
        );
        let ibu_id = ibu.id.clone();
        v.pharmacy.items.push(ibu);
        take(&mut v, &pid, &iid, at(8, 0), 5.0);
        take(&mut v, &pid, &ibu_id, at(9, 0), 1.0);
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: None,
            person_id: pid.clone(),
            item_id: Some(iid.clone()),
            scheduled: None,
            at: at(10, 0),
            amount: 5.0,
            status: IntakeStatus::Skipped,
        });
        let x = ingredient_intakes(&v, &pid, "paracetamol", at(0, 0), at(23, 0));
        assert_eq!(x, vec![(at(8, 0), Some(120.0))]);
        let y = ingredient_intakes(&v, &pid, "ibuprofen", at(0, 0), at(23, 0));
        assert_eq!(y, vec![(at(9, 0), Some(400.0))]);
        // window is (since, until]
        assert!(ingredient_intakes(&v, &pid, "paracetamol", at(8, 0), at(23, 0)).is_empty());
        assert_eq!(
            ingredient_intakes(&v, &pid, "paracetamol", at(7, 0), at(8, 0)).len(),
            1
        );
    }

    #[test]
    fn duration_text_format() {
        assert_eq!(duration_text(35), "35 min");
        assert_eq!(duration_text(60), "1 h 00");
        assert_eq!(duration_text(125), "2 h 05");
    }

    // ── the real data files ──

    fn person_kg(kg: f64, years: i32) -> Person {
        child(kg, today(), years, 0)
    }
    fn by_age(kg: f64) -> i32 {
        if kg >= 50.0 {
            30
        } else {
            ((kg / 3.0) as i32).max(1)
        }
    }

    #[test]
    fn real_data_every_entry_computes_for_a_typical_weight() {
        for r in &super::table().ingredients {
            let candidates = [
                4.0, 5.0, 6.0, 7.0, 10.0, 14.0, 20.0, 25.0, 32.0, 40.0, 50.0, 60.0, 80.0,
            ];
            let ok: Vec<Limits> = candidates
                .iter()
                .filter_map(|kg| limits_at(&person_kg(*kg, by_age(*kg)), r, today()).ok())
                .collect();
            assert!(!ok.is_empty(), "{} ({}) never computes", r.id, r.route);
            for l in &ok {
                assert!(
                    l.dose_mg_max > 0.0 && l.dose_mg_min > 0.0 && l.dose_mg_min <= l.dose_mg_max
                );
                if let Some(day) = l.max_mg_per_day {
                    assert!(day >= l.dose_mg_min, "{}: day {day} < dose", r.id);
                }
                assert!(l.interval_h_min.is_some(), "{}", r.id);
                assert!(l.max_doses_per_day.is_some_and(|n| n >= 1), "{}", r.id);
            }
            if r.adult.is_some() {
                let l = limits_at(&person_kg(80.0, 30), r, today()).unwrap();
                assert_eq!(l.explanation.rule_kind, RuleKind::Adult, "{}", r.id);
            }
        }
    }

    #[test]
    fn real_data_notes_and_texts_exist_in_every_language() {
        for r in &super::table().ingredients {
            for n in r.info_notes() {
                assert!(n.starts_with("dose."), "{}: {n}", r.id);
                for l in Lang::ALL {
                    assert_ne!(crate::t(l, &n), n.as_str(), "{} {}", l.code(), n);
                }
            }
            assert!(
                !r.source.is_empty() && r.source_url.starts_with("https://"),
                "{}",
                r.id
            );
        }
        assert!(
            super::table()
                .rule("paracetamol")
                .unwrap()
                .cross_checks
                .len()
                >= 3
        );
    }

    fn real_item(
        name: &str,
        ing: &str,
        strength: &str,
        mg: Option<f64>,
        form: DosageForm,
    ) -> StockItem {
        item(name, ing, strength, mg, form)
    }

    #[test]
    fn real_paracetamol_oral_and_adult_switch() {
        let t = super::table();
        let rule = t.rule_for("paracetamol", "oral").unwrap();
        let l = limits_at(&person_kg(20.0, 6), rule, today()).unwrap();
        assert_eq!((l.dose_mg_min, l.dose_mg_max), (300.0, 300.0));
        assert_eq!(l.max_mg_per_day, Some(1200.0));
        assert_eq!(
            (l.max_doses_per_day, l.interval_h_min),
            (Some(4), Some(6.0))
        );
        // 49.9 kg: still the child rule, the 2 g/day cap lowers the number of doses
        let l = limits_at(&person_kg(49.9, 11), rule, today()).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::PerKg);
        assert_eq!(l.dose_mg_max, 748.5);
        assert_eq!(l.max_doses_per_day, Some(2));
        assert!(l.max_mg_per_day.unwrap() <= 2000.0);
        // 50 kg exactly: adult rule
        let l = limits_at(&person_kg(50.0, 11), rule, today()).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::Adult);
        assert_eq!((l.dose_mg_min, l.dose_mg_max), (500.0, 1000.0));
        assert_eq!(l.max_mg_per_day, Some(3000.0));
        assert_eq!(l.interval_h_min, Some(4.0));
        assert_eq!(l.max_doses_at_dose_max, Some(3));
        assert_eq!(l.max_doses_per_day, Some(6));
        // below 4 kg and under 3 months
        assert!(matches!(
            limits_at(&person_kg(3.9, 1), rule, today()).unwrap_err(),
            Refusal::BelowMinWeight { .. }
        ));
        let mut baby = person_kg(5.0, 0);
        baby.birth_date = Some(today() - Duration::days(60));
        assert!(matches!(
            limits_at(&baby, rule, today()).unwrap_err(),
            Refusal::BelowMinAge { .. }
        ));
    }

    #[test]
    fn real_rectal_paracetamol_picks_the_suppository_entry() {
        let t = super::table();
        let mut supp = real_item(
            "Doliprane 100",
            "paracetamol",
            "100 mg",
            Some(100.0),
            DosageForm::Suppository,
        );
        assert_eq!(rule_for_item(&supp, t).unwrap().route, "rectal");
        let syrup = real_item(
            "Sirop",
            "paracetamol",
            "120 mg/5 ml",
            None,
            DosageForm::Syrup,
        );
        assert_eq!(rule_for_item(&syrup, t).unwrap().route, "oral");
        let at_kg = |kg: f64| dose_for(&person_kg(kg, 1), &supp, today(), t);
        // 6 kg: one suppository, 3 a day (6 kg x 60 = 360 mg -> 3 x 100)
        let a = at_kg(6.0).unwrap();
        assert_eq!((a.units_max, a.mg_max), (1.0, 100.0));
        assert_eq!(a.max_doses_per_day, Some(3));
        assert_eq!(a.max_mg_per_day, Some(300.0));
        // 5 kg: 300 mg a day = 3 suppositories ("do not show 4 doses")
        assert_eq!(at_kg(5.0).unwrap().max_doses_per_day, Some(3));
        // 8 kg: the 400 mg cap = 4 doses
        let a = at_kg(8.0).unwrap();
        assert_eq!(
            (a.max_doses_per_day, a.max_mg_per_day),
            (Some(4), Some(400.0))
        );
        // gap between the bands, above 8 kg, below 4 kg
        assert_eq!(at_kg(4.5).unwrap_err(), Refusal::NoRuleForWeight);
        assert!(matches!(
            at_kg(8.1).unwrap_err(),
            Refusal::AboveMaxWeight { .. }
        ));
        assert!(matches!(
            at_kg(3.9).unwrap_err(),
            Refusal::BelowMinWeight { .. }
        ));
        // 4.0 kg is in the 3-4 kg band (50 mg): half a suppository is not offered
        let l = limits_at(
            &person_kg(4.0, 1),
            t.rule_for("paracetamol", "rectal").unwrap(),
            today(),
        )
        .unwrap();
        assert_eq!(l.dose_mg_max, 50.0);
        assert_eq!(at_kg(4.0).unwrap_err(), Refusal::DoseBelowPracticalUnit);
        // no rectal entry for other ingredients
        supp.ingredients = vec!["loratadine".into()];
        supp.name = "Lora".into();
        assert_eq!(rule_for_item(&supp, t), Err(Refusal::NoDosingData));
    }

    #[test]
    fn real_ibuprofen_bands_gaps_and_stricter_daily_limit() {
        let t = super::table();
        let rule = t.rule_for("ibuprofen", "oral").unwrap();
        let at = |kg: f64, years: i32| limits_at(&person_kg(kg, years), rule, today());
        // below the first band: per-kg calculation
        let l = at(10.0, 2).unwrap();
        assert_eq!(l.explanation.rule_kind, RuleKind::PerKg);
        assert_eq!(l.dose_mg_max, 100.0);
        // inside bands (both ends inclusive)
        assert_eq!(at(14.0, 3).unwrap().dose_mg_max, 100.0);
        assert_eq!(at(15.0, 3).unwrap().dose_mg_max, 100.0);
        assert_eq!(at(16.0, 4).unwrap().dose_mg_max, 150.0);
        assert_eq!(at(28.0, 9).unwrap().dose_mg_max, 200.0);
        // the gap between 15 and 16 kg: no dose
        assert_eq!(at(15.5, 3).unwrap_err(), Refusal::NoRuleForWeight);
        // 28 kg: 3 x 200 = 600 <= 30 x 28
        let l = at(28.0, 9).unwrap();
        assert_eq!(
            (l.max_doses_per_day, l.max_mg_per_day),
            (Some(3), Some(600.0))
        );
        // 29 kg: 3 x 300 = 900 > 30 x 29 = 870 -> only 2 doses
        let l = at(29.0, 10).unwrap();
        assert_eq!(l.dose_mg_max, 300.0);
        assert_eq!(
            (l.max_doses_per_day, l.max_mg_per_day),
            (Some(2), Some(600.0))
        );
        // 40 kg and 11 years: still the band; 12 years: adult
        assert_eq!(at(40.0, 11).unwrap().explanation.rule_kind, RuleKind::Band);
        assert_eq!(at(40.0, 12).unwrap().explanation.rule_kind, RuleKind::Adult);
        // heavy but young: above the child range
        assert!(matches!(
            at(45.0, 11).unwrap_err(),
            Refusal::AboveMaxWeight { .. }
        ));
        // heavy, age unknown: the adult rule needs the age
        let mut nobirth = person_kg(60.0, 30);
        nobirth.birth_date = None;
        assert_eq!(
            limits_at(&nobirth, rule, today()).unwrap_err(),
            Refusal::AgeUnknown
        );
        // adult: 200-400 mg, 1200 a day, 3 doses at the highest dose
        let l = at(70.0, 30).unwrap();
        assert_eq!((l.dose_mg_min, l.dose_mg_max), (200.0, 400.0));
        assert_eq!(l.max_doses_at_dose_max, Some(3));
        assert_eq!(l.max_mg_per_day, Some(1200.0));
    }

    #[test]
    fn real_loratadine_edges() {
        let t = super::table();
        let rule = t.rule("loratadine").unwrap();
        let at = |kg: f64, years: i32| limits_at(&person_kg(kg, years), rule, today());
        assert_eq!(at(30.0, 8).unwrap().dose_mg_max, 5.0); // 30 kg or less
        let l = at(30.1, 8).unwrap(); // over 30 kg (exclusive)
        assert_eq!(
            (l.dose_mg_max, l.explanation.rule_kind),
            (10.0, RuleKind::Adult)
        );
        assert_eq!(l.max_doses_per_day, Some(1));
        assert_eq!(l.interval_h_min, Some(24.0));
        assert!(matches!(
            at(12.0, 1).unwrap_err(),
            Refusal::BelowMinAge { min_months: 24, .. }
        ));
        // syrup 1 mg/ml: 5 ml; tablet 10 mg: half a tablet
        let syrup = real_item("Clarityn", "loratadine", "1 mg/ml", None, DosageForm::Syrup);
        let a = dose_for(&person_kg(20.0, 5), &syrup, today(), t).unwrap();
        assert_eq!((a.units_max, a.max_units_per_day), (5.0, Some(5.0)));
        let tab = real_item(
            "Lora 10",
            "loratadine",
            "10 mg",
            Some(10.0),
            DosageForm::Tablet,
        );
        assert_eq!(
            dose_for(&person_kg(20.0, 5), &tab, today(), t)
                .unwrap()
                .units_max,
            0.5
        );
    }

    #[test]
    fn real_dimenhydrinate_ceiling_only_per_kg() {
        let t = super::table();
        let rule = t.rule("dimenhydrinate").unwrap();
        let at = |kg: f64, years: i32| limits_at(&person_kg(kg, years), rule, today());
        // per-kg block has no dose: bands/adult give it, the ceiling still bounds the day
        assert_eq!(at(30.0, 8).unwrap_err(), Refusal::NoRuleForWeight); // band is strictly above 30 kg
        let l = at(31.0, 8).unwrap();
        assert_eq!(
            (l.dose_mg_max, l.explanation.rule_kind),
            (50.0, RuleKind::Band)
        );
        assert_eq!(
            (l.max_doses_per_day, l.max_mg_per_day),
            (Some(3), Some(150.0))
        ); // 5 x 31 = 155
        assert!(l.explanation.caps_applied.is_empty());
        assert_eq!(at(55.0, 13).unwrap().dose_mg_max, 50.0);
        assert_eq!(at(55.5, 13).unwrap_err(), Refusal::NoRuleForWeight);
        assert_eq!(at(56.0, 13).unwrap_err(), Refusal::NoRuleForWeight); // young and heavy
        let l = at(56.0, 14).unwrap();
        assert_eq!(
            (l.dose_mg_min, l.dose_mg_max, l.max_mg_per_day),
            (50.0, 100.0, Some(400.0))
        );
        assert_eq!(l.max_doses_per_day, Some(4));
        assert!(matches!(
            at(31.0, 5).unwrap_err(),
            Refusal::BelowMinAge { min_months: 72, .. }
        ));
        assert!(matches!(
            at(29.0, 8).unwrap_err(),
            Refusal::BelowMinWeight { .. }
        ));
    }

    #[test]
    fn real_pregnancy_and_organ_rules() {
        let t = super::table();
        let ibu = t.rule("ibuprofen").unwrap();
        let mut p = person_kg(65.0, 30);
        p.pregnant = true;
        assert!(limits_at(&p, ibu, today())
            .unwrap_err()
            .is_contraindication());
        p.pregnancy_due = Some(today() + Duration::weeks(30));
        assert!(matches!(
            limits_at(&p, ibu, today()).unwrap_err(),
            Refusal::Condition {
                effect: Effect::Avoid,
                ..
            }
        ));
        p.pregnant = false;
        p.kidney = Impairment::Severe;
        assert!(limits_at(&p, ibu, today())
            .unwrap_err()
            .is_contraindication());
        p.kidney = Impairment::None;
        p.liver = Impairment::Severe;
        assert!(
            limits_at(&p, t.rule_for("paracetamol", "oral").unwrap(), today())
                .unwrap_err()
                .is_contraindication()
        );
    }
}
