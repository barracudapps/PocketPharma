//! PocketPharma Tauri 2 shell: encrypted-vault file I/O, native dialogs,
//! reminders (notifications), geolocation, auto-update (desktop).
//!
//! The UI (Leptos/WASM) talks to these commands through
//! `window.__TAURI__.core.invoke`.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};
use tauri_plugin_notification::NotificationExt;

const VAULT_FILE: &str = "vault.ppv";
const VAULT_TMP: &str = "vault.ppv.tmp";
const MAX_IMPORT_BYTES: u64 = 50 * 1024 * 1024;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const REMINDER_CHANNEL: &str = "reminders";

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---------------------------------------------------------------- vault ----

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(err)?;
    std::fs::create_dir_all(&dir).map_err(err)?;
    Ok(dir)
}

#[tauri::command]
fn vault_read(app: AppHandle) -> Result<Option<String>, String> {
    let path = data_dir(&app)?.join(VAULT_FILE);
    match std::fs::read_to_string(&path) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(err(e)),
    }
}

/// Atomic write: tmp file + fsync + rename. No other copy is kept.
#[tauri::command]
fn vault_write(app: AppHandle, blob: String) -> Result<(), String> {
    let dir = data_dir(&app)?;
    let tmp = dir.join(VAULT_TMP);
    let dst = dir.join(VAULT_FILE);
    {
        let mut f = std::fs::File::create(&tmp).map_err(err)?;
        f.write_all(blob.as_bytes()).map_err(err)?;
        f.sync_all().map_err(err)?;
    }
    if let Err(e) = std::fs::rename(&tmp, &dst) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err(e));
    }
    // Best effort: persist the directory entry (not possible on Windows).
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(&dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

fn shred(path: &std::path::Path) -> std::io::Result<()> {
    let len = match std::fs::metadata(path) {
        Ok(m) => m.len() as usize,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    {
        let mut f = std::fs::OpenOptions::new().write(true).open(path)?;
        let mut buf = vec![0u8; 64 * 1024];
        let mut left = len;
        while left > 0 {
            let n = left.min(buf.len());
            getrandom::fill(&mut buf[..n]).map_err(|e| std::io::Error::other(e.to_string()))?;
            f.write_all(&buf[..n])?;
            left -= n;
        }
        f.sync_all()?;
    }
    std::fs::remove_file(path)
}

/// Remove regular files (not sub-directories: the webview keeps its own data
/// there) directly inside `dir`, overwriting them first.
fn shred_dir_files(dir: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            let _ = shred(&entry.path());
        }
    }
}

#[tauri::command]
fn vault_wipe(app: AppHandle) -> Result<(), String> {
    let dir = data_dir(&app)?;
    let mut first_err: Option<String> = None;
    for name in [VAULT_FILE, VAULT_TMP] {
        if let Err(e) = shred(&dir.join(name)) {
            first_err.get_or_insert(err(e));
        }
    }
    shred_dir_files(&dir);
    if let Ok(cache) = app.path().app_cache_dir() {
        shred_dir_files(&cache);
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

// ------------------------------------------------------------- app info ----

#[derive(Serialize)]
struct AppInfo {
    version: String,
    platform: String,
}

#[tauri::command]
fn app_info(app: AppHandle) -> AppInfo {
    let platform = if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    AppInfo {
        version: app.package_info().version.to_string(),
        platform: platform.into(),
    }
}

// ----------------------------------------------------------- file dialogs ----

#[tauri::command]
async fn save_text_file(
    app: AppHandle,
    suggested_name: String,
    content: String,
) -> Result<Option<String>, String> {
    let dialog_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .set_file_name(suggested_name)
            .blocking_save_file()
    })
    .await
    .map_err(err)?;
    let Some(path) = picked else { return Ok(None) };
    let shown = path.to_string();
    // The fs plugin handles plain paths (desktop) and content:// URIs (Android).
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    let mut file = app.fs().open(path, opts).map_err(err)?;
    file.write_all(content.as_bytes()).map_err(err)?;
    file.flush().map_err(err)?;
    Ok(Some(shown))
}

#[tauri::command]
async fn open_text_file(app: AppHandle) -> Result<Option<String>, String> {
    let dialog_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        dialog_app.dialog().file().blocking_pick_file()
    })
    .await
    .map_err(err)?;
    let Some(path) = picked else { return Ok(None) };
    let mut opts = OpenOptions::new();
    opts.read(true);
    let file = app.fs().open(path, opts).map_err(err)?;
    let mut buf = Vec::new();
    file.take(MAX_IMPORT_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(err)?;
    if buf.len() as u64 > MAX_IMPORT_BYTES {
        return Err("file too large (max 50 MB)".into());
    }
    String::from_utf8(buf)
        .map(Some)
        .map_err(|_| "file is not valid UTF-8 text".into())
}

// ------------------------------------------------------------ notifications ----

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ReminderIn {
    #[cfg_attr(desktop, allow(dead_code))]
    id: i32,
    /// Unix epoch milliseconds (absolute).
    #[serde(alias = "at_ms")]
    at_ms: i64,
    title: String,
    body: String,
}

/// Desktop only: one sleeping task per pending reminder.
#[derive(Default)]
#[cfg_attr(mobile, allow(dead_code))]
struct DesktopReminders(Mutex<Vec<tauri::async_runtime::JoinHandle<()>>>);

#[tauri::command]
fn notify_now(app: AppHandle, title: String, body: String) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(err)
}

#[tauri::command]
fn ensure_notification_permission(app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_notification::PermissionState;
    let n = app.notification();
    let mut state = n.permission_state().map_err(err)?;
    if state != PermissionState::Granted {
        state = n.request_permission().map_err(err)?;
    }
    Ok(state == PermissionState::Granted)
}

#[cfg(mobile)]
#[tauri::command]
fn schedule_reminders(
    app: AppHandle,
    _state: State<'_, DesktopReminders>,
    reminders: Vec<ReminderIn>,
) -> Result<(), String> {
    use tauri_plugin_notification::Schedule;
    let n = app.notification();
    n.cancel_all().map_err(err)?;
    let now_ms = now_ms();
    for r in reminders.into_iter().filter(|r| r.at_ms > now_ms) {
        let date = time::OffsetDateTime::from_unix_timestamp_nanos(r.at_ms as i128 * 1_000_000)
            .map_err(err)?;
        let b = n
            .builder()
            .id(r.id)
            .title(r.title)
            .body(r.body)
            .schedule(Schedule::At {
                date,
                repeating: false,
                allow_while_idle: true,
            });
        #[cfg(target_os = "android")]
        let b = b.channel_id(REMINDER_CHANNEL);
        b.show().map_err(err)?;
    }
    Ok(())
}

#[cfg(desktop)]
#[tauri::command]
fn schedule_reminders(
    app: AppHandle,
    state: State<'_, DesktopReminders>,
    reminders: Vec<ReminderIn>,
) -> Result<(), String> {
    let mut tasks = state.0.lock().map_err(err)?;
    for t in tasks.drain(..) {
        t.abort();
    }
    let now = now_ms();
    for r in reminders.into_iter().filter(|r| r.at_ms > now) {
        let app = app.clone();
        let wait = std::time::Duration::from_millis((r.at_ms - now) as u64);
        tasks.push(tauri::async_runtime::spawn(async move {
            tokio::time::sleep(wait).await;
            if let Err(e) = app
                .notification()
                .builder()
                .title(r.title)
                .body(r.body)
                .show()
            {
                log::warn!("reminder notification failed: {e}");
            }
        }));
    }
    Ok(())
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// -------------------------------------------------------------- geolocation ----

#[cfg(mobile)]
#[tauri::command]
async fn get_position(app: AppHandle) -> Result<(f64, f64), String> {
    use tauri::plugin::PermissionState;
    use tauri_plugin_geolocation::{GeolocationExt, PositionOptions};
    tauri::async_runtime::spawn_blocking(move || {
        let geo = app.geolocation();
        let perms = geo.request_permissions(None).map_err(err)?;
        if perms.location != PermissionState::Granted
            && perms.coarse_location != PermissionState::Granted
        {
            return Err("permission denied".to_string());
        }
        let pos = geo
            .get_current_position(Some(PositionOptions {
                enable_high_accuracy: false,
                timeout: 15_000,
                maximum_age: 300_000,
            }))
            .map_err(err)?;
        Ok((pos.coords.latitude, pos.coords.longitude))
    })
    .await
    .map_err(err)?
}

#[cfg(desktop)]
#[tauri::command]
async fn get_position() -> Result<(f64, f64), String> {
    Err("unsupported".into())
}

// ---------------------------------------------------------------- restart ----

#[cfg(desktop)]
#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart()
}

#[cfg(mobile)]
#[tauri::command]
fn restart_app() -> Result<(), String> {
    Err("unsupported".into())
}

// ----------------------------------------------------------------- updater ----

#[cfg(desktop)]
async fn check_for_update(app: AppHandle) {
    use tauri::Emitter;
    use tauri_plugin_updater::UpdaterExt;
    let result: Result<(), tauri_plugin_updater::Error> = async {
        let Some(update) = app.updater()?.check().await? else {
            return Ok(());
        };
        let version = update.version.clone();
        update.download_and_install(|_, _| {}, || {}).await?;
        let _ = app.emit("update-ready", serde_json::json!({ "version": version }));
        Ok(())
    }
    .await;
    if let Err(e) = result {
        log::warn!("update check failed: {e}");
    }
}

// --------------------------------------------------------------------- run ----

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .manage(DesktopReminders::default())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_pp_health::init());

    #[cfg(mobile)]
    let builder = builder
        .plugin(tauri_plugin_barcode_scanner::init())
        .plugin(tauri_plugin_geolocation::init());

    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    builder
        .setup(|app| {
            #[cfg(target_os = "android")]
            {
                use tauri_plugin_notification::{Channel, Importance};
                let ch = Channel::builder(REMINDER_CHANNEL, "Reminders")
                    .description("Medication reminders")
                    .importance(Importance::High)
                    .build();
                if let Err(e) = app.notification().create_channel(ch) {
                    log::warn!("could not create notification channel: {e}");
                }
            }
            #[cfg(desktop)]
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(check_for_update(handle));
            }
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            vault_read,
            vault_write,
            vault_wipe,
            app_info,
            save_text_file,
            open_text_file,
            schedule_reminders,
            notify_now,
            ensure_notification_permission,
            get_position,
            restart_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PocketPharma");
}
