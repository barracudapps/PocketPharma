//! Reusable, accessible UI pieces.

use leptos::prelude::*;
use pp_core::alerts::{Alert, Severity};

use crate::state::{state, tr, Page};

/// Minimal inline icon set (24×24, stroke). Decorative: aria-hidden.
pub fn icon_svg(name: &str) -> &'static str {
    match name {
        "home" => r#"<path d="M3 11l9-8 9 8"/><path d="M5 10v10h14V10"/>"#,
        "box" => {
            r#"<rect x="3" y="7" width="18" height="13" rx="2"/><path d="M8 7V4h8v3M12 11v5M9.5 13.5h5"/>"#
        }
        "pill" => {
            r#"<rect x="2.5" y="8.5" width="19" height="7" rx="3.5" transform="rotate(-35 12 12)"/><path d="M9 9l6 6" transform="rotate(0)"/>"#
        }
        "stetho" => {
            r#"<path d="M6 3v6a4 4 0 008 0V3"/><path d="M10 13v3a5 5 0 0010 0v-2"/><circle cx="20" cy="12" r="2"/>"#
        }
        "map" => {
            r#"<path d="M12 21s-7-6.2-7-11a7 7 0 0114 0c0 4.8-7 11-7 11z"/><circle cx="12" cy="10" r="2.5"/>"#
        }
        "more" => {
            r#"<circle cx="5" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>"#
        }
        "users" => {
            r#"<circle cx="9" cy="8" r="3.5"/><path d="M2.5 20a6.5 6.5 0 0113 0"/><path d="M16 4.5a3.5 3.5 0 010 7M18 14a6 6 0 013.5 6"/>"#
        }
        "phone" => {
            r#"<path d="M5 3h4l2 5-3 2a12 12 0 006 6l2-3 5 2v4a2 2 0 01-2 2A18 18 0 013 5a2 2 0 012-2z"/>"#
        }
        "share" => {
            r#"<circle cx="18" cy="5" r="2.5"/><circle cx="6" cy="12" r="2.5"/><circle cx="18" cy="19" r="2.5"/><path d="M8.2 10.8l7.6-4.4M8.2 13.2l7.6 4.4"/>"#
        }
        "settings" => {
            r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 00.3 1.8l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.8-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.8.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.8 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.8l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.8.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.8-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.8V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z"/>"#
        }
        "scan" => {
            r#"<path d="M4 8V5a1 1 0 011-1h3M16 4h3a1 1 0 011 1v3M20 16v3a1 1 0 01-1 1h-3M8 20H5a1 1 0 01-1-1v-3"/><path d="M7 9v6M10 9v6M13 9v6M17 9v6"/>"#
        }
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "back" => r#"<path d="M15 18l-6-6 6-6"/>"#,
        "alert" => r#"<path d="M12 3l10 18H2z"/><path d="M12 10v5M12 18v.5"/>"#,
        "check" => r#"<path d="M5 12l5 5 9-10"/>"#,
        "x" => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        "camera" => {
            r#"<path d="M4 7h3l2-3h6l2 3h3a1 1 0 011 1v11a1 1 0 01-1 1H4a1 1 0 01-1-1V8a1 1 0 011-1z"/><circle cx="12" cy="13" r="4"/>"#
        }
        "search" => r#"<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>"#,
        "trash" => r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/>"#,
        "lock" => {
            r#"<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 018 0v4"/>"#
        }
        "mail" => r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 7l9 6 9-6"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "heart" => {
            r#"<path d="M12 20s-8-5-8-11a4.5 4.5 0 018-2.8A4.5 4.5 0 0120 9c0 6-8 11-8 11z"/>"#
        }
        "sos" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v6M12 16.5v.5"/>"#,
        "file" => r#"<path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4"/>"#,
        "qr" => {
            r#"<rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><path d="M14 14h3v3h-3zM18 18h3v3"/>"#
        }
        "copy" => {
            r#"<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 00-1-1H5a1 1 0 00-1 1v10a1 1 0 001 1h3"/>"#
        }
        "star" => {
            r#"<path d="M12 3l2.8 5.7 6.2.9-4.5 4.4 1 6.2L12 17.3 6.5 20.2l1-6.2L3 9.6l6.2-.9z"/>"#
        }
        "edit" => r#"<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13 7l4 4"/>"#,
        "transfer" => r#"<path d="M4 8h13l-3-3M20 16H7l3 3"/>"#,
        _ => r#"<circle cx="12" cy="12" r="8"/>"#,
    }
}

#[component]
pub fn Icon(#[prop(into)] name: String, #[prop(optional)] size: Option<u32>) -> impl IntoView {
    let s = size.unwrap_or(22);
    view! {
        <svg class="icon" width=s height=s viewBox="0 0 24 24" fill="none" stroke="currentColor"
            stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"
            inner_html=icon_svg(&name)></svg>
    }
}

/// Page title bar with optional back button.
#[component]
pub fn PageHeader(
    #[prop(into)] title: Signal<String>,
    #[prop(optional)] back: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let st = state();
    view! {
        <header class="page-header">
            {back.then(|| view! {
                <button class="icon-btn" type="button" on:click=move |_| st.back() aria-label=move || tr("common.back")>
                    <Icon name="back"/>
                </button>
            })}
            <h1 id="page-title" tabindex="-1">{move || title.get()}</h1>
            <div class="header-actions">{children.map(|c| c())}</div>
        </header>
    }
}

/// Modal dialog. Rendered only when `open` is true; Escape closes.
#[component]
pub fn Modal(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);
    view! {
        <Show when=move || open.get()>
            <div class="modal-backdrop" on:click=move |_| open.set(false)></div>
            <div class="modal" role="dialog" aria-modal="true" aria-labelledby="modal-title"
                on:keydown=move |ev| if ev.key() == "Escape" { open.set(false) }>
                <div class="modal-head">
                    <h2 id="modal-title">{move || title.get()}</h2>
                    <button class="icon-btn" type="button" on:click=move |_| open.set(false) aria-label=move || tr("common.close")>
                        <Icon name="x"/>
                    </button>
                </div>
                <div class="modal-body">{children.with_value(|c| c())}</div>
            </div>
        </Show>
    }
}

/// Yes/No confirmation dialog.
#[component]
pub fn Confirm(
    open: RwSignal<bool>,
    #[prop(into)] message: Signal<String>,
    #[prop(into)] confirm_label: Signal<String>,
    #[prop(optional)] danger: bool,
    on_confirm: impl Fn() + Send + Sync + 'static + Copy,
) -> impl IntoView {
    view! {
        <Modal open=open title=Signal::derive(move || tr("common.confirm"))>
            <p>{move || message.get()}</p>
            <div class="row end gap">
                <button class="btn" type="button" on:click=move |_| open.set(false)>{move || tr("common.cancel")}</button>
                <button class=if danger { "btn btn-danger" } else { "btn btn-primary" } type="button"
                    on:click=move |_| { open.set(false); on_confirm(); }>
                    {move || confirm_label.get()}
                </button>
            </div>
        </Modal>
    }
}

#[component]
pub fn Empty(
    #[prop(into)] text: Signal<String>,
    #[prop(optional, into)] icon: Option<String>,
    /// Illustration d'état vide (`assets/art/empty-*.webp`), à la place de l'icône.
    #[prop(optional)]
    art: Option<&'static str>,
) -> impl IntoView {
    view! {
        <div class="empty">
            {match art {
                Some(src) => view! { <img class="empty-art" src=src alt="" width="160" height="160" loading="lazy"/> }.into_any(),
                None => view! { <Icon name=icon.unwrap_or_else(|| "box".into()) size=40/> }.into_any(),
            }}
            <p>{move || text.get()}</p>
        </div>
    }
}

pub fn severity_class(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "sev-critical",
        Severity::Warning => "sev-warning",
        Severity::Info => "sev-info",
    }
}

pub fn severity_key(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "alert.severity_critical",
        Severity::Warning => "alert.severity_warning",
        Severity::Info => "alert.severity_info",
    }
}

/// Localised text of an alert.
pub fn alert_text(a: &Alert) -> String {
    let st = state();
    let lang = st.lang.get();
    let mut args: Vec<(String, String)> = a.args.clone();
    for (k, v) in args.iter_mut() {
        if k == "ingredient" {
            let key = format!("ing.{v}");
            let s = pp_core::t(lang, &key);
            if s != key {
                *v = s.to_string();
            }
        }
        if k == "date" {
            if let Ok(d) = chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d") {
                *v = crate::state::fmt_date(d);
            }
        }
    }
    let refs: Vec<(&str, &str)> = args.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    pp_core::tf(lang, &a.key, &refs)
}

#[component]
pub fn AlertCard(alert: Alert, #[prop(optional)] dismissable: bool) -> impl IntoView {
    let st = state();
    let id = alert.id.clone();
    let item = alert.item_id.clone();
    let sev = alert.severity;
    let a2 = alert.clone();
    view! {
        <li class=format!("alert-card {}", severity_class(sev))>
            <span class="sev-badge">{move || tr(severity_key(sev))}</span>
            <p class="alert-text">{move || alert_text(&a2)}</p>
            <div class="row gap">
                {item.map(|iid| view! {
                    <button class="btn btn-small" type="button"
                        on:click=move |_| st.go(Page::Item(iid.clone()))>
                        {move || tr("common.details")}
                    </button>
                })}
                {dismissable.then(|| {
                    let id = id.clone();
                    view! {
                        <button class="btn btn-small btn-ghost" type="button"
                            on:click=move |_| { let id = id.clone(); st.mutate(move |v| v.dismissed_alerts.push(id)); }>
                            {move || tr("common.dismiss")}
                        </button>
                    }
                })}
            </div>
        </li>
    }
}

/// Labelled text input bound to a signal.
#[component]
pub fn TextField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] hint: Option<Signal<String>>,
    #[prop(optional, into)] kind: Option<String>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] autocomplete: Option<String>,
    #[prop(optional, into)] inputmode: Option<String>,
) -> impl IntoView {
    let id = id.unwrap_or_else(|| format!("f-{}", pp_core::model::new_id()));
    let hint_id = format!("{id}-hint");
    let has_hint = hint.is_some();
    view! {
        <div class="field">
            <label for=id.clone()>{move || label.get()}{required.then_some(" *")}</label>
            <input id=id type=kind.unwrap_or_else(|| "text".into()) prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
                required=required
                autocomplete=autocomplete.unwrap_or_else(|| "off".into())
                inputmode=inputmode
                aria-describedby=has_hint.then(|| hint_id.clone())/>
            {hint.map(|h| view! { <small id=hint_id.to_string() class="hint">{move || h.get()}</small> })}
        </div>
    }
}

#[component]
pub fn TextArea(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(optional)] rows: Option<u32>,
) -> impl IntoView {
    let id = format!("f-{}", pp_core::model::new_id());
    view! {
        <div class="field">
            <label for=id.clone()>{move || label.get()}</label>
            <textarea id=id rows=rows.unwrap_or(3) prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))></textarea>
        </div>
    }
}

#[component]
pub fn Toggle(#[prop(into)] label: Signal<String>, value: RwSignal<bool>) -> impl IntoView {
    let id = format!("f-{}", pp_core::model::new_id());
    view! {
        <div class="field toggle">
            <input id=id.clone() type="checkbox" role="switch" prop:checked=move || value.get()
                on:change=move |ev| value.set(event_target_checked(&ev))/>
            <label for=id>{move || label.get()}</label>
        </div>
    }
}

/// Parse a user-typed decimal ("2,5" or "2.5").
pub fn parse_f64(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    if s.is_empty() {
        None
    } else {
        s.parse().ok().filter(|x: &f64| x.is_finite())
    }
}

/// Illustration of a dosage form (shown when a medicine has no photo).
/// 48×48 flat drawings, readable in light and dark themes. Decorative.
pub fn form_art_svg(form: pp_core::model::DosageForm) -> (&'static str, &'static str) {
    use pp_core::model::DosageForm as F;
    // (background tint, drawing)
    match form {
        F::Tablet => (
            "#dff3ee",
            r##"<g transform="rotate(-25 19 21)"><ellipse cx="19" cy="21" rx="12" ry="8" fill="#fff" stroke="#1f6f63" stroke-width="2"/><path d="M19 13.5v15" stroke="#1f6f63" stroke-width="1.6"/></g><circle cx="33" cy="33" r="7.5" fill="#9fd9c9" stroke="#1f6f63" stroke-width="2"/><path d="M29.5 31.5a4.5 4.5 0 014.5-3" stroke="#fff" stroke-width="1.6" fill="none" stroke-linecap="round"/>"##,
        ),
        F::Capsule => (
            "#fde9e4",
            r##"<g transform="rotate(-35 24 24)"><rect x="9" y="17" width="30" height="14" rx="7" fill="#fff" stroke="#b5452f" stroke-width="2"/><path d="M24 17v14" stroke="#b5452f" stroke-width="2"/><path d="M16 17h8v14h-8a7 7 0 010-14z" fill="#f08a72"/></g>"##,
        ),
        F::Syrup => (
            "#fff1d6",
            r##"<rect x="18" y="7" width="12" height="6" rx="1.5" fill="#8a5a00"/><path d="M16 15h16l2 5v19a3 3 0 01-3 3H17a3 3 0 01-3-3V20z" fill="#fff" stroke="#8a5a00" stroke-width="2"/><path d="M15 27h18v12a2 2 0 01-2 2H17a2 2 0 01-2-2z" fill="#f3c25b"/>"##,
        ),
        F::Drops | F::EyeDrops => (
            "#e1ecfa",
            r##"<rect x="20" y="6" width="8" height="8" rx="2" fill="#1f4f8a"/><path d="M17 16h14l2 4v18a3 3 0 01-3 3H18a3 3 0 01-3-3V20z" fill="#fff" stroke="#1f4f8a" stroke-width="2"/><path d="M24 24c3 4 4 6 4 8a4 4 0 01-8 0c0-2 1-4 4-8z" fill="#7fb0ec"/>"##,
        ),
        F::Sachet => (
            "#efe6fb",
            r##"<path d="M12 10h24v28l-3-2-3 2-3-2-3 2-3-2-3 2-3-2-3 2z" fill="#fff" stroke="#6b3fa0" stroke-width="2"/><path d="M12 15h24" stroke="#6b3fa0" stroke-width="2" stroke-dasharray="3 2"/><circle cx="24" cy="26" r="5" fill="#c8a8ef"/>"##,
        ),
        F::Spray => (
            "#e1ecfa",
            r##"<rect x="17" y="18" width="14" height="23" rx="3" fill="#fff" stroke="#1f4f8a" stroke-width="2"/><rect x="21" y="9" width="6" height="9" rx="1.5" fill="#1f4f8a"/><path d="M30 11h3M31 7l2-1M31 15l2 1" stroke="#7fb0ec" stroke-width="2" stroke-linecap="round"/><rect x="17" y="26" width="14" height="7" fill="#7fb0ec"/>"##,
        ),
        F::Cream | F::Ointment | F::Gel => (
            "#fdeef4",
            r##"<g transform="rotate(-30 24 24)"><path d="M10 18h22l4 3v6l-4 3H10z" fill="#fff" stroke="#a63a6b" stroke-width="2"/><rect x="36" y="21" width="5" height="6" rx="1" fill="#a63a6b"/><path d="M10 18v12" stroke="#a63a6b" stroke-width="3"/><rect x="16" y="21" width="10" height="6" rx="1" fill="#f2a9c8"/></g>"##,
        ),
        F::Suppository => (
            "#fff1d6",
            r##"<path d="M24 8c5 4 7 10 7 16v14a2 2 0 01-2 2H19a2 2 0 01-2-2V24c0-6 2-12 7-16z" fill="#fff" stroke="#8a5a00" stroke-width="2"/><path d="M17 31h14" stroke="#f3c25b" stroke-width="5"/>"##,
        ),
        F::Injection => (
            "#fde9e4",
            r##"<g transform="rotate(-45 24 24)"><rect x="18" y="12" width="12" height="22" rx="2" fill="#fff" stroke="#b5452f" stroke-width="2"/><rect x="18" y="22" width="12" height="12" fill="#f08a72"/><path d="M24 34v8M24 4v8M19 4h10" stroke="#b5452f" stroke-width="2" stroke-linecap="round"/></g>"##,
        ),
        F::Inhaler => (
            "#e1ecfa",
            r##"<path d="M20 8h10a2 2 0 012 2v20H18V10a2 2 0 012-2z" fill="#7fb0ec" stroke="#1f4f8a" stroke-width="2"/><path d="M14 28h20a2 2 0 012 2v6a2 2 0 01-2 2H14z" fill="#fff" stroke="#1f4f8a" stroke-width="2"/><rect x="9" y="30" width="5" height="6" rx="1" fill="#1f4f8a"/>"##,
        ),
        F::Patch => (
            "#dff3ee",
            r##"<rect x="9" y="14" width="30" height="20" rx="6" fill="#fff" stroke="#1f6f63" stroke-width="2"/><rect x="17" y="18" width="14" height="12" rx="2" fill="#9fd9c9"/><circle cx="13" cy="20" r="1" fill="#1f6f63"/><circle cx="13" cy="28" r="1" fill="#1f6f63"/><circle cx="35" cy="20" r="1" fill="#1f6f63"/><circle cx="35" cy="28" r="1" fill="#1f6f63"/>"##,
        ),
        F::Lozenge => (
            "#fdeef4",
            r##"<path d="M24 9l13 15-13 15-13-15z" fill="#f2a9c8" stroke="#a63a6b" stroke-width="2"/><path d="M19 24h10" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/>"##,
        ),
        F::Other => (
            "#eaf1ef",
            r##"<rect x="9" y="14" width="30" height="24" rx="3" fill="#fff" stroke="#1f6f63" stroke-width="2"/><path d="M9 20h30" stroke="#1f6f63" stroke-width="2"/><path d="M24 25v8M20 29h8" stroke="#1f6f63" stroke-width="2.5" stroke-linecap="round"/>"##,
        ),
    }
}

#[component]
pub fn FormArt(
    form: pp_core::model::DosageForm,
    #[prop(optional)] size: Option<u32>,
) -> impl IntoView {
    let (bg, art) = form_art_svg(form);
    let s = size.unwrap_or(52);
    match form_art_image(form) {
        Some(src) => view! {
            <span class="form-art form-art-img" style:width=format!("{s}px") style:height=format!("{s}px") aria-hidden="true">
                <img src=src alt="" width=s height=s loading="lazy"/>
            </span>
        }
        .into_any(),
        None => view! {
            <span class="form-art" style:background=bg style:width=format!("{s}px") style:height=format!("{s}px") aria-hidden="true">
                <svg viewBox="0 0 48 48" width=s height=s inner_html=art></svg>
            </span>
        }
        .into_any(),
    }
}

/// Illustration Midjourney retenue pour la forme (comparée à 96 px avec le
/// pictogramme). Suppositoire, injection et pastille gardent le pictogramme :
/// les images étaient ambiguës, et la pastille ressemblait à un bonbon.
pub fn form_art_image(form: pp_core::model::DosageForm) -> Option<&'static str> {
    use pp_core::model::DosageForm as F;
    Some(match form {
        F::Tablet => "art/form-tablet.webp",
        F::Capsule => "art/form-capsule.webp",
        F::Syrup => "art/form-syrup.webp",
        F::Drops => "art/form-drops.webp",
        F::EyeDrops => "art/form-eyedrops.webp",
        F::Sachet => "art/form-sachet.webp",
        F::Spray => "art/form-spray.webp",
        F::Cream => "art/form-cream.webp",
        F::Ointment => "art/form-ointment.webp",
        F::Gel => "art/form-gel.webp",
        F::Patch => "art/form-patch.webp",
        F::Inhaler => "art/form-inhaler.webp",
        F::Other => "art/form-other.webp",
        F::Suppository | F::Injection | F::Lozenge => return None,
    })
}

/// True when `code` is a product of the Belgian SAM catalogue.
pub fn is_sam_product(code: &str) -> bool {
    !code.is_empty()
        && state().catalogue.with(|c| {
            c.as_ref()
                .and_then(|c| c.by_code(code))
                .is_some_and(|p| p.country == "BE")
        })
}

/// Attribution required by the SAM reuse licence (art. 3.2 and 3.5): source, managers'
/// logos, SAM v2 version, date of the data and "unofficial reuse" notice. Shown on every
/// screen that displays SAM data.
#[component]
pub fn SamCredit() -> impl IntoView {
    let st = state();
    let version = move || {
        st.catalogue.with(|c| {
            c.as_ref()
                .and_then(|c| pp_core::catalogue::sam_version(&c.header))
                .unwrap_or_default()
        })
    };
    view! {
        <div class="sam-credit" role="note">
            <div class="sam-logos" aria-hidden="true">
                <img src="sources/afmps.png" alt=""/>
                <img src="sources/cbip.png" alt=""/>
                <img src="sources/inami.png" alt=""/>
                <img src="sources/economie.svg" alt=""/>
            </div>
            <p class="small muted">
                {move || {
                    let (v, d) = version();
                    crate::state::trf("sam.credit", &[("version", &v), ("date", &d)])
                }}
            </p>
        </div>
    }
}

/// Acceptance of the SAM reuse licence (art. 3.4), required before the Belgian catalogue
/// is loaded. Shown to users whose country is Belgium until they accept.
#[component]
pub fn SamLicenceCard() -> impl IntoView {
    let st = state();
    let needed = move || {
        st.vault.with(|v| {
            v.as_ref()
                .is_some_and(|v| v.settings.country == "BE" && !v.settings.sam_licence_accepted)
        })
    };
    let checked = RwSignal::new(false);
    let licence_url = move || {
        if st.lang.get().code() == "nl" {
            pp_core::catalogue::SAM_LICENCE_URL_NL
        } else {
            pp_core::catalogue::SAM_LICENCE_URL_FR
        }
    };
    view! {
        <Show when=needed>
            <div class="card stack sam-licence">
                <h3>{move || tr("sam.licence_title")}</h3>
                <p class="small">{move || tr("sam.licence_body")}</p>
                <button class="btn btn-small" type="button" on:click=move |_| crate::bridge::open_url(licence_url().to_string())>
                    {move || tr("sam.licence_read")}
                </button>
                <label class="check">
                    <input type="checkbox" prop:checked=move || checked.get() on:change=move |ev| checked.set(event_target_checked(&ev))/>
                    <span>{move || tr("sam.licence_accept")}</span>
                </label>
                <button class="btn btn-primary" type="button" disabled=move || !checked.get() on:click=move |_| {
                    st.mutate(|v| v.settings.sam_licence_accepted = true);
                    st.load_catalogue();
                }>{move || tr("sam.licence_enable")}</button>
            </div>
        </Show>
    }
}
