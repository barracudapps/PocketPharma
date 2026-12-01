//! Domain model. Everything the user owns lives in a single [`Vault`], which is
//! serialised to JSON, compressed and encrypted as one blob (see [`crate::crypto`]).
//! There is no database: a deletion rewrites the whole blob, so nothing lingers.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::i18n::Lang;

pub const VAULT_SCHEMA: u32 = 1;

pub fn new_id() -> String {
    Uuid::new_v4().simple().to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind {
    #[default]
    Personal,
    Professional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LockKind {
    /// No secret: the vault is still encrypted, but with an empty passphrase.
    #[default]
    None,
    Pin,
    Password,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub lang: Lang,
    /// Days before expiry at which an "expires soon" alert is raised.
    pub expiry_warning_days: u32,
    /// Auto-lock after N minutes of inactivity (0 = never).
    pub auto_lock_minutes: u32,
    pub notifications: bool,
    /// User accepted the "not a medical device" disclaimer.
    pub disclaimer_accepted: bool,
    /// User consented to online map look-ups (OpenStreetMap / Overpass).
    pub map_consent: bool,
    /// User consented to look up official pack photos online (AEMPS CIMA).
    #[serde(default)]
    pub images_consent: bool,
    /// User consented to look up unknown barcodes online (Open Food Facts).
    #[serde(default)]
    pub product_lookup_consent: bool,
    /// User accepted the SAM reuse licence (art. 3.4), required to use the Belgian catalogue.
    #[serde(default)]
    pub sam_licence_accepted: bool,
    pub country: String,
    pub theme: Theme,
    /// User allows reading weight and height from the phone's health store
    /// (Health Connect / Apple Health). Local exchange, nothing goes online.
    #[serde(default)]
    pub health_read_consent: bool,
    /// User allows writing weight to the phone's health store.
    #[serde(default)]
    pub health_write_consent: bool,
    /// User allows reading medical records (allergies, conditions, medications,
    /// vaccines) from the phone's health store.
    #[serde(default)]
    pub health_records_consent: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::En,
            expiry_warning_days: 30,
            auto_lock_minutes: 5,
            notifications: true,
            disclaimer_accepted: false,
            map_consent: false,
            images_consent: false,
            product_lookup_consent: false,
            sam_licence_accepted: false,
            country: "BE".into(),
            theme: Theme::System,
            health_read_consent: false,
            health_write_consent: false,
            health_records_consent: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub kind: ProfileKind,
    pub display_name: String,
    /// Professionals only: specialty shown on exported update packages.
    #[serde(default)]
    pub specialty: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum DosageForm {
    #[default]
    Tablet,
    Capsule,
    Syrup,
    Drops,
    Sachet,
    Spray,
    Cream,
    Ointment,
    Gel,
    Suppository,
    Injection,
    Inhaler,
    Patch,
    Lozenge,
    EyeDrops,
    Other,
}

impl DosageForm {
    pub const ALL: [DosageForm; 16] = [
        Self::Tablet,
        Self::Capsule,
        Self::Syrup,
        Self::Drops,
        Self::Sachet,
        Self::Spray,
        Self::Cream,
        Self::Ointment,
        Self::Gel,
        Self::Suppository,
        Self::Injection,
        Self::Inhaler,
        Self::Patch,
        Self::Lozenge,
        Self::EyeDrops,
        Self::Other,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Tablet => "form.tablet",
            Self::Capsule => "form.capsule",
            Self::Syrup => "form.syrup",
            Self::Drops => "form.drops",
            Self::Sachet => "form.sachet",
            Self::Spray => "form.spray",
            Self::Cream => "form.cream",
            Self::Ointment => "form.ointment",
            Self::Gel => "form.gel",
            Self::Suppository => "form.suppository",
            Self::Injection => "form.injection",
            Self::Inhaler => "form.inhaler",
            Self::Patch => "form.patch",
            Self::Lozenge => "form.lozenge",
            Self::EyeDrops => "form.eye_drops",
            Self::Other => "form.other",
        }
    }
    /// Unit key for one dose of this form ("tablet(s)", "ml", "application"...).
    pub fn unit_key(self) -> &'static str {
        match self {
            Self::Tablet | Self::Lozenge => "unit.tablet",
            Self::Capsule => "unit.capsule",
            Self::Syrup => "unit.ml",
            Self::Drops | Self::EyeDrops => "unit.drop",
            Self::Sachet => "unit.sachet",
            Self::Spray | Self::Inhaler => "unit.puff",
            Self::Suppository => "unit.suppository",
            Self::Injection => "unit.injection",
            Self::Patch => "unit.patch",
            Self::Cream | Self::Ointment | Self::Gel | Self::Other => "unit.application",
        }
    }
}

/// One box / bottle / tube in a medicine cabinet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StockItem {
    pub id: String,
    pub name: String,
    /// International non-proprietary names, lower-case (e.g. "paracetamol").
    #[serde(default)]
    pub ingredients: Vec<String>,
    /// Free text strength as printed on the box ("500 mg", "2 mg/ml").
    #[serde(default)]
    pub strength: String,
    /// Amount of the main ingredient per unit in mg, when known (for dose checks).
    #[serde(default)]
    pub strength_mg: Option<f64>,
    #[serde(default)]
    pub form: DosageForm,
    /// Remaining units (tablets, ml...).
    pub quantity: f64,
    #[serde(default)]
    pub package_size: Option<f64>,
    #[serde(default)]
    pub expiry: Option<NaiveDate>,
    #[serde(default)]
    pub batch: String,
    /// GTIN-14 / EAN-13 / national code read from the box.
    #[serde(default)]
    pub gtin: String,
    #[serde(default)]
    pub serial: String,
    #[serde(default)]
    pub notes: String,
    /// Raise a low-stock alert at or below this quantity.
    #[serde(default)]
    pub low_stock_threshold: Option<f64>,
    /// Maximum units per 24 h (user/pro defined). Overrides the knowledge base.
    #[serde(default)]
    pub max_units_per_day: Option<f64>,
    #[serde(default)]
    pub prescription_only: bool,
    #[serde(default)]
    pub photo_front: Option<String>,
    #[serde(default)]
    pub photo_back: Option<String>,
    /// Where it is stored ("bathroom", "fridge", "car"...).
    #[serde(default)]
    pub location: String,
    pub updated_at: NaiveDateTime,
}

impl StockItem {
    pub fn new(name: impl Into<String>, now: NaiveDateTime) -> Self {
        Self {
            id: new_id(),
            name: name.into(),
            ingredients: vec![],
            strength: String::new(),
            strength_mg: None,
            form: DosageForm::Tablet,
            quantity: 0.0,
            package_size: None,
            expiry: None,
            batch: String::new(),
            gtin: String::new(),
            serial: String::new(),
            notes: String::new(),
            low_stock_threshold: None,
            max_units_per_day: None,
            prescription_only: false,
            photo_front: None,
            photo_back: None,
            location: String::new(),
            updated_at: now,
        }
    }

    pub fn is_expired(&self, today: NaiveDate) -> bool {
        self.expiry.is_some_and(|e| e < today)
    }

    /// Lower-case searchable text (name + ingredients), accent-folded.
    pub fn search_text(&self) -> String {
        let mut s = crate::text::fold(&self.name);
        for i in &self.ingredients {
            s.push(' ');
            s.push_str(&crate::text::fold(i));
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pharmacy {
    pub id: String,
    pub name: String,
    pub items: Vec<StockItem>,
}

impl Pharmacy {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: new_id(),
            name: name.into(),
            items: vec![],
        }
    }
    pub fn item(&self, id: &str) -> Option<&StockItem> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn item_mut(&mut self, id: &str) -> Option<&mut StockItem> {
        self.items.iter_mut().find(|i| i.id == id)
    }
}

/// A household member (or the user themself) who takes medication.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub birth_date: Option<NaiveDate>,
    #[serde(default)]
    pub weight_kg: Option<f64>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub is_self: bool,
    /// Emergency card: free-text allergies (substances, foods...), lower-case.
    #[serde(default)]
    pub allergies: Vec<String>,
    /// Emergency card: declared conditions (knowledge-base ids, e.g. "asthma").
    #[serde(default)]
    pub conditions: Vec<String>,
    /// Emergency card: blood group as written by the user ("A+", "O-"...).
    #[serde(default)]
    pub blood_type: String,
    /// Emergency card: person to contact (ICE).
    #[serde(default)]
    pub ice_name: String,
    #[serde(default)]
    pub ice_phone: String,
    /// Emergency card: anything first responders should know.
    #[serde(default)]
    pub medical_notes: String,
    /// Communicates in writing or sign language (deaf, hard of hearing,
    /// speech impaired): the emergency hub puts the text/SMS options first.
    #[serde(default)]
    pub text_only: bool,
}

impl Person {
    pub fn age_years(&self, today: NaiveDate) -> Option<u32> {
        let b = self.birth_date?;
        let mut years = today.years_since(b)?;
        if years > 150 {
            years = 150;
        }
        Some(years)
    }
    /// Does the emergency card hold anything worth showing?
    pub fn has_emergency_info(&self) -> bool {
        !self.allergies.is_empty()
            || !self.conditions.is_empty()
            || !self.blood_type.trim().is_empty()
            || !self.ice_phone.trim().is_empty()
            || !self.medical_notes.trim().is_empty()
            || self.text_only
    }
    pub fn is_child(&self, today: NaiveDate) -> bool {
        self.age_years(today).is_some_and(|a| a < 12)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Frequency {
    /// Fixed clock times every day.
    Daily { times: Vec<NaiveTime> },
    /// Fixed clock times on specific ISO weekdays (1 = Monday ... 7 = Sunday).
    Weekly {
        weekdays: Vec<u8>,
        times: Vec<NaiveTime>,
    },
    /// Every N hours starting at `start_time` (e.g. every 8 h from 06:00).
    EveryHours { hours: u32, start_time: NaiveTime },
    /// "If needed", with a minimum interval and a cap per 24 h.
    AsNeeded {
        min_interval_hours: u32,
        max_per_day: u32,
    },
}

/// A treatment plan: "1 tablet of X, 3 times a day, for child A, 5 days".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Regimen {
    pub id: String,
    pub person_id: String,
    /// Linked stock item; intakes decrement its quantity.
    #[serde(default)]
    pub item_id: Option<String>,
    /// Display name (copied from the item, or free text if not in stock).
    pub medicine_name: String,
    pub dose: f64,
    pub frequency: Frequency,
    pub start: NaiveDate,
    #[serde(default)]
    pub end: Option<NaiveDate>,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub prescribed_by: String,
    pub active: bool,
}

impl Regimen {
    pub fn is_running(&self, day: NaiveDate) -> bool {
        self.active && day >= self.start && self.end.is_none_or(|e| day <= e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntakeStatus {
    Taken,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Intake {
    pub id: String,
    pub regimen_id: Option<String>,
    pub person_id: String,
    pub item_id: Option<String>,
    /// Scheduled time this intake answers (None for ad-hoc / as-needed).
    pub scheduled: Option<NaiveDateTime>,
    pub at: NaiveDateTime,
    pub amount: f64,
    pub status: IntakeStatus,
}

/// A side effect the user noticed and wrote down ("I felt dizzy after X").
/// Kept on the device to show a doctor or pharmacist; never interpreted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectNote {
    pub id: String,
    pub person_id: String,
    /// Cabinet item, if still present.
    #[serde(default)]
    pub item_id: Option<String>,
    /// Medicine name at the time of the note (kept when the item is deleted).
    pub medicine_name: String,
    pub date: NaiveDate,
    /// Known effect id from the side-effect list, if the user picked one.
    #[serde(default)]
    pub effect: Option<String>,
    #[serde(default)]
    pub description: String,
    /// The user says they reported it to the medicines agency.
    #[serde(default)]
    pub reported: bool,
}

/// A health professional in the user's address book (GP, radiologist...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub specialty: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub favorite: bool,
}

/// Professional profile only: a patient and the copy of their cabinet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patient {
    pub id: String,
    /// Filled in by the professional; never present in imported packages.
    pub label: String,
    #[serde(default)]
    pub notes: String,
    pub pharmacy: Pharmacy,
    #[serde(default)]
    pub regimens: Vec<Regimen>,
    pub last_import: Option<NaiveDateTime>,
}

/// Photo stored inside the vault (downscaled JPEG, base64).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub mime: String,
    pub data_b64: String,
    /// Credit for images obtained from an official source (e.g. "AEMPS – CIMA").
    #[serde(default)]
    pub source: Option<String>,
}

/// Pending device transfer: the old device waits for the confirmation code
/// shown by the new device before wiping itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingTransfer {
    pub transfer_id: String,
    pub created_at: NaiveDateTime,
}

/// User-learned barcode -> product mapping, so a second scan is instant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LearnedProduct {
    pub gtin: String,
    pub name: String,
    pub ingredients: Vec<String>,
    pub strength: String,
    pub form: DosageForm,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vault {
    pub schema: u32,
    pub profile: Profile,
    pub settings: Settings,
    pub lock: LockKind,
    pub pharmacy: Pharmacy,
    #[serde(default)]
    pub people: Vec<Person>,
    #[serde(default)]
    pub regimens: Vec<Regimen>,
    #[serde(default)]
    pub intakes: Vec<Intake>,
    #[serde(default)]
    pub contacts: Vec<Contact>,
    #[serde(default)]
    pub patients: Vec<Patient>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub learned: Vec<LearnedProduct>,
    #[serde(default)]
    pub effect_notes: Vec<EffectNote>,
    #[serde(default)]
    pub transfer: Option<PendingTransfer>,
    /// Alert ids the user dismissed (re-raised if the situation changes).
    #[serde(default)]
    pub dismissed_alerts: Vec<String>,
}

impl Vault {
    pub fn new(kind: ProfileKind, display_name: &str, lang: Lang, now: NaiveDateTime) -> Self {
        let mut people = vec![];
        if kind == ProfileKind::Personal {
            people.push(Person {
                id: new_id(),
                name: display_name.to_string(),
                birth_date: None,
                weight_kg: None,
                color: "#2f7d6d".into(),
                is_self: true,
                ..Default::default()
            });
        }
        Self {
            schema: VAULT_SCHEMA,
            profile: Profile {
                kind,
                display_name: display_name.to_string(),
                specialty: String::new(),
                created_at: now,
            },
            settings: Settings {
                lang,
                ..Settings::default()
            },
            lock: LockKind::None,
            pharmacy: Pharmacy::new(crate::i18n::t(lang, "pharmacy.default_name")),
            people,
            regimens: vec![],
            intakes: vec![],
            contacts: vec![],
            patients: vec![],
            attachments: vec![],
            learned: vec![],
            effect_notes: vec![],
            transfer: None,
            dismissed_alerts: vec![],
        }
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.people.iter().find(|p| p.id == id)
    }

    pub fn attachment(&self, id: &str) -> Option<&Attachment> {
        self.attachments.iter().find(|a| a.id == id)
    }

    /// Remove a stock item together with its photos; regimens keep the name
    /// but lose the link.
    pub fn remove_item(&mut self, item_id: &str) {
        if let Some(pos) = self.pharmacy.items.iter().position(|i| i.id == item_id) {
            let item = self.pharmacy.items.remove(pos);
            for p in [item.photo_front, item.photo_back].into_iter().flatten() {
                self.attachments.retain(|a| a.id != p);
            }
        }
        for r in &mut self.regimens {
            if r.item_id.as_deref() == Some(item_id) {
                r.item_id = None;
            }
        }
        for i in &mut self.intakes {
            if i.item_id.as_deref() == Some(item_id) {
                i.item_id = None;
            }
        }
        for n in &mut self.effect_notes {
            if n.item_id.as_deref() == Some(item_id) {
                n.item_id = None;
            }
        }
    }

    /// Remove a household member and everything tied to them.
    pub fn remove_person(&mut self, person_id: &str) {
        self.people.retain(|p| p.id != person_id);
        let regs: Vec<String> = self
            .regimens
            .iter()
            .filter(|r| r.person_id == person_id)
            .map(|r| r.id.clone())
            .collect();
        self.regimens.retain(|r| r.person_id != person_id);
        self.intakes.retain(|i| {
            i.person_id != person_id && !i.regimen_id.as_ref().is_some_and(|r| regs.contains(r))
        });
        self.effect_notes.retain(|n| n.person_id != person_id);
    }

    /// Definitive deletion of a patient (professional profile). Removes the
    /// record, its cabinet, its regimens and every photo it referenced. The
    /// caller must then persist the vault, which rewrites the whole encrypted
    /// blob: no residual copy is kept anywhere in the application.
    pub fn purge_patient(&mut self, patient_id: &str) -> bool {
        let Some(pos) = self.patients.iter().position(|p| p.id == patient_id) else {
            return false;
        };
        let patient = self.patients.remove(pos);
        let photos: Vec<String> = patient
            .pharmacy
            .items
            .iter()
            .flat_map(|i| [i.photo_front.clone(), i.photo_back.clone()])
            .flatten()
            .collect();
        self.attachments.retain(|a| !photos.contains(&a.id));
        self.dismissed_alerts.retain(|a| !a.contains(patient_id));
        true
    }

    /// Record an intake and decrement the linked stock.
    pub fn record_intake(&mut self, mut intake: Intake) {
        if intake.status == IntakeStatus::Taken {
            if let Some(item_id) = &intake.item_id {
                if let Some(item) = self.pharmacy.item_mut(item_id) {
                    item.quantity = (item.quantity - intake.amount).max(0.0);
                    item.updated_at = intake.at;
                }
            }
        }
        if intake.id.is_empty() {
            intake.id = new_id();
        }
        self.intakes.push(intake);
    }

    /// Undo an intake and restore the stock.
    pub fn undo_intake(&mut self, intake_id: &str) {
        if let Some(pos) = self.intakes.iter().position(|i| i.id == intake_id) {
            let i = self.intakes.remove(pos);
            if i.status == IntakeStatus::Taken {
                if let Some(item_id) = &i.item_id {
                    if let Some(item) = self.pharmacy.item_mut(item_id) {
                        item.quantity += i.amount;
                    }
                }
            }
        }
    }

    /// Keep the intake log bounded (default: 400 days of history).
    pub fn prune_history(&mut self, now: NaiveDateTime, keep_days: i64) {
        let limit = now - chrono::Duration::days(keep_days);
        self.intakes.retain(|i| i.at >= limit);
    }

    pub fn learn_product(&mut self, item: &StockItem) {
        if item.gtin.is_empty() {
            return;
        }
        self.learned.retain(|l| l.gtin != item.gtin);
        self.learned.push(LearnedProduct {
            gtin: item.gtin.clone(),
            name: item.name.clone(),
            ingredients: item.ingredients.clone(),
            strength: item.strength.clone(),
            form: item.form,
        });
    }

    pub fn learned_product(&self, gtin: &str) -> Option<&LearnedProduct> {
        self.learned
            .iter()
            .find(|l| crate::gs1::same_product_code(&l.gtin, gtin))
    }
}
