# GDPR analysis

Regulation (EU) 2016/679. This is an engineering analysis to support the privacy policy in `store/`; it is **not legal advice**. Items marked *judgment call* should be confirmed by a data-protection lawyer before the privacy policy is published.

## 1. What data, where

| Data | Where it lives | Reaches the publisher? |
|---|---|---|
| Cabinet, treatments, intakes, household members (names, birth dates, weight), contacts, photos, settings | One encrypted vault on the user's device (web: IndexedDB) | No |
| Share codes (`PPA1`, `PPU1`, `PPH1`), transfer files, backups, JSON exports | Created on request, sent by the user over their own channels | No |
| Approximate position or typed address (map, after consent) | Sent to OpenStreetMap tile servers, Overpass API, Nominatim | No (third parties, see section 5) |
| Spanish national code (CN) of a product (official pack photo, after consent) | Sent to cima.aemps.es (AEMPS) | No (third party, see section 5) |
| Barcode number of an unknown product (optional look-up, after consent) | Sent to Open Food Facts (openfoodfacts.org, Open Products/Beauty Facts), France | No (third party, see section 5) |
| Health data exchanged with other apps on the same device (Android Health Connect, Apple Health) and FHIR files, after explicit consent | Moves between PocketPharma and the phone's health store, or a file the user saves / opens; section 5b | No |
| Update check (desktop) | Request to GitHub Releases | No (GitHub receives the IP address) |
| Web build download | GitHub Pages / hosting logs | Hosting provider only |
| Store installs | Google Play / App Store | Store operators only |

The application has no account, analytics, advertising SDK, crash reporter or tracker, and `allowBackup` is `false` on Android ([PRODUCT_SPEC](../PRODUCT_SPEC.md)).

## 2. Roles

- **Personal use.** The user processes their own and their household's data for purely personal or household purposes. The household exemption (Art. 2(2)(c)) applies to the user, so the user is not a controller in the GDPR sense.
- **Publisher (BarracudApps).** The publisher never receives, stores or has technical access to the vault. On that basis it is **not a controller (Art. 4(7)) or processor (Art. 4(8)) of on-device data**. Providing a tool that a person uses locally does not make the provider a controller of what the person types (cf. the case-law logic on determining "purposes and means", CJEU C-210/16 and C-40/17). *Judgment call*: this holds as long as no telemetry, remote logging, cloud backup or support-access feature is ever added. Any such feature changes the analysis and requires a new assessment.
- **Publisher as controller for its own limited processing.** The publisher may be a controller for data it does handle: contact e-mail of people who write to support, vulnerability reports, and any server logs of hosts it operates itself. Each needs a short notice (Art. 13) in the privacy policy.
- **Professional profile.** A doctor, pharmacist or nurse who imports a patient's code processes health data in their professional capacity and is the **controller** of that copy. They need their own legal basis (Art. 6 and Art. 9(2)(h) with Union or Member State law), must respect professional secrecy (for Belgium, Art. 458 of the Criminal Code and the patient-rights framework), and are responsible for device security, retention and patient information. The documentation and store listing must say so. The publisher still provides no access.
- **Third-party services** used by the map are independent controllers of the data they receive (section 5).

## 3. Special-category data (Art. 9)

Medicines, treatments, intake history and conditions declared for the self-medication helper are data concerning health (Art. 9(1)). Design consequences:

- The data stays on the device and is encrypted at rest ([security](../technical/security.md)); nothing is uploaded.
- Declared conditions (pregnancy, liver disease...) used by the helper are processed on the fly, are not persisted by the helper, and are never sent anywhere.
- When the user chooses to share a code, the user is the sender and decides recipient and channel. The code is **not encrypted** and travels over SMS or e-mail, which are insecure channels: the UI states this before sending ([sharing-protocols](../technical/sharing-protocols.md)).
- Legal basis for the user's own processing: not needed (Art. 2(2)(c)). For the user's disclosure to a professional: the user's explicit action (Art. 9(2)(a) as seen from the recipient side). For the map consent: Art. 6(1)(a).

*Judgment call on "anonymised":* the `PPA1` code removes names, notes, serial numbers and photos and replaces persons with letters, but retains age, medicine list, batches and dates, and is sent from an identifiable account. Under Recital 26 it should be treated as **pseudonymised, still personal, data**. Marketing and the privacy policy should say "pseudonymised" or "without name and identifiers", not "anonymous".

## 4. Privacy by design and by default (Art. 25, Art. 5, Art. 32)

| Principle | Implementation |
|---|---|
| Data minimisation (5(1)(c)) | No account; only data the user types; anonymised package strips identifiers; intake history pruned (400 days by default) |
| Storage limitation (5(1)(e)) | User-controlled; erase everything at any time; one-device-only after transfer |
| Integrity and confidentiality (5(1)(f), 32) | Argon2id + XChaCha20-Poly1305, auto-lock, atomic writes, zeroised key, no cloud backup |
| By default (25(2)) | Map consent off by default (`map_consent = false`), notifications and lock configurable, no optional data collection |
| Transparency (12-14) | Privacy policy; per-feature notices (map, sharing, transfer); open specification |
| Accountability (5(2)) | This documentation, DPIA-lite below, SBOM per release |

## 5. Map: third parties

The map is the only feature that sends data to third parties, **only after consent** and only when used.

| Service | Operator | Receives | Purpose |
|---|---|---|---|
| OpenStreetMap tile servers | OpenStreetMap Foundation (UK) | IP address, tile coordinates (reveal the viewed area), user agent | Display the map |
| Overpass API (public instance used by the app) | Instance operator | IP address, a bounding box or radius around the approximate position, query for points of interest | Find pharmacies, hospitals, doctors... |
| Nominatim | OpenStreetMap Foundation | IP address, the address text typed by the user | Address search |
| Open Food Facts, Open Products Facts, Open Beauty Facts (world.open*facts.org) | Open Food Facts association (non-profit, France, EU) | IP address, barcode number only; opt-in consent, withdrawable in Settings > Online services | Name, brand and quantity of products missing from the offline catalogues (ODbL data) |
| AEMPS CIMA (cima.aemps.es) | AEMPS, Spanish public authority (EU) | IP address, 6-digit Spanish national code (CN) of the product; opt-in consent, withdrawable in Settings > Online services | Official pack photo (Spanish packs only) |

Measures: approximate (not exact) coordinates, explicit consent before the first look-up (`Settings.map_consent`), withdrawal in settings, no identifiers or vault content in requests, no request when the map is not opened. Usage policies of OSM services (identifying user agent, rate limits, attribution "(c) OpenStreetMap contributors") must be respected. Consider self-hosting or a commercial tile provider with a DPA if volume grows. Check the current status of EU adequacy for the UK and the hosting country of the Overpass instance when finalising the policy (Chapter V).

Desktop update checks and the web build expose IP addresses to GitHub (as a hosting provider); mention this in the privacy policy. The spec's sentence "Nothing else goes online" refers to application data, not to these infrastructure requests.

## 5b. Local exchange with other health apps (art. 9)

Optional feature, off by default ([health-integrations](../technical/health-integrations.md)). It lets the user (a) read weight, height and medical records (allergies, conditions, medications, vaccines) from Health Connect / Apple Health, (b) write their weight to those stores, and (c) export or import an HL7 FHIR file (International Patient Summary).

| Aspect | Analysis |
|---|---|
| Data | Data concerning health (art. 9(1)): weight, height, allergies, conditions, medicines, vaccines |
| Recipients | Only another app **on the same device** (the platform health store, which is the user's own store and a separate controller, Google or Apple, under their own terms) or a file the user saves/opens. The publisher receives nothing; there is no server and no network call in this feature |
| Legal basis | Explicit consent, art. 9(2)(a), given per direction by a dedicated switch (`health_read_consent`, `health_write_consent`, `health_records_consent`, default off), then confirmed again by the operating system's own permission dialog. For the household exemption (art. 2(2)(c)) the user remains the only person processing; the explicit consent is nevertheless collected because the data leaves the encrypted vault for, or enters it from, a store with another policy |
| Purpose | Keep weight (used for dose reminders and weight-based information) and the emergency card up to date without retyping; give the user's other health apps a medication list |
| Minimisation | Only the switched-on data types; history limited to one year; no background reads; the user ticks every item before it is merged; the export omits emergency contact, blood group, notes, photos and intake history |
| Withdrawal | Switch off in the Health apps screen (effect is immediate); OS permission removed in Health Connect / Health settings (the screen explains where and opens them). Already merged data stays in the vault until the user edits or erases it; data already written to the platform store is governed by that store (user can delete it there) |
| Transparency | Notice on the screen (data stays on the device, never sent to a server), privacy policy section to add, store declarations ([data-safety](../../store/play/data-safety.md), [app-privacy](../../store/apple/app-privacy.md)) |
| Security | Imported data enters the encrypted vault; FHIR files are **plain text**: the export screen warns before saving, and professionals are reminded that a received file is theirs to protect |
| Risks | File sent to the wrong person or an insecure app (user action, warned); a mismatching patient in an imported file (name check warning and preview); medical-record resources are third-party data of uncertain quality (marked as imported lines, never overwrite structured fields except weight) |

Health Connect and HealthKit are independent controllers for what they hold; PocketPharma only reads and writes through their public APIs and under their developer terms (Google Health Connect permissions policy; Apple HealthKit guidelines 5.1.3: no use for advertising, no storing in iCloud, no sale). **Privacy policy:** add a section "Health apps and files" (what, why, consent, local only, revocation, no transfer to the publisher) in the seven languages before the feature ships; Google requires the policy to mention Health Connect data and the in-app `VIEW_PERMISSION_USAGE` screen opens it.

## 6. Data-subject rights

| Right | How it is satisfied |
|---|---|
| Access, portability (Art. 15, 20) | Readable JSON export and encrypted backup, all data in the user's hands; standard HL7 FHIR (IPS) export readable by other health apps |
| Erasure (Art. 17) | "Erase everything": double confirmation, immediate; also uninstalling |
| Rectification (Art. 16) | Edit any record |
| Restriction, objection | Not applicable (no processing by the publisher); notifications can be disabled |
| Professional deleting a patient (Art. 17 on request of the patient) | "Delete patient": two confirmations, record, cabinet copy, treatments and photos removed and the vault rewritten ([data-model](../technical/data-model.md#deletion-semantics)) |

Requests addressed to the publisher about on-device data are answered by explaining that the publisher holds no such data.

## 7. DPO and records

*Judgment call:* a DPO (Art. 37) is mandatory for public authorities, for core activities involving regular and systematic large-scale monitoring, or for large-scale processing of special categories. The publisher does not process the health data (section 2), so **no DPO appointment is required on the current design**. Revisit if the architecture changes or the publisher begins to process data itself. Records of processing (Art. 30) are still recommended for the publisher's residual processing (support, reports).

## 8. DPIA-lite

A full DPIA (Art. 35) is not mandatory for the publisher because it does not process the data; this table is the proportionate risk record. Likelihood and severity: L/M/H.

| Risk | Likelihood | Severity | Mitigation | Residual |
|---|---|---|---|---|
| Lost or stolen device exposes health data | M | H | Encryption, PIN/password, auto-lock, lockout delay | Low with a password; moderate with a short PIN and file extraction ([security limits](../technical/security.md#limits)) |
| User sends a code to a wrong recipient or over an insecure channel | M | M | Explicit send screen, content preview, notice that the code is readable by anyone | Medium (user action) |
| Re-identification from a pseudonymised code | L | M | Removal of identifiers; wording "pseudonymised" | Low to medium |
| Map look-up reveals approximate location to third parties | M | L | Consent, approximate position, no identifiers | Low |
| Health data exchanged with another app or file reaches an unintended reader | L | H | Off by default, per-direction explicit consent plus OS permission, user-initiated only, preview before merge, plain-text file warning | Low to medium (user action) |
| Unrecoverable data after forgotten PIN | M | M | Clear warning at setup, backups | Accepted by design |
| Transfer wipes the old device and the new import fails | L | H | Wipe only after the new device shows the confirmation code | Low |
| Malicious update or compromised dependency | L | H | Signed updates, SBOM, dependency review ([CRA](cra-and-security-process.md)) | Low |
| Professional keeps patient data on an insecure device | M | H | Professional's own responsibility; documented; vault encryption; delete-patient function | Medium (outside publisher control) |
| Notifications reveal medicine names on a lock screen | M | M | Setting to hide details (recommended), short texts | Low |
| Self-medication information misunderstood as advice | M | H | Disclaimers, red flags, 112 path ([MDR document](mdr-intended-purpose.md)) | Medium |

## 9. Children and household data

A user may record data of children and other household members. Parental or guardian responsibility applies; the household exemption covers the user. The app is not directed at children and has no account, so Art. 8 (child's consent for information-society services) is not engaged. State in the policy that the app is intended for adults.

## 10. Checklist for the privacy policy (in `store/`)

Identity and contact of the publisher; statement that no personal data is collected by the publisher; list of the optional third-party requests (map, update check, web hosting) with purposes and legal basis; user rights and how they are met locally; warning about unencrypted share codes; retention (user-controlled); professional-profile statement (the professional is the controller); how to report security issues; date and version.
