# PocketPharma — Product specification (v1.0)

> Source of truth for scope. Functional docs, store listings and the privacy
> policy must stay consistent with this file.

## Purpose & positioning

PocketPharma helps people **organise the medicines they keep at home**: what is in
the cabinet, when to take what, what expires, and who their health professionals
are. It is **not a medical device** (EU MDR 2017/745): it does not diagnose,
does not compute patient-specific doses and does not replace a pharmacist or
doctor. Every self-medication screen says so and recommends professional advice;
emergencies point to **112**.

## Platforms & technology

- One Rust code base: `pp-core` (domain, pure Rust) + `pp-ui` (Leptos → WebAssembly)
  hosted by **Tauri 2** on Android (AAB for Google Play), iOS, Windows, macOS,
  Linux, and served as an installable **PWA** on the web.
- **100 % local**: no account, no server, no analytics, no ads SDK, no tracker.
  Data lives on the device in a single encrypted file (web: IndexedDB).
- Encryption at rest: Argon2id (19 MiB, t=2) → XChaCha20-Poly1305. Optional
  app lock with **6-digit PIN** or **password** (≥10 chars); auto-lock after
  inactivity; growing delay after 5 wrong attempts. Forgotten secret = data
  unrecoverable (by design) → backups are the user's responsibility.
- Android: `allowBackup=false` (nothing leaves the device through cloud backups).
- Languages: **FR, NL, EN, DE, IT, PT, ES** (auto-detected, switchable).
- Online features (explicit opt-in, only when used): the **map** queries
  OpenStreetMap tiles, Overpass API (points of interest) and Nominatim (address
  search) with the approximate position or typed address. Nothing else goes online.
  Desktop builds check GitHub Releases for updates (signed updater).

## Profiles (chosen at first launch, exclusive)

### Personal profile
- **Cabinet**: items with name, active ingredient(s), strength, form, quantity,
  expiry, batch, barcode, location, notes, low-stock threshold, max units/24 h,
  Rx flag, front/back photos. Tapping an item opens a read-only **medicine sheet**:
  stock (±, pack gauge, refill, days left), expiry countdown, general ingredient
  information from the knowledge base, same-ingredient items, linked treatments,
  recent intakes, declared-allergy and declared-condition reminders. The sheet also shows plain-language
  side effects of the knowledge-base ingredients (`data/side_effects.json`, from the SmPC 4.8 and
  patient leaflets, with the EMA frequency bands, serious effects with the action to take). It links
  to the official leaflet (catalogue product page, else the national medicines database) and has a
  "noted side effects" diary with a link to the national patient reporting form
  (`data/pharmacovigilance.json`).
- **Fast entry**: scan barcode / QR / GS1 DataMatrix (EU FMD boxes → GTIN, expiry,
  batch, serial filled automatically); lookup in the bundled **official catalogue**
  (Belgium SAM v2 — after the user accepts the SAM reuse licence —, France BDPM, Spain AEMPS,
  Italy AIFA open data; food supplements and parapharmacy from Open Food Facts for every
  country), in products learned from previous scans, and optionally online (Open Food Facts,
  only the barcode number is sent, opt-in); photo of front/back of the box (stored, and scanned for a
  barcode); manual entry with catalogue search.
- **Household members** ("Me", "Child A"...): birth date, dated weights and an advanced medical record (used for dose checks, see [dosing-engine](technical/dosing-engine.md)),
  and an optional **emergency card**: allergies, declared conditions, blood group,
  emergency contact, notes.
- **Emergency hub**: 112 first. Then the position, to read to the dispatcher. Then the
  nationally valid numbers of the country (data in `crates/pp-core/data/emergency.json`,
  EU27 + IS, LI, NO, CH, GB). The country is guessed offline from the position, falls back
  to the settings country and can be changed by hand. The hub also has 16 offline first-aid
  guides (ERC 2021), with a CPR metronome at 110/min, and the household emergency cards.
  **Written emergency** (deaf, hard of hearing, speech impaired, or unable to speak safely):
  - an SMS pre-filled in the country's language (situation, position, allergies, conditions), sent by the user;
  - the country's official accessible services (`data/emergency_access.json`: SMS numbers, apps,
    sign-language video, relay services, with the registration requirement);
  - a full-screen card to show to bystanders.
- **Treatments / prescriptions** — quick add: medicine (from cabinet or free
  text) + person + dose + frequency (N times a day with default times, specific
  times, weekdays, every N hours, *as needed* with min interval and max/24 h) +
  start/end + instructions + prescriber.
- **Today**: doses to take, mark taken/skipped (stock decremented), undo.
- **Reminders**: OS notifications (mobile scheduled for the next 48 h; desktop/web
  while running).
- **Alerts** (computed live): expired, expiring soon (configurable, default 30 days),
  low stock / out of stock, maximum daily dose exceeded (units/24 h per item, or
  mg/24 h per active ingredient across brands, adults), same active ingredient in
  two running treatments of a person (e.g. two paracetamol brands), missed dose,
  treatment running out of stock.
- **Self-medication helper**: pick or type symptoms → ingredients that public
  leaflets of non-prescription products mention, filtered by the person's age and
  declared conditions (pregnancy, liver/kidney disease, anticoagulants, asthma,
  ...), with warnings, maximum adult daily dose, "in your cabinet" badge (not
  expired, quantity > 0), red flags per symptom, and emergency symptoms (chest
  pain, breathing difficulty, stroke signs, severe allergy) that show only "call 112".
- **Map**: hospitals, pharmacies, clinics, doctors, dentists around the user or an
  address; call / route buttons.
- **My professionals**: GP, radiologist, psychiatrist, ... one tap to call / e-mail.
- **Share with a professional** (on demand): an **anonymised code** (`PPA1.…`, no
  name, notes, serial numbers or photos; persons become "A", "B" with age) sent by
  SMS, e-mail, QR code or copy-paste.
- **Receive an update from a professional** (`PPU1.…`): merged into the cabinet;
  proposed treatments assigned to a chosen household member.
- **Household sharing** (e.g. couple) (`PPH1.…`): the other side **merges**:
  keep existing / overwrite with incoming / decide conflict by conflict.
- **Device transfer**: encrypted transfer file (`PPT1.…`) protected by a one-time
  code; the new device shows a 6-digit confirmation code; entering it on the old
  device **wipes the old device completely**. Data therefore exists on one device only.
- **Backup / export** (GDPR art. 20): encrypted backup file; readable JSON export.
- **Erase everything** (GDPR art. 17): double confirmation, immediate.

### Professional profile (doctor, pharmacist, nurse...)
- Patients list; **import** a patient's anonymised code → new patient (the
  professional types a label) or update of an existing one (merge strategies).
- Consult and edit the patient's cabinet copy and treatments; alerts on that copy.
- Send an **update code** back to the patient.
- **Delete a patient**: two confirmations (second one requires typing the
  patient label); the record, its cabinet copy, treatments and photos are
  removed and the encrypted vault rewritten — **no trace remains in the app**.

## Non-functional
- Accessibility: WCAG 2.2 AA / EN 301 549 (European Accessibility Act).
- GDPR by design: local processing, minimisation, no consent needed for
  storage on own device; map consent asked before first online look-up.
- Cyber Resilience Act readiness: SBOM per release, SECURITY.md, signed updates.
- Releases: Git tags `vX.Y.Z` → GitHub Actions build web (GitHub Pages), desktop
  installers + signed updater manifest (auto-update of installed versions),
  Android **AAB** uploaded to Google Play (internal track first). Monthly job
  refreshes the medicine catalogue.
- Git conventions: Odoo style (`[TAG] scope: summary`, see CONTRIBUTING).
