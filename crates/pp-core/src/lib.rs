//! PocketPharma core. Pure Rust, no I/O: compiled natively (tests, Tauri)
//! and to WebAssembly (the UI). See `docs/technical/architecture.md`.

pub mod alerts;
pub mod catalogue;
pub mod crypto;
pub mod dosing;
pub mod emergency;
pub mod fhir;
pub mod firstaid;
pub mod gs1;
pub mod history;
pub mod i18n;
pub mod interactions;
pub mod kb;
pub mod merge;
pub mod model;
pub mod offlookup;
pub mod pharmacovigilance;
pub mod schedule;
pub mod share;
pub mod sideeffects;
pub mod text;

pub use i18n::{t, tf, Lang};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("wrong PIN or password")]
    WrongSecret,
    #[error("unrecognised or unsupported format")]
    Format,
    #[error("the code is corrupted (incomplete copy?)")]
    Corrupted,
    #[error("cryptographic failure")]
    Crypto,
    #[error("serialisation: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    /// i18n key for user-facing messages.
    pub fn key(&self) -> &'static str {
        match self {
            Error::WrongSecret => "error.wrong_secret",
            Error::Format => "error.format",
            Error::Corrupted => "error.corrupted",
            Error::Crypto | Error::Json(_) => "error.generic",
        }
    }
}
