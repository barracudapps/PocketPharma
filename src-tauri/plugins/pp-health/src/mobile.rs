//! Mobile: forwards to the Kotlin (`HealthPlugin`) or Swift (`HealthPlugin`) class.

use serde::{de::DeserializeOwned, Serialize};
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::{Json, Result};

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "com.barracudapps.pocketpharma.health";

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_pp_health);

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> Result<Health<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin(PLUGIN_IDENTIFIER, "HealthPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_pp_health)?;
    Ok(Health(handle))
}

pub struct Health<R: Runtime>(PluginHandle<R>);

#[derive(Serialize)]
struct Empty {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Kinds {
    kinds: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadArgs {
    kinds: Vec<String>,
    days: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WriteWeight {
    kg: f64,
    time_ms: i64,
}

impl<R: Runtime> Health<R> {
    pub async fn status(&self) -> Result<Json> {
        Ok(self.0.run_mobile_plugin_async("status", Empty {}).await?)
    }
    pub async fn request_permissions(&self, kinds: Vec<String>) -> Result<Json> {
        Ok(self
            .0
            .run_mobile_plugin_async("requestHealthPermissions", Kinds { kinds })
            .await?)
    }
    pub async fn read(&self, kinds: Vec<String>, days: u32) -> Result<Json> {
        Ok(self
            .0
            .run_mobile_plugin_async("read", ReadArgs { kinds, days })
            .await?)
    }
    pub async fn write_weight(&self, kg: f64, time_ms: i64) -> Result<Json> {
        Ok(self
            .0
            .run_mobile_plugin_async("writeWeight", WriteWeight { kg, time_ms })
            .await?)
    }
    pub async fn open_settings(&self) -> Result<Json> {
        Ok(self
            .0
            .run_mobile_plugin_async("openSettings", Empty {})
            .await?)
    }
    pub async fn open_store(&self) -> Result<Json> {
        Ok(self
            .0
            .run_mobile_plugin_async("openStore", Empty {})
            .await?)
    }
}
