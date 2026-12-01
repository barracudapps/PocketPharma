//! Rust side of `js/bridge.js`.
#![allow(non_snake_case)]

use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/bridge.js")]
extern "C" {
    pub fn isTauri() -> bool;
    #[wasm_bindgen(catch)]
    async fn appInfo() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn vaultRead() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn vaultWrite(blob: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn vaultWipe() -> Result<JsValue, JsValue>;
    pub fn prefGet(k: &str) -> Option<String>;
    pub fn prefSet(k: &str, v: &str);
    #[wasm_bindgen(catch)]
    async fn saveTextFile(name: &str, content: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn openTextFile() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn pickImage() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn detectBarcodeInImage(data_url: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn scanBarcode(hint: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn openUrl(url: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn copyText(t: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn readClipboard() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn requestNotificationPermission() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn scheduleReminders(json: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn getPosition() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn geocode(q: &str, lang: &str) -> Result<JsValue, JsValue>;
    pub fn mapInit(el_id: &str, lat: f64, lon: f64) -> bool;
    pub fn mapDestroy();
    pub fn mapFocus(lat: f64, lon: f64);
    #[wasm_bindgen(catch)]
    async fn mapSearch(
        categories: &str,
        lat: f64,
        lon: f64,
        radius: u32,
    ) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn fetchBytes(path: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn cimaPhoto(cn: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn productLookup(ean13: &str, hosts: JsValue, fields: &str) -> Result<JsValue, JsValue>;
    pub fn browserLanguage() -> String;
    pub fn lastActivityMs() -> f64;
    pub fn onUpdateReady(cb: &Closure<dyn FnMut(String)>);
    #[wasm_bindgen(catch)]
    async fn restartApp() -> Result<JsValue, JsValue>;
    pub fn setDocumentLang(l: &str);
    pub fn setTheme(t: &str);
    pub fn focusById(id: &str);
    pub fn scrollTop();
    pub fn announce(msg: &str);
    pub fn registerServiceWorker();
    pub fn beep(accent: bool);
    #[wasm_bindgen(catch)]
    async fn openSms(number: &str, body: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = keepAwake)]
    fn keep_awake_js(on: bool) -> js_sys::Promise;
}

fn js_string(v: JsValue) -> Option<String> {
    v.as_string()
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct AppInfo {
    pub version: String,
    pub platform: String,
}

pub async fn app_info() -> AppInfo {
    match appInfo().await {
        Ok(v) => AppInfo {
            version: js_sys::Reflect::get(&v, &"version".into())
                .ok()
                .and_then(js_string)
                .unwrap_or_default(),
            platform: js_sys::Reflect::get(&v, &"platform".into())
                .ok()
                .and_then(js_string)
                .unwrap_or_default(),
        },
        Err(_) => AppInfo::default(),
    }
}

pub async fn vault_read() -> Result<Option<String>, String> {
    vaultRead()
        .await
        .map(js_string)
        .map_err(|e| format!("{e:?}"))
}
pub async fn vault_write(blob: &str) -> Result<(), String> {
    vaultWrite(blob)
        .await
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}
pub async fn vault_wipe() -> Result<(), String> {
    vaultWipe().await.map(|_| ()).map_err(|e| format!("{e:?}"))
}
pub async fn save_text_file(name: &str, content: &str) -> bool {
    saveTextFile(name, content)
        .await
        .map(|v| v.is_truthy())
        .unwrap_or(false)
}
pub async fn open_text_file() -> Option<String> {
    openTextFile().await.ok().and_then(js_string)
}
/// JPEG data URL of a photo, downscaled.
pub async fn pick_image() -> Option<String> {
    pickImage().await.ok().and_then(js_string)
}
pub async fn detect_barcode_in_image(data_url: &str) -> Option<String> {
    detectBarcodeInImage(data_url)
        .await
        .ok()
        .and_then(js_string)
}
pub enum Scan {
    Code(String),
    Cancelled,
    Unsupported,
}
pub async fn scan_barcode(hint: &str) -> Scan {
    match scanBarcode(hint).await.ok().and_then(js_string) {
        Some(s) if s == "__unsupported__" => Scan::Unsupported,
        Some(s) => Scan::Code(s),
        None => Scan::Cancelled,
    }
}
pub fn open_url(url: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let _ = openUrl(&url).await;
    });
}
pub async fn copy_text(t: &str) -> bool {
    copyText(t).await.map(|v| v.is_truthy()).unwrap_or(false)
}
pub async fn read_clipboard() -> Option<String> {
    readClipboard().await.ok().and_then(js_string)
}
pub async fn request_notification_permission() -> bool {
    requestNotificationPermission()
        .await
        .map(|v| v.is_truthy())
        .unwrap_or(false)
}
pub async fn schedule_reminders(json: &str) {
    let _ = scheduleReminders(json).await;
}
fn pair(v: JsValue) -> Option<(f64, f64)> {
    let a: js_sys::Array = v.dyn_into().ok()?;
    Some((a.get(0).as_f64()?, a.get(1).as_f64()?))
}
pub async fn get_position() -> Option<(f64, f64)> {
    getPosition().await.ok().and_then(pair)
}
pub async fn geocode_address(q: &str, lang: &str) -> Option<(f64, f64)> {
    geocode(q, lang).await.ok().and_then(pair)
}
pub async fn map_search(categories: &str, lat: f64, lon: f64, radius: u32) -> Option<String> {
    mapSearch(categories, lat, lon, radius)
        .await
        .ok()
        .and_then(js_string)
}
pub async fn fetch_bytes(path: &str) -> Option<Vec<u8>> {
    let v = fetchBytes(path).await.ok()?;
    if v.is_null() || v.is_undefined() {
        return None;
    }
    Some(js_sys::Uint8Array::new(&v).to_vec())
}
pub fn restart_app() {
    wasm_bindgen_futures::spawn_local(async {
        let _ = restartApp().await;
    });
}

/// Official pack photo from AEMPS CIMA (Spanish national code), as a JPEG data URL.
pub async fn cima_photo(cn: &str) -> Option<String> {
    cimaPhoto(cn).await.ok().and_then(js_string)
}

/// Open Food Facts family look-up (raw JSON of the first database that knows the code).
pub async fn product_lookup(ean13: &str) -> Option<String> {
    let hosts = js_sys::Array::new();
    for h in pp_core::offlookup::HOSTS {
        hosts.push(&JsValue::from_str(h));
    }
    productLookup(ean13, hosts.into(), pp_core::offlookup::FIELDS)
        .await
        .ok()
        .and_then(js_string)
}

/// Keep the screen on (CPR metronome); best effort.
pub fn keepAwake(on: bool) {
    let p = keep_awake_js(on);
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
    });
}

/// Open the messaging app with a pre-filled SMS (the user sends it).
pub fn open_sms(number: String, body: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let _ = openSms(&number, &body).await;
    });
}

// ---- Health stores (Health Connect / HealthKit): local, opt-in, via the pp-health plugin.

#[wasm_bindgen(module = "/js/bridge.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn healthStatus() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn healthRequest(kinds_json: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn healthRead(kinds_json: &str, days: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn healthWriteWeight(kg: f64, time_ms: f64) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn healthOpenSettings() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn healthOpenStore() -> Result<JsValue, JsValue>;
}

/// Answer of the plugin's `status` / `request_permissions`.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct HealthStatus {
    /// `available`, `not_installed`, `update_required` or `unsupported` (empty before the first answer).
    pub state: String,
    /// `health_connect`, `healthkit` or `none`.
    pub store: String,
    /// Medical records (FHIR) can be read on this phone.
    pub records: bool,
    /// Permission kinds in force: `weight_read`, `height_read`, `weight_write`, `records_read`.
    pub granted: Vec<String>,
}

impl HealthStatus {
    pub fn is_available(&self) -> bool {
        self.state == "available"
    }
    pub fn has(&self, kind: &str) -> bool {
        self.granted.iter().any(|k| k == kind)
    }
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct HealthSample {
    /// Epoch milliseconds.
    pub ms: f64,
    /// kg (weight) or cm (height).
    pub value: f64,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct HealthData {
    pub weights: Vec<HealthSample>,
    pub heights: Vec<HealthSample>,
    /// FHIR resources as JSON text.
    pub records: Vec<String>,
}

pub async fn health_status() -> HealthStatus {
    healthStatus()
        .await
        .ok()
        .and_then(js_string)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Ask the OS for the permissions behind `kinds`; the answer is the new status.
pub async fn health_request(kinds: &[&str]) -> Option<HealthStatus> {
    let json = serde_json::to_string(kinds).ok()?;
    let s = healthRequest(&json).await.ok().and_then(js_string)?;
    serde_json::from_str(&s).ok()
}

pub async fn health_read(kinds: &[&str], days: u32) -> Option<HealthData> {
    let json = serde_json::to_string(kinds).ok()?;
    let s = healthRead(&json, days).await.ok().and_then(js_string)?;
    serde_json::from_str(&s).ok()
}

pub async fn health_write_weight(kg: f64, time_ms: f64) -> bool {
    healthWriteWeight(kg, time_ms)
        .await
        .map(|v| v.is_truthy())
        .unwrap_or(false)
}

pub fn health_open_settings() {
    wasm_bindgen_futures::spawn_local(async {
        let _ = healthOpenSettings().await;
    });
}

pub fn health_open_store() {
    wasm_bindgen_futures::spawn_local(async {
        let _ = healthOpenStore().await;
    });
}
