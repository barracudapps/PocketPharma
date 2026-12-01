//! Alerts are *computed*, never stored: expiry, stock, maximum daily dose,
//! duplicate active ingredient, missed doses.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde::Serialize;
use std::collections::HashMap;

use crate::dosing;
use crate::i18n::{t, tf, Lang};
use crate::interactions;
use crate::kb::kb;
use crate::model::{IntakeStatus, Pharmacy, Regimen, Vault};
use crate::schedule::{days_of_stock_left, doses_for_day};
use crate::text::fold;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Critical,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    Expired,
    ExpiresSoon,
    OutOfStock,
    LowStock,
    DailyMaxExceeded,
    DuplicateIngredient,
    MissedDose,
    RegimenWithoutStock,
    /// Two running treatments of one person interact, or one conflicts with a declared
    /// condition (see [`crate::interactions`]).
    Interaction,
    /// A child took more than the weight-based daily maximum.
    DailyMaxWeightExceeded,
    /// A dose was taken before the minimum interval had elapsed.
    DoseTooSoon,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alert {
    /// Stable id, used to dismiss.
    pub id: String,
    pub kind: AlertKind,
    pub severity: Severity,
    /// i18n key of the message, e.g. "alert.expired".
    pub key: String,
    pub args: Vec<(String, String)>,
    pub item_id: Option<String>,
    pub person_id: Option<String>,
}

impl Alert {
    pub fn arg(&self, k: &str) -> &str {
        self.args
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }
}

/// Localised text of an alert: fills the placeholders and translates the values that
/// are keys (`ingredient` -> `ing.<id>`, `condition` -> `dose.when.<token>`,
/// `text_key` -> `text`). `fmt_date` formats ISO dates for the user.
pub fn alert_message(al: &Alert, lang: Lang, fmt_date: impl Fn(NaiveDate) -> String) -> String {
    let mut args: Vec<(String, String)> = al.args.clone();
    let lookup = |key: String, raw: &str| {
        let s = t(lang, &key);
        if s == key {
            raw.to_string()
        } else {
            s.to_string()
        }
    };
    let mut text = None;
    for (k, v) in args.iter_mut() {
        match k.as_str() {
            "ingredient" => *v = lookup(format!("ing.{v}"), v),
            "condition" if !v.is_empty() => *v = lookup(format!("dose.when.{v}"), v),
            "date" => {
                if let Ok(d) = NaiveDate::parse_from_str(v, "%Y-%m-%d") {
                    *v = fmt_date(d);
                }
            }
            "text_key" => text = Some(v.clone()),
            _ => {}
        }
    }
    if let Some(key) = text {
        let inner: Vec<(&str, &str)> = args
            .iter()
            .filter(|(k, _)| matches!(k.as_str(), "a" | "b" | "ingredient" | "condition"))
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let s = tf(lang, &key, &inner);
        args.push(("text".into(), s));
    }
    let refs: Vec<(&str, &str)> = args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    tf(lang, &al.key, &refs)
}

fn a(
    kind: AlertKind,
    severity: Severity,
    id: String,
    key: &str,
    args: Vec<(&str, String)>,
) -> Alert {
    Alert {
        id,
        kind,
        severity,
        key: key.into(),
        args: args.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        item_id: None,
        person_id: None,
    }
}

fn fmt_num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x:.1}")
    }
}

/// Expiry and stock alerts for a cabinet (also used on a patient's copy).
pub fn pharmacy_alerts(p: &Pharmacy, today: NaiveDate, warn_days: u32) -> Vec<Alert> {
    let mut out = vec![];
    for it in &p.items {
        if let Some(exp) = it.expiry {
            if exp < today {
                let mut x = a(
                    AlertKind::Expired,
                    Severity::Critical,
                    format!("expired:{}:{}", it.id, exp),
                    "alert.expired",
                    vec![("name", it.name.clone()), ("date", exp.to_string())],
                );
                x.item_id = Some(it.id.clone());
                out.push(x);
            } else if exp <= today + Duration::days(warn_days as i64) {
                let days = (exp - today).num_days();
                let mut x = a(
                    AlertKind::ExpiresSoon,
                    Severity::Warning,
                    format!("soon:{}:{}", it.id, exp),
                    "alert.expires_soon",
                    vec![
                        ("name", it.name.clone()),
                        ("days", days.to_string()),
                        ("date", exp.to_string()),
                    ],
                );
                x.item_id = Some(it.id.clone());
                out.push(x);
            }
        }
        if let Some(th) = it.low_stock_threshold {
            if it.quantity <= 0.0 {
                let mut x = a(
                    AlertKind::OutOfStock,
                    Severity::Warning,
                    format!("out:{}", it.id),
                    "alert.out_of_stock",
                    vec![("name", it.name.clone())],
                );
                x.item_id = Some(it.id.clone());
                out.push(x);
            } else if it.quantity <= th {
                let mut x = a(
                    AlertKind::LowStock,
                    Severity::Info,
                    format!("low:{}:{}", it.id, fmt_num(it.quantity)),
                    "alert.low_stock",
                    vec![("name", it.name.clone()), ("qty", fmt_num(it.quantity))],
                );
                x.item_id = Some(it.id.clone());
                out.push(x);
            }
        }
    }
    out
}

/// Ingredients a regimen delivers (from the linked item or the name).
fn regimen_ingredients(p: &Pharmacy, r: &Regimen) -> Vec<String> {
    let k = kb();
    if let Some(item) = r.item_id.as_deref().and_then(|id| p.item(id)) {
        let mut v: Vec<String> = k
            .ingredients_of_item(item)
            .into_iter()
            .map(|i| i.id.clone())
            .collect();
        for i in &item.ingredients {
            let f = fold(i);
            if !f.is_empty() && !v.contains(&f) {
                v.push(f);
            }
        }
        return v;
    }
    let probe = crate::model::StockItem::new(r.medicine_name.clone(), NaiveDateTime::default());
    k.ingredients_of_item(&probe)
        .into_iter()
        .map(|i| i.id.clone())
        .collect()
}

/// Same active ingredient in two running regimens of the same person
/// (classic case: paracetamol from two different brands).
pub fn duplicate_alerts(p: &Pharmacy, regimens: &[Regimen], today: NaiveDate) -> Vec<Alert> {
    let mut by: HashMap<(String, String), Vec<&Regimen>> = HashMap::new();
    for r in regimens.iter().filter(|r| r.is_running(today)) {
        for ing in regimen_ingredients(p, r) {
            by.entry((r.person_id.clone(), ing)).or_default().push(r);
        }
    }
    let mut out = vec![];
    let mut keys: Vec<_> = by.into_iter().filter(|(_, v)| v.len() > 1).collect();
    keys.sort_by(|x, y| x.0.cmp(&y.0));
    for ((person, ing), regs) in keys {
        let names = regs
            .iter()
            .map(|r| r.medicine_name.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        let mut x = a(
            AlertKind::DuplicateIngredient,
            Severity::Critical,
            format!(
                "dup:{person}:{ing}:{}",
                regs.iter()
                    .map(|r| r.id.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            "alert.duplicate_ingredient",
            vec![("ingredient", ing.clone()), ("names", names)],
        );
        x.person_id = Some(person);
        out.push(x);
    }
    out
}

fn interaction_severity(s: interactions::Severity) -> Severity {
    match s {
        interactions::Severity::Contraindicated => Severity::Critical,
        interactions::Severity::Avoid | interactions::Severity::Duplicate => Severity::Warning,
        interactions::Severity::Caution => Severity::Info,
    }
}

/// Alerts that rely on the dosing and interaction data (see `dosing` and
/// `interactions`):
///
/// 1. two running treatments of one person interact, or a treatment conflicts with a
///    declared condition (pregnancy, kidney, liver...). Same-ingredient duplicates are
///    already covered by [`duplicate_alerts`];
/// 2. a child took more than the weight-based daily maximum in the last 24 h;
/// 3. a dose was taken before the minimum interval (last 24 h).
///
/// Alerts 2 and 3 exist only when the limits can be computed (recent weight, known
/// strength...); otherwise nothing is claimed.
pub fn clinical_alerts(v: &Vault, now: NaiveDateTime) -> Vec<Alert> {
    let today = now.date();
    let table = dosing::table();
    let mut out = vec![];

    for p in &v.people {
        for f in interactions::findings(v, &p.id, today, None, None) {
            if f.ingredient.is_some() {
                continue;
            }
            let condition = f.condition.clone();
            let id = match &condition {
                Some(c) => format!("cond:{}:{}:{c}", p.id, f.a_id),
                None => format!("ix:{}:{}:{}:{}", p.id, f.a_id, f.b_id, f.rule.unwrap_or(0)),
            };
            let key = if condition.is_some() {
                "alert.condition_risk"
            } else {
                "alert.interaction"
            };
            let mut x = a(
                AlertKind::Interaction,
                interaction_severity(f.severity),
                id,
                key,
                vec![
                    ("person", p.name.clone()),
                    ("a", f.a_label.clone()),
                    ("b", f.b_label.clone()),
                    ("text_key", f.text_key.clone()),
                    ("condition", condition.unwrap_or_default()),
                ],
            );
            x.person_id = Some(p.id.clone());
            out.push(x);
        }
    }

    let since = now - Duration::hours(24);
    for p in &v.people {
        // Ingredient -> the item taken last (its form decides the dosing entry).
        let mut recent: Vec<_> = v
            .intakes
            .iter()
            .filter(|i| {
                i.person_id == p.id
                    && i.status == IntakeStatus::Taken
                    && i.at > now - Duration::hours(48)
            })
            .collect();
        recent.sort_by_key(|i| i.at);
        let mut ingredients: std::collections::BTreeMap<String, &crate::model::StockItem> =
            Default::default();
        for i in recent {
            if let Some(item) = i.item_id.as_deref().and_then(|id| v.pharmacy.item(id)) {
                if let Some(ing) = dosing::item_ingredient_id(item) {
                    ingredients.insert(ing, item);
                }
            }
        }
        for (ing, item) in ingredients {
            let Ok(rule) = dosing::rule_for_item(item, table) else {
                continue;
            };
            let Ok(limits) = dosing::limits_at(p, rule, today) else {
                continue;
            };
            let doses = dosing::ingredient_intakes(v, &p.id, &ing, now - Duration::hours(48), now);
            if p.is_child(today) {
                let total: f64 = doses
                    .iter()
                    .filter(|(at, _)| *at > since)
                    .filter_map(|(_, mg)| *mg)
                    .sum();
                if let Some(max) = limits.max_mg_per_day.filter(|m| total > *m + 1e-9) {
                    let mut x = a(
                        AlertKind::DailyMaxWeightExceeded,
                        Severity::Critical,
                        format!("maxkg:{}:{}:{}", p.id, ing, today),
                        "alert.daily_max_weight",
                        vec![
                            ("person", p.name.clone()),
                            ("ingredient", ing.clone()),
                            ("taken", fmt_num(total)),
                            ("max", fmt_num(max)),
                            ("weight", fmt_num(limits.explanation.weight_kg)),
                        ],
                    );
                    x.person_id = Some(p.id.clone());
                    out.push(x);
                }
            }
            if let Some(min_h) = limits.interval_h_min {
                for w in doses.windows(2) {
                    let (prev, next) = (w[0].0, w[1].0);
                    let gap = (next - prev).num_minutes();
                    if next > since && (gap as f64) < min_h * 60.0 {
                        let mut x = a(
                            AlertKind::DoseTooSoon,
                            Severity::Warning,
                            format!("toosoon:{}:{}:{}", p.id, ing, next),
                            "alert.dose_too_soon",
                            vec![
                                ("person", p.name.clone()),
                                ("ingredient", ing.clone()),
                                ("time", next.format("%H:%M").to_string()),
                                ("since", dosing::duration_text(gap)),
                                ("min", fmt_num(min_h)),
                            ],
                        );
                        x.person_id = Some(p.id.clone());
                        out.push(x);
                    }
                }
            }
        }
    }
    out
}

pub fn vault_alerts(v: &Vault, now: NaiveDateTime) -> Vec<Alert> {
    let today = now.date();
    let mut out = pharmacy_alerts(&v.pharmacy, today, v.settings.expiry_warning_days);
    out.extend(duplicate_alerts(&v.pharmacy, &v.regimens, today));
    out.extend(clinical_alerts(v, now));

    // Maximum daily dose over a sliding 24 h window, per person.
    let since = now - Duration::hours(24);
    let k = kb();
    let mut units_per_item: HashMap<(String, String), f64> = HashMap::new();
    let mut mg_per_ingredient: HashMap<(String, String), f64> = HashMap::new();
    for i in v
        .intakes
        .iter()
        .filter(|i| i.status == IntakeStatus::Taken && i.at > since)
    {
        let Some(item) = i.item_id.as_deref().and_then(|id| v.pharmacy.item(id)) else {
            continue;
        };
        *units_per_item
            .entry((i.person_id.clone(), item.id.clone()))
            .or_default() += i.amount;
        if let Some(mg) = item.strength_mg {
            for ing in k.ingredients_of_item(item) {
                *mg_per_ingredient
                    .entry((i.person_id.clone(), ing.id.clone()))
                    .or_default() += mg * i.amount;
            }
        }
    }
    let mut upi: Vec<_> = units_per_item.into_iter().collect();
    upi.sort_by(|x, y| x.0.cmp(&y.0));
    for ((person, item_id), units) in upi {
        let item = v.pharmacy.item(&item_id).expect("present");
        if let Some(max) = item.max_units_per_day {
            if units > max + 1e-9 {
                let mut x = a(
                    AlertKind::DailyMaxExceeded,
                    Severity::Critical,
                    format!("max:{person}:{item_id}:{}", today),
                    "alert.daily_max_units",
                    vec![
                        ("name", item.name.clone()),
                        ("taken", fmt_num(units)),
                        ("max", fmt_num(max)),
                    ],
                );
                x.person_id = Some(person.clone());
                x.item_id = Some(item_id.clone());
                out.push(x);
            }
        }
    }
    let mut mpi: Vec<_> = mg_per_ingredient.into_iter().collect();
    mpi.sort_by(|x, y| x.0.cmp(&y.0));
    for ((person, ing), mg) in mpi {
        let adult = v
            .person(&person)
            .map(|p| !p.is_child(today))
            .unwrap_or(true);
        if let Some(max) = k.ingredient(&ing).and_then(|i| i.max_daily_mg_adult) {
            if adult && mg > max + 1e-9 {
                let mut x = a(
                    AlertKind::DailyMaxExceeded,
                    Severity::Critical,
                    format!("maxmg:{person}:{ing}:{}", today),
                    "alert.daily_max_mg",
                    vec![
                        ("ingredient", ing.clone()),
                        ("taken", fmt_num(mg)),
                        ("max", fmt_num(max)),
                    ],
                );
                x.person_id = Some(person);
                out.push(x);
            }
        }
    }

    // Missed doses today, regimens without stock.
    for d in doses_for_day(v, today) {
        if d.is_missed(now) {
            let mut x = a(
                AlertKind::MissedDose,
                Severity::Warning,
                format!("missed:{}:{}", d.regimen_id, d.at),
                "alert.missed_dose",
                vec![
                    ("name", d.medicine_name.clone()),
                    ("time", d.at.format("%H:%M").to_string()),
                ],
            );
            x.person_id = Some(d.person_id.clone());
            out.push(x);
        }
    }
    for r in v.regimens.iter().filter(|r| r.is_running(today)) {
        let empty = match r.item_id.as_deref().and_then(|id| v.pharmacy.item(id)) {
            Some(it) => it.quantity <= 0.0,
            None => false,
        };
        let soon = r
            .item_id
            .as_deref()
            .and_then(|id| days_of_stock_left(v, id, today))
            .is_some_and(|d| d < 3.0 && d > 0.0);
        if empty || soon {
            let mut x = a(
                AlertKind::RegimenWithoutStock,
                if empty {
                    Severity::Critical
                } else {
                    Severity::Warning
                },
                format!("regstock:{}:{}", r.id, if empty { "0" } else { "low" }),
                if empty {
                    "alert.regimen_no_stock"
                } else {
                    "alert.regimen_low_stock"
                },
                vec![("name", r.medicine_name.clone())],
            );
            x.person_id = Some(r.person_id.clone());
            x.item_id = r.item_id.clone();
            out.push(x);
        }
    }

    out.retain(|x| !v.dismissed_alerts.contains(&x.id));
    out.sort_by(|x, y| x.severity.cmp(&y.severity).then(x.key.cmp(&y.key)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::*;
    use crate::schedule::default_times;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 6, 10)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    }

    fn base() -> Vault {
        Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now())
    }

    #[test]
    fn expiry_and_stock() {
        let mut v = base();
        let mut a1 = StockItem::new("Old syrup", now());
        a1.expiry = NaiveDate::from_ymd_opt(2026, 6, 1);
        let mut a2 = StockItem::new("Soon cream", now());
        a2.expiry = NaiveDate::from_ymd_opt(2026, 6, 20);
        a2.quantity = 1.0;
        a2.low_stock_threshold = Some(2.0);
        v.pharmacy.items = vec![a1, a2];
        let al = vault_alerts(&v, now());
        let kinds: Vec<_> = al.iter().map(|x| x.kind).collect();
        assert!(kinds.contains(&AlertKind::Expired));
        assert!(kinds.contains(&AlertKind::ExpiresSoon));
        assert!(kinds.contains(&AlertKind::LowStock));
        assert_eq!(al[0].severity, Severity::Critical);
        // dismissing hides it
        v.dismissed_alerts.push(al[0].id.clone());
        assert_eq!(vault_alerts(&v, now()).len(), al.len() - 1);
    }

    #[test]
    fn paracetamol_from_two_brands_is_caught() {
        let mut v = base();
        let me = v.people[0].id.clone();
        let mut d = StockItem::new("Dafalgan 1 g", now());
        d.strength_mg = Some(1000.0);
        d.quantity = 20.0;
        let mut p = StockItem::new("Perdolan 500", now());
        p.strength_mg = Some(500.0);
        p.quantity = 20.0;
        let (did, pid) = (d.id.clone(), p.id.clone());
        v.pharmacy.items = vec![d, p];
        for (rid, item, name) in [("r1", &did, "Dafalgan 1 g"), ("r2", &pid, "Perdolan 500")] {
            v.regimens.push(Regimen {
                id: rid.into(),
                person_id: me.clone(),
                item_id: Some(item.clone()),
                medicine_name: name.into(),
                dose: 1.0,
                frequency: Frequency::Daily {
                    times: default_times(3),
                },
                start: now().date(),
                end: None,
                instructions: String::new(),
                prescribed_by: String::new(),
                active: true,
            });
        }
        let al = vault_alerts(&v, now());
        assert!(al
            .iter()
            .any(|x| x.kind == AlertKind::DuplicateIngredient
                && x.arg("ingredient") == "paracetamol"));
        // 3 g + 1 g in 24 h > 3 g
        for (h, item, amount) in [
            (1, &did, 1.0),
            (5, &did, 1.0),
            (9, &did, 1.0),
            (11, &pid, 2.0),
        ] {
            v.record_intake(Intake {
                id: String::new(),
                regimen_id: None,
                person_id: me.clone(),
                item_id: Some(item.clone()),
                scheduled: None,
                at: now() - Duration::hours(12) + Duration::hours(h),
                amount,
                status: IntakeStatus::Taken,
            });
        }
        let al = vault_alerts(&v, now());
        let mx = al
            .iter()
            .find(|x| x.key == "alert.daily_max_mg")
            .expect("max dose alert");
        assert_eq!(mx.arg("taken"), "4000");
    }

    // ── clinical alerts (interactions, weight-based maximum, minimum interval) ──

    fn item(name: &str, ing: &str, strength: &str, mg: Option<f64>, form: DosageForm) -> StockItem {
        let mut i = StockItem::new(name, now());
        i.ingredients = vec![ing.into()];
        i.strength = strength.into();
        i.strength_mg = mg;
        i.form = form;
        i.quantity = 100.0;
        i
    }

    fn regimen(person: &str, it: &StockItem) -> Regimen {
        Regimen {
            id: format!("r-{}", it.id),
            person_id: person.into(),
            item_id: Some(it.id.clone()),
            medicine_name: it.name.clone(),
            dose: 1.0,
            frequency: Frequency::AsNeeded {
                min_interval_hours: 6,
                max_per_day: 3,
            },
            start: now().date(),
            end: None,
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        }
    }

    fn take(v: &mut Vault, pid: &str, it: &StockItem, at: NaiveDateTime, amount: f64) {
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: None,
            person_id: pid.into(),
            item_id: Some(it.id.clone()),
            scheduled: None,
            at,
            amount,
            status: IntakeStatus::Taken,
        });
    }

    fn kid_vault() -> (Vault, String, StockItem) {
        let mut v = base();
        let mut kid = Person {
            id: "kid".into(),
            name: "Emma".into(),
            birth_date: NaiveDate::from_ymd_opt(2019, 3, 1),
            ..Default::default()
        };
        kid.record_weight(now().date(), 20.0);
        v.people.push(kid);
        let syrup = item(
            "Paracetamol sirop",
            "paracetamol",
            "120 mg/5 ml",
            None,
            DosageForm::Syrup,
        );
        v.pharmacy.items.push(syrup.clone());
        (v, "kid".into(), syrup)
    }

    #[test]
    fn interaction_between_two_active_regimens_maps_severity() {
        let mut v = base();
        let me = v.people[0].id.clone();
        let ibu = item(
            "Nurofen",
            "ibuprofen",
            "400 mg",
            Some(400.0),
            DosageForm::Tablet,
        );
        let warf = item(
            "Marevan",
            "warfarine",
            "5 mg",
            Some(5.0),
            DosageForm::Tablet,
        );
        v.regimens = vec![regimen(&me, &ibu), regimen(&me, &warf)];
        v.pharmacy.items = vec![ibu, warf];
        let al = vault_alerts(&v, now());
        let ix: Vec<_> = al
            .iter()
            .filter(|x| x.kind == AlertKind::Interaction)
            .collect();
        assert_eq!(ix.len(), 1, "{al:?}");
        // "avoid" -> warning
        assert_eq!(ix[0].severity, Severity::Warning);
        assert_eq!(ix[0].key, "alert.interaction");
        assert_eq!(ix[0].arg("text_key"), "ia.nsaid_vka");
        assert_eq!(ix[0].arg("person"), "Léa");
        assert_eq!(ix[0].person_id.as_deref(), Some(me.as_str()));
        // dismissing hides it
        let id = ix[0].id.clone();
        v.dismissed_alerts.push(id);
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::Interaction));
    }

    #[test]
    fn interaction_severity_mapping() {
        assert_eq!(
            interaction_severity(interactions::Severity::Contraindicated),
            Severity::Critical
        );
        assert_eq!(
            interaction_severity(interactions::Severity::Avoid),
            Severity::Warning
        );
        assert_eq!(
            interaction_severity(interactions::Severity::Duplicate),
            Severity::Warning
        );
        assert_eq!(
            interaction_severity(interactions::Severity::Caution),
            Severity::Info
        );
    }

    #[test]
    fn caution_interaction_is_info_and_same_ingredient_is_not_repeated() {
        let mut v = base();
        let me = v.people[0].id.clone();
        let asa = item(
            "Plavix 75",
            "clopidogrel",
            "75 mg",
            Some(75.0),
            DosageForm::Tablet,
        );
        let ibu = item(
            "Advil",
            "ibuprofen",
            "200 mg",
            Some(200.0),
            DosageForm::Tablet,
        );
        v.regimens = vec![regimen(&me, &asa), regimen(&me, &ibu)];
        v.pharmacy.items = vec![asa, ibu];
        let al = vault_alerts(&v, now());
        let ix = al
            .iter()
            .find(|x| x.kind == AlertKind::Interaction)
            .expect("interaction");
        assert_eq!(ix.severity, Severity::Info);
        // paracetamol twice: only the existing duplicate alert, not an interaction alert
        let mut v = base();
        let me = v.people[0].id.clone();
        let a1 = item(
            "Dafalgan",
            "paracetamol",
            "500 mg",
            Some(500.0),
            DosageForm::Tablet,
        );
        let a2 = item(
            "Perdolan",
            "paracetamol",
            "500 mg",
            Some(500.0),
            DosageForm::Tablet,
        );
        v.regimens = vec![regimen(&me, &a1), regimen(&me, &a2)];
        v.pharmacy.items = vec![a1, a2];
        let al = vault_alerts(&v, now());
        assert!(al.iter().any(|x| x.kind == AlertKind::DuplicateIngredient));
        assert!(!al.iter().any(|x| x.kind == AlertKind::Interaction));
    }

    #[test]
    fn pregnancy_with_nsaid_is_critical() {
        let mut v = base();
        let me = v.people[0].id.clone();
        v.people[0].pregnant = true;
        let ibu = item(
            "Nurofen",
            "ibuprofen",
            "400 mg",
            Some(400.0),
            DosageForm::Tablet,
        );
        v.regimens = vec![regimen(&me, &ibu)];
        v.pharmacy.items = vec![ibu];
        let al = vault_alerts(&v, now());
        let x = al
            .iter()
            .find(|x| x.key == "alert.condition_risk")
            .expect("condition alert");
        assert_eq!(x.severity, Severity::Critical);
        assert_eq!(x.arg("condition"), "pregnancy_t3");
    }

    #[test]
    fn child_over_weight_based_maximum() {
        let (mut v, kid, syrup) = kid_vault();
        // Max 60 mg/kg = 1200 mg = 50 ml of 24 mg/ml. 12 ml at 08, 14, 20 and 02 = 48 ml: fine.
        for h in [22, 16, 10, 4] {
            take(&mut v, &kid, &syrup, now() - Duration::hours(h), 12.0);
        }
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DailyMaxWeightExceeded));
        // a fifth dose makes 60 ml
        take(&mut v, &kid, &syrup, now() - Duration::minutes(30), 12.0);
        let al = vault_alerts(&v, now());
        let x = al
            .iter()
            .find(|x| x.kind == AlertKind::DailyMaxWeightExceeded)
            .expect("weight-based max alert");
        assert_eq!(x.severity, Severity::Critical);
        assert_eq!(x.arg("taken"), "1440");
        assert_eq!(x.arg("max"), "1200");
        assert_eq!(x.arg("weight"), "20");
        assert_eq!(x.arg("person"), "Emma");
    }

    #[test]
    fn exactly_the_maximum_is_not_exceeded_and_old_doses_do_not_count() {
        let (mut v, kid, syrup) = kid_vault();
        // 4 x 12.5 ml = 1200 mg exactly
        for h in [0, 6, 12, 18] {
            take(
                &mut v,
                &kid,
                &syrup,
                now() - Duration::hours(23) + Duration::hours(h),
                12.5,
            );
        }
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DailyMaxWeightExceeded));
        // a dose older than 24 h is not summed
        take(&mut v, &kid, &syrup, now() - Duration::hours(25), 12.5);
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DailyMaxWeightExceeded));
    }

    #[test]
    fn child_alert_needs_a_recent_weight() {
        let (mut v, kid, syrup) = kid_vault();
        v.people[1].weights[0].date = now().date() - Duration::days(200);
        for h in [1, 3, 5, 7, 9] {
            take(
                &mut v,
                &kid,
                &syrup,
                now() - Duration::hours(12) + Duration::hours(h),
                12.5,
            );
        }
        // weight too old: nothing is claimed (and the adult mg alert skips children)
        let al = vault_alerts(&v, now());
        assert!(!al
            .iter()
            .any(|x| x.kind == AlertKind::DailyMaxWeightExceeded));
        assert!(!al.iter().any(|x| x.kind == AlertKind::DoseTooSoon));
    }

    #[test]
    fn dose_given_too_soon() {
        let (mut v, kid, syrup) = kid_vault();
        take(&mut v, &kid, &syrup, now() - Duration::hours(10), 10.0);
        take(
            &mut v,
            &kid,
            &syrup,
            now() - Duration::hours(5) - Duration::minutes(1),
            10.0,
        );
        // 4 h 59 apart (min 6 h)
        let al = vault_alerts(&v, now());
        let x = al
            .iter()
            .find(|x| x.kind == AlertKind::DoseTooSoon)
            .expect("too soon");
        assert_eq!(x.severity, Severity::Warning);
        assert_eq!(x.arg("since"), "4 h 59");
        assert_eq!(x.arg("min"), "6");
        assert_eq!(x.arg("time"), "06:59");
        // exactly 6 h apart: no alert
        let (mut v, kid, syrup) = kid_vault();
        take(&mut v, &kid, &syrup, now() - Duration::hours(10), 10.0);
        take(&mut v, &kid, &syrup, now() - Duration::hours(4), 10.0);
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DoseTooSoon));
    }

    #[test]
    fn old_too_soon_pairs_are_not_raised_again() {
        let (mut v, kid, syrup) = kid_vault();
        take(&mut v, &kid, &syrup, now() - Duration::hours(40), 10.0);
        take(&mut v, &kid, &syrup, now() - Duration::hours(38), 10.0);
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DoseTooSoon));
    }

    #[test]
    fn adult_too_soon_needs_a_weight_and_other_ingredients_are_independent() {
        let mut v = base();
        let me = v.people[0].id.clone();
        let para = item(
            "Dafalgan",
            "paracetamol",
            "500 mg",
            Some(500.0),
            DosageForm::Tablet,
        );
        let ibu = item(
            "Nurofen",
            "ibuprofen",
            "400 mg",
            Some(400.0),
            DosageForm::Tablet,
        );
        v.pharmacy.items = vec![para.clone(), ibu.clone()];
        take(&mut v, &me, &para, now() - Duration::hours(3), 1.0);
        take(&mut v, &me, &ibu, now() - Duration::hours(2), 1.0);
        // no weight: nothing claimed
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DoseTooSoon));
        v.people[0].birth_date = NaiveDate::from_ymd_opt(1988, 1, 1);
        v.people[0].record_weight(now().date(), 70.0);
        // different ingredients: still fine
        assert!(!vault_alerts(&v, now())
            .iter()
            .any(|x| x.kind == AlertKind::DoseTooSoon));
        take(&mut v, &me, &para, now() - Duration::hours(1), 1.0);
        let al = vault_alerts(&v, now());
        let x = al
            .iter()
            .find(|x| x.kind == AlertKind::DoseTooSoon)
            .expect("too soon");
        assert_eq!(x.arg("ingredient"), "paracetamol");
    }

    #[test]
    fn clinical_alert_texts_exist_in_every_language() {
        for k in [
            "alert.interaction",
            "alert.condition_risk",
            "alert.daily_max_weight",
            "alert.dose_too_soon",
        ] {
            for l in Lang::ALL {
                assert_ne!(crate::t(l, k), k, "{} {k}", l.code());
            }
        }
    }
}
