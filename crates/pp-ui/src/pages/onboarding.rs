//! First launch (language, profile, disclaimer, lock) and the lock screen.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::crypto::{lockout_delay, password_is_acceptable, pin_is_acceptable};
use pp_core::model::{LockKind, ProfileKind, Vault};
use pp_core::Lang;

use crate::bridge;
use crate::components::{Icon, TextField};
use crate::state::{
    lockout_remaining, now, register_failure, reset_failures, state, tr, tr_now, trf, Phase,
};

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Welcome,
    Profile,
    Lock,
    Transfer,
}

#[component]
pub fn Onboarding() -> impl IntoView {
    let st = state();
    let step = RwSignal::new(Step::Welcome);
    let kind = RwSignal::new(ProfileKind::Personal);
    let name = RwSignal::new(String::new());
    let specialty = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());

    let finish = Callback::new(move |(lock, secret): (LockKind, String)| {
        busy.set(true);
        let lang = st.lang.get_untracked();
        // Prénom facultatif pour un particulier : « Moi » par défaut, modifiable ensuite.
        let typed = name.get_untracked().trim().to_string();
        let shown = if typed.is_empty() {
            tr_now("onboarding.default_name")
        } else {
            typed
        };
        let mut v = Vault::new(kind.get_untracked(), &shown, lang, now());
        v.profile.specialty = specialty.get_untracked().trim().to_string();
        v.settings.disclaimer_accepted = true;
        let tag = bridge::browserLanguage();
        if let Some(cc) = tag.split(['-', '_']).nth(1) {
            v.settings.country = cc.to_uppercase();
        } else {
            v.settings.country = match lang {
                Lang::Fr => "FR",
                Lang::Nl => "NL",
                Lang::De => "DE",
                Lang::It => "IT",
                Lang::Pt => "PT",
                Lang::Es => "ES",
                Lang::En => "BE",
            }
            .into();
        }
        spawn_local(async move {
            if let Err(e) = st.create(v, lock, &secret).await {
                error.set(e);
                busy.set(false);
            }
        });
    });

    view! {
        <div class="onboarding">
            <div class="brand">
                <img src="icons/icon-192.png" alt="" width="72" height="72"/>
                <p class="brand-name">"PocketPharma"</p>
            </div>
            {move || match step.get() {
                Step::Welcome => view! {
                    <section class="stack">
                        <img class="onboard-hero" src="art/onboard-welcome.webp" alt="" width="160" height="160"/>
                        <h1 id="page-title" tabindex="-1">{move || tr("onboarding.welcome")}</h1>
                        <p class="lead">{move || tr("onboarding.intro")}</p>
                        <div class="field">
                            <label for="ob-lang">{move || tr("onboarding.choose_language")}</label>
                            <select id="ob-lang" on:change=move |ev| st.lang.set(Lang::from_tag(&event_target_value(&ev)))>
                                {Lang::ALL.into_iter().map(|l| view! {
                                    <option value=l.code() selected=move || st.lang.get() == l>{l.native_name()}</option>
                                }).collect_view()}
                            </select>
                        </div>
                        <div class="card privacy-card">
                            <img class="onboard-art" src="art/onboard-privacy.webp" alt="" width="96" height="96"/>
                            <h2><Icon name="lock"/>" "{move || tr("onboarding.privacy_title")}</h2>
                            <p>{move || tr("onboarding.privacy_body")}</p>
                        </div>
                        // Avertissement (ex-écran séparé) : lu avant de continuer.
                        <div class="disclaimer"><p>{move || tr("onboarding.disclaimer_body")}</p></div>
                        <button class="btn btn-primary btn-block" type="button" on:click=move |_| step.set(Step::Profile)>
                            {move || tr("onboarding.disclaimer_continue")}
                        </button>
                        <button class="btn btn-block" type="button" on:click=move |_| st.start_demo()>
                            {move || tr("demo.try")}
                        </button>
                        <button class="btn btn-ghost btn-block" type="button" on:click=move |_| step.set(Step::Transfer)>
                            <Icon name="transfer"/>" "{move || tr("transfer.import")}
                        </button>
                    </section>
                }.into_any(),
                Step::Profile => view! {
                    <section class="stack">
                        <h1 id="page-title" tabindex="-1">{move || tr("onboarding.choose_profile")}</h1>
                        <div class="stack" role="radiogroup" aria-labelledby="page-title">
                            {[(ProfileKind::Personal, "users", "onboarding.personal", "onboarding.personal_desc"),
                              (ProfileKind::Professional, "stetho", "onboarding.professional", "onboarding.professional_desc")]
                                .into_iter().map(|(k, icon, title, desc)| view! {
                                    <button type="button" role="radio" class="choice-card" class:on=move || kind.get() == k
                                        aria-checked=move || (kind.get() == k).to_string()
                                        on:click=move |_| kind.set(k)>
                                        <Icon name=icon size=32/>
                                        <span><strong>{move || tr(title)}</strong><br/><span class="muted">{move || tr(desc)}</span></span>
                                    </button>
                                }).collect_view()}
                        </div>
                        <p class="small muted">{move || tr("onboarding.profile_final")}</p>
                        <TextField label=Signal::derive(move || if kind.get() == ProfileKind::Professional { tr("onboarding.your_name_pro") } else { tr("onboarding.your_name_optional") })
                            value=name autocomplete="given-name"/>
                        <Show when=move || kind.get() == ProfileKind::Professional>
                            <TextField label=Signal::derive(move || tr("onboarding.specialty")) value=specialty/>
                        </Show>
                        <div class="row between">
                            <button class="btn" type="button" on:click=move |_| step.set(Step::Welcome)>{move || tr("common.back")}</button>
                            <button class="btn btn-primary" type="button"
                                disabled=move || kind.get() == ProfileKind::Professional && name.get().trim().is_empty()
                                on:click=move |_| step.set(Step::Lock)>{move || tr("common.next")}</button>
                        </div>
                    </section>
                }.into_any(),
                Step::Lock => view! {
                    <section class="stack">
                        <h1 id="page-title" tabindex="-1">{move || tr("onboarding.lock_title")}</h1>
                        <p>{move || tr("onboarding.lock_body")}</p>
                        <Show when=move || !busy.get() fallback=move || view! { <p class="loading" aria-busy="true">{tr("common.loading")}</p> }>
                            <SecretSetup on_done=finish allow_none=true/>
                        </Show>
                        <Show when=move || !error.get().is_empty()>
                            <p class="error" role="alert">{move || error.get()}</p>
                        </Show>
                        <button class="btn btn-ghost" type="button" on:click=move |_| step.set(Step::Profile)>{move || tr("common.back")}</button>
                    </section>
                }.into_any(),
                Step::Transfer => view! {
                    <section class="stack">
                        <h1 id="page-title" tabindex="-1">{move || tr("transfer.import")}</h1>
                        <p>{move || tr("transfer.import_desc")}</p>
                        <crate::pages::share::TransferImport on_cancel=Callback::new(move |_| step.set(Step::Welcome))/>
                    </section>
                }.into_any(),
            }}
        </div>
    }
}

/// Lets the user choose PIN / password / none, validates and confirms it,
/// then calls `on_done((kind, secret))`. `allow_none` shows the "no protection" option.
#[component]
pub fn SecretSetup(
    on_done: Callback<(LockKind, String)>,
    #[prop(optional)] allow_none: bool,
) -> impl IntoView {
    let kind = RwSignal::new(LockKind::Pin);
    let first = RwSignal::new(String::new());
    let second = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());

    let submit = move || {
        let k = kind.get_untracked();
        let (a, b) = (first.get_untracked(), second.get_untracked());
        if k == LockKind::None {
            on_done.run((k, String::new()));
            return;
        }
        let ok = match k {
            LockKind::Pin => pin_is_acceptable(&a),
            _ => password_is_acceptable(&a),
        };
        if !ok {
            error.set(tr_now(if k == LockKind::Pin {
                "lock.weak_pin"
            } else {
                "lock.weak_password"
            }));
        } else if a != b {
            error.set(tr_now("lock.mismatch"));
        } else {
            error.set(String::new());
            on_done.run((k, a));
        }
    };

    let options = move || {
        let mut v = vec![
            (LockKind::Pin, "lock.pin"),
            (LockKind::Password, "lock.password"),
        ];
        if allow_none {
            v.push((LockKind::None, "lock.none"));
        }
        v
    };

    view! {
        <form class="stack" on:submit=move |ev| { ev.prevent_default(); submit(); }>
            <div class="seg" role="radiogroup" aria-label=move || tr("onboarding.lock_title")>
                {move || options().into_iter().map(|(k, label)| view! {
                    <button type="button" role="radio" class="chip" class:on=move || kind.get() == k
                        aria-checked=move || (kind.get() == k).to_string()
                        on:click=move |_| { kind.set(k); first.set(String::new()); second.set(String::new()); error.set(String::new()); }>
                        {move || tr(label)}
                    </button>
                }).collect_view()}
            </div>
            {move || match kind.get() {
                LockKind::None => view! { <div class="disclaimer"><p>{tr("lock.none_warning")}</p></div> }.into_any(),
                k => {
                    let pin = k == LockKind::Pin;
                    view! {
                        <div class="field">
                            <label for="sec-1">{tr(if pin { "lock.choose_pin" } else { "lock.choose_password" })}</label>
                            <input id="sec-1" type="password" autocomplete="new-password"
                                inputmode=if pin { "numeric" } else { "text" } maxlength=if pin { "12" } else { "128" }
                                class:pin-input=pin prop:value=move || first.get() on:input=move |ev| first.set(event_target_value(&ev))/>
                        </div>
                        <div class="field">
                            <label for="sec-2">{tr(if pin { "lock.confirm_pin" } else { "lock.confirm_password" })}</label>
                            <input id="sec-2" type="password" autocomplete="new-password"
                                inputmode=if pin { "numeric" } else { "text" } maxlength=if pin { "12" } else { "128" }
                                class:pin-input=pin prop:value=move || second.get() on:input=move |ev| second.set(event_target_value(&ev))/>
                        </div>
                    }.into_any()
                }
            }}
            <Show when=move || !error.get().is_empty()>
                <p class="error" role="alert">{move || error.get()}</p>
            </Show>
            <button class="btn btn-primary btn-block" type="submit">{move || tr("onboarding.start")}</button>
        </form>
    }
}

#[component]
pub fn LockScreen() -> impl IntoView {
    let st = state();
    let secret = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let forgot = RwSignal::new(false);
    let pin = bridge::prefGet("lock").as_deref() != Some("password");

    let submit = move || {
        let wait = lockout_remaining();
        if wait > 0 {
            error.set(crate::state::trf_now(
                "lock.wait",
                &[("seconds", &wait.to_string())],
            ));
            return;
        }
        busy.set(true);
        let s = secret.get_untracked();
        spawn_local(async move {
            match st.unlock(&s).await {
                Ok(()) => reset_failures(),
                Err(pp_core::Error::WrongSecret) => {
                    register_failure();
                    let w = lockout_remaining();
                    error.set(if w > 0 {
                        crate::state::trf_now("lock.wait", &[("seconds", &w.to_string())])
                    } else {
                        tr_now("error.wrong_secret")
                    });
                    secret.set(String::new());
                    busy.set(false);
                }
                Err(e) => {
                    error.set(tr_now(e.key()));
                    busy.set(false);
                }
            }
        });
    };
    let _ = lockout_delay;

    view! {
        <div class="onboarding lock">
            <div class="brand">
                <img src="icons/icon-192.png" alt="" width="72" height="72"/>
                <h1 id="page-title" tabindex="-1">{move || tr("lock.locked")}</h1>
            </div>
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); submit(); }>
                <div class="field">
                    <label for="unlock">{move || tr(if pin { "lock.enter_pin" } else { "lock.enter_password" })}</label>
                    <input id="unlock" type="password" autocomplete="current-password" autofocus=true
                        inputmode=if pin { "numeric" } else { "text" } class:pin-input=pin
                        prop:value=move || secret.get() on:input=move |ev| secret.set(event_target_value(&ev))/>
                </div>
                <Show when=move || !error.get().is_empty()>
                    <p class="error" role="alert">{move || error.get()}</p>
                </Show>
                <button class="btn btn-primary btn-block" type="submit" disabled=move || busy.get() || secret.get().is_empty()>
                    {move || if busy.get() { tr("lock.unlocking") } else { tr("lock.unlock") }}
                </button>
                <button class="btn btn-ghost" type="button" on:click=move |_| forgot.update(|f| *f = !*f)>{move || tr("lock.forgot")}</button>
                <Show when=move || forgot.get()>
                    <div class="disclaimer">
                        <p>{move || tr("lock.forgot_body")}</p>
                        <EraseFromLock/>
                    </div>
                </Show>
            </form>
            <p class="small muted center">{move || trf("settings.version", &[("version", &st.info.get().version)])}</p>
        </div>
    }
}

/// "Forgot PIN" → erase with a typed confirmation word.
#[component]
fn EraseFromLock() -> impl IntoView {
    let st = state();
    let word = RwSignal::new(String::new());
    view! {
        <div class="stack">
            <TextField label=Signal::derive(move || tr("settings.erase_step2")) value=word/>
            <button class="btn btn-danger" type="button" disabled=move || word.get() != tr("settings.erase_word")
                on:click=move |_| { spawn_local(async move { st.wipe().await; st.phase.set(Phase::Onboarding); }); }>
                {move || tr("settings.erase")}
            </button>
        </div>
    }
}
