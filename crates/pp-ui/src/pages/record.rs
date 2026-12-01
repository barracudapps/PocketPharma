//! Medical record of one household member: dated weights (with a small trend), height,
//! sex, pregnancy and breastfeeding, kidney and liver function, vaccinations, doctors.
//!
//! Dose calculations and warnings read these values (`pp_core::dosing`,
//! `pp_core::interactions`); nothing here leaves the device.

use chrono::NaiveDate;
use leptos::prelude::*;
use pp_core::dosing::{ADULT_WEIGHT_MAX_MONTHS, CHILD_WEIGHT_MAX_MONTHS};
use pp_core::model::{new_id, CareContact, Impairment, Measurement, Person, Sex, Vaccination};

use crate::bridge;
use crate::components::{parse_f64, Icon, PageHeader, TextField};
use crate::pages::people::Avatar;
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf, Page};

const DATE_FMT: &str = "%Y-%m-%d";

/// Inline SVG polyline of the weight history (oldest to newest). Decorative: the
/// accessible label states the first and last values.
fn sparkline(points: &[Measurement]) -> String {
    const W: f64 = 240.0;
    const H: f64 = 56.0;
    const PAD: f64 = 6.0;
    let (t0, t1) = (
        points.first().map(|m| m.date).unwrap(),
        points.last().map(|m| m.date).unwrap(),
    );
    let span = ((t1 - t0).num_days() as f64).max(1.0);
    let (lo, hi) = points.iter().fold((f64::MAX, f64::MIN), |(lo, hi), m| {
        (lo.min(m.value), hi.max(m.value))
    });
    let range = (hi - lo).max(0.5);
    let xy: Vec<(f64, f64)> = points
        .iter()
        .map(|m| {
            let x = PAD + (m.date - t0).num_days() as f64 / span * (W - 2.0 * PAD);
            let y = H - PAD - (m.value - lo) / range * (H - 2.0 * PAD);
            (x, y)
        })
        .collect();
    let line = xy
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let dots: String = xy
        .iter()
        .map(|(x, y)| format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="3" fill="currentColor"/>"#))
        .collect();
    format!(
        r#"<polyline points="{line}" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>{dots}"#
    )
}

fn impairment_select(
    id: &'static str,
    label_key: &'static str,
    current: Impairment,
    on_change: impl Fn(Impairment) + 'static + Copy,
) -> impl IntoView {
    view! {
        <div class="field">
            <label for=id>{move || tr(label_key)}</label>
            <select id=id on:change=move |ev| {
                let v = event_target_value(&ev);
                if let Some(i) = Impairment::ALL.iter().find(|i| i.key() == v) { on_change(*i); }
            }>
                {Impairment::ALL.iter().map(|i| {
                    let (k, i) = (i.key(), *i);
                    view! { <option value=k selected=move || i == current>{move || tr(k)}</option> }
                }).collect_view()}
            </select>
        </div>
    }
}

#[component]
pub fn PersonPage(id: String) -> impl IntoView {
    let st = state();
    let id = StoredValue::new(id);
    let person = Memo::new(move |_| {
        st.vault
            .with(|v| v.as_ref().and_then(|v| v.person(&id.get_value()).cloned()))
    });
    // Apply a change to this person and persist it.
    let update = move |f: Box<dyn FnOnce(&mut Person)>| {
        let pid = id.get_value();
        st.mutate(move |v| {
            if let Some(p) = v.people.iter_mut().find(|p| p.id == pid) {
                f(p);
            }
        });
    };

    view! {
        <div class="page">
            {move || match person.get() {
                None => view! {
                    <PageHeader title=Signal::derive(|| tr("rec.title")) back=true><span></span></PageHeader>
                    <p class="muted">{tr("sheet.missing")}</p>
                }.into_any(),
                Some(p) => view! { <Record p=p update=update/> }.into_any(),
            }}
        </div>
    }
}

type Update = Box<dyn FnOnce(&mut Person)>;

#[component]
fn Record(p: Person, update: impl Fn(Update) + Copy + Send + Sync + 'static) -> impl IntoView {
    let st = state();
    let today = now().date();
    let pid = p.id.clone();
    let pid_health = p.id.clone();
    let name = p.name.clone();
    let child = p.is_child(today) || p.age_years(today).is_none();
    let latest = p.latest_weight();
    let max_months = if p.is_child(today) {
        CHILD_WEIGHT_MAX_MONTHS
    } else {
        ADULT_WEIGHT_MAX_MONTHS
    };
    let stale = latest
        .and_then(|m| m.date.checked_add_months(chrono::Months::new(max_months)))
        .is_some_and(|limit| limit < today);
    let history = p.weights_sorted();
    let chart = (history.len() >= 2).then(|| {
        let (first, last) = (history[0], history[history.len() - 1]);
        let label = trf(
            "rec.weight_chart",
            &[
                ("first", &fmt_num(first.value)),
                ("d1", &fmt_date(first.date)),
                ("last", &fmt_num(last.value)),
                ("d2", &fmt_date(last.date)),
            ],
        );
        (sparkline(&history), label)
    });
    let bmi = p.bmi(today);
    let adult = p.age_years(today).is_some_and(|a| a >= 18);

    // ── forms ──
    let w_date = RwSignal::new(today.format(DATE_FMT).to_string());
    let w_val = RwSignal::new(String::new());
    let w_err = RwSignal::new(None::<String>);
    let add_weight = move || {
        let d = NaiveDate::parse_from_str(&w_date.get_untracked(), DATE_FMT).ok();
        let v = parse_f64(&w_val.get_untracked()).filter(|v| *v >= 0.5 && *v < 500.0);
        match (d.filter(|d| *d <= now().date()), v) {
            (Some(d), Some(v)) => {
                update(Box::new(move |p| {
                    p.record_weight(d, v);
                }));
                w_val.set(String::new());
                w_err.set(None);
                st.toast(tr_now("common.saved"));
            }
            _ => w_err.set(Some(tr_now("rec.weight_err"))),
        }
    };
    let height = RwSignal::new(p.height_cm.map(fmt_num).unwrap_or_default());
    let save_height = move || {
        let txt = height.get_untracked();
        let h = if txt.trim().is_empty() {
            Some(None)
        } else {
            parse_f64(&txt)
                .filter(|h| (50.0..=250.0).contains(h))
                .map(Some)
        };
        match h {
            Some(h) => {
                update(Box::new(move |p| p.height_cm = h));
                st.toast(tr_now("common.saved"));
            }
            None => st.toast(tr_now("rec.height_err")),
        }
    };
    let v_name = RwSignal::new(String::new());
    let v_date = RwSignal::new(today.format(DATE_FMT).to_string());
    let v_note = RwSignal::new(String::new());
    let add_vacc = move || {
        let n = v_name.get_untracked().trim().to_string();
        let d = NaiveDate::parse_from_str(&v_date.get_untracked(), DATE_FMT).ok();
        match (n.is_empty(), d) {
            (false, Some(d)) => {
                let note = v_note.get_untracked().trim().to_string();
                update(Box::new(move |p| {
                    p.vaccinations.push(Vaccination {
                        id: new_id(),
                        name: n,
                        date: d,
                        note,
                    });
                    p.vaccinations.sort_by_key(|x| std::cmp::Reverse(x.date));
                }));
                v_name.set(String::new());
                v_note.set(String::new());
                st.toast(tr_now("common.saved"));
            }
            _ => st.toast(tr_now("rec.err_required")),
        }
    };
    let c_name = RwSignal::new(String::new());
    let c_role = RwSignal::new(String::new());
    let c_phone = RwSignal::new(String::new());
    let add_contact = move || {
        let n = c_name.get_untracked().trim().to_string();
        if n.is_empty() {
            st.toast(tr_now("rec.err_required"));
            return;
        }
        let (role, phone) = (
            c_role.get_untracked().trim().to_string(),
            c_phone.get_untracked().trim().to_string(),
        );
        update(Box::new(move |p| {
            p.care_team.push(CareContact {
                id: new_id(),
                name: n,
                role,
                phone,
            })
        }));
        c_name.set(String::new());
        c_role.set(String::new());
        c_phone.set(String::new());
        st.toast(tr_now("common.saved"));
    };

    let (pid_hist, pid_card) = (pid.clone(), pid.clone());
    let sex = p.sex;
    let (pregnant, breastfeeding, due) = (p.pregnant, p.breastfeeding, p.pregnancy_due);
    let (kidney, liver) = (p.kidney, p.liver);
    let sex_chip = move |s: Sex, key: &'static str| {
        view! {
            <button type="button" class="chip" class:on=move || sex == s aria-pressed=move || (sex == s).to_string()
                on:click=move |_| update(Box::new(move |p| p.sex = s))>{move || tr(key)}</button>
        }
    };
    let allergies = p.allergies.join(", ");
    let conditions = p.conditions.clone();
    let has_card = p.has_emergency_info();
    let blood = p.blood_type.clone();
    let ice = [p.ice_name.clone(), p.ice_phone.clone()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");

    view! {
        <PageHeader title=Signal::derive(|| tr("rec.title")) back=true><span></span></PageHeader>
        <div class="row gap">
            <Avatar name=name.clone() color=p.color.clone()/>
            <div class="stack-sm grow">
                <strong>{name.clone()}</strong>
                <span class="muted small">
                    {p.age_years(today).map(|a| trf("people.age", &[("years", &a.to_string())]))}
                </span>
            </div>
        </div>
        <div class="row gap wrap">
            <button class="btn btn-small" type="button"
                on:click=move |_| st.go(Page::History { person: Some(pid_hist.clone()), item: None })>
                <Icon name="clock" size=16/>" "{move || tr("nav.history")}
            </button>
            <button class="btn btn-small" type="button"
                on:click=move |_| st.go(Page::HealthSync(pid_health.clone()))>
                <Icon name="heart" size=16/>" "{move || tr("health.title")}
            </button>
        </div>
        <p class="small muted">{move || tr("rec.intro")}</p>

        // ── weight ──
        <section class="card stack" aria-labelledby="rec-weight">
            <h2 id="rec-weight" class="card-title">{move || tr("rec.weight_title")}</h2>
            {match latest {
                None => view! { <p class="muted small">{move || tr("rec.weight_none")}</p> }.into_any(),
                Some(m) => view! {
                    <p><strong class="big-dose">{format!("{} kg", fmt_num(m.value))}</strong>
                        " "<span class="muted small">{move || trf("rec.weight_on", &[("date", &fmt_date(m.date))])}</span></p>
                }.into_any(),
            }}
            {stale.then(|| view! {
                <p class="warn-box small" role="status">{move || trf("rec.weight_stale", &[("months", &max_months.to_string())])}</p>
            })}
            {chart.map(|(inner, label)| view! {
                <div class="spark" role="img" aria-label=label>
                    <svg viewBox="0 0 240 56" width="100%" height="56" preserveAspectRatio="none" inner_html=inner></svg>
                </div>
            })}
            {(!history.is_empty()).then(|| view! {
                <ul class="list compact">
                    {history.iter().rev().cloned().map(|m| {
                        let label = trf("rec.weight_delete", &[("date", &fmt_date(m.date))]);
                        view! {
                            <li class="list-item row between">
                                <span>{format!("{} kg", fmt_num(m.value))}" · "{fmt_date(m.date)}</span>
                                <button class="icon-btn" type="button" aria-label=label
                                    on:click=move |_| update(Box::new(move |p| p.remove_weight(m.date)))>
                                    <Icon name="trash"/>
                                </button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            })}
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); add_weight(); }>
                <div class="grid-2">
                    <TextField label=Signal::derive(|| tr("rec.weight_value")) value=w_val inputmode="decimal"/>
                    <TextField label=Signal::derive(|| tr("rec.weight_date")) value=w_date kind="date"/>
                </div>
                {move || w_err.get().map(|e| view! { <p class="emergency" role="alert">{e}</p> })}
                <div><button class="btn btn-primary btn-small" type="submit"><Icon name="plus" size=16/>" "{move || tr("rec.weight_add")}</button></div>
            </form>
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); save_height(); }>
                <div class="row gap end">
                    <div class="grow"><TextField label=Signal::derive(|| tr("rec.height")) value=height inputmode="decimal"/></div>
                    <button class="btn btn-small" type="submit">{move || tr("common.save")}</button>
                </div>
            </form>
            {bmi.map(|b| view! { <p class="small">{move || trf("rec.bmi", &[("bmi", &fmt_num(b))])}</p> })}
            {(!adult && bmi.is_none() && child).then(|| view! { <p class="small muted">{move || tr("rec.bmi_child")}</p> })}
            <p class="small muted">{move || tr("rec.bmi_hint")}</p>
        </section>

        // ── health profile ──
        <section class="card stack" aria-labelledby="rec-profile">
            <h2 id="rec-profile" class="card-title">{move || tr("rec.profile_title")}</h2>
            <div class="field">
                <span id="rec-sex">{move || tr("rec.sex")}</span>
                <div class="seg" role="group" aria-labelledby="rec-sex">
                    {sex_chip(Sex::Female, "sex.female")}
                    {sex_chip(Sex::Male, "sex.male")}
                    {sex_chip(Sex::Unspecified, "sex.unspecified")}
                </div>
            </div>
            <div class="field toggle">
                <input id="rec-preg" type="checkbox" role="switch" prop:checked=pregnant
                    on:change=move |ev| { let c = event_target_checked(&ev); update(Box::new(move |p| p.pregnant = c)) }/>
                <label for="rec-preg">{move || tr("rec.pregnant")}</label>
            </div>
            {pregnant.then(|| view! {
                <div class="field">
                    <label for="rec-due">{move || tr("rec.due")}</label>
                    <input id="rec-due" type="date" prop:value=due.map(|d| d.format(DATE_FMT).to_string()).unwrap_or_default()
                        on:change=move |ev| {
                            let d = NaiveDate::parse_from_str(&event_target_value(&ev), DATE_FMT).ok();
                            update(Box::new(move |p| p.pregnancy_due = d));
                        }/>
                </div>
            })}
            <div class="field toggle">
                <input id="rec-bf" type="checkbox" role="switch" prop:checked=breastfeeding
                    on:change=move |ev| { let c = event_target_checked(&ev); update(Box::new(move |p| p.breastfeeding = c)) }/>
                <label for="rec-bf">{move || tr("rec.breastfeeding")}</label>
            </div>
            {impairment_select("rec-kidney", "rec.kidney", kidney, move |i| update(Box::new(move |p| p.kidney = i)))}
            {impairment_select("rec-liver", "rec.liver", liver, move |i| update(Box::new(move |p| p.liver = i)))}
            <p class="small muted">{move || tr("rec.profile_hint")}</p>
        </section>

        // ── vaccinations ──
        <section class="card stack" aria-labelledby="rec-vacc">
            <h2 id="rec-vacc" class="card-title">{move || tr("rec.vacc_title")}</h2>
            {if p.vaccinations.is_empty() {
                view! { <p class="muted small">{move || tr("rec.vacc_none")}</p> }.into_any()
            } else {
                view! {
                    <ul class="list compact">
                        {p.vaccinations.iter().map(|x| {
                            let vid = x.id.clone();
                            let label = format!("{} {}", tr_now("common.delete"), x.name);
                            view! {
                                <li class="list-item row between gap">
                                    <span class="stack-sm">
                                        <strong>{x.name.clone()}</strong>
                                        <span class="small muted">{fmt_date(x.date)}{(!x.note.is_empty()).then(|| format!(" · {}", x.note))}</span>
                                    </span>
                                    <button class="icon-btn" type="button" aria-label=label
                                        on:click=move |_| { let vid = vid.clone(); update(Box::new(move |p| p.vaccinations.retain(|v| v.id != vid))) }>
                                        <Icon name="trash"/>
                                    </button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); add_vacc(); }>
                <TextField label=Signal::derive(|| tr("rec.vacc_name")) value=v_name/>
                <div class="grid-2">
                    <TextField label=Signal::derive(|| tr("rec.vacc_date")) value=v_date kind="date"/>
                    <TextField label=Signal::derive(|| tr("rec.vacc_note")) value=v_note/>
                </div>
                <div><button class="btn btn-small" type="submit"><Icon name="plus" size=16/>" "{move || tr("rec.vacc_add")}</button></div>
            </form>
        </section>

        // ── doctors ──
        <section class="card stack" aria-labelledby="rec-care">
            <h2 id="rec-care" class="card-title">{move || tr("rec.contacts_title")}</h2>
            {if p.care_team.is_empty() {
                view! { <p class="muted small">{move || tr("rec.contact_none")}</p> }.into_any()
            } else {
                view! {
                    <ul class="list compact">
                        {p.care_team.iter().map(|c| {
                            let cid = c.id.clone();
                            let phone = c.phone.clone();
                            let label = format!("{} {}", tr_now("common.delete"), c.name);
                            view! {
                                <li class="list-item row between gap">
                                    <span class="stack-sm">
                                        <strong>{c.name.clone()}</strong>
                                        <span class="small muted">{c.role.clone()}</span>
                                    </span>
                                    <span class="row gap">
                                        {(!phone.is_empty()).then(|| {
                                            let (ph, lbl) = (phone.clone(), format!("{} {}", tr_now("common.call"), c.name));
                                            view! {
                                                <button class="icon-btn" type="button" aria-label=lbl
                                                    on:click=move |_| bridge::open_url(format!("tel:{}", ph.replace(' ', "")))>
                                                    <Icon name="phone"/>
                                                </button>
                                            }
                                        })}
                                        <button class="icon-btn" type="button" aria-label=label
                                            on:click=move |_| { let cid = cid.clone(); update(Box::new(move |p| p.care_team.retain(|c| c.id != cid))) }>
                                            <Icon name="trash"/>
                                        </button>
                                    </span>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); add_contact(); }>
                <TextField label=Signal::derive(|| tr("rec.contact_name")) value=c_name/>
                <div class="grid-2">
                    <TextField label=Signal::derive(|| tr("rec.contact_role")) value=c_role hint=Signal::derive(|| tr("rec.contact_role_hint"))/>
                    <TextField label=Signal::derive(|| tr("rec.contact_phone")) value=c_phone kind="tel" inputmode="tel"/>
                </div>
                <div><button class="btn btn-small" type="submit"><Icon name="plus" size=16/>" "{move || tr("rec.contact_add")}</button></div>
            </form>
        </section>

        // ── emergency card (edited from the household list) ──
        <section class="card stack" aria-labelledby="rec-card">
            <h2 id="rec-card" class="card-title">{move || tr("people.emergency_card")}</h2>
            {if has_card {
                view! {
                    <ul class="facts small">
                        {(!allergies.is_empty()).then(|| view! { <li>{move || trf("rec.card_allergies", &[("list", &allergies)])}</li> })}
                        {(!conditions.is_empty()).then(|| {
                            let list = conditions.clone();
                            view! { <li>{move || list.iter().map(|c| tr(&format!("cond.{c}"))).collect::<Vec<_>>().join(", ")}</li> }
                        })}
                        {(!blood.is_empty()).then(|| view! { <li>{move || trf("rec.card_blood", &[("type", &blood)])}</li> })}
                        {(!ice.is_empty()).then(|| view! { <li>{ice}</li> })}
                    </ul>
                }.into_any()
            } else {
                view! { <p class="muted small">{move || tr("rec.card_none")}</p> }.into_any()
            }}
            <div>
                <button class="btn btn-small" type="button" on:click=move |_| { let _ = &pid_card; st.go(Page::People) }>
                    {move || tr("rec.card_edit")}
                </button>
            </div>
        </section>
    }
}
