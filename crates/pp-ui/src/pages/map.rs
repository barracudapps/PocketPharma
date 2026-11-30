use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

use crate::bridge;
use crate::components::{Icon, PageHeader};
use crate::state::{state, tr, tr_now, trf};

const CATS: [&str; 5] = ["pharmacy", "hospital", "clinic", "doctors", "dentist"];

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
struct Place {
    name: String,
    lat: f64,
    lon: f64,
    km: f64,
    phone: String,
    address: String,
    category: String,
    opening_hours: String,
    emergency: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Busy,
    Denied,
    Unavailable,
    Done,
}

#[component]
pub fn MapPage() -> impl IntoView {
    let st = state();
    on_cleanup(bridge::mapDestroy);
    let consent = Memo::new(move |_| {
        st.vault
            .with(|v| v.as_ref().is_some_and(|v| v.settings.map_consent))
    });
    let cats = RwSignal::new(vec!["pharmacy".to_string(), "hospital".to_string()]);
    let address = RwSignal::new(String::new());
    let pos = RwSignal::new(None::<(f64, f64)>);
    let places = RwSignal::new(Vec::<Place>::new());
    let status = RwSignal::new(Status::Idle);
    let map_ok = RwSignal::new(false);

    // Run a search around (lat, lon); (re)initialise the map when `init`.
    let run = move |lat: f64, lon: f64, init: bool| {
        pos.set(Some((lat, lon)));
        status.set(Status::Busy);
        let csv = cats.get_untracked().join(",");
        spawn_local(async move {
            if init {
                crate::state::sleep_ms(80).await;
                map_ok.set(bridge::mapInit("pp-map", lat, lon));
            }
            let mut raw = bridge::map_search(&csv, lat, lon, 3000).await;
            let mut list: Vec<Place> = raw
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            if raw.is_some() && list.is_empty() {
                raw = bridge::map_search(&csv, lat, lon, 8000).await;
                list = raw
                    .as_deref()
                    .and_then(|s| serde_json::from_str(s).ok())
                    .unwrap_or_default();
            }
            places.set(list);
            status.set(if raw.is_none() {
                Status::Unavailable
            } else {
                Status::Done
            });
        });
    };

    let locate = move |_| {
        status.set(Status::Busy);
        spawn_local(async move {
            match bridge::get_position().await {
                Some((la, lo)) => run(la, lo, true),
                None => status.set(Status::Denied),
            }
        });
    };
    let find_address = move || {
        let q = address.get_untracked();
        if q.trim().is_empty() {
            return;
        }
        status.set(Status::Busy);
        spawn_local(async move {
            let code = st.lang.get_untracked().code();
            match bridge::geocode_address(q.trim(), code).await {
                Some((la, lo)) => run(la, lo, true),
                None => status.set(Status::Denied),
            }
        });
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("map.title"))/>
            {move || if !consent.get() {
                view! {
                    <div class="card stack">
                        <h2>{move || tr("map.consent_title")}</h2>
                        <p>{move || tr("map.consent_body")}</p>
                        <button class="btn btn-primary" type="button"
                            on:click=move |_| st.mutate(|v| v.settings.map_consent = true)>
                            {move || tr("map.consent_accept")}
                        </button>
                    </div>
                }.into_any()
            } else {
                view! {
                    <section class="section stack">
                        <h2 class="section-title">{move || tr("map.categories")}</h2>
                        <div class="row wrap gap">
                            {CATS.iter().map(|c| {
                                let c = *c;
                                view! {
                                    <button type="button"
                                        aria-pressed=move || cats.get().iter().any(|x| x == c).to_string()
                                        class=move || if cats.get().iter().any(|x| x == c) { "chip on" } else { "chip" }
                                        on:click=move |_| {
                                            cats.update(|v| {
                                                if let Some(p) = v.iter().position(|x| x == c) {
                                                    if v.len() > 1 { v.remove(p); }
                                                } else {
                                                    v.push(c.to_string());
                                                }
                                            });
                                            if let Some((la, lo)) = pos.get_untracked() { run(la, lo, false); }
                                        }>
                                        {move || tr(&format!("map.{c}"))}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <button class="btn btn-primary" type="button" on:click=locate>
                            <Icon name="map"/>{move || tr("map.locate")}
                        </button>
                        <form class="row gap" on:submit=move |ev| { ev.prevent_default(); find_address(); }>
                            <div class="field" style="flex:1">
                                <label for="map-addr">{move || tr("map.address_placeholder")}</label>
                                <input id="map-addr" type="search" autocomplete="street-address"
                                    prop:value=move || address.get()
                                    on:input=move |ev| address.set(event_target_value(&ev))/>
                            </div>
                            <button class="btn" type="submit">
                                <Icon name="search"/>{move || tr("map.search")}
                            </button>
                        </form>
                        <p class="small muted">{move || tr("map.on_duty")}</p>
                    </section>

                    <div id="pp-map" class="map-box" role="region" aria-label=move || tr("map.map_label")
                        style:display=move || if pos.get().is_some() && map_ok.get() { "block" } else { "none" }></div>

                    <section class="section stack" aria-live="polite">
                        {move || match status.get() {
                            Status::Busy => view! { <p class="muted">{tr("map.searching")}</p> }.into_any(),
                            Status::Denied => view! { <p role="alert">{tr("map.location_denied")}</p> }.into_any(),
                            Status::Unavailable => view! { <p role="alert">{tr("map.unavailable")}</p> }.into_any(),
                            Status::Done if places.with(|p| p.is_empty()) => view! { <p>{tr("map.none")}</p> }.into_any(),
                            Status::Done => view! {
                                <h2 class="section-title">
                                    {trf("map.results", &[("count", places.with(|p| p.len()).to_string().as_str())])}
                                </h2>
                            }.into_any(),
                            Status::Idle => ().into_any(),
                        }}
                        <ul class="list">
                            {move || places.get().into_iter().map(|p| {
                                let cat = p.category.clone();
                                let cat2 = p.category.clone();
                                let title = if p.name.is_empty() { None } else { Some(p.name.clone()) };
                                let km = format!("{:.1}", p.km);
                                let tel = p.phone.split_whitespace().collect::<String>();
                                let (la, lo) = (p.lat, p.lon);
                                let emerg = p.emergency;
                                view! {
                                    <li class="list-item card stack">
                                        <strong>{match title {
                                            Some(t) => t.into_any(),
                                            None => (move || tr(&format!("map.{cat2}"))).into_any(),
                                        }}</strong>
                                        <div class="row wrap gap">
                                            <span class="badge badge-info">{move || tr(&format!("map.{cat}"))}</span>
                                            {emerg.then(|| view! { <span class="badge badge-danger">{move || tr("map.emergency_dept")}</span> })}
                                            <span class="small">{move || trf("map.distance", &[("km", km.as_str())])}</span>
                                        </div>
                                        {(!p.address.is_empty()).then(|| view! { <span class="small">{p.address.clone()}</span> })}
                                        {(!p.opening_hours.is_empty()).then(|| view! { <span class="small muted">{p.opening_hours.clone()}</span> })}
                                        <div class="row wrap gap">
                                            {(!tel.is_empty()).then(|| {
                                                let url = format!("tel:{tel}");
                                                view! {
                                                    <button class="btn btn-small btn-primary" type="button"
                                                        on:click=move |_| bridge::open_url(url.clone())>
                                                        <Icon name="phone"/>{move || tr("common.call")}
                                                    </button>
                                                }
                                            })}
                                            <button class="btn btn-small" type="button"
                                                on:click=move |_| bridge::open_url(format!("https://www.openstreetmap.org/directions?route=;{la},{lo}"))>
                                                {move || tr("map.directions")}
                                            </button>
                                            <button class="btn btn-small btn-ghost" type="button"
                                                on:click=move |_| { if map_ok.get_untracked() { bridge::mapFocus(la, lo); bridge::scrollTop(); } else { st.toast(tr_now("map.unavailable")); } }>
                                                {move || tr("map.show")}
                                            </button>
                                        </div>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                        <p class="small muted">{move || tr("map.attribution")}</p>
                    </section>
                }.into_any()
            }}
        </div>
    }
}
