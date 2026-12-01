//! Interaction and duplicate-therapy findings between the medicines of one person
//! (MDR class IIa software function, see `docs/compliance/mdr-intended-purpose.md`).
//!
//! The rules come from `data/interactions.json` ([`InteractionTable`]). A medicine
//! ([`Drug`]) is matched with a rule by
//!
//! * its knowledge-base ingredient ids (or the folded name it declares),
//! * the ATC code of those ingredients, by prefix,
//! * the folded names of a class, found as whole words in the medicine's name or
//!   ingredients (accents and case are ignored).
//!
//! Findings are information. The absence of a finding never means "no interaction":
//! only the rules of the data file are checked.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use crate::dosing::{self, DosingTable, Effect};
use crate::i18n::{t, tf, Lang};
use crate::kb::kb;
use crate::model::{Regimen, StockItem, Vault};
use crate::text::fold;

// ───────────────────────────── data ─────────────────────────────

/// Seriousness of a finding. Ordered from least to most serious.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Be careful, tell the pharmacist or doctor.
    Caution,
    /// The same therapy twice.
    Duplicate,
    /// Avoid the combination unless a professional says otherwise.
    Avoid,
    /// Must not be combined.
    Contraindicated,
}

impl Severity {
    pub fn key(self) -> &'static str {
        match self {
            Severity::Caution => "ia.sev_caution",
            Severity::Duplicate => "ia.sev_duplicate",
            Severity::Avoid => "ia.sev_avoid",
            Severity::Contraindicated => "ia.sev_contraindicated",
        }
    }
}

impl From<Effect> for Severity {
    fn from(e: Effect) -> Self {
        match e {
            Effect::Caution => Severity::Caution,
            Effect::Avoid => Severity::Avoid,
            Effect::Contraindicated => Severity::Contraindicated,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Class {
    pub id: String,
    #[serde(default)]
    pub atc_prefixes: Vec<String>,
    #[serde(default)]
    pub names: Vec<String>,
    /// ATC prefixes that veto the class for a medicine.
    #[serde(default)]
    pub atc_excludes: Vec<String>,
    /// Words in the medicine's name that veto the class (e.g. "gel" for the NSAID class).
    #[serde(default)]
    pub name_excludes: Vec<String>,
    /// `substance_not_medicine`: not a product but something the person declared (alcohol).
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub note: String,
}

impl Class {
    pub fn is_substance(&self) -> bool {
        self.kind == "substance_not_medicine"
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    /// `ingredient:<kb id>` or `class:<class id>`.
    pub a: String,
    pub b: String,
    pub severity: Severity,
    pub text_key: String,
    /// A third reference that must be present too (NSAID + ACE inhibitor + diuretic).
    #[serde(default)]
    pub also: Option<String>,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InteractionTable {
    #[serde(rename = "_source", default)]
    pub source_note: String,
    #[serde(default)]
    pub classes: Vec<Class>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

impl InteractionTable {
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
    fn class(&self, id: &str) -> Option<&Class> {
        self.classes.iter().find(|c| c.id == id)
    }
}

/// The interaction data bundled with the app.
pub fn table() -> &'static InteractionTable {
    static T: OnceLock<InteractionTable> = OnceLock::new();
    T.get_or_init(|| {
        InteractionTable::from_json(include_str!("../data/interactions.json"))
            .expect("valid interactions.json")
    })
}

// ───────────────────────────── drugs ─────────────────────────────

/// A medicine as seen by the rules: identity, ingredients, ATC codes, searchable text.
#[derive(Debug, Clone)]
pub struct Drug {
    /// Regimen id or item id: lets a finding point back to its source.
    pub id: String,
    /// Product the drug comes from (item id), when known.
    pub item_id: Option<String>,
    pub label: String,
    /// Knowledge-base ids plus declared names unknown to it (folded, `_` for spaces).
    ingredient_keys: Vec<String>,
    atcs: Vec<String>,
    /// Folded name + ingredients, for substring matching of class names.
    haystack: String,
    /// Folded product name alone (for `name_excludes`).
    name: String,
    /// A declared substance (alcohol) instead of a medicine: matches only its own class.
    substance: Option<String>,
    /// Stand-in item used to look up dosing notes.
    probe: StockItem,
}

impl Drug {
    pub fn from_item(item: &StockItem, id: &str) -> Drug {
        let k = kb();
        let found = k.ingredients_of_item(item);
        let mut ingredient_keys: Vec<String> = found.iter().map(|i| i.id.clone()).collect();
        for raw in &item.ingredients {
            let key = fold(raw).replace(' ', "_");
            if !key.is_empty() && !ingredient_keys.contains(&key) {
                ingredient_keys.push(key);
            }
        }
        let atcs = found
            .iter()
            .filter(|i| !i.atc.is_empty())
            .map(|i| i.atc.to_uppercase())
            .collect();
        let mut text = item.name.clone();
        for i in &item.ingredients {
            text.push(' ');
            text.push_str(i);
        }
        Drug {
            id: id.to_string(),
            item_id: Some(item.id.clone()),
            label: item.name.clone(),
            ingredient_keys,
            atcs,
            haystack: fold(&text),
            name: fold(&item.name),
            substance: None,
            probe: item.clone(),
        }
    }

    /// A substance the person declared (kb condition id such as "alcohol"), for the classes
    /// of kind `substance_not_medicine`.
    pub fn substance(id: &str) -> Drug {
        let mut d = Drug::from_name(id, &format!("cond:{id}"));
        d.substance = Some(id.to_string());
        d
    }

    /// A medicine known only by its name (treatment typed as free text).
    pub fn from_name(name: &str, id: &str) -> Drug {
        let mut d = Drug::from_item(&StockItem::new(name, chrono::NaiveDateTime::default()), id);
        d.item_id = None;
        d
    }

    /// The medicine of a regimen: its cabinet item, else its name.
    pub fn from_regimen(v: &Vault, r: &Regimen) -> Drug {
        match r.item_id.as_deref().and_then(|i| v.pharmacy.item(i)) {
            Some(item) => {
                let mut d = Drug::from_item(item, &r.id);
                if !r.medicine_name.is_empty() {
                    d.label = r.medicine_name.clone();
                }
                d
            }
            None => Drug::from_name(&r.medicine_name, &r.id),
        }
    }

    fn matches(&self, table: &InteractionTable, reference: &str) -> bool {
        if self.substance.is_some() {
            // a declared substance only matches the class of the same id
            return reference
                .strip_prefix("class:")
                .is_some_and(|id| Some(id) == self.substance.as_deref());
        }
        if let Some(id) = reference.strip_prefix("ingredient:") {
            return self.ingredient_keys.iter().any(|k| k == id);
        }
        if let Some(id) = reference.strip_prefix("class:") {
            let Some(c) = table.class(id) else {
                return false;
            };
            if c.is_substance() {
                return false;
            }
            let starts = |list: &[String], atcs: &[String]| {
                list.iter().any(|p| {
                    let p = p.trim().to_uppercase();
                    !p.is_empty() && atcs.iter().any(|a| a.starts_with(&p))
                })
            };
            // vetoes
            if starts(&c.atc_excludes, &self.atcs) {
                return false;
            }
            if c.name_excludes.iter().any(|n| {
                let n = fold(n);
                !n.is_empty() && self.name.contains(&n)
            }) {
                return false;
            }
            if starts(&c.atc_prefixes, &self.atcs) {
                return true;
            }
            return c.names.iter().any(|n| {
                let n = fold(n);
                !n.is_empty() && self.haystack.contains(&n)
            });
        }
        false
    }

    /// Ingredient keys shared with another drug.
    fn shared_ingredients(&self, other: &Drug) -> Vec<&str> {
        self.ingredient_keys
            .iter()
            .filter(|k| other.ingredient_keys.contains(k))
            .map(|k| k.as_str())
            .collect()
    }
}

// ───────────────────────────── findings ─────────────────────────────

/// One thing worth knowing about a medicine or a pair of medicines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub severity: Severity,
    /// Locale key of the explanation (placeholders `{a}`, `{b}`, `{ingredient}`).
    pub text_key: String,
    pub a_id: String,
    pub a_label: String,
    /// Empty for a condition finding (one medicine, one situation).
    pub b_id: String,
    pub b_label: String,
    /// Index of the rule in the data file (None for generic findings).
    pub rule: Option<usize>,
    /// Same-ingredient duplicate (not from a rule): the shared ingredient.
    pub ingredient: Option<String>,
    /// Condition token (`pregnancy_t3`, `kidney_moderate`...) for condition findings.
    pub condition: Option<String>,
    pub source_url: String,
    pub source: String,
}

impl Finding {
    /// Placeholder values for the locale text.
    pub fn args(&self) -> Vec<(String, String)> {
        vec![
            ("a".into(), self.a_label.clone()),
            ("b".into(), self.b_label.clone()),
            (
                "ingredient".into(),
                self.ingredient.clone().unwrap_or_default(),
            ),
            (
                "condition".into(),
                self.condition.clone().unwrap_or_default(),
            ),
        ]
    }
    /// The explanation in the user's language (ingredient and condition translated).
    /// Names of the two sides in the user's language (a declared substance such as
    /// alcohol is named after its condition).
    pub fn labels(&self, lang: Lang) -> (String, String) {
        let name = |id: &str, label: &str| match id.strip_prefix("cond:") {
            Some(c) => t(lang, &format!("cond.{c}")).to_string(),
            None => label.to_string(),
        };
        (
            name(&self.a_id, &self.a_label),
            name(&self.b_id, &self.b_label),
        )
    }
    pub fn message(&self, lang: Lang) -> String {
        let (la, lb) = self.labels(lang);
        let args: Vec<(String, String)> = self
            .args()
            .into_iter()
            .map(|(k, v)| {
                let key = match k.as_str() {
                    "a" => return (k, la.clone()),
                    "b" => return (k, lb.clone()),
                    "ingredient" => format!("ing.{v}"),
                    "condition" => format!("dose.when.{v}"),
                    _ => String::new(),
                };
                if key.is_empty() || v.is_empty() || t(lang, &key) == key {
                    (k, v)
                } else {
                    (k, t(lang, &key).to_string())
                }
            })
            .collect();
        let refs: Vec<(&str, &str)> = args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        tf(lang, &self.text_key, &refs)
    }
    /// True for a finding about one medicine and a declared condition.
    pub fn is_condition(&self) -> bool {
        self.condition.is_some()
    }
}

fn sort(v: &mut [Finding]) {
    v.sort_by(|x, y| {
        y.severity
            .cmp(&x.severity)
            .then(x.a_label.cmp(&y.a_label))
            .then(x.b_label.cmp(&y.b_label))
            .then(x.text_key.cmp(&y.text_key))
    });
}

/// Findings between two drugs (rules, then same-ingredient duplicate).
pub fn pair_findings(t: &InteractionTable, a: &Drug, b: &Drug) -> Vec<Finding> {
    let mut out: Vec<Finding> = vec![];
    let same_product = a.item_id.is_some() && a.item_id == b.item_id;
    if !same_product {
        for (i, r) in t.rules.iter().enumerate() {
            if r.also.is_some() {
                continue; // three-drug rules are handled by `triple_findings`
            }
            let hit = (a.matches(t, &r.a) && b.matches(t, &r.b))
                || (a.matches(t, &r.b) && b.matches(t, &r.a));
            if hit {
                out.push(Finding {
                    severity: r.severity,
                    text_key: r.text_key.clone(),
                    a_id: a.id.clone(),
                    a_label: a.label.clone(),
                    b_id: b.id.clone(),
                    b_label: b.label.clone(),
                    rule: Some(i),
                    ingredient: None,
                    condition: None,
                    source_url: r.source_url.clone(),
                    source: r.source.clone(),
                });
            }
        }
    }
    // A duplicate rule on two products sharing an ingredient also names that ingredient
    // (the alerts leave those to the same-ingredient alert).
    let shared = a.shared_ingredients(b).first().map(|s| s.to_string());
    for f in out.iter_mut().filter(|f| f.severity == Severity::Duplicate) {
        f.ingredient = shared.clone();
    }
    // Same active ingredient twice, unless a rule already says "duplicate" for this pair.
    let has_dup_rule = out.iter().any(|f| f.severity == Severity::Duplicate);
    if !has_dup_rule && a.substance.is_none() && b.substance.is_none() {
        if let Some(ing) = a.shared_ingredients(b).first() {
            out.push(Finding {
                severity: Severity::Duplicate,
                text_key: "ia.same_ingredient".into(),
                a_id: a.id.clone(),
                a_label: a.label.clone(),
                b_id: b.id.clone(),
                b_label: b.label.clone(),
                rule: None,
                ingredient: Some(ing.to_string()),
                condition: None,
                source_url: String::new(),
                source: String::new(),
            });
        }
    }
    out
}

/// Three-drug rules (`also`): fire only when three different medicines match the three
/// references. With `must_include`, only combinations containing that drug count.
pub fn triple_findings(
    t: &InteractionTable,
    drugs: &[&Drug],
    must_include: Option<&str>,
) -> Vec<Finding> {
    let mut out = vec![];
    for (i, r) in t.rules.iter().enumerate() {
        let Some(also) = r.also.as_deref() else {
            continue;
        };
        let mut seen: Vec<[usize; 3]> = vec![];
        for x in 0..drugs.len() {
            for y in 0..drugs.len() {
                for z in 0..drugs.len() {
                    if x == y || y == z || x == z {
                        continue;
                    }
                    let (dx, dy, dz) = (drugs[x], drugs[y], drugs[z]);
                    if dx.substance.is_some() || dy.substance.is_some() || dz.substance.is_some() {
                        continue;
                    }
                    if !(dx.matches(t, &r.a) && dy.matches(t, &r.b) && dz.matches(t, also)) {
                        continue;
                    }
                    if let Some(m) = must_include {
                        if ![dx, dy, dz].iter().any(|d| d.id == m) {
                            continue;
                        }
                    }
                    let mut key = [x, y, z];
                    key.sort_unstable();
                    if seen.contains(&key) {
                        continue;
                    }
                    seen.push(key);
                    out.push(Finding {
                        severity: r.severity,
                        text_key: r.text_key.clone(),
                        a_id: dx.id.clone(),
                        a_label: dx.label.clone(),
                        b_id: format!("{}+{}", dy.id, dz.id),
                        b_label: format!("{} + {}", dy.label, dz.label),
                        rule: Some(i),
                        ingredient: None,
                        condition: None,
                        source_url: r.source_url.clone(),
                        source: r.source.clone(),
                    });
                }
            }
        }
    }
    out
}

/// Findings about one medicine and the conditions the person declared (pregnancy,
/// breastfeeding, kidney, liver), from the notes of the dosing data.
pub fn condition_findings(
    person: &crate::model::Person,
    d: &Drug,
    on: NaiveDate,
    dosing_table: &DosingTable,
) -> Vec<Finding> {
    let Ok(rule) = dosing::rule_for_item(&d.probe, dosing_table) else {
        return vec![];
    };
    dosing::condition_hits(person, rule, on)
        .into_iter()
        .map(|h| Finding {
            severity: h.effect.into(),
            text_key: h.text_key.clone().unwrap_or_else(|| "ia.condition".into()),
            a_id: d.id.clone(),
            a_label: d.label.clone(),
            b_id: String::new(),
            b_label: String::new(),
            rule: None,
            ingredient: None,
            condition: Some(h.when),
            source_url: rule.source_url.clone(),
            source: rule.source.clone(),
        })
        .collect()
}

/// Everything known about one person's treatments.
///
/// * Without `candidate`: every pair of the person's running regimens, plus the
///   condition findings of each regimen.
/// * With `candidate` (a medicine being considered or edited): only the findings that
///   involve it, against the running regimens (`exclude_regimen` leaves out the regimen
///   being edited).
pub fn findings_with(
    v: &Vault,
    person_id: &str,
    on: NaiveDate,
    candidate: Option<&StockItem>,
    exclude_regimen: Option<&str>,
    t: &InteractionTable,
    dt: &DosingTable,
) -> Vec<Finding> {
    let Some(person) = v.person(person_id) else {
        return vec![];
    };
    let mut existing: Vec<Drug> = v
        .regimens
        .iter()
        .filter(|r| r.person_id == person_id && r.is_running(on))
        .filter(|r| Some(r.id.as_str()) != exclude_regimen)
        .map(|r| Drug::from_regimen(v, r))
        .collect();
    // Declared substances (alcohol) take part in the pairs, never in the triples.
    for c in &person.conditions {
        if t.class(c).is_some_and(Class::is_substance) {
            existing.push(Drug::substance(c));
        }
    }
    let mut out = vec![];
    match candidate {
        Some(item) => {
            let c = Drug::from_item(item, &item.id);
            for e in &existing {
                out.extend(pair_findings(t, &c, e));
            }
            out.extend(condition_findings(person, &c, on, dt));
            let mut all: Vec<&Drug> = existing.iter().collect();
            all.push(&c);
            out.extend(triple_findings(t, &all, Some(&c.id)));
        }
        None => {
            for (i, a) in existing.iter().enumerate() {
                for b in &existing[i + 1..] {
                    out.extend(pair_findings(t, a, b));
                }
                if a.substance.is_none() {
                    out.extend(condition_findings(person, a, on, dt));
                }
            }
            let all: Vec<&Drug> = existing.iter().collect();
            out.extend(triple_findings(t, &all, None));
        }
    }
    sort(&mut out);
    out
}

/// [`findings_with`] on the bundled data.
pub fn findings(
    v: &Vault,
    person_id: &str,
    on: NaiveDate,
    candidate: Option<&StockItem>,
    exclude_regimen: Option<&str>,
) -> Vec<Finding> {
    findings_with(
        v,
        person_id,
        on,
        candidate,
        exclude_regimen,
        table(),
        dosing::table(),
    )
}

/// A candidate medicine against what each household member is taking: (person id,
/// findings). Regimens of the candidate itself are left out.
pub fn household_findings(
    v: &Vault,
    on: NaiveDate,
    candidate: &StockItem,
) -> Vec<(String, Vec<Finding>)> {
    v.people
        .iter()
        .filter_map(|p| {
            let mut f = findings(v, &p.id, on, Some(candidate), None);
            // The medicine against its own regimens is not an interaction: it is already
            // in this person's treatments.
            f.retain(|x| {
                !v.regimens
                    .iter()
                    .any(|r| r.id == x.b_id && r.item_id.as_deref() == Some(candidate.id.as_str()))
            });
            (!f.is_empty()).then(|| (p.id.clone(), f))
        })
        .collect()
}

// ───────────────────────────── tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::*;
    use crate::schedule::default_times;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn today() -> NaiveDate {
        d(2026, 6, 10)
    }
    fn now() -> chrono::NaiveDateTime {
        today().and_hms_opt(12, 0, 0).unwrap()
    }

    fn item(name: &str, ings: &[&str], form: DosageForm) -> StockItem {
        let mut i = StockItem::new(name, now());
        i.ingredients = ings.iter().map(|s| s.to_string()).collect();
        i.form = form;
        i.strength_mg = Some(400.0);
        i.quantity = 10.0;
        i
    }

    fn regimen(person: &str, item: &StockItem) -> Regimen {
        Regimen {
            id: format!("r-{}", item.id),
            person_id: person.into(),
            item_id: Some(item.id.clone()),
            medicine_name: item.name.clone(),
            dose: 1.0,
            frequency: Frequency::Daily {
                times: default_times(2),
            },
            start: today() - chrono::Duration::days(1),
            end: None,
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        }
    }

    fn household(items: Vec<StockItem>) -> (Vault, String) {
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now());
        let pid = v.people[0].id.clone();
        for i in &items {
            v.regimens.push(regimen(&pid, i));
        }
        v.pharmacy.items = items;
        (v, pid)
    }

    #[test]
    fn bundled_data_is_valid() {
        let t = table();
        assert!(!t.source_note.is_empty());
        assert!(t.rules.len() >= 40);
        for r in &t.rules {
            for side in [&r.a, &r.b] {
                if let Some(c) = side.strip_prefix("class:") {
                    assert!(t.class(c).is_some(), "unknown class {c}");
                } else if let Some(i) = side.strip_prefix("ingredient:") {
                    assert!(kb().ingredient(i).is_some(), "unknown ingredient {i}");
                } else {
                    panic!("bad reference {side}");
                }
            }
            if let Some(also) = &r.also {
                let c = also.strip_prefix("class:").expect("also is a class");
                assert!(t.class(c).is_some(), "unknown class {c}");
            }
            for l in Lang::ALL {
                assert_ne!(
                    crate::t(l, &r.text_key),
                    r.text_key,
                    "{} {}",
                    l.code(),
                    r.text_key
                );
            }
        }
    }

    #[test]
    fn nsaid_with_anticoagulant_by_name_atc_and_class() {
        let ibu = item("Nurofen 400", &["ibuprofen"], DosageForm::Tablet);
        let warf = item("Marevan", &["Warfarine"], DosageForm::Tablet);
        let (v, pid) = household(vec![ibu, warf]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].severity, Severity::Avoid);
        assert_eq!(f[0].text_key, "ia.nsaid_vka");
        assert!(f[0].rule.is_some());
        let labels = [f[0].a_label.as_str(), f[0].b_label.as_str()];
        assert!(labels.contains(&"Nurofen 400") && labels.contains(&"Marevan"));
    }

    #[test]
    fn accents_and_case_do_not_matter() {
        let t = InteractionTable::from_json(
            r#"{"classes":[{"id":"x","names":["Acénocoumarol"]},{"id":"y","names":["IBUPROFÈNE"]}],
                "rules":[{"a":"class:x","b":"class:y","severity":"contraindicated","text_key":"k"}]}"#,
        )
        .unwrap();
        let a = Drug::from_item(
            &item("sintrom", &["ACENOCOUMAROL"], DosageForm::Tablet),
            "a",
        );
        let b = Drug::from_name("Brufen (ibuprofene)", "b");
        let f = pair_findings(&t, &a, &b);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, Severity::Contraindicated);
        // names match as substrings of the folded name (brand variants, "ibuprofene 400")
        let c = Drug::from_name("Ibuprofène 400 mg", "c");
        assert_eq!(pair_findings(&t, &a, &c).len(), 1);
    }

    #[test]
    fn atc_prefix_matching() {
        let t = InteractionTable::from_json(
            r#"{"classes":[{"id":"nsaid","atc_prefixes":["m01a"]},{"id":"ac","names":["warfarin"]}],
                "rules":[{"a":"class:nsaid","b":"class:ac","severity":"avoid","text_key":"k"}]}"#,
        )
        .unwrap();
        // ibuprofen has ATC M01AE01 in the knowledge base
        let a = Drug::from_item(&item("Brand X", &["ibuprofen"], DosageForm::Tablet), "a");
        let b = Drug::from_name("Warfarin 5 mg", "b");
        assert_eq!(pair_findings(&t, &a, &b).len(), 1);
        // paracetamol (N02BE01) does not match
        let p = Drug::from_item(&item("Dafalgan", &["paracetamol"], DosageForm::Tablet), "p");
        assert!(pair_findings(&t, &p, &b).is_empty());
    }

    #[test]
    fn ingredient_rule_ibuprofen_with_low_dose_aspirin_both_orders() {
        let asa = item(
            "Kardegic 75",
            &["lysine acetylsalicylate"],
            DosageForm::Sachet,
        );
        let ibu = item("Advil", &["ibuprofen"], DosageForm::Tablet);
        let (v, pid) = household(vec![asa.clone(), ibu.clone()]);
        let f = findings(&v, &pid, today(), None, None);
        assert!(
            f.iter()
                .any(|x| x.text_key == "ia.nsaid_aspirin_low" && x.severity == Severity::Avoid),
            "{f:?}"
        );
        let (v2, pid2) = household(vec![ibu, asa]);
        let f2 = findings(&v2, &pid2, today(), None, None);
        assert!(f2.iter().any(|x| x.text_key == "ia.nsaid_aspirin_low"));
    }

    #[test]
    fn duplicate_therapy_by_class_and_by_ingredient() {
        // two different NSAIDs: rule duplicate
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let nap = item("Aleve", &["naproxen"], DosageForm::Tablet);
        let (v, pid) = household(vec![ibu, nap]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].severity, Severity::Duplicate);
        assert_eq!(f[0].text_key, "ia.nsaid_dup");
        // same ingredient, two brands, no rule: generic duplicate
        let a = item("Zyrtec", &["cetirizine"], DosageForm::Tablet);
        let b = item("Virlix", &["cetirizine"], DosageForm::Tablet);
        let (v, pid) = household(vec![a, b]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].text_key, "ia.same_ingredient");
        assert_eq!(f[0].ingredient.as_deref(), Some("cetirizine"));
        // paracetamol has its own duplicate rule (one finding, same ingredient named)
        let a = item("Dafalgan", &["paracetamol"], DosageForm::Tablet);
        let b = item("Perdolan", &["paracetamol"], DosageForm::Tablet);
        let (v, pid) = household(vec![a, b]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].text_key, "ia.paracetamol_dup");
        assert_eq!(f[0].ingredient.as_deref(), Some("paracetamol"));
        // two brands of ibuprofen: the NSAID rule says duplicate: no second finding
        let a = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let b = item("Brufen", &["ibuprofen"], DosageForm::Tablet);
        let (v, pid) = household(vec![a, b]);
        assert_eq!(findings(&v, &pid, today(), None, None).len(), 1);
    }

    #[test]
    fn same_product_twice_is_not_an_interaction_rule() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let a = Drug::from_item(&ibu, "r1");
        let b = Drug::from_item(&ibu, "r2");
        let f = pair_findings(table(), &a, &b);
        // no rule finding (same product) but the shared ingredient is still reported
        assert!(f.iter().all(|x| x.rule.is_none()));
        assert_eq!(f.len(), 1);
    }

    #[test]
    fn only_active_regimens_count() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let warf = item("Marevan", &["warfarine"], DosageForm::Tablet);
        let (mut v, pid) = household(vec![ibu, warf]);
        v.regimens[1].active = false;
        assert!(findings(&v, &pid, today(), None, None).is_empty());
        v.regimens[1].active = true;
        v.regimens[1].end = Some(today() - chrono::Duration::days(1));
        assert!(findings(&v, &pid, today(), None, None).is_empty());
        v.regimens[1].end = Some(today());
        assert_eq!(findings(&v, &pid, today(), None, None).len(), 1);
        v.regimens[1].start = today() + chrono::Duration::days(1);
        v.regimens[1].end = None;
        assert!(findings(&v, &pid, today(), None, None).is_empty());
    }

    #[test]
    fn people_are_independent() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let warf = item("Marevan", &["warfarine"], DosageForm::Tablet);
        let (mut v, pid) = household(vec![ibu, warf]);
        let other = Person {
            id: "other".into(),
            name: "Tom".into(),
            ..Default::default()
        };
        v.people.push(other);
        v.regimens[1].person_id = "other".into();
        assert!(findings(&v, &pid, today(), None, None).is_empty());
        assert!(findings(&v, "other", today(), None, None).is_empty());
    }

    #[test]
    fn candidate_against_running_regimens() {
        let warf = item("Marevan", &["warfarine"], DosageForm::Tablet);
        let (v, pid) = household(vec![warf]);
        let cand = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let f = findings(&v, &pid, today(), Some(&cand), None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].a_label, "Nurofen");
        // excluding the regimen being edited removes it
        let rid = v.regimens[0].id.clone();
        assert!(findings(&v, &pid, today(), Some(&cand), Some(&rid)).is_empty());
        // loratadine has no rule with warfarin
        let lora = item("Claritine", &["loratadine"], DosageForm::Tablet);
        assert!(findings(&v, &pid, today(), Some(&lora), None).is_empty());
        // paracetamol with warfarin: a caution
        let para = item("Dafalgan", &["paracetamol"], DosageForm::Tablet);
        let f = findings(&v, &pid, today(), Some(&para), None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, Severity::Caution);
        // household view
        let hh = household_findings(&v, today(), &cand);
        assert_eq!(hh.len(), 1);
        assert_eq!(hh[0].0, pid);
        // the sheet of a medicine already in a treatment does not warn about itself
        let own = v.pharmacy.items[0].clone();
        assert!(household_findings(&v, today(), &own).is_empty());
    }

    #[test]
    fn free_text_regimens_are_matched_by_name() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let (mut v, pid) = household(vec![ibu]);
        v.regimens.push(Regimen {
            id: "free".into(),
            person_id: pid.clone(),
            item_id: None,
            medicine_name: "Sintrom 4 mg".into(),
            dose: 1.0,
            frequency: Frequency::Daily {
                times: default_times(1),
            },
            start: today(),
            end: None,
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        });
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, Severity::Avoid);
    }

    #[test]
    fn condition_findings_from_dosing_notes() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let (mut v, pid) = household(vec![ibu.clone()]);
        assert!(findings(&v, &pid, today(), None, None).is_empty());
        v.people[0].pregnant = true; // unknown trimester -> strictest
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f[0].severity, Severity::Contraindicated);
        assert!(f[0].is_condition());
        assert_eq!(f[0].condition.as_deref(), Some("pregnancy_t3"));
        assert_eq!(f[0].text_key, "ia.condition");
        // first trimester: "avoid", not contraindicated
        v.people[0].pregnancy_due = Some(today() + chrono::Duration::weeks(30));
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f[0].severity, Severity::Avoid);
        // candidate path as well
        let cand = item("Advil", &["ibuprofen"], DosageForm::Tablet);
        let (mut v2, pid2) = household(vec![]);
        v2.people[0].breastfeeding = true;
        let f = findings(&v2, &pid2, today(), Some(&cand), None);
        assert_eq!(f[0].severity, Severity::Caution);
        // paracetamol is unaffected by pregnancy
        let para = item("Dafalgan", &["paracetamol"], DosageForm::Tablet);
        let (mut v3, pid3) = household(vec![para]);
        v3.people[0].pregnant = true;
        assert!(findings(&v3, &pid3, today(), None, None).is_empty());
        let _ = ibu;
    }

    #[test]
    fn unknown_person_or_medicine_gives_nothing() {
        let (v, _) = household(vec![]);
        assert!(findings(&v, "nobody", today(), None, None).is_empty());
        let weird = item("Zzz", &["unobtainium"], DosageForm::Tablet);
        assert!(findings(&v, &v.people[0].id, today(), Some(&weird), None).is_empty());
    }

    #[test]
    fn severity_order_and_keys() {
        assert!(Severity::Contraindicated > Severity::Avoid);
        assert!(Severity::Avoid > Severity::Duplicate);
        assert!(Severity::Duplicate > Severity::Caution);
        for s in [
            Severity::Caution,
            Severity::Duplicate,
            Severity::Avoid,
            Severity::Contraindicated,
        ] {
            for l in Lang::ALL {
                assert_ne!(crate::t(l, s.key()), s.key());
            }
        }
        for k in ["ia.same_ingredient", "ia.condition"] {
            for l in Lang::ALL {
                assert_ne!(crate::t(l, k), k);
            }
        }
    }

    #[test]
    fn findings_are_sorted_most_serious_first() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let warf = item("Marevan", &["warfarine"], DosageForm::Tablet);
        let nap = item("Aleve", &["naproxen"], DosageForm::Tablet);
        let (v, pid) = household(vec![ibu, warf, nap]);
        let f = findings(&v, &pid, today(), None, None);
        assert!(f.len() >= 3, "{f:?}");
        for w in f.windows(2) {
            assert!(w[0].severity >= w[1].severity);
        }
    }

    #[test]
    fn json_with_unknown_severity_is_rejected() {
        assert!(InteractionTable::from_json(
            r#"{"rules":[{"a":"class:x","b":"class:y","severity":"scary","text_key":"k"}]}"#
        )
        .is_err());
    }

    // ── the real data files and their optional fields ──

    #[test]
    fn real_rules_resolve_to_known_ingredients_and_classes() {
        let t = table();
        assert!(t.classes.len() >= 25);
        for c in &t.classes {
            assert!(
                !c.names.is_empty() || !c.atc_prefixes.is_empty(),
                "class {} matches nothing",
                c.id
            );
        }
        let mut used: std::collections::HashSet<&str> = Default::default();
        for r in &t.rules {
            for side in [Some(r.a.as_str()), Some(r.b.as_str()), r.also.as_deref()]
                .into_iter()
                .flatten()
            {
                match side.split_once(':') {
                    Some(("class", id)) => {
                        assert!(t.class(id).is_some(), "{} -> {side}", r.text_key);
                        used.insert(id);
                    }
                    Some(("ingredient", id)) => {
                        assert!(kb().ingredient(id).is_some(), "{} -> {side}", r.text_key)
                    }
                    _ => panic!("bad reference {side}"),
                }
            }
            assert!(!r.source.is_empty(), "{}", r.text_key);
            for l in Lang::ALL {
                let s = crate::t(l, &r.text_key);
                assert_ne!(s, r.text_key, "{} {}", l.code(), r.text_key);
            }
        }
        // every class is used by a rule (no dead data)
        for c in &t.classes {
            assert!(used.contains(c.id.as_str()), "class {} is never used", c.id);
        }
    }

    #[test]
    fn name_and_atc_vetoes() {
        let t = table();
        let nsaid = |d: &Drug| d.matches(t, "class:nsaid");
        // topical diclofenac: ATC M02A veto (kb ingredient diclofenac_gel)
        let gel = Drug::from_item(
            &item("Voltaren Emulgel", &["diclofenac"], DosageForm::Gel),
            "g",
        );
        assert!(!nsaid(&gel));
        // name veto: "gel" in the name of an ibuprofen product
        let ibu_gel = Drug::from_item(
            &item("Ibuprofen gel", &["ibuprofen"], DosageForm::Gel),
            "g2",
        );
        assert!(!nsaid(&ibu_gel));
        // low-dose aspirin brands are not analgesic NSAIDs, but are aspirin_low
        let kard = Drug::from_name("Kardegic 160", "k");
        assert!(!nsaid(&kard));
        assert!(kard.matches(t, "class:aspirin_low"));
        // plain ibuprofen and analgesic aspirin are NSAIDs
        assert!(nsaid(&Drug::from_item(
            &item("Nurofen", &["ibuprofen"], DosageForm::Tablet),
            "n"
        )));
        assert!(nsaid(&Drug::from_item(
            &item(
                "Aspirine 500",
                &["acide acétylsalicylique"],
                DosageForm::Tablet
            ),
            "a"
        )));
        // hydrocortisone cream is not a systemic corticosteroid
        let cream = Drug::from_item(
            &item("Cortisone cream", &["hydrocortisone"], DosageForm::Cream),
            "c",
        );
        assert!(!cream.matches(t, "class:corticosteroid_systemic"));
        assert!(Drug::from_name("Prednisolone 20", "p").matches(t, "class:corticosteroid_systemic"));
        // a diclofenac gel with a NSAID: the topical/oral rule fires instead
        let oral = Drug::from_item(&item("Brufen", &["ibuprofen"], DosageForm::Tablet), "o");
        let f = pair_findings(t, &oral, &gel);
        assert!(
            f.iter().any(|x| x.text_key == "ia.nsaid_topical_oral"),
            "{f:?}"
        );
    }

    #[test]
    fn substance_class_matches_the_declared_condition_only() {
        let t = table();
        // a product called "alcohol" is a medicine, not the substance
        assert!(!Drug::from_name("Alcool modifié", "a").matches(t, "class:alcohol"));
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now());
        let pid = v.people[0].id.clone();
        let dxm = item("Tussidane", &["dextromethorphan"], DosageForm::Syrup);
        v.regimens.push(regimen(&pid, &dxm));
        v.pharmacy.items.push(dxm);
        assert!(findings(&v, &pid, today(), None, None).is_empty());
        v.people[0].conditions = vec!["alcohol".into()];
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].text_key, "ia.alcohol_drowsy");
        assert_eq!(f[0].severity, Severity::Avoid);
        // the substance is named after the condition in the user's language
        let (a, b) = f[0].labels(Lang::En);
        assert!([a.as_str(), b.as_str()].contains(&"Regular alcohol use"));
        assert!(f[0].message(Lang::En).len() > 10);
        // candidate path
        let (mut v2, p2) = household(vec![]);
        v2.people[0].conditions = vec!["alcohol".into()];
        let cet = item("Zyrtec", &["cetirizine"], DosageForm::Tablet);
        let f = findings(&v2, &p2, today(), Some(&cet), None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, Severity::Caution);
        // the substance never triggers a duplicate or a condition finding by itself
        let (mut v3, p3) = household(vec![]);
        v3.people[0].conditions = vec!["alcohol".into(), "asthma".into()];
        assert!(findings(&v3, &p3, today(), None, None).is_empty());
    }

    #[test]
    fn triple_rule_needs_all_three_and_keeps_the_pairwise_rules() {
        let ibu = item("Nurofen", &["ibuprofen"], DosageForm::Tablet);
        let ram = item("Tritace", &["ramipril"], DosageForm::Tablet);
        let fur = item("Lasix", &["furosemide"], DosageForm::Tablet);
        // two of three: pairwise rule only
        let (v, pid) = household(vec![ibu.clone(), ram.clone()]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].text_key, "ia.nsaid_ace_arb");
        // all three: both pairwise rules and the combined one
        let (v, pid) = household(vec![ibu.clone(), ram.clone(), fur.clone()]);
        let f = findings(&v, &pid, today(), None, None);
        let keys: Vec<&str> = f.iter().map(|x| x.text_key.as_str()).collect();
        assert!(keys.contains(&"ia.nsaid_triple"), "{keys:?}");
        assert!(
            keys.contains(&"ia.nsaid_ace_arb") && keys.contains(&"ia.nsaid_diuretic"),
            "{keys:?}"
        );
        assert_eq!(keys.iter().filter(|k| **k == "ia.nsaid_triple").count(), 1);
        let triple = f.iter().find(|x| x.text_key == "ia.nsaid_triple").unwrap();
        assert!(triple.b_label.contains(" + "));
        assert_eq!(triple.severity, Severity::Caution);
        // candidate completing the triple
        let (v, pid) = household(vec![ram, fur]);
        let f = findings(&v, &pid, today(), Some(&ibu), None);
        assert!(f.iter().any(|x| x.text_key == "ia.nsaid_triple"), "{f:?}");
        // a candidate that is not part of it does not repeat existing triples
        let (v, pid) = household(vec![
            item("Nurofen", &["ibuprofen"], DosageForm::Tablet),
            item("Tritace", &["ramipril"], DosageForm::Tablet),
            item("Lasix", &["furosemide"], DosageForm::Tablet),
        ]);
        let other = item("Claritine", &["loratadine"], DosageForm::Tablet);
        assert!(findings(&v, &pid, today(), Some(&other), None).is_empty());
    }

    #[test]
    fn real_cns_rules_share_one_text_for_several_classes() {
        let dxm = item("Tussidane", &["dextromethorphan"], DosageForm::Syrup);
        let diaz = item("Valium", &["diazepam"], DosageForm::Tablet);
        let tram = item("Contramal", &["tramadol"], DosageForm::Capsule);
        let (v, pid) = household(vec![dxm, diaz, tram]);
        let f = findings(&v, &pid, today(), None, None);
        assert_eq!(
            f.iter().filter(|x| x.text_key == "ia.cns_additive").count(),
            2,
            "{f:?}"
        );
    }
}
