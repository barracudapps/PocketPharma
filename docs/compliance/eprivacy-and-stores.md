# ePrivacy and store declarations

Related: [gdpr](gdpr.md), [mdr-intended-purpose](mdr-intended-purpose.md). Store forms change often; **re-check the current console wording before each submission**. The answers below follow the architecture in [PRODUCT_SPEC](../PRODUCT_SPEC.md).

## ePrivacy

Directive 2002/58/EC Art. 5(3) requires consent to store or access information on a user's terminal unless it is strictly necessary to provide the service the user requested.

- PocketPharma uses **no cookies, no advertising identifiers, no analytics, no fingerprinting, no third-party SDK that phones home**.
- Local storage of the vault (file or IndexedDB), the service-worker cache and the stored settings are strictly necessary for the service requested; no consent banner is needed.
- The map's network requests are triggered by the user and covered by explicit consent ([gdpr](gdpr.md#5-map-third-parties)).
- Keep it that way: adding any analytics, crash reporting or ad SDK would change the store declarations, the GDPR analysis and the privacy policy, and would need consent.

## Google Play

### Policy position

- **Health apps declaration** (Play Console, App content): declare that the app handles health information and states that it is **not a medical device** and not for diagnosis; provide the same statement in the listing. Google's health-content policies expect a clear disclaimer and no misleading medical claims; align with the MDR analysis. *Judgment call:* if the helper is judged decision support, Play may ask for regulatory evidence for the markets targeted.
- Privacy policy URL is required (use the one from `store/`), with in-app access.
- Target the required API level; ship an **AAB**; first release on the internal track.

### Data safety form

| Question | Suggested answer | Note |
|---|---|---|
| Does the app collect or share user data? | Health data, contacts and photos are processed on device only: **not collected** (not transmitted off device). Approximate location is sent to third-party map services at the user's request: declare as optional, shared with third parties, purpose "app functionality" | Conservative reading; verify against Google's definition of "collect" and "share" at submission |
| Is data encrypted in transit? | Yes (HTTPS to map services) | |
| Can users request deletion? | Yes, in-app "erase everything"; no account | |
| Data not collected: personal info, financial info, messages, audio, files, app activity, device identifiers | None | |

### Sensitive permissions and justifications

| Permission | Why | Notes for review |
|---|---|---|
| `CAMERA` | Scan barcodes, QR and GS1 DataMatrix; photograph box fronts and backs | Requested at first use; alternative manual entry; images stay in the encrypted vault |
| `POST_NOTIFICATIONS` (Android 13+) | Medication reminders | Runtime request with `ensure_notification_permission`; app works without it |
| Exact alarms (`SCHEDULE_EXACT_ALARM`, or `USE_EXACT_ALARM`) | Time-critical medication reminders | `USE_EXACT_ALARM` is restricted by Play to apps whose core function is alarm, timer or calendar; **review risk**. Prefer `SCHEDULE_EXACT_ALARM` (user-granted from Android 14) with a graceful fallback to inexact alarms, and complete the permission declaration with the medication-reminder justification |
| `ACCESS_COARSE_LOCATION` | Show nearby pharmacies and hospitals | Foreground only, approximate, after in-app consent; **no background location**, so no background-location declaration |
| `RECEIVE_BOOT_COMPLETED` | Reschedule reminders after reboot | Not a sensitive permission |
| `INTERNET` | Map, updates | |

No `READ_CONTACTS`, no storage-wide access (use the system file picker for export and import), no advertising ID. Also set `allowBackup=false` and disable auto-backup of the vault.

## Apple App Store

- **App Privacy ("nutrition labels")**: choose "Data Not Collected" if the review of Apple's definition (data transmitted off device and retained beyond servicing a real-time request) leads to that; otherwise declare approximate location, not linked to identity, not used for tracking, purpose "App Functionality". Tracking: **No**.
- Privacy policy URL and in-app link.
- **Privacy manifest** (`PrivacyInfo.xcprivacy`): declare required-reason APIs used by the toolchain and dependencies (file timestamps, user defaults, disk space) and aggregate third-party SDK manifests.
- Usage strings in `Info.plist`: `NSCameraUsageDescription` (scanning and box photos), `NSLocationWhenInUseUsageDescription` (nearby care), notification authorisation requested at first reminder; consider `NSPhotoLibraryUsageDescription` only if gallery import exists.
- Review guidelines: **1.4.1** (medical apps that could provide inaccurate information or be used for diagnosis face extra scrutiny; state clearly the app is not for diagnosis and cite sources of information), **5.1.1** (data collection and consent), **5.1.3** (health data may not be used for advertising or sold). Provide review notes explaining the knowledge base sources and the absence of accounts.
- No account, so account-deletion requirement does not apply; "erase everything" covers data deletion.

## Pre-submission checklist

Privacy policy matches [PRODUCT_SPEC](../PRODUCT_SPEC.md) and [gdpr](gdpr.md); listing text matches the intended purpose; screenshots show the disclaimer; all seven languages checked; permission rationales in-app; data-safety and privacy-label answers identical across stores; accessibility statement linked; SBOM and signed artefacts for the release.
