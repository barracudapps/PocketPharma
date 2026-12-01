//! Emergency hub: 112, country-specific numbers (offline location guess),
//! position for the dispatcher, first-aid guides and household emergency cards.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::emergency::{directory, format_position, tel_uri, Country};
use pp_core::firstaid::{guide, Call, CPR_BPM, GUIDES};
use pp_core::kb::kb;

use crate::bridge;
use crate::components::{Icon, PageHeader};
use crate::pages::people::Avatar;
use crate::pages::treatments::frequency_text;
use crate::state::{fmt_num, now, state, tr, tr_now, trf, Page};

const PREF_COUNTRY: &str = "sos.country";

/// Country used for the numbers: last detected/picked, else the settings one.
fn current_country() -> String {
    bridge::prefGet(PREF_COUNTRY)
        .filter(|c| directory().country(c).is_some())
        .unwrap_or_else(|| {
            state().vault.with_untracked(|v| {
                v.as_ref()
                    .map(|v| v.settings.country.clone())
                    .unwrap_or_else(|| "BE".into())
            })
        })
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Settings,
    Gps,
    NoPosition,
    Unknown,
}

#[component]
fn CallButton(
    number: String,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] big: bool,
) -> impl IntoView {
    let uri = tel_uri(&number);
    view! {
        <button class=if big { "btn btn-danger btn-block btn-xl" } else { "btn btn-danger" } type="button"
            on:click=move |_| bridge::open_url(uri.clone())>
            <Icon name="phone"/><span>{move || label.get()}</span>
        </button>
    }
}

#[component]
pub fn SosPage() -> impl IntoView {
    let st = state();
    let code = RwSignal::new(current_country());
    let source = RwSignal::new(Source::Settings);
    let pos = RwSignal::new(None::<(f64, f64)>);
    let locating = RwSignal::new(false);

    let locate = move || {
        locating.set(true);
        spawn_local(async move {
            match bridge::get_position().await {
                Some((lat, lon)) => {
                    pos.set(Some((lat, lon)));
                    match directory().locate(lat, lon) {
                        Some(c) => {
                            code.set(c.code.clone());
                            bridge::prefSet(PREF_COUNTRY, &c.code);
                            source.set(Source::Gps);
                        }
                        None => source.set(Source::Unknown),
                    }
                }
                None => source.set(Source::NoPosition),
            }
            locating.set(false);
        });
    };
    locate();

    let country = move || directory().country(&code.get()).cloned();
    // Someone in the household communicates in writing: make that path prominent.
    let text_first = st.vault.with_untracked(|v| {
        v.as_ref()
            .is_some_and(|v| v.people.iter().any(|p| p.text_only))
    });

    view! {
        <div class="page sos">
            <PageHeader title=Signal::derive(move || tr("sos.title")) back=true/>
            <section class="stack-sm">
                <CallButton number="112".to_string() label=Signal::derive(move || tr("sos.call_112")) big=true/>
                <p class="small muted center">{move || tr("sos.call_112_hint")}</p>
                <button class=move || if text_first { "btn btn-block btn-xl btn-primary" } else { "btn btn-block" } type="button"
                    on:click=move |_| st.go(Page::SosText)>
                    <Icon name="mail"/><span>{move || tr("sos.text_btn")}</span>
                </button>
            </section>

            <section class="card stack" aria-labelledby="sos-pos">
                <div class="row between gap wrap">
                    <h2 id="sos-pos" class="card-title">{move || tr("sos.my_position")}</h2>
                    <button class="btn btn-small" type="button" disabled=move || locating.get() on:click=move |_| locate()>
                        <Icon name="map"/>" "{move || if locating.get() { tr("sos.locating") } else { tr("sos.detect") }}
                    </button>
                </div>
                {move || match pos.get() {
                    Some((lat, lon)) => {
                        let (dec, dm) = format_position(lat, lon);
                        let copy = format!("{dec} ({dm})");
                        view! {
                            <p class="big-code coords" aria-live="polite">{dec}</p>
                            <p class="center small muted">{dm}</p>
                            <p class="small">{move || tr("sos.position_hint")}</p>
                            <button class="btn btn-small" type="button" on:click=move |_| {
                                let c = copy.clone();
                                spawn_local(async move {
                                    if bridge::copy_text(&c).await { state().toast(tr_now("common.copied")); }
                                });
                            }><Icon name="copy"/>" "{move || tr("sos.copy")}</button>
                        }.into_any()
                    }
                    None => view! {
                        <p class="small muted">{move || if locating.get() { tr("sos.locating") } else { tr("sos.no_position") }}</p>
                    }.into_any(),
                }}
            </section>

            <section class="card stack" aria-labelledby="sos-numbers">
                {move || {
                    let c: Option<Country> = country();
                    let name = c.as_ref().map(|c| c.name.clone()).unwrap_or_default();
                    view! {
                        <h2 id="sos-numbers" class="card-title">{trf("sos.numbers_for", &[("country", &name)])}</h2>
                        <p class="small muted">{move || tr(match source.get() {
                            Source::Gps => "sos.detected_gps",
                            Source::Unknown => "sos.unknown_country",
                            Source::NoPosition | Source::Settings => "sos.detected_settings",
                        })}</p>
                    }
                }}
                <div class="field">
                    <label for="sos-country">{move || tr("sos.country")}</label>
                    <select id="sos-country" on:change=move |ev| {
                        let c = event_target_value(&ev);
                        bridge::prefSet(PREF_COUNTRY, &c);
                        code.set(c);
                        source.set(Source::Settings);
                    }>
                        {directory().countries.iter().map(|c| {
                            let cc = c.code.clone();
                            view! { <option value=c.code.clone() selected=move || code.get() == cc>{format!("{} ({})", c.name, c.code)}</option> }
                        }).collect_view()}
                    </select>
                </div>
                <ul class="list compact">
                    {move || country().map(|c| c.sorted_services().into_iter()
                        .filter(|s| !(s.kind == "general" && s.number == "112"))
                        .map(|s| {
                            let uri = tel_uri(&s.number);
                            let kind = s.kind.clone();
                            let urgent = matches!(kind.as_str(), "general" | "ambulance" | "fire" | "police" | "poison");
                            view! {
                                <li class="list-item">
                                    <button class="list-btn" type="button" on:click=move |_| bridge::open_url(uri.clone())>
                                        <span class=if urgent { "num-icon urgent" } else { "num-icon" } aria-hidden="true"><Icon name="phone"/></span>
                                        <span class="grow">
                                            <strong>{move || tr(&format!("sos.kind.{kind}"))}</strong>
                                            {s.lang.clone().map(|l| view! { <span class="small muted">{l.to_uppercase()}</span> })}
                                        </span>
                                        <span class="tel">{s.number.clone()}</span>
                                    </button>
                                </li>
                            }
                        }).collect_view())}
                </ul>
            </section>

            <details class="card">
                <summary>{move || tr("sos.what_to_say")}</summary>
                <p class="small">{move || tr("sos.what_to_say_body")}</p>
            </details>

            <section class="stack" aria-labelledby="sos-fa">
                <div>
                    <h2 id="sos-fa" class="section-title">{move || tr("sos.first_aid")}</h2>
                    <p class="small muted">{move || tr("sos.first_aid_hint")}</p>
                </div>
                <div class="fa-grid">
                    {GUIDES.iter().map(|g| {
                        let id = g.id;
                        view! {
                            <button class=if g.call == Call::Now { "fa-tile urgent" } else { "fa-tile" } type="button"
                                on:click=move |_| st.go(Page::FirstAid(id.to_string()))>
                                <Icon name=g.icon size=22/>
                                <span>{move || tr(&format!("fa.{id}.title"))}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </section>

            <EmergencyCards/>
            <p class="small muted">{move || tr("sos.training")}</p>
        </div>
    }
}

#[component]
fn EmergencyCards() -> impl IntoView {
    let st = state();
    let cards = move || {
        st.vault.with(|v| {
            let Some(v) = v.as_ref() else { return vec![] };
            let today = now().date();
            v.people
                .iter()
                .map(|p| {
                    let treatments: Vec<String> = v
                        .regimens
                        .iter()
                        .filter(|r| r.person_id == p.id && r.is_running(today))
                        .map(|r| {
                            let unit = r
                                .item_id
                                .as_deref()
                                .and_then(|i| v.pharmacy.item(i))
                                .map(|i| tr(i.form.unit_key()))
                                .unwrap_or_default();
                            format!(
                                "{} — {} {unit} · {}",
                                r.medicine_name,
                                fmt_num(r.dose),
                                frequency_text(&r.frequency)
                            )
                        })
                        .collect();
                    let effects: Vec<String> = v
                        .effect_notes
                        .iter()
                        .filter(|n| n.person_id == p.id)
                        .map(|n| {
                            let what = n
                                .effect
                                .as_ref()
                                .map(|e| tr(&format!("se.{e}")))
                                .unwrap_or_else(|| n.description.clone());
                            format!(
                                "{} — {what} ({})",
                                n.medicine_name,
                                crate::state::fmt_date(n.date)
                            )
                        })
                        .collect();
                    (p.clone(), p.age_years(today), treatments, effects)
                })
                .collect::<Vec<_>>()
        })
    };
    view! {
        <section class="stack" aria-labelledby="sos-cards">
            <div>
                <h2 id="sos-cards" class="section-title">{move || tr("sos.cards")}</h2>
                <p class="small muted">{move || tr("sos.cards_hint")}</p>
            </div>
            {move || cards().into_iter().map(|(p, age, treatments, effects)| {
                let empty = !p.has_emergency_info() && treatments.is_empty();
                let conds: Vec<String> = p.conditions.iter()
                    .filter(|c| kb().conditions.iter().any(|k| k == *c))
                    .map(|c| tr(&format!("cond.{c}"))).collect();
                let ice = (!p.ice_phone.trim().is_empty()).then(|| (p.ice_name.clone(), p.ice_phone.clone()));
                view! {
                    <article class="card stack-sm ice-card">
                        <div class="row gap">
                            <Avatar name=p.name.clone() color=p.color.clone()/>
                            <div class="grow">
                                <strong>{p.name.clone()}</strong>
                                <span class="small muted">
                                    {age.map(|a| trf("people.age", &[("years", &a.to_string())]))}
                                    {p.weight_kg.map(|w| format!(" · {} kg", fmt_num(w)))}
                                </span>
                            </div>
                            {p.text_only.then(|| view! { <span class="badge badge-info">{move || tr("sos.text_only_badge")}</span> })}
                            {(!p.blood_type.trim().is_empty()).then(|| view! {
                                <span class="badge badge-danger" title=move || tr("field.blood_type")>{p.blood_type.clone()}</span>
                            })}
                        </div>
                        {empty.then(|| view! {
                            <div class="row between gap">
                                <span class="small muted">{move || tr("sos.card_empty")}</span>
                                <button class="btn btn-small" type="button" on:click=move |_| st.go(Page::People)>{move || tr("sos.card_edit")}</button>
                            </div>
                        })}
                        {(!p.allergies.is_empty()).then(|| view! {
                            <p class="small"><strong class="danger-text">{move || tr("field.allergies")}": "</strong>{p.allergies.join(", ")}</p>
                        })}
                        {(!conds.is_empty()).then(|| view! {
                            <p class="small"><strong>{move || tr("field.conditions")}": "</strong>{conds.join(", ")}</p>
                        })}
                        {(!treatments.is_empty()).then(|| view! {
                            <div class="small"><strong>{move || tr("sos.treatments")}": "</strong>
                                <ul class="facts">{treatments.into_iter().map(|t| view! { <li>{t}</li> }).collect_view()}</ul>
                            </div>
                        })}
                        {(!effects.is_empty()).then(|| view! {
                            <div class="small"><strong>{move || tr("sos.effects")}": "</strong>
                                <ul class="facts">{effects.into_iter().map(|t| view! { <li>{t}</li> }).collect_view()}</ul>
                            </div>
                        })}
                        {(!p.medical_notes.trim().is_empty()).then(|| view! {
                            <p class="small notes">{p.medical_notes.clone()}</p>
                        })}
                        {ice.map(|(n, ph)| {
                            let label = if n.trim().is_empty() { ph.clone() } else { n.clone() };
                            let uri = tel_uri(&ph);
                            view! {
                                <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(uri.clone())>
                                    <Icon name="phone"/>" "{trf("sos.call_ice", &[("name", &label)])}" · "{ph.clone()}
                                </button>
                            }
                        })}
                    </article>
                }
            }).collect_view()}
        </section>
    }
}

#[component]
pub fn FirstAidPage(id: String) -> impl IntoView {
    let st = state();
    let Some(g) = guide(&id).copied() else {
        return view! { <div class="page"><PageHeader title=Signal::derive(move || tr("sos.first_aid")) back=true/></div> }.into_any();
    };
    let code = current_country();
    let poison = directory()
        .country(&code)
        .and_then(|c| c.number("poison").map(str::to_string));
    let gid = g.id;
    view! {
        <div class="page first-aid">
            <PageHeader title=Signal::derive(move || tr(&format!("fa.{gid}.title"))) back=true/>
            {match g.call {
                Call::Now => view! {
                    <CallButton number="112".to_string() label=Signal::derive(move || tr("fa.call_now")) big=true/>
                }.into_any(),
                Call::Poison => view! {
                    <div class="stack-sm">
                        {poison.map(|n| {
                            let n2 = n.clone();
                            view! { <CallButton number=n label=Signal::derive(move || format!("{} · {}", tr("fa.call_poison"), n2)) big=true/> }
                        })}
                        <CallButton number="112".to_string() label=Signal::derive(move || tr("sos.call_112"))/>
                    </div>
                }.into_any(),
                Call::IfSerious => view! {
                    <div class="warn-box row between gap wrap">
                        <span class="small">{move || tr("fa.call_if")}</span>
                        <CallButton number="112".to_string() label=Signal::derive(|| "112".to_string())/>
                    </div>
                }.into_any(),
            }}
            <section class="info-box stack-sm">
                <strong>{move || tr("fa.when_title")}</strong>
                <span>{move || tr(&format!("fa.{gid}.when"))}</span>
            </section>
            {g.cpr.then(|| view! { <Metronome/> })}
            <section class="stack-sm" aria-labelledby="fa-steps">
                <h2 id="fa-steps" class="section-title">{move || tr("fa.steps_title")}</h2>
                <ol class="fa-steps">
                    {(1..=g.steps).map(|i| view! { <li>{move || tr(&format!("fa.{gid}.s{i}"))}</li> }).collect_view()}
                </ol>
            </section>
            {g.dont.then(|| view! {
                <section class="danger-box stack-sm">
                    <strong><Icon name="x"/>" "{move || tr("fa.dont_title")}</strong>
                    <span>{move || tr(&format!("fa.{gid}.dont"))}</span>
                </section>
            })}
            <p class="small muted">{move || tr("fa.disclaimer")}</p>
            <button class="btn" type="button" on:click=move |_| st.go(Page::Sos)>
                <Icon name="sos"/>" "{move || tr("sos.title")}
            </button>
        </div>
    }
    .into_any()
}

/// Chest-compression metronome: beep + vibration at 110/min, 30-count.
#[component]
fn Metronome() -> impl IntoView {
    let running = RwSignal::new(false);
    let count = RwSignal::new(0u32);
    let handle: StoredValue<Option<IntervalHandle>> = StoredValue::new(None);
    let stop = move || {
        if let Some(h) = handle.get_value() {
            h.clear();
        }
        handle.set_value(None);
        running.set(false);
        count.set(0);
        bridge::keepAwake(false);
    };
    let start = move || {
        stop();
        running.set(true);
        bridge::keepAwake(true);
        let period = std::time::Duration::from_millis(60_000 / CPR_BPM as u64);
        let h = set_interval_with_handle(
            move || {
                let n = count.get_untracked() % 30 + 1;
                count.set(n);
                bridge::beep(n == 30);
            },
            period,
        )
        .ok();
        handle.set_value(h);
    };
    on_cleanup(stop);
    view! {
        <section class="card stack metronome" aria-labelledby="fa-metro">
            <h2 id="fa-metro" class="card-title">{move || tr("fa.metronome")}</h2>
            <div class="metro-row">
                <span class="metro-dot" class:on=move || running.get() aria-hidden="true"></span>
                <strong class="big-num" aria-live="off">{move || trf("fa.count", &[("n", &count.get().to_string())])}</strong>
            </div>
            <button class=move || if running.get() { "btn btn-block" } else { "btn btn-primary btn-block" } type="button"
                on:click=move |_| if running.get_untracked() { stop() } else { start() }>
                {move || tr(if running.get() { "fa.metronome_stop" } else { "fa.metronome_start" })}
            </button>
            <p class="small muted">{move || tr("fa.metronome_hint")}</p>
        </section>
    }
}

fn lang_name(l: pp_core::Lang) -> &'static str {
    use pp_core::Lang::*;
    match l {
        Fr => "français",
        Nl => "Nederlands",
        En => "English",
        De => "Deutsch",
        It => "italiano",
        Pt => "português",
        Es => "español",
    }
}

/// Written emergency: pre-filled SMS in the country's language, accessible
/// services (apps, video with sign language) and a card to show to someone.
#[component]
pub fn SosTextPage() -> impl IntoView {
    use pp_core::emergency::{access, message_lang, sms_text, SmsRequest, SITUATIONS};
    let st = state();
    let code = current_country();
    let ui = st.lang.get_untracked();
    let lang = message_lang(&code, ui);
    let situation = RwSignal::new("other".to_string());
    let for_other = RwSignal::new(false);
    let details = RwSignal::new(String::new());
    let pos = RwSignal::new(None::<(f64, f64)>);
    let show = RwSignal::new(false);
    spawn_local(async move {
        if let Some(p) = bridge::get_position().await {
            pos.set(Some(p));
        }
    });
    let me = st.vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| v.people.iter().find(|p| p.is_self).cloned())
    });
    let (allergies, conditions) = me.map(|p| (p.allergies, p.conditions)).unwrap_or_default();
    let allergies = StoredValue::new(allergies);
    let conditions = StoredValue::new(conditions);
    let message = Memo::new(move |_| {
        let sit = situation.get();
        let d = details.get();
        let other = for_other.get();
        let p = pos.get();
        allergies.with_value(|a| {
            conditions.with_value(|c| {
                sms_text(
                    lang,
                    &SmsRequest {
                        situation: &sit,
                        for_other: other,
                        position: p,
                        details: &d,
                        allergies: a,
                        conditions: c,
                    },
                )
            })
        })
    });
    let channels = access(&code);
    let sms: Vec<_> = channels
        .iter()
        .filter(|a| a.channel == "sms" && a.number.is_some())
        .cloned()
        .collect();
    let others: Vec<_> = channels
        .into_iter()
        .filter(|a| a.channel != "sms")
        .collect();
    let has_sms = !sms.is_empty();
    let show_lines = {
        let local = pp_core::t(lang, "sos.show_text").to_string();
        let mine = pp_core::t(ui, "sos.show_text").to_string();
        if local == mine {
            vec![local]
        } else {
            vec![local, mine]
        }
    };

    view! {
        <div class="page sos-text">
            <PageHeader title=Signal::derive(move || tr("sos.text_title")) back=true/>
            <p class="small">{move || tr("sos.text_intro")}</p>
            <button class="btn btn-block btn-xl show-btn" type="button" on:click=move |_| show.set(true)>
                <Icon name="users"/><span>{move || tr("sos.show")}</span>
            </button>

            <section class="card stack" aria-labelledby="sms-sit">
                <h2 id="sms-sit" class="card-title">{move || tr("sos.text_situation")}</h2>
                <div class="seg" role="radiogroup" aria-labelledby="sms-sit">
                    {SITUATIONS.iter().map(|s| {
                        let s = *s;
                        view! {
                            <button type="button" role="radio" class="chip" class:on=move || situation.get() == s
                                aria-checked=move || (situation.get() == s).to_string()
                                on:click=move |_| situation.set(s.to_string())>
                                {move || pp_core::t(ui, &format!("sms.sit.{s}")).trim_end_matches('.').to_string()}
                            </button>
                        }
                    }).collect_view()}
                </div>
                <span id="sms-for" class="small muted">{move || tr("sos.text_for")}</span>
                <div class="seg" role="radiogroup" aria-labelledby="sms-for">
                    <button type="button" role="radio" class="chip" class:on=move || !for_other.get()
                        aria-checked=move || (!for_other.get()).to_string() on:click=move |_| for_other.set(false)>{move || tr("sos.text_me")}</button>
                    <button type="button" role="radio" class="chip" class:on=move || for_other.get()
                        aria-checked=move || for_other.get().to_string() on:click=move |_| for_other.set(true)>{move || tr("sos.text_other")}</button>
                </div>
                <crate::components::TextArea label=Signal::derive(move || tr("sos.text_details")) value=details/>
            </section>

            <section class="card stack" aria-labelledby="sms-prev">
                <h2 id="sms-prev" class="card-title">{move || tr("sos.text_preview")}</h2>
                <p class="sms-preview" aria-live="polite">{move || message.get()}</p>
                <p class="small muted">{trf("sos.text_lang", &[("lang", lang_name(lang))])}</p>
                {if has_sms {
                    sms.into_iter().map(|a| {
                        let n = a.number.clone().unwrap_or_default();
                        let n2 = n.clone();
                        let reg = a.registration;
                        view! {
                            <button class="btn btn-danger btn-block btn-xl" type="button"
                                on:click=move |_| bridge::open_sms(n.clone(), message.get_untracked())>
                                <Icon name="mail"/><span>{trf("sos.send_sms", &[("number", &n2)])}</span>
                            </button>
                            {reg.then(|| view! { <p class="warn-box small">{move || tr("sos.sms_registration")}</p> })}
                            {a.note_key.clone().map(|k| view! { <p class="small muted">{move || tr(&format!("sos.note.{k}"))}</p> })}
                        }
                    }).collect_view().into_any()
                } else {
                    view! { <p class="warn-box small">{move || tr("sos.no_sms")}</p> }.into_any()
                }}
                {has_sms.then(|| view! { <p class="small muted">{move || tr("sos.sms_hint")}</p> })}
                <button class="btn btn-small" type="button" on:click=move |_| {
                    let m = message.get_untracked();
                    spawn_local(async move {
                        if bridge::copy_text(&m).await { state().toast(tr_now("common.copied")); }
                    });
                }><Icon name="copy"/>" "{move || tr("common.copy")}</button>
            </section>

            {(!others.is_empty()).then(|| view! {
                <section class="stack" aria-labelledby="sms-services">
                    <h2 id="sms-services" class="section-title">{move || tr("sos.services")}</h2>
                    <ul class="list">
                        {others.into_iter().map(|a| {
                            let ch = a.channel.clone();
                            let title = a.name.clone().unwrap_or_default();
                            let url = a.url.clone();
                            let number = a.number.clone();
                            view! {
                                <li class="list-item stack-sm access-item">
                                    <div class="row between gap wrap">
                                        <strong>{move || tr(&format!("sos.channel.{ch}"))}</strong>
                                        <span class="row gap wrap">
                                            {a.sign_language.then(|| view! { <span class="badge badge-info">{move || tr("sos.sign_language")}</span> })}
                                            {a.registration.then(|| view! { <span class="badge badge-warn">{move || tr("sos.registration_needed")}</span> })}
                                        </span>
                                    </div>
                                    {(!title.is_empty()).then(|| view! { <span class="small">{title.clone()}</span> })}
                                    {a.note_key.clone().map(|k| view! { <span class="small muted">{move || tr(&format!("sos.note.{k}"))}</span> })}
                                    <div class="row gap wrap">
                                        {url.map(|u| view! {
                                            <button class="btn btn-small btn-primary" type="button" on:click=move |_| bridge::open_url(u.clone())>{move || tr("sos.open")}</button>
                                        })}
                                        {number.map(|n| { let uri = tel_uri(&n); view! {
                                            <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(uri.clone())>{n.clone()}</button>
                                        }})}
                                        {a.android.clone().map(|u| view! {
                                            <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(u.clone())>"Google Play"</button>
                                        })}
                                        {a.ios.clone().map(|u| view! {
                                            <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(u.clone())>"App Store"</button>
                                        })}
                                    </div>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </section>
            })}

            <Show when=move || show.get()>
                <div class="show-card" role="dialog" aria-modal="true" aria-label=move || tr("sos.show")
                    on:click=move |_| show.set(false)>
                    {show_lines.iter().map(|l| view! { <p>{l.clone()}</p> }).collect_view()}
                    <p class="show-112">"112"</p>
                    <button class="btn btn-light" type="button" on:click=move |_| show.set(false)>{move || tr("common.close")}</button>
                </div>
            </Show>
        </div>
    }
}
