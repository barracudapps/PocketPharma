# Data model

Source: `crates/pp-core/src/model.rs`. Everything the user owns lives in one `Vault` (`VAULT_SCHEMA = 1`), serialised to JSON, compressed and encrypted as one blob ([security](security.md)). Identifiers are UUID v4 in simple (hex) form (`new_id()`).

```mermaid
erDiagram
  Vault ||--|| Profile : has
  Vault ||--|| Settings : has
  Vault ||--|| Pharmacy : "own cabinet"
  Pharmacy ||--o{ StockItem : contains
  Vault ||--o{ Person : household
  Vault ||--o{ Regimen : treatments
  Vault ||--o{ Intake : log
  Vault ||--o{ Contact : professionals
  Vault ||--o{ Patient : "professional profile"
  Patient ||--|| Pharmacy : "cabinet copy"
  Patient ||--o{ Regimen : treatments
  Vault ||--o{ Attachment : photos
  Vault ||--o{ LearnedProduct : "scan memory"
  Vault |o--o| PendingTransfer : transfer
  Person ||--o{ Regimen : takes
  Regimen ||--o{ Intake : answered_by
  StockItem }o--o| Regimen : linked
```

## Vault

| Field | Type | Notes |
|---|---|---|
| `schema` | `u32` | Format version (`1`). Bump with a migration when fields change incompatibly. |
| `profile` | `Profile` | `kind` (`personal` or `professional`), `display_name`, `specialty` (professionals), `created_at`. The profile is chosen once and is exclusive. |
| `settings` | `Settings` | See below. |
| `lock` | `LockKind` | `none`, `pin`, `password`. With `none` the vault is still encrypted, but with an empty passphrase (see [security](security.md#limits)). |
| `pharmacy` | `Pharmacy` | The user's own cabinet (`id`, `name`, `items`). |
| `people` | `Vec<Person>` | Household members. A personal vault starts with one `is_self` person. Empty for professionals. |
| `regimens` | `Vec<Regimen>` | Treatments. |
| `intakes` | `Vec<Intake>` | Intake log, pruned by `prune_history` (default 400 days). |
| `contacts` | `Vec<Contact>` | "My professionals". |
| `patients` | `Vec<Patient>` | Professional profile only. |
| `attachments` | `Vec<Attachment>` | Photos (downscaled JPEG, base64) referenced by `photo_front` / `photo_back`. |
| `learned` | `Vec<LearnedProduct>` | Barcode to product memory from earlier scans. |
| `transfer` | `Option<PendingTransfer>` | Set on the old device while waiting for the confirmation code. |
| `dismissed_alerts` | `Vec<String>` | Alert ids the user dismissed. Ids embed the situation (date, quantity), so a changed situation raises the alert again ([alerts-and-scheduling](alerts-and-scheduling.md)). |

All collections use `#[serde(default)]`, which lets older vaults load after fields are added.

## Settings

| Field | Default | Meaning |
|---|---|---|
| `lang` | `en` | One of `fr nl en de it pt es`. |
| `expiry_warning_days` | `30` | Threshold for "expires soon". |
| `auto_lock_minutes` | `5` | `0` = never. |
| `notifications` | `true` | Reminders. |
| `disclaimer_accepted` | `false` | "Not a medical device" notice accepted. |
| `map_consent` | `false` | Consent to the online map look-ups. |
| `country` | `BE` | Selects the catalogue and the map default. |
| `theme` | `system` | `system`, `light`, `dark`. |

## StockItem

One box, bottle or tube.

| Field | Type | Notes |
|---|---|---|
| `id`, `name` | string | |
| `ingredients` | `Vec<String>` | Lower-case INN, e.g. `paracetamol`. |
| `strength` | string | Text as printed ("500 mg"). |
| `strength_mg` | `Option<f64>` | mg of the main ingredient per unit, used by the mg/24 h check. |
| `form` | `DosageForm` | 16 values (tablet, capsule, syrup, drops, sachet, spray, cream, ointment, gel, suppository, injection, inhaler, patch, lozenge, eye drops, other). `key()` gives the i18n key `form.*`, `unit_key()` the dose unit `unit.*`. |
| `quantity`, `package_size` | `f64`, `Option<f64>` | Remaining units. |
| `expiry` | `Option<NaiveDate>` | |
| `batch`, `gtin`, `serial` | string | From the GS1 DataMatrix when scanned. |
| `notes`, `location` | string | Free text. |
| `low_stock_threshold` | `Option<f64>` | Low-stock alerts exist only when set. |
| `max_units_per_day` | `Option<f64>` | Maximum units per 24 h; overrides the knowledge base for the unit check. |
| `prescription_only` | bool | Rx flag. |
| `photo_front`, `photo_back` | `Option<String>` | `Attachment` ids. |
| `updated_at` | `NaiveDateTime` | |

## Person

Identity: `id`, `name`, `birth_date`, `color`, `is_self`, `text_only`. `age_years(today)` caps at 150, `age_months(today)` gives completed months. `is_child` means under 12.

Emergency card (see [mdr-intended-purpose](../compliance/mdr-intended-purpose.md)): `allergies`, `conditions` (knowledge-base ids), `blood_type`, `ice_name`, `ice_phone`, `medical_notes`.

**Advanced medical record** (all `#[serde(default)]`: a vault stored by an older version loads unchanged). The dose calculation and the interaction checks read these fields ([dosing-engine](dosing-engine.md)).

| Field | Type | Notes |
|---|---|---|
| `weights` | `Vec<Measurement { date, value }>` | Dated weights in kg, any order, one per day (`record_weight` replaces the same day, stores the value as entered, rejects values outside 0-500). `latest_weight()`, `weight_on(day)` (latest on or before a day), `weights_sorted()`. |
| `weight_kg` | `Option<f64>` | Kept in sync with the latest dated weight (`sync_weight`). Never used by a calculation on its own: the calculation needs a **dated** weight. |
| `height_cm` | `Option<f64>` | BMI (`bmi(today)`) is informative, adults only, never used in a calculation. |
| `sex` | `female`, `male`, `unspecified` | Information only. |
| `pregnant`, `pregnancy_due` | `bool`, `Option<NaiveDate>` | Due date gives the weeks (`pregnancy_weeks`) and the trimester; without it the strictest reading applies. |
| `breastfeeding` | `bool` | |
| `kidney`, `liver` | `Impairment`: `unknown`, `none`, `mild`, `moderate`, `severe` | Declared by the user; rules fire for the declared level or worse. |
| `vaccinations` | `Vec<Vaccination { id, name, date, note }>` | |
| `care_team` | `Vec<CareContact { id, name, role, phone }>` | Doctors, pharmacist of this person. |

**Migration.** `Vault::migrate()` (called when the vault is unlocked, idempotent) moves a legacy `weight_kg` that has no history into `weights`, dated with the day the vault was created: the real date is unknown, so the oldest plausible one is used. A child's dose is then refused until the weight is entered again (safe direction). No schema bump is needed.

**Sharing and anonymisation.** The medical record never leaves the vault by the sharing protocols: the anonymised package (`share::anonymised_package`) carries only an alias and the age of each person, the household package carries cabinet items only, and `merge` works on stock items. Only a full encrypted transfer (`PPT1`) carries the whole vault, record included.

## Regimen and Frequency

`Regimen`: `person_id`, optional `item_id` (the intake decrements this stock), `medicine_name` (copied or free text), `dose` (units per intake), `frequency`, `start`, optional `end`, `instructions`, `prescribed_by`, `active`. `is_running(day)` is true when active and `start <= day <= end`.

`Frequency` is a tagged enum (`kind`):

| Variant | Fields |
|---|---|
| `daily` | `times` (clock times each day) |
| `weekly` | `weekdays` (1 = Monday ... 7 = Sunday), `times` |
| `every_hours` | `hours`, `start_time` |
| `as_needed` | `min_interval_hours`, `max_per_day` |

Example: "1 tablet 3 times a day for 5 days for Emma" becomes `dose = 1`, `Daily { times: default_times(3) }` (08:00, 13:00, 20:00), `end = start + 4 days`.

## Intake

`regimen_id`, `person_id`, `item_id`, `scheduled` (the slot answered, `None` for ad hoc), `at`, `amount`, `status` (`taken` or `skipped`). `Vault::record_intake` decrements stock only for `taken` (never below 0); `undo_intake` restores it.

## Other entities

- `Contact`: `name`, `specialty`, `phone`, `email`, `address`, `notes`, `favorite`.
- `Patient` (professional profile): `label` (typed by the professional, never present in a received package), `notes`, `pharmacy` (cabinet copy), `regimens`, `last_import`.
- `Attachment`: `id`, `mime`, `data_b64`.
- `LearnedProduct`: `gtin`, `name`, `ingredients`, `strength`, `form`; looked up with `gs1::same_product_code`.
- `PendingTransfer`: `transfer_id`, `created_at`.

## Deletion semantics

| Operation | Effect |
|---|---|
| `remove_item` | Removes the item and its photos; regimens and intakes keep their text but lose the link. |
| `remove_person` | Removes the person, their regimens and the intakes of those regimens. |
| `purge_patient` | Removes the patient, its cabinet, regimens, referenced photos and related dismissed alert ids. The caller must then persist the vault: the whole blob is rewritten, so no copy remains in the app. |
| Erase everything | `vault_wipe` on the host (or IndexedDB deletion). |
