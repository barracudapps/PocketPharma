//! Sharing (professional, household) and device transfer.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::merge::MergeReport;
use pp_core::model::PendingTransfer;
use pp_core::share::{self, Kind, Package};

use crate::bridge;
use crate::components::PageHeader;
use crate::pages::merge::{CodeInput, CodeView, MergeTarget, MergeView};
use crate::pages::onboarding::SecretSetup;
use crate::state::{now, sleep_ms, state, tr, tr_now, trf, Page};

fn label(key: &'static str) -> Signal<String> {
    Signal::derive(move || tr(key))
}

/// Decode a pasted code and check its kind; toasts on failure.
fn parse(text: &str, kind: Kind) -> Option<Package> {
    let st = state();
    match share::decode(text) {
        Ok(p) if p.kind == kind => Some(p),
        Ok(_) => {
            st.toast(tr_now("error.format"));
            None
        }
        Err(e) => {
            st.toast(tr_now(e.key()));
            None
        }
    }
}

#[component]
pub fn SharePage() -> impl IntoView {
    let st = state();
    view! {
        <div class="page">
            <PageHeader title=label("share.title") back=true/>
            <ProSection/>
            <ReceiveSection/>
            <HouseholdSection/>
            <section class="section">
                <div class="card stack">
                    <h2 class="section-title">{move || tr("transfer.title")}</h2>
                    <p class="muted">{move || tr("transfer.desc")}</p>
                    <button class="btn" type="button" on:click=move |_| st.go(Page::Transfer)>{move || tr("transfer.start")}</button>
                </div>
            </section>
        </div>
    }
}

#[component]
fn ProSection() -> impl IntoView {
    let st = state();
    let include = RwSignal::new(true);
    let code: RwSignal<Option<String>> = RwSignal::new(None);
    let generate = move |_| {
        let inc = include.get_untracked();
        let res = st.vault.with_untracked(|v| {
            v.as_ref()
                .map(|v| share::encode(&share::anonymised_package(v, now(), inc)))
        });
        match res {
            Some(Ok(c)) => code.set(Some(c)),
            Some(Err(e)) => st.toast(tr_now(e.key())),
            None => {}
        }
    };
    view! {
        <section class="section stack">
            <h2 class="section-title">{move || tr("share.with_pro")}</h2>
            <p class="muted">{move || tr("share.with_pro_desc")}</p>
            <crate::components::Toggle label=label("share.include_treatments") value=include/>
            <button class="btn btn-primary" type="button" on:click=generate>{move || tr("share.generate")}</button>
            {move || code.get().map(|c| view! { <CodeView code=c file_name="pocketpharma-pro.ppa".to_string()/> })}
        </section>
    }
}

#[component]
fn ReceiveSection() -> impl IntoView {
    let st = state();
    let incoming: RwSignal<Option<Package>> = RwSignal::new(None);
    let default_person = st
        .vault
        .with_untracked(|v| {
            v.as_ref().and_then(|v| {
                v.people
                    .iter()
                    .find(|p| p.is_self)
                    .or(v.people.first())
                    .map(|p| p.id.clone())
            })
        })
        .unwrap_or_default();
    let person = RwSignal::new(default_person);
    let on_code = Callback::new(move |t: String| {
        if let Some(p) = parse(&t, Kind::ProUpdate) {
            incoming.set(Some(p));
        }
    });
    let people = move || {
        st.vault.with(|v| {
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
    view! {
        <section class="section stack">
            <h2 class="section-title">{move || tr("share.receive_update")}</h2>
            <CodeInput on_code=on_code/>
            {move || incoming.get().map(|pkg| {
                let items = pkg.items.clone();
                let from = pkg.from.clone();
                let message = pkg.message.clone();
                let has_reg = !pkg.regimens.is_empty();
                let pkg = StoredValue::new(pkg);
                let on_done = Callback::new(move |report: MergeReport| {
                    let pkg = pkg.get_value();
                    let pid = person.get_untracked();
                    st.mutate(|v| {
                        for s in &pkg.regimens {
                            let item = s.item_id.as_ref().and_then(|i| report.id_map.get(i).cloned());
                            v.regimens.push(share::shared_regimen_to_local(s, &pid, item, &pkg.from));
                        }
                    });
                    incoming.set(None);
                });
                view! {
                    <div class="card stack">
                        <h3>{move || trf("share.from_pro", &[("from", &from)])}</h3>
                        {(!message.is_empty()).then(|| view! { <p>{message.clone()}</p> })}
                        {has_reg.then(|| view! {
                            <div class="field">
                                <label for="assign-person">{move || tr("share.assign_to")}</label>
                                <select id="assign-person" on:change=move |ev| person.set(event_target_value(&ev))>
                                    {people().into_iter().map(|(id, name)| {
                                        let id2 = id.clone();
                                        view! { <option value=id selected=move || person.get() == id2>{name}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                        })}
                        <MergeView incoming=items target=MergeTarget::Own on_done=on_done/>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn HouseholdSection() -> impl IntoView {
    let st = state();
    let code: RwSignal<Option<String>> = RwSignal::new(None);
    let incoming: RwSignal<Option<Vec<pp_core::model::StockItem>>> = RwSignal::new(None);
    let generate = move |_| {
        let res = st.vault.with_untracked(|v| {
            v.as_ref()
                .map(|v| share::encode(&share::household_package(v, now())))
        });
        match res {
            Some(Ok(c)) => code.set(Some(c)),
            Some(Err(e)) => st.toast(tr_now(e.key())),
            None => {}
        }
    };
    let on_code = Callback::new(move |t: String| {
        if let Some(p) = parse(&t, Kind::Household) {
            incoming.set(Some(p.items));
        }
    });
    view! {
        <section class="section stack">
            <h2 class="section-title">{move || tr("share.household")}</h2>
            <p class="muted">{move || tr("share.household_desc")}</p>
            <button class="btn btn-primary" type="button" on:click=generate>{move || tr("share.generate")}</button>
            {move || code.get().map(|c| view! { <CodeView code=c file_name="pocketpharma-household.pph".to_string()/> })}
            <h3>{move || tr("share.import_household")}</h3>
            <CodeInput on_code=on_code/>
            {move || incoming.get().map(|items| view! {
                <MergeView incoming=items target=MergeTarget::Own on_done=Callback::new(move |_: MergeReport| incoming.set(None))/>
            })}
        </section>
    }
}

/// Old device: prepare the transfer, then wait for the confirmation code.
#[component]
pub fn TransferPage() -> impl IntoView {
    let st = state();
    let secret: RwSignal<Option<String>> = RwSignal::new(None);
    let file: RwSignal<Option<String>> = RwSignal::new(None);
    let busy = RwSignal::new(false);
    let entered = RwSignal::new(String::new());
    let pending = move || {
        st.vault
            .with(|v| v.as_ref().and_then(|v| v.transfer.clone()))
    };

    let start = move |_| {
        busy.set(true);
        spawn_local(async move {
            sleep_ms(30).await;
            let sec = share::new_transfer_secret();
            let res = st
                .vault
                .with_untracked(|v| v.as_ref().map(|v| share::export_transfer(v, &sec)));
            match res {
                Some(Ok((content, id))) => {
                    st.mutate(|v| {
                        v.transfer = Some(PendingTransfer {
                            transfer_id: id,
                            created_at: now(),
                        })
                    });
                    file.set(Some(content));
                    secret.set(Some(sec));
                }
                Some(Err(e)) => st.toast(tr_now(e.key())),
                None => {}
            }
            busy.set(false);
        });
    };
    let save = move |_| {
        if let Some(c) = file.get_untracked() {
            spawn_local(async move {
                if bridge::save_text_file("pocketpharma-transfer.ppt", &c).await {
                    st.toast(tr_now("common.saved"));
                }
            });
        }
    };
    let copy = move |_| {
        if let Some(c) = file.get_untracked() {
            spawn_local(async move {
                if bridge::copy_text(&c).await {
                    st.toast(tr_now("common.copied"));
                }
            });
        }
    };
    let cancel = move |_| {
        st.mutate(|v| v.transfer = None);
        secret.set(None);
        file.set(None);
        entered.set(String::new());
    };
    let confirm = move |_| {
        let Some(t) = pending() else { return };
        if entered.get_untracked().trim() == share::confirmation_code(&t.transfer_id) {
            st.toast(tr_now("transfer.done_wiping"));
            spawn_local(async move { st.wipe().await });
        } else {
            st.toast(tr_now("transfer.wrong_confirmation"));
        }
    };

    view! {
        <div class="page">
            <PageHeader title=label("transfer.title") back=true/>
            <section class="section stack">
                <p class="muted">{move || tr("transfer.desc")}</p>
                {move || if busy.get() {
                    view! { <p role="status">{move || tr("common.loading")}</p> }.into_any()
                } else if pending().is_none() {
                    view! {
                        <button class="btn btn-primary" type="button" on:click=start>{move || tr("transfer.start")}</button>
                    }.into_any()
                } else {
                    view! {
                        <div class="stack">
                            {move || secret.get().map(|s| view! {
                                <div class="card stack">
                                    <strong>{move || tr("transfer.secret")}</strong>
                                    <div class="kbd-code" style="font-size:1.8rem;text-align:center;user-select:all">{s}</div>
                                    <p class="muted small">{move || tr("transfer.secret_hint")}</p>
                                    <div class="row gap wrap">
                                        <button class="btn btn-primary" type="button" on:click=save>{move || tr("transfer.save_file")}</button>
                                        <button class="btn" type="button" on:click=copy>{move || tr("common.copy")}</button>
                                    </div>
                                </div>
                            })}
                            <p class="disclaimer" role="status">{move || tr("transfer.pending")}</p>
                            <div class="field">
                                <label for="confirm-code">{move || tr("transfer.enter_confirmation")}</label>
                                <input id="confirm-code" type="text" inputmode="numeric" autocomplete="off" maxlength="6"
                                    prop:value=move || entered.get() on:input=move |ev| entered.set(event_target_value(&ev))/>
                            </div>
                            <div class="row gap wrap">
                                <button class="btn btn-primary" type="button" on:click=confirm>{move || tr("common.confirm")}</button>
                                <button class="btn btn-ghost" type="button" on:click=cancel>{move || tr("transfer.cancel")}</button>
                            </div>
                        </div>
                    }.into_any()
                }}
            </section>
        </div>
    }
}

/// New device: open the transfer file, type the secret, show the confirmation code, choose a lock.
#[component]
pub fn TransferImport(on_cancel: Callback<()>) -> impl IntoView {
    let st = state();
    let content = RwSignal::new(String::new());
    let secret = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result: RwSignal<Option<(pp_core::model::Vault, String)>> = RwSignal::new(None);

    let on_code = Callback::new(move |t: String| content.set(t));
    let import = move |_| {
        let (c, s) = (content.get_untracked(), secret.get_untracked());
        busy.set(true);
        spawn_local(async move {
            sleep_ms(30).await;
            match share::import_transfer(&c, &s) {
                Ok(r) => result.set(Some(r)),
                Err(e) => st.toast(tr_now(e.key())),
            }
            busy.set(false);
        });
    };
    let on_done = Callback::new(move |(kind, sec): (pp_core::model::LockKind, String)| {
        let Some((vault, _)) = result.get_untracked() else {
            return;
        };
        busy.set(true);
        spawn_local(async move {
            if let Err(e) = st.create(vault, kind, &sec).await {
                st.toast(e);
                busy.set(false);
            }
        });
    });

    view! {
        <div class="stack">
            <h2>{move || tr("transfer.import")}</h2>
            {move || if busy.get() {
                view! { <p role="status">{move || tr("common.loading")}</p> }.into_any()
            } else if let Some((_, code)) = result.get() {
                view! {
                    <div class="stack">
                        <div class="card stack">
                            <strong>{move || tr("transfer.confirmation_code")}</strong>
                            <div class="kbd-code" style="font-size:2.4rem;text-align:center;letter-spacing:0.2em">{code}</div>
                            <p class="muted small">{move || tr("transfer.confirmation_hint")}</p>
                        </div>
                        <SecretSetup on_done=on_done allow_none=true/>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="stack">
                        <p class="muted">{move || tr("transfer.import_desc")}</p>
                        <CodeInput on_code=on_code/>
                        {move || {
                            let c = content.get();
                            let c = c.trim();
                            (!c.is_empty()).then(|| if c.starts_with("PPT1.") {
                                view! { <span class="badge badge-ok">"PPT1 ✓"</span> }.into_any()
                            } else {
                                view! { <span class="badge badge-danger" role="alert">{tr("error.format")}</span> }.into_any()
                            })
                        }}
                        <div class="field">
                            <label for="transfer-secret">{move || tr("transfer.secret")}</label>
                            <input id="transfer-secret" type="text" autocomplete="off" autocapitalize="characters"
                                prop:value=move || secret.get() on:input=move |ev| secret.set(event_target_value(&ev))/>
                        </div>
                        <div class="row gap wrap">
                            <button class="btn btn-primary" type="button"
                                disabled=move || !content.get().trim().starts_with("PPT1.") || secret.get().trim().is_empty()
                                on:click=import>{move || tr("common.import")}</button>
                            <button class="btn btn-ghost" type="button" on:click=move |_| on_cancel.run(())>{move || tr("common.cancel")}</button>
                        </div>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
