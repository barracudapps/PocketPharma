# Google Play — Health apps declaration (Play Console > App content > Health apps)

> Google updates the exact labels from time to time. Pick the closest current option; the reasoning below stays valid.

## Does the app have health features?  **Yes**

Features: medication cabinet, treatment schedules and reminders, expiry/stock alerts, an informational self-medication helper based on public leaflets, contacts of health professionals, map of nearby pharmacies/hospitals, anonymised sharing with professionals.

## Categories to tick

| Category | Tick? | Why |
|---|---|---|
| **Medication / treatment management and reminders** (closest label to "medication management" within the Medical / Disease & condition management group) | **Yes** | Core purpose: organise home medicines and remind of doses |
| Health & medical reference / information | **Yes**, if offered | The self-medication helper shows information from public leaflets of non-prescription products, with warnings and a "call 112" path |
| Clinical decision support (diagnosis, triage for clinicians) | **No** | The app does not diagnose, does not compute patient-specific doses and gives no clinical recommendations |
| Medical device functionality / "Medical device" (regulated) | **No** | Not a medical device under EU MDR 2017/745 (or FDA/other regimes); no intended medical purpose of diagnosis/monitoring |
| Activity and fitness tracking, nutrition and weight, sleep, stress/mental acuity, women's health | No | Not provided |
| Health Connect / health data APIs | **Yes, once the Health Connect build ships** (was No before) | Optional, off by default, user-initiated local exchange: read weight, height, medical records (allergies, conditions, medications, vaccines); write weight. No data leaves the device. See "Health Connect declaration" below |
| Human-subjects / health research | No | Not provided |
| Government health app / contact tracing | No | Not provided |

## Health Connect declaration (must be done **before uploading** the build that contains the permissions)

Play Console > App content > **Health apps** (declare the Health Connect use) and **Sensitive permissions / Health Connect permissions declaration form**. Without them the upload is rejected or the app is blocked at review.

Permissions in the manifest and the justification to enter for each (one data type = one use; delete from the manifest any you do not declare):

| Permission | Justification text (adapt) |
|---|---|
| `READ_WEIGHT`, `READ_HEIGHT` | "Reads the user's weight and height, only when the user taps Import, to keep the profile used for weight-based medicine information up to date. Stored encrypted on the device only." |
| `READ_HEALTH_DATA_HISTORY` | "Lets the user import up to one year of weight and height history (without it Health Connect returns only 30 days)." Drop it if history is not wanted |
| `WRITE_WEIGHT` | "Saves the weight the user entered in PocketPharma to Health Connect, only when the user taps Send." |
| `READ_MEDICAL_DATA_ALLERGIES_INTOLERANCES`, `_CONDITIONS`, `_MEDICATIONS`, `_VACCINES` | "Lets the user import their allergies, health problems, current medicines and vaccines into the emergency card and medicine list, after reviewing and ticking each item. Read only." (Google reviews medical-records permissions closely: be ready to show the review screen and the privacy policy section.) |

Also required:
- A privacy policy that mentions Health Connect data (URL already linked); the app answers `VIEW_PERMISSION_USAGE` / `ACTION_SHOW_PERMISSIONS_RATIONALE` by opening it (`HealthRationaleActivity`).
- A short video / screenshots of the in-app permission flow if Google asks (Settings > Health apps).
- Confirmation that data is not used for advertising, not sold, not transferred to third parties, and not used for model training.
- Category choice: keep **Medication management**; additionally tick **Health & fitness data** only if the form insists.
- Target API and review timing: allow extra days for the Health Connect review.

If the declaration cannot be completed in time, remove the eight `android.permission.health.*` lines, the `<queries>` entry and the privacy activity/alias from `AndroidManifest.xml`; the plugin then reports `unauthorized`/`unavailable` and the rest of the app is unaffected.

## Regulated medical device?

State: **The app is not a regulated medical device.** Rationale: it organises information entered by the user, shows public-leaflet information and generic limits, never diagnoses or prescribes, does not compute individual doses, and tells the user at every self-medication screen to consult a professional and to call 112 in emergencies (see `docs/PRODUCT_SPEC.md`, "Purpose & positioning").

## Supporting points for review

- Disclaimer ("not a medical device / ask a healthcare professional") is in the first screen of the listing text (full description, every language) and the Terms of Use: `https://barracudapps.github.io/PocketPharma/legal/terms.en.html`.
- Data sources: BDPM/ANSM (France), AEMPS (Spain), AIFA (Italy) official open data, credited in the Terms.
- No health data collected or shared (see `data-safety.md`).
- No misleading health claims in title, short description, graphics or screenshots (do not add words like "cure", "treat", "diagnose", "clinically proven").
- Recommended store category: **Medical** (or Health & Fitness if Google flags the Medical category for extra requirements).
