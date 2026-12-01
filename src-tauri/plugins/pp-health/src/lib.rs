//! PocketPharma health-store plugin.
//!
//! Local exchange with the phone's own health store, only on the user's
//! request and only for the data types the user switched on in the app:
//!
//! * Android: Health Connect (`androidx.health.connect:connect-client`), plus
//!   its medical records (FHIR) API when the phone supports it.
//! * iOS: HealthKit (body mass, height, clinical records).
//! * Desktop: every command answers "unsupported" and the UI hides the options.
//!
//! The plugin never opens a network connection and never runs in the
//! background. See `docs/technical/health-integrations.md`.
//!
//! JSON contract (camelCase), shared by Kotlin, Swift and the UI bridge:
//!
//! * `status` -> `{ state, store, records, granted }` where `state` is
//!   `available | not_installed | update_required | unsupported`, `store` is
//!   `health_connect | healthkit | none`, `records` says medical records can be
//!   read, `granted` lists the permission kinds in force.
//! * `request_permissions { kinds }` -> same shape as `status`.
//! * `read { kinds, days }` -> `{ weights: [{ ms, value }], heights: [...],
//!   records: [<FHIR resource JSON string>] }` (kg, cm, epoch milliseconds).
//! * `write_weight { kg, timeMs }` -> `{ ok: true }`.
//!
//! Permission kinds: `weight_read`, `height_read`, `weight_write`, `records_read`.

use serde_json::Value;
use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

mod commands;
#[cfg(desktop)]
mod desktop;
mod error;
#[cfg(mobile)]
mod mobile;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Health;
#[cfg(mobile)]
use mobile::Health;

/// Access to the health plugin from an `AppHandle`.
pub trait HealthExt<R: Runtime> {
    fn pp_health(&self) -> &Health<R>;
}

impl<R: Runtime, T: Manager<R>> HealthExt<R> for T {
    fn pp_health(&self) -> &Health<R> {
        self.state::<Health<R>>().inner()
    }
}

/// Plain JSON answer of every command.
pub type Json = Value;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("pp-health")
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::request_permissions,
            commands::read,
            commands::write_weight,
            commands::open_settings,
            commands::open_store,
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let health = mobile::init(app, api)?;
            #[cfg(desktop)]
            let health = desktop::init(app, api)?;
            app.manage(health);
            Ok(())
        })
        .build()
}
