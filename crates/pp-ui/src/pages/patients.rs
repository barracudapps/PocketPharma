//! Professional profile: patient list and patient record.

use chrono::NaiveDate;
use leptos::prelude::*;
use pp_core::alerts::{self, Alert, Severity};
use pp_core::merge::MergeReport;
use pp_core::model::{new_id, DosageForm, Patient, Pharmacy, Regimen, StockItem};
use pp_core::share::{self, Kind, Package, SharedRegimen};

use crate::components::{
    alert_text, parse_f64, severity_class, severity_key, Confirm, Empty, Icon, Modal, PageHeader,
    TextArea, TextField,
};
use crate::pages::merge::{CodeInput, CodeView, MergeTarget, MergeView};
use crate::state::{fmt_date, now, state, tr, tr_now, trf, Page};

fn label(key: &'static str) -> Signal<String> {
    Signal::derive(move || tr(key))
}

/// Critical + warning alerts of a patient's cabinet.
fn patient_alerts(p: &Patient, today: NaiveDate, warn_days: u32) -> Vec<Alert> {
    let mut a = alerts::pharmacy_alerts(&p.pharmacy, today, warn_days);
    a.extend(alerts::duplicate_alerts(&p.pharmacy, &p.regimens, today));
    a.retain(|x| x.severity != Severity::Info);
    a
}

fn alias_label(s: &SharedRegimen) -> String {
    match s.person_age {
        Some(n) => format!(
            "{} ({})",
            s.person_alias,
            tr_now("pro.age_years").replace("{n}", &n.to_string())
        ),
        None => s.person_alias.clone(),
    }
}

fn convert_regimens(pkg: &Package, map: Option<&MergeReport>) -> Vec<Regimen> {
    pkg.regimens
        .iter()
        .map(|s| {
            let item = match map {
                Some(r) => s.item_id.as_ref().and_then(|i| r.id_map.get(i).cloned()),
                None => s.item_id.clone(),
            };
            share::shared_regimen_to_local(s, &alias_label(s), item, "")
        })
        .collect()
}

#[component]
pub fn PatientsPage() -> impl IntoView {
    let st = state();
    let open = RwSignal::new(false);
    let pkg: RwSignal<Option<Package>> = RwSignal::new(None);
    let existing_mode = RwSignal::new(false);
    let new_label = RwSignal::new(String::new());
    let existing_id = RwSignal::new(String::new());

    let list = move || {
        st.tick.track();
        let today = now().date();
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    v.patients
                        .iter()
                        .map(|p| {
                            (
                                p.id.clone(),
                                p.label.clone(),
                                p.pharmacy.items.len(),
                                p.last_import,
                                patient_alerts(p, today, v.settings.expiry_warning_days).len(),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };
    let patients_short = move || {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    v.patients
                        .iter()
                        .map(|p| (p.id.clone(), p.label.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };

    let on_code = Callback::new(move |t: String| match share::decode(&t) {
        Ok(p) if p.kind == Kind::Anonymised => pkg.set(Some(p)),
        Ok(_) => st.toast(tr_now("error.format")),
        Err(e) => st.toast(tr_now(e.key())),
    });
    let open_import = move |_| {
        pkg.set(None);
        new_label.set(String::new());
        existing_mode.set(false);
        existing_id.set(
            st.vault
                .with_untracked(|v| {
                    v.as_ref()
                        .and_then(|v| v.patients.first().map(|p| p.id.clone()))
                })
                .unwrap_or_default(),
        );
        open.set(true);
    };
    let create_new = move |_| {
        let lbl = new_label.get_untracked().trim().to_string();
        if lbl.is_empty() {
            st.toast(tr_now("pro.patient_label_required"));
            return;
        }
        let Some(p) = pkg.get_untracked() else { return };
        let patient = Patient {
            id: new_id(),
            label: lbl,
            notes: String::new(),
            pharmacy: Pharmacy {
                items: p.items.clone(),
                ..Pharmacy::new("")
            },
            regimens: convert_regimens(&p, None),
            last_import: Some(now()),
        };
        st.mutate(|v| v.patients.push(patient));
        st.toast(tr_now("common.saved"));
        open.set(false);
    };

    view! {
        <div class="page">
            <PageHeader title=label("nav.patients")>
                <button class="btn btn-small btn-primary" type="button" on:click=open_import>
                    <Icon name="plus"/>{move || tr("pro.import")}
                </button>
            </PageHeader>
            {move || {
                let l = list();
                if l.is_empty() {
                    view! { <Empty text=label("pro.empty") art="art/empty-caregivers.webp"/> }.into_any()
                } else {
                    view! {
                        <ul class="list">
                            {l.into_iter().map(|(id, lbl, count, last, n_alerts)| view! {
                                <li class="list-item">
                                    <button class="list-btn" type="button" on:click=move |_| st.go(Page::Patient(id.clone()))>
                                        <Icon name="users"/>
                                        <span class="grow">
                                            <strong>{lbl}</strong>
                                            <span class="muted small">
                                                {trf("pro.items_count", &[("count", &count.to_string())])}
                                                {last.map(|d| format!(" · {}", trf("pro.last_import", &[("date", &fmt_date(d.date()))])))}
                                            </span>
                                        </span>
                                        {(n_alerts > 0).then(|| view! {
                                            <span class="badge badge-warn">{trf("pro.alerts_count", &[("count", &n_alerts.to_string())])}</span>
                                        })}
                                    </button>
                                </li>
                            }).collect_view()}
                        </ul>
                    }.into_any()
                }
            }}
            <Modal open=open title=label("pro.import")>
                <div class="stack">
                    <CodeInput on_code=on_code/>
                    {move || pkg.get().map(|p| {
                        let items = p.items.clone();
                        let p = StoredValue::new(p);
                        let on_done = Callback::new(move |report: MergeReport| {
                            let id = existing_id.get_untracked();
                            let p = p.get_value();
                            let regs = convert_regimens(&p, Some(&report));
                            st.mutate(|v| {
                                if let Some(pt) = v.patients.iter_mut().find(|x| x.id == id) {
                                    pt.regimens = regs;
                                    pt.last_import = Some(now());
                                }
                            });
                            open.set(false);
                        });
                        let has_patients = !patients_short().is_empty();
                        view! {
                            <div class="stack">
                                <div class="seg" role="group">
                                    <button class="chip" type="button" class:on=move || !existing_mode.get()
                                        aria-pressed=move || (!existing_mode.get()).to_string()
                                        on:click=move |_| existing_mode.set(false)>{move || tr("pro.new_patient")}</button>
                                    {has_patients.then(|| view! {
                                        <button class="chip" type="button" class:on=move || existing_mode.get()
                                            aria-pressed=move || existing_mode.get().to_string()
                                            on:click=move |_| existing_mode.set(true)>{move || tr("pro.update_existing")}</button>
                                    })}
                                </div>
                                {move || if existing_mode.get() {
                                    let items = items.clone();
                                    view! {
                                        <div class="stack">
                                            <div class="field">
                                                <label for="existing-patient">{move || tr("pro.update_existing")}</label>
                                                <select id="existing-patient" on:change=move |ev| existing_id.set(event_target_value(&ev))>
                                                    {patients_short().into_iter().map(|(id, l)| {
                                                        let id2 = id.clone();
                                                        view! { <option value=id selected=move || existing_id.get() == id2>{l}</option> }
                                                    }).collect_view()}
                                                </select>
                                            </div>
                                            {move || {
                                                let id = existing_id.get();
                                                view! { <MergeView incoming=items.clone() target=MergeTarget::Patient(id) on_done=on_done/> }
                                            }}
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="stack">
                                            <TextField label=label("field.label") hint=label("field.label_hint") value=new_label required=true/>
                                            <button class="btn btn-primary" type="button" on:click=create_new>{move || tr("common.import")}</button>
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }
                    })}
                </div>
            </Modal>
        </div>
    }
}

fn with_patient<R>(id: &str, f: impl FnOnce(&Patient) -> R) -> Option<R> {
    state().vault.with(|v| {
        v.as_ref()
            .and_then(|v| v.patients.iter().find(|p| p.id == id))
            .map(f)
    })
}

fn update_patient(id: &str, f: impl FnOnce(&mut Patient)) {
    state().mutate(|v| {
        if let Some(p) = v.patients.iter_mut().find(|p| p.id == id) {
            f(p);
        }
    });
}

#[component]
pub fn PatientPage(id: String) -> impl IntoView {
    let st = state();
    let id = StoredValue::new(id);
    let cur_label = move || with_patient(&id.get_value(), |p| p.label.clone()).unwrap_or_default();
    let (init_label, init_notes) =
        with_patient(&id.get_value(), |p| (p.label.clone(), p.notes.clone())).unwrap_or_default();
    let label_sig = RwSignal::new(init_label);
    let notes_sig = RwSignal::new(init_notes);

    let save_record = move |_| {
        let l = label_sig.get_untracked().trim().to_string();
        if l.is_empty() {
            st.toast(tr_now("pro.patient_label_required"));
            return;
        }
        let n = notes_sig.get_untracked();
        update_patient(&id.get_value(), |p| {
            p.label = l;
            p.notes = n;
        });
        st.toast(tr_now("common.saved"));
    };

    // ---- alerts
    let alert_list = move || {
        st.tick.track();
        let today = now().date();
        st.vault
            .with(|v| {
                let v = v.as_ref()?;
                let p = v.patients.iter().find(|p| p.id == id.get_value())?;
                Some(patient_alerts(p, today, v.settings.expiry_warning_days))
            })
            .unwrap_or_default()
    };

    // ---- item editor
    let item_open = RwSignal::new(false);
    let editing: RwSignal<Option<String>> = RwSignal::new(None);
    let f_name = RwSignal::new(String::new());
    let f_ingr = RwSignal::new(String::new());
    let f_strength = RwSignal::new(String::new());
    let f_form = RwSignal::new(0usize);
    let f_qty = RwSignal::new(String::new());
    let f_expiry = RwSignal::new(String::new());
    let f_batch = RwSignal::new(String::new());
    let f_notes = RwSignal::new(String::new());
    let f_max = RwSignal::new(String::new());
    let f_rx = RwSignal::new(false);

    let open_item = move |item: Option<StockItem>| {
        let it = item.clone().unwrap_or_else(|| StockItem::new("", now()));
        editing.set(item.map(|i| i.id));
        f_name.set(it.name.clone());
        f_ingr.set(it.ingredients.join(", "));
        f_strength.set(it.strength.clone());
        f_form.set(
            DosageForm::ALL
                .iter()
                .position(|f| *f == it.form)
                .unwrap_or(0),
        );
        f_qty.set(if item_is_new(&it) {
            String::new()
        } else {
            crate::state::fmt_num(it.quantity)
        });
        f_expiry.set(
            it.expiry
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default(),
        );
        f_batch.set(it.batch.clone());
        f_notes.set(it.notes.clone());
        f_max.set(
            it.max_units_per_day
                .map(crate::state::fmt_num)
                .unwrap_or_default(),
        );
        f_rx.set(it.prescription_only);
        item_open.set(true);
    };
    let save_item = move |_| {
        let name = f_name.get_untracked().trim().to_string();
        if name.is_empty() {
            st.toast(tr_now("error.required"));
            return;
        }
        let ingredients: Vec<String> = f_ingr
            .get_untracked()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let strength = f_strength.get_untracked().trim().to_string();
        let form = DosageForm::ALL
            .get(f_form.get_untracked())
            .copied()
            .unwrap_or_default();
        let qty = parse_f64(&f_qty.get_untracked()).unwrap_or(0.0);
        let expiry = NaiveDate::parse_from_str(f_expiry.get_untracked().trim(), "%Y-%m-%d").ok();
        let batch = f_batch.get_untracked().trim().to_string();
        let notes = f_notes.get_untracked();
        let max = parse_f64(&f_max.get_untracked());
        let rx = f_rx.get_untracked();
        let edit_id = editing.get_untracked();
        update_patient(&id.get_value(), |p| {
            let apply = |it: &mut StockItem| {
                it.name = name;
                it.ingredients = ingredients;
                it.strength = strength;
                it.form = form;
                it.quantity = qty;
                it.expiry = expiry;
                it.batch = batch;
                it.notes = notes;
                it.max_units_per_day = max;
                it.prescription_only = rx;
                it.updated_at = now();
            };
            match edit_id.as_deref().and_then(|e| p.pharmacy.item_mut(e)) {
                Some(it) => apply(it),
                None => {
                    let mut it = StockItem::new("", now());
                    apply(&mut it);
                    p.pharmacy.items.push(it);
                }
            }
        });
        item_open.set(false);
    };
    let items =
        move || with_patient(&id.get_value(), |p| p.pharmacy.items.clone()).unwrap_or_default();
    let del_item_open = RwSignal::new(false);
    let del_item: RwSignal<String> = RwSignal::new(String::new());
    let regimens =
        move || with_patient(&id.get_value(), |p| p.regimens.clone()).unwrap_or_default();

    // ---- update for the patient
    let message = RwSignal::new(String::new());
    let code: RwSignal<Option<String>> = RwSignal::new(None);
    let generate = move |_| {
        let from = st
            .vault
            .with_untracked(|v| {
                v.as_ref().map(|v| {
                    let (n, s) = (v.profile.display_name.trim(), v.profile.specialty.trim());
                    match (n.is_empty(), s.is_empty()) {
                        (false, false) => format!("{n} – {s}"),
                        (false, true) => n.to_string(),
                        (true, false) => s.to_string(),
                        _ => String::new(),
                    }
                })
            })
            .unwrap_or_default();
        let Some((items, regs)) = with_patient(&id.get_value(), |p| {
            (p.pharmacy.items.clone(), p.regimens.clone())
        }) else {
            return;
        };
        let regimens = regs
            .into_iter()
            .map(|r| SharedRegimen {
                person_alias: r.person_id,
                person_age: None,
                item_id: r.item_id,
                medicine_name: r.medicine_name,
                dose: r.dose,
                frequency: r.frequency,
                start: r.start,
                end: r.end,
                instructions: r.instructions,
            })
            .collect();
        let pkg = Package {
            kind: Kind::ProUpdate,
            created_at: now(),
            from,
            message: message.get_untracked(),
            items,
            regimens,
        };
        match share::encode(&pkg) {
            Ok(c) => code.set(Some(c)),
            Err(e) => st.toast(tr_now(e.key())),
        }
    };

    // ---- deletion (double validation)
    let del1 = RwSignal::new(false);
    let del2 = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let purge = move |_| {
        let pid = id.get_value();
        del2.set(false);
        st.mutate(|v| {
            v.purge_patient(&pid);
        });
        st.toast(tr_now("pro.deleted"));
        st.tab(Page::Patients);
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(cur_label) back=true/>
            <section class="section stack">
                <TextField label=label("field.label") hint=label("field.label_hint") value=label_sig required=true/>
                <TextArea label=label("pro.notes") value=notes_sig rows=4/>
                <button class="btn btn-primary" type="button" on:click=save_record>{move || tr("common.save")}</button>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("pro.alerts")}</h2>
                <ul class="stack">
                    {move || alert_list().into_iter().map(|a| {
                        let sev = a.severity;
                        view! {
                            <li class=format!("alert-card {}", severity_class(sev))>
                                <span class="sev-badge">{move || tr(severity_key(sev))}</span>
                                <p class="alert-text">{move || alert_text(&a)}</p>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </section>

            <section class="section stack">
                <div class="row between">
                    <h2 class="section-title">{move || tr("pro.cabinet")}</h2>
                    <button class="btn btn-small" type="button" on:click=move |_| open_item(None)>
                        <Icon name="plus"/>{move || tr("common.add")}
                    </button>
                </div>
                <ul class="list">
                    {move || items().into_iter().map(|it| {
                        let it2 = it.clone();
                        let did = it.id.clone();
                        let name = it.name.clone();
                        view! {
                            <li class="list-item row between">
                                <button class="list-btn" type="button" on:click=move |_| open_item(Some(it2.clone()))>
                                    <span class="grow">
                                        <strong>{it.name.clone()}</strong>
                                        <span class="muted small">
                                            {it.strength.clone()}" · "{crate::state::fmt_num(it.quantity)}
                                            {it.expiry.map(|d| format!(" · {}", fmt_date(d)))}
                                        </span>
                                    </span>
                                </button>
                                <button class="icon-btn" type="button" aria-label=move || format!("{} {}", tr("common.delete"), name)
                                    on:click=move |_| { del_item.set(did.clone()); del_item_open.set(true); }>
                                    <Icon name="trash"/>
                                </button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("nav.treatments")}</h2>
                <ul class="list">
                    {move || regimens().into_iter().map(|r| {
                        let rid = r.id.clone();
                        let name = r.medicine_name.clone();
                        let period = match r.end {
                            Some(e) => format!("{} → {}", fmt_date(r.start), fmt_date(e)),
                            None => fmt_date(r.start),
                        };
                        view! {
                            <li class="list-item row between">
                                <span>
                                    <strong>{r.medicine_name.clone()}</strong>" × "{crate::state::fmt_num(r.dose)}<br/>
                                    <span class="muted small">{r.person_id.clone()}" · "{period}</span>
                                </span>
                                <button class="icon-btn" type="button" aria-label=move || format!("{} {}", tr("common.delete"), name)
                                    on:click=move |_| {
                                        let rid = rid.clone();
                                        update_patient(&id.get_value(), |p| p.regimens.retain(|x| x.id != rid));
                                    }>
                                    <Icon name="trash"/>
                                </button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("pro.send_update")}</h2>
                <TextArea label=label("pro.update_message") value=message rows=3/>
                <button class="btn btn-primary" type="button" on:click=generate>{move || tr("share.generate")}</button>
                {move || code.get().map(|c| view! { <CodeView code=c file_name="pocketpharma-update.ppu".to_string()/> })}
            </section>

            <section class="section danger-zone stack">
                <h2 class="section-title">{move || tr("pro.delete_patient")}</h2>
                <button class="btn btn-danger" type="button" on:click=move |_| del1.set(true)>
                    <Icon name="trash"/>{move || tr("pro.delete_patient")}
                </button>
            </section>

            <Confirm open=del1 danger=true
                message=Signal::derive(move || trf("pro.delete_step1", &[("label", &cur_label())]))
                confirm_label=label("common.confirm")
                on_confirm=move || { typed.set(String::new()); del2.set(true); }/>
            <Modal open=del2 title=label("pro.delete_patient")>
                <div class="stack">
                    <TextField label=Signal::derive(move || trf("pro.delete_step2", &[("label", &cur_label())])) value=typed/>
                    <div class="row end gap">
                        <button class="btn" type="button" on:click=move |_| del2.set(false)>{move || tr("common.cancel")}</button>
                        <button class="btn btn-danger" type="button" on:click=purge
                            disabled=move || typed.get() != cur_label()>{move || tr("pro.delete_patient")}</button>
                    </div>
                </div>
            </Modal>

            <Confirm open=del_item_open danger=true
                message=label("pro.delete_item_confirm") confirm_label=label("common.delete")
                on_confirm=move || {
                    let did = del_item.get_untracked();
                    update_patient(&id.get_value(), |p| p.pharmacy.items.retain(|x| x.id != did));
                }/>

            <Modal open=item_open title=label("pro.cabinet")>
                <div class="stack">
                    <TextField label=label("field.name") value=f_name required=true/>
                    <TextField label=label("field.ingredients") hint=label("field.ingredients_hint") value=f_ingr/>
                    <TextField label=label("field.strength") hint=label("field.strength_hint") value=f_strength/>
                    <div class="field">
                        <label for="pi-form">{move || tr("field.form")}</label>
                        <select id="pi-form" on:change=move |ev| f_form.set(event_target_value(&ev).parse().unwrap_or(0))>
                            {DosageForm::ALL.iter().enumerate().map(|(i, f)| {
                                let key = f.key();
                                view! { <option value=i.to_string() selected=move || f_form.get() == i>{move || tr(key)}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <TextField label=label("field.quantity") value=f_qty inputmode="decimal"/>
                    <TextField label=label("field.expiry") value=f_expiry kind="date"/>
                    <TextField label=label("field.batch") value=f_batch/>
                    <TextArea label=label("field.notes") value=f_notes rows=2/>
                    <TextField label=label("field.max_units_per_day") value=f_max inputmode="decimal"/>
                    <crate::components::Toggle label=label("field.prescription_only") value=f_rx/>
                    <div class="row end gap">
                        <button class="btn" type="button" on:click=move |_| item_open.set(false)>{move || tr("common.cancel")}</button>
                        <button class="btn btn-primary" type="button" on:click=save_item>{move || tr("common.save")}</button>
                    </div>
                </div>
            </Modal>
        </div>
    }
}

fn item_is_new(it: &StockItem) -> bool {
    it.name.is_empty()
}
