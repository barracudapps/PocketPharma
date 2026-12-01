//! Household members: list, add / edit (modal), delete.

use chrono::NaiveDate;
use leptos::prelude::*;
use pp_core::model::{new_id, Person};

use crate::components::{
    parse_f64, Confirm, Empty, Icon, Modal, PageHeader, TextArea, TextField, Toggle,
};
use crate::state::{fmt_num, now, state, tr, tr_now, trf, Page};
use pp_core::kb::kb;

/// Accessible preset colours (white text on each is >= 4.5:1) with their name keys.
const COLORS: [(&str, &str); 6] = [
    ("#2f7d6d", "people.color_teal"),
    ("#2f5f9e", "people.color_blue"),
    ("#b0392f", "people.color_red"),
    ("#7b4a99", "people.color_purple"),
    ("#8a5a12", "people.color_amber"),
    ("#3f6b2a", "people.color_green"),
];

/// Up to two initials of a name.
fn initials(name: &str) -> String {
    let s: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    if s.is_empty() {
        "?".into()
    } else {
        s.to_uppercase()
    }
}

/// Coloured round avatar with initials (decorative; the name is always shown next to it).
#[component]
pub fn Avatar(name: String, color: String) -> impl IntoView {
    let color = if color.is_empty() {
        COLORS[0].0.to_string()
    } else {
        color
    };
    view! { <span class="avatar" style:background=color aria-hidden="true">{initials(&name)}</span> }
}

#[component]
pub fn PeoplePage() -> impl IntoView {
    let st = state();
    let open = RwSignal::new(false);
    let editing = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let birth = RwSignal::new(String::new());
    let weight = RwSignal::new(String::new());
    let color = RwSignal::new(COLORS[0].0.to_string());
    let allergies = RwSignal::new(String::new());
    let conditions = RwSignal::new(Vec::<String>::new());
    let blood = RwSignal::new(String::new());
    let ice_name = RwSignal::new(String::new());
    let ice_phone = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let text_only = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let del_open = RwSignal::new(false);
    let del_id = RwSignal::new(String::new());
    let del_name = RwSignal::new(String::new());

    let people = move || {
        st.vault
            .with(|v| v.as_ref().map(|v| v.people.clone()).unwrap_or_default())
    };

    let start_edit = move |p: Option<Person>| {
        error.set(None);
        match p {
            Some(p) => {
                editing.set(Some(p.id));
                name.set(p.name);
                birth.set(
                    p.birth_date
                        .map(|d| d.format("%Y-%m-%d").to_string())
                        .unwrap_or_default(),
                );
                weight.set(p.weight_kg.map(fmt_num).unwrap_or_default());
                color.set(if p.color.is_empty() {
                    COLORS[0].0.into()
                } else {
                    p.color
                });
                allergies.set(p.allergies.join(", "));
                conditions.set(p.conditions);
                blood.set(p.blood_type);
                ice_name.set(p.ice_name);
                ice_phone.set(p.ice_phone);
                notes.set(p.medical_notes);
                text_only.set(p.text_only);
            }
            None => {
                // Pick the first preset colour not used yet.
                let used: Vec<String> = st.vault.with_untracked(|v| {
                    v.as_ref()
                        .map(|v| v.people.iter().map(|p| p.color.clone()).collect())
                        .unwrap_or_default()
                });
                let free = COLORS
                    .iter()
                    .find(|(c, _)| !used.iter().any(|u| u == c))
                    .unwrap_or(&COLORS[0]);
                editing.set(None);
                name.set(String::new());
                birth.set(String::new());
                weight.set(String::new());
                color.set(free.0.into());
                allergies.set(String::new());
                conditions.set(vec![]);
                blood.set(String::new());
                ice_name.set(String::new());
                ice_phone.set(String::new());
                notes.set(String::new());
                text_only.set(false);
            }
        }
        open.set(true);
    };

    let save = move || {
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            error.set(Some(tr_now("people.err_name")));
            return;
        }
        let w_txt = weight.get_untracked();
        let w = if w_txt.trim().is_empty() {
            None
        } else {
            match parse_f64(&w_txt).filter(|w| *w > 0.0 && *w < 500.0) {
                Some(w) => Some(w),
                None => {
                    error.set(Some(tr_now("people.err_weight")));
                    return;
                }
            }
        };
        let b = NaiveDate::parse_from_str(&birth.get_untracked(), "%Y-%m-%d").ok();
        let col = color.get_untracked();
        let id = editing.get_untracked();
        let card = (
            allergies
                .get_untracked()
                .split([',', ';'])
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect::<Vec<_>>(),
            conditions.get_untracked(),
            blood.get_untracked(),
            ice_name.get_untracked().trim().to_string(),
            ice_phone.get_untracked().trim().to_string(),
            notes.get_untracked().trim().to_string(),
        );
        let txt_only = text_only.get_untracked();
        let today = now().date();
        let apply = move |p: &mut Person| {
            p.text_only = txt_only;
            let (a, c, b, n, ph, no) = card.clone();
            p.allergies = a;
            p.conditions = c;
            p.blood_type = b;
            p.ice_name = n;
            p.ice_phone = ph;
            p.medical_notes = no;
        };
        st.mutate(move |v| {
            if let Some(p) = id
                .as_deref()
                .and_then(|id| v.people.iter_mut().find(|p| p.id == id))
            {
                p.name = n;
                p.birth_date = b;
                // A new weight is added to the dated history (never overwrites it).
                if let Some(kg) = w {
                    if p.latest_weight().map(|m| m.value) != Some(kg) {
                        p.record_weight(today, kg);
                    }
                }
                p.color = col;
                apply(p);
            } else {
                let mut p = Person {
                    id: new_id(),
                    name: n,
                    birth_date: b,
                    color: col,
                    is_self: false,
                    ..Default::default()
                };
                if let Some(kg) = w {
                    p.record_weight(today, kg);
                }
                apply(&mut p);
                v.people.push(p);
            }
        });
        open.set(false);
        st.toast(tr_now("common.saved"));
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(|| tr("people.title")) back=true>
                <button class="icon-btn" type="button" aria-label=move || tr("people.add") on:click=move |_| start_edit(None)>
                    <Icon name="plus"/>
                </button>
            </PageHeader>

            {move || {
                let list = people();
                if list.is_empty() {
                    return view! { <Empty text=Signal::derive(|| tr("people.add")) icon="users"/> }.into_any();
                }
                let today = now().date();
                view! {
                    <ul class="list">
                        {list.into_iter().map(|p| {
                            let age = p.age_years(today);
                            let child = p.is_child(today);
                            let is_self = p.is_self;
                            let weight_kg = p.weight_kg;
                            let p_edit = p.clone();
                            let (pid_rec, name_rec) = (p.id.clone(), p.name.clone());
                            let (pid, pname) = (p.id.clone(), p.name.clone());
                            view! {
                                <li class="list-item">
                                    <div class="row gap between">
                                        <div class="row gap">
                                            <Avatar name=p.name.clone() color=p.color.clone()/>
                                            <div class="stack">
                                                <strong>{p.name.clone()}</strong>
                                                <span class="muted small">
                                                    {age.map(|a| trf("people.age", &[("years", &a.to_string())]))}
                                                    {(age.is_some() && weight_kg.is_some()).then_some(" · ")}
                                                    {weight_kg.map(|w| format!("{} kg", fmt_num(w)))}
                                                </span>
                                            </div>
                                            {is_self.then(|| view! { <span class="badge badge-info">{move || tr("people.me")}</span> })}
                                        </div>
                                        <div class="row gap">
                                            <button class="icon-btn" type="button" aria-label=move || format!("{}: {}", tr("rec.title"), name_rec)
                                                on:click=move |_| st.go(Page::Person(pid_rec.clone()))>
                                                <Icon name="heart"/>
                                            </button>
                                            <button class="icon-btn" type="button" aria-label=move || format!("{} {}", tr("common.edit"), p_edit.name)
                                                on:click={ let p = p.clone(); move |_| start_edit(Some(p.clone())) }>
                                                <Icon name="file"/>
                                            </button>
                                            {(!is_self).then(|| {
                                                let (pid, pname) = (pid.clone(), pname.clone());
                                                let label = pname.clone();
                                                view! {
                                                    <button class="icon-btn" type="button" aria-label=move || format!("{} {}", tr("common.delete"), label)
                                                        on:click=move |_| {
                                                            del_id.set(pid.clone());
                                                            del_name.set(pname.clone());
                                                            del_open.set(true);
                                                        }>
                                                        <Icon name="trash"/>
                                                    </button>
                                                }
                                            })}
                                        </div>
                                    </div>
                                    {child.then(|| view! { <p class="muted small">{move || tr("people.child_hint")}</p> })}
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}

            <Modal open=open title=Signal::derive(move || if editing.get().is_some() { tr("common.edit") } else { tr("people.add") })>
                <form class="stack" on:submit=move |ev| { ev.prevent_default(); save(); }>
                    <TextField label=Signal::derive(|| tr("field.name")) value=name required=true autocomplete="off"/>
                    <TextField label=Signal::derive(|| tr("field.birth_date")) value=birth kind="date"/>
                    <TextField label=Signal::derive(|| tr("field.weight")) value=weight inputmode="decimal"/>
                    <div class="field">
                        <span id="people-color-label">{move || tr("people.color")}</span>
                        <div class="row gap wrap" role="radiogroup" aria-labelledby="people-color-label">
                            {COLORS.iter().map(|(c, key)| {
                                let c = *c;
                                let key = *key;
                                view! {
                                    <button type="button" role="radio" class="chip" class:on=move || color.get() == c
                                        aria-checked=move || if color.get() == c { "true" } else { "false" }
                                        on:click=move |_| color.set(c.to_string())>
                                        <span class="avatar" style:background=c style:width="1.25rem" style:height="1.25rem" aria-hidden="true"></span>
                                        " "{move || tr(key)}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                    <details class="card" open=move || !allergies.get().is_empty() || !blood.get().is_empty() || text_only.get()>
                        <summary>{move || tr("people.emergency_card")}</summary>
                        <div class="stack">
                            <p class="small muted">{move || tr("people.emergency_card_hint")}</p>
                            <TextField label=Signal::derive(|| tr("field.allergies")) value=allergies autocomplete="off"
                                hint=Signal::derive(|| tr("field.allergies_hint"))/>
                            <div class="field">
                                <span id="people-cond-label">{move || tr("field.conditions")}</span>
                                <div class="seg" role="group" aria-labelledby="people-cond-label">
                                    {kb().user_conditions().filter(|c| *c != "fever_blood_stool").map(|c| {
                                        let c = c.to_string();
                                        let (c1, c2, c3) = (c.clone(), c.clone(), c.clone());
                                        view! {
                                            <button type="button" class="chip" class:on=move || conditions.get().contains(&c1)
                                                aria-pressed=move || conditions.get().contains(&c2).to_string()
                                                on:click=move |_| conditions.update(|v| {
                                                    if let Some(i) = v.iter().position(|x| *x == c3) { v.remove(i); } else { v.push(c3.clone()); }
                                                })>{move || tr(&format!("cond.{c}"))}</button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                            <div class="field">
                                <label for="people-blood">{move || tr("field.blood_type")}</label>
                                <select id="people-blood" on:change=move |ev| blood.set(event_target_value(&ev))>
                                    {["", "A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"].into_iter().map(|b| view! {
                                        <option value=b selected=move || blood.get() == b>{if b.is_empty() { "—" } else { b }}</option>
                                    }).collect_view()}
                                </select>
                            </div>
                            <TextField label=Signal::derive(|| tr("field.ice_name")) value=ice_name autocomplete="off"/>
                            <TextField label=Signal::derive(|| tr("field.ice_phone")) value=ice_phone kind="tel" inputmode="tel" autocomplete="off"/>
                            <TextArea label=Signal::derive(|| tr("field.medical_notes")) value=notes/>
                            <Toggle label=Signal::derive(|| tr("field.text_only")) value=text_only/>
                        </div>
                    </details>
                    {move || error.get().map(|e| view! { <p class="emergency" role="alert">{e}</p> })}
                    <div class="row end gap">
                        <button class="btn" type="button" on:click=move |_| open.set(false)>{move || tr("common.cancel")}</button>
                        <button class="btn btn-primary" type="submit">{move || tr("common.save")}</button>
                    </div>
                </form>
            </Modal>

            <Confirm open=del_open
                message=Signal::derive(move || trf("people.delete_confirm", &[("name", &del_name.get())]))
                confirm_label=Signal::derive(|| tr("common.delete"))
                danger=true
                on_confirm=move || {
                    let id = del_id.get_untracked();
                    st.mutate(move |v| v.remove_person(&id));
                    st.toast(tr_now("common.saved"));
                }/>
        </div>
    }
}
