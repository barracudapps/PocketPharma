// PocketPharma platform bridge.
// One small JS surface used by the Rust/WASM UI. Inside Tauri it calls the
// native commands (src-tauri/src/lib.rs); in a browser it falls back to web
// APIs (IndexedDB, BarcodeDetector, Notification, Geolocation).

const T = () => (typeof window !== "undefined" ? window.__TAURI__ : undefined);
export function isTauri() { return !!(T() && T().core); }
async function invoke(cmd, args) { return T().core.invoke(cmd, args || {}); }

let platformCache = null;
export async function appInfo() {
  if (platformCache) return platformCache;
  if (isTauri()) {
    try { platformCache = await invoke("app_info"); return platformCache; } catch (e) { console.warn(e); }
  }
  platformCache = { version: (window.PP_VERSION || "1.0.0"), platform: "web" };
  return platformCache;
}
export async function isMobile() {
  const i = await appInfo();
  return i.platform === "android" || i.platform === "ios";
}

// ------------------------------------------------------------------ storage
const DB = "pocketpharma", STORE = "kv";
function idb() {
  return new Promise((res, rej) => {
    const r = indexedDB.open(DB, 1);
    r.onupgradeneeded = () => r.result.createObjectStore(STORE);
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}
async function idbDo(mode, fn) {
  const db = await idb();
  return new Promise((res, rej) => {
    const tx = db.transaction(STORE, mode);
    const req = fn(tx.objectStore(STORE));
    tx.oncomplete = () => { db.close(); res(req && req.result); };
    tx.onerror = () => { db.close(); rej(tx.error); };
  });
}
export async function vaultRead() {
  if (isTauri()) return (await invoke("vault_read")) ?? null;
  return (await idbDo("readonly", (s) => s.get("vault"))) ?? null;
}
export async function vaultWrite(blob) {
  if (isTauri()) return invoke("vault_write", { blob });
  await idbDo("readwrite", (s) => s.put(blob, "vault"));
}
export async function vaultWipe() {
  if (isTauri()) { await invoke("vault_wipe"); }
  else {
    try {
      const old = await idbDo("readonly", (s) => s.get("vault"));
      if (old) await idbDo("readwrite", (s) => s.put("x".repeat(old.length), "vault"));
    } catch (_) {}
    await idbDo("readwrite", (s) => s.clear());
    await new Promise((res) => { const r = indexedDB.deleteDatabase(DB); r.onsuccess = r.onerror = r.onblocked = () => res(); });
  }
  try { localStorage.clear(); sessionStorage.clear(); } catch (_) {}
  if (window.caches) { try { for (const k of await caches.keys()) await caches.delete(k); } catch (_) {} }
}
export function prefGet(k) { try { return localStorage.getItem("pp." + k); } catch (_) { return null; } }
export function prefSet(k, v) { try { localStorage.setItem("pp." + k, v); } catch (_) {} }

// ------------------------------------------------------------------ files
export async function saveTextFile(name, content) {
  if (isTauri()) {
    try { return !!(await invoke("save_text_file", { suggestedName: name, content })); }
    catch (e) { console.warn("save_text_file", e); }
  }
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([content], { type: "text/plain" }));
  a.download = name;
  document.body.appendChild(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 4000);
  return true;
}
function pickFile(accept, capture) {
  return new Promise((res) => {
    const i = document.createElement("input");
    i.type = "file"; i.accept = accept;
    if (capture) i.setAttribute("capture", "environment");
    i.style.display = "none";
    i.onchange = () => { res(i.files && i.files[0] ? i.files[0] : null); i.remove(); };
    i.addEventListener("cancel", () => { res(null); i.remove(); });
    document.body.appendChild(i); i.click();
  });
}
export async function openTextFile() {
  if (isTauri() && !(await isMobile())) {
    try { return (await invoke("open_text_file")) ?? null; } catch (e) { console.warn(e); }
  }
  const f = await pickFile(".ppt,.pph,.ppa,.ppu,.ppv,.txt,.json,text/plain,application/json", false);
  if (!f) return null;
  if (f.size > 50 * 1024 * 1024) return null;
  return await f.text();
}

/// Photo of a box: returns a downscaled JPEG data URL (max 1280 px), or null.
export async function pickImage() {
  const f = await pickFile("image/*", true);
  if (!f) return null;
  const url = URL.createObjectURL(f);
  try {
    const img = await new Promise((res, rej) => { const i = new Image(); i.onload = () => res(i); i.onerror = rej; i.src = url; });
    const max = 1280, s = Math.min(1, max / Math.max(img.width, img.height));
    const c = document.createElement("canvas");
    c.width = Math.round(img.width * s); c.height = Math.round(img.height * s);
    c.getContext("2d").drawImage(img, 0, 0, c.width, c.height);
    return c.toDataURL("image/jpeg", 0.72);
  } finally { URL.revokeObjectURL(url); }
}

// ------------------------------------------------------------------ barcodes
const FORMATS_WEB = ["qr_code", "ean_13", "ean_8", "data_matrix", "code_128", "code_39", "upc_a"];
// Code 39 (PZN allemande, bollino italien) : on préfixe l'identifiant AIM « ]A0 »
// pour que le parseur sache qu'un Code 32 purement numérique est possible.
function withSymbology(format, value) {
  if (value == null) return value;
  return /^code_?39$/i.test(String(format || "")) ? "]A0" + value : value;
}
export function canDetectBarcodes() { return "BarcodeDetector" in window; }

export async function detectBarcodeInImage(dataUrl) {
  if (!canDetectBarcodes()) return null;
  try {
    const img = await new Promise((res, rej) => { const i = new Image(); i.onload = () => res(i); i.onerror = rej; i.src = dataUrl; });
    const d = new BarcodeDetector({ formats: FORMATS_WEB });
    const r = await d.detect(img);
    const best = r.find((x) => x.format === "data_matrix") || r[0];
    return best ? withSymbology(best.format, best.rawValue) : null;
  } catch (e) { console.warn(e); return null; }
}

/// Live scan. Mobile app: native scanner plugin. Elsewhere: camera + BarcodeDetector overlay.
export async function scanBarcode(hint) {
  if (isTauri() && (await isMobile())) {
    try {
      const perm = await invoke("plugin:barcode-scanner|request_permissions");
      if (perm && (perm === "denied" || perm.camera === "denied")) return null;
      // Le scanner plein écran n'a pas de bouton Annuler : le retour Android doit
      // l'annuler au lieu de fermer l'app. Une entrée d'historique fait passer
      // le retour par la WebView (popstate), d'où l'appel à `cancel`.
      let backed = false;
      const onPop = () => { backed = true; invoke("plugin:barcode-scanner|cancel").catch(() => {}); };
      scanPop = true; // le pop qui suivra (retour ou fin du scan) n'est pas un « retour » de page
      history.pushState({ ppScan: true }, "");
      window.addEventListener("popstate", onPop);
      let r;
      try {
        r = await invoke("plugin:barcode-scanner|scan", {
          windowed: false, formats: ["QR_CODE", "EAN_13", "EAN_8", "DATA_MATRIX", "CODE_128", "CODE_39", "UPC_A"],
        });
      } finally {
        window.removeEventListener("popstate", onPop);
        if (!backed) history.back();
      }
      return r && r.content ? withSymbology(r.format, r.content) : null;
    } catch (e) { console.warn("scan", e); return null; }
  }
  if (!canDetectBarcodes() || !navigator.mediaDevices) return "__unsupported__";
  return new Promise(async (resolve) => {
    let stream;
    const ov = document.createElement("div");
    ov.className = "scan-overlay";
    ov.setAttribute("role", "dialog");
    ov.setAttribute("aria-modal", "true");
    ov.innerHTML = `<video playsinline muted></video><div class="scan-frame"></div><p class="scan-hint"></p><button class="btn btn-light scan-close" type="button">✕</button>`;
    ov.querySelector(".scan-hint").textContent = hint || "";
    document.body.appendChild(ov);
    let done = false;
    const finish = (v) => {
      if (done) return; done = true;
      if (stream) stream.getTracks().forEach((t) => t.stop());
      ov.remove(); resolve(v);
    };
    ov.querySelector(".scan-close").onclick = () => finish(null);
    ov.addEventListener("keydown", (e) => { if (e.key === "Escape") finish(null); });
    ov.querySelector(".scan-close").focus();
    try {
      stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" } });
      const v = ov.querySelector("video");
      v.srcObject = stream; await v.play();
      const det = new BarcodeDetector({ formats: FORMATS_WEB });
      const loop = async () => {
        if (done) return;
        try {
          const r = await det.detect(v);
          if (r.length) { const best = r.find((x) => x.format === "data_matrix") || r[0]; return finish(withSymbology(best.format, best.rawValue)); }
        } catch (_) {}
        setTimeout(loop, 180);
      };
      loop();
    } catch (e) { console.warn(e); finish("__unsupported__"); }
  });
}

// ------------------------------------------------------------------ links
export async function openUrl(url) {
  if (isTauri()) {
    try { await invoke("plugin:opener|open_url", { url }); return; } catch (e) { console.warn(e); }
  }
  if (/^(tel|mailto|sms|geo):/.test(url)) { window.location.href = url; }
  else { window.open(url, "_blank", "noopener"); }
}
export async function copyText(t) {
  try { await navigator.clipboard.writeText(t); return true; }
  catch (_) {
    const ta = document.createElement("textarea"); ta.value = t; document.body.appendChild(ta);
    ta.select(); let ok = false; try { ok = document.execCommand("copy"); } catch (_) {} ta.remove(); return ok;
  }
}
export async function readClipboard() {
  try { return await navigator.clipboard.readText(); } catch (_) { return null; }
}

// ------------------------------------------------------------------ notifications
let webTimers = [];
export async function requestNotificationPermission() {
  if (isTauri()) { try { return !!(await invoke("ensure_notification_permission")); } catch (e) { console.warn(e); return false; } }
  if (!("Notification" in window)) return false;
  if (Notification.permission === "granted") return true;
  if (Notification.permission === "denied") return false;
  return (await Notification.requestPermission()) === "granted";
}
export async function notifyNow(title, body) {
  if (isTauri()) { try { await invoke("notify_now", { title, body }); } catch (e) { console.warn(e); } return; }
  if ("Notification" in window && Notification.permission === "granted") {
    try {
      const reg = navigator.serviceWorker && (await navigator.serviceWorker.getRegistration());
      if (reg) reg.showNotification(title, { body, icon: "icons/icon-192.png", tag: title });
      else new Notification(title, { body });
    } catch (_) { try { new Notification(title, { body }); } catch (_) {} }
  }
}
/// reminders: JSON array of {id, at_ms, title, body}
export async function scheduleReminders(json) {
  const list = JSON.parse(json);
  if (isTauri()) { try { await invoke("schedule_reminders", { reminders: list }); } catch (e) { console.warn(e); } return; }
  webTimers.forEach(clearTimeout); webTimers = [];
  const now = Date.now();
  for (const r of list) {
    const d = r.at_ms - now;
    if (d > 0 && d < 2 ** 31 - 1) webTimers.push(setTimeout(() => notifyNow(r.title, r.body), d));
  }
}

// ------------------------------------------------------------------ location & map
let positionInFlight = null;
export function getPosition() {
  // One request at a time: a second call while the permission dialog is open
  // shares the first answer instead of stacking another dialog.
  if (!positionInFlight) positionInFlight = getPositionOnce().finally(() => { positionInFlight = null; });
  return positionInFlight;
}
async function getPositionOnce() {
  if (isTauri() && (await isMobile())) {
    // Native plugin only. Never fall back to navigator.geolocation here: on
    // Android the WebView asks for the same permission again, and after two
    // refusals the system answers "denied" instantly, which made the app
    // request it in a loop until it crashed (1.0.3).
    try { const p = await invoke("get_position"); return [p[0], p[1]]; } catch (e) { console.warn(e); return null; }
  }
  return new Promise((res) => {
    if (!navigator.geolocation) return res(null);
    navigator.geolocation.getCurrentPosition(
      (p) => res([p.coords.latitude, p.coords.longitude]),
      () => res(null), { enableHighAccuracy: false, timeout: 12000, maximumAge: 300000 });
  });
}
export async function geocode(q, lang) {
  const u = "https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q=" + encodeURIComponent(q) + "&accept-language=" + encodeURIComponent(lang || "en");
  const ctl = new AbortController();
  setTimeout(() => ctl.abort(), 12000);
  let r;
  try { r = await fetch(u, { headers: { "Accept": "application/json" }, signal: ctl.signal }); } catch (_) { return null; }
  if (!r.ok) return null;
  const j = await r.json();
  return j.length ? [parseFloat(j[0].lat), parseFloat(j[0].lon)] : null;
}

const OVERPASS = ["https://overpass-api.de/api/interpreter", "https://overpass.private.coffee/api/interpreter"];
const CATS = {
  pharmacy: ['nwr["amenity"="pharmacy"]', 'nwr["healthcare"="pharmacy"]'],
  hospital: ['nwr["amenity"="hospital"]', 'nwr["healthcare"="hospital"]'],
  clinic: ['nwr["amenity"="clinic"]', 'nwr["healthcare"="clinic"]', 'nwr["healthcare"="centre"]'],
  doctors: ['nwr["amenity"="doctors"]', 'nwr["healthcare"="doctor"]'],
  dentist: ['nwr["amenity"="dentist"]', 'nwr["healthcare"="dentist"]'],
};
const COLORS = { pharmacy: "#1b8a5a", hospital: "#c0392b", clinic: "#8e44ad", doctors: "#1f6fb2", dentist: "#b9770e" };
let map = null, layer = null, here = null;

function dist(a, b, c, d) {
  const R = 6371, r = Math.PI / 180;
  const x = Math.sin((c - a) * r / 2) ** 2 + Math.cos(a * r) * Math.cos(c * r) * Math.sin((d - b) * r / 2) ** 2;
  return 2 * R * Math.asin(Math.sqrt(x));
}
export function mapInit(elId, lat, lon) {
  if (!window.L) return false;
  const el = document.getElementById(elId);
  if (!el) return false;
  if (map) { map.remove(); map = null; }
  map = L.map(el, { zoomControl: true }).setView([lat, lon], 14);
  L.tileLayer("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png", {
    maxZoom: 19, attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>',
  }).addTo(map);
  layer = L.layerGroup().addTo(map);
  here = L.circleMarker([lat, lon], { radius: 8, color: "#fff", weight: 3, fillColor: "#1f6f63", fillOpacity: 1 }).addTo(map);
  setTimeout(() => map && map.invalidateSize(), 50);
  return true;
}
export function mapDestroy() { if (map) { map.remove(); map = null; layer = null; } }
export function mapFocus(lat, lon) { if (map) map.setView([lat, lon], 17); }

/// Returns JSON array [{name, lat, lon, km, phone, address, category, website, opening_hours}]
export async function mapSearch(categories, lat, lon, radius) {
  const parts = [];
  for (const c of categories.split(",")) for (const q of (CATS[c] || [])) parts.push(`${q}(around:${radius},${lat},${lon});`);
  const query = `[out:json][timeout:25];(${parts.join("")});out center tags 200;`;
  let data = null;
  for (const ep of OVERPASS) {
    try {
      const ctl = new AbortController();
      const timer = setTimeout(() => ctl.abort(), 15000);
      const r = await fetch(ep, { method: "POST", body: "data=" + encodeURIComponent(query), signal: ctl.signal,
        headers: { "Content-Type": "application/x-www-form-urlencoded" } });
      clearTimeout(timer);
      if (r.ok) { data = await r.json(); break; }
    } catch (_) {}
  }
  if (!data) return null;
  const out = [];
  for (const e of data.elements || []) {
    const la = e.lat ?? (e.center && e.center.lat), lo = e.lon ?? (e.center && e.center.lon);
    if (la == null) continue;
    const t = e.tags || {};
    let cat = "clinic";
    for (const c of Object.keys(CATS)) {
      const a = t.amenity, h = t.healthcare;
      if (a === c || h === c || (c === "doctors" && h === "doctor") || (c === "clinic" && h === "centre")) { cat = c; break; }
    }
    const addr = [t["addr:street"], t["addr:housenumber"], t["addr:postcode"], t["addr:city"]].filter(Boolean).join(" ");
    out.push({ name: t.name || "", lat: la, lon: lo, km: dist(lat, lon, la, lo), phone: t.phone || t["contact:phone"] || "",
      address: addr, category: cat, website: t.website || t["contact:website"] || "", opening_hours: t.opening_hours || "", emergency: t.emergency === "yes" });
  }
  out.sort((a, b) => a.km - b.km);
  if (map && layer) {
    layer.clearLayers();
    if (here) here.setLatLng([lat, lon]);
    map.setView([lat, lon], 14);
    for (const p of out) {
      const m = L.circleMarker([p.lat, p.lon], { radius: 7, color: "#fff", weight: 2, fillColor: COLORS[p.category] || "#555", fillOpacity: 0.95 });
      const div = document.createElement("div");
      const b = document.createElement("strong"); b.textContent = p.name || p.category; div.appendChild(b);
      if (p.address) { const s = document.createElement("div"); s.textContent = p.address; div.appendChild(s); }
      if (p.phone) { const s = document.createElement("div"); s.textContent = p.phone; div.appendChild(s); }
      m.bindPopup(div); layer.addLayer(m);
    }
  }
  return JSON.stringify(out);
}

// ------------------------------------------------------------------ misc
export async function fetchBytes(path) {
  try { const r = await fetch(path); if (!r.ok) return null; return new Uint8Array(await r.arrayBuffer()); }
  catch (_) { return null; }
}
export function browserLanguage() { return navigator.language || "en"; }
let lastActivity = Date.now();
["pointerdown", "keydown", "touchstart", "wheel"].forEach((e) => window.addEventListener(e, () => { lastActivity = Date.now(); }, { passive: true }));
export function lastActivityMs() { return lastActivity; }
export function onUpdateReady(cb) {
  if (isTauri() && T().event) T().event.listen("update-ready", (e) => cb((e.payload && e.payload.version) || ""));
}
// ------------------------------------------------------------------ back button
// Le retour Android passe par l'historique de la WebView : tant qu'il y a
// quelque chose à fermer ou une page précédente, une entrée « sentinelle »
// reste dans l'historique et le retour déclenche popstate au lieu de fermer
// l'app. Sur un écran principal sans fenêtre ouverte, la sentinelle est
// retirée : le retour suivant quitte l'app, comme avant.
let backCb = null;      // rappel Rust : page précédente
let pageCanBack = false; // dicté par Rust (historique interne, écran secondaire)
let backArmed = false;   // la sentinelle est dans l'historique
let selfPops = 0;        // pops provoqués ici en retirant la sentinelle
let scanPop = false;     // pop attendu du scanner natif (voir scanBarcode)
let syncQueued = false;
const overlayOpen = () => !!document.querySelector(".modal, .scan-overlay");
function syncBack() {
  syncQueued = false;
  if (scanPop || selfPops > 0) return; // on attend la fin d'un pop en cours
  const want = pageCanBack || overlayOpen();
  if (want && !backArmed) { history.pushState({ ppBack: true }, ""); backArmed = true; }
  else if (!want && backArmed) { backArmed = false; selfPops++; history.back(); }
}
function queueSync() { if (!syncQueued) { syncQueued = true; setTimeout(syncBack, 0); } }
export function setBackPage(canBack) { pageCanBack = !!canBack; queueSync(); }
export function onBack(cb) {
  backCb = cb;
  window.addEventListener("popstate", () => {
    if (scanPop) { scanPop = false; queueSync(); return; }
    if (selfPops > 0) { selfPops--; queueSync(); return; }
    // Revenu sur la sentinelle depuis une entrée plus récente : rien à faire.
    if (history.state && history.state.ppBack) return;
    backArmed = false;
    const modals = document.querySelectorAll(".modal");
    const scan = document.querySelector(".scan-overlay .scan-close");
    if (modals.length) {
      const close = modals[modals.length - 1].querySelector(".modal-head .icon-btn");
      if (close) close.click();
    } else if (scan) {
      scan.click();
    } else if (backCb) {
      backCb();
    }
    queueSync();
  });
  // Une fenêtre modale qui s'ouvre ou se ferme change aussi le besoin de sentinelle.
  new MutationObserver(queueSync).observe(document.body, { childList: true, subtree: true });
}
export async function restartApp() { if (isTauri()) { try { await invoke("restart_app"); } catch (_) {} } else { location.reload(); } }
export function setDocumentLang(l) { document.documentElement.lang = l; }
export function setTheme(t) { document.documentElement.dataset.theme = t; }
export function focusById(id) { const e = document.getElementById(id); if (e) e.focus(); }
export function scrollTop() { window.scrollTo({ top: 0 }); }
export function announce(msg) {
  const r = document.getElementById("sr-live"); if (!r) return;
  r.textContent = ""; setTimeout(() => { r.textContent = msg; }, 30);
}
export function registerServiceWorker() {
  if (!isTauri() && "serviceWorker" in navigator && location.protocol === "https:") {
    navigator.serviceWorker.register("sw.js").catch(() => {});
  }
}

// ------------------------------------------------------------------ official pack photos
// Spain (AEMPS CIMA) publishes photos of packs and dosage forms for many
// authorised medicines. Only called after explicit user consent: the national
// code of the product is sent to cima.aemps.es. Returns a downscaled JPEG
// data URL, or null.
async function fetchJson(url, ms) {
  const ctl = new AbortController(); const t = setTimeout(() => ctl.abort(), ms);
  try { const r = await fetch(url, { signal: ctl.signal, headers: { Accept: "application/json" } }); return r.ok ? await r.json() : null; }
  catch (_) { return null; } finally { clearTimeout(t); }
}
async function imageToJpeg(url, max) {
  const ctl = new AbortController(); const t = setTimeout(() => ctl.abort(), 15000);
  try {
    const r = await fetch(url, { signal: ctl.signal }); if (!r.ok) return null;
    const bmp = await createImageBitmap(await r.blob());
    const s = Math.min(1, max / Math.max(bmp.width, bmp.height));
    const c = document.createElement("canvas");
    c.width = Math.round(bmp.width * s); c.height = Math.round(bmp.height * s);
    const g = c.getContext("2d"); g.fillStyle = "#fff"; g.fillRect(0, 0, c.width, c.height);
    g.drawImage(bmp, 0, 0, c.width, c.height);
    return c.toDataURL("image/jpeg", 0.8);
  } catch (_) { return null; } finally { clearTimeout(t); }
}
export async function cimaPhoto(cn) {
  if (!/^\d{6}$/.test(cn)) return null;
  const j = await fetchJson("https://cima.aemps.es/cima/rest/medicamento?cn=" + cn, 12000);
  const fotos = (j && j.fotos) || [];
  const pick = fotos.find((f) => f.tipo === "materialas") || fotos.find((f) => f.tipo === "formafarmac");
  if (!pick || !/^https:\/\/cima\.aemps\.es\//.test(pick.url)) return null;
  const full = pick.url.replace("/fotos/thumbnails/", "/fotos/full/");
  return (await imageToJpeg(full, 800)) || (await imageToJpeg(pick.url, 800));
}

// ------------------------------------------------------------------ unknown barcode look-up
// Open Food Facts / Open Products Facts / Open Beauty Facts (non-profit, France).
// Only called after explicit user consent; only the barcode number is sent.
// Returns the raw JSON text of the first database that knows the product, or null.
// (Browsers forbid setting User-Agent from fetch; the app origin identifies the client.)
export async function productLookup(ean13, hosts, fields) {
  if (!/^\d{13}$/.test(ean13)) return null;
  for (const h of hosts) {
    if (!/^world\.open(food|products|beauty)facts\.org$/.test(h)) continue;
    const j = await fetchJson("https://" + h + "/api/v2/product/" + ean13 + ".json?fields=" + encodeURIComponent(fields), 12000);
    if (j && j.status === 1 && j.product) return JSON.stringify(j);
  }
  return null;
}

// ---- CPR metronome: short beep + vibration; keep the screen awake.
let audioCtx = null;
export function beep(accent) {
  try {
    audioCtx = audioCtx || new (window.AudioContext || window.webkitAudioContext)();
    if (audioCtx.state === "suspended") audioCtx.resume();
    const o = audioCtx.createOscillator(), g = audioCtx.createGain(), t = audioCtx.currentTime;
    o.frequency.value = accent ? 1320 : 880;
    g.gain.setValueAtTime(0.3, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + 0.08);
    o.connect(g); g.connect(audioCtx.destination);
    o.start(t); o.stop(t + 0.09);
  } catch (_) {}
  try { if (navigator.vibrate) navigator.vibrate(accent ? 90 : 35); } catch (_) {}
}
let wakeLock = null;
export async function keepAwake(on) {
  try {
    if (on && "wakeLock" in navigator && !wakeLock) { wakeLock = await navigator.wakeLock.request("screen"); }
    if (!on && wakeLock) { await wakeLock.release(); wakeLock = null; }
  } catch (_) { wakeLock = null; }
}

// ---- Emergency SMS with a pre-filled body (the user presses "send").
export async function openSms(number, body) {
  const ios = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
  const n = String(number).replace(/[^0-9+]/g, "");
  return openUrl(`sms:${n}${ios ? "&" : "?"}body=${encodeURIComponent(body)}`);
}
