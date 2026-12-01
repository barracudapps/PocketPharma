# Google Play — Data safety form (exact answers)

Source of truth: `docs/PRODUCT_SPEC.md` (100 % local, no account, no analytics, no ads, no tracker; allowBackup=false).
Privacy policy URL to enter: `https://barracudapps.github.io/PocketPharma/legal/privacy-policy.en.html`

## Section 1 — Data collection and security

| Question | Answer |
|---|---|
| Does your app collect or share any of the required user data types? | **No** |
| Is all of the user data collected by your app encrypted in transit? | Not shown / N/A (no data collected). If the console still shows it: **Yes** (every online request uses HTTPS) |
| Do you provide a way for users to request that their data be deleted? | Not shown / N/A. If shown: **Yes** — in-app "Erase everything" (double confirmation, immediate) and uninstalling the app; there is no account and nothing is held by the publisher |
| Does the app have an account-creation flow? | **No** (so no account-deletion URL is required) |
| Independent security review? | No (optional) |
| Follows the Families policy? | No — the app is not directed at children (see content-rating.md; set target audience 18+) |

## Section 2 — Data types (all unticked)

For every category (Location, Personal info, Financial info, **Health and fitness**, Messages, Photos and videos, Audio, Files and docs, Calendar, Contacts, App activity, Web browsing, App info and performance, Device or other IDs): **Collected = No, Shared = No**.

## Justification (to keep with the compliance file)

Google's definitions: *"Collect"* means transmitting data from the app off the user's device; data that is only processed on the device and never sent to the developer or a third party is not "collected". *"Share"* means transferring user data to a third party.

- Medication data, household members, treatments, intake history, professionals' contacts, photos of boxes, and settings are stored **only on the device** (web: IndexedDB) in an encrypted file (Argon2id → XChaCha20-Poly1305). They are never transmitted to the publisher or any server. Health data is therefore not "collected".
- No SDK that collects data (no analytics, crash reporter, ads, attribution) is included. Android cloud backup is disabled (`allowBackup=false`).
- Sharing features (anonymised code PPA1, PPU1, PPH1, backup, transfer PPT1) only produce a code or file; the **user** sends it through a channel of their choice (SMS, e-mail, QR, file). The app does not transmit it. This is a user-initiated action outside the app, not a transfer by the app to a third party.
- Optional online map features (only after in-app consent, only when used): OpenStreetMap tile servers receive IP + map area, Overpass API the coordinates of the searched area, Nominatim the typed address. These requests go directly from the device to open mapping services, are user-initiated, are not received, stored or accessible by the developer, and are disclosed in the privacy policy. Google's guidance excludes from "collection/sharing" data transfers that are initiated by the user, and data processed ephemerally (not retained beyond serving the request). We therefore answer **No / No**.
- Optional official pack photo for Spanish packs (only after in-app consent, user-initiated, withdrawable in Settings > Online services): cima.aemps.es (AEMPS, Spanish public authority) receives the 6-digit national code of the product and the IP address. The developer receives nothing; same reasoning, still **No / No**.
- Optional look-up of unknown barcodes (only after in-app consent, user-initiated, withdrawable in Settings > Online services): Open Food Facts / Open Products Facts / Open Beauty Facts (non-profit association, servers in France) receive the barcode number and the IP address. The developer receives nothing; same reasoning, still **No / No**.

- **Health Connect (optional, off by default, user-initiated):** the app can read weight, height and (where supported) medical records from, and write weight to, the user's own Health Connect store on the same phone, after an in-app switch **and** Health Connect's permission dialog. This is an on-device exchange with the platform; nothing is transmitted to the developer or to any server, so it is still not "collection" or "sharing" under Google's definitions. **Check the console wording at submission:** the Data safety form has a question on Health Connect / health data; if it asks whether the app *accesses* Health Connect data, answer according to the form's text (access without transmission off the device = not collected). If the reviewer insists, the conservative fallback is *Health info -> Health info (and Fitness info)*: Collected No / Shared No, with an explanation that the data is processed only on the device. See `docs/technical/health-integrations.md` and `health-apps-declaration.md`.

## Risk note and conservative fallback

Reviewers may consider that sending approximate coordinates to a third-party API is "sharing". If Google rejects "No data collected", change **only** the following and keep everything else as above:

- Location → **Approximate location** (coordinates are rounded/approximate per spec): *Collected: Yes; Shared: Yes (user-initiated, mapping service providers)*; **Optional** (users can decline); Purpose: **App functionality**; Processed ephemerally: **Yes**.
- Encrypted in transit: **Yes** (HTTPS). Deletion request: **Yes** (nothing is retained by us).
- Do **not** tick Health and fitness or any other type: they never leave the device (the optional Health Connect exchange is local, see above).

The in-app map consent screen and the privacy policy already describe exactly these transfers.
