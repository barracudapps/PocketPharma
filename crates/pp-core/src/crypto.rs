//! Encryption at rest.
//!
//! * Key derivation: Argon2id (OWASP 2024 profile: 19 MiB, t=2, p=1).
//! * Cipher: XChaCha20-Poly1305 (192-bit random nonce per write).
//! * Plaintext is DEFLATE-compressed JSON.
//!
//! The derived key is kept in memory while the app is unlocked (zeroised on
//! drop) so saving does not re-run Argon2 each time; every save still uses a
//! fresh nonce.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::Error;

const AAD: &[u8] = b"pocketpharma/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self {
            m_kib: 19 * 1024,
            t: 2,
            p: 1,
        }
    }
}

impl KdfParams {
    /// Cheap parameters, only for unit tests.
    pub fn insecure_fast() -> Self {
        Self {
            m_kib: 64,
            t: 1,
            p: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Envelope {
    v: u8,
    kdf: KdfParams,
    salt: String,
    nonce: String,
    ct: String,
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SealKey {
    key: [u8; 32],
    #[zeroize(skip)]
    salt: [u8; 16],
    #[zeroize(skip)]
    params: KdfParams,
}

impl std::fmt::Debug for SealKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SealKey(***)")
    }
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("system RNG unavailable");
    b
}

fn derive(secret: &str, salt: &[u8; 16], params: KdfParams) -> Result<[u8; 32], Error> {
    let p = argon2::Params::new(params.m_kib, params.t, params.p, Some(32))
        .map_err(|_| Error::Crypto)?;
    let a = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, p);
    let mut key = [0u8; 32];
    a.hash_password_into(secret.as_bytes(), salt, &mut key)
        .map_err(|_| Error::Crypto)?;
    Ok(key)
}

impl SealKey {
    /// New key with a fresh random salt (used when creating a vault or changing the PIN).
    pub fn create(secret: &str, params: KdfParams) -> Result<Self, Error> {
        let salt = random_bytes::<16>();
        Ok(Self {
            key: derive(secret, &salt, params)?,
            salt,
            params,
        })
    }

    pub fn seal_bytes(&self, plain: &[u8]) -> Result<String, Error> {
        let compressed = miniz_oxide::deflate::compress_to_vec(plain, 6);
        let nonce = random_bytes::<24>();
        let cipher = XChaCha20Poly1305::new((&self.key).into());
        let ct = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: &compressed,
                    aad: AAD,
                },
            )
            .map_err(|_| Error::Crypto)?;
        let env = Envelope {
            v: 1,
            kdf: self.params,
            salt: B64.encode(self.salt),
            nonce: B64.encode(nonce),
            ct: B64.encode(ct),
        };
        Ok(serde_json::to_string(&env)?)
    }

    pub fn seal<T: Serialize>(&self, value: &T) -> Result<String, Error> {
        let mut json = serde_json::to_vec(value)?;
        let out = self.seal_bytes(&json);
        json.zeroize();
        out
    }
}

/// Decrypt a blob. Returns the key so later saves don't need the secret again.
pub fn open_bytes(blob: &str, secret: &str) -> Result<(Vec<u8>, SealKey), Error> {
    let env: Envelope = serde_json::from_str(blob).map_err(|_| Error::Format)?;
    if env.v != 1 {
        return Err(Error::Format);
    }
    let salt: [u8; 16] = B64
        .decode(&env.salt)
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or(Error::Format)?;
    let nonce = B64.decode(&env.nonce).map_err(|_| Error::Format)?;
    if nonce.len() != 24 {
        return Err(Error::Format);
    }
    let ct = B64.decode(&env.ct).map_err(|_| Error::Format)?;
    // Refuse absurd parameters from a tampered file (DoS guard).
    if env.kdf.m_kib > 1024 * 1024 || env.kdf.t > 20 || env.kdf.p > 8 {
        return Err(Error::Format);
    }
    let key = derive(secret, &salt, env.kdf)?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let compressed = cipher
        .decrypt(XNonce::from_slice(&nonce), Payload { msg: &ct, aad: AAD })
        .map_err(|_| Error::WrongSecret)?;
    let plain = miniz_oxide::inflate::decompress_to_vec_with_limit(&compressed, 256 * 1024 * 1024)
        .map_err(|_| Error::Format)?;
    Ok((
        plain,
        SealKey {
            key,
            salt,
            params: env.kdf,
        },
    ))
}

pub fn open<T: DeserializeOwned>(blob: &str, secret: &str) -> Result<(T, SealKey), Error> {
    let (mut plain, key) = open_bytes(blob, secret)?;
    let v = serde_json::from_slice(&plain).map_err(|_| Error::Format);
    plain.zeroize();
    Ok((v?, key))
}

/// Lowest-common-denominator PIN policy: 6+ digits, not trivially guessable.
pub fn pin_is_acceptable(pin: &str) -> bool {
    if pin.len() < 6 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let b = pin.as_bytes();
    let all_same = b.iter().all(|&c| c == b[0]);
    let ascending = b.windows(2).all(|w| w[1] == w[0] + 1);
    let descending = b.windows(2).all(|w| w[0] == w[1] + 1);
    !(all_same || ascending || descending)
}

pub fn password_is_acceptable(pw: &str) -> bool {
    pw.chars().count() >= 10
}

/// Delay (seconds) imposed after `failures` consecutive wrong secrets.
pub fn lockout_delay(failures: u32) -> u32 {
    match failures {
        0..=4 => 0,
        5..=7 => 30,
        8..=9 => 300,
        _ => 900,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wrong_secret() {
        let k = SealKey::create("123579", KdfParams::insecure_fast()).unwrap();
        let blob = k.seal(&vec!["hello", "world"]).unwrap();
        assert!(!blob.contains("hello"));
        let (v, k2): (Vec<String>, _) = open(&blob, "123579").unwrap();
        assert_eq!(v, vec!["hello", "world"]);
        // re-sealing with the recovered key keeps working
        let blob2 = k2.seal(&v).unwrap();
        assert_ne!(blob, blob2, "fresh nonce each time");
        assert!(matches!(
            open::<Vec<String>>(&blob, "000000"),
            Err(Error::WrongSecret)
        ));
    }

    #[test]
    fn tampering_is_detected() {
        let k = SealKey::create("", KdfParams::insecure_fast()).unwrap();
        let blob = k.seal(&42u32).unwrap();
        let mut env: serde_json::Value = serde_json::from_str(&blob).unwrap();
        let ct = env["ct"].as_str().unwrap().to_string();
        let mut raw = B64.decode(ct).unwrap();
        raw[0] ^= 1;
        env["ct"] = B64.encode(raw).into();
        assert!(open::<u32>(&env.to_string(), "").is_err());
    }

    #[test]
    fn pin_policy() {
        assert!(pin_is_acceptable("482915"));
        assert!(!pin_is_acceptable("123456"));
        assert!(!pin_is_acceptable("111111"));
        assert!(!pin_is_acceptable("654321"));
        assert!(!pin_is_acceptable("1234"));
        assert!(!pin_is_acceptable("12a456"));
        assert_eq!(lockout_delay(3), 0);
        assert!(lockout_delay(12) > lockout_delay(6));
    }
}
