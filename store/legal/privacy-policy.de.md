# Datenschutzerklärung — PocketPharma

*Version 1.0 — 30. November 2026*

## 1. Wer wir sind
PocketPharma (die „App“) wird herausgegeben von **BarracudApps**, Belgien (Unternehmensnummer BE0786897157; Sitz: Rue de la Station 290, 5621 Morialmé, Belgien). Kontakt: barracudapps@gmail.com.

## 2. Grundprinzip: Ihre Daten bleiben auf Ihrem Gerät
Alle Daten, die Sie in die App eingeben, einschließlich Gesundheitsdaten (besondere Kategorie personenbezogener Daten, Art. 9 DSGVO), werden **ausschließlich auf Ihrem Gerät** in einer verschlüsselten Datei gespeichert. **Der Herausgeber erhält, sieht oder verarbeitet diese Daten niemals.** Wir betreiben keinen Server mit Ihren Daten und haben keine Möglichkeit, sie zu lesen.

## 3. Was die App auf Ihrem Gerät speichert
- Ihre Hausapotheke (Namen, Wirkstoffe, Stärken, Mengen, Verfallsdaten, Chargennummern, Barcodes, Notizen, Fotos der Packungen);
- von Ihnen angelegte Haushaltsmitglieder (Vorname oder Bezeichnung, Geburtsdatum, Gewicht, angegebene Erkrankungen, die der Selbstmedikations-Helfer verwendet);
- Behandlungen, Verordnungen, Erinnerungen und Einnahmeverlauf;
- die Kontaktdaten Ihrer Gesundheitsfachkräfte;
- App-Einstellungen (Sprache, Warnschwellen, Sperre).

In der Webversion (installierbare PWA) werden diese Daten im IndexedDB-Speicher Ihres Browsers auf Ihrem Gerät abgelegt.

## 4. Was wir nicht tun
- kein Konto und keine Registrierung;
- keine Analyse, keine Nutzungsstatistiken, kein Dienst für Absturzberichte;
- keine Werbung und kein Werbe-SDK;
- keine Cookies, kein Tracking, kein Fingerprinting, keine Tracker von Dritten;
- kein Verkauf und keine Weitergabe von Daten. Wir verfügen über keine Daten, die wir verkaufen oder weitergeben könnten.

## 5. Optionale Online-Dienste
Die App funktioniert vollständig offline. Nur die folgenden Funktionen nehmen Verbindung zum Internet auf, und zwar nur, wenn Sie sie nutzen. Vor der ersten Online-Kartenabfrage und vor der ersten Abfrage eines offiziellen Packungsfotos holt die App Ihre Einwilligung ein.
- **OpenStreetMap-Kachelserver** (Kartenanzeige): erhalten Ihre IP-Adresse und den angezeigten Kartenausschnitt (Kachelanfragen).
- **Overpass API** (Apotheken, Krankenhäuser, Ärzte usw. in der Nähe): erhält die Koordinaten des durchsuchten Gebiets.
- **Nominatim** (Adresssuche): erhält die Adresse oder den Ortsnamen, die Sie eingeben.
- **Offizielle Packungsfotos AEMPS – CIMA (Spanien, optional)**: für spanische Packungen (Barcode 847000…) können Sie das offizielle Foto der Schachtel abrufen. Nur nach Ihrer Einwilligung (beim ersten Mal abgefragt, widerrufbar unter Einstellungen > Online-Dienste) sendet die App den 6-stelligen spanischen Nationalcode (CN) des Produkts sowie Ihre bei jeder HTTPS-Anfrage übliche IP-Adresse an cima.aemps.es (AEMPS, spanische Behörde, innerhalb der EU). Das Bild wird verschlüsselt in Ihrem Tresor mit dem Vermerk „AEMPS – CIMA“ gespeichert. Es wird nichts anderes gesendet und der Herausgeber erhält nichts. Ohne Einwilligung wird eine integrierte Illustration der Darreichungsform angezeigt (kein Netzwerk).
- **Open Food Facts (unbekannte Barcodes, optional)**: für einen gescannten Barcode, der in keinem Katalog enthalten ist (zum Beispiel ein Nahrungsergänzungsmittel), können Sie das Produkt online suchen. Nur nach Ihrer Einwilligung (beim ersten Mal erfragt, widerrufbar unter Einstellungen > Online-Dienste) sendet die App die Barcode-Nummer sowie Ihre bei jeder HTTPS-Anfrage übertragene IP-Adresse an Open Food Facts, Open Products Facts oder Open Beauty Facts (world.openfoodfacts.org und Schwesterseiten; gemeinnütziger Verein, Server in Frankreich). Name, Marke und Menge aus der Antwort (ODbL-Daten) füllen das Formular vor, mit dem Vermerk „Open Food Facts (ODbL)“. Es wird nichts anderes gesendet, und der Herausgeber erhält nichts.
- **GitHub Releases** (nur Desktop-Versionen, Update-Prüfung): erhält Ihre IP-Adresse und die installierte App-Version. Updates sind kryptografisch signiert.
- **Webversion**: Die Webseiten werden über GitHub Pages ausgeliefert, das beim Laden der App Ihre IP-Adresse erhält, gemäß der eigenen Datenschutzerklärung von GitHub.
- **Google Play** (Android) und der **Apple App Store** (iOS) übernehmen Installation und Updates nach den eigenen Datenschutzbestimmungen von Google und Apple. Wir erhalten über die App keine personenbezogenen Daten von diesen.

Diese Dienste werden von Dritten betrieben, die nach ihren eigenen Datenschutzbestimmungen handeln. Wir erhalten keine dieser Informationen. Die Karte kann ungenutzt bleiben; der Rest der App hängt nicht von ihr ab.

## 6. Teilen-Funktionen (immer von Ihnen ausgelöst)
Es wird nichts gesendet, solange Sie keine Teilen-Aktion starten, und Sie wählen den Kanal (SMS, E-Mail, QR-Code, Datei oder Kopieren und Einfügen). Die App erzeugt lediglich einen Code oder eine Datei; sie übermittelt sie nicht selbst.
- **Anonymisierter Code für eine Fachkraft (PPA1)**: enthält Arzneimittel, Mengen, Verfallsdaten, Behandlungen und je Person einen anonymen Buchstaben („A“, „B“) mit dem Alter. Er **enthält keine** Namen, Notizen, Seriennummern oder Fotos.
- **Aktualisierung von einer Fachkraft (PPU1)**: ein Code, den Sie erhalten und selbst in Ihre Hausapotheke übernehmen.
- **Teilen im Haushalt (PPH1)**: ein Code für eine andere Person Ihres Haushalts, die selbst entscheidet, wie sie ihn zusammenführt. Er ist für Personen gedacht, denen Sie vertrauen; behandeln Sie ihn vertraulich, da er mehr enthalten kann als der anonymisierte Code.
- **Sicherung und Export**: eine verschlüsselte Sicherungsdatei und ein lesbarer JSON-Export, gespeichert an dem Ort, den Sie bestimmen. Der lesbare Export ist nicht verschlüsselt: Bewahren Sie ihn sorgfältig auf.

Wer einen Code oder eine Datei von Ihnen erhält, ist dafür selbst verantwortlich. Wählen Sie einen sicheren Kanal (SMS und E-Mail sind nicht Ende-zu-Ende-verschlüsselt).

## 6a. Gesundheits-Apps und FHIR-Dateien (optional)
Nur wenn Sie es im Profil einer Person aktivieren (Bildschirm „Gesundheits-Apps“), mit einer eigenen Einwilligung für jede Richtung, tauscht PocketPharma Daten mit den Gesundheits-Apps auf Ihrem Gerät aus. Der Austausch bleibt auf dem Gerät: Nichts wird an einen Server gesendet, und der Herausgeber erhält nichts.
- **Lesen** aus Health Connect (Android) oder Health (iOS): Gewicht und Größe (bis zu einem Jahr Verlauf) und, falls Ihr Gerät sie anbietet, Allergien, Erkrankungen, Arzneimittel und Impfungen aus Ihren Gesundheitsakten. Sie sehen eine Vorschau und wählen, was übernommen wird.
- **Schreiben** in Health Connect oder Health: nur das Gewicht, das Sie senden möchten.
- **FHIR-Datei** (Standardformat für Patientenakten): Sie können das Profil einer Person in eine Datei exportieren, die andere Apps lesen können, oder eine solche Datei importieren. Die exportierte Datei ist nicht verschlüsselt: Bewahren Sie sie sorgfältig auf.
- Diese Gesundheitsdaten werden auf Grundlage Ihrer ausdrücklichen Einwilligung verarbeitet (DSGVO Art. 9 Abs. 2 lit. a). Sie können sie jederzeit in PocketPharma und in den Einstellungen von Health Connect bzw. Health widerrufen; bereits importierte Daten bleiben in Ihrem Tresor, bis Sie sie löschen. Über Health Connect erhaltene Daten werden nur für die hier beschriebenen Funktionen verwendet und nie verkauft oder für Werbung genutzt.

## 7. Übertragung auf ein anderes Gerät
Die verschlüsselte Übertragungsdatei (PPT1) ist durch einen Einmalcode geschützt. Wenn das neue Gerät die Übertragung mit einem 6-stelligen Code bestätigt, den Sie am alten Gerät eingeben, wird **das alte Gerät vollständig gelöscht**. Ihre Daten existieren daher nur auf einem Gerät.

## 8. Berechtigungen und ihr Zweck
- **Kamera**: Barcodes, QR-Codes und GS1-DataMatrix-Codes scannen; die Packung fotografieren. Bilder bleiben auf dem Gerät.
- **Benachrichtigungen**: Einnahme-Erinnerungen und Warnungen anzeigen.
- **Exakte Alarme** (Android): Erinnerungen zur gewünschten Uhrzeit auslösen. Ohne diese Berechtigung können sich Erinnerungen verspäten.
- **Standort** (ungefähr oder genau, nur während die App geöffnet ist): die Karte auf Sie zentrieren und Einrichtungen in der Nähe finden. Optional; Sie können stattdessen eine Adresse eingeben.
- **Dateien**: Sie wählen Dateien über die Dateiauswahl des Systems, um Sicherungen zu importieren oder zu speichern; die App verlangt keinen Zugriff auf alle Ihre Dateien.

Sie können jede Berechtigung in den Geräteeinstellungen verweigern oder widerrufen; die betroffenen Funktionen sind dann eingeschränkt.

## 9. Speicherdauer
Die Daten bleiben auf Ihrem Gerät, bis Sie sie löschen oder die App deinstallieren. Der Einnahmeverlauf wird nach 400 Tagen automatisch bereinigt. „Alles löschen“ in der App entfernt nach doppelter Bestätigung sofort alle Daten. Unter Android ist die Cloud-Sicherung für die App deaktiviert (allowBackup=false), sodass nichts über System-Backups das Gerät verlässt.

## 10. Ihre Rechte
Auskunft, Übertragbarkeit und Löschung stehen direkt in der App zur Verfügung: lesbarer JSON-Export (Art. 20 DSGVO) und „Alles löschen“ (Art. 17 DSGVO); Sie können Daten jederzeit berichtigen. Da wir keine Daten über Sie speichern, können sich Anfragen an uns nur auf unsere eigene Korrespondenz beziehen (zum Beispiel E-Mails, die Sie uns senden). Sie können an barracudapps@gmail.com schreiben.

Fachkräfte, die das Profil für Fachkräfte nutzen, bleiben als Verantwortliche selbst für die Daten ihrer Patientinnen und Patienten verantwortlich (einschließlich Information, Rechtsgrundlage und Speicherdauer).

## 11. Kinder
Haushaltsmitglieder können Kinder sein. Ihre Daten verbleiben auf dem Gerät des Elternteils oder Sorgeberechtigten, in der Verantwortung dieser erwachsenen Person. Die App richtet sich **nicht an Kinder unter 16 Jahren als Nutzer**; wir erheben nicht wissentlich Daten von Kindern.

## 12. Sicherheit
- Verschlüsselung gespeicherter Daten mit **Argon2id** (Schlüsselableitung) und **XChaCha20-Poly1305**;
- optionale App-Sperre mit 6-stelliger PIN oder einem Passwort mit mindestens 10 Zeichen, automatische Sperre bei Inaktivität und wachsende Wartezeiten nach 5 Fehlversuchen;
- **eine vergessene PIN oder ein vergessenes Passwort kann nicht wiederhergestellt werden**: Ihre Daten wären unlesbar. Erstellen Sie Sicherungen.

## 13. Aufsichtsbehörde
Sie können Beschwerde bei der belgischen Datenschutzbehörde (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) oder bei der Behörde Ihres Wohnsitzlandes einlegen.

## 14. Änderungen
Wir können diese Erklärung aktualisieren, zum Beispiel wenn sich eine Funktion ändert. Version und Datum stehen oben. Wesentliche Änderungen werden in den Versionshinweisen erwähnt.

## 15. Kontakt
BarracudApps, Belgien — barracudapps@gmail.com
