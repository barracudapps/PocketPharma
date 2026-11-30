# Sharing protocols

Source: `crates/pp-core/src/share.rs` and `crates/pp-core/src/merge.rs`. No server is involved: codes are text that the user sends by SMS, e-mail, messaging app, QR code or file.

## Code formats

| Prefix | Kind (`share::Kind`) | Direction | Encrypted |
|---|---|---|---|
| `PPA1.` | `Anonymised` | patient to professional | No |
| `PPU1.` | `ProUpdate` | professional to patient | No |
| `PPH1.` | `Household` | partner / family, merged on the other side | No |
| `PPT1.` | (transfer, separate API) | old device to new device | Yes (one-time code) |

### `PPA1` / `PPU1` / `PPH1` (`encode` / `decode`)

```
code      = prefix base64url_nopad( deflate(json(Package)) || checksum )
prefix    = "PPA1." | "PPU1." | "PPH1."
checksum  = first 4 bytes of SHA-256( deflate(json(Package)) )
```

- JSON is DEFLATE-compressed at level 9 (`miniz_oxide`), the 4-byte checksum is appended to the compressed bytes, the result is encoded with URL-safe base64 without padding.
- `decode` accepts the code alone or embedded in longer text (an SMS or e-mail body): it finds the earliest prefix, then takes the longest run of `[A-Za-z0-9.-_]` characters.
- Errors: no prefix or invalid base64 gives `Error::Format`; checksum mismatch gives `Error::Corrupted` ("incomplete copy?"); prefix not matching the `kind` inside the JSON gives `Error::Format`; decompression is limited to 64 MiB.
- The checksum detects truncation and typos. It is **not** a MAC: anyone can forge a valid code.

Channel hints: `fits_sms` (<= 1500 characters, concatenated SMS), `fits_qr` (<= 2900 bytes, QR level L). `qr_svg` renders the QR code as SVG with a quiet zone.

### `Package`

| Field | Notes |
|---|---|
| `kind` | `Anonymised`, `ProUpdate`, `Household` |
| `created_at` | |
| `from` | `ProUpdate` only, e.g. "Dr Martin - GP"; empty otherwise |
| `message` | Free text from the professional |
| `items` | `Vec<StockItem>` |
| `regimens` | `Vec<SharedRegimen>`: `person_alias`, `person_age`, `item_id`, `medicine_name`, `dose`, `frequency`, `start`, `end`, `instructions` |

## Anonymisation rules

`anonymised_package(vault, now, include_regimens)` (patient side):

| Data | Treatment |
|---|---|
| Items: `notes`, `location`, `serial`, `photo_front`, `photo_back` | Cleared (`anonymise_item`) |
| Items: name, ingredients, strength, form, quantity, package size, expiry, batch, GTIN, thresholds, Rx flag | Kept |
| Person name and id | Replaced by alias `A`, `B`, ... in order of first appearance (`P27`... beyond 26), with the age in years if the birth date is known |
| Regimens | Only running ones, only if `include_regimens`; `instructions` emptied; `prescribed_by` and regimen id not included |
| Profile, contacts, intake log | Never included |

The unit test `anonymised_roundtrip_contains_no_identity` asserts that the JSON does not contain the user's name, the serial, the prescriber, the instructions nor the internal person id.

Residual identifiability: age, a medicine list, batch numbers and expiry dates can still single out a person, and the code is sent from the patient's own phone number or e-mail address. In legal terms this is **pseudonymised** health data rather than anonymous data (GDPR Recital 26). See [gdpr](../compliance/gdpr.md). The technical name "anonymised" is kept for compatibility with the specification.

`household_package` (`PPH1`) strips only the photos. Notes, location and serial numbers **are included**, which is intended between household members and is the reason the UI must state it before sending.

## Receiving and merging

`merge::plan(local, incoming)` then `merge::apply(local, plan, strategy, choices)`.

### Matching (`same_item`)

Two items are the same when, in order:

1. identical `id`; or
2. identical product code (`gs1::same_product_code`, compares GTIN-14 after left-padding) **and** same batch (or one batch empty); or
3. same folded name, same folded strength and same expiry date.

Each local item can be matched only once per plan.

### Plan

| Bucket | Meaning |
|---|---|
| `new_items` | No local match |
| `identical` | Match with no differing field |
| `conflicts` | Match with differences; `fields` lists i18n keys (`field.name`, `field.ingredients`, `field.strength`, `field.form`, `field.quantity`, `field.expiry`, `field.batch`, `field.notes`, `field.low_stock_threshold`, `field.max_units_per_day`, `field.prescription_only`) |

### Strategies

| `Strategy` | Conflicts |
|---|---|
| `KeepExisting` | Local version kept |
| `Overwrite` | Incoming replaces local; local `id` is kept so regimens stay linked; photos fall back to the local ones if the incoming has none |
| `Manual` | Per incoming item id, `Choice::Local` or `Choice::Incoming`; a missing choice keeps local |

New items are always added; if an incoming id already exists locally, a new id is generated. `MergeReport` returns counts (`added`, `updated`, `kept`, `unchanged`) and `id_map` (incoming id to local id) used to re-link imported regimens.

### Treatments from a professional

For `PPU1`, `shared_regimen_to_local(shared, person_id, item_id, prescribed_by)` creates a local `Regimen` for the household member chosen by the user, with `item_id` remapped through `id_map`.

### Professional side

Importing a `PPA1` creates a `Patient` (the professional types the label) or merges into an existing one with the same strategies. Sending back builds a `PPU1` with `from` and `message`.

## Device transfer (PPT1)

```
file = "PPT1." base64url_nopad( sealed_envelope_json )
sealed = SealKey::create(normalise(secret), KdfParams::default()).seal({ transfer_id, vault })
```

- `new_transfer_secret()` returns 16 characters of the alphabet `ABCDEFGHJKMNPQRSTUVWXYZ23456789` (no `0 O 1 I L`), grouped `XXXX-XXXX-XXXX-XXXX`, about 79 bits.
- `normalise_secret` keeps ASCII alphanumerics and upper-cases, so users may type lower case, spaces or no dashes.
- The vault in the file has `transfer = None`. `transfer_id` is a fresh id.
- The encryption is the same as at rest ([security](security.md)), keyed by the one-time secret rather than the PIN.
- `confirmation_code(transfer_id)` = first 4 bytes of `SHA-256("pocketpharma-transfer-confirm:" + transfer_id)` as a big-endian integer modulo 1,000,000, zero-padded to 6 digits.

```mermaid
sequenceDiagram
  actor U as User
  participant Old as Old device
  participant New as New device
  Old->>Old: new_transfer_secret(), export_transfer(vault, secret)
  Old->>Old: vault.transfer = {transfer_id}, save
  Old-->>U: shows secret (K7QM-2XPA-...) and saves PPT1 file
  U->>New: moves the file (cable, AirDrop, messenger) and types the secret
  New->>New: import_transfer(file, secret) -> (vault, confirmation code)
  New->>New: save vault, show 6-digit code
  U->>Old: types the 6-digit code
  Old->>Old: confirmation_code(transfer_id) matches?
  alt match
    Old->>Old: vault_wipe (old device is erased)
  else mismatch
    Old-->>U: error, nothing erased
  end
```

Properties and caveats:

- The old device is wiped only after the user proves the new device could decrypt: this avoids data loss through a mistyped secret or a corrupt file.
- The confirmation code proves possession of the secret and the file to the person at the new device; it is not an authentication of the new device to the old one over a channel. It is a human-in-the-loop check.
- Because the old device wipes, the data exists on one device only (specification).
- The file is as sensitive as the vault: delete it from messengers or mail after use.

## Test coverage

`share.rs` tests: anonymised round trip with embedded code and absence of identity; corrupted code rejected; transfer round trip with lower-cased secret and wrong-secret failure. `merge.rs` tests: plan buckets and the three strategies.
