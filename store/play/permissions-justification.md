# Google Play — Permissions and declaration text

Verify against the final merged `AndroidManifest.xml` before submitting; remove from this list anything that is not present and never add a permission that is not justified here.

| Permission | Where / when | Notes |
|---|---|---|
| `CAMERA` | Scanning barcodes, QR and GS1 DataMatrix; photographing the front/back of a box | Runtime prompt on first scan. Declare `<uses-feature android:name="android.hardware.camera" android:required="false"/>` so devices without a camera can still install; manual entry exists |
| `POST_NOTIFICATIONS` (Android 13+) | Medication reminders and alerts | Runtime prompt; ask in context (when the first reminder is created), not at first launch |
| `SCHEDULE_EXACT_ALARM` | Fire a dose reminder at the exact time requested | **Recommended** — see below |
| `ACCESS_COARSE_LOCATION`, `ACCESS_FINE_LOCATION` | Centre the map and find nearby pharmacies/hospitals | **Foreground only**; do **not** declare `ACCESS_BACKGROUND_LOCATION`. Optional; the user can type an address instead |
| `INTERNET` (normal) | Optional map look-ups, only after consent | No dialog |
| `RECEIVE_BOOT_COMPLETED` (normal; only if present) | Re-schedule pending reminders after a restart | Needed because alarms are cleared on reboot |
| Files | System file picker (Storage Access Framework) for import/backup | **No** `READ/WRITE_EXTERNAL_STORAGE`, no `MANAGE_EXTERNAL_STORAGE`, no `READ_MEDIA_*` |

## Exact alarms: SCHEDULE_EXACT_ALARM vs USE_EXACT_ALARM

- `USE_EXACT_ALARM` is granted automatically at install but Google Play restricts it to apps whose **core function is an alarm clock, timer or calendar**. A medication-reminder app is not clearly in that group; declaring it risks rejection and removal.
- `SCHEDULE_EXACT_ALARM` is the policy-compliant choice for a reminder app: the user grants it (Settings > Special app access > Alarms & reminders). On Android 14+ it is **denied by default** for newly installed apps targeting 13+, so the app must handle the denied state.

**Recommendation: declare `SCHEDULE_EXACT_ALARM` only (never both).** Check `AlarmManager.canScheduleExactAlarms()`; if false, show an explanation and a button opening `ACTION_REQUEST_SCHEDULE_EXACT_ALARM`; if the user declines, fall back to inexact alarms (`setAndAllowWhileIdle`) and tell the user reminders may be late. Use `setExactAndAllowWhileIdle` / `setAlarmClock` only for dose reminders.

### Text for the Play Console exact-alarm declaration

> PocketPharma lets users organise the medicines they keep at home and schedule dose reminders chosen by the user (for example "08:00 and 20:00 every day"). A reminder that arrives several minutes late can cause a missed or doubled dose, so the reminder must fire at the exact time the user set. Exact alarms are used only for these user-created, user-visible medication reminders, scheduled for the next 48 hours, and never for background work, ads or sync. The permission is requested in context, with an explanation, and the app works with inexact alarms if the user declines.

### Text for the camera / location prompts (also reuse in the privacy policy section 8)

- Camera: "To scan the barcode or QR code on a medicine box and to photograph the box. Images stay on your device."
- Location: "To centre the map on you and find pharmacies and hospitals nearby. Used only while the app is open; optional."
- Notifications: "To remind you of medicine doses and show expiry/stock alerts."
