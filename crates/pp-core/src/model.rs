//! Domain model. Everything the user owns lives in a single [`Vault`], which is
//! serialised to JSON, compressed and encrypted as one blob (see [`crate::crypto`]).
//! There is no database: a deletion rewrites the whole blob, so nothing lingers.

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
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
    // ── Advanced medical record (all optional; used by `dosing` and `interactions`) ──
    /// Dated weight measurements, any order. `weight_kg` always mirrors the latest one
    /// (see [`Person::sync_weight`]); the history is what dose calculations rely on.
    #[serde(default)]
    pub weights: Vec<Measurement>,
    #[serde(default)]
    pub height_cm: Option<f64>,
    #[serde(default)]
    pub sex: Sex,
    #[serde(default)]
    pub pregnant: bool,
    /// Expected delivery date, when known (gives the trimester).
    #[serde(default)]
    pub pregnancy_due: Option<NaiveDate>,
    #[serde(default)]
    pub breastfeeding: bool,
    #[serde(default)]
    pub kidney: Impairment,
    #[serde(default)]
    pub liver: Impairment,
    #[serde(default)]
    pub vaccinations: Vec<Vaccination>,
    /// Doctors, pharmacist... of this person.
    #[serde(default)]
    pub care_team: Vec<CareContact>,
}

/// A dated measurement (weight in kg).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub date: NaiveDate,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Female,
    Male,
    #[default]
    Unspecified,
}

/// Kidney or liver function as declared by the user (never measured by the app).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Impairment {
    /// Not declared / not known: no rule is applied.
    #[default]
    Unknown,
    None,
    Mild,
    Moderate,
    Severe,
}

impl Impairment {
    pub const ALL: [Impairment; 5] = [
        Self::Unknown,
        Self::None,
        Self::Mild,
        Self::Moderate,
        Self::Severe,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Self::Unknown => "imp.unknown",
            Self::None => "imp.none",
            Self::Mild => "imp.mild",
            Self::Moderate => "imp.moderate",
            Self::Severe => "imp.severe",
        }
    }
    /// 0 = none or unknown ... 3 = severe.
    pub fn level(self) -> u8 {
        match self {
            Self::Unknown | Self::None => 0,
            Self::Mild => 1,
            Self::Moderate => 2,
            Self::Severe => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vaccination {
    pub id: String,
    pub name: String,
    pub date: NaiveDate,
    #[serde(default)]
    pub note: String,
}

/// A doctor or pharmacist attached to one person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CareContact {
    pub id: String,
    pub name: String,
    /// Free text: "GP", "paediatrician", "pharmacist"...
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub phone: String,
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

    /// Age in completed months (None without a birth date or for a future birth date).
    pub fn age_months(&self, today: NaiveDate) -> Option<u32> {
        let b = self.birth_date?;
        if b > today {
            return None;
        }
        let mut m = (today.year() - b.year()) * 12 + today.month() as i32 - b.month() as i32;
        if today.day() < b.day() {
            m -= 1;
        }
        Some(m.max(0) as u32)
    }

    /// Latest dated weight on or before `on`.
    pub fn weight_on(&self, on: NaiveDate) -> Option<Measurement> {
        self.weights
            .iter()
            .filter(|m| m.date <= on)
            .max_by_key(|m| m.date)
            .copied()
    }

    /// Latest dated weight, whatever its date.
    pub fn latest_weight(&self) -> Option<Measurement> {
        self.weights.iter().max_by_key(|m| m.date).copied()
    }

    /// Weight history, oldest first.
    pub fn weights_sorted(&self) -> Vec<Measurement> {
        let mut w = self.weights.clone();
        w.sort_by_key(|m| m.date);
        w
    }

    /// Record a weight (replaces a measurement of the same day) and keep
    /// `weight_kg` in sync. Returns false for an implausible value.
    pub fn record_weight(&mut self, date: NaiveDate, kg: f64) -> bool {
        if !kg.is_finite() || kg <= 0.0 || kg >= 500.0 {
            return false;
        }
        self.weights.retain(|m| m.date != date);
        // Stored exactly as entered: rounding could move a child into a higher dose band.
        self.weights.push(Measurement { date, value: kg });
        self.weights.sort_by_key(|m| m.date);
        self.sync_weight();
        true
    }

    pub fn remove_weight(&mut self, date: NaiveDate) {
        self.weights.retain(|m| m.date != date);
        self.sync_weight();
    }

    /// `weight_kg` mirrors the latest dated measurement; with an empty history it
    /// becomes `None` (a legacy value is first moved into the history by
    /// [`Vault::migrate`]).
    pub fn sync_weight(&mut self) {
        self.weight_kg = self.latest_weight().map(|m| m.value);
    }

    /// Body-mass index. Informative only, and only for adults (18+): for children it
    /// needs growth curves, which this app does not have.
    pub fn bmi(&self, today: NaiveDate) -> Option<f64> {
        let adult = self.age_years(today).is_some_and(|a| a >= 18);
        let w = self.latest_weight().map(|m| m.value).or(self.weight_kg)?;
        let h = self.height_cm.filter(|h| (50.0..=250.0).contains(h))? / 100.0;
        adult.then(|| ((w / (h * h)) * 10.0).round() / 10.0)
    }

    /// Weeks of pregnancy computed from the due date (40 weeks at term); None when
    /// not pregnant or when no due date is known.
    pub fn pregnancy_weeks(&self, today: NaiveDate) -> Option<i64> {
        let due = self.pregnancy_due?;
        self.pregnant
            .then(|| (40 - (due - today).num_days().div_euclid(7)).clamp(0, 45))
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

    /// Bring a vault stored by an older version up to date (idempotent). A legacy
    /// `weight_kg` without a history is dated with the day the vault was created: its
    /// real date is unknown, so the oldest plausible one is used. A child's dose is
    /// then refused until the weight is entered again, which is the safe direction.
    pub fn migrate(&mut self) {
        let legacy_date = self.profile.created_at.date();
        for p in &mut self.people {
            if p.weights.is_empty() {
                if let Some(kg) = p.weight_kg {
                    p.record_weight(legacy_date, kg);
                }
            }
            p.sync_weight();
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn weight_history_keeps_weight_kg_in_sync() {
        let mut p = Person::default();
        assert!(p.record_weight(d(2026, 1, 10), 20.0));
        assert!(p.record_weight(d(2026, 3, 10), 21.5));
        assert!(p.record_weight(d(2026, 2, 10), 20.8)); // inserted in the middle
        assert_eq!(p.weight_kg, Some(21.5));
        assert_eq!(p.latest_weight().unwrap().date, d(2026, 3, 10));
        assert_eq!(
            p.weights_sorted()
                .iter()
                .map(|m| m.value)
                .collect::<Vec<_>>(),
            vec![20.0, 20.8, 21.5]
        );
        // same day replaces
        assert!(p.record_weight(d(2026, 3, 10), 22.0));
        assert_eq!(p.weights.len(), 3);
        assert_eq!(p.weight_kg, Some(22.0));
        // deleting the latest falls back to the previous one
        p.remove_weight(d(2026, 3, 10));
        assert_eq!(p.weight_kg, Some(20.8));
        p.remove_weight(d(2026, 2, 10));
        p.remove_weight(d(2026, 1, 10));
        assert_eq!(p.weight_kg, None);
        assert!(p.weights.is_empty());
    }

    #[test]
    fn implausible_weights_are_rejected() {
        let mut p = Person::default();
        for bad in [0.0, -3.0, 500.0, 1e9, f64::NAN, f64::INFINITY] {
            assert!(!p.record_weight(d(2026, 1, 1), bad), "{bad}");
        }
        assert!(p.weights.is_empty());
        assert!(p.record_weight(d(2026, 1, 1), 3.456));
        assert_eq!(p.weights[0].value, 3.456); // never rounded (it could change a band)
    }

    #[test]
    fn weight_on_ignores_later_measurements() {
        let mut p = Person::default();
        p.record_weight(d(2026, 1, 1), 20.0);
        p.record_weight(d(2026, 6, 1), 22.0);
        assert_eq!(p.weight_on(d(2026, 5, 31)).unwrap().value, 20.0);
        assert_eq!(p.weight_on(d(2026, 6, 1)).unwrap().value, 22.0);
        assert!(p.weight_on(d(2025, 12, 31)).is_none());
    }

    #[test]
    fn age_in_months() {
        let p = Person {
            birth_date: Some(d(2026, 1, 31)),
            ..Default::default()
        };
        assert_eq!(p.age_months(d(2026, 1, 31)), Some(0));
        assert_eq!(p.age_months(d(2026, 2, 28)), Some(0)); // day 28 < 31
        assert_eq!(p.age_months(d(2026, 3, 31)), Some(2));
        assert_eq!(p.age_months(d(2027, 1, 31)), Some(12));
        assert_eq!(p.age_months(d(2025, 12, 31)), None); // born in the future
        assert_eq!(Person::default().age_months(d(2026, 1, 1)), None);
    }

    #[test]
    fn bmi_is_for_adults_only() {
        let mut p = Person {
            birth_date: Some(d(1990, 1, 1)),
            height_cm: Some(180.0),
            ..Default::default()
        };
        p.record_weight(d(2026, 1, 1), 81.0);
        assert_eq!(p.bmi(d(2026, 6, 1)), Some(25.0));
        p.height_cm = Some(10.0); // implausible
        assert_eq!(p.bmi(d(2026, 6, 1)), None);
        p.height_cm = Some(120.0);
        p.birth_date = Some(d(2018, 1, 1)); // child
        assert_eq!(p.bmi(d(2026, 6, 1)), None);
        p.birth_date = None; // unknown age: not shown either
        assert_eq!(p.bmi(d(2026, 6, 1)), None);
    }

    #[test]
    fn pregnancy_weeks_from_due_date() {
        let mut p = Person {
            pregnant: true,
            pregnancy_due: Some(d(2026, 10, 1)),
            ..Default::default()
        };
        assert_eq!(p.pregnancy_weeks(d(2026, 10, 1)), Some(40));
        assert_eq!(p.pregnancy_weeks(d(2026, 9, 24)), Some(39));
        assert_eq!(p.pregnancy_weeks(d(2026, 7, 2)), Some(27)); // 91 days = 13 weeks before
        assert_eq!(p.pregnancy_weeks(d(2026, 6, 1)), Some(23));
        p.pregnant = false;
        assert_eq!(p.pregnancy_weeks(d(2026, 7, 2)), None);
        p.pregnant = true;
        p.pregnancy_due = None;
        assert_eq!(p.pregnancy_weeks(d(2026, 7, 2)), None);
    }

    #[test]
    fn impairment_levels_are_ordered() {
        assert!(Impairment::Severe > Impairment::Moderate);
        assert_eq!(Impairment::Unknown.level(), 0);
        assert_eq!(Impairment::None.level(), 0);
        assert_eq!(Impairment::Severe.level(), 3);
    }

    /// A vault written before the medical record existed must still load.
    #[test]
    fn old_person_json_loads_with_defaults() {
        let old = r##"{"id":"p1","name":"Emma","birth_date":"2019-03-01","weight_kg":21.5,
                      "color":"#fff","is_self":false}"##;
        let p: Person = serde_json::from_str(old).unwrap();
        assert!(p.weights.is_empty());
        assert_eq!(p.weight_kg, Some(21.5));
        assert_eq!(p.sex, Sex::Unspecified);
        assert!(!p.pregnant && !p.breastfeeding);
        assert_eq!(
            (p.kidney, p.liver),
            (Impairment::Unknown, Impairment::Unknown)
        );
        assert!(p.vaccinations.is_empty() && p.care_team.is_empty());
        assert_eq!(p.height_cm, None);
    }

    #[test]
    fn migration_dates_a_legacy_weight_with_the_creation_day() {
        let now = d(2026, 6, 1).and_hms_opt(9, 0, 0).unwrap();
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now);
        v.people[0].weight_kg = Some(64.0);
        v.migrate();
        assert_eq!(
            v.people[0].weights,
            vec![Measurement {
                date: d(2026, 6, 1),
                value: 64.0
            }]
        );
        assert_eq!(v.people[0].weight_kg, Some(64.0));
        // idempotent
        v.migrate();
        assert_eq!(v.people[0].weights.len(), 1);
        // a person without weight stays without
        let mut v2 = Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now);
        v2.migrate();
        assert!(v2.people[0].weights.is_empty() && v2.people[0].weight_kg.is_none());
    }

    #[test]
    fn migration_through_a_full_vault_roundtrip() {
        let now = d(2026, 6, 1).and_hms_opt(9, 0, 0).unwrap();
        let mut v = Vault::new(ProfileKind::Personal, "Léa", Lang::Fr, now);
        v.people[0].weight_kg = Some(64.0);
        // simulate a stored vault from before the record: strip the new fields
        let mut json: serde_json::Value = serde_json::to_value(&v).unwrap();
        let p = json["people"][0].as_object_mut().unwrap();
        for k in [
            "weights",
            "height_cm",
            "sex",
            "pregnant",
            "pregnancy_due",
            "breastfeeding",
            "kidney",
            "liver",
            "vaccinations",
            "care_team",
        ] {
            p.remove(k);
        }
        let mut back: Vault = serde_json::from_value(json).unwrap();
        back.migrate();
        assert_eq!(back.people[0].weights.len(), 1);
        assert_eq!(back.people[0].weight_kg, Some(64.0));
    }

    #[test]
    fn medical_record_roundtrips_through_json() {
        let mut p = Person {
            id: "p".into(),
            name: "Anna".into(),
            sex: Sex::Female,
            pregnant: true,
            pregnancy_due: Some(d(2026, 11, 1)),
            breastfeeding: true,
            kidney: Impairment::Mild,
            liver: Impairment::Severe,
            height_cm: Some(170.0),
            vaccinations: vec![Vaccination {
                id: "v".into(),
                name: "Tetanus".into(),
                date: d(2024, 5, 1),
                note: "booster".into(),
            }],
            care_team: vec![CareContact {
                id: "c".into(),
                name: "Dr Martin".into(),
                role: "GP".into(),
                phone: "+32 2 555 01 23".into(),
            }],
            ..Default::default()
        };
        p.record_weight(d(2026, 6, 1), 64.0);
        let json = serde_json::to_string(&p).unwrap();
        let back: Person = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }
}
