# CI / release configuration

Workflows: `ci.yml` (push/PR), `release.yml` (tags `v*`, calls `ios.yml`), `ios.yml` (also `gh workflow run ios.yml`), `pages.yml` (push to `main`), `catalogue.yml` (monthly).
Full documentation: [docs/technical/build-and-release.md](../../docs/technical/build-and-release.md).

> Keep this file here: a `.github/README.md` would replace the repository README on GitHub.
Release flow: `scripts/bump-version.sh X.Y.Z`, then the printed `git commit` / `git tag vX.Y.Z`.

## Required repository secrets

| Secret | Used by | Notes |
| --- | --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | desktop release | Content of the updater private key (`~/.tauri/pocketpharma.key`). The matching public key is in `src-tauri/tauri.conf.json`. |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | desktop release | Empty string for the current key. |
| `ANDROID_KEYSTORE_BASE64` | android release | `base64 -i upload.keystore`. Without it the AAB is unsigned (warning). |
| `ANDROID_KEYSTORE_PASSWORD` | android release | Keystore password. |
| `ANDROID_KEY_ALIAS` | android release | Key alias. |
| `ANDROID_KEY_PASSWORD` | android release | Optional; defaults to the keystore password. |
| `PLAY_SERVICE_ACCOUNT_JSON` | android release | Optional. Google Play service-account JSON (`pocketpharma-publisher@youliar-play.iam.gserviceaccount.com`); enables upload to the internal track (draft). |
| `APPLE_API_KEY` | ios | Optional. App Store Connect API key id; signing (Admin role) and TestFlight upload. Without the Apple secrets the IPA is unsigned. |
| `APPLE_API_ISSUER` | ios | Issuer id of that key. |
| `APPLE_API_KEY_P8` | ios | Content of `AuthKey_<id>.p8`. |
| `IOS_CERTIFICATE` / `IOS_CERTIFICATE_PASSWORD` / `IOS_MOBILE_PROVISION` | ios | Optional manual signing: base64 `.p12` Apple Distribution certificate, its password, base64 App Store profile. |

`GITHUB_TOKEN` is provided automatically. For the catalogue PR workflow enable
"Allow GitHub Actions to create and approve pull requests" in the repo settings.
GitHub Pages uses "GitHub Actions" as source; `pages.yml` deploys the web app and `store/legal` from `main`.
Optional: Play release notes in `store/play/whatsnew/whatsnew-<locale>`.
