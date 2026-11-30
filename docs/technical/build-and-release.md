# Build and release

CI definitions are in `.github/workflows/` and the native host in `src-tauri/`; both are maintained by other contributors. This document describes the intended pipeline and must be updated with them.

## Prerequisites

| Tool | Notes |
|---|---|
| Rust (stable) + target `wasm32-unknown-unknown` | `rustup target add wasm32-unknown-unknown` |
| Trunk | Builds and serves `pp-ui` |
| Node.js + npm | Tauri CLI wrapper (`npm run tauri ...`) |
| Tauri 2 prerequisites | Platform libraries: WebView2 (Windows), Xcode (macOS/iOS), webkit2gtk and friends (Linux) |
| Android SDK + NDK, JDK | For `tauri android`; Android Rust targets installed |

On macOS, a linker issue (`LC_UUID`) can occur on some toolchains; follow the project note in the developer environment documentation if the link step fails.

## Develop

```bash
# Core only (fast): domain tests, no UI
cargo test -p pp-core

# Web / PWA with live reload
cd crates/pp-ui && trunk serve

# Desktop app (hot reload)
npm run tauri dev

# Android
npm run tauri android dev
npm run tauri android build -- --aab      # signed AAB for Google Play

# iOS (macOS + Xcode; the Xcode project is committed in src-tauri/gen/apple)
npm run tauri ios dev
npm run tauri ios build -- --no-sign      # compile check, unsigned IPA
npm run tauri ios build -- --export-method app-store-connect   # signed, team 7U7XMRJ53W
```

iOS specifics: permission texts and export-compliance flag live in `src-tauri/Info.ios.plist` (merged into the generated `Info.plist` at build time); the development team and minimum iOS version are in `bundle > iOS` of `tauri.conf.json`. App icons in `src-tauri/icons/ios/` must be opaque (no alpha), otherwise App Store Connect rejects the upload.

`argon2` is compiled with `opt-level = 3` even in dev profiles (`Cargo.toml`) so unlocking stays fast during development.

## Tests and checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The i18n parity tests and the knowledge-base consistency test run with `pp-core` ([i18n](i18n.md)).

## Versioning

One version for the whole workspace: `[workspace.package].version` in `Cargo.toml`, mirrored in the Tauri configuration and `package.json`. Change it only with:

```bash
scripts/bump-version.sh 1.0.1
```

The script updates every file that carries the version, so they cannot drift. Use it in the `[REL]` commit ([git-workflow](git-workflow.md)).

## Release by tag

1. On the stable branch of the series (`1.0`), make the `[REL] 1.0.1` commit: bump version, move `CHANGELOG.md` entries from "Unreleased".
2. Tag: `git tag -s v1.0.1 -m "PocketPharma 1.0.1"` and push the tag.
3. The tag triggers the release workflow:

| Output | Destination |
|---|---|
| Web build (PWA) + legal pages | GitHub Pages, published by `pages.yml` on every push to `main` (the `github-pages` environment only accepts the default branch) |
| Desktop installers (Windows, macOS, Linux) + signed updater manifest (`latest.json`) | GitHub Release |
| Android AAB | Google Play, internal testing track first, then promotion |
| iOS IPA (`ios.yml`, also runnable by hand: `gh workflow run ios.yml`) | TestFlight when the Apple secrets exist (workflow artifact `ios-ipa` otherwise; unsigned without secrets). Submission for review stays manual in App Store Connect |
| SBOM (machine-readable, e.g. CycloneDX) | Attached to the release ([cra-and-security-process](../compliance/cra-and-security-process.md)) |

A scheduled monthly job refreshes the medicine catalogue ([catalogue](catalogue.md)).

## Auto-update channels

| Platform | Mechanism |
|---|---|
| Desktop | Tauri updater: the app checks GitHub Releases for the signed manifest, verifies the signature with the embedded public key, downloads, emits `update-ready`, installs on restart (`restart_app`). This is the only network call besides the map. |
| Android | Google Play updates |
| iOS | App Store updates |
| Web | Service worker: a new deployment is detected, cached, and activated on next load; show an "update available" prompt rather than reloading silently during data entry |

## Secrets (GitHub Actions)

| Secret | Purpose |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | Signs updater artefacts |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Password of that key |
| `ANDROID_KEYSTORE_BASE64` | Upload keystore, base64 |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Key alias |
| `ANDROID_KEY_PASSWORD` | Key password |
| `PLAY_SERVICE_ACCOUNT_JSON` | Service account for Play publishing |
| `APPLE_API_KEY` | App Store Connect API key id (role Admin for cloud-managed signing, App Manager for upload only) |
| `APPLE_API_ISSUER` | Issuer id of that key |
| `APPLE_API_KEY_P8` | Content of the `AuthKey_<id>.p8` file |
| `IOS_CERTIFICATE` | Optional, manual signing: base64 `.p12` "Apple Distribution" certificate |
| `IOS_CERTIFICATE_PASSWORD` | Password of that `.p12` |
| `IOS_MOBILE_PROVISION` | Optional, manual signing: base64 App Store provisioning profile for `com.barracudapps.pocketpharma` |

Rules: secrets exist only in the repository/organisation secret store; the updater **public** key is committed in the Tauri config; losing `TAURI_SIGNING_PRIVATE_KEY` means installed desktop apps can no longer be updated automatically, so keep an offline backup. Use Play App Signing so the Play upload key can be rotated. The iOS build number is the workflow run number, so every upload to TestFlight is unique. CI also runs `cargo clippy --target aarch64-apple-ios` on every push and pull request. Restrict the release workflow to tags and protected branches.

## Hotfix flow

Fix on the oldest affected stable branch, tag `vX.Y.Z+1`, then forward-port by merging up to newer stable branches and `main` ([git-workflow](git-workflow.md#forward-port)).
