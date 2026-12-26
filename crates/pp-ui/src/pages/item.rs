//! Medicine sheet: read-only view of a cabinet item with stock, expiry,
//! general ingredient information, duplicates, treatments and intake history.

use leptos::prelude::*;
use pp_core::kb::kb;
use pp_core::model::{IntakeStatus, StockItem};
use pp_core::text::fold;

use crate::bridge;
use crate::components::{
    Confirm, FormArt, Icon, Modal, PageHeader, SamCredit, TextArea, TextField,
};
use crate::pages::people::Avatar;
use crate::pages::treatments::frequency_text;
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf, trf_now, Page};

/// Ingredient keys of an item: knowledge-base ids, or folded free-text names.
fn ingredient_keys(i: &StockItem) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = kb()
        .ingredients_of_item(i)
        .into_iter()
        .map(|k| (k.id.clone(), format!("ing.{}", k.id)))
        .collect();
    for raw in &i.ingredients {
        let key = fold(raw).replace(' ', "_");
        if !key.is_empty() && !out.iter().any(|(k, _)| *k == key) {
            out.push((key, raw.clone()));
        }
    }
    out
}

/// Label of an ingredient key: translated for KB ids, raw text otherwise.
fn ingredient_label(label: &str) -> String {
    if label.starts_with("ing.") {
        tr(label)
    } else {
        label.to_string()
    }
}

#[component]
pub fn ItemPage(id: String) -> impl IntoView {
    let st = state();
    let id = StoredValue::new(id);
    let item = Memo::new(move |_| {
        st.vault.with(|v| {
            v.as_ref()
                .and_then(|v| v.pharmacy.item(&id.get_value()).cloned())
        })
    });
    let ask_delete = RwSignal::new(false);
    let zoom = RwSignal::new(None::<String>);
    let zoom_open = RwSignal::new(false);

    let photo = move |att: Option<String>| -> Option<String> {
        let att = att?;
        st.vault.with_untracked(|v| {
            v.as_ref().and_then(|v| {
                v.attachment(&att)
                    .map(|a| format!("data:{};base64,{}", a.mime, a.data_b64))
            })
        })
    };
    let adjust = move |delta: f64| {
        let iid = id.get_value();
        st.mutate(move |v| {
            if let Some(i) = v.pharmacy.item_mut(&iid) {
                i.quantity = (i.quantity + delta).max(0.0);
                i.updated_at = now();
            }
        });
    };

    view! {
        <div class="page sheet">
            {move || match item.get() {
                None => view! {
                    <PageHeader title=Signal::derive(move || tr("nav.pharmacy")) back=true><span></span></PageHeader>
                    <p class="muted">{move || tr("sheet.missing")}</p>
                }.into_any(),
                Some(it) => {
                    let today = now().date();
                    let unit = tr(it.form.unit_key());
                    let front = photo(it.photo_front.clone());
                    let back_photo = photo(it.photo_back.clone());
                    let subtitle = [it.strength.clone(), tr(it.form.key())]
                        .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                    view! {
                        <PageHeader title=Signal::derive(move || tr("sheet.title")) back=true>
                            <button class="icon-btn" type="button" aria-label=move || tr("common.edit")
                                on:click=move |_| st.go(Page::ItemEdit { id: Some(id.get_value()), scan: None })>
                                <Icon name="edit"/>
                            </button>
                        </PageHeader>
                        <section class="sheet-hero card">
                            {match front.clone() {
                                Some(src) => {
                                    let s2 = src.clone();
                                    view! {
                                        <button class="sheet-photo" type="button" aria-label=move || tr("sheet.zoom")
                                            on:click=move |_| { zoom.set(Some(s2.clone())); zoom_open.set(true); }>
                                            <img src=src alt=""/>
                                        </button>
                                    }.into_any()
                                }
                                None => view! { <FormArt form=it.form size=88/> }.into_any(),
                            }}
                            <div class="grow">
                                <h2 class="sheet-name">{it.name.clone()}</h2>
                                <span class="muted">{subtitle}</span>
                                {(!it.ingredients.is_empty()).then(|| view! {
                                    <span class="small">{it.ingredients.join(", ")}</span>
                                })}
                                <span class="row gap wrap">
                                    {it.prescription_only.then(|| view! { <span class="badge">{move || tr("pharmacy.rx")}</span> })}
                                    {(!it.location.is_empty()).then(|| view! { <span class="badge badge-info">{it.location.clone()}</span> })}
                                    {back_photo.map(|src| view! {
                                        <button class="btn btn-small btn-ghost" type="button"
                                            on:click=move |_| { zoom.set(Some(src.clone())); zoom_open.set(true); }>{move || tr("item.photo_back")}</button>
                                    })}
                                </span>
                            </div>
                        </section>
                        <AllergyBanner item=it.clone()/>
                        <StockCard item=it.clone() unit=unit.clone() adjust=adjust/>
                        <ExpiryCard item=it.clone() today=today/>
                        <DuplicatesCard item=it.clone()/>
                        <IngredientCard item=it.clone() unit=unit.clone()/>
                        <SupplyCard item=it.clone()/>
                        <SideEffectsCard item=it.clone()/>
                        <TreatmentsCard item=it.clone() unit=unit.clone()/>
                        <DetailsCard item=it.clone()/>
                        {
                            // Liens texte « chercher ce code sur… » (sites du pays choisi).
                            let country = st.vault.with_untracked(|v| v.as_ref().map(|v| v.settings.country.clone()).unwrap_or_default());
                            let links = crate::pages::codes::pharmacy_links(&country, &pp_core::gs1::parse(&it.gtin));
                            (!it.gtin.is_empty() && !links.is_empty()).then(|| view! { <crate::pages::codes::PharmacyLinks links=links/> })
                        }
                        {crate::components::is_sam_product(&it.gtin).then(|| view! { <SamCredit/> })}
                        <div class="row gap wrap">
                            <button class="btn btn-primary grow-btn" type="button"
                                on:click=move |_| st.go(Page::TreatmentEdit { id: None, item: Some(id.get_value()) })>
                                <Icon name="plus"/>" "{move || tr("treat.new")}
                            </button>
                            <button class="btn grow-btn" type="button"
                                on:click=move |_| st.go(Page::ItemEdit { id: Some(id.get_value()), scan: None })>
                                <Icon name="edit"/>" "{move || tr("common.edit")}
                            </button>
                        </div>
                        <button class="btn btn-ghost danger-text" type="button" on:click=move |_| ask_delete.set(true)>
                            <Icon name="trash"/>" "{move || tr("common.delete")}
                        </button>
                        <p class="small muted">{move || tr("pharmacy.dispose_hint")}</p>
                    }.into_any()
                }
            }}
            <Modal open=zoom_open title=Signal::derive(move || item.get().map(|i| i.name).unwrap_or_default())>
                {move || zoom.get().map(|src| view! { <img class="zoom-img" src=src alt=""/> })}
            </Modal>
            <Confirm open=ask_delete danger=true
                message=Signal::derive(move || trf("pharmacy.delete_confirm", &[("name", &item.get().map(|i| i.name).unwrap_or_default())]))
                confirm_label=Signal::derive(move || tr("common.delete"))
                on_confirm=move || {
                    let iid = id.get_value();
                    st.mutate(move |v| v.remove_item(&iid));
                    st.toast(tr_now("sheet.deleted"));
                    st.tab(Page::Pharmacy);
                }/>
        </div>
    }
}

/// Household members whose emergency card declares an allergy to this item.
#[component]
fn AllergyBanner(item: StockItem) -> impl IntoView {
    let st = state();
    let hits: Vec<String> = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| {
                v.people
                    .iter()
                    .filter_map(|p| {
                        let a: Vec<&str> = p
                            .allergies
                            .iter()
                            .filter(|a| pp_core::kb::allergy_matches(a, &item))
                            .map(|a| a.as_str())
                            .collect();
                        (!a.is_empty()).then(|| format!("{} ({})", p.name, a.join(", ")))
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    (!hits.is_empty()).then(|| {
        view! {
            <section class="danger-box" role="alert">
                <strong><Icon name="alert"/>" "{trf("sheet.allergy", &[("names", &hits.join(" · "))])}</strong>
            </section>
        }
    })
}

#[component]
fn StockCard(
    item: StockItem,
    unit: String,
    adjust: impl Fn(f64) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let st = state();
    let today = now().date();
    let low = item.low_stock_threshold.is_some_and(|t| item.quantity <= t);
    let pct = item
        .package_size
        .filter(|p| *p > 0.0)
        .map(|p| (item.quantity / p * 100.0).clamp(0.0, 100.0));
    let days = st.vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| pp_core::schedule::days_of_stock_left(v, &item.id, today))
    });
    let qty = trf(
        "pharmacy.quantity",
        &[("qty", &fmt_num(item.quantity)), ("unit", &unit)],
    );
    let of = item
        .package_size
        .map(|p| trf("sheet.of_package", &[("total", &fmt_num(p))]));
    let refill = item.package_size.filter(|p| *p > 0.0);
    let step = if item.form.unit_key().ends_with("ml") {
        5.0
    } else {
        1.0
    };
    view! {
        <section class="card stack" aria-labelledby="sheet-stock">
            <div class="row between">
                <h3 id="sheet-stock" class="card-title">{move || tr("sheet.stock")}</h3>
                {low.then(|| view! { <span class="badge badge-warn">{move || tr("pharmacy.filter_low")}</span> })}
            </div>
            <div class="row between gap">
                <button class="icon-btn round" type="button" aria-label=move || tr("sheet.less") on:click=move |_| adjust(-step)>"−"</button>
                <div class="center grow">
                    <strong class="big-num">{qty}</strong>
                    {of.map(|t| view! { <span class="small muted">{t}</span> })}
                </div>
                <button class="icon-btn round" type="button" aria-label=move || tr("sheet.more") on:click=move |_| adjust(step)>"+"</button>
            </div>
            {pct.map(|p| view! {
                <div class="meter" role="img" aria-label=format!("{}%", p.round())>
                    <span class=if low { "meter-fill warn" } else { "meter-fill" } style:width=format!("{p}%")></span>
                </div>
            })}
            {days.map(|d| view! {
                <p class="small" class:warn-text=d < 7.0>
                    {trf("sheet.days_left", &[("n", &fmt_num(d.floor()))])}
                </p>
            })}
            {refill.map(|p| view! {
                <button class="btn btn-small" type="button" on:click=move |_| adjust(p)>
                    <Icon name="box"/>" "{trf("sheet.refill", &[("n", &fmt_num(p))])}
                </button>
            })}
        </section>
    }
}

#[component]
fn ExpiryCard(item: StockItem, today: chrono::NaiveDate) -> impl IntoView {
    let st = state();
    let warn_days = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| v.settings.expiry_warning_days as i64)
            .unwrap_or(30)
    });
    let (class, text) = match item.expiry {
        None => ("info-box", tr("sheet.no_expiry")),
        Some(e) => {
            let d = (e - today).num_days();
            let date = fmt_date(e);
            if d < 0 {
                (
                    "danger-box",
                    trf(
                        "sheet.expired_since",
                        &[("n", &(-d).to_string()), ("date", &date)],
                    ),
                )
            } else if d == 0 {
                ("danger-box", trf("sheet.expires_today", &[("date", &date)]))
            } else if d <= warn_days {
                (
                    "warn-box",
                    trf(
                        "sheet.expires_in",
                        &[("n", &d.to_string()), ("date", &date)],
                    ),
                )
            } else if d <= 60 {
                (
                    "ok-box",
                    trf(
                        "sheet.expires_in",
                        &[("n", &d.to_string()), ("date", &date)],
                    ),
                )
            } else {
                (
                    "ok-box",
                    trf(
                        "sheet.expires_in_months",
                        &[("n", &(d / 30).to_string()), ("date", &date)],
                    ),
                )
            }
        }
    };
    let expired = item.is_expired(today);
    view! {
        <section class=format!("{class} stack-sm")>
            <strong>{move || tr("field.expiry")}</strong>
            <span>{text}</span>
            {expired.then(|| view! { <span class="small">{move || tr("sheet.expired_advice")}</span> })}
        </section>
    }
}

#[component]
fn DuplicatesCard(item: StockItem) -> impl IntoView {
    let st = state();
    let keys = ingredient_keys(&item);
    let dups: Vec<(String, Vec<(String, String)>)> = st.vault.with_untracked(|v| {
        let Some(v) = v.as_ref() else { return vec![] };
        keys.iter()
            .filter_map(|(k, label)| {
                let others: Vec<(String, String)> = v
                    .pharmacy
                    .items
                    .iter()
                    .filter(|o| o.id != item.id && ingredient_keys(o).iter().any(|(ok, _)| ok == k))
                    .map(|o| (o.id.clone(), o.name.clone()))
                    .collect();
                (!others.is_empty()).then(|| (label.clone(), others))
            })
            .collect()
    });
    (!dups.is_empty()).then(|| {
        view! {
            <section class="warn-box stack-sm" aria-labelledby="sheet-dup">
                <strong id="sheet-dup"><Icon name="alert"/>" "{move || tr("sheet.duplicates")}</strong>
                {dups.into_iter().map(|(label, others)| view! {
                    <p class="small">{trf("sheet.same_ingredient", &[("ingredient", &ingredient_label(&label))])}</p>
                    <div class="row gap wrap">
                        {others.into_iter().map(|(oid, name)| view! {
                            <button class="btn btn-small" type="button" on:click=move |_| st.go(Page::Item(oid.clone()))>{name}</button>
                        }).collect_view()}
                    </div>
                }).collect_view()}
            </section>
        }
    })
}

#[component]
fn IngredientCard(item: StockItem, unit: String) -> impl IntoView {
    let st = state();
    let today = now().date();
    let ings: Vec<_> = kb()
        .ingredients_of_item(&item)
        .into_iter()
        .cloned()
        .collect();
    let people: Vec<(String, Option<u32>, Vec<String>)> = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| {
                v.people
                    .iter()
                    .map(|p| (p.name.clone(), p.age_years(today), p.conditions.clone()))
                    .collect()
            })
            .unwrap_or_default()
    });
    let single = ings.len() == 1;
    let has_kb = !ings.is_empty();
    let user_max = item.max_units_per_day;
    view! {
        <section class="card stack" aria-labelledby="sheet-about">
            <h3 id="sheet-about" class="card-title">{move || tr("sheet.about")}</h3>
            {user_max.map(|m| view! {
                <p class="small"><strong>{trf("sheet.user_max", &[("n", &fmt_num(m)), ("unit", &unit)])}</strong></p>
            })}
            {if ings.is_empty() {
                view! { <p class="small muted">{move || tr("sheet.no_kb")}</p> }.into_any()
            } else {
                ings.into_iter().map(|ing| {
                    let name_key = format!("ing.{}", ing.id);
                    let units = ing.max_daily_mg_adult
                        .zip(item.strength_mg.filter(|s| *s > 0.0 && single))
                        .map(|(max, s)| (max / s).floor());
                    let too_young: Vec<String> = people.iter()
                        .filter(|(_, age, _)| age.is_some_and(|a| a < ing.min_age.max(if ing.avoid_if.iter().any(|c| c == "child") { 16 } else { 0 })))
                        .map(|(n, age, _)| format!("{n} ({})", trf("sheet.age", &[("n", &age.unwrap_or(0).to_string())])))
                        .collect();
                    let avoid: Vec<String> = ing.avoid_if.iter().filter(|c| *c != "child").cloned().collect();
                    // Household members whose emergency card lists one of these conditions.
                    let to_check: Vec<(String, Vec<String>)> = people.iter()
                        .filter_map(|(n, _, conds)| {
                            let hit: Vec<String> = avoid.iter()
                                .filter(|a| conds.iter().any(|c| c == *a || (c == "asthma" && *a == "asthma_nsaid")))
                                .cloned().collect();
                            (!hit.is_empty()).then(|| (n.clone(), hit))
                        })
                        .collect();
                    let unit2 = unit.clone();
                    view! {
                        <div class="ing-block stack-sm">
                            <div class="row between wrap gap">
                                <strong>{move || tr(&name_key)}</strong>
                                {(!ing.atc.is_empty()).then(|| view! { <span class="badge" title="ATC">{ing.atc.clone()}</span> })}
                            </div>
                            <ul class="facts small">
                                {ing.max_daily_mg_adult.map(|mg| view! {
                                    <li>{trf("sym.max_daily", &[("mg", &fmt_num(mg))])}
                                        {units.map(|u| format!(" — {}", trf("sheet.max_units", &[("n", &fmt_num(u)), ("unit", &unit2)])))}
                                    </li>
                                })}
                                {(ing.min_age > 0).then(|| view! { <li>{trf("sheet.min_age", &[("age", &ing.min_age.to_string())])}</li> })}
                            </ul>
                            {(!too_young.is_empty()).then(|| view! {
                                <p class="small danger-text"><Icon name="alert"/>" "{trf("sheet.not_for", &[("names", &too_young.join(", "))])}</p>
                            })}
                            {(!to_check.is_empty()).then(|| view! {
                                <div class="warn-box stack-sm">
                                    {to_check.into_iter().map(|(n, hit)| view! {
                                        <span class="small"><strong>{trf("sheet.check_for", &[("names", &n)])}</strong>{" — "}
                                            {move || hit.iter().map(|c| tr(&format!("cond.{c}"))).collect::<Vec<_>>().join(", ")}</span>
                                    }).collect_view()}
                                </div>
                            })}
                            {(!avoid.is_empty()).then(|| view! {
                                <div class="stack-sm">
                                    <span class="small muted">{move || tr("sheet.avoid_if")}</span>
                                    <div class="row gap wrap">
                                        {avoid.into_iter().map(|c| view! { <span class="badge badge-warn">{move || tr(&format!("cond.{c}"))}</span> }).collect_view()}
                                    </div>
                                </div>
                            })}
                            {(!ing.warnings.is_empty()).then(|| view! {
                                <ul class="small warn-list">
                                    {ing.warnings.iter().cloned().map(|w| view! { <li>{move || tr(&format!("warn.{w}"))}</li> }).collect_view()}
                                </ul>
                            })}
                        </div>
                    }
                }).collect_view().into_any()
            }}
            {has_kb.then(|| view! { <p class="small muted">{move || tr("sheet.leaflet")}</p> })}
        </section>
    }
}

#[component]
fn TreatmentsCard(item: StockItem, unit: String) -> impl IntoView {
    let st = state();
    let today = now().date();
    let (regs, intakes) = st.vault.with_untracked(|v| {
        let Some(v) = v.as_ref() else {
            return (vec![], vec![]);
        };
        let regs: Vec<_> = v
            .regimens
            .iter()
            .filter(|r| r.item_id.as_deref() == Some(item.id.as_str()))
            .map(|r| {
                let p = v.person(&r.person_id);
                (
                    r.clone(),
                    p.map(|p| p.name.clone()).unwrap_or_default(),
                    p.map(|p| p.color.clone()).unwrap_or_default(),
                )
            })
            .collect();
        let mut ins: Vec<_> = v
            .intakes
            .iter()
            .filter(|i| i.item_id.as_deref() == Some(item.id.as_str()))
            .map(|i| {
                (
                    i.clone(),
                    v.person(&i.person_id)
                        .map(|p| p.name.clone())
                        .unwrap_or_default(),
                )
            })
            .collect();
        ins.sort_by_key(|x| std::cmp::Reverse(x.0.at));
        ins.truncate(6);
        (regs, ins)
    });
    view! {
        <section class="card stack" aria-labelledby="sheet-treat">
            <h3 id="sheet-treat" class="card-title">{move || tr("nav.treatments")}</h3>
            {if regs.is_empty() {
                view! { <p class="small muted">{move || tr("sheet.no_treatment")}</p> }.into_any()
            } else {
                view! {
                    <ul class="list compact">
                        {regs.into_iter().map(|(r, name, color)| {
                            let running = r.is_running(today);
                            let dose = trf("pharmacy.quantity", &[("qty", &fmt_num(r.dose)), ("unit", &unit)]);
                            let freq = frequency_text(&r.frequency);
                            view! {
                                <li class="list-item">
                                    <button class="list-btn" type="button" on:click=move |_| st.go(Page::TreatmentEdit { id: Some(r.id.clone()), item: None })>
                                        <Avatar name=name.clone() color=color/>
                                        <span class="grow">
                                            <strong>{name.clone()}</strong>
                                            <span class="small muted">{format!("{dose} · {freq}")}</span>
                                        </span>
                                        <span class=if running { "badge badge-ok" } else { "badge" }>
                                            {move || tr(if running { "sheet.running" } else { "sheet.stopped" })}
                                        </span>
                                    </button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any()
            }}
            {(!intakes.is_empty()).then(|| view! {
                <h4 class="small muted sub-title">{move || tr("sheet.history")}</h4>
                <ul class="history small">
                    {intakes.into_iter().map(|(i, who)| {
                        let taken = i.status == IntakeStatus::Taken;
                        view! {
                            <li class="row gap">
                                <Icon name=if taken { "check" } else { "x" } size=16/>
                                <span class="grow">{format!("{} {} · {who}", fmt_date(i.at.date()), i.at.format("%H:%M"))}</span>
                                <span class="muted">{if taken { trf("pharmacy.quantity", &[("qty", &fmt_num(i.amount)), ("unit", &unit)]) } else { tr("sheet.skipped") }}</span>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            })}
        </section>
    }
}

/// Statut d'approvisionnement officiel (ANSM BDPM, AEMPS CIMA), avec sa date.
#[component]
fn SupplyCard(item: StockItem) -> impl IntoView {
    let st = state();
    let found = (!item.gtin.is_empty())
        .then(|| {
            st.catalogue.with_untracked(|c| {
                c.as_ref()
                    .and_then(|c| c.by_code(&item.gtin))
                    .and_then(|p| p.supply.clone().map(|s| (s, p.country)))
            })
        })
        .flatten();
    found.map(|(s, country)| {
        let source = match country {
            "FR" => "ANSM – BDPM",
            "ES" => "AEMPS – CIMA",
            "BE" => "AFMPS – SAM v2",
            other => other,
        };
        let serious = matches!(
            s.status,
            pp_core::catalogue::SupplyStatus::Shortage | pp_core::catalogue::SupplyStatus::Stopped
        );
        let mut when = vec![];
        if let Some(d) = s.since {
            when.push(trf_now("supply.since", &[("date", &fmt_date(d))]));
        }
        if let Some(d) = s.until {
            when.push(trf_now("supply.until", &[("date", &fmt_date(d))]));
        }
        let as_of = s.as_of.map(fmt_date).unwrap_or_default();
        let url = s.official_url().map(|u| StoredValue::new(u.to_string()));
        let note = (s.official_url().is_none() && !s.note.is_empty()).then(|| s.note.clone());
        let key = s.status.key();
        view! {
            <section class="card stack-sm" class:warn-card=serious aria-labelledby="sheet-supply">
                <h3 id="sheet-supply" class="card-title">{move || tr("supply.title")}</h3>
                <p><strong>{move || tr(key)}</strong>" "{when.join(", ")}</p>
                {note.map(|n| view! { <p class="small">{move || trf("supply.agency_note", &[("note", &n)])}</p> })}
                <p class="muted small">{move || trf("supply.as_of", &[("source", source), ("date", &as_of)])}</p>
                {url.map(|u| view! {
                    <button class="link-btn" type="button" on:click=move |_| crate::bridge::open_url(u.get_value())>
                        {move || tr("supply.official_page")}
                    </button>
                })}
            </section>
        }
    })
}

#[component]
fn DetailsCard(item: StockItem) -> impl IntoView {
    let rows: Vec<(&'static str, String)> = [
        ("field.batch", item.batch.clone()),
        ("field.gtin", item.gtin.clone()),
        ("field.serial", item.serial.clone()),
        (
            "field.package_size",
            item.package_size.map(fmt_num).unwrap_or_default(),
        ),
        (
            "field.strength_mg",
            item.strength_mg.map(fmt_num).unwrap_or_default(),
        ),
        (
            "field.low_stock_threshold",
            item.low_stock_threshold.map(fmt_num).unwrap_or_default(),
        ),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .collect();
    let notes = item.notes.trim().to_string();
    (!rows.is_empty() || !notes.is_empty()).then(|| {
        view! {
            <section class="card stack" aria-labelledby="sheet-details">
                <h3 id="sheet-details" class="card-title">{move || tr("common.details")}</h3>
                <dl class="facts-grid small">
                    {rows.into_iter().map(|(k, v)| view! {
                        <dt>{move || tr(k)}</dt><dd>{v}</dd>
                    }).collect_view()}
                </dl>
                {(!notes.is_empty()).then(|| view! {
                    <div class="stack-sm"><span class="small muted">{move || tr("field.notes")}</span><p class="notes">{notes}</p></div>
                })}
            </section>
        }
    })
}

/// Official leaflet: the catalogue product's page, else the national
/// medicines database (search), else the EMA search.
fn leaflet_link(item: &StockItem) -> (String, bool) {
    let st = state();
    let direct = (!item.gtin.is_empty())
        .then(|| {
            st.catalogue.with_untracked(|c| {
                c.as_ref().and_then(|c| {
                    c.by_code(&item.gtin)
                        .and_then(|p| p.leaflet_url_lang(st.lang.get_untracked().code()))
                })
            })
        })
        .flatten();
    match direct {
        Some(u) => (u, true),
        None => {
            let country = st.vault.with_untracked(|v| {
                v.as_ref()
                    .map(|v| v.settings.country.clone())
                    .unwrap_or_default()
            });
            (
                pp_core::pharmacovigilance::medicines_db_url(&country).to_string(),
                false,
            )
        }
    }
}

/// Frequency bars (visual) + the plain-language band.
#[component]
fn FreqScale(freq: pp_core::sideeffects::Freq) -> impl IntoView {
    let bars = freq.bars();
    view! {
        <span class="freq" title=move || tr(freq.key())>
            <span class="freq-bars" aria-hidden="true">
                {(1..=5u8).map(|i| view! { <span class:on=i <= bars></span> }).collect_view()}
            </span>
            <span class="small muted">{move || tr(freq.key())}</span>
        </span>
    }
}

#[component]
fn SideEffectsCard(item: StockItem) -> impl IntoView {
    let st = state();
    let effects = pp_core::sideeffects::of_item(&item);
    let multi = effects.len() > 1;
    let (leaflet, direct) = leaflet_link(&item);
    let item_id = StoredValue::new(item.id.clone());
    let item_name = StoredValue::new(item.name.clone());
    let known: Vec<String> = {
        // Common, mild effects first: they are what people usually notice.
        let mut all: Vec<&pp_core::sideeffects::Effect> =
            effects.iter().flat_map(|(_, e)| e.iter()).collect();
        all.sort_by_key(|e| (e.serious, e.freq));
        let mut v: Vec<String> = vec![];
        for e in all {
            if !v.contains(&e.effect) {
                v.push(e.effect.clone());
            }
        }
        v
    };
    let known = StoredValue::new(known);
    // "I noticed a side effect" form
    let open = RwSignal::new(false);
    let who = RwSignal::new(String::new());
    let date = RwSignal::new(String::new());
    let which = RwSignal::new(None::<String>);
    let describe = RwSignal::new(String::new());
    let start = move || {
        let today = now().date();
        let default_person = st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| {
                    v.regimens
                        .iter()
                        .find(|r| {
                            r.item_id.as_deref() == Some(item_id.get_value().as_str())
                                && r.is_running(today)
                        })
                        .map(|r| r.person_id.clone())
                        .or_else(|| v.people.iter().find(|p| p.is_self).map(|p| p.id.clone()))
                        .or_else(|| v.people.first().map(|p| p.id.clone()))
                })
                .unwrap_or_default()
        });
        who.set(default_person);
        date.set(today.to_string());
        which.set(None);
        describe.set(String::new());
        open.set(true);
    };
    let save = move || {
        let note = pp_core::model::EffectNote {
            id: pp_core::model::new_id(),
            person_id: who.get_untracked(),
            item_id: Some(item_id.get_value()),
            medicine_name: item_name.get_value(),
            date: chrono::NaiveDate::parse_from_str(&date.get_untracked(), "%Y-%m-%d")
                .unwrap_or_else(|_| now().date()),
            effect: which.get_untracked(),
            description: describe.get_untracked().trim().to_string(),
            reported: false,
        };
        st.mutate(move |v| v.effect_notes.push(note));
        open.set(false);
        st.toast(tr_now("se.saved"));
    };
    let report_url = move || {
        let country = st.vault.with_untracked(|v| {
            v.as_ref()
                .map(|v| v.settings.country.clone())
                .unwrap_or_default()
        });
        let lang = st.lang.get_untracked().code();
        pp_core::pharmacovigilance::report_url_for(&country, lang).to_string()
    };
    let notes = move || {
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    let mut n: Vec<(pp_core::model::EffectNote, String)> = v
                        .effect_notes
                        .iter()
                        .filter(|n| n.item_id.as_deref() == Some(item_id.get_value().as_str()))
                        .map(|n| {
                            (
                                n.clone(),
                                v.person(&n.person_id)
                                    .map(|p| p.name.clone())
                                    .unwrap_or_default(),
                            )
                        })
                        .collect();
                    n.sort_by_key(|x| std::cmp::Reverse(x.0.date));
                    n
                })
                .unwrap_or_default()
        })
    };
    let people = move || {
        st.vault.with_untracked(|v| {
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
    let has = !effects.is_empty();
    view! {
        <section class="card stack" aria-labelledby="sheet-se">
            <h3 id="sheet-se" class="card-title">{move || tr("se.title")}</h3>
            {if has {
                view! {
                    <p class="small">{move || tr("se.intro")}</p>
                    {effects.into_iter().map(|(ing, list)| {
                        let (serious, mild): (Vec<_>, Vec<_>) = list.into_iter().partition(|e| e.serious);
                        let ing_key = format!("ing.{ing}");
                        view! {
                            {multi.then(|| view! { <strong class="small">{move || tr(&ing_key)}</strong> })}
                            {(!mild.is_empty()).then(|| view! {
                                <div class="stack-sm">
                                    <span class="small muted">{move || tr("se.other_title")}</span>
                                    <ul class="se-list">
                                        {mild.into_iter().map(|e| {
                                            let name = format!("se.{}", e.effect);
                                            view! { <li><span class="se-name">{move || tr(&name)}</span><FreqScale freq=e.freq/></li> }
                                        }).collect_view()}
                                    </ul>
                                </div>
                            })}
                            {(!serious.is_empty()).then(|| view! {
                                <div class="danger-box stack-sm">
                                    <strong><Icon name="alert"/>" "{move || tr("se.serious_title")}</strong>
                                    <ul class="se-list">
                                        {serious.into_iter().map(|e| {
                                            let name = format!("se.{}", e.effect);
                                            let action = format!("se.{}.action", e.effect);
                                            view! {
                                                <li>
                                                    <span class="se-name">{move || tr(&name)}</span>
                                                    <FreqScale freq=e.freq/>
                                                    <span class="small se-action">{move || tr(&action)}</span>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                </div>
                            })}
                        }
                    }).collect_view()}
                    <p class="small muted">{move || tr("se.source")}</p>
                }.into_any()
            } else {
                view! { <p class="small muted">{move || tr("se.none")}</p> }.into_any()
            }}
            <div class="row gap wrap">
                <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(leaflet.clone())>
                    <Icon name="file"/>" "{move || tr(if direct { "se.leaflet" } else { "se.leaflet_search" })}
                </button>
                <button class="btn btn-small btn-primary" type="button" on:click=move |_| start()>
                    <Icon name="plus"/>" "{move || tr("se.felt")}
                </button>
            </div>
            <p class="small muted">{move || tr("se.leaflet_hint")}</p>
            {move || {
                let list = notes();
                (!list.is_empty()).then(|| view! {
                    <h4 class="small muted sub-title">{move || tr("se.notes_title")}</h4>
                    <ul class="list compact">
                        {list.into_iter().map(|(n, who_name)| {
                            let nid = n.id.clone();
                            let nid2 = n.id.clone();
                            let label = n.effect.as_ref().map(|e| tr(&format!("se.{e}"))).unwrap_or_else(|| tr("se.other"));
                            view! {
                                <li class="list-item stack-sm">
                                    <div class="row between gap wrap">
                                        <strong>{label}</strong>
                                        <span class="small muted">{format!("{} · {who_name}", fmt_date(n.date))}</span>
                                    </div>
                                    {(!n.description.is_empty()).then(|| view! { <p class="small notes">{n.description.clone()}</p> })}
                                    <div class="row gap wrap">
                                        {if n.reported {
                                            view! { <span class="badge badge-ok">{move || tr("se.reported")}</span> }.into_any()
                                        } else {
                                            view! {
                                                <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(report_url())>
                                                    {move || tr("se.report")}
                                                </button>
                                                <button class="btn btn-small btn-ghost" type="button" on:click=move |_| {
                                                    let id = nid.clone();
                                                    st.mutate(move |v| if let Some(x) = v.effect_notes.iter_mut().find(|x| x.id == id) { x.reported = true; });
                                                }>{move || tr("se.mark_reported")}</button>
                                            }.into_any()
                                        }}
                                        <button class="icon-btn" type="button" aria-label=move || tr("common.delete") on:click=move |_| {
                                            let id = nid2.clone();
                                            st.mutate(move |v| v.effect_notes.retain(|x| x.id != id));
                                        }><Icon name="trash"/></button>
                                    </div>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    <p class="small muted">{move || tr("se.report_hint")}</p>
                })
            }}
            <Modal open=open title=Signal::derive(move || tr("se.felt_title"))>
                <form class="stack" on:submit=move |ev| { ev.prevent_default(); save(); }>
                    <p class="small">{move || tr("se.felt_hint")}</p>
                    <p class="danger-box small row between gap wrap">
                        <span>{move || tr("se.serious_now")}</span>
                        <button class="btn btn-danger btn-small" type="button" on:click=move |_| bridge::open_url("tel:112".into())>"112"</button>
                    </p>
                    <div class="field">
                        <label for="se-who">{move || tr("field.person")}</label>
                        <select id="se-who" on:change=move |ev| who.set(event_target_value(&ev))>
                            {people().into_iter().map(|(id, name)| {
                                let id2 = id.clone();
                                view! { <option value=id selected=move || who.get() == id2>{name}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <TextField label=Signal::derive(move || tr("se.date")) value=date kind="date"/>
                    <div class="field">
                        <span id="se-which">{move || tr("se.which")}</span>
                        <div class="seg" role="radiogroup" aria-labelledby="se-which">
                            {known.get_value().into_iter().map(|e| {
                                let (e1, e2, e3) = (e.clone(), e.clone(), e.clone());
                                view! {
                                    <button type="button" role="radio" class="chip" class:on=move || which.get().as_deref() == Some(e1.as_str())
                                        aria-checked=move || (which.get().as_deref() == Some(e2.as_str())).to_string()
                                        on:click=move |_| which.set(Some(e3.clone()))>{move || tr(&format!("se.{e}"))}</button>
                                }
                            }).collect_view()}
                            <button type="button" role="radio" class="chip" class:on=move || which.get().is_none()
                                aria-checked=move || which.get().is_none().to_string()
                                on:click=move |_| which.set(None)>{move || tr("se.other")}</button>
                        </div>
                    </div>
                    <TextArea label=Signal::derive(move || tr("se.describe")) value=describe/>
                    <div class="row end gap">
                        <button class="btn" type="button" on:click=move |_| open.set(false)>{move || tr("common.cancel")}</button>
                        <button class="btn btn-primary" type="submit">{move || tr("common.save")}</button>
                    </div>
                </form>
            </Modal>
        </section>
    }
}
