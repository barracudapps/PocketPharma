# PocketPharma - User guide

*Version française : [guide-utilisateur.fr.md](guide-utilisateur.fr.md)*

PocketPharma helps you **organise the medicines you keep at home**: what is in the cabinet, when to take what, what expires, and who your health professionals are. Everything stays **on your device**, encrypted. There is no account, no server and no advertising.

> **Important.** PocketPharma is not a medical device. It does not diagnose, does not calculate a dose for a person and does not replace your doctor or pharmacist. In an emergency, call **112**.

## Contents

1. [Getting started](#1-getting-started)
2. [Adding a medicine](#2-adding-a-medicine)
3. [Household members](#3-household-members)
4. [Adding a treatment](#4-adding-a-treatment)
5. [Today's doses and reminders](#5-todays-doses-and-reminders)
6. [Alerts](#6-alerts)
7. [Self-medication helper](#7-self-medication-helper)
8. [Map](#8-map)
9. [My professionals](#9-my-professionals)
10. [Sharing with a professional](#10-sharing-with-a-professional)
11. [Receiving an update from a professional](#11-receiving-an-update-from-a-professional)
12. [Household sharing and merge](#12-household-sharing-and-merge)
13. [Changing device](#13-changing-device)
14. [Backup and export](#14-backup-and-export)
15. [Erase everything](#15-erase-everything)
16. [Professional profile](#16-professional-profile)
17. [Settings](#17-settings)
18. [FAQ](#18-faq)

---

## 1. Getting started

![First launch](../assets/screenshots/onboarding.png)

At first launch:

1. **Language.** Detected automatically (French, Dutch, English, German, Italian, Portuguese, Spanish) and changeable in settings.
2. **Disclaimer.** Read and accept: PocketPharma is an organisation and information tool, not a medical device.
3. **Profile.** This choice is **permanent and exclusive**:
   - **Personal**: your cabinet, treatments and household.
   - **Health professional** (doctor, pharmacist, nurse...): a list of patients imported from their codes. See [section 16](#16-professional-profile).
4. **Lock.** Choose:
   - a **6-digit PIN** (no sequences like 123456, no repeated digits);
   - or a **password** of at least 10 characters (a passphrase is best);
   - or no lock. Data is still encrypted, but without a secret the protection is very limited.
5. **Country.** Used to pick the medicine catalogue and the map.

**The PIN cannot be recovered.** If you forget it, your data is lost, by design: nobody, including us, can read it. Make [backups](#14-backup-and-export).

After 5 wrong attempts a waiting time applies and grows (30 seconds, then 5 minutes, then 15 minutes). The app **locks automatically** after inactivity (5 minutes by default).

## 2. Adding a medicine

![Dashboard](../assets/screenshots/dashboard.png)

![My cabinet](../assets/screenshots/pharmacy.png)

In **Cabinet**, tap **Add**. Four ways, from fastest to most manual:

### Scan (barcode, QR, DataMatrix)

![Scan](../assets/screenshots/scan.png)

Point the camera at the box. For European boxes with a **DataMatrix** (most prescription medicines) the app fills in the product code (GTIN), **expiry date**, **batch number** and **serial number**. If the product is known (catalogue or earlier scan) the name, active ingredient, strength and form are filled in as well. Always check against the box.

### Photos

Take a photo of the **front** and **back**. Photos are stored (encrypted) with the item, and the app also looks for a barcode in them.

For Spanish packs (barcode 847000...), you can optionally fetch the **official pack photo** published by AEMPS (CIMA). A consent dialog appears the first time; only the product's 6-digit national code and your IP address are sent to cima.aemps.es. You can withdraw consent in Settings > Online services. Without it, a built-in illustration of the dosage form is shown.

When a scanned barcode is in none of the catalogues (a food supplement, for example), the app can optionally look the product name up on **Open Food Facts** (non-profit, servers in France; also Open Products Facts and Open Beauty Facts). A consent dialog appears the first time; only the barcode number (and your IP address) is sent. The name, brand and quantity pre-fill the form, with "Open Food Facts (ODbL)" noted in the item's notes. Withdraw consent in Settings > Online services.

### Catalogue search

Type a few letters of the name or ingredient. The official catalogue bundled with the app suggests matching products.

### Manual entry

![Item form](../assets/screenshots/item-edit.png)

Fill in the form: name, active ingredient(s), strength, form, remaining quantity, expiry, batch, location (bathroom, fridge...), notes, **low-stock threshold**, **maximum units per 24 h**, prescription-only flag.

Tips:
- Enter the **strength in mg** when known: it drives the per-ingredient maximum-dose check.
- A product entered with a barcode is **remembered**: next time a scan is enough.

## 3. Household members

In **Household** (or from a treatment), add the people who take medicines: "Me", "Emma", "Dad"... Enter the **birth date** (used for age in the self-medication helper and alerts) and **weight** (informative only). Deleting a person also deletes their treatments and history.

## 4. Adding a treatment

![Quick add of a treatment](../assets/screenshots/regimen.png)

A treatment links a **medicine** (from your cabinet or free text), a **person**, a **dose**, a **frequency**, **start and end dates**, instructions and the prescriber.

Frequencies:

| Type | Example |
|---|---|
| N times a day (default times offered) | 3 times a day: 08:00, 13:00, 20:00 |
| Specific times | 07:30 and 19:30 |
| Weekdays | Monday and Thursday at 09:00 |
| Every N hours | every 8 hours from 06:00 |
| As needed | at least 6 h between doses, at most 4 per 24 h |

**Quick-add examples**

- "**1 tablet 3 times a day for 5 days for Emma**": pick the medicine, the person *Emma*, dose *1*, frequency *3 times a day*, duration *5 days*. Doses fall at 08:00, 13:00 and 20:00; you can change the times.
- "**2 capsules morning and evening, no end date**": dose *2*, *2 times a day*, no end date.
- "**Paracetamol as needed, at least 6 h apart, 4 per day maximum**": frequency *as needed*. The app tells you when the next dose is possible.

When a dose is marked *taken*, the medicine's **stock** goes down.

## 5. Today's doses and reminders

The **dashboard** lists today's doses by time and person. For each one:

- **Taken**: records it and decrements the stock;
- **Skipped**: you will not take it;
- **Undo**: goes back (stock is restored).

**Reminders.** System notifications alert you at the scheduled time. On mobile they are scheduled for the **next 48 hours** (they ring even when the app is closed). On desktop and web they work **while the app is open**. Allow notifications when the system asks. On recent Android versions an "alarms and reminders" permission can improve punctuality.

A dose not confirmed 2 hours after its time becomes a "missed dose" alert.

## 6. Alerts

Alerts are **computed live** from your data. They are information, never a block. You can dismiss one; it comes back if the situation changes.

| Alert | When | What to do |
|---|---|---|
| **Expired** | The expiry date has passed | Do not use; return to a pharmacy |
| **Expires soon** | Expiry within 30 days (configurable) | Use or replace |
| **Low / out of stock** | Quantity reaches the threshold you set, or 0 | Buy more |
| **Maximum dose exceeded** | More units in 24 h than the maximum set for the product, or more mg of one ingredient (across all brands, adults) than the leaflet maximum | Stop and ask a pharmacist or doctor. Check the leaflet |
| **Same ingredient twice** | Two running treatments of one person contain the same ingredient (e.g. two paracetamol brands) | Check with a pharmacist |
| **Missed dose** | A scheduled dose is unconfirmed for over 2 hours | Read the leaflet before catching up: do not double without advice |
| **Treatment without stock** | The product of a running treatment is empty or has under 3 days left | Buy in time |

Maximum-dose alerts depend on the strength and intakes you entered; they do not replace the leaflet.

## 7. Self-medication helper

![Self-medication helper](../assets/screenshots/symptoms.png)

Pick or type one or more **symptoms** (headache, fever, dry cough, heartburn...). The helper lists the **ingredients that public leaflets of non-prescription medicines mention** for that symptom. It:

- takes the person's **age** and declared **situations** (pregnancy, liver or kidney disease, anticoagulants, asthma...) into account and tells you why an ingredient is not advised;
- shows the leaflet warnings and the **maximum adult daily dose**;
- shows an "**in your cabinet**" badge when you already own a product with that ingredient (not expired, in stock);
- lists the **red flags** that mean you should seek care.

**Emergencies.** Chest pain, difficulty breathing, signs of stroke, severe allergy: the app shows only **"Call 112"** and no other suggestion.

**Limits.** This is general information, not a diagnosis or prescription. It does not calculate a dose for you (nor by weight), does not know about treatments you have not entered, and the ingredient list is deliberately short. **Always ask your pharmacist or doctor**, especially for a child, during pregnancy, with a chronic condition, or if symptoms last more than a few days.

## 8. Map

![Map](../assets/screenshots/map.png)

Hospitals, pharmacies, clinics, doctors and dentists **around you or an address**, with **Call** and **Route** buttons. A results list accompanies the map.

The map and the official pack photo (see "Photos") are the only features that use the internet. The map queries OpenStreetMap (map tiles), Overpass (places) and Nominatim (address search) with your approximate position or the typed address. **Your consent is asked before the first look-up** and can be withdrawn in settings. These services receive your IP address.

## 9. My professionals

![My professionals](../assets/screenshots/contacts.png)

Keep your contacts: GP, radiologist, psychiatrist, pharmacist... Name, specialty, phone, e-mail, address, notes, favourite. One tap to **call** or **e-mail**.

## 10. Sharing with a professional

![Share](../assets/screenshots/share.png)

On demand, you create an **anonymised code** `PPA1.…` to send to your doctor or pharmacist:

1. Open **Share**, choose *with a professional*, and choose whether to include current treatments.
2. The app shows what the code contains: the cabinet without name, notes, location, **serial numbers or photos**; people become "A", "B" with their age.
3. Send by **SMS**, **e-mail**, **QR code** (shown or scanned) or **copy and paste**.

Note: the code is **not encrypted**. It contains no name, but it is still health data (age, medicines, batches). Send it only to the intended person. A code too long for SMS can be sent by e-mail.

## 11. Receiving an update from a professional

Your doctor can send back a `PPU1.…` code (corrected cabinet, proposed treatments, a message). Paste or scan it (it may sit inside a longer message: it is found automatically). The app shows the changes:

- products are **merged** into your cabinet (next section);
- **proposed treatments** are assigned to the household member you choose.

If the app says "corrupted code", the copy is incomplete: ask for the code again.

## 12. Household sharing and merge

To share the cabinet with your partner or family, create a `PPH1.…` code. It contains the cabinet **with notes, locations and serial numbers** (without photos): send it only to someone close. On the receiving side the app compares products (same record, same barcode and batch, or same name, strength and expiry) then offers a **merge strategy**:

| Strategy | Effect when items differ |
|---|---|
| **Keep existing** | Your version is kept |
| **Overwrite** | The incoming version replaces yours (your photos stay if the incoming one has none) |
| **Decide one by one** | For each conflict, choose *mine* or *incoming* |

New products are always added; identical ones are unchanged. A summary reports added, updated, kept and unchanged products.

## 13. Changing device

A transfer guarantees that **your data exists on one device only**.

1. On the **old** device: *Transfer to a new device*. The app creates an **encrypted file** `PPT1.…` and shows a **one-time code** (for example `K7QM-2XPA-9RTE-WHCN`). Write it down.
2. Move the file to the new device (cable, AirDrop, messenger...). Do **not** send the code in the same message.
3. On the **new** device: *Receive a transfer*, open the file, enter the code. A **6-digit confirmation code** appears.
4. On the **old** device enter that confirmation code. The old device is then **completely wiped**.

Nothing is erased until the confirmation code is entered. Afterwards delete the transfer file from your messaging apps.

## 14. Backup and export

- **Encrypted backup**: a file you can restore later, protected by a secret. Without that secret it is unreadable.
- **Readable export (JSON)**: all your data in clear (right to portability, GDPR Art. 20). This file is **not protected**: store it carefully.

There is no automatic cloud backup (Android `allowBackup` is off). **Backups are your responsibility.**

## 15. Erase everything

*Settings > Erase everything* immediately deletes all your data from the device (GDPR Art. 17) after **two confirmations**. It cannot be undone.

## 16. Professional profile

![Patients](../assets/screenshots/pro-patients.png)

The professional profile is for doctors, pharmacists, nurses... It manages a **patient list**.

- **Import**: paste or scan a patient's `PPA1.…` code. Either a **new patient** (you type a label such as "Mr D., 1958": the code contains no name) or an **update of an existing patient** with the merge strategies.
- **View and edit** the patient's cabinet copy and treatments; **alerts** are computed on that copy.
- **Send an update**: create a `PPU1.…` code (with your name and a message) to send back to the patient.
- **Delete a patient**: **two confirmations**, the second requires **typing the patient label**. The record, cabinet copy, treatments and photos are removed and the vault is rewritten: **no trace remains** in the app.

You are responsible for your patients' data (professional secrecy, GDPR): lock the device with a password and do not share it.

## 17. Settings

![Settings](../assets/screenshots/settings.png)

Language; theme (system, light, dark); lock (PIN, password) and auto-lock; expiry warning delay; notifications; country; map consent; backup, export, transfer; erase everything; about (version, data sources and licences).

## 18. FAQ

**I forgot my PIN.** Your data cannot be recovered, by design: it is encrypted with a secret we do not know. Restore a backup if you have one, otherwise reset the app.

**Why no cloud or account?** Health data is sensitive. By sending it nowhere, nobody can lose it, sell it or have it stolen from a server. The trade-off: backups and transfers are up to you.

**Which countries have barcode catalogues?** The bundled catalogue covers **Belgium** (SAM database, CNK code or DataMatrix; accept the SAM licence once in Settings or when adding a medicine), **France, Spain and Italy**, plus about 17,000 **food supplements and parapharmacy products** sold in Europe (Open Food Facts). If a code is still unknown, the app can look it up online on Open Food Facts with your consent: only the barcode number is sent. For other countries (including the Netherlands, Germany, Portugal, Luxembourg), a DataMatrix scan still fills in code, expiry, batch and serial; the name and strength come from **products you entered before** (learned products) or **manual entry**.

**The scan recognises nothing.** Try more light, or type the code. An unrecognised code can always be added by hand.

**My reminders do not ring.** Check notification permission, battery optimisation and the exact-alarm permission. On desktop and web the app must be open.

**The share code says "corrupted".** It was cut on the way. Copy it completely or send it by e-mail.

**Can I use the app on two devices?** No: a transfer moves the data. Household sharing sends a merged copy to another person.

**Is it a medical device?** No. See the notice at the top of this guide.

**Where do I report a security issue?** See `SECURITY.md` in the repository.
