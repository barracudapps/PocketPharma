# Security

Source: `crates/pp-core/src/crypto.rs`. Reporting process: [`SECURITY.md`](../../SECURITY.md). Regulatory view: [cra-and-security-process](../compliance/cra-and-security-process.md).

## Assets and threat model

| Asset | Sensitivity |
|---|---|
| Vault file (medicines, treatments, people, birth dates, contacts, photos) | Health data (GDPR Art. 9) |
| PIN / password | Protects the key |
| Share codes (`PPA1`, `PPU1`, `PPH1`) | Health data, sent by the user over SMS/e-mail |
| Transfer file `PPT1` and its one-time code | Whole vault |

| Adversary | In scope | Defence |
|---|---|---|
| Someone who finds or borrows the unlocked-screen phone | Yes | Auto-lock (default 5 min), PIN/password |
| Someone who copies the vault file (stolen backup, malware without root, shared computer) | Yes | Argon2id + XChaCha20-Poly1305, no plaintext on disk |
| Cloud or ADB backups | Yes | Android `allowBackup=false` |
| Network observer | Yes | No server; the map is the only online feature, opt-in |
| Tampering with the vault or a share code | Yes | AEAD authentication; SHA-256 checksum on share codes |
| Malicious update | Yes | Signed updater manifest, Play signing |
| Root / jailbreak, debugger, memory forensics while unlocked | No | See [limits](#limits) |
| Coercion, weak user secret | No | |

## Encryption at rest

| Item | Value (as in `crypto.rs`) |
|---|---|
| KDF | Argon2id, version 0x13, output 32 bytes |
| KDF parameters (`KdfParams::default`) | `m_kib = 19 * 1024` (19 MiB), `t = 2`, `p = 1` (OWASP 2024 profile) |
| Salt | 16 random bytes, new for each `SealKey::create` |
| Cipher | XChaCha20-Poly1305 |
| Nonce | 24 random bytes, new for every seal |
| AAD | `pocketpharma/v1` |
| Plaintext | JSON, DEFLATE-compressed (`miniz_oxide`, level 6) before encryption |
| Envelope | JSON `{ v: 1, kdf: {m_kib,t,p}, salt, nonce, ct }`, base64 (standard) fields |
| Decompression cap | 256 MiB (zip-bomb guard) |
| KDF parameter cap on open | `m_kib <= 1 GiB`, `t <= 20`, `p <= 8`, otherwise `Error::Format` (denial-of-service guard against a tampered file) |

The KDF parameters are stored in the envelope, so they can be raised in future versions and old vaults remain readable. `KdfParams::insecure_fast()` (64 KiB, t=1) exists for unit tests only.

The compress-then-encrypt order is acceptable here because the attacker does not control any plaintext fragment mixed with secrets in a chosen-plaintext oracle: there is no interactive oracle.

### Key handling

- `SealKey` holds the 32-byte key and is `Zeroize + ZeroizeOnDrop`; its `Debug` output is `SealKey(***)`.
- After unlocking, the key stays in memory so each save does not re-run Argon2; every save still uses a fresh nonce.
- Intermediate plaintext buffers are zeroised after use (`seal`, `open`).
- Auto-lock drops the vault and key.

### Writing and wiping

- Writes are atomic: temporary file, then rename over the old file (host side), so a crash never leaves a half-written vault.
- The vault is one blob: deleting an item, a person or a patient rewrites everything ([data-model](data-model.md#deletion-semantics)). There is no journal or database file that could keep old rows.
- `vault_wipe` removes the file. Device transfer wipes the old device after confirmation ([sharing-protocols](sharing-protocols.md#device-transfer-ppt1)).

## PIN and password policy

| Rule | Value |
|---|---|
| PIN | At least 6 digits, digits only, not all identical, not strictly ascending, not strictly descending (`pin_is_acceptable`) |
| Password | At least 10 characters (`password_is_acceptable`) |
| No lock | Allowed. The vault is encrypted with an empty passphrase: protection against casual file reading only, not against an attacker who has the file |
| Auto-lock | `Settings.auto_lock_minutes`, default 5, `0` = never |

Lockout delay after consecutive wrong secrets (`lockout_delay`):

| Failures | Delay |
|---|---|
| 0 to 4 | none |
| 5 to 7 | 30 s |
| 8 to 9 | 300 s |
| 10 or more | 900 s |

The function lives in the core; the failure counter and its enforcement are UI responsibilities. The delay is a usability and shoulder-surfing control, not a cryptographic one (see below).

There is **no recovery**. A forgotten PIN or password makes the vault unreadable by design. The only remedies are a backup file (protected by the same or another secret chosen at backup time) or starting over.

## Limits

State these plainly in user-facing material; do not promise more.

1. **Offline guessing of a 6-digit PIN.** The lockout delay does not apply to someone who copies the file. A PIN has 10^6 values (fewer after the policy exclusions); at 19 MiB / t=2 each guess costs on the order of tens of milliseconds on a desktop-class CPU, so a PIN can be exhausted in hours to days by a motivated attacker with the file. A password of 10+ characters, preferably a passphrase, is the stronger option. Raising `t` or memory for new vaults is a cheap mitigation; the envelope already supports it.
2. **No lock selected** means an empty passphrase: effectively obfuscation.
3. **Flash remanence.** Rewriting a file does not guarantee physical erasure on flash storage with wear levelling. The data is encrypted, so remnants are ciphertext of old vault states; an attacker who also obtains a key could read them. Erase relies on losing access, not on overwriting.
4. **Root or jailbroken devices, malware with debug access, memory dumps while unlocked** can read the key and plaintext.
5. **Screenshots, accessibility services, clipboard.** Share codes are health data once copied to the clipboard or sent by SMS/e-mail; they are not encrypted (they must be readable by a professional without setup). Users are told so.
6. **Share codes `PPA1`/`PPU1`/`PPH1` are not encrypted**, only compressed and checksummed ([sharing-protocols](sharing-protocols.md)). The checksum detects accidental corruption, not tampering.
7. **No recovery** and **single copy**: after a transfer the data exists on one device only.
8. **Transfer secret entropy.** 16 characters from a 31-character alphabet is about 79 bits; the file is additionally protected by Argon2id.
9. **Web build.** IndexedDB data is encrypted the same way, but the page can be modified by whoever controls the hosting; users must trust the origin. The service worker should be served with strict CSP.

## Dependencies

RustCrypto crates (`argon2`, `chacha20poly1305`, `sha2`, `zeroize`), `getrandom` for the OS RNG, `miniz_oxide`, `qrcode`. No network crate in `pp-core`. Keep them updated and generate an SBOM per release ([cra-and-security-process](../compliance/cra-and-security-process.md)).
