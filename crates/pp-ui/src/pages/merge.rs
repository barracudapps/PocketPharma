//! Shared building blocks for sharing / importing codes and merging cabinets.

use std::collections::HashMap;

use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::merge::{self, Choice, MergeReport, Strategy};
use pp_core::model::{new_id, StockItem};
use pp_core::share;

use crate::bridge::{self, Scan};
use crate::components::Icon;
use crate::state::{fmt_date, fmt_num, state, tr, tr_now, trf, trf_now};

fn enc(s: &str) -> String {
    String::from(js_sys::encode_uri_component(s))
}

fn label(key: &'static str) -> Signal<String> {
    Signal::derive(move || tr(key))
}

/// Shows a share code with all the ways to send it.
#[component]
pub fn CodeView(code: String, file_name: String) -> impl IntoView {
    let st = state();
    let sms_ok = share::fits_sms(&code);
    let qr_ok = share::fits_qr(&code);
    let code = StoredValue::new(code);
    let file_name = StoredValue::new(file_name);
    let show_qr = RwSignal::new(false);

    let copy = move |_| {
        let c = code.get_value();
        spawn_local(async move {
            if bridge::copy_text(&c).await {
                st.toast(tr_now("common.copied"));
            }
        });
    };
    let sms = move |_| {
        let body = trf_now("share.sms_body", &[("code", &code.get_value())]);
        bridge::open_url(format!("sms:?&body={}", enc(&body)));
    };
    let mail = move |_| {
        let subject = tr_now("share.email_subject");
        let body = trf_now("share.sms_body", &[("code", &code.get_value())]);
        bridge::open_url(format!(
            "mailto:?subject={}&body={}",
            enc(&subject),
            enc(&body)
        ));
    };
    let save = move |_| {
        let (n, c) = (file_name.get_value(), code.get_value());
        spawn_local(async move {
            if bridge::save_text_file(&n, &c).await {
                st.toast(tr_now("common.saved"));
            }
        });
    };

    view! {
        <div class="stack">
            <p><strong>{move || tr("share.code_ready")}</strong></p>
            <p class="muted small">{move || tr("share.code_hint")}</p>
            <div class="kbd-code" tabindex="0" style="max-height:8rem;overflow:auto;user-select:all;word-break:break-all">
                {code.get_value()}
            </div>
            <div class="row gap wrap">
                <button class="btn" type="button" on:click=copy><Icon name="copy"/>{move || tr("common.copy")}</button>
                <button class="btn" type="button" on:click=sms disabled=!sms_ok><Icon name="phone"/>{move || tr("common.sms")}</button>
                <button class="btn" type="button" on:click=mail><Icon name="mail"/>{move || tr("common.email")}</button>
                <button class="btn" type="button" aria-pressed=move || show_qr.get().to_string()
                    on:click=move |_| show_qr.update(|b| *b = !*b)><Icon name="qr"/>{move || tr("common.qr")}</button>
                <button class="btn" type="button" on:click=save><Icon name="file"/>{move || tr("common.file")}</button>
            </div>
            {(!sms_ok).then(|| view! { <p class="muted small">{move || tr("share.too_long_sms")}</p> })}
            {move || show_qr.get().then(|| {
                let svg = if qr_ok { share::qr_svg(&code.get_value()) } else { None };
                match svg {
                    Some(svg) => view! {
                        <div class="qr" role="img" aria-label=move || tr("common.qr") inner_html=svg></div>
                    }.into_any(),
                    None => view! { <p class="muted small">{move || tr("share.too_long_qr")}</p> }.into_any(),
                }
            })}
        </div>
    }
}

/// Paste / scan / open-a-file input for a code. Calls `on_code` with the text.
#[component]
pub fn CodeInput(on_code: Callback<String>) -> impl IntoView {
    let st = state();
    let text = RwSignal::new(String::new());
    let id = format!("ci-{}", new_id());

    let paste = move |_| {
        spawn_local(async move {
            if let Some(t) = bridge::read_clipboard().await {
                text.set(t.clone());
                on_code.run(t);
            }
        });
    };
    let scan = move |_| {
        spawn_local(async move {
            match bridge::scan_barcode("qr").await {
                Scan::Code(c) => {
                    text.set(c.clone());
                    on_code.run(c);
                }
                Scan::Unsupported => st.toast(tr_now("scan.unsupported")),
                Scan::Cancelled => {}
            }
        });
    };
    let open = move |_| {
        spawn_local(async move {
            if let Some(t) = bridge::open_text_file().await {
                text.set(t.clone());
                on_code.run(t);
            }
        });
    };

    view! {
        <div class="stack">
            <div class="field">
                <label for=id.clone()>{move || tr("share.paste_code")}</label>
                <textarea id=id rows="3" prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))></textarea>
            </div>
            <div class="row gap wrap">
                <button class="btn btn-primary" type="button"
                    on:click=move |_| on_code.run(text.get_untracked())>{move || tr("common.import")}</button>
                <button class="btn" type="button" on:click=paste><Icon name="copy"/>{move || tr("share.paste")}</button>
                <button class="btn" type="button" on:click=scan><Icon name="scan"/>{move || tr("share.scan_qr")}</button>
                <button class="btn" type="button" on:click=open><Icon name="file"/>{move || tr("share.open_file")}</button>
            </div>
        </div>
    }
}

#[derive(Clone)]
pub enum MergeTarget {
    Own,
    Patient(String),
}

fn field_value(it: &StockItem, key: &str) -> String {
    let s = match key {
        "field.name" => it.name.clone(),
        "field.ingredients" => it.ingredients.join(", "),
        "field.strength" => {
            let mg = it
                .strength_mg
                .map(|m| format!("{} mg", fmt_num(m)))
                .unwrap_or_default();
            format!("{} {}", it.strength, mg).trim().to_string()
        }
        "field.form" => tr_now(it.form.key()),
        "field.quantity" => fmt_num(it.quantity),
        "field.expiry" => it.expiry.map(fmt_date).unwrap_or_default(),
        "field.batch" => it.batch.clone(),
        "field.notes" => it.notes.clone(),
        "field.low_stock_threshold" => it.low_stock_threshold.map(fmt_num).unwrap_or_default(),
        "field.max_units_per_day" => it.max_units_per_day.map(fmt_num).unwrap_or_default(),
        "field.prescription_only" => tr_now(if it.prescription_only {
            "common.yes"
        } else {
            "common.no"
        }),
        _ => String::new(),
    };
    if s.is_empty() {
        "—".to_string()
    } else {
        s
    }
}

/// Plans and applies a merge of `incoming` into the chosen cabinet.
#[component]
pub fn MergeView(
    incoming: Vec<StockItem>,
    target: MergeTarget,
    on_done: Callback<MergeReport>,
) -> impl IntoView {
    let st = state();
    let plan = st
        .vault
        .with_untracked(|v| {
            v.as_ref().map(|v| match &target {
                MergeTarget::Own => merge::plan(&v.pharmacy, &incoming),
                MergeTarget::Patient(id) => v
                    .patients
                    .iter()
                    .find(|p| &p.id == id)
                    .map(|p| merge::plan(&p.pharmacy, &incoming))
                    .unwrap_or_default(),
            })
        })
        .unwrap_or_default();
    let summary = (
        plan.new_items.len().to_string(),
        plan.conflicts.len().to_string(),
        plan.identical.len().to_string(),
    );
    let conflicts = StoredValue::new(plan.conflicts.clone());
    let plan = StoredValue::new(plan);
    let target = StoredValue::new(target);
    let strategy = RwSignal::new(Strategy::KeepExisting);
    let choices: RwSignal<HashMap<String, Choice>> = RwSignal::new(HashMap::new());

    let apply = move |_| {
        let p = plan.get_value();
        let s = strategy.get_untracked();
        let ch = choices.get_untracked();
        let t = target.get_value();
        let mut report = None;
        st.mutate(|v| {
            let ph = match &t {
                MergeTarget::Own => Some(&mut v.pharmacy),
                MergeTarget::Patient(id) => v
                    .patients
                    .iter_mut()
                    .find(|x| &x.id == id)
                    .map(|x| &mut x.pharmacy),
            };
            if let Some(ph) = ph {
                report = Some(merge::apply(ph, p, s, &ch));
            }
        });
        if let Some(r) = report {
            st.toast(trf_now(
                "share.imported",
                &[
                    ("added", &r.added.to_string()),
                    ("updated", &r.updated.to_string()),
                    ("kept", &r.kept.to_string()),
                    ("unchanged", &r.unchanged.to_string()),
                ],
            ));
            on_done.run(r);
        }
    };

    let cards = [
        (Strategy::KeepExisting, "merge.keep", "merge.keep_desc"),
        (
            Strategy::Overwrite,
            "merge.overwrite",
            "merge.overwrite_desc",
        ),
        (Strategy::Manual, "merge.manual", "merge.manual_desc"),
    ]
    .into_iter()
    .map(|(s, title, desc)| {
        view! {
            <label class="card card-row">
                <input type="radio" name="merge-strategy" prop:checked=move || strategy.get() == s
                    on:change=move |_| strategy.set(s)/>
                <span>
                    <strong>{move || tr(title)}</strong><br/>
                    <span class="muted small">{move || tr(desc)}</span>
                </span>
            </label>
        }
    })
    .collect_view();

    let conflict_views = move || {
        conflicts.get_value()
        .into_iter()
        .map(|c| {
            let inc_id = c.incoming.id.clone();
            let (id_a, id_b) = (inc_id.clone(), inc_id.clone());
            let (id_c, id_d) = (inc_id.clone(), inc_id.clone());
            let group = format!("c-{inc_id}");
            let rows = c
                .fields
                .iter()
                .map(|f| {
                    let key = *f;
                    let (a, b) = (field_value(&c.local, key), field_value(&c.incoming, key));
                    view! {
                        <div class="stack">
                            <strong class="small">{move || tr(key)}</strong>
                            <div class="grid-2">
                                <div><span class="muted small">{move || tr("merge.mine")}</span><br/>{a}</div>
                                <div><span class="muted small">{move || tr("merge.incoming")}</span><br/>{b}</div>
                            </div>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <li class="card stack">
                    <h3>{c.local.name.clone()}</h3>
                    {rows}
                    <div class="row gap wrap">
                        <label class="row gap">
                            <input type="radio" name=group.clone()
                                prop:checked=move || choices.with(|m| m.get(&id_a) != Some(&Choice::Incoming))
                                on:change=move |_| choices.update(|m| { m.insert(id_b.clone(), Choice::Local); })/>
                            {move || tr("merge.mine")}
                        </label>
                        <label class="row gap">
                            <input type="radio" name=group
                                prop:checked=move || choices.with(|m| m.get(&id_c) == Some(&Choice::Incoming))
                                on:change=move |_| choices.update(|m| { m.insert(id_d.clone(), Choice::Incoming); })/>
                            {move || tr("merge.incoming")}
                        </label>
                    </div>
                </li>
            }
        })
        .collect_view()
    };

    view! {
        <div class="stack">
            <p>{move || trf("merge.summary", &[("new", &summary.0), ("conflicts", &summary.1), ("same", &summary.2)])}</p>
            <div class="stack" role="radiogroup" aria-label=label("merge.title")>{cards}</div>
            {move || (strategy.get() == Strategy::Manual).then(|| view! { <ul class="stack">{conflict_views()}</ul> })}
            <button class="btn btn-primary" type="button" on:click=apply>{move || tr("merge.apply")}</button>
        </div>
    }
}
