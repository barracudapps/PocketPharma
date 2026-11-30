# CI / release configuration

Workflows: `ci.yml` (push/PR), `release.yml` (tags `v*`), `catalogue.yml` (monthly).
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
| `PLAY_SERVICE_ACCOUNT_JSON` | android release | Optional. Google Play service-account JSON; enables upload to the internal track (draft). |

`GITHUB_TOKEN` is provided automatically. For the catalogue PR workflow enable
"Allow GitHub Actions to create and approve pull requests" in the repo settings.
GitHub Pages uses "GitHub Actions" as source; `pages.yml` deploys the web app and `store/legal` from `main`.
Optional: Play release notes in `store/play/whatsnew/whatsnew-<locale>`.
