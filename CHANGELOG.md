# Changelog

All notable changes are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning: [Semantic Versioning](https://semver.org/). Each release is tagged `vX.Y.Z` ([docs/technical/git-workflow.md](docs/technical/git-workflow.md)).

## [Unreleased]

## [1.1.0-beta.1] - 2026-12-01

**Pre-release for testing.** Weight-based dose calculation and interaction alerts make this version medical-device software (EU MDR, likely class IIa). It is **not CE-marked**: every calculated dose and warning must be checked by a pharmacist or doctor. It is not distributed through the app stores, and the desktop auto-updater does not offer it. The in-app disclaimers say so.

### Added

- **Health apps** (optional, off by default, everything stays on the device): import weight and height (and, where the phone supports it, allergies, health problems, medicines and vaccines) from Health Connect (Android) or Apple Health, save the weight there, and export or import a standard HL7 FHIR (International Patient Summary) file to exchange a medical summary with other health apps. Each direction has its own switch, nothing is merged before you tick it, and nothing is ever sent to a server. Reachable from Settings and from each household member.
- **Medical record** per household member: dated weight history with a trend and BMI (informative), height, sex, pregnancy and breastfeeding, kidney and liver function, vaccinations, doctors and pharmacist. Stored vaults keep loading; an old weight without a date must be entered again before a child's dose is computed.
- **Weight-based doses**: the medicine sheet shows "Dose for <person>" (mg and tablets or ml, minimum interval, daily maximum, the inputs used, the source) or the reason why no dose is given. Interaction card with the household's current treatments.
- **Interaction and dose alerts**: interactions between two running treatments, a child above the weight-based daily maximum, a dose given too soon. The treatment form shows the findings and a dose check before saving; a "do not combine" finding asks for a confirmation.
- **Intake history** (More menu, person and medicine sheets): grouped by day, filter by person and medicine, interval since the previous dose, flags, CSV export.
- Clinical datasets (`dosing.json`, `interactions.json`) and their texts in 7 languages. **Regulatory note:** these functions make the app medical-device software (MDR class IIa): do not release them with the "not a medical device" statements ([docs/compliance/mdr-intended-purpose.md](docs/compliance/mdr-intended-purpose.md)).

## [1.0.3] - 2026-12-01

### Added

- **Belgian medicines**: catalogue of the 10 179 medicine packs sold in Belgium, from the official SAM v2 database (AFMPS, CBIP, INAMI, SPF Économie). Scanning the CNK barcode or the DataMatrix of a Belgian box fills in the name, active substances, strength, form and prescription status; the medicine sheet links to the official AFMPS leaflet (FR or NL). As the SAM reuse licence requires, Belgian users accept the licence once, and the source, the managers' logos, the SAM version and date and an "unofficial reuse" notice are shown wherever SAM data is used.
- **Food supplements and parapharmacy**: offline catalogue of 16 926 products sold in Europe (probiotics, vitamins, plant extracts…), from Open Food Facts (© Open Food Facts contributors, ODbL 1.0), for every country.
- **Online look-up of unknown barcodes** (optional, asked the first time): only the barcode number is sent to Open Food Facts, Open Products Facts or Open Beauty Facts (non-profit, France) to find the product name. Can be turned off in Settings.

## [1.0.2] - 2026-12-01

### Fixed

- **Android: the app closed when scanning a box.** The release build's code shrinker (R8) broke Google ML Kit, the barcode reader: the app crashed on the first camera frame (`NullPointerException` in `mlkit_vision_common`). ML Kit and CameraX are now kept intact (`src-tauri/gen/android/app/proguard-rules.pro`).

## [1.0.1] - 2026-12-01

### Added

- **iOS build in CI**: the Xcode project is committed; release tags build the iOS app (signed and uploaded to TestFlight when the App Store Connect secrets exist, unsigned otherwise); every push checks the Tauri shell for `aarch64-apple-ios`. Opaque App Store icons, camera/photo/location permission texts.
- **Side effects**, readable by everyone:
  - possible side effects of the 25 knowledge-base ingredients, taken from the official leaflets (SmPC 4.8 and patient leaflet section 4) and written in plain language;
  - serious ones first, with the signs to notice and what to do (stop and call 112 / see a doctor);
  - the frequency is shown with a 5-bar scale and words ("common: up to 1 person in 10").
- **Official leaflet** button on the medicine sheet. It opens the product's page from the catalogue (FR BDPM, ES CIMA, IT AIFA), else the national public medicines database, else the EMA search.
- **"I noticed a side effect"** diary:
  - each note records the person, date, effect and description; notes appear on the medicine sheet and on the emergency card;
  - a link opens the national patient reporting form of the medicines agency (32 countries), and the user can mark the note as reported.
- **Plain-language rewrite** of jargon in leaflet warnings and ingredient names: blood thinners, Reye's syndrome, glaucoma (an eye disease), "must not be taken"...
- **Written emergency** for deaf, hard-of-hearing or speech-impaired people, and for anyone who cannot speak safely:
  - an SMS pre-filled in the country's language with the situation, position, allergies and conditions; the user presses Send;
  - the country's official accessible services: SMS numbers (registration needed or not), emergency apps, video calls with sign language;
  - a full-screen card to show to bystanders;
  - a "communicates in writing or sign language" flag on the emergency card makes this path prominent.
- **Medicine sheet**: tapping a cabinet item now opens a read-only sheet instead of the editor. It shows a zoomable box photo; the stock with −/+ buttons, a pack gauge, a "new pack" refill and the days left at the current treatment rate; an expiry countdown with disposal advice; general ingredient information (ATC code, adult maximum per 24 h converted into units, minimum age, conditions to ask about, leaflet warnings, household members too young for it); other cabinet items with the same active ingredient; the linked treatments; the recent intakes; and the box details.
- **Emergency hub** (*Emergency 112* on the home screen and under *More*, a tab in the professional profile):
  - a large 112 button;
  - the position in decimal degrees and degrees-minutes, to read to the dispatcher, with a copy button;
  - the nationally valid numbers of the country (ambulance, fire, police, poison centre, doctor on call, health line, crisis line, child helpline, deaf text line, sea and mountain rescue). They are verified against official sources for the EU27 plus IS, LI, NO, CH and GB, in `crates/pp-core/data/emergency.json`;
  - the country is guessed offline from the GPS position (nearest reference town, no network). It falls back to the country in the settings and can always be changed by hand;
  - "what to say on the phone".
- **First-aid guides**, offline, based on the ERC 2021 guidelines: 16 guides with how to recognise the situation, numbered steps, a "do not" box and the right call button (112, or the poison centre for poisoning). The CPR guide has a 110/min metronome with beep, vibration, a 30-count and the screen kept on.
- **Emergency cards** per household member:
  - allergies, conditions, blood group, emergency contact and notes, shown on the emergency hub with the running treatments and a button to call the contact;
  - the medicine sheet warns about a declared allergy. Matching covers the name, the knowledge-base aliases and drug families: penicillins, NSAIDs, sulfonamides;
  - it also flags household members whose declared conditions call for a check.
- **Cabinet list**: a count on each filter chip, sorting by name, expiry or stock left, a "no match" message distinct from the empty cabinet, and no more items hidden behind the add button.

### Changed

- Saving an item opens its sheet (new item) or returns to it (edit); "add a treatment" moved from the editor to the sheet. The symptom helper and alert cards link to the sheet.

### Fixed

- **Android launcher icon**: the APK showed the default Tauri logo, which Samsung/One UI displayed as a generic icon. It now uses the PocketPharma adaptive icon, with a monochrome layer for themed icons, generated by `scripts/android-icons.mjs`.

## [1.0.0] - 2026-11-30

Complete rewrite in Rust, replacing the former Flutter prototype. One code base (`pp-core` domain + `pp-ui` Leptos/WebAssembly) hosted by Tauri 2 on Android, iOS, Windows, macOS and Linux, and served as an installable PWA.

### Added

- **Privacy and security**: 100 % local data, no account, no analytics, no tracker. Single encrypted vault (Argon2id 19 MiB, t=2, p=1 then XChaCha20-Poly1305), atomic writes, optional 6-digit PIN or password (10+ characters), auto-lock, growing delay after 5 wrong attempts, Android `allowBackup=false`.
- **Profiles**: personal and professional, chosen at first launch.
- **Cabinet**: items with ingredients, strength, form, quantity, expiry, batch, barcode, location, notes, low-stock threshold, maximum units per 24 h, Rx flag, front/back photos.
- **Fast entry**: barcode, QR and GS1 DataMatrix scan (GTIN, expiry, batch, serial), bundled official catalogues for France (BDPM), Spain (AEMPS) and Italy (AIFA), learned products, photo scan, manual entry with catalogue search.
- **Household members** with birth date and weight.
- **Treatments**: quick add with daily times, specific times, weekdays, every N hours and as-needed (minimum interval, maximum per 24 h); start and end dates; instructions; prescriber.
- **Today's doses**: taken, skipped, undo, stock decrement.
- **Reminders**: OS notifications, scheduled 48 h ahead on mobile.
- **Alerts**: expired, expiring soon, low and out of stock, maximum daily dose (units per item, mg per ingredient across brands), duplicate active ingredient, missed dose, treatment without stock.
- **Self-medication helper**: symptoms to leaflet-mentioned ingredients, filtered by age and declared conditions, warnings, adult daily maximum, "in your cabinet" badge, red flags, emergency path to 112.
- **Map**: hospitals, pharmacies, clinics, doctors, dentists (OpenStreetMap, Overpass, Nominatim) after explicit consent; call and route buttons.
- **My professionals** address book.
- **Sharing**: anonymised code for professionals (`PPA1`), professional update (`PPU1`), household share (`PPH1`) with keep / overwrite / manual merge, by SMS, e-mail, QR or copy and paste.
- **Device transfer** (`PPT1`) with one-time code and confirmation-code wipe of the old device.
- **Backup and export**: encrypted backup, readable JSON export; erase everything with double confirmation.
- **Professional profile**: patient list, import and update from codes, edit patient copy, send update, delete patient with double validation.
- **Languages**: French, Dutch, English, German, Italian, Portuguese, Spanish.
- **Releases**: GitHub Actions for web (GitHub Pages), desktop installers with signed updater, Android AAB for Google Play; monthly catalogue refresh.
- **Documentation**: functional guides (FR/EN), technical and compliance documentation versioned in `docs/`.

### Removed

- The Flutter prototype. Data from the prototype is not migrated.

[Unreleased]: https://github.com/barracudapps/PocketPharma/compare/v1.0.1...HEAD
[1.1.0-beta.1]: https://github.com/barracudapps/PocketPharma/compare/v1.0.3...v1.1.0-beta.1
[1.0.3]: https://github.com/barracudapps/PocketPharma/compare/v1.0.2...v1.0.3
[1.0.2]: https://github.com/barracudapps/PocketPharma/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/barracudapps/PocketPharma/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/barracudapps/PocketPharma/releases/tag/v1.0.0
