use leptos::prelude::*;
use pp_core::kb::{advise, kb, Situation};
use pp_core::model::Person;

use crate::bridge;
use crate::components::Icon;
use crate::components::PageHeader;
use crate::state::{now, state, tr, trf, Page};

fn toggle(sig: RwSignal<Vec<String>>, id: &str) {
    sig.update(|v| {
        if let Some(p) = v.iter().position(|x| x == id) {
            v.remove(p);
        } else {
            v.push(id.to_string());
        }
    });
}

#[component]
pub fn SymptomsPage() -> impl IntoView {
    let st = state();
    let selected = RwSignal::new(Vec::<String>::new());
    let conds = RwSignal::new(Vec::<String>::new());
    let query = RwSignal::new(String::new());
    let people: Vec<Person> = st
        .vault
        .with_untracked(|v| v.as_ref().map(|v| v.people.clone()).unwrap_or_default());
    let default_person = people
        .iter()
        .find(|p| p.is_self)
        .or(people.first())
        .map(|p| p.id.clone());
    let person = RwSignal::new(default_person);
    let people = StoredValue::new(people);
    // Pre-select the conditions declared on the person's emergency card.
    Effect::new(move |_| {
        let id = person.get();
        let declared = people.with_value(|ps| {
            ps.iter()
                .find(|p| Some(&p.id) == id.as_ref())
                .map(|p| p.conditions.clone())
                .unwrap_or_default()
        });
        conds.set(declared);
    });

    let age = move || -> Option<u32> {
        let id = person.get()?;
        people.with_value(|ps| {
            ps.iter()
                .find(|p| p.id == id)
                .and_then(|p| p.age_years(now().date()))
        })
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("sym.title"))/>
            <div class="disclaimer" role="note">{move || tr("sym.disclaimer")}</div>
            <p>{move || tr("sym.intro")}</p>

            {move || (people.with_value(|p| !p.is_empty())).then(|| view! {
                <section class="section">
                    <h2 class="section-title">{move || tr("sym.for_whom")}</h2>
                    <div class="row wrap gap">
                        {people.with_value(|ps| ps.clone()).into_iter().map(|p| {
                            let id = p.id.clone();
                            let id2 = p.id.clone();
                            view! {
                                <button type="button" aria-pressed=move || (person.get().as_deref() == Some(id.as_str())).to_string()
                                    class=move || if person.get().as_deref() == Some(id2.as_str()) { "chip on" } else { "chip" }
                                    on:click={let id = p.id.clone(); move |_| person.set(Some(id.clone()))}>
                                    {p.name.clone()}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </section>
            })}

            <section class="section">
                <h2 class="section-title">{move || tr("sym.situation")}</h2>
                <div class="row wrap gap">
                    {kb().user_conditions().map(|c| {
                        let c = c.to_string();
                        let c1 = c.clone();
                        let c2 = c.clone();
                        let c3 = c.clone();
                        view! {
                            <button type="button"
                                aria-pressed=move || conds.get().contains(&c1).to_string()
                                class=move || if conds.get().contains(&c2) { "chip on" } else { "chip" }
                                on:click=move |_| toggle(conds, &c3)>
                                {move || tr(&format!("cond.{c}"))}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </section>

            <section class="section">
                <div class="field">
                    <label for="sym-search">{move || tr("common.search")}</label>
                    <input id="sym-search" type="search" placeholder=move || tr("sym.search_placeholder")
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))/>
                </div>
                <div class="row wrap gap">
                    {move || {
                        let lang = st.lang.get();
                        kb().search_symptoms(lang, &query.get()).into_iter().map(|s| {
                            let id = s.id.clone();
                            let id1 = id.clone();
                            let id2 = id.clone();
                            let id3 = id.clone();
                            let base = if s.emergency { "chip danger" } else { "chip" };
                            view! {
                                <button type="button"
                                    aria-pressed=move || selected.get().contains(&id1).to_string()
                                    class=move || if selected.get().contains(&id2) { format!("{base} on") } else { base.to_string() }
                                    on:click=move |_| toggle(selected, &id3)>
                                    {move || tr(&format!("sym.{id}"))}
                                </button>
                            }
                        }).collect_view()
                    }}
                </div>
            </section>

            {move || {
                let sel = selected.get();
                if sel.is_empty() {
                    return view! { <p class="muted">{move || tr("sym.no_selection")}</p> }.into_any();
                }
                let today = now().date();
                let situation = Situation { age_years: age(), conditions: conds.get() };
                let advice = st.vault.with(|v| {
                    let items = v.as_ref().map(|v| v.pharmacy.items.as_slice()).unwrap_or(&[]);
                    advise(&sel, &situation, items, today)
                });
                if advice.emergency {
                    return view! {
                        <div class="emergency" role="alert">
                            <h2>{move || tr("sym.emergency_title")}</h2>
                            <p>{move || tr("sym.emergency_body")}</p>
                            <button class="btn btn-danger btn-block" type="button"
                                on:click=move |_| bridge::open_url("tel:112".into())>
                                <Icon name="phone"/><span>{move || tr("sym.call_112")}</span>
                            </button>
                        </div>
                    }.into_any();
                }
                let is_child = situation.age_years.is_some_and(|a| a < 16);
                let flags = sel.iter().map(|s| {
                    let s = s.clone();
                    let s2 = s.clone();
                    view! { <li><strong>{move || tr(&format!("sym.{s}"))}{": "}</strong>{move || tr(&format!("sym.{s2}.red_flags"))}</li> }
                }).collect_view();
                let cards = advice.suggestions.into_iter().map(|sg| {
                    let blocked = !sg.blocked_by.is_empty();
                    let ing = sg.ingredient_id.clone();
                    let stock: Vec<(String, String)> = st.vault.with(|v| {
                        v.as_ref().map(|v| sg.in_stock.iter().filter_map(|id| v.pharmacy.item(id).map(|i| (i.id.clone(), i.name.clone()))).collect()).unwrap_or_default()
                    });
                    let in_stock = !stock.is_empty();
                    let first_item = stock.first().map(|x| x.0.clone());
                    let reasons = sg.blocked_by.clone();
                    let min_age = sg.min_age;
                    let max = sg.max_daily_mg_adult.filter(|_| !is_child);
                    let warnings = sg.warnings.clone();
                    view! {
                        <li class="card stack" style:opacity=if blocked { "0.75" } else { "1" }>
                            <div class="row between wrap gap">
                                <strong>{move || tr(&format!("ing.{ing}"))}</strong>
                                {if in_stock {
                                    view! { <span class="badge badge-ok">{move || tr("sym.in_stock")}</span> }.into_any()
                                } else {
                                    view! { <span class="badge badge-info">{move || tr("sym.not_in_stock")}</span> }.into_any()
                                }}
                            </div>
                            {blocked.then(|| view! {
                                <div class="stack">
                                    <span class="badge badge-danger">{move || tr("sym.not_for_you")}</span>
                                    <span class="small">{move || {
                                        let ages = min_age.to_string();
                                        let list: Vec<String> = reasons.iter().map(|r| {
                                            if r == "min_age" { trf("sym.min_age", &[("age", ages.as_str())]) } else { tr(&format!("cond.{r}")) }
                                        }).collect();
                                        trf("sym.because", &[("reasons", list.join(", ").as_str())])
                                    }}</span>
                                </div>
                            })}
                            {(!stock.is_empty()).then(|| view! {
                                <div class="row wrap gap">
                                    {stock.into_iter().map(|(id, name)| view! {
                                        <button class="btn btn-small" type="button"
                                            on:click=move |_| st.go(Page::Item(id.clone()))>{name}</button>
                                    }).collect_view()}
                                </div>
                            })}
                            {first_item.map(|id| view! {
                                <button class="btn btn-small" type="button"
                                    on:click=move |_| st.go(Page::TreatmentEdit { id: None, item: Some(id.clone()) })>
                                    <Icon name="plus"/>{move || tr("treat.new")}
                                </button>
                            })}
                            <ul class="small">
                                {warnings.into_iter().map(|w| view! { <li>{move || tr(&format!("warn.{w}"))}</li> }).collect_view()}
                            </ul>
                            {max.map(|mg| view! {
                                <p class="small muted">{move || trf("sym.max_daily", &[("mg", crate::state::fmt_num(mg).as_str())])}</p>
                            })}
                        </li>
                    }
                }).collect_view();
                view! {
                    <section class="section stack">
                        <h2 class="section-title">{move || tr("sym.red_flags")}</h2>
                        <ul class="small">{flags}</ul>
                        <h2 class="section-title">{move || tr("sym.results")}</h2>
                        <ul class="stack list">{cards}</ul>
                        <button class="btn btn-block" type="button" on:click=move |_| st.go(Page::Map)>
                            <Icon name="map"/>{move || tr("sym.ask_pharmacist")}
                        </button>
                    </section>
                }.into_any()
            }}
        </div>
    }
}
