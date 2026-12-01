use tauri::{command, AppHandle, Runtime};

use crate::{HealthExt, Json, Result};

#[command]
pub(crate) async fn status<R: Runtime>(app: AppHandle<R>) -> Result<Json> {
    app.pp_health().status().await
}

#[command]
pub(crate) async fn request_permissions<R: Runtime>(
    app: AppHandle<R>,
    kinds: Vec<String>,
) -> Result<Json> {
    app.pp_health().request_permissions(kinds).await
}

#[command]
pub(crate) async fn read<R: Runtime>(
    app: AppHandle<R>,
    kinds: Vec<String>,
    days: Option<u32>,
) -> Result<Json> {
    app.pp_health().read(kinds, days.unwrap_or(365)).await
}

#[command]
pub(crate) async fn write_weight<R: Runtime>(
    app: AppHandle<R>,
    kg: f64,
    time_ms: i64,
) -> Result<Json> {
    app.pp_health().write_weight(kg, time_ms).await
}

#[command]
pub(crate) async fn open_settings<R: Runtime>(app: AppHandle<R>) -> Result<Json> {
    app.pp_health().open_settings().await
}

#[command]
pub(crate) async fn open_store<R: Runtime>(app: AppHandle<R>) -> Result<Json> {
    app.pp_health().open_store().await
}
