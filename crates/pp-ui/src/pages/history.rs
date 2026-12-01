//! Intake history: every recorded dose grouped by day, filtered by person and medicine,
//! with the time since the previous dose, flags (late, too soon, over the maximum) and a
//! CSV export.

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::dosing;
use pp_core::history::{self, Entry, Filter, Flag};
use pp_core::model::IntakeStatus;

use crate::bridge;
use crate::components::{Empty, Icon, PageHeader};
use crate::pages::people::Avatar;
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf};

fn day_title(d: NaiveDate) -> String {
    let today = now().date();
    if d == today {
        tr("common.today")
    } else if d == today.pred_opt().unwrap_or(today) {
        tr("hist.yesterday")
    } else {
        fmt_date(d)
    }
}

fn flag_class(f: Flag) -> &'static str {
    match f {
        Flag::Late => "badge badge-info",
        Flag::TooSoon | Flag::OverMax => "badge badge-danger",
    }
}

#[component]
pub fn HistoryPage(person: Option<String>, item: Option<String>) -> impl IntoView {
    let st = state();
    let sel_person = RwSignal::new(person.unwrap_or_default());
    let sel_item = RwSignal::new(item.unwrap_or_default());

    // Medicines that appear in the log (or the cabinet), for the filter.
    let medicines = move || -> Vec<(String, String)> {
        st.vault.with(|v| {
            let Some(v) = v else { return vec![] };
            let mut out: Vec<(String, String)> = vec![];
            for i in &v.intakes {
                if let Some(id) = &i.item_id {
                    if !out.iter().any(|(x, _)| x == id) {
                        if let Some(it) = v.pharmacy.item(id) {
                            out.push((id.clone(), it.name.clone()));
                        }
                    }
                }
            }
            out.sort_by_key(|a| a.1.to_lowercase());
            out
        })
    };
    let people = move || -> Vec<(String, String, String)> {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    v.people
                        .iter()
                        .map(|p| (p.id.clone(), p.name.clone(), p.color.clone()))
                        .collect()
                })
                .unwrap_or_default()
        })
    };
    let entries = Memo::new(move |_| -> Vec<Entry> {
        st.tick.track();
        let f = Filter {
            person_id: Some(sel_person.get()).filter(|s| !s.is_empty()),
            item_id: Some(sel_item.get()).filter(|s| !s.is_empty()),
        };
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| history::entries(v, &f, dosing::table()))
                .unwrap_or_default()
        })
    });

    let export = move || {
        let list = entries.get_untracked();
        if list.is_empty() {
            return;
        }
        let csv = history::csv(&list, st.lang.get_untracked());
        let name = format!(
            "pocketpharma-history-{}.csv",
            now().date().format("%Y-%m-%d")
        );
        spawn_local(async move {
            if bridge::save_text_file(&name, &csv).await {
                st.toast(tr_now("hist.exported"));
            }
        });
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(|| tr("nav.history")) back=true>
                <button class="icon-btn" type="button" aria-label=move || tr("hist.export")
                    disabled=move || entries.with(|e| e.is_empty()) on:click=move |_| export()>
                    <Icon name="share"/>
                </button>
            </PageHeader>

            <div class="card stack">
                <div class="field">
                    <span id="hist-people">{move || tr("field.person")}</span>
                    <div class="row gap wrap" role="group" aria-labelledby="hist-people">
                        <button type="button" class="chip" class:on=move || sel_person.get().is_empty()
                            aria-pressed=move || sel_person.get().is_empty().to_string()
                            on:click=move |_| sel_person.set(String::new())>{move || tr("hist.all_people")}</button>
                        {move || people().into_iter().map(|(id, name, color)| {
                            let (a, b, c) = (id.clone(), id.clone(), id.clone());
                            view! {
                                <button type="button" class="chip" class:on=move || sel_person.get() == a
                                    aria-pressed=move || (sel_person.get() == b).to_string()
                                    on:click=move |_| sel_person.set(c.clone())>
                                    <Avatar name=name.clone() color=color/>" "{name}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
                <div class="field">
                    <label for="hist-med">{move || tr("hist.filter_medicine")}</label>
                    <select id="hist-med" on:change=move |ev| sel_item.set(event_target_value(&ev))>
                        <option value="" selected=move || sel_item.get().is_empty()>{move || tr("hist.all_medicines")}</option>
                        {move || medicines().into_iter().map(|(id, name)| {
                            let id2 = id.clone();
                            view! { <option value=id selected=move || sel_item.get() == id2>{name}</option> }
                        }).collect_view()}
                    </select>
                </div>
            </div>

            {move || {
                let list = entries.get();
                if list.is_empty() {
                    return view! { <Empty text=Signal::derive(|| tr("hist.empty")) icon="clock"/> }.into_any();
                }
                // Group by day (the list is newest first).
                let mut days: Vec<(NaiveDate, Vec<Entry>)> = vec![];
                for e in list {
                    let d = e.intake.at.date();
                    match days.last_mut() {
                        Some((last, v)) if *last == d => v.push(e),
                        _ => days.push((d, vec![e])),
                    }
                }
                let show_person = people().len() > 1;
                view! {
                    {days.into_iter().map(|(d, es)| view! {
                        <section class="section">
                            <h2 class="section-title">{day_title(d)}</h2>
                            <ul class="list">
                                {es.into_iter().map(|e| entry_row(e, show_person)).collect_view()}
                            </ul>
                        </section>
                    }).collect_view()}
                    <p class="small muted">{move || tr("hist.note")}</p>
                }.into_any()
            }}
        </div>
    }
}

fn entry_row(e: Entry, show_person: bool) -> impl IntoView {
    let taken = e.intake.status == IntakeStatus::Taken;
    let unit = e.unit_key.map(tr).unwrap_or_default();
    let amount = trf(
        "pharmacy.quantity",
        &[("qty", &fmt_num(e.intake.amount)), ("unit", &unit)],
    );
    let since = e
        .since_previous_min
        .map(|m| trf("hist.since", &[("time", &dosing::duration_text(m))]));
    let color = state().vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| v.person(&e.intake.person_id).map(|p| p.color.clone()))
            .unwrap_or_default()
    });
    let flags = e.flags.clone();
    view! {
        <li class="list-item stack-sm hist-row">
            <div class="row between gap wrap">
                <span class="row gap">
                    <strong>{e.intake.at.format("%H:%M").to_string()}</strong>
                    {show_person.then(|| view! { <Avatar name=e.person_name.clone() color=color/> })}
                    <span>{e.medicine_name.clone()}</span>
                </span>
                {if taken {
                    view! { <span class="small">{amount}</span> }.into_any()
                } else {
                    view! { <span class="badge">{move || tr("home.skipped")}</span> }.into_any()
                }}
            </div>
            {show_person.then(|| view! { <span class="small muted">{e.person_name.clone()}</span> })}
            <div class="row gap wrap small">
                {since.map(|s| view! { <span class="muted">{s}</span> })}
                {flags.into_iter().map(|f| view! { <span class=flag_class(f)>{move || tr(f.key())}</span> }).collect_view()}
            </div>
        </li>
    }
}
