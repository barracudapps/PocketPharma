//! Demo data for development, manual testing and screenshots.
//! Compiled only in debug builds; activated with `?demo` or `?demo=pro`.
#![allow(clippy::too_many_arguments)]

use chrono::{Duration, NaiveDate, NaiveDateTime};
use pp_core::model::*;
use pp_core::schedule::{default_times, t};
use pp_core::Lang;

fn item(
    name: &str,
    ing: &[&str],
    strength: &str,
    mg: Option<f64>,
    form: DosageForm,
    qty: f64,
    exp: NaiveDate,
    now: NaiveDateTime,
) -> StockItem {
    let mut i = StockItem::new(name, now);
    i.ingredients = ing.iter().map(|s| s.to_string()).collect();
    i.strength = strength.into();
    i.strength_mg = mg;
    i.form = form;
    i.quantity = qty;
    i.expiry = Some(exp);
    i
}

/// Picks the demo string for `lang` (order: fr, nl, en, de, it, pt, es) so that
/// localized screenshots do not show French medicine names in other languages.
fn l(lang: Lang, v: [&str; 7]) -> String {
    let i = match lang {
        Lang::Fr => 0,
        Lang::Nl => 1,
        Lang::En => 2,
        Lang::De => 3,
        Lang::It => 4,
        Lang::Pt => 5,
        Lang::Es => 6,
    };
    v[i].to_string()
}

fn person(name: &str, birth: NaiveDate, color: &str, me: bool) -> Person {
    Person {
        id: new_id(),
        name: name.into(),
        birth_date: Some(birth),
        weight_kg: None,
        color: color.into(),
        is_self: me,
        ..Default::default()
    }
}

pub fn personal(lang: Lang, now: NaiveDateTime) -> Vault {
    let today = now.date();
    let mut v = Vault::new(ProfileKind::Personal, "Sophie", lang, now);
    v.settings.disclaimer_accepted = true;
    v.settings.country = "FR".into();
    v.people[0].birth_date = NaiveDate::from_ymd_opt(1988, 4, 12);
    v.people[0].color = "#1f6f63".into();
    let emma = person(
        "Emma",
        today - Duration::days(7 * 365 + 40),
        "#8e44ad",
        false,
    );
    let marc = person(
        "Marc",
        NaiveDate::from_ymd_opt(1986, 9, 3).unwrap(),
        "#1f6fb2",
        false,
    );
    let doli_name = l(
        lang,
        [
            "Doliprane 1000 mg",
            "Paracetamol 1000 mg",
            "Paracetamol 1000 mg",
            "Paracetamol 1000 mg",
            "Tachipirina 1000 mg",
            "Paracetamol 1000 mg",
            "Paracetamol 1000 mg",
        ],
    );
    let amox_name = l(
        lang,
        [
            "Amoxicilline 250 mg/5 ml",
            "Amoxicilline 250 mg/5 ml",
            "Amoxicillin 250 mg/5 ml",
            "Amoxicillin 250 mg/5 ml",
            "Amoxicillina 250 mg/5 ml",
            "Amoxicilina 250 mg/5 ml",
            "Amoxicilina 250 mg/5 ml",
        ],
    );
    let cet_name = l(
        lang,
        [
            "Cétirizine 10 mg",
            "Cetirizine 10 mg",
            "Cetirizine 10 mg",
            "Cetirizin 10 mg",
            "Cetirizina 10 mg",
            "Cetirizina 10 mg",
            "Cetirizina 10 mg",
        ],
    );
    // Emergency cards (phone numbers in the French range reserved for fiction).
    v.people[0].conditions = vec!["asthma".into()];
    v.people[0].blood_type = "O+".into();
    v.people[0].ice_name = "Marc".into();
    v.people[0].ice_phone = "+33 1 99 00 12 34".into();
    let mut emma = emma;
    // A growing child: dated weights (the latest one is recent, so doses can be computed).
    for (days_ago, kg) in [(160, 20.4), (75, 21.2), (6, 22.0)] {
        emma.record_weight(today - Duration::days(days_ago), kg);
    }
    emma.height_cm = Some(121.0);
    emma.care_team = vec![CareContact {
        id: new_id(),
        name: "Dr Hugo Peeters".into(),
        role: "paediatrician".into(),
        phone: "+32 2 555 04 56".into(),
    }];
    emma.vaccinations = vec![Vaccination {
        id: new_id(),
        name: "DTP-IPV".into(),
        date: today - Duration::days(400),
        note: String::new(),
    }];
    emma.ice_name = "Sophie".into();
    emma.ice_phone = "+33 1 99 00 56 78".into();
    let mut marc = marc;
    marc.record_weight(today - Duration::days(30), 82.0);
    marc.height_cm = Some(181.0);
    marc.allergies = vec![l(
        lang,
        [
            "pénicilline",
            "penicilline",
            "penicillin",
            "Penicillin",
            "penicillina",
            "penicilina",
            "penicilina",
        ],
    )];
    marc.blood_type = "A+".into();
    let (me_id, emma_id, marc_id) = (v.people[0].id.clone(), emma.id.clone(), marc.id.clone());
    v.people.extend([emma, marc]);

    let mut doli = item(
        &doli_name,
        &[&l(
            lang,
            [
                "paracétamol",
                "paracetamol",
                "paracetamol",
                "Paracetamol",
                "paracetamolo",
                "paracetamol",
                "paracetamol",
            ],
        )],
        "1000 mg",
        Some(1000.0),
        DosageForm::Tablet,
        6.0,
        today + Duration::days(18),
        now,
    );
    doli.gtin = "03400935955838".into();
    doli.low_stock_threshold = Some(4.0);
    doli.location = l(
        lang,
        [
            "Salle de bain",
            "Badkamer",
            "Bathroom",
            "Badezimmer",
            "Bagno",
            "Casa de banho",
            "Baño",
        ],
    );
    let nuro = item(
        "Nurofen 400 mg",
        &[&l(
            lang,
            [
                "ibuprofène",
                "ibuprofen",
                "ibuprofen",
                "Ibuprofen",
                "ibuprofene",
                "ibuprofeno",
                "ibuprofeno",
            ],
        )],
        "400 mg",
        Some(400.0),
        DosageForm::Tablet,
        10.0,
        today - Duration::days(40),
        now,
    );
    let mut amox = item(
        &amox_name,
        &[&l(
            lang,
            [
                "amoxicilline",
                "amoxicilline",
                "amoxicillin",
                "Amoxicillin",
                "amoxicillina",
                "amoxicilina",
                "amoxicilina",
            ],
        )],
        "250 mg/5 ml",
        None,
        DosageForm::Syrup,
        80.0,
        today + Duration::days(9),
        now,
    );
    amox.prescription_only = true;
    amox.location = l(
        lang,
        [
            "Frigo",
            "Koelkast",
            "Fridge",
            "Kühlschrank",
            "Frigorifero",
            "Frigorífico",
            "Nevera",
        ],
    );
    let cet = item(
        &cet_name,
        &[&l(
            lang,
            [
                "cétirizine",
                "cetirizine",
                "cetirizine",
                "Cetirizin",
                "cetirizina",
                "cetirizina",
                "cetirizina",
            ],
        )],
        "10 mg",
        Some(10.0),
        DosageForm::Tablet,
        21.0,
        today + Duration::days(400),
        now,
    );
    let mov = item(
        "Movicol",
        &["macrogol 3350"],
        "13,8 g",
        None,
        DosageForm::Sachet,
        12.0,
        today + Duration::days(300),
        now,
    );
    let otri = item(
        &l(
            lang,
            [
                "Otrivine 0,1 %",
                "Otrivine 0,1 %",
                "Otrivin 0.1%",
                "Otriven 0,1 %",
                "Otrivin 0,1%",
                "Otrivin 0,1%",
                "Otrivin 0,1 %",
            ],
        ),
        &[&l(
            lang,
            [
                "xylométazoline",
                "xylometazoline",
                "xylometazoline",
                "Xylometazolin",
                "xilometazolina",
                "xilometazolina",
                "xilometazolina",
            ],
        )],
        "0,1 %",
        None,
        DosageForm::Spray,
        1.0,
        today + Duration::days(200),
        now,
    );
    let ser = item(
        &l(
            lang,
            [
                "Sérum physiologique",
                "Fysiologisch serum",
                "Saline solution",
                "Kochsalzlösung",
                "Soluzione fisiologica",
                "Soro fisiológico",
                "Suero fisiológico",
            ],
        ),
        &[&l(
            lang,
            [
                "chlorure de sodium",
                "natriumchloride",
                "sodium chloride",
                "Natriumchlorid",
                "sodio cloruro",
                "cloreto de sódio",
                "cloruro sódico",
            ],
        )],
        "0,9 %",
        None,
        DosageForm::Drops,
        20.0,
        today + Duration::days(600),
        now,
    );
    let mut sirop = item(
        &l(
            lang,
            [
                "Paracétamol sirop 120 mg/5 ml",
                "Paracetamol siroop 120 mg/5 ml",
                "Paracetamol syrup 120 mg/5 ml",
                "Paracetamol Saft 120 mg/5 ml",
                "Paracetamolo sciroppo 120 mg/5 ml",
                "Paracetamol xarope 120 mg/5 ml",
                "Paracetamol jarabe 120 mg/5 ml",
            ],
        ),
        &["paracetamol"],
        "120 mg/5 ml",
        None,
        DosageForm::Syrup,
        90.0,
        today + Duration::days(120),
        now,
    );
    sirop.package_size = Some(100.0);
    let warf = item(
        "Marevan 3 mg",
        &["warfarine"],
        "3 mg",
        Some(3.0),
        DosageForm::Tablet,
        28.0,
        today + Duration::days(500),
        now,
    );
    let (sirop_id, nuro_id, warf_id) = (sirop.id.clone(), nuro.id.clone(), warf.id.clone());
    let ids = (doli.id.clone(), amox.id.clone(), cet.id.clone());
    v.pharmacy.items = vec![doli, nuro, amox, cet, mov, otri, ser, sirop, warf];
    // Pack sizes, so the medicine sheet shows its stock gauge and refill button.
    for (i, size) in v
        .pharmacy
        .items
        .iter_mut()
        .zip([8.0, 20.0, 100.0, 30.0, 20.0, 10.0, 30.0])
    {
        i.package_size = Some(size);
    }

    let reg = |person: &str,
               item: &str,
               name: &str,
               dose: f64,
               f: Frequency,
               start: NaiveDate,
               end: Option<NaiveDate>,
               by: &str| Regimen {
        id: new_id(),
        person_id: person.into(),
        item_id: Some(item.into()),
        medicine_name: name.into(),
        dose,
        frequency: f,
        start,
        end,
        instructions: String::new(),
        prescribed_by: by.into(),
        active: true,
    };
    let r_amox = reg(
        &emma_id,
        &ids.1,
        &amox_name,
        5.0,
        Frequency::Daily {
            times: default_times(3),
        },
        today - Duration::days(2),
        Some(today + Duration::days(4)),
        "Dr Lambert",
    );
    let r_cet = reg(
        &me_id,
        &ids.2,
        &cet_name,
        1.0,
        Frequency::Daily {
            times: vec![t(21, 0)],
        },
        today - Duration::days(10),
        None,
        "",
    );
    let r_doli = reg(
        &marc_id,
        &ids.0,
        &doli_name,
        1.0,
        Frequency::AsNeeded {
            min_interval_hours: 6,
            max_per_day: 3,
        },
        today - Duration::days(1),
        Some(today + Duration::days(3)),
        "",
    );
    // morning dose of Emma already taken
    let morning = today.and_time(t(8, 0));
    v.intakes.push(Intake {
        id: new_id(),
        regimen_id: Some(r_amox.id.clone()),
        person_id: emma_id.clone(),
        item_id: Some(ids.1.clone()),
        scheduled: Some(morning),
        at: morning + Duration::minutes(7),
        amount: 5.0,
        status: IntakeStatus::Taken,
    });
    // Emma: syrup if needed, two doses already taken today (the second one a bit early).
    let r_sirop = reg(
        &emma_id,
        &sirop_id,
        "Paracetamol",
        10.0,
        Frequency::AsNeeded {
            min_interval_hours: 6,
            max_per_day: 4,
        },
        today - Duration::days(1),
        None,
        "Dr Hugo Peeters",
    );
    for hours_ago in [9, 4] {
        v.intakes.push(Intake {
            id: new_id(),
            regimen_id: Some(r_sirop.id.clone()),
            person_id: emma_id.clone(),
            item_id: Some(sirop_id.clone()),
            scheduled: None,
            at: now - Duration::hours(hours_ago),
            amount: 10.0,
            status: IntakeStatus::Taken,
        });
    }
    // Marc: a blood thinner and an anti-inflammatory together (interaction alert).
    let r_warf = reg(
        &marc_id,
        &warf_id,
        "Marevan 3 mg",
        1.0,
        Frequency::Daily {
            times: vec![t(18, 0)],
        },
        today - Duration::days(60),
        None,
        "Dr Claire Lambert",
    );
    let r_nuro = reg(
        &marc_id,
        &nuro_id,
        "Nurofen 400 mg",
        1.0,
        Frequency::AsNeeded {
            min_interval_hours: 6,
            max_per_day: 3,
        },
        today - Duration::days(1),
        Some(today + Duration::days(4)),
        "",
    );
    v.regimens = vec![r_amox, r_cet, r_doli, r_sirop, r_warf, r_nuro];

    v.contacts = vec![
        Contact {
            id: new_id(),
            name: "Dr Claire Lambert".into(),
            specialty: "gp".into(),
            phone: "+32 2 555 01 23".into(),
            email: "".into(),
            address: "Rue de la Loi 1, Bruxelles".into(),
            notes: "".into(),
            favorite: true,
        },
        Contact {
            id: new_id(),
            name: "Dr Hugo Peeters".into(),
            specialty: "paediatrician".into(),
            phone: "+32 2 555 04 56".into(),
            email: "".into(),
            address: "".into(),
            notes: "".into(),
            favorite: true,
        },
        Contact {
            id: new_id(),
            name: "Centre d'imagerie Sud".into(),
            specialty: "radiologist".into(),
            phone: "+32 2 555 07 89".into(),
            email: "".into(),
            address: "".into(),
            notes: "".into(),
            favorite: false,
        },
        Contact {
            id: new_id(),
            name: "Pharmacie du Parc".into(),
            specialty: "pharmacist".into(),
            phone: "+32 2 555 09 99".into(),
            email: "".into(),
            address: "".into(),
            notes: "".into(),
            favorite: false,
        },
    ];
    v
}

pub fn professional(lang: Lang, now: NaiveDateTime) -> Vault {
    let mut v = Vault::new(ProfileKind::Professional, "Dr Claire Lambert", lang, now);
    v.profile.specialty = "Médecine générale".into();
    v.settings.disclaimer_accepted = true;
    let src = personal(lang, now);
    for (label, n) in [
        ("Famille Dubois", 7usize),
        ("M. Janssens (dossier 2291)", 3),
        ("Mme Rossi", 5),
    ] {
        let mut ph = Pharmacy::new("");
        ph.items = src.pharmacy.items.iter().take(n).cloned().collect();
        v.patients.push(Patient {
            id: new_id(),
            label: label.into(),
            notes: String::new(),
            pharmacy: ph,
            regimens: vec![],
            last_import: Some(now - Duration::days(n as i64)),
        });
    }
    v
}
