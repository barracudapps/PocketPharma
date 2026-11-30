//! Text codes exchanged between devices: by SMS, e-mail, messaging app,
//! QR code or file. No server is involved.
//!
//! * `PPA1.` anonymised cabinet, patient -> professional
//! * `PPU1.` update, professional -> patient
//! * `PPH1.` household share (partner, family) -> merged on the other side
//! * `PPT1.` full encrypted device transfer (protected by a one-time code)

use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64U;
use base64::Engine;
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::crypto::{self, KdfParams, SealKey};
use crate::model::{Frequency, Regimen, StockItem, Vault};
use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Anonymised,
    ProUpdate,
    Household,
}

impl Kind {
    fn prefix(self) -> &'static str {
        match self {
            Kind::Anonymised => "PPA1.",
            Kind::ProUpdate => "PPU1.",
            Kind::Household => "PPH1.",
        }
    }
}

/// A regimen stripped of identity: the person becomes "A", "B"... with an age.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedRegimen {
    pub person_alias: String,
    pub person_age: Option<u32>,
    pub item_id: Option<String>,
    pub medicine_name: String,
    pub dose: f64,
    pub frequency: Frequency,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub instructions: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Package {
    pub kind: Kind,
    pub created_at: NaiveDateTime,
    /// Only for professional updates: "Dr Martin – GP". Empty otherwise.
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub message: String,
    pub items: Vec<StockItem>,
    #[serde(default)]
    pub regimens: Vec<SharedRegimen>,
}

/// Remove everything that could identify the owner or a specific pack.
pub fn anonymise_item(it: &StockItem) -> StockItem {
    let mut x = it.clone();
    x.notes.clear();
    x.location.clear();
    x.serial.clear();
    x.photo_front = None;
    x.photo_back = None;
    x
}

fn alias(i: usize) -> String {
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    if i < 26 {
        (letters[i] as char).to_string()
    } else {
        format!("P{}", i + 1)
    }
}

/// Patient side: build the anonymised package for a professional.
pub fn anonymised_package(v: &Vault, now: NaiveDateTime, include_regimens: bool) -> Package {
    let today = now.date();
    let mut people: Vec<&str> = vec![];
    let mut regimens = vec![];
    if include_regimens {
        for r in v.regimens.iter().filter(|r| r.is_running(today)) {
            let idx = match people.iter().position(|p| *p == r.person_id) {
                Some(i) => i,
                None => {
                    people.push(&r.person_id);
                    people.len() - 1
                }
            };
            regimens.push(SharedRegimen {
                person_alias: alias(idx),
                person_age: v.person(&r.person_id).and_then(|p| p.age_years(today)),
                item_id: r.item_id.clone(),
                medicine_name: r.medicine_name.clone(),
                dose: r.dose,
                frequency: r.frequency.clone(),
                start: r.start,
                end: r.end,
                instructions: String::new(),
            });
        }
    }
    Package {
        kind: Kind::Anonymised,
        created_at: now,
        from: String::new(),
        message: String::new(),
        items: v.pharmacy.items.iter().map(anonymise_item).collect(),
        regimens,
    }
}

pub fn household_package(v: &Vault, now: NaiveDateTime) -> Package {
    let items = v
        .pharmacy
        .items
        .iter()
        .map(|i| {
            let mut x = i.clone();
            x.photo_front = None;
            x.photo_back = None;
            x
        })
        .collect();
    Package {
        kind: Kind::Household,
        created_at: now,
        from: String::new(),
        message: String::new(),
        items,
        regimens: vec![],
    }
}

pub fn shared_regimen_to_local(
    s: &SharedRegimen,
    person_id: &str,
    item_id: Option<String>,
    prescribed_by: &str,
) -> Regimen {
    Regimen {
        id: crate::model::new_id(),
        person_id: person_id.to_string(),
        item_id,
        medicine_name: s.medicine_name.clone(),
        dose: s.dose,
        frequency: s.frequency.clone(),
        start: s.start,
        end: s.end,
        instructions: s.instructions.clone(),
        prescribed_by: prescribed_by.to_string(),
        active: true,
    }
}

fn checksum(data: &[u8]) -> [u8; 4] {
    let h = Sha256::digest(data);
    [h[0], h[1], h[2], h[3]]
}

pub fn encode(p: &Package) -> Result<String, Error> {
    let json = serde_json::to_vec(p)?;
    let mut body = miniz_oxide::deflate::compress_to_vec(&json, 9);
    let c = checksum(&body);
    body.extend_from_slice(&c);
    Ok(format!("{}{}", p.kind.prefix(), B64U.encode(body)))
}

/// Accepts the code alone or embedded in a longer text (an SMS, an e-mail).
pub fn decode(text: &str) -> Result<Package, Error> {
    let start = ["PPA1.", "PPU1.", "PPH1."]
        .iter()
        .filter_map(|p| text.find(p))
        .min()
        .ok_or(Error::Format)?;
    let code: String = text[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let (prefix, b64) = code.split_at(5);
    let raw = B64U.decode(b64.trim()).map_err(|_| Error::Format)?;
    if raw.len() < 5 {
        return Err(Error::Format);
    }
    let (body, sum) = raw.split_at(raw.len() - 4);
    if checksum(body) != sum {
        return Err(Error::Corrupted);
    }
    let json = miniz_oxide::inflate::decompress_to_vec_with_limit(body, 64 * 1024 * 1024)
        .map_err(|_| Error::Format)?;
    let p: Package = serde_json::from_slice(&json).map_err(|_| Error::Format)?;
    if p.kind.prefix() != prefix {
        return Err(Error::Format);
    }
    Ok(p)
}

/// Rough channel hint: SMS (concatenated, ~1500 chars), QR (~2900 bytes), else e-mail/file.
pub fn fits_sms(code: &str) -> bool {
    code.len() <= 1500
}
pub fn fits_qr(code: &str) -> bool {
    code.len() <= 2900
}

/// QR code as an SVG string (dark modules on white, with quiet zone).
pub fn qr_svg(code: &str) -> Option<String> {
    let q =
        qrcode::QrCode::with_error_correction_level(code.as_bytes(), qrcode::EcLevel::L).ok()?;
    Some(
        q.render::<qrcode::render::svg::Color>()
            .min_dimensions(240, 240)
            .quiet_zone(true)
            .dark_color(qrcode::render::svg::Color("#000000"))
            .light_color(qrcode::render::svg::Color("#ffffff"))
            .build(),
    )
}

// ---------------------------------------------------------------- transfer

const TRANSFER_PREFIX: &str = "PPT1.";
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789"; // no 0/O/1/I/L

/// One-time transfer secret, e.g. "K7QM-2XPA-9RTE-WHCN" (~79 bits).
pub fn new_transfer_secret() -> String {
    let bytes = crypto::random_bytes::<16>();
    let chars: Vec<char> = bytes
        .iter()
        .map(|b| CODE_ALPHABET[(*b as usize) % CODE_ALPHABET.len()] as char)
        .collect();
    chars
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

#[derive(Serialize, Deserialize)]
struct TransferBody {
    transfer_id: String,
    vault: Vault,
}

/// Old device: encrypt the whole vault for transfer. Returns (file content, transfer id).
pub fn export_transfer(v: &Vault, secret: &str) -> Result<(String, String), Error> {
    let id = crate::model::new_id();
    let mut vault = v.clone();
    vault.transfer = None;
    let key = SealKey::create(&normalise_secret(secret), KdfParams::default())?;
    let blob = key.seal(&TransferBody {
        transfer_id: id.clone(),
        vault,
    })?;
    Ok((format!("{TRANSFER_PREFIX}{}", B64U.encode(blob)), id))
}

/// New device: decrypt. Returns the vault and the confirmation code to show.
pub fn import_transfer(file: &str, secret: &str) -> Result<(Vault, String), Error> {
    let body = file
        .trim()
        .strip_prefix(TRANSFER_PREFIX)
        .ok_or(Error::Format)?;
    let blob = String::from_utf8(B64U.decode(body).map_err(|_| Error::Format)?)
        .map_err(|_| Error::Format)?;
    let (t, _): (TransferBody, _) = crypto::open(&blob, &normalise_secret(secret))?;
    Ok((t.vault, confirmation_code(&t.transfer_id)))
}

fn normalise_secret(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase()
}

/// 6-digit code proving the new device decrypted the transfer.
pub fn confirmation_code(transfer_id: &str) -> String {
    let h = Sha256::digest(format!("pocketpharma-transfer-confirm:{transfer_id}").as_bytes());
    let n = u32::from_be_bytes([h[0], h[1], h[2], h[3]]) % 1_000_000;
    format!("{n:06}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::model::*;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 2, 2)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap()
    }

    fn vault() -> Vault {
        let mut v = Vault::new(ProfileKind::Personal, "Jan Peeters", Lang::Nl, now());
        let mut it = StockItem::new("Ibuprofen 400", now());
        it.notes = "for Jan's back".into();
        it.serial = "SN123".into();
        it.quantity = 10.0;
        v.pharmacy.items.push(it.clone());
        v.regimens.push(Regimen {
            id: "r".into(),
            person_id: v.people[0].id.clone(),
            item_id: Some(it.id.clone()),
            medicine_name: it.name.clone(),
            dose: 1.0,
            frequency: Frequency::Daily {
                times: crate::schedule::default_times(2),
            },
            start: now().date(),
            end: None,
            instructions: "after meals".into(),
            prescribed_by: "Dr X".into(),
            active: true,
        });
        v
    }

    #[test]
    fn anonymised_roundtrip_contains_no_identity() {
        let v = vault();
        let p = anonymised_package(&v, now(), true);
        let code = encode(&p).unwrap();
        assert!(code.starts_with("PPA1."));
        let back = decode(&format!("Bonjour docteur, voici mon code : {code} merci")).unwrap();
        assert_eq!(back, p);
        let json = serde_json::to_string(&back).unwrap();
        for secret in [
            "Jan",
            "Peeters",
            "SN123",
            "Dr X",
            "after meals",
            &v.people[0].id,
        ] {
            assert!(!json.contains(secret), "leaked {secret}");
        }
        assert_eq!(back.regimens[0].person_alias, "A");
        assert!(qr_svg(&code).unwrap().starts_with("<?xml"));
    }

    #[test]
    fn corrupted_code_is_rejected() {
        let code = encode(&household_package(&vault(), now())).unwrap();
        let mut bad = code.clone();
        let last = bad.pop().unwrap();
        bad.push(if last == 'A' { 'B' } else { 'A' });
        assert!(decode(&bad).is_err());
        assert!(decode("nothing here").is_err());
    }

    #[test]
    fn transfer_roundtrip() {
        let v = vault();
        let secret = new_transfer_secret();
        assert_eq!(secret.len(), 19);
        let (file, id) = export_transfer(&v, &secret).unwrap();
        let (back, confirm) =
            import_transfer(&file, &secret.to_lowercase().replace('-', " ")).unwrap();
        assert_eq!(back.pharmacy, v.pharmacy);
        assert_eq!(confirm, confirmation_code(&id));
        assert!(import_transfer(&file, "AAAA-AAAA-AAAA-AAAA").is_err());
    }
}
