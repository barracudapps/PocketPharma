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
| Health Connect / health data APIs | No | Not used; no data leaves the device |
| Human-subjects / health research | No | Not provided |
| Government health app / contact tracing | No | Not provided |

## Regulated medical device?

State: **The app is not a regulated medical device.** Rationale: it organises information entered by the user, shows public-leaflet information and generic limits, never diagnoses or prescribes, does not compute individual doses, and tells the user at every self-medication screen to consult a professional and to call 112 in emergencies (see `docs/PRODUCT_SPEC.md`, "Purpose & positioning").

## Supporting points for review

- Disclaimer ("not a medical device / ask a healthcare professional") is in the first screen of the listing text (full description, every language) and the Terms of Use: `https://barracudapps.github.io/PocketPharma/legal/terms.en.html`.
- Data sources: BDPM/ANSM (France), AEMPS (Spain), AIFA (Italy) official open data, credited in the Terms.
- No health data collected or shared (see `data-safety.md`).
- No misleading health claims in title, short description, graphics or screenshots (do not add words like "cure", "treat", "diagnose", "clinically proven").
- Recommended store category: **Medical** (or Health & Fitness if Google flags the Medical category for extra requirements).
