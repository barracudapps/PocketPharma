# Privacy Policy — PocketPharma

*Version 1.0 — 30 November 2026*

## 1. Who we are
PocketPharma (the "app") is published by **BarracudApps**, Belgium (enterprise number BE0786897157; registered address: Rue de la Station 290, 5621 Morialmé, Belgium). Contact: barracudapps@gmail.com.

## 2. Key principle: your data stays on your device
All the data you enter in the app, including data concerning health (special category data under Article 9 GDPR), is stored **only on your device**, in an encrypted file. **The publisher never receives, sees or processes this data.** We have no server holding your data and no way to read it.

## 3. What the app stores on your device
- your medicine cabinet (names, active ingredients, strengths, quantities, expiry dates, batch numbers, barcodes, notes, photos of boxes);
- household members you create (first name or label, birth date, weight, declared conditions used by the self-medication helper);
- treatments, prescriptions, reminders and intake history;
- your health professionals' contact details;
- app settings (language, alert thresholds, lock settings).

On the web version (installable PWA) this data is kept in your browser's IndexedDB storage, on your device.

## 4. What we do not do
- no account or registration;
- no analytics, no usage statistics, no crash-reporting service;
- no advertising and no advertising SDK;
- no cookies, no tracking, no fingerprinting, no third-party trackers;
- no sale or sharing of data. We do not have any data to sell or share.

## 5. Optional online services
The app works fully offline. Only the following features contact the Internet, and only when you use them. Before the first online map look-up, and before the first official pack-photo look-up, the app asks for your consent.
- **OpenStreetMap tile servers** (map display): receive your IP address and the map area you view (tile requests).
- **Overpass API** (pharmacies, hospitals, doctors, etc. nearby): receives the coordinates of the area being searched.
- **Nominatim** (address search): receives the address or place name you type.
- **AEMPS – CIMA official pack photos (Spain, optional)**: for Spanish packs (barcode 847000…) you may fetch the official photo of the box. Only after your consent (asked the first time, withdrawable in Settings > Online services), the app sends the 6-digit Spanish national code (CN) of the product, plus your IP address inherent to any HTTPS request, to cima.aemps.es (AEMPS, a Spanish public authority, inside the EU). The image is stored encrypted in your vault with the credit “AEMPS – CIMA”. Nothing else is sent and the publisher receives nothing. Without consent, a built-in illustration of the dosage form is shown (no network).
- **Open Food Facts (unknown barcodes, optional)**: for a scanned barcode found in none of the catalogues (a food supplement, for example) you may look the product up online. Only after your consent (asked the first time, withdrawable in Settings > Online services), the app sends the barcode number, plus your IP address inherent to any HTTPS request, to Open Food Facts, Open Products Facts or Open Beauty Facts (world.openfoodfacts.org and sister sites; non-profit association, servers in France). The name, brand and quantity returned (ODbL data) pre-fill the form with the note “Open Food Facts (ODbL)”. Nothing else is sent and the publisher receives nothing.
- **GitHub Releases** (desktop versions only, update check): receives your IP address and the installed app version. Updates are cryptographically signed.
- **Web version**: the web pages are served from GitHub Pages, which receives your IP address when you load the app, under GitHub's own privacy statement.
- **Google Play** (Android) and the **Apple App Store** (iOS) handle installation and updates under Google's and Apple's own privacy policies. We do not receive personal data from them through the app.

These services are operated by third parties, who act under their own privacy policies. We do not receive any of this information. The map can be left unused; the rest of the app does not depend on it.

## 6. Sharing features (always started by you)
Nothing is sent unless you start a sharing action, and you choose the channel (SMS, e-mail, QR code, file or copy-paste). The app only produces a code or a file; it does not transmit it itself.
- **Anonymised code for a professional (PPA1)**: contains medicines, quantities, expiry dates, treatments and, for each person, an anonymous letter ("A", "B") with their age. It **excludes** names, notes, serial numbers and photos.
- **Update from a professional (PPU1)**: a code you receive and choose to merge into your cabinet.
- **Household sharing (PPH1)**: a code for another person of your household, who chooses how to merge it. It is intended for people you trust; treat it as confidential, because it can contain more than the anonymised code.
- **Backup and export**: an encrypted backup file and a readable JSON export, saved where you decide. The readable export is not encrypted: store it with care.

Anyone who receives a code or file from you becomes responsible for it. Choose a secure channel (SMS and e-mail are not end-to-end encrypted).

## 6a. Health apps and FHIR files (optional)
Only if you turn it on in a person’s record (the “Health apps” screen), with a separate consent for each direction, PocketPharma exchanges data with the health apps on your device. The exchange stays on the device: nothing is sent to a server and the publisher receives nothing.
- **Reading** from Health Connect (Android) or Health (iOS): weight and height (up to one year of history) and, if your device offers them, allergies, conditions, medicines and immunisations from your medical records. You see a preview and choose what is added.
- **Writing** to Health Connect or Health: only the weight you decide to send.
- **FHIR file** (the standard format for patient records): you can export a person’s record to a file other apps can read, or import such a file. The exported file is not encrypted: keep it safe.
- This health data is processed on the basis of your explicit consent (GDPR art. 9(2)(a)). You can withdraw it at any time in PocketPharma and in the Health Connect or Health settings; data already imported stays in your vault until you delete it. Data obtained through Health Connect is used only for the features described here and is never sold or used for advertising.

## 7. Device transfer
The encrypted transfer file (PPT1) is protected by a one-time code. When the new device confirms the transfer with a 6-digit code entered on the old device, **the old device is completely wiped**. Your data therefore exists on one device only.

## 8. Permissions and why
- **Camera**: scan barcodes, QR codes and GS1 DataMatrix codes; photograph the box. Images stay on the device.
- **Notifications**: show medication reminders and alerts.
- **Exact alarms** (Android): fire reminders at the requested time. Without it, reminders may be late.
- **Location** (approximate or precise, only while the app is open): centre the map on you and find nearby services. Optional; you can type an address instead.
- **Files**: you pick files with the system file picker to import or save backups; the app does not request access to all your files.

You can refuse or withdraw any permission in your device settings; the features concerned will then be limited.

## 9. Retention
Data is kept on your device until you delete it or uninstall the app. The intake history is automatically pruned after 400 days. "Erase everything" in the app deletes all data immediately, after a double confirmation. On Android, cloud backup is disabled for the app (allowBackup=false), so nothing leaves the device through system backups.

## 10. Your rights
Access, portability and erasure are available directly in the app: readable JSON export (Article 20 GDPR) and "Erase everything" (Article 17 GDPR); you can correct data at any time. Since we hold no data about you, requests addressed to us can only concern our own correspondence (for example, e-mails you send us). You can write to barracudapps@gmail.com.

Professionals using the professional profile remain responsible, as controllers, for their patients' data (including information, lawful basis and retention).

## 11. Children
Household members can include children. Their data stays with the parent's or guardian's device, under the responsibility of that adult. The app is **not directed at children under 16 as users**; we do not knowingly collect data from children.

## 12. Security
- encryption at rest with **Argon2id** (key derivation) and **XChaCha20-Poly1305**;
- optional app lock with a 6-digit PIN or a password of at least 10 characters, automatic lock after inactivity and growing delays after 5 wrong attempts;
- **a forgotten PIN or password cannot be recovered**: your data would be unreadable. Make backups.

## 13. Supervisory authority
You may lodge a complaint with the Belgian Data Protection Authority (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) or with the authority of your country of residence.

## 14. Changes
We may update this policy, for example when a feature changes. The version and date are shown at the top. Material changes will be mentioned in the release notes.

## 15. Contact
BarracudApps, Belgium — barracudapps@gmail.com
