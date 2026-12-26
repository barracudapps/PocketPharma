//! Dose scheduling: which doses are due today, which were missed, and the
//! upcoming reminders to hand to the OS notification scheduler.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde::{Deserialize, Serialize};

use crate::model::{Frequency, IntakeStatus, Regimen, Vault};

/// A scheduled dose is "missed" this long after its time without an answer.
pub const MISSED_AFTER_MINUTES: i64 = 120;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DueDose {
    pub regimen_id: String,
    pub person_id: String,
    pub item_id: Option<String>,
    pub medicine_name: String,
    pub dose: f64,
    pub at: NaiveDateTime,
    pub answered: Option<(String, IntakeStatus)>,
}

impl DueDose {
    pub fn is_missed(&self, now: NaiveDateTime) -> bool {
        self.answered.is_none() && now > self.at + Duration::minutes(MISSED_AFTER_MINUTES)
    }
}

pub fn t(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).expect("valid time")
}

/// Sensible default clock times for "N times a day".
pub fn default_times(times_per_day: u32) -> Vec<NaiveTime> {
    match times_per_day {
        0 => vec![],
        1 => vec![t(8, 0)],
        2 => vec![t(8, 0), t(20, 0)],
        3 => vec![t(8, 0), t(13, 0), t(20, 0)],
        4 => vec![t(8, 0), t(12, 0), t(16, 0), t(20, 0)],
        n => {
            // Spread evenly between 07:00 and 22:00.
            let span = 15 * 60;
            (0..n)
                .map(|i| {
                    let m = 7 * 60 + span * i / (n - 1);
                    t(m / 60, m % 60)
                })
                .collect()
        }
    }
}

/// Clock times at which a regimen fires on `day` (empty for as-needed).
pub fn times_on(r: &Regimen, day: NaiveDate) -> Vec<NaiveTime> {
    if !r.is_running(day) {
        return vec![];
    }
    let mut v = match &r.frequency {
        Frequency::Daily { times } => times.clone(),
        Frequency::Weekly { weekdays, times } => {
            let wd = day.weekday().number_from_monday() as u8;
            if weekdays.contains(&wd) {
                times.clone()
            } else {
                vec![]
            }
        }
        Frequency::EveryHours { hours, start_time } => {
            let h = (*hours).clamp(1, 24);
            let mut out = vec![];
            let mut m = start_time.hour() * 60 + start_time.minute();
            while m < 24 * 60 {
                out.push(t(m / 60, m % 60));
                m += h * 60;
            }
            out
        }
        Frequency::AsNeeded { .. } => vec![],
    };
    v.sort();
    v.dedup();
    v
}

/// All scheduled doses of `day`, with the intake that answered each one.
pub fn doses_for_day(v: &Vault, day: NaiveDate) -> Vec<DueDose> {
    let mut out = vec![];
    for r in &v.regimens {
        for time in times_on(r, day) {
            let at = day.and_time(time);
            let answered = v
                .intakes
                .iter()
                .find(|i| i.regimen_id.as_deref() == Some(&r.id) && i.scheduled == Some(at))
                .map(|i| (i.id.clone(), i.status));
            out.push(DueDose {
                regimen_id: r.id.clone(),
                person_id: r.person_id.clone(),
                item_id: r.item_id.clone(),
                medicine_name: r.medicine_name.clone(),
                dose: r.dose,
                at,
                answered,
            });
        }
    }
    out.sort_by(|a, b| a.at.cmp(&b.at).then(a.medicine_name.cmp(&b.medicine_name)));
    out
}

/// Can an as-needed dose be taken now? Returns Err(next allowed time) or Err(None) when the daily cap is reached.
pub fn as_needed_allowed(
    v: &Vault,
    r: &Regimen,
    now: NaiveDateTime,
) -> Result<(), Option<NaiveDateTime>> {
    let Frequency::AsNeeded {
        min_interval_hours,
        max_per_day,
    } = r.frequency
    else {
        return Ok(());
    };
    let since = now - Duration::hours(24);
    let mut taken: Vec<NaiveDateTime> = v
        .intakes
        .iter()
        .filter(|i| {
            i.regimen_id.as_deref() == Some(&r.id)
                && i.status == IntakeStatus::Taken
                && i.at > since
        })
        .map(|i| i.at)
        .collect();
    taken.sort();
    if max_per_day > 0 && taken.len() as u32 >= max_per_day {
        return Err(taken.first().map(|f| *f + Duration::hours(24)));
    }
    if let Some(last) = taken.last() {
        let next = *last + Duration::hours(min_interval_hours as i64);
        if next > now {
            return Err(Some(next));
        }
    }
    Ok(())
}

/// A reminder to schedule with the OS (mobile) or the in-app timer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reminder {
    /// Stable 31-bit id (Android notification ids are i32).
    pub id: i32,
    pub at: NaiveDateTime,
    pub person_id: String,
    pub regimen_id: String,
    pub medicine_name: String,
    pub dose: f64,
}

fn stable_id(s: &str) -> i32 {
    // FNV-1a, folded to a positive i32.
    let mut h: u32 = 0x811c9dc5;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    (h & 0x7fff_ffff) as i32
}

/// Unanswered doses between `now` and `now + hours`.
pub fn upcoming_reminders(v: &Vault, now: NaiveDateTime, hours: i64) -> Vec<Reminder> {
    let end = now + Duration::hours(hours);
    let mut day = now.date();
    let mut out = vec![];
    while day <= end.date() {
        for d in doses_for_day(v, day) {
            if d.at >= now && d.at <= end && d.answered.is_none() {
                out.push(Reminder {
                    id: stable_id(&format!("{}@{}", d.regimen_id, d.at)),
                    at: d.at,
                    person_id: d.person_id,
                    regimen_id: d.regimen_id,
                    medicine_name: d.medicine_name,
                    dose: d.dose,
                });
            }
        }
        day = day.succ_opt().expect("date overflow");
    }
    out
}

/// Days of stock left for an item given the running regimens (None if not consumed regularly).
pub fn days_of_stock_left(v: &Vault, item_id: &str, today: NaiveDate) -> Option<f64> {
    let item = v.pharmacy.item(item_id)?;
    let per_day: f64 = v
        .regimens
        .iter()
        .filter(|r| r.item_id.as_deref() == Some(item_id) && r.is_running(today))
        .map(|r| r.dose * times_on(r, today).len() as f64)
        .sum();
    (per_day > 0.0).then_some(item.quantity / per_day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::*;

    fn dt(d: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 3, d)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    fn vault_with(freq: Frequency) -> Vault {
        let now = dt(1, 7, 0);
        let mut v = Vault::new(ProfileKind::Personal, "Ana", Lang::Fr, now);
        let mut item = StockItem::new("Paracetamol 500", now);
        item.quantity = 20.0;
        let item_id = item.id.clone();
        v.pharmacy.items.push(item);
        let pid = v.people[0].id.clone();
        v.regimens.push(Regimen {
            id: "r1".into(),
            person_id: pid,
            item_id: Some(item_id),
            medicine_name: "Paracetamol 500".into(),
            dose: 1.0,
            frequency: freq,
            start: now.date(),
            end: Some(now.date() + Duration::days(4)),
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        });
        v
    }

    #[test]
    fn default_times_spread() {
        assert_eq!(default_times(3), vec![t(8, 0), t(13, 0), t(20, 0)]);
        let six = default_times(6);
        assert_eq!(six.len(), 6);
        assert_eq!(six[0], t(7, 0));
        assert_eq!(six[5], t(22, 0));
    }

    #[test]
    fn daily_doses_answer_and_missed() {
        let mut v = vault_with(Frequency::Daily {
            times: default_times(3),
        });
        let doses = doses_for_day(&v, dt(1, 0, 0).date());
        assert_eq!(doses.len(), 3);
        assert!(doses[0].is_missed(dt(1, 10, 30)));
        let item_id = doses[0].item_id.clone();
        v.record_intake(Intake {
            id: String::new(),
            regimen_id: Some("r1".into()),
            person_id: doses[0].person_id.clone(),
            item_id,
            scheduled: Some(doses[0].at),
            at: dt(1, 8, 5),
            amount: 1.0,
            status: IntakeStatus::Taken,
        });
        let doses = doses_for_day(&v, dt(1, 0, 0).date());
        assert!(doses[0].answered.is_some());
        assert_eq!(v.pharmacy.items[0].quantity, 19.0);
        let left = days_of_stock_left(&v, &v.pharmacy.items[0].id, dt(1, 0, 0).date()).unwrap();
        assert!((left - 19.0 / 3.0).abs() < 1e-9);
        // after end date: nothing
        assert!(doses_for_day(&v, dt(9, 0, 0).date()).is_empty());
    }

    #[test]
    fn every_hours_and_weekly() {
        let v = vault_with(Frequency::EveryHours {
            hours: 8,
            start_time: t(6, 0),
        });
        let d = doses_for_day(&v, dt(2, 0, 0).date());
        assert_eq!(
            d.iter().map(|x| x.at.time()).collect::<Vec<_>>(),
            vec![t(6, 0), t(14, 0), t(22, 0)]
        );
        // 2026-03-02 is a Monday
        let w = vault_with(Frequency::Weekly {
            weekdays: vec![1],
            times: vec![t(9, 0)],
        });
        assert_eq!(doses_for_day(&w, dt(2, 0, 0).date()).len(), 1);
        assert_eq!(doses_for_day(&w, dt(3, 0, 0).date()).len(), 0);
    }

    #[test]
    fn as_needed_interval_and_cap() {
        let mut v = vault_with(Frequency::AsNeeded {
            min_interval_hours: 6,
            max_per_day: 2,
        });
        let r = v.regimens[0].clone();
        assert!(as_needed_allowed(&v, &r, dt(1, 8, 0)).is_ok());
        for h in [8, 14] {
            v.record_intake(Intake {
                id: String::new(),
                regimen_id: Some("r1".into()),
                person_id: r.person_id.clone(),
                item_id: r.item_id.clone(),
                scheduled: None,
                at: dt(1, h, 0),
                amount: 1.0,
                status: IntakeStatus::Taken,
            });
        }
        assert_eq!(
            as_needed_allowed(&v, &r, dt(1, 16, 0)),
            Err(Some(dt(2, 8, 0)))
        );
    }

    #[test]
    fn reminders_window() {
        let v = vault_with(Frequency::Daily {
            times: default_times(2),
        });
        let r = upcoming_reminders(&v, dt(1, 9, 0), 24);
        assert_eq!(r.len(), 2); // 20:00 today, 08:00 tomorrow
        assert!(r.iter().all(|x| x.id >= 0));
        assert_ne!(r[0].id, r[1].id);
    }
}
