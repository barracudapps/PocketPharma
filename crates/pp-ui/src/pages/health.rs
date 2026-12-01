//! Health apps: local exchange with Health Connect / Apple Health and FHIR files.
//!
//! Everything here is opt-in and local. Nothing is sent to a server; a platform
//! health store is only read or written when the user taps a button on this page
//! and has switched the matching option on (`Settings.health_*_consent`).
//! See `docs/technical/health-integrations.md`.

use chrono::{Local, NaiveDateTime, TimeZone};
use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::fhir::{self, ApplyOptions, FhirPreview, Sample, Selection};
use pp_core::model::Vault;
use pp_core::text::fold;

use crate::bridge::{self, HealthStatus};
use crate::components::{Confirm, Icon, PageHeader};
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf, trf_now};

const READ_KINDS: [&str; 2] = ["weight_read", "height_read"];
const WRITE_KINDS: [&str; 1] = ["weight_write"];
const RECORD_KINDS: [&str; 1] = ["records_read"];

fn utc_offset_minutes() -> i32 {
    -(js_sys::Date::new_0().get_timezone_offset() as i32)
}

fn local_naive(ms: f64) -> Option<NaiveDateTime> {
    Local
        .timestamp_millis_opt(ms as i64)
        .single()
        .map(|d| d.naive_local())
}

fn samples(v: &[bridge::HealthSample]) -> Vec<Sample> {
    v.iter()
        .filter_map(|s| {
            Some(Sample {
                at: local_naive(s.ms)?,
                value: s.value,
            })
        })
        .collect()
}

fn last_key(pid: &str) -> String {
    format!("health_last_{pid}")
}

#[derive(Clone, Copy, PartialEq)]
enum Group {
    Allergies,
    Conditions,
    Medications,
    Weights,
    Heights,
    Vaccines,
}

impl Group {
    fn flags(self, s: &Selection) -> &Vec<bool> {
        match self {
            Group::Allergies => &s.allergies,
            Group::Conditions => &s.conditions,
            Group::Medications => &s.medications,
            Group::Weights => &s.weights,
            Group::Heights => &s.heights,
            Group::Vaccines => &s.immunizations,
        }
    }
    fn flags_mut(self, s: &mut Selection) -> &mut Vec<bool> {
        match self {
            Group::Allergies => &mut s.allergies,
            Group::Conditions => &mut s.conditions,
            Group::Medications => &mut s.medications,
            Group::Weights => &mut s.weights,
            Group::Heights => &mut s.heights,
            Group::Vaccines => &mut s.immunizations,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Group::Allergies => "health.group_allergies",
            Group::Conditions => "health.group_conditions",
            Group::Medications => "health.group_medications",
            Group::Weights => "health.group_weight",
            Group::Heights => "health.group_height",
            Group::Vaccines => "health.group_vaccines",
        }
    }
}

fn day(at: Option<NaiveDateTime>) -> Option<String> {
    at.map(|d| fmt_date(d.date()))
}

fn join(parts: Vec<Option<String>>) -> String {
    parts
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// One printable line per previewed item, per group.
fn rows(d: &FhirPreview, g: Group) -> Vec<String> {
    let inactive = |active: bool| (!active).then(|| format!("({})", tr_now("health.inactive")));
    match g {
        Group::Allergies => d
            .allergies
            .iter()
            .map(|a| {
                join(vec![
                    Some(a.label.clone()),
                    (!a.reactions.is_empty()).then(|| a.reactions.join(", ")),
                    inactive(a.active),
                ])
            })
            .collect(),
        Group::Conditions => d
            .conditions
            .iter()
            .map(|c| {
                join(vec![
                    Some(c.label.clone()),
                    c.onset.map(fmt_date),
                    inactive(c.active),
                ])
            })
            .collect(),
        Group::Medications => d
            .medications
            .iter()
            .map(|m| {
                join(vec![
                    Some(m.name.clone()),
                    Some(m.strength.clone()),
                    Some(m.dosage.clone()),
                    inactive(m.active),
                ])
            })
            .collect(),
        Group::Weights => d
            .weights
            .iter()
            .map(|o| join(vec![Some(format!("{} kg", fmt_num(o.value))), day(o.at)]))
            .collect(),
        Group::Heights => d
            .heights
            .iter()
            .map(|o| join(vec![Some(format!("{} cm", fmt_num(o.value))), day(o.at)]))
            .collect(),
        Group::Vaccines => d
            .immunizations
            .iter()
            .map(|v| join(vec![Some(v.vaccine.clone()), v.date.map(fmt_date)]))
            .collect(),
    }
}

#[component]
fn GroupList(group: Group, lines: Vec<String>, sel: RwSignal<Selection>) -> impl IntoView {
    if lines.is_empty() {
        return ().into_any();
    }
    view! {
        <fieldset class="stack-sm">
            <legend class="card-title">{move || tr(group.title())}</legend>
            {lines.into_iter().enumerate().map(|(i, line)| {
                let id = format!("health-{}-{i}", group.title().replace('.', "-"));
                view! {
                    <div class="field toggle">
                        <input id=id.clone() type="checkbox"
                            prop:checked=move || sel.with(|s| group.flags(s).get(i).copied().unwrap_or(false))
                            on:change=move |ev| {
                                let on = event_target_checked(&ev);
                                sel.update(|s| if let Some(f) = group.flags_mut(s).get_mut(i) { *f = on });
                            }/>
                        <label for=id>{line}</label>
                    </div>
                }
            }).collect_view()}
        </fieldset>
    }
    .into_any()
}

/// A consent switch bound to a vault setting; switching on asks the OS first.
#[component]
fn ConsentSwitch(
    label: &'static str,
    kinds: &'static [&'static str],
    get: fn(&Vault) -> bool,
    set: fn(&mut Vault, bool),
    status: RwSignal<HealthStatus>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let st = state();
    let id = format!("health-{}", label.replace('.', "-"));
    let store = Signal::derive(store_name);
    view! {
        <div class="field toggle">
            <input id=id.clone() type="checkbox" role="switch"
                prop:disabled=move || disabled.get()
                prop:checked=move || st.vault.with(|v| v.as_ref().is_some_and(get))
                on:change=move |ev| {
                    let input = event_target::<web_sys::HtmlInputElement>(&ev);
                    if !input.checked() {
                        st.mutate(move |v| set(v, false));
                        return;
                    }
                    spawn_local(async move {
                        let granted = match bridge::health_request(kinds).await {
                            Some(s) => {
                                let ok = kinds.iter().all(|k| s.has(k));
                                status.set(s);
                                ok
                            }
                            None => false,
                        };
                        if granted {
                            st.mutate(move |v| set(v, true));
                        } else {
                            input.set_checked(false);
                            st.toast(tr_now("health.denied"));
                        }
                    });
                }/>
            <label for=id>{move || trf(label, &[("store", &store.get())])}</label>
        </div>
    }
}

fn platform() -> String {
    state().info.get().platform
}

fn store_name() -> String {
    tr(if platform() == "ios" {
        "health.store_ios"
    } else {
        "health.store_android"
    })
}

#[component]
pub fn HealthSyncPage(id: String) -> impl IntoView {
    let st = state();
    let pid = RwSignal::new(id);
    let status = RwSignal::new(HealthStatus::default());
    let busy = RwSignal::new(false);
    let data = RwSignal::new(None::<FhirPreview>);
    let sel = RwSignal::new(Selection::default());
    let export_open = RwSignal::new(false);
    let last = RwSignal::new(None::<String>);

    let native = move || matches!(platform().as_str(), "android" | "ios");
    let ios = move || platform() == "ios";
    let people = move || {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    v.people
                        .iter()
                        .map(|p| (p.id.clone(), p.name.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };
    let person_name = move || {
        let id = pid.get();
        people()
            .into_iter()
            .find(|(i, _)| *i == id)
            .map(|(_, n)| n)
            .unwrap_or_default()
    };
    let flag = move |get: fn(&Vault) -> bool| st.vault.with(|v| v.as_ref().is_some_and(get));
    let read_on = move || flag(|v| v.settings.health_read_consent);
    let write_on = move || flag(|v| v.settings.health_write_consent);
    let records_on = move || flag(|v| v.settings.health_records_consent);

    // Platform status (and the real permission state) when the page opens.
    Effect::new(move |_| {
        if native() {
            spawn_local(async move { status.set(bridge::health_status().await) });
        }
    });
    // Last import time of the chosen person.
    Effect::new(move |_| last.set(bridge::prefGet(&last_key(&pid.get()))));

    let state_text = move || {
        let s = status.get();
        let store = store_name();
        match s.state.as_str() {
            "available" => trf("health.state_ok", &[("store", &store)]),
            "not_installed" => trf("health.state_not_installed", &[("store", &store)]),
            "update_required" => trf("health.state_update", &[("store", &store)]),
            _ => trf("health.state_unsupported", &[("store", &store)]),
        }
    };
    let available = move || status.with(|s| s.is_available());
    let switches_off = Signal::derive(move || !status.with(|s| s.is_available()));
    let records_off = Signal::derive(move || status.with(|s| !s.is_available() || !s.records));

    let show_preview = move |p: FhirPreview| {
        sel.set(Selection::defaults(&p));
        data.set(Some(p));
    };

    // Import from the phone's health store -------------------------------
    let import_store = move |_| {
        if busy.get_untracked() {
            return;
        }
        let (read, rec) = (read_on(), records_on());
        let mut kinds: Vec<&'static str> = vec![];
        if read {
            kinds.extend(READ_KINDS);
        }
        if rec {
            kinds.extend(RECORD_KINDS);
        }
        if kinds.is_empty() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let granted = bridge::health_request(&kinds).await;
            let read_back = match granted {
                Some(s) => {
                    status.set(s);
                    bridge::health_read(&kinds, 365).await
                }
                None => None,
            };
            busy.set(false);
            let Some(got) = read_back else {
                st.toast(tr_now("health.error"));
                return;
            };
            let mut p = fhir::preview_from_samples(&samples(&got.weights), &samples(&got.heights));
            p.merge(fhir::parse_fhir_records(&got.records));
            bridge::prefSet(
                &last_key(&pid.get_untracked()),
                &now().format("%Y-%m-%d %H:%M").to_string(),
            );
            last.set(bridge::prefGet(&last_key(&pid.get_untracked())));
            if p.is_empty() {
                data.set(None);
                st.toast(tr_now("health.nothing_found"));
            } else {
                show_preview(p);
            }
        });
    };

    // Write the weight ---------------------------------------------------
    let send_weight = move |_| {
        let id = pid.get_untracked();
        let kg = st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| v.person(&id))
                .and_then(|p| p.weight_kg)
        });
        let Some(kg) = kg else {
            st.toast(tr_now("health.no_weight"));
            return;
        };
        busy.set(true);
        spawn_local(async move {
            let ok = match bridge::health_request(&WRITE_KINDS).await {
                Some(s) => {
                    status.set(s);
                    bridge::health_write_weight(kg, js_sys::Date::now()).await
                }
                None => false,
            };
            busy.set(false);
            if ok {
                st.toast(trf_now("health.sent", &[("store", &store_name())]));
            } else {
                st.toast(tr_now("health.error"));
            }
        });
    };

    // Files ----------------------------------------------------------------
    let do_export = move || {
        let id = pid.get_untracked();
        let json = st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| fhir::export_person(v, &id, now(), utc_offset_minutes()))
        });
        let name = person_name();
        let Some(json) = json else {
            st.toast(tr_now("error.generic"));
            return;
        };
        spawn_local(async move {
            let file = fhir::export_file_name(&name, now().date());
            if bridge::save_text_file(&file, &json).await {
                st.toast(tr_now("health.exported"));
            }
        });
    };
    let import_file = move |_| {
        spawn_local(async move {
            let Some(text) = bridge::open_text_file().await else {
                return;
            };
            match fhir::parse_fhir(&text) {
                Ok(p) if !p.is_empty() => show_preview(p),
                Ok(_) => {
                    data.set(None);
                    st.toast(tr_now("health.preview_empty"));
                }
                Err(_) => st.toast(tr_now("health.bad_file")),
            }
        });
    };

    // Merge ----------------------------------------------------------------
    let merge = move |_| {
        let Some(d) = data.get_untracked() else {
            return;
        };
        let s = sel.get_untracked();
        let n = s.count();
        if n == 0 {
            return;
        }
        let id = pid.get_untracked();
        let lang = st.lang.get_untracked();
        st.mutate(move |v| {
            if let Some(p) = v.people.iter_mut().find(|p| p.id == id) {
                fhir::apply_to_person(
                    p,
                    &d,
                    &s,
                    ApplyOptions {
                        lang,
                        notes_for_unmapped: true,
                        today: Some(now().date()),
                    },
                );
            }
        });
        data.set(None);
        st.toast(trf_now("health.merged", &[("count", &n.to_string())]));
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(|| tr("health.title")) back=true/>

            <section class="section stack">
                <p class="disclaimer" role="note">{move || tr("health.privacy")}</p>
                {move || (people().len() > 1).then(|| view! {
                    <div class="field">
                        <label for="health-person">{move || tr("health.person")}</label>
                        <select id="health-person" on:change=move |ev| { data.set(None); pid.set(event_target_value(&ev)); }>
                            {people().into_iter().map(|(id, name)| {
                                let id2 = id.clone();
                                view! { <option value=id selected=move || pid.get() == id2>{name}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                })}
                <p><strong>{person_name}</strong></p>
            </section>

            {move || native().then(|| view! {
                <section class="section stack">
                    <h2 class="section-title">{move || trf("health.phone_section", &[("store", &store_name())])}</h2>
                    <p role="status">{state_text}</p>
                    {move || (status.with(|s| matches!(s.state.as_str(), "not_installed" | "update_required"))).then(|| view! {
                        <button class="btn" type="button" on:click=move |_| bridge::health_open_store()>
                            {move || trf(
                                if status.with(|s| s.state == "update_required") { "health.update" } else { "health.install" },
                                &[("store", &store_name())],
                            )}
                        </button>
                    })}
                    <p class="small muted">{move || trf("health.consent_intro", &[("store", &store_name())])}</p>
                    <ConsentSwitch label="health.consent_read" kinds=&READ_KINDS
                        get=|v: &Vault| v.settings.health_read_consent
                        set=|v: &mut Vault, b| v.settings.health_read_consent = b
                        status=status disabled=switches_off/>
                    <ConsentSwitch label="health.consent_write" kinds=&WRITE_KINDS
                        get=|v: &Vault| v.settings.health_write_consent
                        set=|v: &mut Vault, b| v.settings.health_write_consent = b
                        status=status disabled=switches_off/>
                    <ConsentSwitch label="health.consent_records" kinds=&RECORD_KINDS
                        get=|v: &Vault| v.settings.health_records_consent
                        set=|v: &mut Vault, b| v.settings.health_records_consent = b
                        status=status disabled=records_off/>
                    {move || (available() && !status.with(|s| s.records)).then(|| view! {
                        <p class="small muted">{move || tr("health.records_unavailable")}</p>
                    })}
                    <p class="small muted">
                        {move || if ios() { tr("health.revoke_info_ios") } else { trf("health.revoke_info", &[("store", &store_name())]) }}
                    </p>
                    <p class="small muted" role="status">
                        {move || match last.get() {
                            Some(when) => trf("health.last_sync", &[("when", &when)]),
                            None => tr("health.never"),
                        }}
                    </p>
                    <div class="row gap wrap">
                        <button class="btn btn-primary" type="button"
                            prop:disabled=move || busy.get() || !available() || !(read_on() || records_on())
                            on:click=import_store>
                            {move || if busy.get() { tr("health.reading") } else { tr("health.import_now") }}
                        </button>
                        <button class="btn" type="button"
                            prop:disabled=move || busy.get() || !available() || !write_on()
                            on:click=send_weight>
                            {move || trf("health.send_weight", &[("store", &store_name())])}
                        </button>
                        <button class="btn" type="button" on:click=move |_| bridge::health_open_settings()>
                            {move || trf("health.open_settings", &[("store", &store_name())])}
                        </button>
                    </div>
                </section>
            })}
            {move || (!native()).then(|| view! {
                <p class="small muted">{move || tr("health.web_only")}</p>
            })}

            {move || data.get().map(|d| {
                let other = d.patient.as_ref()
                    .map(|p| p.name.clone())
                    .filter(|n| !n.is_empty() && fold(n) != fold(&person_name()));
                view! {
                    <section class="section card stack" aria-labelledby="health-preview-title">
                        <h2 id="health-preview-title" class="section-title">
                            {move || trf("health.preview_title", &[("name", &person_name())])}
                        </h2>
                        {other.map(|n| view! {
                            <p class="disclaimer" role="note">{move || trf("health.preview_other_person", &[("name", &n)])}</p>
                        })}
                        {[Group::Allergies, Group::Conditions, Group::Medications, Group::Weights, Group::Heights, Group::Vaccines]
                            .into_iter()
                            .map(|g| view! { <GroupList group=g lines=rows(&d, g) sel=sel/> })
                            .collect_view()}
                        <p class="small muted">{move || tr("health.notes_hint")}</p>
                        {(d.ignored > 0).then(|| {
                            let n = d.ignored.to_string();
                            view! { <p class="small muted">{move || trf("health.skipped", &[("count", &n)])}</p> }
                        })}
                        <div class="row end gap">
                            <button class="btn" type="button" on:click=move |_| data.set(None)>{move || tr("common.cancel")}</button>
                            <button class="btn btn-primary" type="button"
                                prop:disabled=move || sel.with(|s| s.count()) == 0 on:click=merge>
                                {move || trf("health.merge", &[("count", &sel.with(|s| s.count()).to_string())])}
                            </button>
                        </div>
                    </section>
                }
            })}

            <section class="section stack">
                <h2 class="section-title">{move || tr("health.file_section")}</h2>
                <p class="small muted">{move || tr("health.file_desc")}</p>
                <button class="btn" type="button" on:click=move |_| export_open.set(true)>
                    <Icon name="share"/>" "{move || tr("health.export_file")}
                </button>
                <button class="btn" type="button" on:click=import_file>
                    <Icon name="file"/>" "{move || tr("health.import_file")}
                </button>
            </section>

            <Confirm open=export_open
                message=Signal::derive(move || trf("health.export_warning", &[("name", &person_name())]))
                confirm_label=Signal::derive(|| tr("common.export"))
                on_confirm=do_export/>
        </div>
    }
}
