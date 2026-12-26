# PocketPharma 1.1.1 — progress log

1.1.1 (owner request 2026-12-26, before the Play upload): no brand names in the visuals (demo data, store captures, README, video), Today dose layout at 360 dp, Android back button, public contact address contact@barracudapps.com.

| # | Step | Status |
|---|---|---|
| 1 | contact@barracudapps.com in play-listing.py and legal pages | done |
| 2 | Generic names in demo.rs and README | done |
| 3 | Today: buttons under the name when space is short | done |
| 4 | Back button: sentinel history entry, dialogs then pages | done |
| 5 | Store captures, README screenshots, pro screenshots, video regenerated | done |
| 6 | Emulator FR/DE, light/dark, 360 dp; PIN and lock screen back | done |
| 7 | Release 1.1.1 (tag v1.1.1, CI) | done |

Not regenerated (hand-made flows of older versions, no script; they still show brand names):
- `docs/assets/screenshots/`: household-after-merge, household-merge-manual, pro-send-update, share-receive-update (two-device flows); item-catalogue-search, item-catalogue-filled, item-quantity-expiry, pharmacy-first-item (official catalogue search: the product names come from the BDPM catalogue itself).
- `docs/assets/gifs/`: add-medicine, share-pro, tour, treatment; `docs/assets/demo.gif`.

# PocketPharma 1.1.0 — progress log

Brief: `~/Documents/_tools/ops/briefs/pocketpharma_1.1_brief.md` (owner request 2026-12-26). Research: [research/pocketpharma_sources.md](research/pocketpharma_sources.md).
Read this file first to resume the work: each step is committed and pushed.

| # | Step | Status |
|---|---|---|
| 1 | Code parser: AI 714-717, IFA/ASC PPN, PZN (PPN, NTIN, Code 39), Italian Code 32, scanner formats | done |
| 2 | Official QR whitelist + "open official leaflet", URL confirmation for other QR | done |
| 3 | Open sources: BDPM shortages / MITM / important info, CIMA psuministro, SAM check | done |
| 4 | Pharmacy deep links (verified table) | done |
| 5 | Midjourney illustrations (WebP, dark theme) | done |
| 6 | First launch / retention, Play listing in 7 languages | done |
| 7 | Emulator checks, screenshots | done |
| 8 | Release 1.1.0 (GitHub, local copy), Play command only | done |

## Notes
- 2026-12-26: the owner confirms commercial use of the Midjourney images is allowed (account on the Pro plan). Write it in `THIRD_PARTY_NOTICES.md` and in the copied `PROMPTS.md` if it goes into the repo.
- Steps 1-4 done: `gs1.rs` (IFA, PZN, NTIN, Code 32, AI 714-717), `links.rs` (QR whitelist, deep links aponeo.de + amicafarmacia.com; Medi-Market rejected, robots.txt), supply column (FR BDPM, ES CIMA, BE SAM SupplyProblem; SAM prices not used). Docs: `technical/links.md`, `technical/catalogue.md`.
- Steps 5-6 done: art in `crates/pp-ui/assets/art` (choices in `docs/assets/illustrations/PROMPTS.md`), demo mode (`AppState::start_demo`), disclaimer merged into welcome, optional first name, listings + whatsnew 1.1.0.
- 1.1.0 bumped (versionCode 1001000), CHANGELOG written, signed APK+AAB built locally (16 KB aligned, cert 40:12:BF…). Next: emulator check (AVD PocketPharma11_Test, port 5600), store captures, tag v1.1.0, GitHub release.
- Emulator (own AVD, deleted): first launch FR, PIN, home; camera virtual scene opens (poster not reachable headless), typed IFA code and BDPM QR OK (catalogue match + browser opens); back cancels the scanner; NL dark onboarding + demo + cabinet. PWA checks FR/NL/DE light/dark at 360 px. Store captures regenerated.
- Tag v1.1.0 pushed; release.yml builds desktop + Android. CI note: `ios-check` (macos-latest) gets cancelled after 15 min without logs since mid-December (runner/minutes issue, not code).
