//! Ce qu'un scan a reconnu au-delà du formulaire : QR officiel, autre URL
//! (ouverte seulement après confirmation), code national sans catalogue,
//! liens texte « chercher ce code sur… » vers des sites tiers.

use leptos::prelude::*;
use pp_core::gs1::{NationalScheme, ScanData};
use pp_core::links::{self, QrTarget};

use crate::bridge;
use crate::components::{Confirm, Icon};
use crate::state::{tr, tr_now, trf, trf_now};

#[derive(Clone, Default, PartialEq)]
pub struct ScanExtra {
    /// QR officiel : (URL, autorité, hôte).
    pub official: Option<(String, &'static str, &'static str)>,
    /// Autre URL web trouvée dans un QR.
    pub other_url: Option<String>,
    /// Liens profonds vers des pharmacies du pays choisi : (site, URL, code).
    pub links: Vec<(&'static str, String, String)>,
}

impl ScanExtra {
    pub fn from_qr(target: &QrTarget) -> Self {
        match target {
            QrTarget::Official { url, host, .. } => Self {
                official: Some((url.clone(), host.agency, host.host)),
                ..Default::default()
            },
            QrTarget::OtherUrl(u) => Self {
                other_url: Some(u.clone()),
                ..Default::default()
            },
            QrTarget::NotUrl => Self::default(),
        }
    }

    /// Liens « chercher ce code sur… » pour un code inconnu.
    pub fn with_links(mut self, country: &str, data: &ScanData) -> Self {
        self.links = pharmacy_links(country, data);
        self
    }
}

/// Liens de la table vérifiée, avec le code qui partira dans l'URL.
pub fn pharmacy_links(country: &str, data: &ScanData) -> Vec<(&'static str, String, String)> {
    links::PHARMACY_LINKS
        .iter()
        .filter(|l| l.country.eq_ignore_ascii_case(country))
        .filter_map(|l| {
            let code = links::code_of(l.code, data)?;
            Some((l.site, l.template.replace("{code}", &code), code))
        })
        .collect()
}

/// Nom de pays pour les messages (langue du pays, comme dans les réglages).
pub fn country_label(cc: &str) -> String {
    // Nom traduit pour les pays sans catalogue ouvert, sinon le nom local.
    let key = format!("country.{}", cc.to_ascii_lowercase());
    let t = tr_now(&key);
    if t != key {
        return t;
    }
    match crate::pages::settings::country_name(cc) {
        "" => cc.to_string(),
        n => n.to_string(),
    }
}

/// Message « code reconnu » quand aucun catalogue ouvert ne couvre le produit.
pub fn recognised_message(data: &ScanData, settings_country: &str) -> Option<String> {
    let scheme = data.national_scheme;
    let filled = data.expiry.is_some() || !data.batch.is_empty() || !data.serial.is_empty();
    let country = scheme
        .and_then(NationalScheme::country)
        .unwrap_or(settings_country);
    let no_catalogue = matches!(country, "DE" | "AT" | "PT" | "NL" | "LU" | "CH");
    if scheme.is_none() && !no_catalogue {
        return None;
    }
    let mut parts = vec![];
    if let Some(s) = scheme {
        parts.push(trf_now(
            "scan.recognised_code",
            &[("code", &format!("{} {}", s.label(), data.national_code))],
        ));
    }
    if filled {
        parts.push(tr_now("item.scan_filled"));
    }
    if no_catalogue {
        parts.push(trf_now(
            "scan.no_open_catalogue",
            &[("country", &country_label(country))],
        ));
    }
    Some(parts.join(" "))
}

#[component]
pub fn ScanExtraCard(extra: RwSignal<ScanExtra>) -> impl IntoView {
    let ask_open = RwSignal::new(false);
    view! {
        {move || extra.get().official.map(|(url, agency, host)| {
            let u = StoredValue::new(url);
            view! {
                <div class="card stack-sm official-qr">
                    <p><strong>{trf("scan.official_qr", &[("agency", agency)])}</strong></p>
                    <p class="muted small">{trf("scan.official_host", &[("host", host)])}</p>
                    <button class="btn btn-primary" type="button" on:click=move |_| bridge::open_url(u.get_value())>
                        <Icon name="file"/>" "{tr("scan.open_official")}
                    </button>
                </div>
            }
        })}
        {move || extra.get().other_url.map(|url| {
            let shown = url.clone();
            view! {
                <div class="card stack-sm">
                    <p><strong>{tr("scan.other_url_title")}</strong></p>
                    <p class="url-preview">{shown}</p>
                    <p class="muted small">{tr("scan.other_url_body")}</p>
                    <button class="btn btn-small" type="button" on:click=move |_| ask_open.set(true)>{tr("scan.other_url_open")}</button>
                </div>
            }
        })}
        <Confirm open=ask_open
            message=Signal::derive(move || trf("scan.other_url_confirm", &[("url", &extra.get().other_url.unwrap_or_default())]))
            confirm_label=Signal::derive(move || tr("scan.other_url_open"))
            on_confirm=move || { if let Some(u) = extra.get_untracked().other_url { bridge::open_url(u); } }/>
        {move || {
            let l = extra.get().links;
            (!l.is_empty()).then(|| view! { <PharmacyLinks links=l/> })
        }}
    }
}

/// Liens texte vers des sites tiers, avec l'avertissement (seul le code part).
#[component]
pub fn PharmacyLinks(links: Vec<(&'static str, String, String)>) -> impl IntoView {
    let code = links.first().map(|l| l.2.clone()).unwrap_or_default();
    view! {
        <div class="card stack-sm third-party">
            <p><strong>{tr("links.title")}</strong></p>
            <p class="muted small">{trf("links.warning", &[("code", &code)])}</p>
            <ul class="plain-list">
                {links.into_iter().map(|(site, url, _)| {
                    let u = StoredValue::new(url);
                    view! {
                        <li><button class="link-btn" type="button" on:click=move |_| bridge::open_url(u.get_value())>
                            {trf("links.search_on", &[("site", site)])}
                        </button></li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}
