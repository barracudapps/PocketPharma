//! Intake history: the log grouped for display, with the interval since the previous
//! dose and flags (late, too soon, over the maximum), and its CSV export.
//!
//! Flags compare the log with the same limits the dose calculation uses
//! ([`crate::dosing`]); they only appear when those limits can be computed for the
//! person on the day of the intake.

use chrono::{Duration, NaiveDateTime};
use std::collections::HashMap;

use crate::dosing::{self, DosingTable};
use crate::i18n::{t, Lang};
use crate::kb::kb;
use crate::model::{Intake, IntakeStatus, Vault};
use crate::schedule::MISSED_AFTER_MINUTES;
use crate::text::fold;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flag {
    /// Taken more than 2 h after the scheduled time.
    Late,
    /// Less than the minimum interval after the previous dose of the same medicine.
    TooSoon,
    /// The last 24 h, this dose included, exceed the maximum.
    OverMax,
}

impl Flag {
    pub fn key(self) -> &'static str {
        match self {
            Flag::Late => "hist.flag_late",
            Flag::TooSoon => "hist.flag_too_soon",
            Flag::OverMax => "hist.flag_over_max",
        }
    }
    fn code(self) -> &'static str {
        match self {
            Flag::Late => "late",
            Flag::TooSoon => "too_soon",
            Flag::OverMax => "over_max",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Filter {
    pub person_id: Option<String>,
    pub item_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub intake: Intake,
    pub person_name: String,
    pub medicine_name: String,
    /// Locale key of the unit ("unit.tablet"...), when the item is still in the cabinet.
    pub unit_key: Option<&'static str>,
    /// Minutes since the previous taken dose of the same medicine and person.
    pub since_previous_min: Option<i64>,
    pub flags: Vec<Flag>,
}

/// What identifies "the same medicine" for intervals: its single ingredient, else the
/// item, else the folded name.
fn substance_key(v: &Vault, i: &Intake, name: &str) -> String {
    let item = i.item_id.as_deref().and_then(|id| v.pharmacy.item(id));
    if let Some(ing) = item.and_then(dosing::item_ingredient_id) {
        return format!("ing:{ing}");
    }
    match &i.item_id {
        Some(id) => format!("item:{id}"),
        None => format!("name:{}", fold(name)),
    }
}

/// History entries, newest first, with flags computed on the whole log (so a filter does
/// not hide the previous dose that makes one too soon).
pub fn entries(v: &Vault, filter: &Filter, table: &DosingTable) -> Vec<Entry> {
    // Names first.
    let name_of = |i: &Intake| -> String {
        i.regimen_id
            .as_deref()
            .and_then(|rid| v.regimens.iter().find(|r| r.id == rid))
            .map(|r| r.medicine_name.clone())
            .or_else(|| {
                i.item_id
                    .as_deref()
                    .and_then(|id| v.pharmacy.item(id))
                    .map(|it| it.name.clone())
            })
            .unwrap_or_default()
    };
    let mut all: Vec<(Intake, String, String)> = v
        .intakes
        .iter()
        .map(|i| {
            let n = name_of(i);
            let key = substance_key(v, i, &n);
            (i.clone(), n, key)
        })
        .collect();
    all.sort_by_key(|(i, _, _)| i.at);

    // Previous taken dose per (person, substance), ascending pass.
    let mut last: HashMap<(String, String), NaiveDateTime> = HashMap::new();
    // Taken intakes of the last 24 h per (person, substance): (at, mg, units, item id).
    type Recent = Vec<(NaiveDateTime, Option<f64>, f64)>;
    let mut window: HashMap<(String, String), Recent> = HashMap::new();
    let mut out: Vec<Entry> = vec![];
    for (i, name, key) in all {
        let person = v.person(&i.person_id);
        let item = i.item_id.as_deref().and_then(|id| v.pharmacy.item(id));
        let mut flags = vec![];
        let mut since = None;
        if i.status == IntakeStatus::Taken {
            let k = (i.person_id.clone(), key.clone());
            since = last.get(&k).map(|p| (i.at - *p).num_minutes());
            // Late
            if i.scheduled
                .is_some_and(|s| (i.at - s).num_minutes() > MISSED_AFTER_MINUTES)
            {
                flags.push(Flag::Late);
            }
            // Limits that apply on the day of the intake.
            let limits = person.zip(item).and_then(|(p, it)| {
                let rule = dosing::rule_for_item(it, table).ok()?;
                dosing::limits_at(p, rule, i.at.date()).ok()
            });
            let regimen_interval = i
                .regimen_id
                .as_deref()
                .and_then(|rid| v.regimens.iter().find(|r| r.id == rid))
                .and_then(|r| match r.frequency {
                    crate::model::Frequency::AsNeeded {
                        min_interval_hours, ..
                    } if min_interval_hours > 0 => Some(min_interval_hours as f64),
                    _ => None,
                });
            let interval = limits
                .as_ref()
                .and_then(|l| l.interval_h_min)
                .or(regimen_interval);
            if let (Some(min_h), Some(s)) = (interval, since) {
                if (s as f64) < min_h * 60.0 {
                    flags.push(Flag::TooSoon);
                }
            }
            // Over the daily maximum (24 h window ending at this intake).
            let w = window.entry(k.clone()).or_default();
            w.retain(|(at, _, _)| *at > i.at - Duration::hours(24));
            let mg = item.and_then(|it| dosing::unit_strength(it).ok().map(|(s, _)| s * i.amount));
            w.push((i.at, mg, i.amount));
            let units: f64 = w.iter().map(|x| x.2).sum();
            let mg_total: Option<f64> = w.iter().map(|x| x.1).sum();
            let mut over = false;
            if let (Some(max), Some(total)) =
                (limits.as_ref().and_then(|l| l.max_mg_per_day), mg_total)
            {
                over |= total > max + 1e-9;
            }
            if let Some(max) = item.and_then(|it| it.max_units_per_day) {
                over |= units > max + 1e-9;
            }
            // Adults (or unknown age): the knowledge base's adult maximum, as the alerts do.
            let adult = person.is_none_or(|p| !p.is_child(i.at.date()));
            if adult && limits.is_none() {
                if let (Some(it), Some(total)) = (item, mg_total) {
                    over |= kb()
                        .ingredients_of_item(it)
                        .iter()
                        .filter_map(|ing| ing.max_daily_mg_adult)
                        .any(|max| total > max + 1e-9);
                }
            }
            if over {
                flags.push(Flag::OverMax);
            }
            last.insert(k, i.at);
        }
        if let Some(p) = &filter.person_id {
            if &i.person_id != p {
                continue;
            }
        }
        if let Some(it) = &filter.item_id {
            if i.item_id.as_ref() != Some(it) {
                continue;
            }
        }
        out.push(Entry {
            person_name: person.map(|p| p.name.clone()).unwrap_or_default(),
            medicine_name: name,
            unit_key: item.map(|it| it.form.unit_key()),
            since_previous_min: since,
            flags,
            intake: i,
        });
    }
    out.reverse();
    out
}

/// CSV of the entries (RFC 4180: quotes doubled, CRLF line ends), in the user's language.
pub fn csv(entries: &[Entry], lang: Lang) -> String {
    fn cell(s: &str) -> String {
        // A leading = + - @ could be read as a formula by a spreadsheet.
        let guarded = if s.starts_with(['=', '+', '-', '@']) {
            format!("'{s}")
        } else {
            s.to_string()
        };
        if guarded.contains([',', '"', '\n', '\r', ';']) {
            format!("\"{}\"", guarded.replace('"', "\"\""))
        } else {
            guarded
        }
    }
    let mut s = String::from(
        "date,time,person,medicine,amount,unit,status,scheduled,minutes_since_previous,flags\r\n",
    );
    for e in entries {
        let i = &e.intake;
        let unit = e.unit_key.map(|k| t(lang, k)).unwrap_or("");
        let row = [
            i.at.format("%Y-%m-%d").to_string(),
            i.at.format("%H:%M").to_string(),
            cell(&e.person_name),
            cell(&e.medicine_name),
            if (i.amount - i.amount.round()).abs() < 1e-9 {
                format!("{}", i.amount.round() as i64)
            } else {
                format!("{:.2}", i.amount)
            },
            cell(unit),
            match i.status {
                IntakeStatus::Taken => "taken".to_string(),
                IntakeStatus::Skipped => "skipped".to_string(),
            },
            i.scheduled
                .map(|s| s.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_default(),
            e.since_previous_min
                .map(|m| m.to_string())
                .unwrap_or_default(),
            e.flags
                .iter()
                .map(|f| f.code())
                .collect::<Vec<_>>()
                .join(" "),
        ];
        s.push_str(&row.join(","));
        s.push_str("\r\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use chrono::NaiveDate;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 10).unwrap()
    }
    fn at(h: u32, m: u32) -> NaiveDateTime {
        today().and_hms_opt(h, m, 0).unwrap()
    }

    fn setup() -> (Vault, String, String) {
        let mut v = Vault::new(ProfileKind::Personal, "Parent", Lang::En, at(0, 0));
        let mut kid = Person {
            id: "kid".into(),
            name: "Emma".into(),
            birth_date: NaiveDate::from_ymd_opt(2019, 1, 1),
            ..Default::default()
        };
        kid.record_weight(today(), 20.0);
        v.people.push(kid);
        let mut syrup = StockItem::new("Paracetamol sirop", at(0, 0));
        syrup.ingredients = vec!["paracetamol".into()];
        syrup.strength = "120 mg/5 ml".into();
        syrup.form = DosageForm::Syrup;
        let iid = syrup.id.clone();
        v.pharmacy.items.push(syrup);
        (v, "kid".into(), iid)
    }

    fn take(
        v: &mut Vault,
        pid: &str,
        iid: &str,
        when: NaiveDateTime,
        amount: f64,
        sched: Option<NaiveDateTime>,
    ) {
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: None,
            person_id: pid.into(),
            item_id: Some(iid.into()),
            scheduled: sched,
            at: when,
            amount,
            status: IntakeStatus::Taken,
        });
    }

    #[test]
    fn interval_and_too_soon_flag() {
        let (mut v, pid, iid) = setup();
        take(&mut v, &pid, &iid, at(8, 0), 10.0, None);
        take(&mut v, &pid, &iid, at(11, 30), 10.0, None); // 3 h 30: too soon (6 h)
        take(&mut v, &pid, &iid, at(18, 0), 10.0, None); // 6 h 30: fine
        let e = entries(&v, &Filter::default(), dosing::table());
        assert_eq!(e.len(), 3);
        // newest first
        assert_eq!(e[0].intake.at, at(18, 0));
        assert_eq!(e[0].since_previous_min, Some(390));
        assert!(e[0].flags.is_empty());
        assert_eq!(e[1].since_previous_min, Some(210));
        assert_eq!(e[1].flags, vec![Flag::TooSoon]);
        assert_eq!(e[2].since_previous_min, None);
        assert!(e[2].flags.is_empty());
        assert_eq!(e[2].person_name, "Emma");
        assert_eq!(e[2].medicine_name, "Paracetamol sirop");
        assert_eq!(e[2].unit_key, Some("unit.ml"));
    }

    #[test]
    fn exactly_the_minimum_interval_is_not_too_soon() {
        let (mut v, pid, iid) = setup();
        take(&mut v, &pid, &iid, at(8, 0), 10.0, None);
        take(&mut v, &pid, &iid, at(14, 0), 10.0, None);
        let e = entries(&v, &Filter::default(), dosing::table());
        assert!(e.iter().all(|x| x.flags.is_empty()));
    }

    #[test]
    fn late_flag_uses_the_two_hour_rule() {
        let (mut v, pid, iid) = setup();
        take(&mut v, &pid, &iid, at(10, 0), 10.0, Some(at(8, 0))); // exactly 120 min: not late
        take(&mut v, &pid, &iid, at(20, 1), 10.0, Some(at(18, 0))); // 121 min: late
        let e = entries(&v, &Filter::default(), dosing::table());
        assert_eq!(e[0].flags, vec![Flag::Late]);
        assert!(e[1].flags.is_empty());
    }

    #[test]
    fn over_max_flag_for_a_child() {
        let (mut v, pid, iid) = setup();
        // max 1200 mg/day = 50 ml. 5 doses of 12 ml = 60 ml, 6 h apart is impossible in a day,
        // so use 4 h gaps (also too soon) to isolate the flag.
        for (h, _) in [(0u32, 0), (4, 0), (8, 0), (12, 0), (16, 0)] {
            take(&mut v, &pid, &iid, at(h, 0), 12.0, None);
        }
        let e = entries(&v, &Filter::default(), dosing::table());
        // oldest first order: 12*4 = 48 ml ok; the fifth makes 60 ml > 50 ml
        assert!(e[0].flags.contains(&Flag::OverMax), "{:?}", e[0].flags);
        assert!(!e[1].flags.contains(&Flag::OverMax));
    }

    #[test]
    fn user_max_units_flag() {
        let (mut v, pid, iid) = setup();
        v.pharmacy.items[0].max_units_per_day = Some(20.0);
        take(&mut v, &pid, &iid, at(6, 0), 10.0, None);
        take(&mut v, &pid, &iid, at(12, 30), 10.0, None);
        take(&mut v, &pid, &iid, at(19, 0), 5.0, None);
        let e = entries(&v, &Filter::default(), dosing::table());
        assert!(e[0].flags.contains(&Flag::OverMax));
        assert!(!e[1].flags.contains(&Flag::OverMax));
    }

    #[test]
    fn adult_without_weight_uses_kb_maximum() {
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::En, at(0, 0));
        let pid = v.people[0].id.clone();
        let mut it = StockItem::new("Doliprane 1000", at(0, 0));
        it.ingredients = vec!["paracetamol".into()];
        it.strength_mg = Some(1000.0);
        let iid = it.id.clone();
        v.pharmacy.items.push(it);
        for h in [6, 10, 14, 18] {
            take(&mut v, &pid, &iid, at(h, 0), 1.0, None);
        }
        let e = entries(&v, &Filter::default(), dosing::table());
        // 4 g > 3 g on the 4th (no weight: the knowledge-base maximum applies)
        assert!(e[0].flags.contains(&Flag::OverMax));
        assert!(!e[1].flags.contains(&Flag::OverMax));
    }

    #[test]
    fn filters_do_not_hide_the_previous_dose() {
        let (mut v, pid, iid) = setup();
        v.people.push(Person {
            id: "other".into(),
            name: "Tom".into(),
            ..Default::default()
        });
        take(&mut v, &pid, &iid, at(8, 0), 10.0, None);
        take(&mut v, "other", &iid, at(9, 0), 10.0, None);
        take(&mut v, &pid, &iid, at(10, 0), 10.0, None);
        let f = Filter {
            person_id: Some(pid.clone()),
            item_id: None,
        };
        let e = entries(&v, &f, dosing::table());
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].flags, vec![Flag::TooSoon]); // 2 h after the first
        let f = Filter {
            person_id: None,
            item_id: Some("nope".into()),
        };
        assert!(entries(&v, &f, dosing::table()).is_empty());
        let f = Filter {
            person_id: None,
            item_id: Some(iid),
        };
        assert_eq!(entries(&v, &f, dosing::table()).len(), 3);
    }

    #[test]
    fn skipped_doses_are_listed_but_not_counted() {
        let (mut v, pid, iid) = setup();
        take(&mut v, &pid, &iid, at(8, 0), 10.0, None);
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: None,
            person_id: pid.clone(),
            item_id: Some(iid.clone()),
            scheduled: None,
            at: at(9, 0),
            amount: 10.0,
            status: IntakeStatus::Skipped,
        });
        take(&mut v, &pid, &iid, at(14, 0), 10.0, None);
        let e = entries(&v, &Filter::default(), dosing::table());
        assert_eq!(e.len(), 3);
        assert_eq!(e[1].intake.status, IntakeStatus::Skipped);
        assert_eq!(e[1].since_previous_min, None);
        assert!(e[0].flags.is_empty()); // 6 h after the taken dose
        assert_eq!(e[0].since_previous_min, Some(360));
    }

    #[test]
    fn regimen_minimum_interval_is_used_without_a_computed_one() {
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::En, at(0, 0));
        let pid = v.people[0].id.clone();
        let mut it = StockItem::new("Vitamin", at(0, 0));
        it.ingredients = vec!["vitamin c".into()];
        let iid = it.id.clone();
        v.pharmacy.items.push(it);
        v.regimens.push(Regimen {
            id: "r".into(),
            person_id: pid.clone(),
            item_id: Some(iid.clone()),
            medicine_name: "Vitamin".into(),
            dose: 1.0,
            frequency: Frequency::AsNeeded {
                min_interval_hours: 4,
                max_per_day: 3,
            },
            start: today(),
            end: None,
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        });
        for (h, m) in [(8, 0), (11, 0)] {
            v.record_intake(Intake {
                id: String::new(),
                regimen_id: Some("r".into()),
                person_id: pid.clone(),
                item_id: Some(iid.clone()),
                scheduled: None,
                at: at(h, m),
                amount: 1.0,
                status: IntakeStatus::Taken,
            });
        }
        let e = entries(&v, &Filter::default(), dosing::table());
        assert_eq!(e[0].flags, vec![Flag::TooSoon]);
        assert_eq!(e[0].medicine_name, "Vitamin");
    }

    #[test]
    fn csv_escapes_and_guards() {
        let (mut v, pid, iid) = setup();
        v.people[1].name = "=Emma, \"the\" kid".into();
        take(&mut v, &pid, &iid, at(8, 0), 2.5, Some(at(7, 30)));
        let e = entries(&v, &Filter::default(), dosing::table());
        let c = csv(&e, Lang::En);
        let lines: Vec<&str> = c.split("\r\n").collect();
        assert_eq!(
            lines[0],
            "date,time,person,medicine,amount,unit,status,scheduled,minutes_since_previous,flags"
        );
        assert_eq!(
            lines[1],
            "2026-06-10,08:00,\"'=Emma, \"\"the\"\" kid\",Paracetamol sirop,2.50,ml,taken,2026-06-10 07:30,,"
        );
        assert!(c.ends_with("\r\n"));
        // empty
        assert_eq!(csv(&[], Lang::En).lines().count(), 1);
    }

    #[test]
    fn flag_keys_exist_in_all_locales() {
        for f in [Flag::Late, Flag::TooSoon, Flag::OverMax] {
            for l in Lang::ALL {
                assert_ne!(t(l, f.key()), f.key());
            }
        }
    }
}
