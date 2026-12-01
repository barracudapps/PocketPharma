# Apple App Store — App Privacy ("nutrition label") and review notes

Privacy Policy URL (App Store Connect > App Privacy and per localisation):
`https://barracudapps.github.io/PocketPharma/legal/privacy-policy.en.html` (localised pages: `privacy-policy.<lang>.html`, same folder).

## App Privacy answers

**Do you or your third-party partners collect data from this app?  ->  No, we do not collect data from this app.**

Result on the product page: **Data Not Collected.**

Justification (Apple's definition: "collect" = transmit data off the device in a way that lets you or your partners access it for longer than needed to serve the real-time request):
- All user data (including health data) is stored only on the device in an encrypted file; no server of the publisher exists; no account.
- No analytics, advertising, attribution or crash-reporting SDKs. No tracking: **no ATT prompt**, no `NSUserTrackingUsageDescription`, "Tracking = No".
- Optional map look-ups (OpenStreetMap tiles, Overpass, Nominatim) are sent directly from the device to open services after in-app consent; the publisher receives nothing. If App Review disagrees, the fallback is to declare *Coarse Location -> App Functionality -> not linked to identity -> not used for tracking*; nothing else.

## HealthKit (optional "Health apps" screen)

- Result of the nutrition label stays **Data Not Collected**: HealthKit data is read and written on the device only and never transmitted off it ("collect" means transmitting off the device). Do not tick Health & Fitness.
- Capabilities to enable on the App ID (developer portal) and in the profile: **HealthKit** and, for clinical records, **HealthKit > Health Records** (entitlements `com.apple.developer.healthkit` and `com.apple.developer.healthkit.access = health-records`, already in `project.yml`). Apple may ask for a justification for Health Records.
- Info.plist strings (English, `src-tauri/Info.ios.plist`): `NSHealthShareUsageDescription`, `NSHealthUpdateUsageDescription`, `NSHealthClinicalHealthRecordsShareUsageDescription`.
- App Store Connect: tick that the app uses HealthKit (App Information); Guideline 5.1.3 (health data): no advertising or data-mining use, no storing in iCloud, no disclosure to third parties - all true.
- Privacy manifest: no new tracking; HealthKit needs no required-reason API entry.

## Privacy manifest (`PrivacyInfo.xcprivacy`)
`NSPrivacyTracking = false`; no tracking domains; no collected data types; declare required-reason APIs only if the build uses them (e.g. file timestamp, user defaults, disk space) with the reason codes Xcode reports.

## Permission strings (Info.plist)
- Camera: "PocketPharma uses the camera to scan the barcode of a medicine box and to photograph the box. Images stay on your device."
- Location (when in use): "PocketPharma uses your approximate position to show pharmacies and hospitals nearby. Optional."
- Notifications are requested at runtime (medication reminders).

## Age rating
Answer the questionnaire truthfully: no violence, no mature content, no gambling, no unrestricted web access, no user-generated content. For the "medical or wellness" topic question, answer that the app contains **medical information (informational, non-diagnostic)**. Expected result 4+ (Apple may assign a higher value; accept it).

## App Review notes (paste in "Notes")

> PocketPharma helps people organise the medicines kept at home (cabinet, reminders, expiry/stock alerts, professional contacts). It is **not a medical device** (EU MDR 2017/745): it does not diagnose, does not compute patient-specific doses and does not replace a doctor or pharmacist.
>
> **Guideline 1.4.1 (medical apps):** every self-medication screen states that the information is not medical advice and recommends consulting a pharmacist or doctor; emergency symptoms show only "call 112". The self-medication helper lists active ingredients that the **public leaflets** of non-prescription products mention, filtered by declared age/conditions, with the warnings and maximum adult daily dose printed in those leaflets. Medicine data comes from official open data: SAM v2 (Belgium), BDPM/ANSM (France), AEMPS (Spain), AIFA (Italy). Food supplements and parapharmacy names come from Open Food Facts (crowd-sourced, ODbL) and are labelled as such; they are only used to name a product, never for dosing or warnings. No health data is sent to any server.
>
> **No account, no login, no in-app purchases required to review.** At first launch choose the "Personal" profile (or "Professional" to see the patient list). The PIN/password lock is optional.
> - Camera permission is used to scan barcodes / QR / GS1 DataMatrix; manual entry is possible without it.
> - Location is optional (centre the map, nearby pharmacies); an address can be typed instead. The map asks for consent before the first online look-up.
> - Data is local and encrypted (Argon2id + XChaCha20-Poly1305). A forgotten PIN cannot be recovered, by design; the app offers encrypted backups and "Erase everything".
> - Sharing creates codes/files that the **user** sends by SMS/e-mail/QR; the app does not transmit anything itself.
> - **HealthKit (optional, off by default):** Settings > Health apps (or the heart button on a household member) lets the user import weight, height and, where Apple Health Records is available, allergies, conditions, medications and vaccines, and save a weight to Apple Health, only after switching an option on and accepting Apple's permission sheet, and only when tapping a button. Data stays on the device (encrypted vault) and is never sent to a server, used for advertising or stored in iCloud. The same screen exports/imports a standard HL7 FHIR (IPS) file the user saves or opens with the system file dialog. To test: choose the "Personal" profile, open Settings > Health apps; with no Health data the screen shows "nothing found".
>
> Support / contact: barracudapps@gmail.com

## Other App Store Connect items
- Category: Medical (primary) or Health & Fitness; secondary: Productivity.
- Support URL / Marketing URL: https://barracudapps.github.io/PocketPharma/legal/index.html
- Copyright: "(c) 2026 BarracudApps".
- Export compliance: the app uses standard encryption (Argon2id, XChaCha20-Poly1305) for local data; answer the encryption questions accordingly (exempt as data-at-rest only / `ITSAppUsesNonExemptEncryption` per your legal assessment).
- Metadata files per locale: `store/apple/metadata/<locale>/{name,subtitle,description,keywords}.txt` (locale `it-IT` should be entered as "Italian" in App Store Connect). Promotional text and "What's New" can reuse `store/play/whatsnew/`.
- Screenshot sizes: 6.9" 1320 x 2868 (or 1290 x 2796), 6.5" 1284 x 2778 / 1242 x 2688, iPad 13" 2064 x 2752 if iPad is supported.
