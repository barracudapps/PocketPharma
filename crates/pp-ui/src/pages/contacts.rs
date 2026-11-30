use leptos::prelude::*;
use pp_core::model::{new_id, Contact};

use crate::bridge;
use crate::components::{Confirm, Empty, Icon, Modal, PageHeader, TextArea, TextField, Toggle};
use crate::state::{state, tr, tr_now, trf};

const SPECS: [&str; 13] = [
    "gp",
    "pharmacist",
    "paediatrician",
    "dentist",
    "radiologist",
    "psychiatrist",
    "psychologist",
    "cardiologist",
    "gynaecologist",
    "dermatologist",
    "physiotherapist",
    "nurse",
    "other",
];

fn specialty_label(s: &str) -> String {
    if SPECS.contains(&s) {
        tr(&format!("spec.{s}"))
    } else {
        s.to_string()
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn hue(name: &str) -> String {
    let h: u32 = name
        .bytes()
        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32))
        % 360;
    format!("hsl({h} 45% 38%)")
}

#[component]
pub fn ContactsPage() -> impl IntoView {
    let st = state();
    let open = RwSignal::new(false);
    let confirm = RwSignal::new(false);
    let edit_id = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let spec = RwSignal::new("gp".to_string());
    let other = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let address = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let fav = RwSignal::new(false);

    let list = Memo::new(move |_| {
        let mut l: Vec<Contact> = st
            .vault
            .with(|v| v.as_ref().map(|v| v.contacts.clone()).unwrap_or_default());
        l.sort_by(|a, b| {
            b.favorite
                .cmp(&a.favorite)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        l
    });

    let open_new = move || {
        edit_id.set(None);
        name.set(String::new());
        spec.set("gp".into());
        other.set(String::new());
        phone.set(String::new());
        email.set(String::new());
        address.set(String::new());
        notes.set(String::new());
        fav.set(false);
        open.set(true);
    };
    let open_edit = move |c: Contact| {
        edit_id.set(Some(c.id.clone()));
        name.set(c.name.clone());
        if SPECS.contains(&c.specialty.as_str()) {
            spec.set(c.specialty.clone());
            other.set(String::new());
        } else {
            spec.set("other".into());
            other.set(c.specialty.clone());
        }
        phone.set(c.phone.clone());
        email.set(c.email.clone());
        address.set(c.address.clone());
        notes.set(c.notes.clone());
        fav.set(c.favorite);
        open.set(true);
    };
    let save = move || {
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            st.toast(tr_now("contacts.name_required"));
            return;
        }
        let s = spec.get_untracked();
        let specialty = if s == "other" {
            other.get_untracked().trim().to_string()
        } else {
            s
        };
        let specialty = if specialty.is_empty() {
            "other".to_string()
        } else {
            specialty
        };
        let id = edit_id.get_untracked().unwrap_or_else(new_id);
        let c = Contact {
            id: id.clone(),
            name: n,
            specialty,
            phone: phone.get_untracked().trim().to_string(),
            email: email.get_untracked().trim().to_string(),
            address: address.get_untracked().trim().to_string(),
            notes: notes.get_untracked().trim().to_string(),
            favorite: fav.get_untracked(),
        };
        st.mutate(move |v| {
            if let Some(x) = v.contacts.iter_mut().find(|x| x.id == id) {
                *x = c;
            } else {
                v.contacts.push(c);
            }
        });
        open.set(false);
        st.toast(tr_now("common.saved"));
    };
    let delete = move || {
        if let Some(id) = edit_id.get_untracked() {
            st.mutate(move |v| v.contacts.retain(|c| c.id != id));
            open.set(false);
        }
    };
    let toggle_fav = move |id: String| {
        st.mutate(move |v| {
            if let Some(c) = v.contacts.iter_mut().find(|c| c.id == id) {
                c.favorite = !c.favorite;
            }
        });
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("contacts.title")) back=true>
                <button class="icon-btn" type="button" aria-label=move || tr("contacts.add") on:click=move |_| open_new()>
                    <Icon name="plus"/>
                </button>
            </PageHeader>
            {move || {
                let l = list.get();
                if l.is_empty() {
                    view! { <Empty text=Signal::derive(move || tr("contacts.empty")) icon="phone"/> }.into_any()
                } else {
                    view! {
                        <ul class="list">
                            {l.into_iter().map(|c| {
                                let c_edit = c.clone();
                                let id = c.id.clone();
                                let is_fav = c.favorite;
                                let tel = c.phone.split_whitespace().collect::<String>();
                                let mail = c.email.clone();
                                let spec_txt = specialty_label(&c.specialty);
                                let bg = hue(&c.name);
                                let ini = initials(&c.name);
                                let name_txt = c.name.clone();
                                let n1 = c.name.clone();
                                let n2 = c.name.clone();
                                let n3 = c.name.clone();
                                view! {
                                    <li class="list-item contact-row">
                                        <button class="list-btn" type="button" on:click=move |_| open_edit(c_edit.clone())>
                                            <span class="avatar" style:background=bg aria-hidden="true">{ini}</span>
                                            <span class="grow">
                                                <strong>{name_txt}</strong>
                                                <span class="muted small">{spec_txt}</span>
                                            </span>
                                        </button>
                                        <div class="row gap">
                                            {(!tel.is_empty()).then(|| {
                                                let url = format!("tel:{tel}");
                                                view! {
                                                    <button class="btn btn-primary" type="button"
                                                        aria-label=move || format!("{} {}", tr("common.call"), n1)
                                                        on:click=move |_| bridge::open_url(url.clone())>
                                                        <Icon name="phone"/>
                                                    </button>
                                                }
                                            })}
                                            {(!mail.is_empty()).then(|| {
                                                let url = format!("mailto:{mail}");
                                                view! {
                                                    <button class="icon-btn" type="button"
                                                        aria-label=move || format!("{} {}", tr("common.email"), n2)
                                                        on:click=move |_| bridge::open_url(url.clone())>
                                                        <Icon name="mail"/>
                                                    </button>
                                                }
                                            })}
                                            <button class="icon-btn" type="button" aria-pressed=is_fav.to_string()
                                                aria-label=move || format!("{}: {}", tr("contacts.favorite"), n3)
                                                on:click=move |_| toggle_fav(id.clone())>
                                                <Icon name="star"/>
                                            </button>
                                        </div>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }
            }}
            <Modal open=open title=Signal::derive(move || tr("contacts.title"))>
                <form class="stack" on:submit=move |ev| { ev.prevent_default(); save(); }>
                    <TextField label=Signal::derive(move || tr("contacts.name")) value=name required=true/>
                    <div class="field">
                        <label for="ct-spec">{move || tr("contacts.specialty")}</label>
                        <select id="ct-spec" prop:value=move || spec.get()
                            on:change=move |ev| spec.set(event_target_value(&ev))>
                            {SPECS.iter().map(|k| {
                                let k = *k;
                                view! { <option value=k selected=move || spec.get() == k>{move || tr(&format!("spec.{k}"))}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <Show when=move || spec.get() == "other">
                        <TextField label=Signal::derive(move || tr("contacts.specialty_other")) value=other/>
                    </Show>
                    <TextField label=Signal::derive(move || tr("contacts.phone")) value=phone kind="tel" inputmode="tel"/>
                    <TextField label=Signal::derive(move || tr("common.email")) value=email kind="email" inputmode="email"/>
                    <TextField label=Signal::derive(move || tr("contacts.address")) value=address/>
                    <TextArea label=Signal::derive(move || tr("contacts.notes")) value=notes/>
                    <Toggle label=Signal::derive(move || tr("contacts.favorite")) value=fav/>
                    <div class="row between gap">
                        {move || edit_id.get().is_some().then(|| view! {
                            <button class="btn btn-danger" type="button" on:click=move |_| confirm.set(true)>
                                <Icon name="trash"/>{move || tr("common.delete")}
                            </button>
                        })}
                        <button class="btn btn-primary" type="submit">{move || tr("common.save")}</button>
                    </div>
                </form>
            </Modal>
            <Confirm open=confirm danger=true
                message=Signal::derive(move || trf("contacts.delete_confirm", &[("name", name.get().as_str())]))
                confirm_label=Signal::derive(move || tr("common.delete"))
                on_confirm=delete/>
        </div>
    }
}
