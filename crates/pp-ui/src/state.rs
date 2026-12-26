//! Global application state, persistence and navigation.

use std::sync::Arc;

use chrono::{Local, NaiveDateTime, TimeZone};
use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::catalogue::Catalogue;
use pp_core::crypto::{self, KdfParams, SealKey};
use pp_core::model::{LockKind, ProfileKind, Vault};
use pp_core::{t, tf, Lang};

use crate::bridge;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Loading,
    Onboarding,
    Locked,
    Unlocked,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Home,
    Pharmacy,
    /// Medicine sheet (read-only view of a cabinet item).
    Item(String),
    /// None = new item. Optional scanned code to pre-fill.
    ItemEdit {
        id: Option<String>,
        scan: Option<String>,
    },
    Treatments,
    /// None = new. `item` pre-selects a cabinet item.
    TreatmentEdit {
        id: Option<String>,
        item: Option<String>,
    },
    People,
    Symptoms,
    Map,
    Contacts,
    Share,
    Transfer,
    Patients,
    Patient(String),
    Settings,
    More,
    /// Emergency hub (112, local numbers, first aid, emergency cards).
    Sos,
    /// Written emergency (SMS, accessible services, card to show).
    SosText,
    /// First-aid guide by id (see `pp_core::firstaid`).
    FirstAid(String),
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub phase: RwSignal<Phase>,
    pub vault: RwSignal<Option<Vault>>,
    pub key: StoredValue<Option<Arc<SealKey>>>,
    /// Encrypted blob read at start-up (to unlock).
    pub blob: StoredValue<Option<String>>,
    pub page: RwSignal<Page>,
    pub history: StoredValue<Vec<Page>>,
    pub lang: RwSignal<Lang>,
    pub toast: RwSignal<Option<String>>,
    pub catalogue: RwSignal<Option<Arc<Catalogue>>>,
    pub info: RwSignal<bridge::AppInfo>,
    pub update_ready: RwSignal<Option<String>>,
    /// Bumped every 30 s so "now"-dependent views refresh.
    pub tick: RwSignal<u64>,
    /// Mode démo : données d'exemple en mémoire, sans clé, rien n'est écrit.
    pub demo: RwSignal<bool>,
}

thread_local! {
    static GLOBAL: std::cell::Cell<Option<AppState>> = const { std::cell::Cell::new(None) };
}

/// The application state. Works inside components *and* inside async tasks
/// resumed after an `.await` (where the reactive owner/context is gone).
pub fn state() -> AppState {
    use_context::<AppState>()
        .or_else(|| GLOBAL.with(|g| g.get()))
        .expect("AppState not initialised")
}

/// Reactive translation (re-runs when the language changes).
pub fn tr(key: &str) -> String {
    t(state().lang.get(), key).to_string()
}
pub fn trf(key: &str, args: &[(&str, &str)]) -> String {
    tf(state().lang.get(), key, args)
}
/// Non-reactive translation for event handlers.
pub fn tr_now(key: &str) -> String {
    t(state().lang.get_untracked(), key).to_string()
}
pub fn trf_now(key: &str, args: &[(&str, &str)]) -> String {
    tf(state().lang.get_untracked(), key, args)
}

pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

pub fn epoch_ms(at: NaiveDateTime) -> i64 {
    Local
        .from_local_datetime(&at)
        .earliest()
        .map(|d| d.timestamp_millis())
        .unwrap_or(0)
}

pub async fn sleep_ms(ms: i32) {
    let p = js_sys::Promise::new(&mut |res, _| {
        let _ = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

pub fn fmt_num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x:.1}").replace(".0", "")
    }
}

pub fn fmt_date(d: chrono::NaiveDate) -> String {
    match state().lang.get_untracked() {
        Lang::En => d.format("%d %b %Y").to_string(),
        _ => d.format("%d/%m/%Y").to_string(),
    }
}

impl AppState {
    pub fn new() -> Self {
        let st = Self::build();
        GLOBAL.with(|g| g.set(Some(st)));
        st
    }

    fn build() -> Self {
        Self {
            phase: RwSignal::new(Phase::Loading),
            vault: RwSignal::new(None),
            key: StoredValue::new(None),
            blob: StoredValue::new(None),
            page: RwSignal::new(Page::Home),
            history: StoredValue::new(vec![]),
            lang: RwSignal::new(Lang::from_tag(&bridge::browserLanguage())),
            toast: RwSignal::new(None),
            catalogue: RwSignal::new(None),
            info: RwSignal::new(Default::default()),
            update_ready: RwSignal::new(None),
            tick: RwSignal::new(0),
            demo: RwSignal::new(false),
        }
    }

    pub fn is_pro(&self) -> bool {
        self.vault.with(|v| {
            v.as_ref()
                .is_some_and(|v| v.profile.kind == ProfileKind::Professional)
        })
    }

    pub fn go(&self, p: Page) {
        let cur = self.page.get_untracked();
        if cur != p {
            self.history.update_value(|h| {
                h.push(cur);
                if h.len() > 30 {
                    h.remove(0);
                }
            });
            self.page.set(p);
            bridge::scrollTop();
        }
    }

    /// Replace the current page (no history entry) — e.g. after saving a form.
    pub fn replace(&self, p: Page) {
        self.page.set(p);
        bridge::scrollTop();
    }

    pub fn back(&self) {
        let prev = self.history.try_update_value(|h| h.pop()).flatten();
        let home = if self.is_pro() {
            Page::Patients
        } else {
            Page::Home
        };
        self.page.set(prev.unwrap_or(home));
        bridge::scrollTop();
    }

    /// Écran principal : un onglet de la barre du bas. Le retour Android n'y
    /// quitte l'app que s'il n'y a plus d'historique interne.
    pub fn is_main_page(&self, p: &Page) -> bool {
        if self.is_pro() {
            matches!(p, Page::Patients | Page::Map | Page::Sos | Page::Settings)
        } else {
            matches!(
                p,
                Page::Home | Page::Pharmacy | Page::Treatments | Page::Symptoms | Page::More
            )
        }
    }

    /// Vrai si le retour doit rester dans l'app (page précédente ou retour à
    /// l'accueil). Jamais hors de la phase déverrouillée : l'écran du PIN ne
    /// doit pas pouvoir être contourné.
    pub fn can_go_back(&self) -> bool {
        self.phase.get_untracked() == Phase::Unlocked
            && (self.history.with_value(|h| !h.is_empty())
                || !self.is_main_page(&self.page.get_untracked()))
    }

    /// Go to a top-level tab, clearing history.
    pub fn tab(&self, p: Page) {
        self.history.set_value(vec![]);
        self.page.set(p);
        bridge::scrollTop();
    }

    pub fn toast(&self, msg: impl Into<String>) {
        let m: String = msg.into();
        bridge::announce(&m);
        self.toast.set(Some(m.clone()));
        let toast = self.toast;
        spawn_local(async move {
            sleep_ms(3500).await;
            if toast.get_untracked().as_deref() == Some(m.as_str()) {
                toast.set(None);
            }
        });
    }

    /// Mutate the vault and persist it.
    pub fn mutate(&self, f: impl FnOnce(&mut Vault)) {
        self.vault.update(|v| {
            if let Some(v) = v.as_mut() {
                f(v);
            }
        });
        self.persist();
    }

    pub fn persist(&self) {
        let Some(key) = self.key.get_value() else {
            return;
        };
        let blob = self
            .vault
            .with_untracked(|v| v.as_ref().map(|v| key.seal(v)));
        let me = *self;
        if let Some(Ok(blob)) = blob {
            spawn_local(async move {
                if bridge::vault_write(&blob).await.is_err() {
                    me.toast(tr_now("error.storage"));
                }
                me.reschedule();
            });
        }
    }

    /// Create a new vault (onboarding / restore) with the chosen secret.
    /// Ouvre la démo : coffre d'exemple en mémoire, sans clé. `persist` ne fait
    /// alors rien (pas d'écriture, pas de rappel programmé).
    pub fn start_demo(&self) {
        let lang = self.lang.get_untracked();
        let mut v = crate::demo::personal(lang, now());
        v.settings.country = demo_country(lang).into();
        self.key.set_value(None);
        self.demo.set(true);
        self.vault.set(Some(v));
        self.after_unlock();
    }

    /// Quitte la démo et revient au premier lancement.
    pub fn end_demo(&self) {
        self.demo.set(false);
        self.key.set_value(None);
        self.vault.set(None);
        self.catalogue.set(None);
        self.history.set_value(vec![]);
        self.phase.set(Phase::Onboarding);
    }

    pub async fn create(&self, mut v: Vault, lock: LockKind, secret: &str) -> Result<(), String> {
        self.demo.set(false);
        sleep_ms(30).await; // let the UI paint the spinner before Argon2 runs
        v.lock = lock;
        let key = SealKey::create(secret, KdfParams::default()).map_err(|e| e.to_string())?;
        let blob = key.seal(&v).map_err(|e| e.to_string())?;
        bridge::vault_write(&blob).await?;
        bridge::prefSet("lock", lock_str(lock));
        bridge::prefSet("fails", "0");
        self.key.set_value(Some(Arc::new(key)));
        self.lang.set(v.settings.lang);
        self.vault.set(Some(v));
        self.after_unlock();
        Ok(())
    }

    /// Change PIN/password: new salt, new key, rewrite.
    pub async fn change_secret(&self, lock: LockKind, secret: &str) -> Result<(), String> {
        if self.demo.get_untracked() {
            return Err(tr_now("demo.not_saved"));
        }
        sleep_ms(30).await;
        let key = SealKey::create(secret, KdfParams::default()).map_err(|e| e.to_string())?;
        self.vault.update(|v| {
            if let Some(v) = v.as_mut() {
                v.lock = lock;
            }
        });
        self.key.set_value(Some(Arc::new(key)));
        bridge::prefSet("lock", lock_str(lock));
        self.persist();
        Ok(())
    }

    pub async fn unlock(&self, secret: &str) -> Result<(), pp_core::Error> {
        sleep_ms(30).await;
        let blob = self.blob.get_value().unwrap_or_default();
        let (v, key): (Vault, SealKey) = crypto::open(&blob, secret)?;
        self.key.set_value(Some(Arc::new(key)));
        self.lang.set(v.settings.lang);
        self.vault.set(Some(v));
        self.after_unlock();
        Ok(())
    }

    fn after_unlock(&self) {
        let pro = self.is_pro();
        self.history.set_value(vec![]);
        self.page.set(if pro { Page::Patients } else { Page::Home });
        self.phase.set(Phase::Unlocked);
        self.mutate(|v| v.prune_history(now(), 400));
        self.load_catalogue();
    }

    pub fn lock(&self) {
        let Some(key) = self.key.get_value() else {
            return;
        };
        if let Some(Ok(blob)) = self
            .vault
            .with_untracked(|v| v.as_ref().map(|v| key.seal(v)))
        {
            self.blob.set_value(Some(blob));
        }
        self.key.set_value(None);
        self.vault.set(None);
        self.phase.set(Phase::Locked);
    }

    /// Erase all local data and restart the onboarding.
    pub async fn wipe(&self) {
        let _ = bridge::schedule_reminders("[]").await;
        let _ = bridge::vault_wipe().await;
        self.key.set_value(None);
        self.vault.set(None);
        self.blob.set_value(None);
        self.history.set_value(vec![]);
        self.phase.set(Phase::Onboarding);
    }

    pub fn load_catalogue(&self) {
        let country = self.vault.with_untracked(|v| {
            v.as_ref().map(|v| {
                (
                    v.settings.country.to_lowercase(),
                    v.settings.sam_licence_accepted,
                )
            })
        });
        let Some((cc, sam_ok)) = country else { return };
        let cat = self.catalogue;
        // Belgium: the SAM reuse licence must be accepted first (art. 3.4).
        let national = matches!(cc.as_str(), "fr" | "es" | "it") || (cc == "be" && sam_ok);
        spawn_local(async move {
            let mut cur = None;
            if national {
                if let Some(bytes) = bridge::fetch_bytes(&format!("catalogue/{cc}.tsv.z")).await {
                    cur = Catalogue::from_deflated(&bytes);
                }
            }
            // Supplements and parapharmacy (Open Food Facts), for every country, after the
            // national catalogue so that official medicines win on duplicate GTINs.
            if let Some(bytes) = bridge::fetch_bytes("catalogue/supp.tsv.z").await {
                if let Some(s) = Catalogue::from_deflated(&bytes) {
                    match cur.as_mut() {
                        Some(c) => c.merge_missing(s),
                        None => cur = Some(s),
                    }
                }
            }
            cat.set(cur.map(Arc::new));
        });
    }

    /// Hand the next 48 h of reminders (+ a daily alert digest) to the OS.
    pub fn reschedule(&self) {
        let lang = self.lang.get_untracked();
        let json = self.vault.with_untracked(|v| {
            let v = v.as_ref()?;
            if !v.settings.notifications {
                return Some("[]".to_string());
            }
            let n = now();
            let mut list: Vec<serde_json::Value> = pp_core::schedule::upcoming_reminders(v, n, 48)
                .into_iter()
                .map(|r| {
                    let person = v.person(&r.person_id).map(|p| p.name.clone()).unwrap_or_default();
                    let unit = r
                        .regimen_id
                        .as_str()
                        .pipe(|rid| v.regimens.iter().find(|x| x.id == rid))
                        .and_then(|reg| reg.item_id.as_deref().and_then(|i| v.pharmacy.item(i)))
                        .map(|i| t(lang, i.form.unit_key()))
                        .unwrap_or("");
                    serde_json::json!({
                        "id": r.id,
                        "at_ms": epoch_ms(r.at),
                        "title": tf(lang, "reminder.title", &[("name", &r.medicine_name)]),
                        "body": tf(lang, "reminder.body", &[("person", &person), ("dose", &fmt_num(r.dose)), ("unit", unit)]),
                    })
                })
                .collect();
            let alerts = pp_core::alerts::vault_alerts(v, n);
            let urgent: Vec<_> = alerts
                .iter()
                .filter(|a| a.severity != pp_core::alerts::Severity::Info && a.kind != pp_core::alerts::AlertKind::MissedDose)
                .collect();
            if let Some(first) = urgent.first() {
                let nine = n.date().and_hms_opt(9, 0, 0).unwrap();
                let at = if n < nine { nine } else { nine + chrono::Duration::days(1) };
                let args: Vec<(&str, &str)> = first.args.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
                list.push(serde_json::json!({
                    "id": 1,
                    "at_ms": epoch_ms(at),
                    "title": t(lang, "alert.notif_title"),
                    "body": tf(lang, &first.key, &args),
                }));
            }
            Some(serde_json::Value::Array(list).to_string())
        });
        if let Some(json) = json {
            spawn_local(async move { bridge::schedule_reminders(&json).await });
        }
    }
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}

pub fn lock_str(l: LockKind) -> &'static str {
    match l {
        LockKind::None => "none",
        LockKind::Pin => "pin",
        LockKind::Password => "password",
    }
}

/// Seconds the user must still wait before another attempt.
pub fn lockout_remaining() -> u32 {
    let until: f64 = bridge::prefGet("fail_until")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let now = js_sys::Date::now();
    if until > now {
        ((until - now) / 1000.0).ceil() as u32
    } else {
        0
    }
}

pub fn register_failure() {
    let fails: u32 = bridge::prefGet("fails")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
        + 1;
    bridge::prefSet("fails", &fails.to_string());
    let d = crypto::lockout_delay(fails);
    if d > 0 {
        bridge::prefSet(
            "fail_until",
            &(js_sys::Date::now() + d as f64 * 1000.0).to_string(),
        );
    }
}

pub fn reset_failures() {
    bridge::prefSet("fails", "0");
    bridge::prefSet("fail_until", "0");
}

/// Pays de la démo d'après la langue (catalogue cohérent avec les noms d'exemple).
fn demo_country(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "FR",
        Lang::Es => "ES",
        Lang::It => "IT",
        Lang::De => "DE",
        Lang::Pt => "PT",
        Lang::Nl | Lang::En => "BE",
    }
}
