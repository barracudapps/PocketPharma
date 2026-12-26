//! Cabinet list and the medicine editor (scan, photos, catalogue search).

use chrono::NaiveDate;
use leptos::prelude::*;
use leptos::task::spawn_local;
use pp_core::model::{new_id, Attachment, DosageForm, StockItem};

use crate::bridge::{self, Scan};
use crate::components::{
    parse_f64, Confirm, Empty, FormArt, Icon, Modal, PageHeader, SamCredit, SamLicenceCard,
    TextArea, TextField, Toggle,
};
use crate::pages::codes::{recognised_message, ScanExtra, ScanExtraCard};
use crate::state::{fmt_date, fmt_num, now, state, tr, tr_now, trf, trf_now, Page};
use pp_core::links::{Deduced, QrTarget};

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Expired,
    Soon,
    Low,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Expiry,
    Stock,
}

fn matches_filter(i: &StockItem, f: Filter, today: NaiveDate, soon: NaiveDate) -> bool {
    match f {
        Filter::All => true,
        Filter::Expired => i.is_expired(today),
        Filter::Soon => i.expiry.is_some_and(|e| e >= today && e <= soon),
        Filter::Low => i.low_stock_threshold.is_some_and(|t| i.quantity <= t),
    }
}

#[component]
pub fn PharmacyPage() -> impl IntoView {
    let st = state();
    let query = RwSignal::new(String::new());
    let filter = RwSignal::new(Filter::All);
    let sort = RwSignal::new(Sort::Name);
    let bounds = move |v: &pp_core::model::Vault| {
        let today = now().date();
        (
            today,
            today + chrono::Duration::days(v.settings.expiry_warning_days as i64),
        )
    };
    let items = Memo::new(move |_| {
        let q = pp_core::text::fold(&query.get());
        let f = filter.get();
        let so = sort.get();
        st.tick.track();
        st.vault.with(|v| {
            let Some(v) = v.as_ref() else { return vec![] };
            let (today, soon) = bounds(v);
            let mut list: Vec<StockItem> = v
                .pharmacy
                .items
                .iter()
                .filter(|i| q.is_empty() || pp_core::text::matches(&i.search_text(), &q))
                .filter(|i| matches_filter(i, f, today, soon))
                .cloned()
                .collect();
            list.sort_by_key(|i| pp_core::text::fold(&i.name));
            match so {
                Sort::Name => {}
                Sort::Expiry => list.sort_by_key(|i| i.expiry.unwrap_or(NaiveDate::MAX)),
                Sort::Stock => list.sort_by(|a, b| {
                    let ratio = |i: &StockItem| {
                        i.package_size
                            .filter(|p| *p > 0.0)
                            .map(|p| i.quantity / p)
                            .unwrap_or(i.quantity)
                    };
                    ratio(a).total_cmp(&ratio(b))
                }),
            }
            list
        })
    });
    let count = move |f: Filter| {
        st.tick.track();
        st.vault.with(|v| {
            v.as_ref()
                .map(|v| {
                    let (today, soon) = bounds(v);
                    v.pharmacy
                        .items
                        .iter()
                        .filter(|i| matches_filter(i, f, today, soon))
                        .count()
                })
                .unwrap_or(0)
        })
    };
    let total = move || count(Filter::All);

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("pharmacy.title"))>
                <button class="icon-btn" type="button" aria-label=move || tr("home.scan")
                    on:click=move |_| st.go(Page::ItemEdit { id: None, scan: Some(String::new()) })>
                    <Icon name="scan"/>
                </button>
            </PageHeader>
            <div class="search-box">
                <Icon name="search"/>
                <input type="search" aria-label=move || tr("common.search") placeholder=move || tr("pharmacy.search_placeholder")
                    prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev))/>
            </div>
            <div class="seg wrap" role="group" aria-label=move || tr("common.search")>
                {[(Filter::All, "common.all"), (Filter::Expired, "pharmacy.filter_expired"), (Filter::Soon, "pharmacy.filter_soon"), (Filter::Low, "pharmacy.filter_low")]
                    .into_iter().map(|(f, k)| view! {
                        <button type="button" class="chip" class:on=move || filter.get() == f aria-pressed=move || (filter.get() == f).to_string()
                            on:click=move |_| filter.set(f)>
                            {move || tr(k)}
                            {move || { let n = count(f); (f != Filter::All && n > 0).then(|| view! { <span class="chip-count">{n}</span> }) }}
                        </button>
                    }).collect_view()}
            </div>
            <div class="row between gap">
                <p class="small muted">{move || trf("pharmacy.items_count", &[("count", &total().to_string())])}</p>
                <label class="sort small">
                    <span class="muted">{move || tr("pharmacy.sort")}</span>
                    <select on:change=move |ev| sort.set(match event_target_value(&ev).as_str() {
                        "expiry" => Sort::Expiry, "stock" => Sort::Stock, _ => Sort::Name })>
                        {[("name", Sort::Name, "pharmacy.sort_name"), ("expiry", Sort::Expiry, "pharmacy.sort_expiry"), ("stock", Sort::Stock, "pharmacy.sort_stock")]
                            .into_iter().map(|(v, so, k)| view! { <option value=v selected=move || sort.get() == so>{move || tr(k)}</option> }).collect_view()}
                    </select>
                </label>
            </div>
            <Show when=move || !items.get().is_empty() fallback=move || view! {
                {move || if total() == 0 {
                    view! { <Empty text=Signal::derive(move || tr("pharmacy.empty")) art="art/empty-cabinet.webp"/> }.into_any()
                } else {
                    view! { <Empty text=Signal::derive(move || tr("pharmacy.no_match"))/> }.into_any()
                }}
            }>
                <ul class="list">
                    <For each=move || items.get() key=|i| (i.id.clone(), i.updated_at, i.quantity.to_bits()) let:item>
                        <ItemRow item=item/>
                    </For>
                </ul>
            </Show>
            <p class="small muted">{move || tr("pharmacy.dispose_hint")}</p>
            <button class="fab" type="button" aria-label=move || tr("home.add_medicine")
                on:click=move |_| st.go(Page::ItemEdit { id: None, scan: None })>
                <Icon name="plus" size=28/>
            </button>
        </div>
    }
}

#[component]
fn ItemRow(item: StockItem) -> impl IntoView {
    let st = state();
    let today = now().date();
    let warn_days = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| v.settings.expiry_warning_days)
            .unwrap_or(30)
    });
    let (exp_class, exp_text) = match item.expiry {
        Some(e) if e < today => (
            "badge badge-danger",
            trf("pharmacy.expired", &[("date", &fmt_date(e))]),
        ),
        Some(e) if e <= today + chrono::Duration::days(warn_days as i64) => (
            "badge badge-warn",
            trf("pharmacy.expires", &[("date", &fmt_date(e))]),
        ),
        Some(e) => ("badge", trf("pharmacy.expires", &[("date", &fmt_date(e))])),
        None => ("badge", tr("pharmacy.no_expiry")),
    };
    let low = item.low_stock_threshold.is_some_and(|t| item.quantity <= t);
    let thumb = item.photo_front.as_deref().and_then(|id| {
        st.vault.with_untracked(|v| {
            v.as_ref().and_then(|v| {
                v.attachment(id)
                    .map(|a| format!("data:{};base64,{}", a.mime, a.data_b64))
            })
        })
    });
    let id = item.id.clone();
    view! {
        <li class="list-item">
            <button class="list-btn" type="button" on:click=move |_| st.go(Page::Item(id.clone()))>
                {match thumb {
                    Some(src) => view! { <img class="thumb" src=src alt=""/> }.into_any(),
                    None => view! { <FormArt form=item.form/> }.into_any(),
                }}
                <span class="grow">
                    <strong>{item.name.clone()}</strong>
                    <span class="muted small">{[item.strength.clone(), tr(item.form.key())].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")}</span>
                    <span class="row gap wrap">
                        <span class=if low { "badge badge-warn" } else { "badge badge-info" }>{trf("pharmacy.quantity", &[("qty", &fmt_num(item.quantity)), ("unit", &tr(item.form.unit_key()))])}</span>
                        <span class=exp_class>{exp_text}</span>
                        {item.prescription_only.then(|| view! { <span class="badge">{tr("pharmacy.rx")}</span> })}
                    </span>
                </span>
            </button>
        </li>
    }
}

/// Editable copy of a stock item as form signals.
#[derive(Clone, Copy)]
struct Form {
    name: RwSignal<String>,
    ingredients: RwSignal<String>,
    strength: RwSignal<String>,
    strength_mg: RwSignal<String>,
    form: RwSignal<DosageForm>,
    quantity: RwSignal<String>,
    package_size: RwSignal<String>,
    expiry: RwSignal<String>,
    batch: RwSignal<String>,
    gtin: RwSignal<String>,
    serial: RwSignal<String>,
    notes: RwSignal<String>,
    location: RwSignal<String>,
    low: RwSignal<String>,
    max_units: RwSignal<String>,
    rx: RwSignal<bool>,
    photo_front: RwSignal<Option<String>>,
    photo_back: RwSignal<Option<String>>,
}

fn opt_num(x: Option<f64>) -> String {
    x.map(fmt_num).unwrap_or_default()
}

impl Form {
    fn from(i: &StockItem) -> Self {
        Self {
            name: RwSignal::new(i.name.clone()),
            ingredients: RwSignal::new(i.ingredients.join(", ")),
            strength: RwSignal::new(i.strength.clone()),
            strength_mg: RwSignal::new(opt_num(i.strength_mg)),
            form: RwSignal::new(i.form),
            quantity: RwSignal::new(fmt_num(i.quantity)),
            package_size: RwSignal::new(opt_num(i.package_size)),
            expiry: RwSignal::new(i.expiry.map(|d| d.to_string()).unwrap_or_default()),
            batch: RwSignal::new(i.batch.clone()),
            gtin: RwSignal::new(i.gtin.clone()),
            serial: RwSignal::new(i.serial.clone()),
            notes: RwSignal::new(i.notes.clone()),
            location: RwSignal::new(i.location.clone()),
            low: RwSignal::new(opt_num(i.low_stock_threshold)),
            max_units: RwSignal::new(opt_num(i.max_units_per_day)),
            rx: RwSignal::new(i.prescription_only),
            photo_front: RwSignal::new(i.photo_front.clone()),
            photo_back: RwSignal::new(i.photo_back.clone()),
        }
    }

    fn fill_product(
        &self,
        name: &str,
        ingredients: &[String],
        strength: &str,
        form: DosageForm,
        strength_mg: Option<f64>,
        rx: Option<bool>,
    ) {
        self.name.set(name.to_string());
        self.ingredients.set(ingredients.join(", "));
        self.strength.set(strength.to_string());
        self.form.set(form);
        if let Some(mg) = strength_mg {
            self.strength_mg.set(fmt_num(mg));
        }
        if let Some(rx) = rx {
            self.rx.set(rx);
        }
    }

    fn write(&self, i: &mut StockItem) {
        i.name = self.name.get_untracked().trim().to_string();
        i.ingredients = self
            .ingredients
            .get_untracked()
            .split([',', ';'])
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        i.strength = self.strength.get_untracked().trim().to_string();
        i.strength_mg = parse_f64(&self.strength_mg.get_untracked())
            .or_else(|| pp_core::catalogue::parse_strength_mg(&i.strength));
        i.form = self.form.get_untracked();
        i.quantity = parse_f64(&self.quantity.get_untracked())
            .unwrap_or(0.0)
            .max(0.0);
        i.package_size = parse_f64(&self.package_size.get_untracked());
        i.expiry = NaiveDate::parse_from_str(&self.expiry.get_untracked(), "%Y-%m-%d").ok();
        i.batch = self.batch.get_untracked().trim().to_string();
        i.gtin = self.gtin.get_untracked().trim().to_string();
        i.serial = self.serial.get_untracked().trim().to_string();
        i.notes = self.notes.get_untracked();
        i.location = self.location.get_untracked().trim().to_string();
        i.low_stock_threshold = parse_f64(&self.low.get_untracked());
        i.max_units_per_day = parse_f64(&self.max_units.get_untracked());
        i.prescription_only = self.rx.get_untracked();
        i.photo_front = self.photo_front.get_untracked();
        i.photo_back = self.photo_back.get_untracked();
        i.updated_at = now();
    }
}

/// Apply a scanned/typed code to the form. Returns a message to show.
/// `extra` receives what the form cannot hold: official QR, other URL, links.
fn apply_code(
    f: Form,
    code: &str,
    miss: RwSignal<Option<String>>,
    extra: RwSignal<ScanExtra>,
) -> String {
    let st = state();
    let data = pp_core::gs1::parse(code);
    extra.set(ScanExtra::default());
    let country = st.vault.with_untracked(|v| {
        v.as_ref()
            .map(|v| v.settings.country.clone())
            .unwrap_or_default()
    });
    if let Some(raw) = &data.raw_text {
        let target = pp_core::links::classify_qr(raw);
        extra.set(ScanExtra::from_qr(&target));
        return match target {
            QrTarget::Official { host, deduced, .. } => {
                // La carte « QR officiel » dit déjà l'essentiel : message seulement si rattaché.
                let mut msg = String::new();
                // Rattache le médicament quand l'URL le désigne (GTIN ou notice).
                let found = deduced.and_then(|d| {
                    st.catalogue.with_untracked(|c| {
                        let c = c.as_ref()?;
                        match d {
                            Deduced::Gtin(g) => c.by_code(&g).cloned(),
                            Deduced::Leaflet(id) => c.by_leaflet(host.country, &id).cloned(),
                        }
                    })
                });
                if let Some(p) = found {
                    if f.name.get_untracked().trim().is_empty() {
                        f.fill_product(
                            &p.name,
                            &p.ingredients,
                            &p.strength,
                            p.form,
                            p.strength_mg,
                            Some(p.prescription_only),
                        );
                        f.gtin.set(p.gtin.clone());
                    }
                    msg = trf_now("item.catalogue_found", &[("name", &p.name)]);
                }
                msg
            }
            QrTarget::OtherUrl(_) => String::new(),
            QrTarget::NotUrl => tr_now("scan.not_medicine"),
        };
    }
    f.gtin.set(data.gtin.clone());
    let mut msgs = vec![];
    if let Some(e) = data.expiry {
        f.expiry.set(e.to_string());
    }
    if !data.batch.is_empty() {
        f.batch.set(data.batch.clone());
    }
    if !data.serial.is_empty() {
        f.serial.set(data.serial.clone());
    }
    let learned = st.vault.with_untracked(|v| {
        v.as_ref()
            .and_then(|v| v.learned_product(&data.gtin).cloned())
    });
    let catalogue_hit = if learned.is_some() {
        None
    } else {
        st.catalogue.with_untracked(|c| {
            c.as_ref().and_then(|c| {
                c.by_code(&data.gtin)
                    .or_else(|| {
                        (!data.national_code.is_empty())
                            .then(|| c.by_code(&data.national_code))
                            .flatten()
                    })
                    .cloned()
            })
        })
    };
    if (data.expiry.is_some() || !data.batch.is_empty())
        && (learned.is_some() || catalogue_hit.is_some())
    {
        msgs.push(tr_now("item.scan_filled"));
    }
    if let Some(l) = learned {
        f.fill_product(&l.name, &l.ingredients, &l.strength, l.form, None, None);
        msgs.push(trf_now("item.learned_found", &[("name", &l.name)]));
    } else if let Some(p) = catalogue_hit {
        f.fill_product(
            &p.name,
            &p.ingredients,
            &p.strength,
            p.form,
            p.strength_mg,
            Some(p.prescription_only),
        );
        msgs.push(trf_now("item.catalogue_found", &[("name", &p.name)]));
    } else {
        // Code allemand, portugais, néerlandais… : dire ce qui a été reconnu.
        match recognised_message(&data, &country) {
            Some(m) => {
                msgs.push(m);
                msgs.push(tr_now("scan.type_name"));
            }
            None => {
                if data.expiry.is_some() || !data.batch.is_empty() {
                    msgs.push(tr_now("item.scan_filled"));
                }
                msgs.push(trf_now(
                    "item.catalogue_not_found",
                    &[("code", code.trim())],
                ))
            }
        }
        extra.set(ScanExtra::default().with_links(&country, &data));
        // Offer the optional online look-up (consent handled by the page), not for
        // a national medicine code (PZN, AIC…): Open Food Facts has no medicines.
        if let Some(ean) =
            pp_core::offlookup::ean13(&data.gtin).filter(|_| data.national_scheme.is_none())
        {
            miss.set(Some(ean));
        }
    }
    msgs.join(" ")
}

#[component]
pub fn ItemEditPage(id: Option<String>, scan: Option<String>) -> impl IntoView {
    let st = state();
    let existing = id.as_ref().and_then(|id| {
        st.vault
            .with_untracked(|v| v.as_ref().and_then(|v| v.pharmacy.item(id).cloned()))
    });
    let is_new = existing.is_none();
    let base = existing.unwrap_or_else(|| StockItem::new("", now()));
    let base_id = StoredValue::new(base.id.clone());
    let f = Form::from(&base);
    let info = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let ask_delete = RwSignal::new(false);
    let show_more = RwSignal::new(!is_new);
    let cat_query = RwSignal::new(String::new());
    // Photos picked in this session (not yet saved): id -> data
    let new_photos: StoredValue<Vec<Attachment>> = StoredValue::new(vec![]);

    // Code not found offline: EAN-13 to look up online (opt-in).
    let miss: RwSignal<Option<String>> = RwSignal::new(None);
    let extra: RwSignal<ScanExtra> = RwSignal::new(ScanExtra::default());
    let typed = RwSignal::new(String::new());
    let do_scan = move || {
        spawn_local(async move {
            match bridge::scan_barcode(&tr_now("scan.pointing")).await {
                Scan::Code(c) => info.set(apply_code(f, &c, miss, extra)),
                Scan::Unsupported => info.set(tr_now("scan.unsupported")),
                Scan::Cancelled => {}
            }
        });
    };
    match scan.as_deref() {
        Some("") => do_scan(),
        Some(code) => info.set(apply_code(f, code, miss, extra)),
        None => {}
    }

    let photo_src = move |id: Option<String>| -> Option<String> {
        let id = id?;
        if let Some(a) = new_photos.with_value(|p| p.iter().find(|a| a.id == id).cloned()) {
            return Some(format!("data:{};base64,{}", a.mime, a.data_b64));
        }
        st.vault.with_untracked(|v| {
            v.as_ref().and_then(|v| {
                v.attachment(&id)
                    .map(|a| format!("data:{};base64,{}", a.mime, a.data_b64))
            })
        })
    };
    let take_photo = move |target: RwSignal<Option<String>>, back: bool| {
        spawn_local(async move {
            let Some(data_url) = bridge::pick_image().await else {
                return;
            };
            let Some((head, b64)) = data_url.split_once(',') else {
                return;
            };
            let mime = head
                .trim_start_matches("data:")
                .trim_end_matches(";base64")
                .to_string();
            let att = Attachment {
                id: new_id(),
                mime,
                data_b64: b64.to_string(),
                source: None,
            };
            target.set(Some(att.id.clone()));
            new_photos.update_value(|p| p.push(att));
            // The back of the box usually carries the DataMatrix.
            if let Some(code) = bridge::detect_barcode_in_image(&data_url).await {
                info.set(format!(
                    "{} {}",
                    tr_now("item.barcode_in_photo"),
                    apply_code(f, &code, miss, extra)
                ));
            } else if back {
                info.set(tr_now("item.no_barcode_in_photo"));
            }
        });
    };

    // ---- official pack photo (AEMPS CIMA, Spanish packs only, opt-in)
    let ask_photo_consent = RwSignal::new(false);
    let photo_busy = RwSignal::new(false);
    let tried_cn = StoredValue::new(String::new());
    let photo_source = move |id: Option<String>| -> Option<String> {
        let id = id?;
        if let Some(a) = new_photos.with_value(|p| p.iter().find(|a| a.id == id).cloned()) {
            return a.source;
        }
        st.vault.with_untracked(|v| {
            v.as_ref()
                .and_then(|v| v.attachment(&id).and_then(|a| a.source.clone()))
        })
    };
    let fetch_official = move |cn: String, manual: bool| {
        tried_cn.set_value(cn.clone());
        photo_busy.set(true);
        spawn_local(async move {
            match bridge::cima_photo(&cn).await {
                Some(data_url) => {
                    if let Some((_, b64)) = data_url.split_once(',') {
                        let att = Attachment {
                            id: new_id(),
                            mime: "image/jpeg".into(),
                            data_b64: b64.to_string(),
                            source: Some("AEMPS – CIMA".into()),
                        };
                        f.photo_front.set(Some(att.id.clone()));
                        new_photos.update_value(|p| p.push(att));
                    }
                }
                None if manual => info.set(tr_now("item.official_photo_none")),
                None => {}
            }
            photo_busy.set(false);
        });
    };
    let official_cn = move || pp_core::gs1::spanish_cn(&f.gtin.get());
    let request_official = move || {
        let Some(cn) = pp_core::gs1::spanish_cn(&f.gtin.get_untracked()) else {
            return;
        };
        let consent = st
            .vault
            .with_untracked(|v| v.as_ref().is_some_and(|v| v.settings.images_consent));
        if consent {
            fetch_official(cn, true);
        } else {
            ask_photo_consent.set(true);
        }
    };
    // Automatic look-up once consent was given, when a Spanish pack is identified.
    Effect::new(move |_| {
        let Some(cn) = official_cn() else { return };
        let consent = st
            .vault
            .with_untracked(|v| v.as_ref().is_some_and(|v| v.settings.images_consent));
        if consent && f.photo_front.get_untracked().is_none() && tried_cn.get_value() != cn {
            fetch_official(cn, false);
        }
    });

    // ---- unknown barcode: Open Food Facts look-up (opt-in, barcode only)
    let ask_lookup_consent = RwSignal::new(false);
    let lookup_busy = RwSignal::new(false);
    let lookup_credit = RwSignal::new(false);
    let run_lookup = move |ean: String| {
        lookup_busy.set(true);
        spawn_local(async move {
            let lang = st.lang.get_untracked();
            let found = match bridge::product_lookup(&ean).await {
                Some(j) => pp_core::offlookup::parse(&j, lang.code()),
                None => None,
            };
            // The form may have moved on (other code, name typed) while waiting.
            if pp_core::offlookup::ean13(&f.gtin.get_untracked()).as_deref() == Some(&ean) {
                match found {
                    Some(p) if f.name.get_untracked().trim().is_empty() => {
                        f.name.set(p.display_name());
                        let note = trf_now(
                            "item.lookup_source",
                            &[("source", pp_core::offlookup::SOURCE)],
                        );
                        let cur = f.notes.get_untracked();
                        if !cur.contains(pp_core::offlookup::SOURCE) {
                            f.notes.set(if cur.trim().is_empty() {
                                note
                            } else {
                                format!("{cur}\n{note}")
                            });
                        }
                        lookup_credit.set(true);
                        info.set(trf_now("item.lookup_found", &[("name", &p.display_name())]));
                    }
                    Some(_) => {}
                    None => info.set(tr_now("item.lookup_none")),
                }
            }
            lookup_busy.set(false);
        });
    };
    Effect::new(move |_| {
        let Some(ean) = miss.get() else { return };
        miss.set(None);
        lookup_credit.set(false);
        let consent = st.vault.with_untracked(|v| {
            v.as_ref()
                .is_some_and(|v| v.settings.product_lookup_consent)
        });
        if consent {
            run_lookup(ean);
        } else {
            ask_lookup_consent.set(true);
        }
    });
    let manual_lookup = move || {
        if let Some(ean) = pp_core::offlookup::ean13(&f.gtin.get_untracked()) {
            miss.set(Some(ean));
        }
    };

    let save = move || {
        if f.name.get_untracked().trim().is_empty() {
            error.set(tr_now("error.required"));
            crate::bridge::focusById("item-name");
            return;
        }
        let id = base_id.get_value();
        let added = new_photos.get_value();
        st.mutate(move |v| {
            let exists = v.pharmacy.item(&id).is_some();
            let mut item = v.pharmacy.item(&id).cloned().unwrap_or_else(|| {
                let mut i = StockItem::new("", now());
                i.id = id.clone();
                i
            });
            let old_photos = [item.photo_front.clone(), item.photo_back.clone()];
            f.write(&mut item);
            // keep only referenced attachments
            for a in added {
                if item.photo_front.as_deref() == Some(&a.id)
                    || item.photo_back.as_deref() == Some(&a.id)
                {
                    v.attachments.push(a);
                }
            }
            for old in old_photos.into_iter().flatten() {
                if item.photo_front.as_deref() != Some(&old)
                    && item.photo_back.as_deref() != Some(&old)
                {
                    v.attachments.retain(|a| a.id != old);
                }
            }
            v.learn_product(&item);
            if exists {
                *v.pharmacy.item_mut(&id).unwrap() = item;
            } else {
                v.pharmacy.items.push(item);
            }
        });
        st.toast(tr_now("common.saved"));
        if is_new {
            st.replace(Page::Item(base_id.get_value()));
        } else {
            st.back();
        }
    };

    let cat_results = Memo::new(move |_| {
        let q = cat_query.get();
        st.catalogue.with(|c| {
            c.as_ref()
                .map(|c| c.search(&q, 12).into_iter().cloned().collect::<Vec<_>>())
                .unwrap_or_default()
        })
    });

    let title = if is_new { "item.new" } else { "item.edit" };
    let unit = move || tr(f.form.get().unit_key());

    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr(title)) back=true>
                {(!is_new).then(|| view! {
                    <button class="icon-btn" type="button" aria-label=move || tr("common.delete") on:click=move |_| ask_delete.set(true)>
                        <Icon name="trash"/>
                    </button>
                })}
            </PageHeader>
            <form class="stack" on:submit=move |ev| { ev.prevent_default(); save(); }>
                <div class="row gap wrap">
                    <button class="btn btn-primary" type="button" on:click=move |_| do_scan()><Icon name="scan"/>" "{move || tr("item.scan")}</button>
                </div>
                // Saisie du code imprimé (sans caméra, ou code abîmé) : même traitement qu'un scan.
                <details class="type-code">
                    <summary>{move || tr("item.type_code")}</summary>
                    <div class="row gap">
                        <input id="item-typed-code" class="grow" type="text" autocomplete="off" spellcheck="false"
                            aria-label=move || tr("item.type_code")
                            prop:value=move || typed.get() on:input=move |ev| typed.set(event_target_value(&ev))/>
                        <button class="btn" type="button" disabled=move || typed.get().trim().is_empty()
                            on:click=move |_| { let c = typed.get_untracked(); info.set(apply_code(f, &c, miss, extra)); }>
                            {move || tr("item.type_code_apply")}
                        </button>
                    </div>
                </details>
                <Show when=move || !info.get().is_empty()>
                    <p class="info-box" role="status">{move || info.get()}</p>
                </Show>
                <ScanExtraCard extra=extra/>

                <Show when=move || lookup_busy.get()>
                    <p class="muted small" role="status">{move || tr("item.lookup_busy")}</p>
                </Show>
                <Show when=move || lookup_credit.get()>
                    <p class="muted small">{move || trf("item.lookup_credit", &[("source", pp_core::offlookup::SOURCE)])}</p>
                </Show>
                <Show when=move || !lookup_busy.get() && f.name.get().trim().is_empty() && pp_core::offlookup::ean13(&f.gtin.get()).is_some() && pp_core::gs1::pzn_from_gtin(&f.gtin.get()).is_none()>
                    <button class="btn btn-small" type="button" on:click=move |_| manual_lookup()>
                        <Icon name="search"/>" "{move || tr("item.lookup_button")}
                    </button>
                </Show>
                <Show when=move || official_cn().is_some()>
                    <button class="btn btn-small" type="button" disabled=move || photo_busy.get() on:click=move |_| request_official()>
                        <Icon name="camera"/>" "{move || if photo_busy.get() { tr("common.loading") } else { tr("item.official_photo") }}
                    </button>
                </Show>
                <div class="grid-2 photos">
                    {[(f.photo_front, "item.photo_front", false), (f.photo_back, "item.photo_back", true)].into_iter().map(|(sig, label, back)| view! {
                        <div class="photo-slot">
                            {move || match photo_src(sig.get()) {
                                Some(src) => view! { <img src=src alt=move || tr(label)/> }.into_any(),
                                None if !back => view! { <span class="photo-empty"><FormArt form=f.form.get() size=72/></span> }.into_any(),
                                None => view! { <span class="photo-empty"><Icon name="camera" size=32/></span> }.into_any(),
                            }}
                            {move || photo_source(sig.get()).map(|src| view! {
                                <span class="photo-credit">{trf("item.photo_credit", &[("source", &src)])}</span>
                            })}
                            <button class="btn btn-small" type="button" on:click=move |_| take_photo(sig, back)>{move || tr(label)}</button>
                            <Show when=move || sig.get().is_some()>
                                <button class="btn btn-small btn-ghost" type="button" on:click=move |_| sig.set(None)>{move || tr("item.remove_photo")}</button>
                            </Show>
                        </div>
                    }).collect_view()}
                </div>

                <SamLicenceCard/>
                <TextField label=Signal::derive(move || tr("field.name")) value=f.name required=true id="item-name"/>
                <Show when=move || crate::components::is_sam_product(&f.gtin.get())>
                    <SamCredit/>
                </Show>
                <Show when=move || !error.get().is_empty()><p class="error" role="alert">{move || error.get()}</p></Show>

                <Show when=move || st.catalogue.with(|c| c.is_some())>
                    <details class="card">
                        <summary>{move || tr("item.catalogue_search")}</summary>
                        <div class="search-box">
                            <Icon name="search"/>
                            <input type="search" aria-label=move || tr("item.catalogue_search") prop:value=move || cat_query.get()
                                on:input=move |ev| cat_query.set(event_target_value(&ev))/>
                        </div>
                        <Show when=move || cat_results.with(|r| r.iter().any(|p| p.country == "BE"))>
                            <SamCredit/>
                        </Show>
                        <ul class="list compact">
                            <For each=move || cat_results.get() key=|p| p.gtin.clone() let:p>
                                {
                                    let p2 = p.clone();
                                    view! {
                                        <li class="list-item"><button class="list-btn" type="button" on:click=move |_| {
                                            f.fill_product(&p2.name, &p2.ingredients, &p2.strength, p2.form, p2.strength_mg, Some(p2.prescription_only));
                                            f.gtin.set(p2.gtin.clone());
                                            cat_query.set(String::new());
                                        }>
                                            <span class="grow"><strong>{p.name.clone()}</strong><span class="muted small">{p.ingredients.join(", ")}</span></span>
                                        </button></li>
                                    }
                                }
                            </For>
                        </ul>
                    </details>
                </Show>

                <TextField label=Signal::derive(move || tr("field.ingredients")) value=f.ingredients hint=Signal::derive(move || tr("field.ingredients_hint"))/>
                <div class="grid-2">
                    <TextField label=Signal::derive(move || tr("field.strength")) value=f.strength hint=Signal::derive(move || tr("field.strength_hint"))/>
                    <div class="field">
                        <label for="item-form">{move || tr("field.form")}</label>
                        <select id="item-form" on:change=move |ev| f.form.set(pp_core::catalogue::form_from_code(&event_target_value(&ev)))>
                            {DosageForm::ALL.into_iter().map(|x| view! {
                                <option value=pp_core::catalogue::form_code(x) selected=move || f.form.get() == x>{move || tr(x.key())}</option>
                            }).collect_view()}
                        </select>
                    </div>
                </div>
                <div class="grid-2">
                    <TextField label=Signal::derive(move || format!("{} ({})", tr("field.quantity"), unit())) value=f.quantity inputmode="decimal"/>
                    <TextField label=Signal::derive(move || tr("field.expiry")) value=f.expiry kind="date"/>
                </div>
                <TextField label=Signal::derive(move || tr("field.location")) value=f.location hint=Signal::derive(move || tr("field.location_hint"))/>

                <button class="btn btn-ghost" type="button" aria-expanded=move || show_more.get().to_string()
                    on:click=move |_| show_more.update(|s| *s = !*s)>{move || tr("common.details")}</button>
                <Show when=move || show_more.get()>
                    <div class="stack">
                        <div class="grid-2">
                            <TextField label=Signal::derive(move || tr("field.batch")) value=f.batch/>
                            <TextField label=Signal::derive(move || tr("field.gtin")) value=f.gtin inputmode="numeric"/>
                        </div>
                        <div class="grid-2">
                            <TextField label=Signal::derive(move || tr("field.package_size")) value=f.package_size inputmode="decimal"/>
                            <TextField label=Signal::derive(move || tr("field.strength_mg")) value=f.strength_mg inputmode="decimal"/>
                        </div>
                        <div class="grid-2">
                            <TextField label=Signal::derive(move || tr("field.low_stock_threshold")) value=f.low inputmode="decimal"/>
                            <TextField label=Signal::derive(move || tr("field.max_units_per_day")) value=f.max_units inputmode="decimal"
                                hint=Signal::derive(move || tr("field.max_units_hint"))/>
                        </div>
                        <TextField label=Signal::derive(move || tr("field.serial")) value=f.serial/>
                        <Toggle label=Signal::derive(move || tr("field.prescription_only")) value=f.rx/>
                        <TextArea label=Signal::derive(move || tr("field.notes")) value=f.notes/>
                    </div>
                </Show>

                <div class="row between sticky-actions">
                    <button class="btn" type="button" on:click=move |_| st.back()>{move || tr("common.cancel")}</button>
                    <button class="btn btn-primary" type="submit">{move || tr("common.save")}</button>
                </div>
            </form>
            <Modal open=ask_photo_consent title=Signal::derive(move || tr("item.official_photo_consent_title"))>
                <p>{move || tr("item.official_photo_consent_body")}</p>
                <div class="row end gap">
                    <button class="btn" type="button" on:click=move |_| ask_photo_consent.set(false)>{move || tr("common.cancel")}</button>
                    <button class="btn btn-primary" type="button" on:click=move |_| {
                        ask_photo_consent.set(false);
                        st.mutate(|v| v.settings.images_consent = true);
                        if let Some(cn) = official_cn() { fetch_official(cn, true); }
                    }>{move || tr("item.official_photo_accept")}</button>
                </div>
            </Modal>
            <Modal open=ask_lookup_consent title=Signal::derive(move || tr("item.lookup_consent_title"))>
                <p>{move || tr("item.lookup_consent_body")}</p>
                <div class="row end gap">
                    <button class="btn" type="button" on:click=move |_| ask_lookup_consent.set(false)>{move || tr("item.lookup_decline")}</button>
                    <button class="btn btn-primary" type="button" on:click=move |_| {
                        ask_lookup_consent.set(false);
                        st.mutate(|v| v.settings.product_lookup_consent = true);
                        if let Some(ean) = pp_core::offlookup::ean13(&f.gtin.get_untracked()) { run_lookup(ean); }
                    }>{move || tr("item.lookup_accept")}</button>
                </div>
            </Modal>
            <Confirm open=ask_delete danger=true
                message=Signal::derive(move || trf("pharmacy.delete_confirm", &[("name", &f.name.get())]))
                confirm_label=Signal::derive(move || tr("common.delete"))
                on_confirm=move || {
                    let id = base_id.get_value();
                    st.mutate(move |v| v.remove_item(&id));
                    st.tab(Page::Pharmacy);
                }/>
        </div>
    }
}
