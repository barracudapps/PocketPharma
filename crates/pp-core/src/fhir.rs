//! HL7 FHIR R4 exchange with other health apps (see `docs/technical/health-integrations.md`).
//!
//! * **Export**: one person's record as an International Patient Summary
//!   (IPS) `Bundle` of type `document`, as far as PocketPharma's data allows:
//!   Patient, AllergyIntolerance, Condition, MedicationStatement (+ Medication
//!   with ingredient, strength and GTIN), body weight / height Observations
//!   (LOINC 29463-7 / 8302-2) and Immunization.
//! * **Import**: parse an IPS bundle, a plain FHIR `Bundle`, a single resource
//!   or a list of resources (what Health Connect and Apple Health return) into a
//!   [`FhirPreview`] the user can review, then [`apply_to_person`] merges the
//!   selected items.
//!
//! Pure Rust and pure functions: time is passed in, nothing is read from the
//! device. Extension points for fields that live outside `Person` (dated weight
//! history, height, sex, vaccinations...) are the plain-value input structs
//! ([`ExportInput`] and its parts) on the export side and [`ApplyReport`]'s
//! structured leftovers on the import side.

use std::collections::BTreeSet;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::i18n::{t, tf, Lang};
use crate::model::{new_id, Frequency, Person, Vault};
use crate::text::fold;

pub const LOINC: &str = "http://loinc.org";
pub const SNOMED: &str = "http://snomed.info/sct";
pub const UCUM: &str = "http://unitsofmeasure.org";
/// GS1 OID used by FHIR for GTIN codes.
pub const GTIN_SYSTEM: &str = "urn:oid:1.3.160";
pub const LOINC_WEIGHT: &str = "29463-7";
pub const LOINC_HEIGHT: &str = "8302-2";

const IPS: &str = "http://hl7.org/fhir/uv/ips/StructureDefinition";
const XHTML: &str = "http://www.w3.org/1999/xhtml";

// ======================================================================
// Export
// ======================================================================

/// Everything an IPS document is built from, as plain values.
///
/// [`input_from_vault`] fills it from the existing `Person`, `Regimen` and
/// `StockItem` fields; a caller that has more data (dated weight history,
/// height, sex, vaccinations) pushes it into the matching vector or field
/// before calling [`build_ips_bundle`].
#[derive(Debug, Clone, PartialEq)]
pub struct ExportInput {
    pub patient: PatientInput,
    /// Free-text allergies (substances, foods...).
    pub allergies: Vec<String>,
    pub conditions: Vec<ConditionInput>,
    pub medications: Vec<MedicationInput>,
    pub observations: Vec<ObservationInput>,
    pub immunizations: Vec<ImmunizationInput>,
    pub lang: Lang,
    /// Creation time, local, with its offset to UTC in minutes (east positive).
    pub created: NaiveDateTime,
    pub utc_offset_minutes: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatientInput {
    /// Stable local key (hashed into the resource id; never exported as is).
    pub key: String,
    pub name: String,
    pub birth_date: Option<NaiveDate>,
    /// FHIR administrative gender: "male", "female", "other" or "unknown".
    /// `None` exports "unknown" (PocketPharma does not record sex yet).
    pub gender: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConditionInput {
    /// Label in the export language.
    pub text: String,
    /// Optional SNOMED CT concept id.
    pub snomed: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MedicationInput {
    pub name: String,
    pub ingredients: Vec<String>,
    /// Free text strength as printed on the box ("500 mg").
    pub strength_text: String,
    /// Amount of the first ingredient per unit, in mg.
    pub strength_mg: Option<f64>,
    pub form_text: String,
    pub gtin: String,
    /// Dose per intake and its unit label ("tablet(s)").
    pub dose: f64,
    pub dose_unit: String,
    pub schedule: ScheduleInput,
    pub instructions: String,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum ScheduleInput {
    #[default]
    Unspecified,
    /// `times` per day.
    Daily {
        times: Vec<String>,
    },
    /// ISO weekdays 1 (Monday) to 7 (Sunday).
    Weekly {
        weekdays: Vec<u8>,
        times: Vec<String>,
    },
    EveryHours(u32),
    AsNeeded,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObservationInput {
    pub kind: ObsKind,
    /// Value in kg (weight) or cm (height).
    pub value: f64,
    pub at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsKind {
    Weight,
    Height,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImmunizationInput {
    pub vaccine: String,
    /// Optional coding (system, code), e.g. CVX or SNOMED.
    pub coding: Option<(String, String)>,
    pub date: Option<NaiveDate>,
    pub lot: String,
}

/// SNOMED CT concepts for the conditions the app lets users declare. Only
/// concepts that are unambiguous are listed; the others export as text.
fn condition_snomed(id: &str) -> Option<&'static str> {
    Some(match id {
        "diabetes" => "73211009",
        "asthma" => "195967001",
        "hypertension" => "38341003",
        "heart_failure" => "84114007",
        "kidney_disease" => "90708001",
        "liver_disease" => "235856003",
        "glaucoma" => "23986001",
        "stomach_ulcer" => "13200003",
        "pregnancy" => "77386006",
        _ => return None,
    })
}

/// Build the export input of one person from the data the vault already holds.
///
/// Weight is exported as an observation dated `now` because `Person` only
/// stores the current value.
pub fn input_from_vault(
    vault: &Vault,
    person_id: &str,
    now: NaiveDateTime,
    utc_offset_minutes: i32,
) -> Option<ExportInput> {
    let person = vault.person(person_id)?;
    let lang = vault.settings.lang;
    let today = now.date();
    let mut input = ExportInput {
        patient: PatientInput {
            key: person.id.clone(),
            name: person.name.clone(),
            birth_date: person.birth_date,
            gender: match person.sex {
                crate::model::Sex::Female => Some("female".into()),
                crate::model::Sex::Male => Some("male".into()),
                crate::model::Sex::Unspecified => None,
            },
        },
        allergies: person
            .allergies
            .iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect(),
        conditions: person
            .conditions
            .iter()
            .map(|c| ConditionInput {
                text: t(lang, &format!("cond.{c}")).to_string(),
                snomed: condition_snomed(c).map(str::to_string),
            })
            .collect(),
        medications: vec![],
        observations: vec![],
        immunizations: vec![],
        lang,
        created: now,
        utc_offset_minutes,
    };
    // Dated weight history (each measurement at noon of its day); legacy undated
    // weight only when there is no history.
    let noon = chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default();
    if person.weights.is_empty() {
        if let Some(w) = person.weight_kg.filter(|w| *w > 0.0) {
            input.observations.push(ObservationInput {
                kind: ObsKind::Weight,
                value: w,
                at: now,
            });
        }
    }
    for m in person.weights_sorted() {
        input.observations.push(ObservationInput {
            kind: ObsKind::Weight,
            value: m.value,
            at: m.date.and_time(noon),
        });
    }
    if let Some(h) = person.height_cm.filter(|h| *h > 0.0) {
        input.observations.push(ObservationInput {
            kind: ObsKind::Height,
            value: h,
            at: now,
        });
    }
    for v in &person.vaccinations {
        input.immunizations.push(ImmunizationInput {
            vaccine: v.name.clone(),
            coding: None,
            date: Some(v.date),
            lot: String::new(),
        });
    }
    for r in vault
        .regimens
        .iter()
        .filter(|r| r.person_id == person.id && r.is_running(today))
    {
        let item = r.item_id.as_deref().and_then(|id| vault.pharmacy.item(id));
        let (form_text, dose_unit) = match item {
            Some(i) => (
                t(lang, i.form.key()).to_string(),
                t(lang, i.form.unit_key()).to_string(),
            ),
            None => (String::new(), t(lang, "unit.tablet").to_string()),
        };
        let fmt_time = |t: &chrono::NaiveTime| format!("{:02}:{:02}:00", t.hour(), t.minute());
        let schedule = match &r.frequency {
            Frequency::Daily { times } => ScheduleInput::Daily {
                times: times.iter().map(fmt_time).collect(),
            },
            Frequency::Weekly { weekdays, times } => ScheduleInput::Weekly {
                weekdays: weekdays.clone(),
                times: times.iter().map(fmt_time).collect(),
            },
            Frequency::EveryHours { hours, .. } => ScheduleInput::EveryHours(*hours),
            Frequency::AsNeeded { .. } => ScheduleInput::AsNeeded,
        };
        input.medications.push(MedicationInput {
            name: r.medicine_name.clone(),
            ingredients: item.map(|i| i.ingredients.clone()).unwrap_or_default(),
            strength_text: item.map(|i| i.strength.clone()).unwrap_or_default(),
            strength_mg: item.and_then(|i| i.strength_mg),
            form_text,
            gtin: item.map(|i| i.gtin.clone()).unwrap_or_default(),
            dose: r.dose,
            dose_unit,
            schedule,
            instructions: r.instructions.clone(),
            start: Some(r.start),
            end: r.end,
        });
    }
    Some(input)
}

/// Export one person as a pretty-printed IPS bundle (fresh random bundle id).
pub fn export_person(
    vault: &Vault,
    person_id: &str,
    now: NaiveDateTime,
    utc_offset_minutes: i32,
) -> Option<String> {
    let input = input_from_vault(vault, person_id, now, utc_offset_minutes)?;
    serde_json::to_string_pretty(&build_ips_bundle(&input, &new_id())).ok()
}

/// Suggested file name: `pocketpharma-ips-<name>-<date>.json`.
pub fn export_file_name(name: &str, today: NaiveDate) -> String {
    let slug: String = fold(name)
        .split(' ')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() {
        "patient".to_string()
    } else {
        slug
    };
    format!("pocketpharma-ips-{slug}-{}.json", today.format("%Y-%m-%d"))
}

fn iso(dt: NaiveDateTime, offset_min: i32) -> String {
    let sign = if offset_min < 0 { '-' } else { '+' };
    let o = offset_min.abs();
    format!(
        "{}{}{:02}:{:02}",
        dt.format("%Y-%m-%dT%H:%M:%S"),
        sign,
        o / 60,
        o % 60
    )
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn narrative(inner: &str) -> Value {
    json!({ "status": "generated", "div": format!("<div xmlns=\"{XHTML}\">{inner}</div>") })
}

fn ul(items: &[String]) -> String {
    if items.is_empty() {
        return "<p>-</p>".into();
    }
    let lis: String = items
        .iter()
        .map(|i| format!("<li>{}</li>", esc(i)))
        .collect();
    format!("<ul>{lis}</ul>")
}

/// Deterministic version-5-style UUID from a seed and a counter.
fn uuid_for(seed: &str, label: &str) -> String {
    let mut h = Sha256::new();
    h.update(seed.as_bytes());
    h.update([0]);
    h.update(label.as_bytes());
    let d = h.finalize();
    let mut b = [0u8; 16];
    b.copy_from_slice(&d[..16]);
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn coding(system: &str, code: &str, display: Option<&str>) -> Value {
    let mut m = Map::new();
    m.insert("system".into(), json!(system));
    m.insert("code".into(), json!(code));
    if let Some(d) = display {
        m.insert("display".into(), json!(d));
    }
    Value::Object(m)
}

fn uuid_ref(u: &str) -> Value {
    json!({ "reference": format!("urn:uuid:{u}") })
}

fn entry(uuid: &str, resource: Value) -> Value {
    json!({ "fullUrl": format!("urn:uuid:{uuid}"), "resource": resource })
}

/// Build the IPS document. `bundle_id` seeds every resource id, so the output
/// is deterministic for a given input.
pub fn build_ips_bundle(input: &ExportInput, bundle_id: &str) -> Value {
    let off = input.utc_offset_minutes;
    let created = iso(input.created, off);
    let id = |label: &str| uuid_for(bundle_id, label);
    let patient_id = id(&format!("patient:{}", input.patient.key));
    let composition_id = id("composition");
    let device_id = id("device");
    let patient_ref = uuid_ref(&patient_id);

    let mut entries: Vec<Value> = vec![];
    let mut allergy_refs = vec![];
    let mut condition_refs = vec![];
    let mut medication_refs = vec![];
    let mut vitals_refs = vec![];
    let mut immunization_refs = vec![];
    let mut resources: Vec<Value> = vec![];

    // Patient ------------------------------------------------------------
    let mut patient = Map::new();
    patient.insert("resourceType".into(), json!("Patient"));
    patient.insert("id".into(), json!(patient_id));
    patient.insert(
        "meta".into(),
        json!({ "profile": [format!("{IPS}/Patient-uv-ips")] }),
    );
    patient.insert(
        "text".into(),
        narrative(&format!("<p>{}</p>", esc(&input.patient.name))),
    );
    let name = input.patient.name.trim();
    let mut hn = Map::new();
    hn.insert("use".into(), json!("usual"));
    hn.insert("text".into(), json!(name));
    if let Some((given, family)) = name.rsplit_once(' ') {
        hn.insert("family".into(), json!(family.trim()));
        hn.insert(
            "given".into(),
            json!(given.split_whitespace().collect::<Vec<_>>()),
        );
    } else if !name.is_empty() {
        hn.insert("family".into(), json!(name));
    }
    patient.insert("name".into(), json!([Value::Object(hn)]));
    patient.insert(
        "gender".into(),
        json!(input.patient.gender.as_deref().unwrap_or("unknown")),
    );
    if let Some(b) = input.patient.birth_date {
        patient.insert("birthDate".into(), json!(b.format("%Y-%m-%d").to_string()));
    }
    let patient_res = Value::Object(patient);

    // Allergies ------------------------------------------------------------
    for (i, a) in input.allergies.iter().enumerate() {
        let rid = id(&format!("allergy:{i}"));
        allergy_refs.push(rid.clone());
        resources.push(entry(
            &rid,
            json!({
                "resourceType": "AllergyIntolerance",
                "id": rid,
                "meta": { "profile": [format!("{IPS}/AllergyIntolerance-uv-ips")] },
                "clinicalStatus": { "coding": [coding("http://terminology.hl7.org/CodeSystem/allergyintolerance-clinical", "active", None)] },
                "verificationStatus": { "coding": [coding("http://terminology.hl7.org/CodeSystem/allergyintolerance-verification", "unconfirmed", None)] },
                "code": { "text": a },
                "patient": patient_ref,
            }),
        ));
    }

    // Conditions -----------------------------------------------------------
    for (i, c) in input.conditions.iter().enumerate() {
        let rid = id(&format!("condition:{i}"));
        condition_refs.push(rid.clone());
        let mut code = Map::new();
        if let Some(s) = &c.snomed {
            code.insert("coding".into(), json!([coding(SNOMED, s, None)]));
        }
        code.insert("text".into(), json!(c.text));
        resources.push(entry(
            &rid,
            json!({
                "resourceType": "Condition",
                "id": rid,
                "meta": { "profile": [format!("{IPS}/Condition-uv-ips")] },
                "clinicalStatus": { "coding": [coding("http://terminology.hl7.org/CodeSystem/condition-clinical", "active", None)] },
                "verificationStatus": { "coding": [coding("http://terminology.hl7.org/CodeSystem/condition-ver-status", "unconfirmed", None)] },
                "code": Value::Object(code),
                "subject": patient_ref,
            }),
        ));
    }

    // Medications ----------------------------------------------------------
    for (i, m) in input.medications.iter().enumerate() {
        let mid = id(&format!("medication:{i}"));
        let sid = id(&format!("medicationstatement:{i}"));
        medication_refs.push(sid.clone());
        let mut code = Map::new();
        if !m.gtin.trim().is_empty() {
            code.insert(
                "coding".into(),
                json!([coding(GTIN_SYSTEM, m.gtin.trim(), None)]),
            );
        }
        let text = if m.strength_text.trim().is_empty()
            || fold(&m.name).contains(&fold(&m.strength_text))
        {
            m.name.clone()
        } else {
            format!("{} {}", m.name, m.strength_text.trim())
        };
        code.insert("text".into(), json!(text));
        let mut med = Map::new();
        med.insert("resourceType".into(), json!("Medication"));
        med.insert("id".into(), json!(mid));
        med.insert(
            "meta".into(),
            json!({ "profile": [format!("{IPS}/Medication-uv-ips")] }),
        );
        med.insert("code".into(), Value::Object(code));
        if !m.form_text.is_empty() {
            med.insert("form".into(), json!({ "text": m.form_text }));
        }
        if !m.ingredients.is_empty() {
            let ing: Vec<Value> = m
                .ingredients
                .iter()
                .enumerate()
                .map(|(k, name)| {
                    let mut o = Map::new();
                    o.insert("itemCodeableConcept".into(), json!({ "text": name }));
                    o.insert("isActive".into(), json!(true));
                    if let (0, Some(mg)) = (k, m.strength_mg) {
                        o.insert(
                            "strength".into(),
                            json!({
                                "numerator": { "value": mg, "unit": "mg", "system": UCUM, "code": "mg" },
                                "denominator": { "value": 1, "unit": m.dose_unit, "system": UCUM, "code": "1" },
                            }),
                        );
                    }
                    Value::Object(o)
                })
                .collect();
            med.insert("ingredient".into(), Value::Array(ing));
        }
        resources.push(entry(&mid, Value::Object(med)));

        // Dosage.
        let mut repeat = Map::new();
        let mut as_needed = false;
        let mut sched_text = String::new();
        match &m.schedule {
            ScheduleInput::Unspecified => {}
            ScheduleInput::Daily { times } => {
                repeat.insert("frequency".into(), json!(times.len().max(1)));
                repeat.insert("period".into(), json!(1));
                repeat.insert("periodUnit".into(), json!("d"));
                if !times.is_empty() {
                    repeat.insert("timeOfDay".into(), json!(times));
                }
                sched_text = format!("{}x/d", times.len().max(1));
            }
            ScheduleInput::Weekly { weekdays, times } => {
                repeat.insert("frequency".into(), json!(times.len().max(1)));
                repeat.insert("period".into(), json!(1));
                repeat.insert("periodUnit".into(), json!("d"));
                let days: Vec<&str> = weekdays
                    .iter()
                    .filter_map(|d| {
                        ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
                            .get((*d as usize).checked_sub(1)?)
                            .copied()
                    })
                    .collect();
                repeat.insert("dayOfWeek".into(), json!(days));
                if !times.is_empty() {
                    repeat.insert("timeOfDay".into(), json!(times));
                }
                sched_text = days.join(", ");
            }
            ScheduleInput::EveryHours(h) => {
                repeat.insert("frequency".into(), json!(1));
                repeat.insert("period".into(), json!(*h.max(&1)));
                repeat.insert("periodUnit".into(), json!("h"));
                sched_text = format!("/{h} h");
            }
            ScheduleInput::AsNeeded => as_needed = true,
        }
        let mut dosage = Map::new();
        let mut line = format!("{} {}", fmt_num(m.dose), m.dose_unit);
        if as_needed {
            line.push_str(" (PRN)");
        } else if !sched_text.is_empty() {
            line.push_str(&format!(" {sched_text}"));
        }
        if !m.instructions.trim().is_empty() {
            line.push_str(&format!(". {}", m.instructions.trim()));
        }
        dosage.insert("text".into(), json!(line));
        if !repeat.is_empty() {
            dosage.insert("timing".into(), json!({ "repeat": Value::Object(repeat) }));
        }
        if as_needed {
            dosage.insert("asNeededBoolean".into(), json!(true));
        }
        if m.dose > 0.0 {
            dosage.insert(
                "doseAndRate".into(),
                json!([{ "doseQuantity": { "value": m.dose, "unit": m.dose_unit } }]),
            );
        }
        let mut st = Map::new();
        st.insert("resourceType".into(), json!("MedicationStatement"));
        st.insert("id".into(), json!(sid));
        st.insert(
            "meta".into(),
            json!({ "profile": [format!("{IPS}/MedicationStatement-uv-ips")] }),
        );
        st.insert("status".into(), json!("active"));
        st.insert("medicationReference".into(), uuid_ref(&mid));
        st.insert("subject".into(), patient_ref.clone());
        if let Some(s) = m.start {
            let mut p = Map::new();
            p.insert("start".into(), json!(s.format("%Y-%m-%d").to_string()));
            if let Some(e) = m.end {
                p.insert("end".into(), json!(e.format("%Y-%m-%d").to_string()));
            }
            st.insert("effectivePeriod".into(), Value::Object(p));
        }
        st.insert("dateAsserted".into(), json!(created));
        st.insert("dosage".into(), json!([Value::Object(dosage)]));
        resources.push(entry(&sid, Value::Object(st)));
    }

    // Observations ---------------------------------------------------------
    for (i, o) in input.observations.iter().enumerate() {
        let rid = id(&format!("observation:{i}"));
        vitals_refs.push(rid.clone());
        let (profile, loinc, display, unit, ucum) = match o.kind {
            ObsKind::Weight => (
                "http://hl7.org/fhir/StructureDefinition/bodyweight",
                LOINC_WEIGHT,
                "Body weight",
                "kg",
                "kg",
            ),
            ObsKind::Height => (
                "http://hl7.org/fhir/StructureDefinition/bodyheight",
                LOINC_HEIGHT,
                "Body height",
                "cm",
                "cm",
            ),
        };
        resources.push(entry(
            &rid,
            json!({
                "resourceType": "Observation",
                "id": rid,
                "meta": { "profile": [profile] },
                "status": "final",
                "category": [{ "coding": [coding("http://terminology.hl7.org/CodeSystem/observation-category", "vital-signs", Some("Vital Signs"))] }],
                "code": { "coding": [coding(LOINC, loinc, Some(display))], "text": display },
                "subject": patient_ref,
                "effectiveDateTime": iso(o.at, off),
                "valueQuantity": { "value": round2(o.value), "unit": unit, "system": UCUM, "code": ucum },
            }),
        ));
    }

    // Immunizations --------------------------------------------------------
    for (i, v) in input.immunizations.iter().enumerate() {
        let rid = id(&format!("immunization:{i}"));
        immunization_refs.push(rid.clone());
        let mut code = Map::new();
        if let Some((sys, c)) = &v.coding {
            code.insert("coding".into(), json!([coding(sys, c, None)]));
        }
        code.insert("text".into(), json!(v.vaccine));
        let mut im = Map::new();
        im.insert("resourceType".into(), json!("Immunization"));
        im.insert("id".into(), json!(rid));
        im.insert(
            "meta".into(),
            json!({ "profile": [format!("{IPS}/Immunization-uv-ips")] }),
        );
        im.insert("status".into(), json!("completed"));
        im.insert("vaccineCode".into(), Value::Object(code));
        im.insert("patient".into(), patient_ref.clone());
        match v.date {
            Some(d) => im.insert(
                "occurrenceDateTime".into(),
                json!(d.format("%Y-%m-%d").to_string()),
            ),
            None => im.insert("occurrenceString".into(), json!("unknown")),
        };
        if !v.lot.trim().is_empty() {
            im.insert("lotNumber".into(), json!(v.lot.trim()));
        }
        resources.push(entry(&rid, Value::Object(im)));
    }

    // Composition ----------------------------------------------------------
    let lang = input.lang;
    let section = |title: &str,
                   loinc: &str,
                   display: &str,
                   refs: &[String],
                   lines: Vec<String>,
                   empty_text: &str| {
        let mut s = Map::new();
        s.insert("title".into(), json!(title));
        s.insert(
            "code".into(),
            json!({ "coding": [coding(LOINC, loinc, Some(display))] }),
        );
        s.insert("text".into(), narrative(&ul(&lines)));
        if refs.is_empty() {
            s.insert(
                "emptyReason".into(),
                json!({ "coding": [coding("http://terminology.hl7.org/CodeSystem/list-empty-reason", "unavailable", Some(empty_text))] }),
            );
        } else {
            s.insert(
                "entry".into(),
                Value::Array(refs.iter().map(|r| uuid_ref(r)).collect()),
            );
        }
        Value::Object(s)
    };
    let mut sections = vec![
        section(
            "Medication Summary",
            "10160-0",
            "History of Medication use Narrative",
            &medication_refs,
            input
                .medications
                .iter()
                .map(|m| format!("{} ({})", m.name, m.instructions_or_dose()))
                .collect(),
            "No information about medications",
        ),
        section(
            "Allergies and Intolerances",
            "48765-2",
            "Allergies and adverse reactions Document",
            &allergy_refs,
            input.allergies.clone(),
            "No information about allergies",
        ),
        section(
            "Active Problems",
            "11450-4",
            "Problem list - Reported",
            &condition_refs,
            input.conditions.iter().map(|c| c.text.clone()).collect(),
            "No information about problems",
        ),
    ];
    if !immunization_refs.is_empty() {
        sections.push(section(
            "Immunizations",
            "11369-6",
            "History of Immunization note",
            &immunization_refs,
            input
                .immunizations
                .iter()
                .map(|v| match v.date {
                    Some(d) => format!("{} ({})", v.vaccine, d.format("%Y-%m-%d")),
                    None => v.vaccine.clone(),
                })
                .collect(),
            "",
        ));
    }
    if !vitals_refs.is_empty() {
        sections.push(section(
            "Vital Signs",
            "8716-3",
            "Vital signs",
            &vitals_refs,
            input
                .observations
                .iter()
                .map(|o| match o.kind {
                    ObsKind::Weight => format!("Body weight: {} kg", fmt_num(o.value)),
                    ObsKind::Height => format!("Body height: {} cm", fmt_num(o.value)),
                })
                .collect(),
            "",
        ));
    }
    let title = format!(
        "{} - {}",
        t(lang, "health.doc_title"),
        input.created.date().format("%Y-%m-%d")
    );
    let composition = json!({
        "resourceType": "Composition",
        "id": composition_id,
        "meta": { "profile": [format!("{IPS}/Composition-uv-ips")] },
        "status": "final",
        "type": { "coding": [coding(LOINC, "60591-5", Some("Patient summary Document"))] },
        "subject": patient_ref,
        "date": created,
        "author": [uuid_ref(&device_id)],
        "title": title,
        "confidentiality": "R",
        "section": sections,
    });
    let device = json!({
        "resourceType": "Device",
        "id": device_id,
        "deviceName": [{ "name": "PocketPharma", "type": "user-friendly-name" }],
        "type": { "text": "Personal medicine cabinet app (self-reported data)" },
    });

    entries.push(entry(&composition_id, composition));
    entries.push(entry(&patient_id, patient_res));
    entries.extend(resources);
    entries.push(entry(&device_id, device));

    json!({
        "resourceType": "Bundle",
        "id": bundle_id,
        "meta": { "profile": [format!("{IPS}/Bundle-uv-ips")] },
        "identifier": { "system": "urn:ietf:rfc:3986", "value": format!("urn:uuid:{}", id("bundle")) },
        "type": "document",
        "timestamp": created,
        "entry": entries,
    })
}

impl MedicationInput {
    fn instructions_or_dose(&self) -> String {
        format!("{} {}", fmt_num(self.dose), self.dose_unit)
    }
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn fmt_num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

// ======================================================================
// Import
// ======================================================================

/// What a FHIR source holds, ready to be shown to the user. Nothing in it has
/// been merged anywhere yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FhirPreview {
    pub patient: Option<PatientPreview>,
    pub allergies: Vec<AllergyPreview>,
    pub conditions: Vec<ConditionPreview>,
    pub medications: Vec<MedicationPreview>,
    pub weights: Vec<ObservationPreview>,
    pub heights: Vec<ObservationPreview>,
    pub immunizations: Vec<ImmunizationPreview>,
    /// Resources read but not usable here (other types, entered-in-error...).
    pub ignored: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatientPreview {
    pub name: String,
    pub birth_date: Option<NaiveDate>,
    pub gender: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AllergyPreview {
    pub label: String,
    /// Not resolved / inactive / refuted items are shown unticked.
    pub active: bool,
    pub criticality: Option<String>,
    pub reactions: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConditionPreview {
    pub label: String,
    pub active: bool,
    pub onset: Option<NaiveDate>,
    /// Matching declared-condition id (`Person.conditions`), when recognised.
    pub kb_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MedicationPreview {
    pub name: String,
    pub dosage: String,
    pub ingredients: Vec<String>,
    pub strength: String,
    pub gtin: String,
    pub form: String,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    /// Only active / intended / on-hold statements are ticked by default.
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObservationPreview {
    /// kg for weights, cm for heights.
    pub value: f64,
    pub at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImmunizationPreview {
    pub vaccine: String,
    pub date: Option<NaiveDate>,
    pub lot: String,
    pub completed: bool,
}

impl FhirPreview {
    pub fn is_empty(&self) -> bool {
        self.allergies.is_empty()
            && self.conditions.is_empty()
            && self.medications.is_empty()
            && self.weights.is_empty()
            && self.heights.is_empty()
            && self.immunizations.is_empty()
    }
    pub fn item_count(&self) -> usize {
        self.allergies.len()
            + self.conditions.len()
            + self.medications.len()
            + self.weights.len()
            + self.heights.len()
            + self.immunizations.len()
    }
    /// Append what `other` holds (de-duplicating identical items).
    pub fn merge(&mut self, other: FhirPreview) {
        if self.patient.is_none() {
            self.patient = other.patient;
        }
        fn extend_unique<T: PartialEq>(into: &mut Vec<T>, from: Vec<T>) {
            for x in from {
                if !into.contains(&x) {
                    into.push(x);
                }
            }
        }
        extend_unique(&mut self.allergies, other.allergies);
        extend_unique(&mut self.conditions, other.conditions);
        extend_unique(&mut self.medications, other.medications);
        extend_unique(&mut self.weights, other.weights);
        extend_unique(&mut self.heights, other.heights);
        extend_unique(&mut self.immunizations, other.immunizations);
        self.ignored += other.ignored;
    }
}

/// A timestamped number from a platform health store (Health Connect, HealthKit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub at: NaiveDateTime,
    pub value: f64,
}

/// Preview from plain body measurements: weights in kg, heights in cm.
pub fn preview_from_samples(weights_kg: &[Sample], heights_cm: &[Sample]) -> FhirPreview {
    let conv = |s: &[Sample], lo: f64, hi: f64| {
        let mut v: Vec<ObservationPreview> = s
            .iter()
            .filter(|s| s.value.is_finite() && s.value > lo && s.value < hi)
            .map(|s| ObservationPreview {
                value: round2(s.value),
                at: Some(s.at),
            })
            .collect();
        v.sort_by_key(|o| std::cmp::Reverse(o.at));
        v
    };
    FhirPreview {
        weights: conv(weights_kg, 0.0, 700.0),
        heights: conv(heights_cm, 20.0, 280.0),
        ..Default::default()
    }
}

/// Parse FHIR JSON text: a `Bundle`, one resource, or a JSON array of resources.
pub fn parse_fhir(json: &str) -> Result<FhirPreview, crate::Error> {
    let v: Value = serde_json::from_str(json.trim_start_matches('\u{feff}'))?;
    let mut resources: Vec<(Option<&str>, &Value)> = vec![];
    collect_resources(&v, None, &mut resources, 0);
    if resources.is_empty() {
        return Err(crate::Error::Format);
    }
    Ok(preview_from_resources(resources))
}

/// Parse several FHIR resources given as JSON strings (one per record), as
/// returned by Health Connect and HealthKit. Records that are not valid JSON
/// are counted as ignored.
pub fn parse_fhir_records(records: &[String]) -> FhirPreview {
    let parsed: Vec<Value> = records
        .iter()
        .filter_map(|r| serde_json::from_str(r).ok())
        .collect();
    let mut preview = preview_from_resources(parsed.iter().map(|r| (None, r)).collect());
    preview.ignored += records.len() - parsed.len();
    preview
}

fn collect_resources<'a>(
    v: &'a Value,
    full_url: Option<&'a str>,
    out: &mut Vec<(Option<&'a str>, &'a Value)>,
    depth: u8,
) {
    if depth > 3 {
        return;
    }
    match v {
        Value::Array(a) => a
            .iter()
            .for_each(|x| collect_resources(x, None, out, depth + 1)),
        Value::Object(o) => match o.get("resourceType").and_then(Value::as_str) {
            Some("Bundle") => {
                if let Some(es) = o.get("entry").and_then(Value::as_array) {
                    for e in es {
                        if let Some(r) = e.get("resource") {
                            collect_resources(r, s(e, "fullUrl"), out, depth + 1);
                        }
                    }
                }
            }
            Some(_) => out.push((full_url, v)),
            None => {}
        },
        _ => {}
    }
}

fn s<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|x| !x.is_empty())
}

/// Best human label of a CodeableConcept: text, else first display, else first code.
fn concept_label(c: &Value) -> String {
    if let Some(t) = s(c, "text") {
        return t.trim().to_string();
    }
    for cd in c
        .get("coding")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(d) = s(cd, "display") {
            return d.trim().to_string();
        }
    }
    for cd in c
        .get("coding")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(d) = s(cd, "code") {
            return d.trim().to_string();
        }
    }
    String::new()
}

fn codings(c: &Value) -> Vec<(String, String)> {
    c.get("coding")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|cd| Some((s(cd, "system")?.to_string(), s(cd, "code")?.to_string())))
        .collect()
}

/// First code of a CodeableConcept-like status (`clinicalStatus`...).
fn status_code(v: &Value, key: &str) -> Option<String> {
    let st = v.get(key)?;
    if let Some(x) = st.as_str() {
        return Some(x.to_string()); // DSTU2 code
    }
    codings(st).into_iter().next().map(|(_, c)| c)
}

/// Parse a FHIR date / dateTime / instant, keeping the local reading.
pub fn parse_fhir_datetime(x: &str) -> Option<NaiveDateTime> {
    let x = x.trim();
    let date_part = x.get(..10).unwrap_or(x);
    let date = match date_part.len() {
        10 => NaiveDate::parse_from_str(date_part, "%Y-%m-%d").ok()?,
        7 => NaiveDate::parse_from_str(&format!("{date_part}-01"), "%Y-%m-%d").ok()?,
        4 => NaiveDate::parse_from_str(&format!("{date_part}-01-01"), "%Y-%m-%d").ok()?,
        _ => return None,
    };
    let time = x
        .get(11..19)
        .and_then(|t| chrono::NaiveTime::parse_from_str(t, "%H:%M:%S").ok())
        .or_else(|| {
            x.get(11..16)
                .and_then(|t| chrono::NaiveTime::parse_from_str(t, "%H:%M").ok())
        })
        .unwrap_or_default();
    Some(date.and_time(time))
}

fn date_of(v: &Value, keys: &[&str]) -> Option<NaiveDate> {
    keys.iter()
        .find_map(|k| s(v, k).and_then(parse_fhir_datetime))
        .map(|d| d.date())
}

fn preview_from_resources(resources: Vec<(Option<&str>, &Value)>) -> FhirPreview {
    use std::collections::HashMap;
    let mut p = FhirPreview::default();
    // Medication resources by entry fullUrl, "Medication/<id>" and "urn:uuid:<id>".
    let mut meds: HashMap<String, &Value> = HashMap::new();
    for (url, r) in &resources {
        if s(r, "resourceType") == Some("Medication") {
            if let Some(u) = url {
                meds.insert((*u).to_string(), r);
            }
            if let Some(id) = s(r, "id") {
                meds.insert(format!("Medication/{id}"), r);
                meds.insert(format!("urn:uuid:{id}"), r);
            }
        }
    }
    for (_, r) in resources {
        let ty = s(r, "resourceType").unwrap_or("");
        let status = s(r, "status").unwrap_or("");
        if status == "entered-in-error" || status == "inactive-in-error" {
            p.ignored += 1;
            continue;
        }
        match ty {
            "Patient" => {
                if p.patient.is_none() {
                    p.patient = Some(patient_preview(r));
                }
            }
            "AllergyIntolerance" => match allergy_preview(r) {
                Some(a) => p.allergies.push(a),
                None => p.ignored += 1,
            },
            "Condition" => match condition_preview(r) {
                Some(c) => p.conditions.push(c),
                None => p.ignored += 1,
            },
            "MedicationStatement"
            | "MedicationRequest"
            | "MedicationOrder"
            | "MedicationAdministration" => match medication_preview(r, &meds) {
                Some(m) => p.medications.push(m),
                None => p.ignored += 1,
            },
            "Observation" => match observation_preview(r) {
                Some((ObsKind::Weight, o)) => p.weights.push(o),
                Some((ObsKind::Height, o)) => p.heights.push(o),
                None => p.ignored += 1,
            },
            "Immunization" => match immunization_preview(r) {
                Some(i) => p.immunizations.push(i),
                None => p.ignored += 1,
            },
            // Document scaffolding: consumed through references or irrelevant.
            "Medication" | "Composition" | "Device" | "Organization" | "Practitioner"
            | "PractitionerRole" | "Provenance" => {}
            _ => p.ignored += 1,
        }
    }
    p.weights.sort_by_key(|o| std::cmp::Reverse(o.at));
    p.heights.sort_by_key(|o| std::cmp::Reverse(o.at));
    p
}

fn patient_preview(r: &Value) -> PatientPreview {
    let name = r
        .get("name")
        .and_then(Value::as_array)
        .and_then(|n| n.first())
        .map(|n| {
            if let Some(t) = s(n, "text") {
                return t.trim().to_string();
            }
            let given: Vec<&str> = n
                .get("given")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            // DSTU2 used `family` as an array.
            let family = match n.get("family") {
                Some(Value::String(f)) => f.clone(),
                Some(Value::Array(a)) => a
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" "),
                _ => String::new(),
            };
            format!("{} {}", given.join(" "), family).trim().to_string()
        })
        .unwrap_or_default();
    PatientPreview {
        name,
        birth_date: date_of(r, &["birthDate"]),
        gender: s(r, "gender").map(str::to_string),
    }
}

fn allergy_preview(r: &Value) -> Option<AllergyPreview> {
    if status_code(r, "verificationStatus").as_deref() == Some("entered-in-error") {
        return None;
    }
    // R4 `code`; DSTU2 `substance`; STU3 `code` too.
    let label = r
        .get("code")
        .or_else(|| r.get("substance"))
        .map(concept_label)
        .unwrap_or_default();
    if label.is_empty() {
        return None;
    }
    let clinical = status_code(r, "clinicalStatus").or_else(|| status_code(r, "status"));
    let verification = status_code(r, "verificationStatus");
    let active = !matches!(
        clinical.as_deref(),
        Some("inactive" | "resolved" | "refuted" | "entered-in-error")
    ) && !matches!(
        verification.as_deref(),
        Some("refuted" | "entered-in-error")
    );
    let reactions = r
        .get("reaction")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|re| {
            re.get("manifestation")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(concept_label)
        })
        .filter(|x| !x.is_empty())
        .collect();
    Some(AllergyPreview {
        label,
        active,
        criticality: s(r, "criticality").map(str::to_string),
        reactions,
    })
}

fn condition_preview(r: &Value) -> Option<ConditionPreview> {
    let code = r.get("code")?;
    let label = concept_label(code);
    if label.is_empty()
        || status_code(r, "verificationStatus").as_deref() == Some("entered-in-error")
    {
        return None;
    }
    let clinical = status_code(r, "clinicalStatus");
    let verification = status_code(r, "verificationStatus");
    let active = !matches!(
        clinical.as_deref(),
        Some("inactive" | "resolved" | "remission")
    ) && !matches!(
        verification.as_deref(),
        Some("refuted" | "entered-in-error")
    );
    Some(ConditionPreview {
        kb_id: match_condition(&label, &codings(code)),
        label,
        active,
        onset: date_of(r, &["onsetDateTime", "recordedDate", "dateRecorded"]),
    })
}

/// Match a FHIR condition to a declared-condition id: by SNOMED CT concept,
/// ICD-10 category, then by the label in any of the app's languages.
pub fn match_condition(label: &str, codes: &[(String, String)]) -> Option<String> {
    for (sys, code) in codes {
        let hit = if sys == SNOMED {
            [
                "diabetes",
                "asthma",
                "hypertension",
                "heart_failure",
                "kidney_disease",
                "liver_disease",
                "glaucoma",
                "stomach_ulcer",
                "pregnancy",
            ]
            .into_iter()
            .find(|id| condition_snomed(id) == Some(code.as_str()))
        } else if sys.contains("icd-10") || sys.contains("icd10") {
            let c = code.to_ascii_uppercase();
            let c = c.as_str();
            if c.starts_with("E10")
                || c.starts_with("E11")
                || c.starts_with("E12")
                || c.starts_with("E13")
                || c.starts_with("E14")
            {
                Some("diabetes")
            } else if c.starts_with("J45") {
                Some("asthma")
            } else if c.starts_with("I10")
                || c.starts_with("I11")
                || c.starts_with("I12")
                || c.starts_with("I13")
                || c.starts_with("I15")
            {
                Some("hypertension")
            } else if c.starts_with("I50") {
                Some("heart_failure")
            } else if c.starts_with("N18") {
                Some("kidney_disease")
            } else if c.starts_with("K25") || c.starts_with("K26") || c.starts_with("K27") {
                Some("stomach_ulcer")
            } else if c.starts_with("H40") {
                Some("glaucoma")
            } else {
                None
            }
        } else {
            None
        };
        if let Some(id) = hit {
            return Some(id.to_string());
        }
    }
    let f = fold(label);
    if f.is_empty() {
        return None;
    }
    crate::kb::kb()
        .user_conditions()
        .filter(|id| !matches!(*id, "fever_blood_stool" | "min_age"))
        .find(|id| {
            Lang::ALL.iter().any(|l| {
                let name = fold(t(*l, &format!("cond.{id}")));
                !name.is_empty() && (f == name || f.contains(&name))
            })
        })
        .map(str::to_string)
}

fn medication_preview(
    r: &Value,
    meds: &std::collections::HashMap<String, &Value>,
) -> Option<MedicationPreview> {
    // medicationCodeableConcept, or medicationReference -> Medication, or DSTU2 medicationReference.display.
    let mut name = String::new();
    let mut gtin = String::new();
    let mut ingredients: Vec<String> = vec![];
    let mut strength = String::new();
    let mut form = String::new();
    if let Some(c) = r.get("medicationCodeableConcept") {
        name = concept_label(c);
        if let Some((_, code)) = codings(c)
            .into_iter()
            .find(|(sys, _)| sys == GTIN_SYSTEM || sys.to_ascii_lowercase().contains("gtin"))
        {
            gtin = code;
        }
    }
    let mut apply_medication = |m: &Value| {
        if let Some(c) = m.get("code") {
            if name.is_empty() {
                name = concept_label(c);
            }
            if let Some((_, code)) = codings(c)
                .into_iter()
                .find(|(sys, _)| sys == GTIN_SYSTEM || sys.to_ascii_lowercase().contains("gtin"))
            {
                gtin = code;
            }
        }
        if let Some(f) = m.get("form") {
            form = concept_label(f);
        }
        for ing in m
            .get("ingredient")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let label = ing
                .get("itemCodeableConcept")
                .map(concept_label)
                .or_else(|| {
                    ing.get("itemReference")
                        .and_then(|x| s(x, "display"))
                        .map(str::to_string)
                })
                .unwrap_or_default();
            if label.is_empty() {
                continue;
            }
            if strength.is_empty() {
                if let Some(n) = ing.pointer("/strength/numerator") {
                    let v = n.get("value").and_then(Value::as_f64);
                    let u = s(n, "unit").or_else(|| s(n, "code")).unwrap_or("");
                    if let Some(v) = v {
                        strength = format!("{} {u}", fmt_num(v)).trim().to_string();
                    }
                }
            }
            ingredients.push(label.to_lowercase());
        }
    };
    if let Some(reference) = r.get("medicationReference") {
        if let Some(m) = s(reference, "reference").and_then(|x| meds.get(x)) {
            apply_medication(m);
        } else if name.is_empty() {
            name = s(reference, "display").unwrap_or("").to_string();
        }
    }
    if name.is_empty() {
        return None;
    }
    let dosage_node = r
        .get("dosage")
        .or_else(|| r.get("dosageInstruction"))
        .and_then(Value::as_array)
        .and_then(|a| a.first());
    let dosage = dosage_node
        .map(|d| {
            s(d, "text").map(str::to_string).unwrap_or_else(|| {
                d.pointer("/doseAndRate/0/doseQuantity")
                    .and_then(|q| {
                        Some(format!(
                            "{} {}",
                            fmt_num(q.get("value")?.as_f64()?),
                            s(q, "unit").unwrap_or("")
                        ))
                    })
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            })
        })
        .unwrap_or_default();
    let status = s(r, "status").unwrap_or("active");
    let active = matches!(status, "active" | "intended" | "on-hold" | "unknown");
    let (start, end) = if let Some(per) = r.get("effectivePeriod") {
        (date_of(per, &["start"]), date_of(per, &["end"]))
    } else {
        (
            date_of(r, &["effectiveDateTime", "authoredOn", "dateWritten"]),
            None,
        )
    };
    Some(MedicationPreview {
        name,
        dosage,
        ingredients,
        strength,
        gtin,
        form,
        start,
        end,
        active,
    })
}

fn observation_preview(r: &Value) -> Option<(ObsKind, ObservationPreview)> {
    let code = r.get("code")?;
    let is = |loincs: &[&str]| {
        codings(code)
            .iter()
            .any(|(sys, c)| sys == LOINC && loincs.contains(&c.as_str()))
    };
    let kind = if is(&[LOINC_WEIGHT, "3141-9"]) {
        ObsKind::Weight
    } else if is(&[LOINC_HEIGHT, "8306-3", "3137-7"]) {
        ObsKind::Height
    } else {
        return None;
    };
    let q = r.get("valueQuantity")?;
    let value = q.get("value")?.as_f64()?;
    let unit = s(q, "code").or_else(|| s(q, "unit")).unwrap_or("");
    let converted = match (kind, unit.to_ascii_lowercase().as_str()) {
        (ObsKind::Weight, "kg" | "") => value,
        (ObsKind::Weight, "g") => value / 1000.0,
        (ObsKind::Weight, "[lb_av]" | "lb" | "lbs" | "[lb]") => value * 0.453_592_37,
        (ObsKind::Weight, "[oz_av]" | "oz") => value * 0.028_349_523,
        (ObsKind::Height, "cm" | "") => value,
        (ObsKind::Height, "m") => value * 100.0,
        (ObsKind::Height, "mm") => value / 10.0,
        (ObsKind::Height, "[in_i]" | "in" | "[in_us]") => value * 2.54,
        _ => return None,
    };
    let ok = match kind {
        ObsKind::Weight => converted > 0.0 && converted < 700.0,
        ObsKind::Height => converted > 20.0 && converted < 280.0,
    };
    if !ok {
        return None;
    }
    let at = s(r, "effectiveDateTime")
        .or_else(|| s(r, "issued"))
        .or_else(|| r.pointer("/effectivePeriod/start").and_then(Value::as_str))
        .and_then(parse_fhir_datetime);
    Some((
        kind,
        ObservationPreview {
            value: round2(converted),
            at,
        },
    ))
}

fn immunization_preview(r: &Value) -> Option<ImmunizationPreview> {
    let vaccine = r.get("vaccineCode").map(concept_label).unwrap_or_default();
    if vaccine.is_empty() {
        return None;
    }
    Some(ImmunizationPreview {
        vaccine,
        date: date_of(r, &["occurrenceDateTime", "date"]),
        lot: s(r, "lotNumber").unwrap_or("").to_string(),
        completed: matches!(s(r, "status"), Some("completed") | None),
    })
}

// ======================================================================
// Merge
// ======================================================================

/// Which preview items the user ticked (same order and length as the preview).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub allergies: Vec<bool>,
    pub conditions: Vec<bool>,
    pub medications: Vec<bool>,
    pub weights: Vec<bool>,
    pub heights: Vec<bool>,
    pub immunizations: Vec<bool>,
}

impl Selection {
    /// Sensible defaults: active items, and only the latest weight and height.
    pub fn defaults(p: &FhirPreview) -> Self {
        Selection {
            allergies: p.allergies.iter().map(|a| a.active).collect(),
            conditions: p.conditions.iter().map(|c| c.active).collect(),
            medications: p.medications.iter().map(|m| m.active).collect(),
            weights: (0..p.weights.len()).map(|i| i == 0).collect(),
            heights: (0..p.heights.len()).map(|i| i == 0).collect(),
            immunizations: p.immunizations.iter().map(|i| i.completed).collect(),
        }
    }
    pub fn count(&self) -> usize {
        [
            &self.allergies,
            &self.conditions,
            &self.medications,
            &self.weights,
            &self.heights,
            &self.immunizations,
        ]
        .iter()
        .map(|v| v.iter().filter(|b| **b).count())
        .sum()
    }
}

/// What [`apply_to_person`] did, plus the selected data that `Person` has no
/// structured field for yet (the integrator wires those to new fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplyReport {
    pub allergies_added: usize,
    pub conditions_added: usize,
    /// Number of lines appended to the medical notes.
    pub notes_added: usize,
    pub weight_updated: bool,
    /// Selected weights, newest first (recorded in the dated weight history).
    pub weights: Vec<ObservationPreview>,
    /// Selected heights, newest first (the latest becomes `height_cm`).
    pub heights: Vec<ObservationPreview>,
    pub medications: Vec<MedicationPreview>,
    pub immunizations: Vec<ImmunizationPreview>,
    /// Dated immunisations added to the vaccination list.
    pub vaccinations_added: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct ApplyOptions {
    pub lang: Lang,
    /// Keep medications, vaccines and height that have no structured field in
    /// `Person` as lines in the medical notes (readable on the emergency
    /// card). Set to false once the integrator stores them in real fields.
    pub notes_for_unmapped: bool,
    /// Date given to imported weights that carry no date (usually today).
    pub today: Option<NaiveDate>,
}

/// Add `incoming` allergies to `existing` (lower-case, no duplicates).
/// Returns how many were new.
pub fn merge_allergies(existing: &mut Vec<String>, incoming: &[&str]) -> usize {
    let mut added = 0;
    for a in incoming {
        let a = a.trim().to_lowercase();
        if a.is_empty() || existing.iter().any(|e| fold(e) == fold(&a)) {
            continue;
        }
        existing.push(a);
        added += 1;
    }
    added
}

/// Add declared-condition ids (no duplicates). Returns how many were new.
pub fn merge_condition_ids(existing: &mut Vec<String>, incoming: &[&str]) -> usize {
    let mut added = 0;
    for c in incoming {
        if !existing.iter().any(|e| e == c) {
            existing.push((*c).to_string());
            added += 1;
        }
    }
    added
}

/// Append a line to free text unless an identical line is already there.
pub fn append_note_line(notes: &mut String, line: &str) -> bool {
    let line = line.trim();
    if line.is_empty() || notes.lines().any(|l| l.trim() == line) {
        return false;
    }
    if !notes.trim().is_empty() && !notes.ends_with('\n') {
        notes.push('\n');
    }
    notes.push_str(line);
    true
}

/// Latest value of a dated list (undated entries lose against dated ones).
pub fn latest(values: &[ObservationPreview]) -> Option<&ObservationPreview> {
    values.iter().max_by_key(|o| o.at)
}

/// Merge the selected items of `preview` into `person`.
pub fn apply_to_person(
    person: &mut Person,
    preview: &FhirPreview,
    sel: &Selection,
    opts: ApplyOptions,
) -> ApplyReport {
    let pick = |flags: &[bool], i: usize| flags.get(i).copied().unwrap_or(false);
    let mut report = ApplyReport::default();
    let lang = opts.lang;

    let allergies: Vec<&str> = preview
        .allergies
        .iter()
        .enumerate()
        .filter(|(i, _)| pick(&sel.allergies, *i))
        .map(|(_, a)| a.label.as_str())
        .collect();
    report.allergies_added = merge_allergies(&mut person.allergies, &allergies);

    let mut ids: Vec<&str> = vec![];
    for (i, c) in preview.conditions.iter().enumerate() {
        if !pick(&sel.conditions, i) {
            continue;
        }
        match c.kb_id.as_deref() {
            Some(id) => ids.push(id),
            None => {
                let line = tf(lang, "health.note_condition", &[("name", &c.label)]);
                if append_note_line(&mut person.medical_notes, &line) {
                    report.notes_added += 1;
                }
            }
        }
    }
    report.conditions_added = merge_condition_ids(&mut person.conditions, &ids);

    report.weights = preview
        .weights
        .iter()
        .enumerate()
        .filter(|(i, _)| pick(&sel.weights, *i))
        .map(|(_, o)| o.clone())
        .collect();
    let before = person.weight_kg;
    for w in &report.weights {
        match w.at {
            Some(at) => {
                person.record_weight(at.date(), w.value);
            }
            None => {
                if let Some(d) = opts.today {
                    person.record_weight(d, w.value);
                }
            }
        }
    }
    report.weight_updated = person.weight_kg != before;
    report.heights = preview
        .heights
        .iter()
        .enumerate()
        .filter(|(i, _)| pick(&sel.heights, *i))
        .map(|(_, o)| o.clone())
        .collect();
    report.medications = preview
        .medications
        .iter()
        .enumerate()
        .filter(|(i, _)| pick(&sel.medications, *i))
        .map(|(_, m)| m.clone())
        .collect();
    report.immunizations = preview
        .immunizations
        .iter()
        .enumerate()
        .filter(|(i, _)| pick(&sel.immunizations, *i))
        .map(|(_, v)| v.clone())
        .collect();

    if let Some(h) = latest(&report.heights) {
        person.height_cm = Some(h.value);
    }
    for v in &report.immunizations {
        let Some(date) = v.date else { continue };
        let dup = person
            .vaccinations
            .iter()
            .any(|x| x.date == date && fold(&x.name) == fold(&v.vaccine));
        if !dup {
            person.vaccinations.push(crate::model::Vaccination {
                id: crate::model::new_id(),
                name: v.vaccine.clone(),
                date,
                note: v.lot.clone(),
            });
            report.vaccinations_added += 1;
        }
    }
    if opts.notes_for_unmapped {
        let mut lines: Vec<String> = vec![];
        for m in &report.medications {
            let detail = [m.strength.as_str(), m.dosage.as_str()]
                .iter()
                .filter(|x| !x.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(", ");
            let name = if detail.is_empty() {
                m.name.clone()
            } else {
                format!("{} ({detail})", m.name)
            };
            lines.push(tf(lang, "health.note_medication", &[("name", &name)]));
        }
        // Undated vaccines cannot go in the vaccination list.
        for v in report.immunizations.iter().filter(|v| v.date.is_none()) {
            lines.push(tf(lang, "health.note_vaccine", &[("name", &v.vaccine)]));
        }
        for l in lines {
            if append_note_line(&mut person.medical_notes, &l) {
                report.notes_added += 1;
            }
        }
    }
    report
}

/// Distinct years present in a preview (used by UIs to summarise history).
pub fn history_years(obs: &[ObservationPreview]) -> BTreeSet<i32> {
    obs.iter().filter_map(|o| o.at.map(|d| d.year())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ProfileKind, Regimen};
    use chrono::NaiveTime;

    const IPS_FIXTURE: &str = include_str!("../tests/fixtures/ips-patient-summary.json");
    const HC_ALLERGY: &str = include_str!("../tests/fixtures/health-connect-allergy.json");
    const APPLE_DSTU2_ALLERGY: &str = include_str!("../tests/fixtures/apple-dstu2-allergy.json");

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    fn sample_vault() -> (Vault, String) {
        let now = dt("2026-03-14 09:30:00");
        let mut v = Vault::new(ProfileKind::Personal, "Marie Dupont", Lang::En, now);
        let pid = v.people[0].id.clone();
        {
            let p = &mut v.people[0];
            p.name = "Marie Dupont".into();
            p.birth_date = NaiveDate::from_ymd_opt(1984, 5, 17);
            p.weight_kg = Some(62.4);
            p.allergies = vec!["penicillin".into(), "peanuts".into()];
            p.conditions = vec!["asthma".into(), "pregnancy".into()];
        }
        let mut item = crate::model::StockItem::new("Dafalgan 500 mg", now);
        item.ingredients = vec!["paracetamol".into()];
        item.strength = "500 mg".into();
        item.strength_mg = Some(500.0);
        item.gtin = "05413437000012".into();
        let item_id = item.id.clone();
        v.pharmacy.items.push(item);
        v.regimens.push(Regimen {
            id: new_id(),
            person_id: pid.clone(),
            item_id: Some(item_id),
            medicine_name: "Dafalgan 500 mg".into(),
            dose: 2.0,
            frequency: Frequency::Daily {
                times: vec![
                    NaiveTime::from_hms_opt(8, 0, 0).unwrap(),
                    NaiveTime::from_hms_opt(20, 0, 0).unwrap(),
                ],
            },
            start: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            end: None,
            instructions: "with food".into(),
            prescribed_by: String::new(),
            active: true,
        });
        // An ended regimen must not be exported.
        v.regimens.push(Regimen {
            id: new_id(),
            person_id: pid.clone(),
            item_id: None,
            medicine_name: "Old course".into(),
            dose: 1.0,
            frequency: Frequency::AsNeeded {
                min_interval_hours: 6,
                max_per_day: 3,
            },
            start: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2025, 1, 10),
            instructions: String::new(),
            prescribed_by: String::new(),
            active: true,
        });
        (v, pid)
    }

    fn resources_of<'a>(b: &'a Value, ty: &str) -> Vec<&'a Value> {
        b["entry"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| &e["resource"])
            .filter(|r| r["resourceType"] == ty)
            .collect()
    }

    #[test]
    fn export_is_a_well_formed_ips_document() {
        let (v, pid) = sample_vault();
        let now = dt("2026-03-14 09:30:00");
        let input = input_from_vault(&v, &pid, now, 60).unwrap();
        let b = build_ips_bundle(&input, "11111111-2222-4333-8444-555555555555");

        assert_eq!(b["resourceType"], "Bundle");
        assert_eq!(b["type"], "document");
        assert_eq!(b["timestamp"], "2026-03-14T09:30:00+01:00");
        // IPS: Composition first, then the Patient.
        let e = b["entry"].as_array().unwrap();
        assert_eq!(e[0]["resource"]["resourceType"], "Composition");
        assert_eq!(e[1]["resource"]["resourceType"], "Patient");
        let comp = &e[0]["resource"];
        assert_eq!(comp["type"]["coding"][0]["code"], "60591-5");
        assert_eq!(comp["status"], "final");
        let codes: Vec<&str> = comp["section"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["code"]["coding"][0]["code"].as_str().unwrap())
            .collect();
        assert_eq!(codes, ["10160-0", "48765-2", "11450-4", "8716-3"]);
        // Every reference resolves to an entry of the bundle.
        let urls: BTreeSet<String> = e
            .iter()
            .map(|x| x["fullUrl"].as_str().unwrap().to_string())
            .collect();
        let text = b.to_string();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"reference\":\"") {
            rest = &rest[i + 13..];
            let end = rest.find('"').unwrap();
            assert!(urls.contains(&rest[..end]), "dangling {}", &rest[..end]);
        }

        // Patient.
        let p = &e[1]["resource"];
        assert_eq!(p["birthDate"], "1984-05-17");
        assert_eq!(p["name"][0]["family"], "Dupont");
        assert_eq!(p["name"][0]["given"][0], "Marie");
        assert_eq!(p["gender"], "unknown");
        // The local person id never leaves the device.
        assert!(!text.contains(&pid));

        // Allergies and conditions.
        let al = resources_of(&b, "AllergyIntolerance");
        assert_eq!(al.len(), 2);
        assert_eq!(al[0]["code"]["text"], "penicillin");
        let co = resources_of(&b, "Condition");
        assert_eq!(co[0]["code"]["coding"][0]["code"], "195967001");
        assert_eq!(co[0]["code"]["text"], "Asthma");

        // One active regimen -> MedicationStatement + Medication.
        let ms = resources_of(&b, "MedicationStatement");
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0]["status"], "active");
        assert_eq!(ms[0]["dosage"][0]["timing"]["repeat"]["frequency"], 2);
        assert_eq!(
            ms[0]["dosage"][0]["timing"]["repeat"]["timeOfDay"][1],
            "20:00:00"
        );
        assert_eq!(
            ms[0]["dosage"][0]["doseAndRate"][0]["doseQuantity"]["value"],
            2.0
        );
        assert_eq!(ms[0]["effectivePeriod"]["start"], "2026-03-01");
        let md = resources_of(&b, "Medication");
        assert_eq!(md.len(), 1);
        assert_eq!(md[0]["code"]["coding"][0]["system"], GTIN_SYSTEM);
        assert_eq!(md[0]["code"]["coding"][0]["code"], "05413437000012");
        assert_eq!(
            md[0]["ingredient"][0]["itemCodeableConcept"]["text"],
            "paracetamol"
        );
        assert_eq!(
            md[0]["ingredient"][0]["strength"]["numerator"]["value"],
            500.0
        );
        assert_eq!(
            md[0]["ingredient"][0]["strength"]["numerator"]["code"],
            "mg"
        );

        // Weight observation.
        let ob = resources_of(&b, "Observation");
        assert_eq!(ob.len(), 1);
        assert_eq!(ob[0]["code"]["coding"][0]["code"], LOINC_WEIGHT);
        assert_eq!(ob[0]["valueQuantity"]["value"], 62.4);
        assert_eq!(ob[0]["valueQuantity"]["code"], "kg");
        // No vaccinations known: no Immunization section.
        assert!(resources_of(&b, "Immunization").is_empty());
    }

    #[test]
    fn export_is_deterministic_and_handles_an_empty_record() {
        let now = dt("2026-03-14 09:30:00");
        let input = ExportInput {
            patient: PatientInput {
                key: "x".into(),
                name: "Single".into(),
                ..Default::default()
            },
            allergies: vec![],
            conditions: vec![],
            medications: vec![],
            observations: vec![],
            immunizations: vec![],
            lang: Lang::Fr,
            created: now,
            utc_offset_minutes: -330,
        };
        let a = build_ips_bundle(&input, "id");
        assert_eq!(a, build_ips_bundle(&input, "id"));
        assert_eq!(a["timestamp"], "2026-03-14T09:30:00-05:30");
        // Required IPS sections are present with an empty reason.
        let sections = a["entry"][0]["resource"]["section"].as_array().unwrap();
        assert_eq!(sections.len(), 3);
        assert!(sections.iter().all(|s| s.get("emptyReason").is_some()));
        // Importing our own output works and yields nothing to merge.
        let back = parse_fhir(&a.to_string()).unwrap();
        assert!(back.is_empty());
        assert_eq!(back.patient.unwrap().name, "Single");
    }

    #[test]
    fn export_extension_points_take_plain_values() {
        let (v, pid) = sample_vault();
        let now = dt("2026-03-14 09:30:00");
        let mut input = input_from_vault(&v, &pid, now, 0).unwrap();
        input.patient.gender = Some("female".into());
        input.observations.push(ObservationInput {
            kind: ObsKind::Height,
            value: 168.0,
            at: dt("2025-06-01 10:00:00"),
        });
        input.observations.push(ObservationInput {
            kind: ObsKind::Weight,
            value: 60.0,
            at: dt("2025-06-01 10:00:00"),
        });
        input.immunizations.push(ImmunizationInput {
            vaccine: "Influenza".into(),
            coding: Some(("http://hl7.org/fhir/sid/cvx".into(), "141".into())),
            date: NaiveDate::from_ymd_opt(2025, 10, 3),
            lot: "AB12".into(),
        });
        let b = build_ips_bundle(&input, "seed");
        assert_eq!(resources_of(&b, "Patient")[0]["gender"], "female");
        assert_eq!(resources_of(&b, "Observation").len(), 3);
        let im = resources_of(&b, "Immunization");
        assert_eq!(im[0]["occurrenceDateTime"], "2025-10-03");
        assert_eq!(im[0]["status"], "completed");
        let back = parse_fhir(&b.to_string()).unwrap();
        assert_eq!(back.heights[0].value, 168.0);
        assert_eq!(back.weights.len(), 2);
        // Newest weight first.
        assert_eq!(back.weights[0].value, 62.4);
        assert_eq!(back.immunizations[0].vaccine, "Influenza");
    }

    #[test]
    fn round_trip_through_person() {
        let (v, pid) = sample_vault();
        let now = dt("2026-03-14 09:30:00");
        let json = export_person(&v, &pid, now, 60).unwrap();
        let preview = parse_fhir(&json).unwrap();
        assert_eq!(preview.allergies.len(), 2);
        assert_eq!(preview.conditions.len(), 2);
        assert_eq!(preview.conditions[0].kb_id.as_deref(), Some("asthma"));
        assert_eq!(preview.medications.len(), 1);
        let m = &preview.medications[0];
        assert_eq!(m.gtin, "05413437000012");
        assert_eq!(m.ingredients, ["paracetamol"]);
        assert_eq!(m.strength, "500 mg");
        assert!(m.active);
        // Composition, Device and Medication are scaffolding, not ignored data.
        assert_eq!(preview.ignored, 0);

        let mut other = Person::default();
        let sel = Selection::defaults(&preview);
        let rep = apply_to_person(
            &mut other,
            &preview,
            &sel,
            ApplyOptions {
                lang: Lang::En,
                notes_for_unmapped: true,
                today: None,
            },
        );
        assert_eq!(other.allergies, ["penicillin", "peanuts"]);
        assert_eq!(other.conditions, ["asthma", "pregnancy"]);
        assert_eq!(other.weight_kg, Some(62.4));
        assert_eq!(rep.allergies_added, 2);
        assert!(rep.weight_updated);
        assert!(other.medical_notes.contains("Dafalgan 500 mg"));
        // Merging twice adds nothing.
        let again = apply_to_person(
            &mut other,
            &preview,
            &sel,
            ApplyOptions {
                lang: Lang::En,
                notes_for_unmapped: true,
                today: None,
            },
        );
        assert_eq!(again.allergies_added, 0);
        assert_eq!(again.conditions_added, 0);
        assert_eq!(again.notes_added, 0);
        assert!(!again.weight_updated);
    }

    #[test]
    fn imports_a_realistic_ips_document() {
        let p = parse_fhir(IPS_FIXTURE).unwrap();
        let patient = p.patient.as_ref().unwrap();
        assert_eq!(patient.name, "Maria Isabel Garcia");
        assert_eq!(patient.birth_date, NaiveDate::from_ymd_opt(1972, 11, 3));
        assert_eq!(patient.gender.as_deref(), Some("female"));

        // Allergies: the resolved one is listed but not ticked.
        let labels: Vec<(&str, bool)> = p
            .allergies
            .iter()
            .map(|a| (a.label.as_str(), a.active))
            .collect();
        assert_eq!(
            labels,
            [("Penicillin G", true), ("Peanut", true), ("Latex", false)]
        );
        assert_eq!(p.allergies[0].criticality.as_deref(), Some("high"));
        assert_eq!(p.allergies[0].reactions, ["Anaphylaxis"]);

        // Conditions: SNOMED and ICD-10 matching; the unknown one stays text.
        assert_eq!(p.conditions.len(), 3);
        assert_eq!(p.conditions[0].kb_id.as_deref(), Some("diabetes"));
        assert_eq!(p.conditions[1].kb_id.as_deref(), Some("hypertension"));
        assert_eq!(p.conditions[2].kb_id, None);
        assert_eq!(p.conditions[2].label, "Migraine");
        assert!(!p.conditions[2].active);
        assert_eq!(p.conditions[0].onset, NaiveDate::from_ymd_opt(2015, 4, 2));

        // Medications: reference to a Medication resource, and an inline concept.
        assert_eq!(p.medications.len(), 2);
        let met = &p.medications[0];
        assert_eq!(met.name, "Metformin 500 mg film-coated tablet");
        assert_eq!(met.ingredients, ["metformin hydrochloride"]);
        assert_eq!(met.strength, "500 mg");
        assert_eq!(met.gtin, "05412345678901");
        assert_eq!(met.dosage, "1 tablet twice daily with meals");
        assert!(met.active);
        assert_eq!(met.start, NaiveDate::from_ymd_opt(2015, 5, 1));
        let inline = &p.medications[1];
        assert_eq!(inline.name, "Ramipril 5 mg capsule");
        assert_eq!(inline.dosage, "1 capsule");
        assert!(!inline.active, "stopped statements are not ticked");

        // Observations: kg, lb and cm/m are normalised; other LOINC ignored.
        assert_eq!(p.weights.len(), 2);
        assert_eq!(p.weights[0].value, 71.5);
        assert_eq!(p.weights[0].at, Some(dt("2026-02-10 08:15:00")));
        assert_eq!(p.weights[1].value, 72.57); // 160 lb
        assert_eq!(p.heights.len(), 1);
        assert_eq!(p.heights[0].value, 165.0);

        assert_eq!(p.immunizations.len(), 2);
        assert_eq!(p.immunizations[0].vaccine, "Influenza vaccine");
        assert_eq!(
            p.immunizations[0].date,
            NaiveDate::from_ymd_opt(2025, 10, 4)
        );
        assert_eq!(p.immunizations[0].lot, "FL2025-17");
        assert!(!p.immunizations[1].completed);
        // The entered-in-error allergy and the blood-pressure observation.
        assert!(p.ignored >= 2);

        // Default selection.
        let sel = Selection::defaults(&p);
        assert_eq!(sel.allergies, [true, true, false]);
        assert_eq!(sel.weights, [true, false]);
        assert_eq!(sel.immunizations, [true, false]);
        assert_eq!(sel.count(), 2 + 2 + 1 + 1 + 1 + 1);
    }

    #[test]
    fn exports_medical_record_fields() {
        let (mut v, pid) = sample_vault();
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let p = v.people.iter_mut().find(|p| p.id == pid).unwrap();
        p.sex = crate::model::Sex::Female;
        p.record_weight(d("2025-01-10"), 60.5);
        p.record_weight(d("2026-01-10"), 62.0);
        p.height_cm = Some(168.0);
        p.vaccinations.push(crate::model::Vaccination {
            id: "v1".into(),
            name: "Tetanus".into(),
            date: d("2024-05-02"),
            note: String::new(),
        });
        let json = export_person(&v, &pid, dt("2026-03-14 09:30:00"), 60).unwrap();
        assert!(json.contains("\"gender\": \"female\""));
        assert_eq!(json.matches("29463-7").count(), 2, "two dated weights");
        assert!(json.contains("8302-2"));
        assert!(json.contains("Tetanus"));
        assert!(json.contains("2025-01-10"));
    }

    #[test]
    fn applies_only_the_selection() {
        let p = parse_fhir(IPS_FIXTURE).unwrap();
        let mut person = Person {
            allergies: vec!["Peanut".into()],
            conditions: vec!["asthma".into()],
            weight_kg: Some(70.0),
            ..Default::default()
        };
        let mut sel = Selection::defaults(&p);
        sel.weights = vec![false, true]; // the older, converted one
        sel.conditions = vec![true, false, true]; // diabetes + migraine
        let rep = apply_to_person(
            &mut person,
            &p,
            &sel,
            ApplyOptions {
                lang: Lang::En,
                notes_for_unmapped: true,
                today: None,
            },
        );
        // "Peanut" was already there (case-insensitive), penicillin is new.
        assert_eq!(person.allergies, ["Peanut", "penicillin g"]);
        assert_eq!(rep.allergies_added, 1);
        assert_eq!(person.conditions, ["asthma", "diabetes"]);
        assert_eq!(person.weight_kg, Some(72.57));
        assert!(person.medical_notes.contains("Migraine"));
        assert!(person
            .medical_notes
            .contains("Metformin 500 mg film-coated tablet"));
        // Dated vaccine and height go to their structured fields, not the notes.
        assert!(!person.medical_notes.contains("Influenza"));
        assert_eq!(person.vaccinations.len(), 1);
        assert_eq!(rep.vaccinations_added, 1);
        assert_eq!(person.height_cm, Some(165.0));
        assert_eq!(person.weights.len(), 1);
        assert!(!person.medical_notes.contains("Ramipril"));
        assert_eq!(rep.heights.len(), 1);
        assert_eq!(rep.weights.len(), 1);

        // Structured leftovers only, notes off.
        let mut p2 = Person::default();
        let rep2 = apply_to_person(
            &mut p2,
            &p,
            &Selection::defaults(&p),
            ApplyOptions {
                lang: Lang::Fr,
                notes_for_unmapped: false,
                today: None,
            },
        );
        assert!(p2.medical_notes.is_empty());
        assert_eq!(rep2.medications.len(), 1);
        assert_eq!(rep2.immunizations.len(), 1);
    }

    #[test]
    fn imports_single_resources_from_platform_stores() {
        // Health Connect returns one FHIR R4 resource per medical resource.
        let p = parse_fhir_records(&[
            HC_ALLERGY.to_string(),
            APPLE_DSTU2_ALLERGY.to_string(),
            "not json".to_string(),
        ]);
        assert_eq!(p.allergies.len(), 2);
        assert_eq!(p.allergies[0].label, "Shellfish");
        assert_eq!(p.allergies[0].reactions, ["Hives"]);
        // DSTU2 `substance` and string status.
        assert_eq!(p.allergies[1].label, "Aspirin");
        assert!(p.allergies[1].active);
        assert_eq!(p.ignored, 1);

        // A lone resource, and a JSON array.
        assert_eq!(parse_fhir(HC_ALLERGY).unwrap().allergies.len(), 1);
        let arr = format!("[{HC_ALLERGY},{APPLE_DSTU2_ALLERGY}]");
        assert_eq!(parse_fhir(&arr).unwrap().allergies.len(), 2);
    }

    #[test]
    fn rejects_non_fhir_input() {
        assert!(parse_fhir("hello").is_err());
        assert!(parse_fhir("{\"a\":1}").is_err());
        assert!(parse_fhir("[]").is_err());
        // Byte-order mark tolerated.
        assert!(parse_fhir(&format!("\u{feff}{HC_ALLERGY}")).is_ok());
    }

    #[test]
    fn samples_become_previews() {
        let w = [
            Sample {
                at: dt("2026-01-01 08:00:00"),
                value: 70.0,
            },
            Sample {
                at: dt("2026-02-01 08:00:00"),
                value: 69.2,
            },
            Sample {
                at: dt("2026-02-02 08:00:00"),
                value: -3.0,
            },
        ];
        let h = [Sample {
            at: dt("2026-01-01 08:00:00"),
            value: 171.0,
        }];
        let p = preview_from_samples(&w, &h);
        assert_eq!(p.weights.len(), 2);
        assert_eq!(p.weights[0].value, 69.2);
        assert_eq!(latest(&p.weights).unwrap().value, 69.2);
        assert_eq!(p.heights[0].value, 171.0);
        assert_eq!(history_years(&p.weights).len(), 1);
    }

    #[test]
    fn date_parsing_and_file_name() {
        assert_eq!(
            parse_fhir_datetime("2024-05"),
            Some(dt("2024-05-01 00:00:00"))
        );
        assert_eq!(parse_fhir_datetime("2024"), Some(dt("2024-01-01 00:00:00")));
        assert_eq!(
            parse_fhir_datetime("2024-05-06T07:08:09.123+02:00"),
            Some(dt("2024-05-06 07:08:09"))
        );
        assert_eq!(parse_fhir_datetime("junk"), None);
        assert_eq!(
            export_file_name(
                "Élodie  O'Neil",
                NaiveDate::from_ymd_opt(2026, 1, 2).unwrap()
            ),
            "pocketpharma-ips-elodie-o-neil-2026-01-02.json"
        );
        assert_eq!(
            export_file_name("", NaiveDate::from_ymd_opt(2026, 1, 2).unwrap()),
            "pocketpharma-ips-patient-2026-01-02.json"
        );
    }

    #[test]
    fn condition_matching_uses_every_language() {
        assert_eq!(
            match_condition("Diabète de type 2", &[]).as_deref(),
            Some("diabetes")
        );
        assert_eq!(match_condition("Asma", &[]).as_deref(), Some("asthma"));
        assert_eq!(
            match_condition("Bluthochdruck", &[]).as_deref(),
            Some("hypertension")
        );
        assert_eq!(
            match_condition(
                "x",
                &[("http://hl7.org/fhir/sid/icd-10".into(), "J45.9".into())]
            )
            .as_deref(),
            Some("asthma")
        );
        assert_eq!(match_condition("Broken leg", &[]), None);
    }
}
