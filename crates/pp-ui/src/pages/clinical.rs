//! Dose and interaction cards shared by the medicine sheet and the treatment form.
//!
//! These screens show what `pp_core::dosing` and `pp_core::interactions` compute. Every
//! figure comes with its inputs and its source, and every refusal says why and what to do.

use chrono::NaiveDate;
use leptos::prelude::*;
use pp_core::dosing::{self, DoseAdvice, Refusal, RegimenIssue, RuleKind, UnitKind};
use pp_core::interactions::{self, Finding, Severity};
use pp_core::model::StockItem;

use crate::bridge;
use crate::components::Icon;
use crate::pages::people::Avatar;
use crate::state::{fmt_date, fmt_num, now, state, tr, trf, Page};

/// Number for display, cut (never rounded up) to one decimal.
pub fn fmt_down(x: f64) -> String {
    fmt_num(((x * 10.0) + 1e-9).floor() / 10.0)
}

/// Localised text of a refusal.
pub fn refusal_text(r: &Refusal) -> String {
    r.message(state().lang.get(), fmt_date)
}

/// A quantity with its unit, e.g. "2.5 ml".
fn qty(x: f64, unit: &str) -> String {
    format!("{} {}", fmt_down(x), unit)
}

fn severity_badge(s: Severity) -> &'static str {
    match s {
        Severity::Contraindicated => "badge badge-danger",
        Severity::Avoid | Severity::Duplicate => "badge badge-warn",
        Severity::Caution => "badge badge-info",
    }
}

/// List of findings: severity, plain-language text, source.
#[component]
pub fn FindingList(findings: Vec<Finding>) -> impl IntoView {
    view! {
        <ul class="list compact">
            {findings.into_iter().map(|f| {
                let sev = f.severity;
                let url = f.source_url.clone();
                let source = f.source.clone();
                let has_source = !url.is_empty() || !source.is_empty();
                let (f2, f3) = (f.clone(), f.clone());
                view! {
                    <li class="list-item stack-sm">
                        <div class="row gap wrap">
                            <span class=severity_badge(sev)>{move || tr(sev.key())}</span>
                            <strong>{move || { let (a, b) = f3.labels(state().lang.get()); if f3.is_condition() { a } else { format!("{a} + {b}") } }}</strong>
                        </div>
                        <p class="small">{move || f2.message(state().lang.get())}</p>
                        {has_source.then(|| view! {
                            <p class="small muted">
                                {move || trf("ia.source", &[("source", &source)])}
                                {(!url.is_empty()).then(|| {
                                    let u = url.clone();
                                    view! {
                                        " "<button class="btn btn-small btn-ghost" type="button"
                                            on:click=move |_| bridge::open_url(u.clone())>{move || tr("dc.source_link")}</button>
                                    }
                                })}
                            </p>
                        })}
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

/// Persons of the household: (id, name, colour).
fn household() -> Vec<(String, String, String)> {
    state().vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| {
                v.people
                    .iter()
                    .map(|p| (p.id.clone(), p.name.clone(), p.color.clone()))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Default person for a medicine: who takes it now, else the user, else the first.
fn default_person(item_id: &str) -> String {
    let today = now().date();
    state().vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| {
                v.regimens
                    .iter()
                    .find(|r| r.item_id.as_deref() == Some(item_id) && r.is_running(today))
                    .map(|r| r.person_id.clone())
                    .or_else(|| v.people.iter().find(|p| p.is_self).map(|p| p.id.clone()))
                    .or_else(|| v.people.first().map(|p| p.id.clone()))
            })
            .unwrap_or_default()
    })
}

fn age_text(months: u32) -> String {
    if months < 24 {
        trf("dc.age_months", &[("n", &months.to_string())])
    } else {
        trf("dc.age_years", &[("n", &(months / 12).to_string())])
    }
}

fn info_note(n: &str) -> String {
    if n.starts_with("dose.") {
        tr(n)
    } else {
        n.to_string()
    }
}

/// "Dose for <person>": the computed dose, how it was obtained, or why there is none.
#[component]
pub fn DoseCard(item: StockItem) -> impl IntoView {
    let st = state();
    // Hidden for medicines the dosing data does not know at all.
    if matches!(
        dosing::rule_for_item(&item, dosing::table()),
        Err(Refusal::NoDosingData)
    ) {
        return ().into_any();
    }
    let people = household();
    if people.is_empty() {
        return ().into_any();
    }
    let selected = RwSignal::new(default_person(&item.id));
    let item = StoredValue::new(item);
    let unit_label = move || tr(item.with_value(|i| i.form.unit_key()));
    let result = Memo::new(move |_| {
        let pid = selected.get();
        st.vault.with(|v| {
            let v = v.as_ref()?;
            let p = v.person(&pid)?;
            Some((
                p.name.clone(),
                item.with_value(|i| dosing::dose_for(p, i, now().date(), dosing::table())),
            ))
        })
    });
    let multi = people.len() > 1;

    view! {
        <section class="card stack" aria-labelledby="sheet-dose">
            <h3 id="sheet-dose" class="card-title">
                {move || trf("dc.title", &[("name", &result.get().map(|r| r.0).unwrap_or_default())])}
            </h3>
            {multi.then(|| view! {
                <div class="field">
                    <span id="dc-person">{move || tr("field.person")}</span>
                    <div class="row gap wrap" role="group" aria-labelledby="dc-person">
                        {people.iter().cloned().map(|(id, name, color)| {
                            let (id1, id2, id3) = (id.clone(), id.clone(), id.clone());
                            view! {
                                <button type="button" class="chip" class:on=move || selected.get() == id1
                                    aria-pressed=move || (selected.get() == id2).to_string()
                                    on:click=move |_| selected.set(id3.clone())>
                                    <Avatar name=name.clone() color=color/>" "{name}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            })}
            {move || match result.get() {
                None => view! { <p class="small muted">{tr("dc.no_person")}</p> }.into_any(),
                Some((_, Err(r))) => refusal_view(r, selected.get()).into_any(),
                Some((name, Ok(a))) => advice_view(a, unit_label(), name).into_any(),
            }}
            <p class="small muted">{move || tr("dc.disclaimer")}</p>
        </section>
    }
    .into_any()
}

fn refusal_view(r: Refusal, person_id: String) -> impl IntoView {
    let st = state();
    let danger = matches!(&r, Refusal::Condition { .. });
    let fixable = matches!(
        r,
        Refusal::WeightMissing
            | Refusal::WeightUndated
            | Refusal::WeightOutdated { .. }
            | Refusal::AgeUnknown
    );
    let text = r.clone();
    view! {
        <div class=if danger { "danger-box stack-sm" } else { "warn-box stack-sm" } role="status">
            <strong><Icon name="alert"/>" "{move || tr("dc.refused")}</strong>
            <span>{move || refusal_text(&text)}</span>
            {fixable.then(|| {
                let pid = person_id.clone();
                view! {
                    <div>
                        <button class="btn btn-small" type="button" on:click=move |_| st.go(Page::Person(pid.clone()))>
                            {move || tr("dc.update_weight")}
                        </button>
                    </div>
                }
            })}
        </div>
    }
}

fn advice_view(a: DoseAdvice, unit: String, name: String) -> impl IntoView {
    let st = state();
    let _ = name;
    let one = (a.units_max - a.units_min).abs() < 1e-9;
    let per_dose = if one {
        trf(
            "dc.per_dose_one",
            &[
                ("units", &fmt_down(a.units_max)),
                ("unit", &unit),
                ("mg", &fmt_down(a.mg_max)),
            ],
        )
    } else {
        trf(
            "dc.per_dose_range",
            &[
                ("min", &fmt_down(a.units_min)),
                ("max", &fmt_down(a.units_max)),
                ("unit", &unit),
                ("mg_min", &fmt_down(a.mg_min)),
                ("mg_max", &fmt_down(a.mg_max)),
            ],
        )
    };
    let interval = a
        .interval_h_min
        .map(|h| trf("dc.interval", &[("h", &fmt_num(h))]));
    let max_doses = a
        .max_doses_per_day
        .map(|n| trf("dc.max_doses", &[("n", &n.to_string())]));
    let max_high = a
        .max_doses_at_dose_max
        .filter(|h| Some(*h) != a.max_doses_per_day)
        .map(|n| trf("dc.max_doses_high", &[("n", &n.to_string())]));
    let max_mg = a.max_mg_per_day.map(|mg| match a.max_units_per_day {
        Some(u) => trf(
            "dc.max_mg_units",
            &[("mg", &fmt_down(mg)), ("units", &qty(u, &unit))],
        ),
        None => trf("dc.max_mg", &[("mg", &fmt_down(mg))]),
    });
    let e = a.explanation.clone();
    let caution_items: Vec<String> = a
        .cautions
        .iter()
        .map(|c| {
            c.text_key
                .as_deref()
                .filter(|k| pp_core::t(st.lang.get_untracked(), k) != *k)
                .map(tr)
                .unwrap_or_else(|| {
                    trf(
                        "dc.caution",
                        &[
                            ("condition", &tr(&c.label_key())),
                            ("effect", &tr(c.effect.key())),
                        ],
                    )
                })
        })
        .collect();
    let step = a.unit.step();
    let rule_line = match e.rule_kind {
        RuleKind::PerKg => e.per_kg.map(|(lo, hi)| {
            trf(
                "dc.rule_per_kg",
                &[("min", &fmt_num(lo)), ("max", &fmt_num(hi))],
            )
        }),
        RuleKind::Band => Some(tr("dc.rule_band")),
        RuleKind::Adult => Some(tr("dc.rule_adult")),
    };
    let caps = e
        .caps_applied
        .iter()
        .map(|c| tr(&format!("dc.cap.{c}")))
        .collect::<Vec<_>>()
        .join(", ");
    let weight_line = trf(
        "dc.in_weight",
        &[
            ("kg", &fmt_num(e.weight_kg)),
            ("date", &fmt_date(e.weight_date)),
        ],
    );
    let age_line = e
        .age_months
        .map(|m| trf("dc.in_age", &[("age", &age_text(m))]));
    let strength_line = e.strength_mg_per_unit.map(|s| {
        let u = if a.unit == UnitKind::Millilitre {
            "ml".to_string()
        } else {
            unit.clone()
        };
        trf("dc.in_strength", &[("mg", &fmt_num(s)), ("unit", &u)])
    });
    let round_line = trf(
        "dc.in_rounding",
        &[("step", &fmt_num(step)), ("unit", &unit)],
    );
    let notes: Vec<String> = e.notes.iter().map(|n| info_note(n)).collect();
    let source = e.source.clone();
    let url = e.source_url.clone();
    view! {
        <div class="stack-sm">
            <p class="big-dose">{per_dose}</p>
            <ul class="facts">
                {interval.map(|t| view! { <li>{t}</li> })}
                {max_doses.map(|t| view! { <li>{t}</li> })}
                {max_high.map(|t| view! { <li>{t}</li> })}
                {max_mg.map(|t| view! { <li>{t}</li> })}
            </ul>
            {(!caution_items.is_empty()).then(|| view! {
                <div class="warn-box stack-sm">
                    <strong><Icon name="alert"/>" "{move || tr("dc.cautions_title")}</strong>
                    <ul class="small">
                        {caution_items.into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}
                    </ul>
                </div>
            })}
            <details>
                <summary>{move || tr("dc.how")}</summary>
                <ul class="small facts">
                    <li>{weight_line}</li>
                    {age_line.map(|t| view! { <li>{t}</li> })}
                    {strength_line.map(|t| view! { <li>{t}</li> })}
                    {rule_line.map(|t| view! { <li>{t}</li> })}
                    {(!caps.is_empty()).then(|| view! { <li>{trf("dc.in_caps", &[("caps", &caps)])}</li> })}
                    <li>{round_line}</li>
                    {notes.into_iter().map(|n| view! { <li>{n}</li> }).collect_view()}
                    {(!source.is_empty()).then(|| view! { <li>{trf("ia.source", &[("source", &source)])}</li> })}
                </ul>
                {(!url.is_empty()).then(|| {
                    let u = url.clone();
                    view! {
                        <button class="btn btn-small" type="button" on:click=move |_| bridge::open_url(u.clone())>
                            <Icon name="file"/>" "{move || tr("dc.source_link")}
                        </button>
                    }
                })}
            </details>
        </div>
    }
}

/// Interactions between this medicine and the current treatments of each household member.
#[component]
pub fn InteractionCard(item: StockItem) -> impl IntoView {
    let st = state();
    let item = StoredValue::new(item);
    let data = Memo::new(move |_| {
        st.vault.with(|v| {
            let Some(v) = v.as_ref() else {
                return (vec![], false);
            };
            let today = now().date();
            let running = v.regimens.iter().any(|r| r.is_running(today));
            let found = item.with_value(|i| interactions::household_findings(v, today, i));
            let named: Vec<(String, String, Vec<Finding>)> = found
                .into_iter()
                .filter_map(|(pid, f)| v.person(&pid).map(|p| (p.name.clone(), p.color.clone(), f)))
                .collect();
            (named, running)
        })
    });
    view! {
        {move || {
            let (found, running) = data.get();
            if found.is_empty() && !running {
                return ().into_any();
            }
            view! {
                <section class="card stack" aria-labelledby="sheet-ia">
                    <h3 id="sheet-ia" class="card-title">{move || tr("ixc.title")}</h3>
                    {if found.is_empty() {
                        view! { <p class="small ok-line"><Icon name="check"/>" "{move || tr("ixc.none")}</p> }.into_any()
                    } else {
                        found.into_iter().map(|(name, color, f)| view! {
                            <div class="stack-sm">
                                <strong class="row gap"><Avatar name=name.clone() color=color/>{name}</strong>
                                <FindingList findings=f/>
                            </div>
                        }).collect_view().into_any()
                    }}
                    <p class="small muted">{move || tr("ixc.disclaimer")}</p>
                </section>
            }.into_any()
        }}
    }
}

/// What the treatment form found for the current choices.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Checks {
    pub findings: Vec<Finding>,
    /// None when there is nothing to check (free-text medicine, no data).
    pub dose: Option<Result<Vec<RegimenIssue>, Refusal>>,
}

impl Checks {
    /// "Do not use / do not combine": saving needs an explicit confirmation.
    pub fn contraindicated(&self) -> bool {
        self.findings
            .iter()
            .any(|f| f.severity == Severity::Contraindicated)
            || matches!(&self.dose, Some(Err(r)) if r.is_contraindication())
    }
    pub fn compute(
        person_id: &str,
        item: Option<&StockItem>,
        free_name: &str,
        dose: Option<f64>,
        freq: Option<&pp_core::model::Frequency>,
        exclude_regimen: Option<&str>,
        on: NaiveDate,
    ) -> Checks {
        let st = state();
        st.vault.with(|v| {
            let Some(v) = v.as_ref() else {
                return Checks::default();
            };
            if v.person(person_id).is_none() {
                return Checks::default();
            }
            let free_item;
            let candidate = match item {
                Some(i) => Some(i),
                None if !free_name.trim().is_empty() => {
                    free_item = StockItem::new(free_name.trim(), chrono::NaiveDateTime::default());
                    Some(&free_item)
                }
                None => None,
            };
            let findings = interactions::findings(v, person_id, on, candidate, exclude_regimen);
            let dose_check = match (v.person(person_id), item, dose, freq) {
                (Some(p), Some(i), Some(d), Some(f)) => {
                    match dosing::check_regimen(p, i, d, f, on, dosing::table()) {
                        Err(Refusal::NoDosingData) => None,
                        other => Some(other),
                    }
                }
                _ => None,
            };
            Checks {
                findings,
                dose: dose_check,
            }
        })
    }
}

/// Warnings shown while filling the treatment form (never blocking by themselves).
#[component]
pub fn TreatmentChecks(checks: Memo<Checks>) -> impl IntoView {
    view! {
        {move || {
            let c = checks.get();
            if c.findings.is_empty() && c.dose.is_none() {
                return ().into_any();
            }
            let dose_view = c.dose.clone().map(|d| match d {
                Ok(issues) if issues.is_empty() => view! {
                    <p class="small ok-line"><Icon name="check"/>" "{move || tr("tc.ok")}</p>
                }.into_any(),
                Ok(issues) => view! {
                    <div class="warn-box stack-sm" role="status">
                        <strong><Icon name="alert"/>" "{move || tr("tc.dose_title")}</strong>
                        <ul class="small">
                            {issues.into_iter().map(|i| view! { <li>{move || i.message(state().lang.get())}</li> }).collect_view()}
                        </ul>
                    </div>
                }.into_any(),
                Err(r) => {
                    let danger = r.is_contraindication();
                    view! {
                        <div class=if danger { "danger-box stack-sm" } else { "info-box stack-sm" } role="status">
                            <span class="small">{move || trf("tc.cannot", &[("reason", &refusal_text(&r))])}</span>
                        </div>
                    }.into_any()
                }
            });
            let has_findings = !c.findings.is_empty();
            view! {
                <section class="card stack" aria-labelledby="tc-title">
                    <h3 id="tc-title" class="card-title">{move || tr("tc.title")}</h3>
                    {has_findings.then(|| view! {
                        <p class="small muted">{move || tr("tc.warn_intro")}</p>
                        <FindingList findings=c.findings.clone()/>
                    })}
                    {dose_view}
                </section>
            }.into_any()
        }}
    }
}
