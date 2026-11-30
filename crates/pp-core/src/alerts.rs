//! Alerts are *computed*, never stored: expiry, stock, maximum daily dose,
//! duplicate active ingredient, missed doses.

use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde::Serialize;
use std::collections::HashMap;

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

pub fn vault_alerts(v: &Vault, now: NaiveDateTime) -> Vec<Alert> {
    let today = now.date();
    let mut out = pharmacy_alerts(&v.pharmacy, today, v.settings.expiry_warning_days);
    out.extend(duplicate_alerts(&v.pharmacy, &v.regimens, today));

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
}
