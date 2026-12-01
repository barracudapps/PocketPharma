# Architecture

PocketPharma is one Rust code base delivered as an Android/iOS/desktop app (Tauri 2) and as an installable PWA. Everything the user owns stays on the device (see [security](security.md)).

## Workspace layout

Defined in `Cargo.toml` (workspace version `1.0.0`, resolver 2, `default-members = ["crates/pp-core"]`).

| Path | Role |
|---|---|
| `crates/pp-core` | Domain, pure Rust, no I/O. Compiled natively (tests, Tauri) and to WebAssembly (UI). Modules: `model`, `crypto`, `share`, `merge`, `alerts`, `schedule`, `kb`, `gs1`, `catalogue`, `i18n`, `text` (`crates/pp-core/src/lib.rs`). |
| `crates/pp-core/data/kb.json` | Self-medication knowledge base, embedded with `include_str!` ([self-medication-kb](self-medication-kb.md)). |
| `crates/pp-core/locales/*.json` | Seven flat UI catalogues, embedded at compile time ([i18n](i18n.md)). |
| `crates/pp-ui` | Leptos front end compiled to WebAssembly (built with Trunk), plus `assets/` (icons, catalogues) and `js/` glue. |
| `src-tauri` | Tauri 2 host: native shell, vault file I/O, notifications, geolocation, updater. |
| `tools/catalogue-builder` | Offline tool that builds the per-country catalogues from open data ([catalogue](catalogue.md)). |
| `docs/` | This documentation. `store/` holds store listings. `.github/` holds CI. |

`pp-core` has no platform dependency by design: `Error` (`lib.rs`) is a plain `thiserror` enum, randomness comes from `getrandom` (with the `js` feature for WebAssembly), and time is always passed in as a parameter (`now: NaiveDateTime`), which keeps every rule deterministic and unit-testable.

## Principles

1. **The core owns every rule.** Alerts, scheduling, merge, sharing, crypto and the knowledge base live in `pp-core`. The UI only renders and calls them. The same compiled logic runs in the browser (wasm) and in tests (native).
2. **Single encrypted blob.** The whole `Vault` is serialised, compressed and sealed as one value ([data-model](data-model.md), [security](security.md)). There is no database, so a deletion rewrites the blob and nothing lingers.
3. **The host only stores bytes.** The Tauri side never sees plaintext or keys: it reads and writes an opaque string.
4. **No server.** Sharing is done with text codes that travel over the user's own channels ([sharing-protocols](sharing-protocols.md)).

## Components

```mermaid
flowchart LR
  subgraph Device
    subgraph WebView["WebView / Browser"]
      UI["pp-ui (Leptos, wasm)"]
      CORE["pp-core (wasm)"]
      UI --> CORE
    end
    subgraph Host["src-tauri (native)"]
      CMD["Tauri commands"]
      FS[("vault file (encrypted)")]
      OS["OS: notifications, location, updater"]
      CMD --> FS
      CMD --> OS
    end
    IDB[("IndexedDB (web fallback)")]
  end
  UI -- "invoke()" --> CMD
  UI -. "PWA only" .-> IDB
  UI -- "map, opt-in" --> NET["OSM tiles, Overpass, Nominatim"]
  OS -- "desktop updater" --> GH["GitHub Releases"]
```

### Tauri bridge

The UI talks to the host with `invoke`. Commands (implemented in `src-tauri/src`; check there for exact signatures):

| Command | Purpose |
|---|---|
| `vault_read` | Return the encrypted vault string, or nothing if none exists. |
| `vault_write` | Persist the encrypted string atomically (write to a temporary file, then rename over the old file). |
| `vault_wipe` | Delete the vault file(s) (erase everything, device transfer wipe). |
| `app_info` | Version, platform, build information. |
| `plugin:pp-health\|*` | Local exchange with Health Connect / HealthKit (mobile only, user-initiated, opt-in): [health-integrations](health-integrations.md). |
| `save_text_file` / `open_text_file` | Export backups, JSON export and `PPT1` transfer files; import them. |
| `schedule_reminders` | Replace the OS-scheduled notifications with the list computed by `schedule::upcoming_reminders` (mobile: next 48 h). |
| `notify_now` | Immediate notification (desktop/web while running). |
| `ensure_notification_permission` | Ask for the notification permission when needed. |
| `get_position` | Approximate position for the map, only after consent (`Settings.map_consent`). |
| `restart_app` | Restart after an update. |

Event emitted by the host: `update-ready` (a signed update was downloaded and can be installed on restart).

### Web fallback

Outside Tauri (PWA), the UI detects the missing bridge and stores the same encrypted string in **IndexedDB**. The format, encryption and logic are identical. A service worker provides offline use and delivers new versions.

## Sequence: unlock

```mermaid
sequenceDiagram
  actor U as User
  participant UI as pp-ui
  participant C as pp-core (wasm)
  participant H as Host (vault_read)
  U->>UI: enter PIN / password
  UI->>H: vault_read
  H-->>UI: sealed JSON envelope
  UI->>C: crypto::open(blob, secret)
  Note over C: Argon2id (19 MiB, t=2, p=1), then XChaCha20-Poly1305 decrypt, inflate
  alt wrong secret or tampering
    C-->>UI: Error::WrongSecret
    UI->>UI: failures += 1, lockout_delay(failures)
  else ok
    C-->>UI: (Vault, SealKey)
    UI->>UI: keep Vault and SealKey in memory, start auto-lock timer
  end
```

## Sequence: save

```mermaid
sequenceDiagram
  participant UI as pp-ui
  participant C as pp-core (wasm)
  participant H as Host (vault_write)
  UI->>C: mutate Vault (record_intake, merge, ...)
  UI->>C: SealKey::seal(&vault)
  Note over C: serde_json, DEFLATE, fresh 24-byte nonce, AEAD. No new Argon2 run.
  C-->>UI: sealed JSON envelope
  UI->>H: vault_write(envelope)
  H->>H: write temp file, rename over vault
  H-->>UI: ok
```

Auto-lock drops the in-memory `Vault` and `SealKey` (the key is zeroised on drop). Changing the PIN creates a new `SealKey` with a fresh salt.

## Where state lives

| State | Location | Encrypted |
|---|---|---|
| Vault (cabinet, people, regimens, intakes, contacts, patients, photos, settings) | Host file or IndexedDB | Yes |
| Decrypted vault and key | Memory only, while unlocked | n/a |
| Medicine catalogues | Bundled with the app (`crates/pp-ui/assets/catalogue`) | No (public data) |
| Learned products | Inside the vault (`Vault.learned`) | Yes |

Only the settings needed before unlocking (if any) may live outside the vault; confirm in `pp-ui` before adding any.
