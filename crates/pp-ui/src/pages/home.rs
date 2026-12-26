//! "Today": doses to take, as-needed treatments, alerts, quick actions.

use leptos::prelude::*;
use pp_core::model::{Frequency, Intake, IntakeStatus};
use pp_core::schedule::{as_needed_allowed, doses_for_day, DueDose};

use crate::components::{AlertCard, Icon};
use crate::state::{fmt_num, now, state, tr, tr_now, trf, Page};

#[component]
pub fn HomePage() -> impl IntoView {
    let st = state();
    let name = move || {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| v.profile.display_name.clone())
                .unwrap_or_default()
        })
    };
    let doses = Memo::new(move |_| {
        st.tick.track();
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| doses_for_day(v, now().date()))
                .unwrap_or_default()
        })
    });
    let alerts = Memo::new(move |_| {
        st.tick.track();
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| pp_core::alerts::vault_alerts(v, now()))
                .unwrap_or_default()
        })
    });
    let as_needed = Memo::new(move |_| {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    v.regimens
                        .iter()
                        .filter(|r| {
                            r.is_running(now().date())
                                && matches!(r.frequency, Frequency::AsNeeded { .. })
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });

    view! {
        <div class="page">
            <header class="page-header home-header">
                <h1 id="page-title" tabindex="-1">{move || {
                    // Prénom non saisi au premier lancement (« Moi », « Me »…) : salut simple.
                    let n = name();
                    let default = pp_core::Lang::ALL
                        .iter()
                        .any(|l| pp_core::t(*l, "onboarding.default_name") == n);
                    if n.trim().is_empty() || default { tr("home.greeting_plain") } else { trf("home.greeting", &[("name", &n)]) }
                }}</h1>
                <button class="icon-btn" type="button" on:click=move |_| st.go(Page::Settings) aria-label=move || tr("nav.settings")>
                    <Icon name="settings"/>
                </button>
            </header>

            <section class="quick-grid" aria-label=move || tr("home.quick_actions")>
                <button class="quick" type="button" on:click=move |_| st.go(Page::ItemEdit { id: None, scan: Some(String::new()) })>
                    <Icon name="scan" size=28/><span>{move || tr("home.scan")}</span>
                </button>
                <button class="quick" type="button" on:click=move |_| st.go(Page::TreatmentEdit { id: None, item: None })>
                    <Icon name="pill" size=28/><span>{move || tr("home.add_treatment")}</span>
                </button>
                <button class="quick" type="button" on:click=move |_| st.go(Page::Symptoms)>
                    <Icon name="stetho" size=28/><span>{move || tr("home.symptoms")}</span>
                </button>
                <button class="quick quick-sos" type="button" on:click=move |_| st.go(Page::Sos)>
                    <Icon name="sos" size=28/><span>{move || tr("home.emergency")}</span>
                </button>
            </section>

            <section class="section">
                <h2 class="section-title">{move || tr("home.today_doses")}</h2>
                <Show when=move || !doses.get().is_empty() fallback=move || view! {
                    <div class="row gap empty-inline">
                        <img class="empty-art-sm" src="art/empty-today.webp" alt="" width="72" height="72" loading="lazy"/>
                        <p class="muted">{tr("home.no_doses")}</p>
                    </div>
                }>
                    <ul class="list">
                        <For each=move || doses.get() key=|d| (d.regimen_id.clone(), d.at, d.answered.clone().map(|a| a.0)) let:d>
                            <DoseRow dose=d/>
                        </For>
                    </ul>
                </Show>
            </section>

            <Show when=move || !as_needed.get().is_empty()>
                <section class="section">
                    <h2 class="section-title">{move || tr("home.as_needed")}</h2>
                    <ul class="list">
                        <For each=move || as_needed.get() key=|r| r.id.clone() let:r>
                            <AsNeededRow regimen=r/>
                        </For>
                    </ul>
                </section>
            </Show>

            <section class="section">
                <h2 class="section-title">{move || tr("home.alerts")}</h2>
                <Show when=move || !alerts.get().is_empty() fallback=move || view! {
                    <div class="row gap empty-inline">
                        <img class="empty-art-sm" src="art/empty-alerts.webp" alt="" width="72" height="72" loading="lazy"/>
                        <p class="ok-line"><Icon name="check"/>" "{tr("home.no_alerts")}</p>
                    </div>
                }>
                    <ul class="list">
                        <For each=move || alerts.get() key=|a| a.id.clone() let:a>
                            <AlertCard alert=a dismissable=true/>
                        </For>
                    </ul>
                </Show>
            </section>
            <p class="small muted center">{move || tr("app.disclaimer_short")}</p>
        </div>
    }
}

fn person_chip(person_id: &str) -> impl IntoView {
    let st = state();
    let p = st
        .vault
        .with_untracked(|v| v.as_ref().and_then(|v| v.person(person_id).cloned()));
    p.map(|p| {
        let initials: String = p.name.chars().take(2).collect();
        view! { <span class="avatar sm" style:background=p.color.clone() title=p.name.clone() aria-hidden="true">{initials}</span><span class="sr-only">{p.name.clone()}</span> }
    })
}

fn unit_for(item_id: &Option<String>) -> String {
    let st = state();
    let key = st.vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| item_id.as_deref().and_then(|i| v.pharmacy.item(i)))
            .map(|i| i.form.unit_key())
    });
    key.map(tr).unwrap_or_default()
}

#[component]
fn DoseRow(dose: DueDose) -> impl IntoView {
    let st = state();
    let d = StoredValue::new(dose.clone());
    let answer = move |status: IntakeStatus| {
        let d = d.get_value();
        st.mutate(move |v| {
            v.record_intake(Intake {
                id: String::new(),
                regimen_id: Some(d.regimen_id.clone()),
                person_id: d.person_id.clone(),
                item_id: d.item_id.clone(),
                scheduled: Some(d.at),
                at: now(),
                amount: d.dose,
                status,
            })
        });
        st.toast(tr_now(if status == IntakeStatus::Taken {
            "home.taken"
        } else {
            "home.skipped"
        }));
    };
    let undo = move |_| {
        if let Some((id, _)) = d.get_value().answered {
            st.mutate(move |v| v.undo_intake(&id));
        }
    };
    let missed = dose.is_missed(now());
    let status = dose.answered.as_ref().map(|a| a.1);
    view! {
        <li class="list-item dose" class:done=status.is_some() class:missed=missed>
            <span class="dose-time">{dose.at.format("%H:%M").to_string()}</span>
            {person_chip(&dose.person_id)}
            <span class="grow">
                <strong>{dose.medicine_name.clone()}</strong>
                <span class="muted">" · "{fmt_num(dose.dose)}" "{unit_for(&dose.item_id)}</span>
                {missed.then(|| view! { <span class="badge badge-danger">{tr("home.missed")}</span> })}
            </span>
            {match status {
                None => view! {
                    <span class="row gap dose-actions">
                        <button class="btn btn-small btn-primary" type="button" on:click=move |_| answer(IntakeStatus::Taken)>
                            <Icon name="check" size=18/>" "{tr("home.taken")}
                        </button>
                        <button class="btn btn-small btn-ghost" type="button" on:click=move |_| answer(IntakeStatus::Skipped)>{tr("home.skip")}</button>
                    </span>
                }.into_any(),
                Some(s) => view! {
                    <span class="row gap dose-actions">
                        <span class=if s == IntakeStatus::Taken { "badge badge-ok" } else { "badge badge-info" }>
                            {tr(if s == IntakeStatus::Taken { "home.taken" } else { "home.skipped" })}
                        </span>
                        <button class="btn btn-small btn-ghost" type="button" on:click=undo>{tr("common.undo")}</button>
                    </span>
                }.into_any(),
            }}
        </li>
    }
}

#[component]
fn AsNeededRow(regimen: pp_core::model::Regimen) -> impl IntoView {
    let st = state();
    let r = StoredValue::new(regimen.clone());
    let allowed = Memo::new(move |_| {
        st.tick.track();
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| as_needed_allowed(v, &r.get_value(), now()))
                .unwrap_or(Ok(()))
        })
    });
    let take = move |_| {
        let r = r.get_value();
        st.mutate(move |v| {
            v.record_intake(Intake {
                id: String::new(),
                regimen_id: Some(r.id.clone()),
                person_id: r.person_id.clone(),
                item_id: r.item_id.clone(),
                scheduled: None,
                at: now(),
                amount: r.dose,
                status: IntakeStatus::Taken,
            })
        });
        st.toast(tr_now("home.taken"));
    };
    view! {
        <li class="list-item dose">
            {person_chip(&regimen.person_id)}
            <span class="grow">
                <strong>{regimen.medicine_name.clone()}</strong>
                <span class="muted">" · "{fmt_num(regimen.dose)}" "{unit_for(&regimen.item_id)}</span>
                {move || match allowed.get() {
                    Ok(()) => None,
                    Err(Some(next)) => Some(view! { <span class="badge badge-warn">{trf("home.next_allowed", &[("time", &next.format("%H:%M").to_string())])}</span> }.into_any()),
                    Err(None) => Some(view! { <span class="badge badge-danger">{tr("home.daily_cap")}</span> }.into_any()),
                }}
            </span>
            <span class="row gap dose-actions">
                <button class="btn btn-small btn-primary" type="button" disabled=move || allowed.get().is_err() on:click=take>
                    {move || tr("home.take_now")}
                </button>
            </span>
        </li>
    }
}
