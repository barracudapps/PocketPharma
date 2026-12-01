# Health app integrations

PocketPharma can exchange health data with other health apps **on the same device or through a file the user holds**, only with explicit, per-direction consent. Nothing goes to a server: the exchange is local (see [architecture](architecture.md), [security](security.md), and the GDPR analysis in [gdpr](../compliance/gdpr.md)).

| Channel | Platforms | Direction | Code |
|---|---|---|---|
| FHIR file (HL7 FHIR R4, International Patient Summary) | all | export, import | `crates/pp-core/src/fhir.rs`, `pages/health.rs` |
| Android Health Connect | Android 8+ (API 26+) | read weight, height, medical records; write weight | `src-tauri/plugins/pp-health/android` |
| Apple HealthKit | iOS 15+ (iPhone) | read body mass, height, clinical records; write body mass | `src-tauri/plugins/pp-health/ios` |
| Desktop, web (PWA) | - | none: the plugin answers `unsupported` and the UI hides the options | `src-tauri/plugins/pp-health/src/desktop.rs` |

## Consent model

Three vault settings (`model.rs`, `Settings`, all `#[serde(default)]` = **false**, so old vaults stay off):

| Flag | Meaning | OS permissions requested |
|---|---|---|
| `health_read_consent` | Read weight and height from the phone's health store | Health Connect: `READ_WEIGHT`, `READ_HEIGHT` (+ `READ_HEALTH_DATA_HISTORY` when the phone supports it). HealthKit: read `bodyMass`, `height` |
| `health_write_consent` | Write the person's weight | Health Connect: `WRITE_WEIGHT`. HealthKit: share `bodyMass` |
| `health_records_consent` | Read medical records | Health Connect: `READ_MEDICAL_DATA_{ALLERGIES_INTOLERANCES,CONDITIONS,MEDICATIONS,VACCINES}`. HealthKit: clinical types allergy / condition / medication / immunization |

Rules enforced in the UI (`health.rs`) and plugin:

1. A switch turns on only after the OS grants the permission; a refusal leaves it off with an explanation.
2. Reads and writes happen **only when the user taps** "Import now" / "Send my weight". There is no background sync, no change listener, no scheduled job.
3. The page states, next to the switches, that data stays on the device and is never sent to a server, and how to revoke (switching off stops use at once; the OS permission is removed in Health Connect > App permissions > PocketPharma, or Health > profile > Apps > PocketPharma).
4. Nothing is merged without a preview in which the user ticks items. Inactive items (resolved allergies, stopped medicines, entered-in-error) are unticked or dropped.
5. FHIR file export asks for confirmation and warns that the file is **not encrypted**.
6. The consent flags are part of the vault, so "Erase everything" and a transfer wipe reset them.

## Plugin `pp-health`

Local Tauri 2 mobile plugin (`src-tauri/plugins/pp-health`, crate `tauri-plugin-pp-health`, registered in `src-tauri/src/lib.rs`, permission `pp-health:default` in `capabilities/mobile.json`). Commands (JSON, camelCase), called from `bridge.js` as `plugin:pp-health|<command>`:

| Command | Arguments | Result |
|---|---|---|
| `status` | - | `{ state, store, records, granted[] }` |
| `request_permissions` | `kinds[]` | same as `status`, after the OS dialog |
| `read` | `kinds[]`, `days` (default 365) | `{ weights:[{ms,value}], heights:[{ms,value}], records:[<FHIR JSON text>] }` (kg, cm) |
| `write_weight` | `kg`, `timeMs` | `{ ok:true }` |
| `open_settings` | - | opens Health Connect settings / the Health app |
| `open_store` | - | Android only: Play Store page of Health Connect |

`state` is `available`, `not_installed`, `update_required` or `unsupported`; `kinds` are `weight_read`, `height_read`, `weight_write`, `records_read`.

### Android (Health Connect)

* Library `androidx.health.connect:connect-client:1.1.0`. Its `minSdk` is 26 while the app supports 24: the app manifest declares `<uses-sdk tools:overrideLibrary="androidx.health.connect.client"/>` and the plugin checks `SDK_INT >= 26` before touching the library (below that: `unsupported`).
* Android 14+: Health Connect is part of the OS (`available`). Android 8-13: it is the Play Store app `com.google.android.apps.healthdata`; `getSdkStatus` gives `not_installed` / `update_required` and the UI offers an install or update button (`open_store`). The manifest `<queries>` entry makes the app visible on Android 11+.
* Permissions are requested with `PermissionController.createRequestPermissionResultContract()` through Tauri's `startActivityForResult`; the result is read back from `getGrantedPermissions()` (source of truth).
* History: without `READ_HEALTH_DATA_HISTORY` Health Connect only returns data from 30 days before the first grant; the plugin requests it when `FEATURE_READ_HEALTH_DATA_HISTORY` is available and falls back to 30 days on `SecurityException`.
* **Medical records (PHR)**: `readMedicalResources` (library 1.1.0, still behind `@ExperimentalPersonalHealthRecordApi`, so opted in explicitly) is used only when `FEATURE_PERSONAL_HEALTH_RECORD` is available (Android 16 / recent Health Connect). The raw FHIR R4 resources are handed to `pp_core::fhir::parse_fhir_records`. Otherwise `records` is `false`, the switch is disabled and the UI says so. Read only: PocketPharma never writes medical records (no `WRITE_MEDICAL_DATA`).
* Privacy-policy screen (mandatory for Health Connect): `HealthRationaleActivity` answers `androidx.health.ACTION_SHOW_PERMISSIONS_RATIONALE` (Android 13 and lower) and, through the `ViewPermissionUsageActivity` alias, `VIEW_PERMISSION_USAGE` + `HEALTH_PERMISSIONS` (Android 14+). It opens the localised privacy policy in the browser.
* R8: `consumer-rules.pro` keeps the plugin classes (created by name from Rust).

### iOS (HealthKit)

* `HealthPlugin.swift` (static Swift package `ios/Package.swift`, built by `tauri-plugin` and linked into `libapp.a`). `HKHealthStore.requestAuthorization`, `HKSampleQuery` for `bodyMass` / `height` (kg, cm) and `HKClinicalRecord.fhirResource.data` for records; writes an `HKQuantitySample` for `bodyMass`.
* Apple never reveals whether **read** access was granted. `status.granted` therefore means "the user was asked" for read kinds (a refusal simply returns no data) and the real `sharingAuthorized` status for the write kind.
* Health Records exist only in some countries; `supportsHealthRecords()` decides `records`. Resources may be DSTU2, STU3 or R4: the parser reads the DSTU2 forms it needs (`substance`, `MedicationOrder`, string statuses).
* Entitlements (`project.yml`, mirrored in `pocketpharma_iOS.entitlements`): `com.apple.developer.healthkit = true`, `com.apple.developer.healthkit.access = [health-records]`. The HealthKit capability (and Health Records) must be enabled on the App ID in the Apple developer portal and in the provisioning profile before the first signed build.
* Info.plist (`src-tauri/Info.ios.plist` and the generated `Info.plist`): `NSHealthShareUsageDescription`, `NSHealthUpdateUsageDescription`, `NSHealthClinicalHealthRecordsShareUsageDescription`. The project does not localise `Info.plist` (the camera and location texts are English only, `CFBundleLocalizations` lists the seven languages), so these are English too. Adding `InfoPlist.strings` per language is a separate task for all permission texts.
* `HealthKit.framework` is linked via `project.yml`.

## FHIR export (IPS)

`fhir::export_person` -> `Bundle` `type: document`, profile `Bundle-uv-ips`. First entry `Composition` (LOINC 60591-5), second `Patient`. Pure function: `input_from_vault` builds a plain-value `ExportInput` and `build_ips_bundle(&input, bundle_id)` renders it (deterministic for a given `bundle_id`, ids are SHA-256-derived UUIDs; the local person id never appears in the file).

| PocketPharma | FHIR resource / element | Notes |
|---|---|---|
| `Person.name` | `Patient.name` (`text`, split into `given` / `family`) | |
| `Person.birth_date` | `Patient.birthDate` | |
| (no sex stored) | `Patient.gender = unknown` | extension point `PatientInput.gender` |
| `Person.allergies` (free text) | `AllergyIntolerance.code.text`, status `active`, verification `unconfirmed` | self-reported |
| `Person.conditions` (ids) | `Condition.code.text` (localised) + SNOMED CT for diabetes 73211009, asthma 195967001, hypertension 38341003, heart failure 84114007, kidney disease 90708001, liver disease 235856003, glaucoma 23986001, peptic ulcer 13200003, pregnancy 77386006 | `unconfirmed` |
| `Regimen` running today (`active`, start <= today <= end) | `MedicationStatement` (`status active`, `effectivePeriod`, `dosage.text`, `timing.repeat`, `doseAndRate.doseQuantity`, `asNeededBoolean`) | |
| `StockItem` of the regimen | `Medication`: `code.text` name (+ free strength), `code.coding` GTIN (`urn:oid:1.3.160`), `form.text`, `ingredient.itemCodeableConcept.text`, `ingredient.strength` (`strength_mg` per unit, UCUM `mg` / `1`) | referenced by `medicationReference` |
| `Person.weight_kg` | `Observation` body weight LOINC 29463-7, UCUM `kg`, dated at export time | `Person` has no date for it |
| (not stored yet) height | `Observation` LOINC 8302-2, UCUM `cm` | extension point `ObservationInput` |
| (not stored yet) vaccinations | `Immunization` + section 11369-6 | extension point `ImmunizationInput` |
| not exported | emergency contact, blood group, medical notes, photos, intake history | data minimisation |
| - | `Device` "PocketPharma" as `Composition.author` | |

Sections: Medication Summary 10160-0, Allergies and Intolerances 48765-2, Active Problems 11450-4 (always present, with `emptyReason` when empty, as IPS requires); Vital Signs 8716-3 and Immunizations 11369-6 only when they hold something. Timestamps carry the device UTC offset (`utc_offset_minutes`).

The file goes through the same mechanism as backups and JSON exports: `bridge.saveTextFile` (native save dialog / Storage Access Framework on Android, download in the browser). There is no share-sheet integration; the user picks the destination (including another app's folder or a cloud provider they trust) in the system file dialog. It is plain text: the UI warns before saving.

## FHIR import and merge

`fhir::parse_fhir(text)` accepts a `Bundle`, a single resource, or a JSON array of resources; `parse_fhir_records(&[String])` takes one resource per string (Health Connect, HealthKit); `preview_from_samples` turns plain platform measurements into a preview. The result is a `FhirPreview` (nothing merged yet).

| FHIR | Preview | Merge into `Person` |
|---|---|---|
| `AllergyIntolerance` (`code`, DSTU2 `substance`), reactions, criticality | `AllergyPreview` (inactive / refuted shown unticked; entered-in-error dropped) | appended to `allergies` (lower case, no duplicates) |
| `Condition` | `ConditionPreview` with `kb_id` when matched by SNOMED CT, ICD-10 category or the label in any of the 7 languages | matched: id added to `conditions`; unmatched: line in `medical_notes` |
| `MedicationStatement`, `MedicationRequest`, `MedicationOrder` (+ `Medication` by reference / `fullUrl`) | `MedicationPreview` (name, strength, dosage text, GTIN, ingredients) | line in `medical_notes` (see below) |
| `Observation` LOINC 29463-7 / 3141-9 (weight), 8302-2 / 8306-3 / 3137-7 (height); kg, g, lb, oz, cm, m, mm, in converted | `ObservationPreview` (dated, newest first) | latest selected weight -> `weight_kg` |
| `Immunization` | `ImmunizationPreview` (`completed` ticked by default) | line in `medical_notes` |
| `Patient` | name, birth date: shown as a warning when the name differs from the chosen person | not merged |

`apply_to_person(person, preview, selection, ApplyOptions)` merges the ticked items (`Selection::defaults` ticks active items and the latest weight/height). Medicines, vaccines, height and unmatched conditions have no structured field in `Person` yet, so by default they become de-duplicated lines in `medical_notes` (visible on the emergency card). `ApplyReport` also returns them **structured** (`weights` with dates, `heights`, `medications`, `immunizations`). Integrator checklist when the dated weight history, height, sex and vaccinations land in `Person`:

1. Export: push dated weights/height into `ExportInput.observations`, set `patient.gender`, fill `immunizations` in `input_from_vault`.
2. Import: write `ApplyReport.weights/heights/immunizations` into the new fields in `apply_to_person` (or in the caller) and pass `notes_for_unmapped: false`.
3. Optionally turn `ApplyReport.medications` into `Regimen`s.

Test fixtures: `crates/pp-core/tests/fixtures/` (an IPS patient summary as a hospital would produce it, a Health Connect allergy, an Apple DSTU2 allergy). Tests live in `fhir.rs` (`cargo test -p pp-core fhir`).

## Platform caveats

* Health Connect on Android 8-13 requires the Play Store app; on Android 14+ it is built in. Devices without Google Play services may have no Health Connect at all (`unsupported`).
* The medical-records API needs a recent Health Connect and is experimental in the client library; treat it as best effort. Test on a device with the feature before promising it in store texts.
* HealthKit is not available on iPad before iPadOS 17 and not on macOS (`unsupported`).
* A permission the user refused twice may no longer show the system dialog (Android auto-denies, iOS never re-asks): the UI keeps the switch off and offers "Open ... settings".
* Reading history is limited to one year in the UI (`days = 365`, 5 000 records per type).
* Time zones: platform timestamps are converted to the device's local time; FHIR strings keep the written local time.

## Testing

* `cargo test -p pp-core` (FHIR round trip, fixtures).
* Android: `npx tauri android build --apk --target aarch64`, install, open Settings > Health apps (or the heart button on a household member). Grant from the screen, or with `adb shell pm grant com.barracudapps.pocket_pharma android.permission.health.READ_WEIGHT` for development. Seed data with the Health Connect Toolbox or `adb shell am start -a androidx.health.ACTION_SHOW_PERMISSIONS_RATIONALE` to check the policy screen.
* iOS (needs a Mac and a device or simulator): `cargo clippy --target aarch64-apple-ios`, `swift build --sdk "$(xcrun --sdk iphoneos --show-sdk-path)" --triple arm64-apple-ios15.0` in `src-tauri/plugins/pp-health/ios` (compile check without signing), then `npx tauri ios build --no-sign`.
