//! Treatments: list of regimens grouped by person, and the quick-add form.

use chrono::{Duration, NaiveDate, NaiveTime};
use leptos::prelude::*;
use pp_core::model::{new_id, Frequency, Intake, IntakeStatus, Regimen, StockItem};
use pp_core::schedule::default_times;

use crate::components::{parse_f64, Confirm, Empty, Icon, PageHeader, TextArea, TextField, Toggle};
use crate::pages::clinical::{Checks, TreatmentChecks};
use crate::pages::people::Avatar;
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf, Page};

const DATE_FMT: &str = "%Y-%m-%d";
const TIME_FMT: &str = "%H:%M";

fn fmt_time(t: NaiveTime) -> String {
    t.format(TIME_FMT).to_string()
}

fn join_times(times: &[NaiveTime]) -> String {
    times
        .iter()
        .map(|t| fmt_time(*t))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Human-readable frequency, e.g. "3× a day 08:00 · 13:00 · 20:00". Reactive (uses `tr`).
pub fn frequency_text(f: &Frequency) -> String {
    match f {
        Frequency::Daily { times } => {
            format!(
                "{} {}",
                trf("treat.times_per_day", &[("n", &times.len().to_string())]),
                join_times(times)
            )
        }
        Frequency::Weekly { weekdays, times } => {
            let mut days = weekdays.clone();
            days.sort_unstable();
            let names: Vec<String> = days
                .iter()
                .map(|d| tr(&format!("treat.weekday_{d}")))
                .collect();
            format!("{} {}", names.join(", "), join_times(times))
        }
        Frequency::EveryHours { hours, .. } => {
            trf("treat.every_n_hours", &[("n", &hours.to_string())])
        }
        Frequency::AsNeeded {
            min_interval_hours,
            max_per_day,
        } => trf(
            "treat.as_needed_text",
            &[
                ("max", &max_per_day.to_string()),
                ("hours", &min_interval_hours.to_string()),
            ],
        ),
    }
}

/// Status key and badge class of a regimen.
fn status(active: bool, end: Option<NaiveDate>, today: NaiveDate) -> (&'static str, &'static str) {
    if end.is_some_and(|e| e < today) {
        ("treat.finished", "badge")
    } else if !active {
        ("treat.paused", "badge badge-warn")
    } else {
        ("treat.active", "badge badge-ok")
    }
}

// ───────────────────────────── list page ─────────────────────────────

#[component]
pub fn TreatmentsPage() -> impl IntoView {
    let st = state();
    let del_open = RwSignal::new(false);
    let del_id = RwSignal::new(String::new());

    let groups = move || {
        st.vault.with(|v| {
            let Some(v) = v else { return vec![] };
            v.people
                .iter()
                .filter_map(|p| {
                    let regs: Vec<Regimen> = v
                        .regimens
                        .iter()
                        .filter(|r| r.person_id == p.id)
                        .cloned()
                        .collect();
                    (!regs.is_empty()).then(|| (p.clone(), regs))
                })
                .collect::<Vec<_>>()
        })
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(|| tr("nav.treatments"))>
                <button class="icon-btn" type="button" aria-label=move || tr("treat.new")
                    on:click=move |_| st.go(Page::TreatmentEdit { id: None, item: None })>
                    <Icon name="plus"/>
                </button>
            </PageHeader>
            {move || {
                let g = groups();
                if g.is_empty() {
                    return view! { <Empty text=Signal::derive(|| tr("treat.empty")) icon="pill"/> }.into_any();
                }
                g.into_iter().map(|(p, regs)| view! {
                    <section class="section">
                        <h2 class="section-title row gap">
                            <Avatar name=p.name.clone() color=p.color.clone()/>
                            <span>{p.name.clone()}</span>
                        </h2>
                        <ul class="list">
                            {regs.into_iter().map(|r| view! { <RegimenCard r=r del_open=del_open del_id=del_id/> }).collect_view()}
                        </ul>
                    </section>
                }).collect_view().into_any()
            }}
            <Confirm open=del_open
                message=Signal::derive(|| tr("treat.delete_confirm"))
                confirm_label=Signal::derive(|| tr("common.delete"))
                danger=true
                on_confirm=move || {
                    let id = del_id.get_untracked();
                    st.mutate(move |v| v.regimens.retain(|r| r.id != id));
                    st.toast(tr_now("common.saved"));
                }/>
        </div>
    }
}

#[component]
fn RegimenCard(r: Regimen, del_open: RwSignal<bool>, del_id: RwSignal<String>) -> impl IntoView {
    let st = state();
    let (unit_key, history): (Option<&'static str>, Vec<Intake>) = st.vault.with_untracked(|v| {
        let Some(v) = v else { return (None, vec![]) };
        let unit = r
            .item_id
            .as_deref()
            .and_then(|i| v.pharmacy.item(i))
            .map(|i| i.form.unit_key());
        let mut h: Vec<Intake> = v
            .intakes
            .iter()
            .filter(|i| i.regimen_id.as_deref() == Some(&r.id))
            .cloned()
            .collect();
        h.sort_by_key(|a| std::cmp::Reverse(a.at));
        h.truncate(10);
        (unit, h)
    });
    let (active, end, start) = (r.active, r.end, r.start);
    let freq = r.frequency.clone();
    let dose = r.dose;
    let id = r.id.clone();
    let (id_edit, id_pause, id_del) = (id.clone(), id.clone(), id);
    let prescribed = r.prescribed_by.clone();

    view! {
        <li class="list-item card">
            <div class="row between gap">
                <strong>{r.medicine_name.clone()}</strong>
                <span class=move || status(active, end, now().date()).1>{move || tr(status(active, end, now().date()).0)}</span>
            </div>
            <p>
                {move || {
                    st.tick.track();
                    trf("treat.summary", &[
                        ("dose", &fmt_num(dose)),
                        ("unit", unit_key.map(tr).unwrap_or_default().as_str()),
                        ("freq", &frequency_text(&freq)),
                    ])
                }}
            </p>
            <p class="muted small">
                {move || {
                    let to = end.map(fmt_date).unwrap_or_else(|| tr("treat.ongoing"));
                    format!("{} – {}", fmt_date(start), to)
                }}
            </p>
            {(!prescribed.is_empty()).then(|| view! {
                <p class="muted small">{move || format!("{}: {}", tr("field.prescribed_by"), prescribed)}</p>
            })}
            <div class="row gap wrap">
                <button class="btn btn-small" type="button"
                    on:click=move |_| st.go(Page::TreatmentEdit { id: Some(id_edit.clone()), item: None })>
                    {move || tr("common.edit")}
                </button>
                <button class="btn btn-small" type="button" on:click=move |_| {
                    let id = id_pause.clone();
                    st.mutate(move |v| if let Some(r) = v.regimens.iter_mut().find(|r| r.id == id) { r.active = !r.active });
                }>
                    {move || tr(if active { "treat.pause" } else { "treat.resume" })}
                </button>
                <button class="btn btn-small btn-danger" type="button" on:click=move |_| {
                    del_id.set(id_del.clone());
                    del_open.set(true);
                }>
                    {move || tr("common.delete")}
                </button>
            </div>
            <details>
                <summary>{move || tr("treat.history")}</summary>
                {if history.is_empty() {
                    view! { <p class="muted small">{move || tr("treat.history_empty")}</p> }.into_any()
                } else {
                    view! {
                        <ul class="list">
                            {history.into_iter().map(|i| {
                                let taken = i.status == IntakeStatus::Taken;
                                view! {
                                    <li class="row between small">
                                        <span>{fmt_date(i.at.date())}" "{i.at.format(TIME_FMT).to_string()}</span>
                                        <span class=if taken { "badge badge-ok" } else { "badge" }>
                                            {move || tr(if taken { "home.taken" } else { "home.skipped" })}
                                        </span>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }}
            </details>
        </li>
    }
}

// ───────────────────────────── edit page ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Daily,
    Weekly,
    Hours,
    Needed,
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, DATE_FMT).ok()
}

fn parse_times(raw: &[String]) -> Vec<NaiveTime> {
    let mut v: Vec<NaiveTime> = raw
        .iter()
        .filter_map(|s| NaiveTime::parse_from_str(s, TIME_FMT).ok())
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Editable list of `<input type="time">` with add / remove.
#[component]
fn TimeList(times: RwSignal<Vec<String>>) -> impl IntoView {
    view! {
        <div class="field">
            <span>{move || tr("field.times")}</span>
            <For each=move || 0..times.with(|t| t.len()) key=|i| *i let:i>
                <div class="row gap">
                    <input type="time" aria-label=move || format!("{} {}", tr("field.times"), i + 1)
                        prop:value=move || times.with(|t| t.get(i).cloned().unwrap_or_default())
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            times.update(|t| if let Some(x) = t.get_mut(i) { *x = v });
                        }/>
                    <button class="icon-btn" type="button" aria-label=move || tr("common.delete")
                        on:click=move |_| times.update(|t| { if i < t.len() { t.remove(i); } })>
                        <Icon name="x"/>
                    </button>
                </div>
            </For>
            <div>
                <button class="btn btn-small" type="button" on:click=move |_| times.update(|t| {
                    let next = t.last().and_then(|s| NaiveTime::parse_from_str(s, TIME_FMT).ok())
                        .map(|x| x + Duration::hours(4)).unwrap_or_else(|| pp_core::schedule::t(8, 0));
                    t.push(fmt_time(next));
                })>
                    <Icon name="plus" size=16/>" "{move || tr("treat.add_time")}
                </button>
            </div>
        </div>
    }
}

#[component]
pub fn TreatmentEditPage(id: Option<String>, item: Option<String>) -> impl IntoView {
    let st = state();
    let is_edit = id.is_some();
    let today = now().date();
    let existing: Option<Regimen> = id.as_ref().and_then(|id| {
        st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| v.regimens.iter().find(|r| &r.id == id).cloned())
        })
    });
    let items = StoredValue::new(st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| v.pharmacy.items.clone())
            .unwrap_or_default()
    }));
    let (self_person, only_person) = st.vault.with_untracked(|v| {
        let v = v.as_ref();
        (
            v.and_then(|v| v.people.iter().find(|p| p.is_self).map(|p| p.id.clone())),
            v.and_then(|v| (v.people.len() == 1).then(|| v.people[0].id.clone())),
        )
    });

    // ── initial values ──
    let init_item = existing
        .as_ref()
        .and_then(|r| r.item_id.clone())
        .or(item.clone());
    let init_item = init_item.filter(|i| items.with_value(|l| l.iter().any(|x| &x.id == i)));
    let free0 = existing
        .as_ref()
        .is_some_and(|r| r.item_id.is_none() && !r.medicine_name.is_empty());
    let person = RwSignal::new(
        existing
            .as_ref()
            .map(|r| r.person_id.clone())
            .or(self_person)
            .or(only_person)
            .unwrap_or_default(),
    );
    let free = RwSignal::new(free0);
    let item_id = RwSignal::new(init_item.unwrap_or_default());
    let free_name = RwSignal::new(if free0 {
        existing
            .as_ref()
            .map(|r| r.medicine_name.clone())
            .unwrap_or_default()
    } else {
        String::new()
    });
    let search = RwSignal::new(String::new());
    let dose = RwSignal::new(
        existing
            .as_ref()
            .map(|r| fmt_num(r.dose))
            .unwrap_or_else(|| "1".into()),
    );

    let (kind0, times0, days0, hours0, start_t0, min0, max0) =
        match existing.as_ref().map(|r| &r.frequency) {
            Some(Frequency::Daily { times }) => {
                (Kind::Daily, times.clone(), vec![], 8, "08:00".into(), 6, 4)
            }
            Some(Frequency::Weekly { weekdays, times }) => (
                Kind::Weekly,
                times.clone(),
                weekdays.clone(),
                8,
                "08:00".into(),
                6,
                4,
            ),
            Some(Frequency::EveryHours { hours, start_time }) => (
                Kind::Hours,
                vec![],
                vec![],
                *hours,
                fmt_time(*start_time),
                6,
                4,
            ),
            Some(Frequency::AsNeeded {
                min_interval_hours,
                max_per_day,
            }) => (
                Kind::Needed,
                vec![],
                vec![],
                8,
                "08:00".into(),
                *min_interval_hours,
                *max_per_day,
            ),
            None => (
                Kind::Daily,
                default_times(1),
                vec![],
                8,
                "08:00".into(),
                6,
                4,
            ),
        };
    let kind = RwSignal::new(kind0);
    let times = RwSignal::new(times0.iter().map(|t| fmt_time(*t)).collect::<Vec<_>>());
    let weekdays = RwSignal::new(days0);
    let hours = RwSignal::new(hours0);
    let start_time = RwSignal::new(start_t0);
    let min_int = RwSignal::new(min0.to_string());
    let max_day = RwSignal::new(max0.to_string());

    let start = RwSignal::new(
        existing
            .as_ref()
            .map(|r| r.start)
            .unwrap_or(today)
            .format(DATE_FMT)
            .to_string(),
    );
    let end = RwSignal::new(
        existing
            .as_ref()
            .and_then(|r| r.end)
            .map(|e| e.format(DATE_FMT).to_string())
            .unwrap_or_default(),
    );
    let days = RwSignal::new(
        existing
            .as_ref()
            .and_then(|r| {
                r.end
                    .map(|e| ((e - r.start).num_days() + 1).max(1).to_string())
            })
            .unwrap_or_default(),
    );
    let instructions = RwSignal::new(
        existing
            .as_ref()
            .map(|r| r.instructions.clone())
            .unwrap_or_default(),
    );
    let prescribed = RwSignal::new(
        existing
            .as_ref()
            .map(|r| r.prescribed_by.clone())
            .unwrap_or_default(),
    );
    let error = RwSignal::new(None::<String>);
    let contacts: Vec<String> = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| v.contacts.iter().map(|c| c.name.clone()).collect())
            .unwrap_or_default()
    });

    // ── duration helpers (end = start + days − 1) ──
    let recompute_end = move || {
        let s = parse_date(&start.get_untracked());
        let d = days
            .get_untracked()
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|d| *d > 0);
        end.set(match (s, d) {
            (Some(s), Some(d)) => (s + Duration::days(d - 1)).format(DATE_FMT).to_string(),
            _ => String::new(),
        });
    };
    let set_days = move |d: String| {
        days.set(d);
        recompute_end();
    };

    // ── derived ──
    let people = move || {
        st.vault
            .with(|v| v.as_ref().map(|v| v.people.clone()).unwrap_or_default())
    };
    let unit = move || {
        if free.get() {
            return String::new();
        }
        let id = item_id.get();
        items
            .with_value(|l| l.iter().find(|i| i.id == id).map(|i| tr(i.form.unit_key())))
            .unwrap_or_default()
    };
    let is_child = move || {
        st.vault.with(|v| {
            v.as_ref()
                .and_then(|v| v.person(&person.get()))
                .is_some_and(|p| p.is_child(today))
        })
    };
    let matches = move || {
        let q = pp_core::text::fold(search.get().trim());
        items.with_value(|l| {
            l.iter()
                .filter(|i| q.is_empty() || i.search_text().contains(&q))
                .take(8)
                .cloned()
                .collect::<Vec<StockItem>>()
        })
    };

    let edit_id = StoredValue::new(id.clone());
    // Frequency from the form (tracked for the live checks, untracked when saving).
    let build_freq = move |track: bool| -> Result<Frequency, &'static str> {
        fn rd<T: Clone + Send + Sync + 'static>(s: RwSignal<T>, track: bool) -> T {
            if track {
                s.get()
            } else {
                s.get_untracked()
            }
        }
        match rd(kind, track) {
            Kind::Daily | Kind::Weekly => {
                let ts = parse_times(&rd(times, track));
                if ts.is_empty() {
                    return Err("treat.err_times");
                }
                if rd(kind, track) == Kind::Daily {
                    Ok(Frequency::Daily { times: ts })
                } else {
                    let mut wd = rd(weekdays, track);
                    if wd.is_empty() {
                        return Err("treat.err_days");
                    }
                    wd.sort_unstable();
                    Ok(Frequency::Weekly {
                        weekdays: wd,
                        times: ts,
                    })
                }
            }
            Kind::Hours => Ok(Frequency::EveryHours {
                hours: rd(hours, track),
                start_time: NaiveTime::parse_from_str(&rd(start_time, track), TIME_FMT)
                    .unwrap_or_else(|_| pp_core::schedule::t(8, 0)),
            }),
            Kind::Needed => Ok(Frequency::AsNeeded {
                min_interval_hours: rd(min_int, track).trim().parse().unwrap_or(0),
                max_per_day: rd(max_day, track).trim().parse().unwrap_or(0),
            }),
        }
    };
    // Interactions and dose check against the computed range (warn, never block).
    let checks = Memo::new(move |_| {
        let pid = person.get();
        let is_free = free.get();
        let iid = item_id.get();
        let fname = free_name.get();
        let d = parse_f64(&dose.get());
        let f = build_freq(true).ok();
        let it = if is_free {
            None
        } else {
            items.with_value(|l| l.iter().find(|i| i.id == iid).cloned())
        };
        Checks::compute(
            &pid,
            it.as_ref(),
            if is_free { &fname } else { "" },
            d,
            f.as_ref(),
            edit_id.get_value().as_deref(),
            now().date(),
        )
    });
    let confirm_open = RwSignal::new(false);
    let do_save = move || {
        let fail = |key: &str| error.set(Some(tr_now(key)));
        let pid = person.get_untracked();
        if pid.is_empty() {
            return fail("treat.err_person");
        }
        let (name, linked) = if free.get_untracked() {
            (free_name.get_untracked().trim().to_string(), None)
        } else {
            let iid = item_id.get_untracked();
            let n = items
                .with_value(|l| l.iter().find(|i| i.id == iid).map(|i| i.name.clone()))
                .unwrap_or_default();
            (n, Some(iid))
        };
        if name.is_empty() {
            return fail("treat.err_medicine");
        }
        let Some(d) = parse_f64(&dose.get_untracked()).filter(|d| *d > 0.0) else {
            return fail("treat.err_dose");
        };
        let frequency = match build_freq(false) {
            Ok(f) => f,
            Err(key) => return fail(key),
        };
        let Some(start_d) = parse_date(&start.get_untracked()) else {
            return fail("treat.err_dates");
        };
        let end_d = parse_date(&end.get_untracked());
        if end_d.is_some_and(|e| e < start_d) {
            return fail("treat.err_dates");
        }
        let existing_id = edit_id.get_value();
        st.mutate(move |v| {
            let mut reg = Regimen {
                id: existing_id.clone().unwrap_or_else(new_id),
                person_id: pid,
                item_id: linked,
                medicine_name: name,
                dose: d,
                frequency,
                start: start_d,
                end: end_d,
                instructions: instructions.get_untracked().trim().to_string(),
                prescribed_by: prescribed.get_untracked().trim().to_string(),
                active: true,
            };
            match v
                .regimens
                .iter_mut()
                .find(|r| Some(&r.id) == existing_id.as_ref())
            {
                Some(old) => {
                    reg.active = old.active;
                    *old = reg;
                }
                None => v.regimens.push(reg),
            }
        });
        st.toast(tr_now("common.saved"));
        st.replace(Page::Treatments);
    };
    // A "do not use / do not combine" finding needs an explicit confirmation.
    let save = move || {
        if checks.get_untracked().contraindicated() {
            confirm_open.set(true);
        } else {
            do_save();
        }
    };

    let kind_chip = move |k: Kind, key: &'static str| {
        view! {
            <button type="button" class="chip" class:on=move || kind.get() == k aria-pressed=move || (kind.get() == k).to_string()
                on:click=move |_| kind.set(k)>{move || tr(key)}</button>
        }
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr(if is_edit { "treat.edit" } else { "treat.new" })) back=true/>
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); save(); }>
                // person
                <div class="field">
                    <span id="tr-person">{move || tr("field.person")}</span>
                    <div class="row gap wrap" role="group" aria-labelledby="tr-person">
                        {move || people().into_iter().map(|p| {
                            let pid = p.id.clone();
                            let pid2 = pid.clone();
                            view! {
                                <button type="button" class="chip" class:on=move || person.get() == pid aria-pressed=move || (person.get() == pid2).to_string()
                                    on:click={ let pid = p.id.clone(); move |_| person.set(pid.clone()) }>
                                    <Avatar name=p.name.clone() color=p.color.clone()/>" "{p.name.clone()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <button type="button" class="btn btn-small btn-ghost" on:click=move |_| st.go(Page::People)>{move || tr("people.add")}</button>
                </div>
                <Show when=is_child>
                    <p class="disclaimer">{move || tr("people.child_hint")}</p>
                </Show>

                // medicine
                <Toggle label=Signal::derive(|| tr("field.medicine_free")) value=free/>
                {move || if free.get() {
                    view! { <TextField label=Signal::derive(|| tr("field.medicine")) value=free_name required=true/> }.into_any()
                } else {
                    view! {
                        <div class="field">
                            <TextField label=Signal::derive(|| tr("field.medicine")) value=search kind="search" hint=Signal::derive(|| tr("common.search"))/>
                            <ul class="list">
                                {move || matches().into_iter().map(|i| {
                                    let iid = i.id.clone();
                                    let iid2 = iid.clone();
                                    let qty = trf("treat.stock_left", &[("qty", &fmt_num(i.quantity)), ("unit", &tr(i.form.unit_key()))]);
                                    let label = if i.strength.is_empty() || pp_core::text::fold(&i.name).contains(&pp_core::text::fold(&i.strength)) { i.name.clone() } else { format!("{} {}", i.name, i.strength) };
                                    view! {
                                        <li class="list-item">
                                            <button type="button" class="list-btn" class:on=move || item_id.get() == iid
                                                aria-pressed=move || (item_id.get() == iid2).to_string()
                                                on:click={ let iid = i.id.clone(); move |_| item_id.set(iid.clone()) }>
                                                <strong>{label}</strong>" "<span class="muted small">{qty}</span>
                                            </button>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        </div>
                    }.into_any()
                }}

                // dose
                <div class="field">
                    <label for="tr-dose">{move || tr("field.dose")}</label>
                    <div class="row gap">
                        <input id="tr-dose" type="text" inputmode="decimal" required prop:value=move || dose.get()
                            on:input=move |ev| dose.set(event_target_value(&ev))/>
                        <span>{unit}</span>
                    </div>
                </div>

                // frequency
                <div class="field">
                    <span id="tr-freq">{move || tr("field.frequency")}</span>
                    <div class="seg" role="group" aria-labelledby="tr-freq">
                        {kind_chip(Kind::Daily, "treat.freq_daily")}
                        {kind_chip(Kind::Weekly, "treat.freq_weekly")}
                        {kind_chip(Kind::Hours, "treat.freq_every_hours")}
                        {kind_chip(Kind::Needed, "treat.freq_as_needed")}
                    </div>
                </div>
                {move || match kind.get() {
                    Kind::Daily => view! {
                        <div class="row gap wrap" role="group" aria-label=tr("treat.quick_title")>
                            {[1u32, 2, 3, 4, 6].into_iter().map(|n| view! {
                                <button type="button" class="chip"
                                    class:on=move || times.with(|t| *t == default_times(n).iter().map(|x| fmt_time(*x)).collect::<Vec<_>>())
                                    on:click=move |_| times.set(default_times(n).iter().map(|x| fmt_time(*x)).collect())>
                                    {format!("{n}×")}
                                </button>
                            }).collect_view()}
                        </div>
                        <TimeList times=times/>
                    }.into_any(),
                    Kind::Weekly => view! {
                        <div class="row gap wrap" role="group" aria-label=tr("treat.weekdays")>
                            {(1u8..=7).map(|d| view! {
                                <button type="button" class="chip" class:on=move || weekdays.with(|w| w.contains(&d))
                                    aria-pressed=move || weekdays.with(|w| w.contains(&d)).to_string()
                                    on:click=move |_| weekdays.update(|w| if let Some(p) = w.iter().position(|x| *x == d) { w.remove(p); } else { w.push(d); })>
                                    {move || tr(&format!("treat.weekday_{d}"))}
                                </button>
                            }).collect_view()}
                        </div>
                        <TimeList times=times/>
                    }.into_any(),
                    Kind::Hours => view! {
                        <div class="grid-2">
                            <div class="field">
                                <label for="tr-hours">{move || tr("treat.freq_every_hours")}</label>
                                <select id="tr-hours" on:change=move |ev| hours.set(event_target_value(&ev).parse().unwrap_or(8))>
                                    {[4u32, 6, 8, 12, 24].into_iter().map(|h| view! {
                                        <option value=h.to_string() selected=move || hours.get() == h>{move || trf("treat.every_n_hours", &[("n", &h.to_string())])}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                            <div class="field">
                                <label for="tr-start-time">{move || tr("treat.first_dose")}</label>
                                <input id="tr-start-time" type="time" prop:value=move || start_time.get()
                                    on:change=move |ev| start_time.set(event_target_value(&ev))/>
                            </div>
                        </div>
                    }.into_any(),
                    Kind::Needed => view! {
                        <div class="grid-2">
                            <TextField label=Signal::derive(|| tr("treat.min_interval")) value=min_int kind="number" inputmode="numeric"/>
                            <TextField label=Signal::derive(|| tr("treat.max_per_day")) value=max_day kind="number" inputmode="numeric"/>
                        </div>
                    }.into_any(),
                }}

                <TreatmentChecks checks=checks/>

                // period
                <div class="field">
                    <label for="tr-start">{move || tr("field.start")}</label>
                    <input id="tr-start" type="date" required prop:value=move || start.get() on:input=move |ev| {
                        start.set(event_target_value(&ev));
                        if !days.with_untracked(|d| d.is_empty()) { recompute_end(); }
                    }/>
                </div>
                <div class="field">
                    <span id="tr-dur">{move || tr("treat.duration")}</span>
                    <div class="row gap wrap" role="group" aria-labelledby="tr-dur">
                        {[5u32, 7, 10].into_iter().map(|n| view! {
                            <button type="button" class="chip" class:on=move || days.get() == n.to_string()
                                aria-pressed=move || (days.get() == n.to_string()).to_string()
                                on:click=move |_| set_days(n.to_string())>
                                {move || trf("treat.days_short", &[("n", &n.to_string())])}
                            </button>
                        }).collect_view()}
                        <button type="button" class="chip" class:on=move || days.with(|d| d.is_empty()) && end.with(|e| e.is_empty())
                            aria-pressed=move || (days.with(|d| d.is_empty()) && end.with(|e| e.is_empty())).to_string()
                            on:click=move |_| { days.set(String::new()); end.set(String::new()); }>
                            {move || tr("treat.ongoing")}
                        </button>
                    </div>
                </div>
                <div class="grid-2">
                    <div class="field">
                        <label for="tr-days">{move || tr("field.duration_days")}</label>
                        <input id="tr-days" type="number" min="1" inputmode="numeric" prop:value=move || days.get()
                            on:input=move |ev| set_days(event_target_value(&ev))/>
                    </div>
                    <div class="field">
                        <label for="tr-end">{move || tr("field.end")}</label>
                        <input id="tr-end" type="date" prop:value=move || end.get() on:input=move |ev| {
                            let v = event_target_value(&ev);
                            end.set(v.clone());
                            let n = match (parse_date(&start.get_untracked()), parse_date(&v)) {
                                (Some(s), Some(e)) if e >= s => ((e - s).num_days() + 1).to_string(),
                                _ => String::new(),
                            };
                            days.set(n);
                        }/>
                    </div>
                </div>

                <TextArea label=Signal::derive(|| tr("field.instructions")) value=instructions/>
                <div class="field">
                    <label for="tr-presc">{move || tr("field.prescribed_by")}</label>
                    <input id="tr-presc" type="text" list="tr-contacts" autocomplete="off" prop:value=move || prescribed.get()
                        on:input=move |ev| prescribed.set(event_target_value(&ev))/>
                    <datalist id="tr-contacts">
                        {contacts.into_iter().map(|c| view! { <option value=c></option> }).collect_view()}
                    </datalist>
                </div>

                {move || error.get().map(|e| view! { <p class="emergency" role="alert">{e}</p> })}
                <button class="btn btn-primary btn-block" type="submit">{move || tr("common.save")}</button>
            </form>
            <Confirm open=confirm_open danger=true
                message=Signal::derive(|| tr("tc.confirm_msg"))
                confirm_label=Signal::derive(|| tr("tc.confirm_yes"))
                on_confirm=move || do_save()/>
        </div>
    }
}
