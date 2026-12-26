use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::prelude::*;

use crate::bridge;
use crate::components::Icon;
use crate::pages;
use crate::state::{now, state, tr, AppState, Page, Phase};

#[component]
pub fn App() -> impl IntoView {
    let st = AppState::new();
    provide_context(st);

    // Start-up: platform info, existing vault?
    spawn_local(async move {
        st.info.set(bridge::app_info().await);
        bridge::registerServiceWorker();
        match bridge::vault_read().await {
            Ok(Some(blob)) => {
                st.blob.set_value(Some(blob));
                if bridge::prefGet("lock").as_deref() == Some("none") && st.unlock("").await.is_ok()
                {
                    return;
                }
                st.phase.set(Phase::Locked);
            }
            _ => {
                #[cfg(debug_assertions)]
                {
                    let q = web_sys::window()
                        .and_then(|w| w.location().search().ok())
                        .unwrap_or_default();
                    if q.contains("demo") {
                        let lang = st.lang.get_untracked();
                        let v = if q.contains("demo=pro") {
                            crate::demo::professional(lang, now())
                        } else {
                            crate::demo::personal(lang, now())
                        };
                        if st
                            .create(v, pp_core::model::LockKind::None, "")
                            .await
                            .is_ok()
                        {
                            return;
                        }
                    }
                }
                st.phase.set(Phase::Onboarding)
            }
        }
    });

    // Desktop updater banner.
    let cb = Closure::<dyn FnMut(String)>::new(move |v: String| st.update_ready.set(Some(v)));
    bridge::onUpdateReady(&cb);
    cb.forget();

    // Bouton retour (Android, navigateur) : ferme d'abord une fenêtre ouverte
    // (géré dans bridge.js), puis revient à la page précédente. Rien hors de
    // la phase déverrouillée, pour ne jamais passer outre l'écran du PIN.
    let back = Closure::<dyn FnMut()>::new(move || {
        if st.can_go_back() {
            st.back();
        }
        bridge::setBackPage(st.can_go_back());
    });
    bridge::onBack(&back);
    back.forget();
    Effect::new(move |_| {
        st.phase.track();
        st.page.track();
        st.vault.with(|v| v.as_ref().map(|v| v.profile.kind));
        bridge::setBackPage(st.can_go_back());
    });

    // Clock tick + auto-lock.
    let tick = Closure::<dyn FnMut()>::new(move || {
        st.tick.update(|t| *t += 1);
        if st.phase.get_untracked() == Phase::Unlocked {
            let mins = st.vault.with_untracked(|v| {
                v.as_ref()
                    .filter(|v| v.lock != pp_core::model::LockKind::None)
                    .map(|v| v.settings.auto_lock_minutes)
                    .unwrap_or(0)
            });
            if mins > 0 && js_sys::Date::now() - bridge::lastActivityMs() > mins as f64 * 60_000.0 {
                st.lock();
            }
        }
    });
    let _ = web_sys::window()
        .unwrap()
        .set_interval_with_callback_and_timeout_and_arguments_0(
            tick.as_ref().unchecked_ref(),
            30_000,
        );
    tick.forget();

    // Keep <html lang> and theme in sync.
    Effect::new(move |_| bridge::setDocumentLang(st.lang.get().code()));
    Effect::new(move |_| {
        let theme = st
            .vault
            .with(|v| v.as_ref().map(|v| v.settings.theme))
            .unwrap_or_default();
        bridge::setTheme(match theme {
            pp_core::model::Theme::System => "system",
            pp_core::model::Theme::Light => "light",
            pp_core::model::Theme::Dark => "dark",
        });
    });
    // Move focus to the page title on navigation (screen readers).
    Effect::new(move |_| {
        st.page.track();
        spawn_local(async {
            crate::state::sleep_ms(20).await;
            bridge::focusById("page-title")
        });
    });

    view! {
        <a class="skip-link" href="#main">{move || tr("common.skip_to_content")}</a>
        <div id="sr-live" class="sr-only" aria-live="polite"></div>
        {move || match st.phase.get() {
            Phase::Loading => view! { <div class="splash" aria-busy="true"><div class="logo-mark"></div></div> }.into_any(),
            Phase::Onboarding => view! { <pages::onboarding::Onboarding/> }.into_any(),
            Phase::Locked => view! { <pages::onboarding::LockScreen/> }.into_any(),
            Phase::Unlocked => view! { <Shell/> }.into_any(),
        }}
        <Show when=move || st.toast.get().is_some()>
            <div class="toast" role="status">{move || st.toast.get().unwrap_or_default()}</div>
        </Show>
    }
}

#[component]
fn Shell() -> impl IntoView {
    let st = state();
    let _ = now();
    view! {
        <Show when=move || st.demo.get()>
            <div class="update-banner demo-banner" role="status">
                <span>{move || tr("demo.banner")}</span>
                <button class="btn btn-small btn-light" type="button" on:click=move |_| st.end_demo()>{move || tr("demo.create")}</button>
            </div>
        </Show>
        <Show when=move || st.update_ready.get().is_some()>
            <div class="update-banner" role="status">
                <span>{move || crate::state::trf("home.update_ready", &[("version", &st.update_ready.get().unwrap_or_default())])}</span>
                <button class="btn btn-small btn-light" type="button" on:click=move |_| bridge::restart_app()>{move || tr("home.restart")}</button>
            </div>
        </Show>
        <main id="main" class="main">
            {move || {
                let p = st.page.get();
                match p {
                    Page::Home => view! { <pages::home::HomePage/> }.into_any(),
                    Page::Pharmacy => view! { <pages::pharmacy::PharmacyPage/> }.into_any(),
                    Page::Item(id) => view! { <pages::item::ItemPage id=id/> }.into_any(),
                    Page::ItemEdit { id, scan } => view! { <pages::pharmacy::ItemEditPage id=id scan=scan/> }.into_any(),
                    Page::Treatments => view! { <pages::treatments::TreatmentsPage/> }.into_any(),
                    Page::TreatmentEdit { id, item } => view! { <pages::treatments::TreatmentEditPage id=id item=item/> }.into_any(),
                    Page::People => view! { <pages::people::PeoplePage/> }.into_any(),
                    Page::Symptoms => view! { <pages::symptoms::SymptomsPage/> }.into_any(),
                    Page::Map => view! { <pages::map::MapPage/> }.into_any(),
                    Page::Contacts => view! { <pages::contacts::ContactsPage/> }.into_any(),
                    Page::Share => view! { <pages::share::SharePage/> }.into_any(),
                    Page::Transfer => view! { <pages::share::TransferPage/> }.into_any(),
                    Page::Patients => view! { <pages::patients::PatientsPage/> }.into_any(),
                    Page::Patient(id) => view! { <pages::patients::PatientPage id=id/> }.into_any(),
                    Page::Settings => view! { <pages::settings::SettingsPage/> }.into_any(),
                    Page::More => view! { <pages::more::MorePage/> }.into_any(),
                    Page::Sos => view! { <pages::sos::SosPage/> }.into_any(),
                    Page::SosText => view! { <pages::sos::SosTextPage/> }.into_any(),
                    Page::FirstAid(id) => view! { <pages::sos::FirstAidPage id=id/> }.into_any(),
                }
            }}
        </main>
        <BottomNav/>
    }
}

#[component]
fn BottomNav() -> impl IntoView {
    let st = state();
    let tabs = move || -> Vec<(Page, &'static str, &'static str)> {
        if st.is_pro() {
            vec![
                (Page::Patients, "users", "nav.patients"),
                (Page::Map, "map", "nav.map"),
                (Page::Sos, "sos", "sos.title"),
                (Page::Settings, "settings", "nav.settings"),
            ]
        } else {
            vec![
                (Page::Home, "home", "nav.home"),
                (Page::Pharmacy, "box", "nav.pharmacy"),
                (Page::Treatments, "pill", "nav.treatments"),
                (Page::Symptoms, "stetho", "nav.symptoms"),
                (Page::More, "more", "nav.more"),
            ]
        }
    };
    let section = move |p: &Page| -> Page {
        match p {
            Page::ItemEdit { .. } | Page::Item(_) => Page::Pharmacy,
            Page::TreatmentEdit { .. } => Page::Treatments,
            Page::Patient(_) => Page::Patients,
            Page::People
            | Page::Contacts
            | Page::Share
            | Page::Transfer
            | Page::Settings
            | Page::Map
            | Page::Sos
            | Page::SosText
            | Page::FirstAid(_)
                if !st.is_pro() =>
            {
                Page::More
            }
            Page::Transfer => Page::Settings,
            other => other.clone(),
        }
    };
    view! {
        <nav class="bottom-nav" aria-label="PocketPharma">
            {move || tabs().into_iter().map(|(p, icon, label)| {
                let p2 = p.clone();
                let current = move || section(&st.page.get()) == p2;
                let p3 = p.clone();
                view! {
                    <button type="button" class="tab" class:active=current.clone()
                        aria-current=move || if current() { Some("page") } else { None }
                        on:click=move |_| st.tab(p3.clone())>
                        <Icon name=icon/>
                        <span>{move || tr(label)}</span>
                    </button>
                }
            }).collect_view()}
        </nav>
    }
}
