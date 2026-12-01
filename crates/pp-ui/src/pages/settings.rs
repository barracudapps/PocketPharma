//! Settings page.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::model::{LockKind, ProfileKind, Theme, Vault};
use pp_core::Lang;

use crate::bridge;
use crate::components::{Confirm, Modal, PageHeader, SamCredit, SamLicenceCard, Toggle};
use crate::pages::onboarding::SecretSetup;
use crate::state::{now, sleep_ms, state, tr, tr_now, trf, Page};

const COUNTRIES: [&str; 10] = ["BE", "FR", "NL", "LU", "DE", "AT", "IT", "PT", "ES", "CH"];

fn country_name(c: &str) -> &'static str {
    match c {
        "BE" => "Belgique / België",
        "FR" => "France",
        "NL" => "Nederland",
        "LU" => "Luxembourg",
        "DE" => "Deutschland",
        "AT" => "Österreich",
        "IT" => "Italia",
        "PT" => "Portugal",
        "ES" => "España",
        "CH" => "Schweiz / Suisse / Svizzera",
        _ => "",
    }
}

fn lock_label(l: LockKind) -> String {
    tr(match l {
        LockKind::Pin => "lock.pin",
        LockKind::Password => "lock.password",
        LockKind::None => "lock.none",
    })
}

#[component]
pub fn SettingsPage() -> impl IntoView {
    let st = state();
    let pro = st.is_pro();

    let settings = move || {
        st.vault
            .with(|v| v.as_ref().map(|v| v.settings.clone()).unwrap_or_default())
    };
    let lock = move || {
        st.vault
            .with(|v| v.as_ref().map(|v| v.lock).unwrap_or(LockKind::None))
    };

    // General -----------------------------------------------------------
    let theme_btn = move |t: Theme, key: &'static str| {
        view! {
            <button type="button" class="chip" class:on=move || settings().theme == t
                aria-pressed=move || (settings().theme == t).to_string()
                on:click=move |_| st.mutate(|v| v.settings.theme = t)>
                {move || tr(key)}
            </button>
        }
    };

    // Reminders ---------------------------------------------------------
    let notif = RwSignal::new(settings().notifications);
    let notif_busy = RwSignal::new(false);
    Effect::new(move |prev: Option<bool>| {
        let want = notif.get();
        if prev.is_none()
            || want
                == st
                    .vault
                    .with_untracked(|v| v.as_ref().is_some_and(|v| v.settings.notifications))
        {
            return want;
        }
        if want {
            spawn_local(async move {
                if bridge::request_notification_permission().await {
                    st.mutate(|v| v.settings.notifications = true);
                    st.reschedule();
                } else {
                    notif.set(false);
                    st.toast(tr_now("settings.notif_denied"));
                }
            });
        } else {
            st.mutate(|v| v.settings.notifications = false);
            st.reschedule();
        }
        want
    });
    let _ = notif_busy;

    let expiry = RwSignal::new(settings().expiry_warning_days.to_string());
    let auto_lock = RwSignal::new(settings().auto_lock_minutes.to_string());

    let number_field = move |id: &'static str,
                             label: &'static str,
                             sig: RwSignal<String>,
                             min: u32,
                             max: u32,
                             apply: fn(&mut Vault, u32)| {
        view! {
            <div class="field">
                <label for=id>{move || tr(label)}</label>
                <input id=id type="number" inputmode="numeric" min=min max=max prop:value=move || sig.get()
                    on:input=move |ev| sig.set(event_target_value(&ev))
                    on:change=move |_| {
                        let n = sig.get_untracked().trim().parse::<f64>().ok().map(|x| x.round().clamp(min as f64, max as f64) as u32).unwrap_or(min);
                        sig.set(n.to_string());
                        st.mutate(|v| apply(v, n));
                    }/>
            </div>
        }
    };

    // Security ----------------------------------------------------------
    let change_open = RwSignal::new(false);
    let on_secret = Callback::new(move |(kind, secret): (LockKind, String)| {
        spawn_local(async move {
            match st.change_secret(kind, &secret).await {
                Ok(()) => {
                    change_open.set(false);
                    st.toast(tr_now("common.saved"));
                }
                Err(_) => st.toast(tr_now("error.generic")),
            }
        });
    });

    // My data -----------------------------------------------------------
    let date = move || now().date().format("%Y-%m-%d").to_string();
    let backup = move |_| {
        let Some(key) = st.key.get_value() else {
            return;
        };
        let Some(Ok(blob)) = st.vault.with_untracked(|v| v.as_ref().map(|v| key.seal(v))) else {
            st.toast(tr_now("error.generic"));
            return;
        };
        spawn_local(async move {
            if bridge::save_text_file(&format!("pocketpharma-backup-{}.ppv", date()), &blob).await {
                st.toast(tr_now("settings.backup_saved"));
            }
        });
    };

    let restore_open = RwSignal::new(false);
    let restore_blob = StoredValue::new(String::new());
    let restore_secret = RwSignal::new(String::new());
    let restore_error = RwSignal::new(None::<String>);
    let restore_busy = RwSignal::new(false);
    let restore_vault = StoredValue::new(None::<(Vault, String)>);
    let restore_confirm = RwSignal::new(false);

    let pick_backup = move |_| {
        spawn_local(async move {
            if let Some(blob) = bridge::open_text_file().await {
                restore_blob.set_value(blob);
                restore_secret.set(String::new());
                restore_error.set(None);
                restore_open.set(true);
            }
        });
    };
    let try_restore = move || {
        if restore_busy.get_untracked() {
            return;
        }
        let secret = restore_secret.get_untracked();
        restore_busy.set(true);
        restore_error.set(None);
        spawn_local(async move {
            sleep_ms(30).await;
            let blob = restore_blob.get_value();
            match pp_core::crypto::open::<Vault>(&blob, &secret) {
                Ok((v, _key)) => {
                    restore_vault.set_value(Some((v, secret)));
                    restore_open.set(false);
                    restore_secret.set(String::new());
                    restore_confirm.set(true);
                }
                Err(pp_core::Error::WrongSecret) => {
                    restore_error.set(Some(tr_now("error.wrong_secret")))
                }
                Err(_) => restore_error.set(Some(tr_now("error.format"))),
            }
            restore_busy.set(false);
        });
    };
    let do_restore = move || {
        let Some((v, secret)) = restore_vault.try_update_value(|x| x.take()).flatten() else {
            return;
        };
        spawn_local(async move {
            let lock = v.lock;
            match st.create(v, lock, &secret).await {
                Ok(()) => st.toast(tr_now("settings.restore_done")),
                Err(_) => st.toast(tr_now("error.generic")),
            }
        });
    };

    let export_confirm = RwSignal::new(false);
    let do_export = move || {
        let Some(json) = st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| serde_json::to_string_pretty(v).ok())
        }) else {
            st.toast(tr_now("error.generic"));
            return;
        };
        spawn_local(async move {
            if bridge::save_text_file(&format!("pocketpharma-export-{}.json", date()), &json).await
            {
                st.toast(tr_now("settings.export_saved"));
            }
        });
    };

    // Danger zone -------------------------------------------------------
    let erase1 = RwSignal::new(false);
    let erase2 = RwSignal::new(false);
    let erase_typed = RwSignal::new(String::new());
    let erasing = RwSignal::new(false);

    // About -------------------------------------------------------------
    let legal = move |doc: &'static str| {
        let lang = st.lang.get_untracked();
        bridge::open_url(format!(
            "https://barracudapps.github.io/PocketPharma/legal/{doc}.{}.html",
            lang.code()
        ));
    };

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("settings.title")) back=!pro/>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.general")}</h2>
                <div class="field">
                    <label for="set-lang">{move || tr("settings.language")}</label>
                    <select id="set-lang" on:change=move |ev| {
                        let code = event_target_value(&ev);
                        if let Some(l) = Lang::ALL.iter().copied().find(|l| l.code() == code) {
                            st.mutate(|v| v.settings.lang = l);
                            st.lang.set(l);
                            st.reschedule();
                        }
                    }>
                        {Lang::ALL.iter().map(|l| {
                            let l = *l;
                            view! { <option value=l.code() selected=move || st.lang.get() == l>{l.native_name()}</option> }
                        }).collect_view()}
                    </select>
                </div>
                <div class="field">
                    <label for="set-country">{move || tr("settings.country")}</label>
                    <select id="set-country" on:change=move |ev| {
                        let c = event_target_value(&ev);
                        st.mutate(|v| v.settings.country = c);
                        st.load_catalogue();
                    }>
                        {COUNTRIES.iter().map(|c| {
                            let c = *c;
                            view! { <option value=c selected=move || settings().country == c>{format!("{} ({c})", country_name(c))}</option> }
                        }).collect_view()}
                    </select>
                </div>
                <SamLicenceCard/>
                <p class="muted small" role="status">
                    {move || match st.catalogue.get() {
                        Some(c) => trf("settings.catalogue", &[("count", &c.len().to_string()), ("country", &settings().country)]),
                        None => tr("settings.catalogue_none"),
                    }}
                </p>
                <div role="group" aria-labelledby="set-theme-label">
                    <span id="set-theme-label" class="label">{move || tr("settings.theme")}</span>
                    <div class="seg">
                        {theme_btn(Theme::System, "settings.theme_system")}
                        {theme_btn(Theme::Light, "settings.theme_light")}
                        {theme_btn(Theme::Dark, "settings.theme_dark")}
                    </div>
                </div>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.reminders")}</h2>
                <Toggle label=Signal::derive(move || tr("settings.notifications")) value=notif/>
                {number_field("set-expiry", "settings.expiry_days", expiry, 1, 365, |v, n| v.settings.expiry_warning_days = n)}
                <p class="muted small">{move || tr("settings.history_kept")}</p>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.online")}</h2>
                <p class="small muted">{move || tr("settings.online_desc")}</p>
                <OnlineToggle label="settings.map_consent" get=|v: &Vault| v.settings.map_consent set=|v: &mut Vault, b| v.settings.map_consent = b/>
                <OnlineToggle label="settings.images_consent" get=|v: &Vault| v.settings.images_consent set=|v: &mut Vault, b| v.settings.images_consent = b/>
                <OnlineToggle label="settings.lookup_consent" get=|v: &Vault| v.settings.product_lookup_consent set=|v: &mut Vault, b| v.settings.product_lookup_consent = b/>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.security")}</h2>
                <p>{move || trf("settings.lock_current", &[("kind", &lock_label(lock()))])}</p>
                {move || (lock() == LockKind::None).then(|| view! { <p class="disclaimer" role="note">{move || tr("lock.none_warning")}</p> })}
                {move || (lock() != LockKind::None).then(|| number_field("set-autolock", "settings.auto_lock", auto_lock, 0, 60, |v, n| v.settings.auto_lock_minutes = n))}
                <div class="row gap wrap">
                    <button class="btn" type="button" on:click=move |_| change_open.set(true)>{move || tr("lock.change")}</button>
                    {move || (lock() != LockKind::None).then(|| view! {
                        <button class="btn" type="button" on:click=move |_| st.lock()>{move || tr("settings.lock_now")}</button>
                    })}
                </div>
                <Modal open=change_open title=Signal::derive(move || tr("lock.change"))>
                    <SecretSetup on_done=on_secret allow_none=true/>
                </Modal>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.data")}</h2>
                <div class="stack">
                    <button class="btn" type="button" on:click=backup>{move || tr("settings.backup")}</button>
                    <p class="muted small">{move || tr("settings.backup_desc")}</p>
                </div>
                <button class="btn" type="button" on:click=pick_backup>{move || tr("settings.restore")}</button>
                <div class="stack">
                    <button class="btn" type="button" on:click=move |_| export_confirm.set(true)>{move || tr("settings.export_json")}</button>
                </div>
                <button class="btn" type="button" on:click=move |_| st.go(Page::Transfer)>{move || tr("transfer.title")}</button>
                {(!pro).then(|| view! {
                    <button class="btn" type="button" on:click=move |_| st.go(Page::People)>{move || tr("settings.household")}</button>
                })}
                {(!pro).then(|| view! {
                    <div class="stack">
                        <button class="btn" type="button" on:click=move |_| {
                            let id = st.vault.with_untracked(|v| v.as_ref().and_then(|v| v.people.iter().find(|p| p.is_self).or(v.people.first()).map(|p| p.id.clone())));
                            if let Some(id) = id { st.go(Page::HealthSync(id)); }
                        }>{move || tr("health.title")}</button>
                        <p class="muted small">{move || tr("health.settings_desc")}</p>
                    </div>
                })}

                <Modal open=restore_open title=Signal::derive(move || tr("settings.restore"))>
                    <form class="stack" on:submit=move |ev| { ev.prevent_default(); try_restore(); }>
                        <p>{move || tr("settings.restore_secret")}</p>
                        <div class="field">
                            <label for="restore-secret">{move || tr("settings.restore_secret_label")}</label>
                            <input id="restore-secret" type="password" autocomplete="off" prop:value=move || restore_secret.get()
                                on:input=move |ev| restore_secret.set(event_target_value(&ev))/>
                        </div>
                        {move || restore_error.get().map(|e| view! { <p class="error" role="alert">{e}</p> })}
                        {move || restore_busy.get().then(|| view! { <p role="status">{move || tr("common.loading")}</p> })}
                        <div class="row end gap">
                            <button class="btn" type="button" on:click=move |_| restore_open.set(false)>{move || tr("common.cancel")}</button>
                            <button class="btn btn-primary" type="submit"
                                prop:disabled=move || restore_busy.get() || restore_secret.get().is_empty()>
                                {move || tr("settings.restore")}
                            </button>
                        </div>
                    </form>
                </Modal>
                <Confirm open=restore_confirm message=Signal::derive(move || tr("settings.restore_confirm"))
                    confirm_label=Signal::derive(move || tr("settings.restore")) danger=true on_confirm=do_restore/>
                <Confirm open=export_confirm message=Signal::derive(move || tr("settings.export_json_warning"))
                    confirm_label=Signal::derive(move || tr("common.export")) on_confirm=do_export/>
            </section>

            <section class="section stack danger-zone">
                <h2 class="section-title">{move || tr("settings.danger")}</h2>
                <button class="btn btn-danger" type="button" on:click=move |_| erase1.set(true)>{move || tr("settings.erase")}</button>
                <Confirm open=erase1 message=Signal::derive(move || tr("settings.erase_step1"))
                    confirm_label=Signal::derive(move || tr("common.confirm")) danger=true
                    on_confirm=move || { erase_typed.set(String::new()); erase2.set(true); }/>
                <Modal open=erase2 title=Signal::derive(move || tr("settings.erase"))>
                    <div class="stack">
                        <p>{move || tr("settings.erase_step2")}</p>
                        <div class="field">
                            <label for="erase-word">{move || tr("settings.erase_step2_label")}</label>
                            <input id="erase-word" type="text" autocomplete="off" autocapitalize="characters" prop:value=move || erase_typed.get()
                                on:input=move |ev| erase_typed.set(event_target_value(&ev))/>
                        </div>
                        <div class="row end gap">
                            <button class="btn" type="button" on:click=move |_| erase2.set(false)>{move || tr("common.cancel")}</button>
                            <button class="btn btn-danger" type="button"
                                prop:disabled=move || erasing.get() || erase_typed.get() != tr("settings.erase_word")
                                on:click=move |_| {
                                    if erase_typed.get_untracked() != tr_now("settings.erase_word") { return; }
                                    erasing.set(true);
                                    spawn_local(async move {
                                        st.wipe().await;
                                        erasing.set(false);
                                        erase2.set(false);
                                    });
                                }>
                                {move || tr("settings.erase")}
                            </button>
                        </div>
                    </div>
                </Modal>
            </section>

            <section class="section stack">
                <h2 class="section-title">{move || tr("settings.about")}</h2>
                <p>
                    {move || st.vault.with(|v| v.as_ref().map(|v| {
                        let kind = match v.profile.kind {
                            ProfileKind::Personal => tr("settings.profile_personal"),
                            ProfileKind::Professional => tr("settings.profile_professional"),
                        };
                        format!("{kind} – {}", v.profile.display_name)
                    }).unwrap_or_default())}
                </p>
                <p class="muted small">
                    {move || {
                        let i = st.info.get();
                        format!("{} · {}", trf("settings.version", &[("version", &i.version)]), trf("settings.platform", &[("platform", &i.platform)]))
                    }}
                </p>
                <div class="row gap wrap">
                    <button class="btn" type="button" on:click=move |_| legal("privacy-policy")>{move || tr("settings.privacy")}</button>
                    <button class="btn" type="button" on:click=move |_| legal("terms")>{move || tr("settings.terms")}</button>
                </div>
                <h3>{move || tr("settings.sources")}</h3>
                <p class="small">{move || tr("settings.sources_body")}</p>
                <Show when=move || st.catalogue.with(|c| c.as_ref().is_some_and(|c| c.country == "BE"))>
                    <p class="small"><strong>{move || tr("sam.source_name")}</strong></p>
                    <SamCredit/>
                </Show>
                <p class="disclaimer" role="note">{move || tr("settings.not_medical")}</p>
            </section>
        </div>
    }
}

/// A consent switch persisted in the vault settings.
#[component]
fn OnlineToggle(
    label: &'static str,
    get: fn(&Vault) -> bool,
    set: fn(&mut Vault, bool),
) -> impl IntoView {
    let st = state();
    let id = format!("online-{}", label.replace('.', "-"));
    view! {
        <div class="field toggle">
            <input id=id.clone() type="checkbox" role="switch"
                prop:checked=move || st.vault.with(|v| v.as_ref().is_some_and(get))
                on:change=move |ev| { let b = event_target_checked(&ev); st.mutate(move |v| set(v, b)); }/>
            <label for=id>{move || tr(label)}</label>
        </div>
    }
}
