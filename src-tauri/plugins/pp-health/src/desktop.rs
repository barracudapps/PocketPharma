//! Desktop: there is no health store. `status` says so, the rest refuses.

use serde::de::DeserializeOwned;
use serde_json::json;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::{Error, Json, Result};

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> Result<Health<R>> {
    Ok(Health(std::marker::PhantomData))
}

pub struct Health<R: Runtime>(std::marker::PhantomData<fn() -> R>);

impl<R: Runtime> Health<R> {
    pub async fn status(&self) -> Result<Json> {
        Ok(json!({
            "state": "unsupported",
            "store": "none",
            "records": false,
            "granted": [],
        }))
    }
    pub async fn request_permissions(&self, _kinds: Vec<String>) -> Result<Json> {
        Err(Error::Unsupported)
    }
    pub async fn read(&self, _kinds: Vec<String>, _days: u32) -> Result<Json> {
        Err(Error::Unsupported)
    }
    pub async fn write_weight(&self, _kg: f64, _time_ms: i64) -> Result<Json> {
        Err(Error::Unsupported)
    }
    pub async fn open_settings(&self) -> Result<Json> {
        Err(Error::Unsupported)
    }
    pub async fn open_store(&self) -> Result<Json> {
        Err(Error::Unsupported)
    }
}
