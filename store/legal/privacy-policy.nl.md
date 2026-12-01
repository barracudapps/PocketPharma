# Privacybeleid — PocketPharma

*Versie 1.0 — 30 november 2026*

## 1. Wie zijn wij
PocketPharma (de "app") wordt uitgegeven door **BarracudApps**, België (ondernemingsnummer BE0786897157; maatschappelijke zetel: Rue de la Station 290, 5621 Morialmé, België). Contact: barracudapps@gmail.com.

## 2. Basisprincipe: uw gegevens blijven op uw toestel
Alle gegevens die u in de app invoert, inclusief gezondheidsgegevens (bijzondere categorie van persoonsgegevens, artikel 9 AVG), worden **uitsluitend op uw toestel** bewaard, in een versleuteld bestand. **De uitgever ontvangt, ziet of verwerkt deze gegevens nooit.** Wij beschikken niet over een server met uw gegevens en kunnen ze niet lezen.

## 3. Wat de app op uw toestel bewaart
- uw medicijnkastje (namen, werkzame stoffen, sterktes, hoeveelheden, vervaldatums, batchnummers, streepjescodes, notities, foto's van verpakkingen);
- huishoudleden die u aanmaakt (voornaam of label, geboortedatum, gewicht, opgegeven aandoeningen die de zelfzorghulp gebruikt);
- behandelingen, voorschriften, herinneringen en inname-historiek;
- de contactgegevens van uw zorgverleners;
- appinstellingen (taal, waarschuwingsdrempels, vergrendeling).

In de webversie (installeerbare PWA) worden deze gegevens bewaard in de IndexedDB-opslag van uw browser, op uw toestel.

## 4. Wat wij niet doen
- geen account of registratie;
- geen analyse, geen gebruiksstatistieken, geen dienst voor crashrapporten;
- geen reclame en geen reclame-SDK;
- geen cookies, geen tracking, geen fingerprinting, geen trackers van derden;
- geen verkoop of doorgifte van gegevens. Wij beschikken over geen enkel gegeven om te verkopen of door te geven.

## 5. Optionele onlinediensten
De app werkt volledig offline. Alleen de volgende functies maken verbinding met internet, en alleen wanneer u ze gebruikt. Vóór de eerste online kaartopzoeking en vóór de eerste opzoeking van een officiële verpakkingsfoto vraagt de app uw toestemming.
- **OpenStreetMap-tegelservers** (kaartweergave): ontvangen uw IP-adres en het weergegeven kaartgebied (tegelverzoeken).
- **Overpass API** (apotheken, ziekenhuizen, artsen enz. in de buurt): ontvangt de coördinaten van het doorzochte gebied.
- **Nominatim** (adres zoeken): ontvangt het adres of de plaatsnaam die u typt.
- **Officiële verpakkingsfoto’s AEMPS – CIMA (Spanje, optioneel)**: voor Spaanse verpakkingen (streepjescode 847000…) kunt u de officiële foto van de doos ophalen. Alleen na uw toestemming (de eerste keer gevraagd, intrekbaar via Instellingen > Onlinediensten) stuurt de app de 6-cijferige Spaanse nationale code (CN) van het product, plus uw IP-adres dat bij elk HTTPS-verzoek hoort, naar cima.aemps.es (AEMPS, een Spaanse overheidsinstantie, binnen de EU). De afbeelding wordt versleuteld in uw kluis opgeslagen met de vermelding “AEMPS – CIMA”. Er wordt niets anders verzonden en de uitgever ontvangt niets. Zonder toestemming wordt een ingebouwde illustratie van de toedieningsvorm getoond (geen netwerk).
- **Open Food Facts (onbekende barcodes, optioneel)**: voor een gescande barcode die in geen enkele catalogus staat (bijvoorbeeld een voedingssupplement) kunt u het product online opzoeken. Alleen na uw toestemming (de eerste keer gevraagd, in te trekken in Instellingen > Onlinediensten) stuurt de app het barcodenummer, samen met uw IP-adres dat bij elk HTTPS-verzoek hoort, naar Open Food Facts, Open Products Facts of Open Beauty Facts (world.openfoodfacts.org en zustersites; vereniging zonder winstoogmerk, servers in Frankrijk). De teruggestuurde naam, merk en hoeveelheid (ODbL-gegevens) vullen het formulier vooraf in met de vermelding “Open Food Facts (ODbL)”. Er wordt niets anders verstuurd en de uitgever ontvangt niets.
- **GitHub Releases** (alleen desktopversies, controle op updates): ontvangt uw IP-adres en de geïnstalleerde appversie. Updates zijn cryptografisch ondertekend.
- **Webversie**: de webpagina's worden aangeboden via GitHub Pages, dat uw IP-adres ontvangt wanneer u de app laadt, volgens de eigen privacyverklaring van GitHub.
- **Google Play** (Android) en de **Apple App Store** (iOS) verzorgen installatie en updates volgens het eigen privacybeleid van Google en Apple. Via de app ontvangen wij hiervan geen persoonsgegevens.

Deze diensten worden beheerd door derden, die hun eigen privacybeleid volgen. Wij ontvangen geen van deze informatie. U kunt de kaart ongebruikt laten; de rest van de app is er niet van afhankelijk.

## 6. Deelfuncties (altijd door u gestart)
Er wordt niets verzonden tenzij u zelf een deelactie start, en u kiest het kanaal (sms, e-mail, QR-code, bestand of kopiëren en plakken). De app maakt enkel een code of bestand aan; zij verzendt het niet zelf.
- **Geanonimiseerde code voor een zorgverlener (PPA1)**: bevat geneesmiddelen, hoeveelheden, vervaldatums, behandelingen en, per persoon, een anonieme letter ("A", "B") met de leeftijd. Zij **bevat geen** namen, notities, serienummers of foto's.
- **Update van een zorgverlener (PPU1)**: een code die u ontvangt en die u zelf in uw kastje samenvoegt.
- **Delen binnen het huishouden (PPH1)**: een code voor een ander lid van uw huishouden, dat zelf kiest hoe het deze samenvoegt. Bedoeld voor personen die u vertrouwt; behandel de code vertrouwelijk, want zij kan meer bevatten dan de geanonimiseerde code.
- **Back-up en export**: een versleuteld back-upbestand en een leesbare JSON-export, opgeslagen waar u beslist. De leesbare export is niet versleuteld: bewaar hem zorgvuldig.

Wie een code of bestand van u ontvangt, wordt daar zelf verantwoordelijk voor. Kies een veilig kanaal (sms en e-mail zijn niet end-to-end versleuteld).

## 6a. Gezondheidsapps en FHIR-bestanden (optioneel)
Alleen als u het inschakelt in de fiche van een persoon (scherm “Gezondheidsapps”), met een aparte toestemming voor elke richting, wisselt PocketPharma gegevens uit met de gezondheidsapps op uw toestel. Die uitwisseling blijft op het toestel: er wordt niets naar een server gestuurd en de uitgever ontvangt niets.
- **Lezen** uit Health Connect (Android) of Gezondheid (iOS): gewicht en lengte (tot een jaar geschiedenis) en, als uw toestel ze aanbiedt, allergieën, aandoeningen, geneesmiddelen en vaccinaties uit uw medische dossiers. U ziet een voorbeeld en kiest wat wordt toegevoegd.
- **Schrijven** naar Health Connect of Gezondheid: alleen het gewicht dat u wilt doorsturen.
- **FHIR-bestand** (standaardformaat voor patiëntendossiers): u kunt de fiche van een persoon exporteren naar een bestand dat andere apps kunnen lezen, of zo’n bestand importeren. Het geëxporteerde bestand is niet versleuteld: bewaar het zorgvuldig.
- Deze gezondheidsgegevens worden verwerkt op basis van uw uitdrukkelijke toestemming (AVG, art. 9.2.a). U kunt die altijd intrekken in PocketPharma en in de instellingen van Health Connect of Gezondheid; reeds geïmporteerde gegevens blijven in uw kluis tot u ze verwijdert. Gegevens uit Health Connect worden alleen gebruikt voor de hier beschreven functies en nooit verkocht of voor reclame gebruikt.

## 7. Overdracht naar een ander toestel
Het versleutelde overdrachtsbestand (PPT1) is beveiligd met een eenmalige code. Wanneer het nieuwe toestel de overdracht bevestigt met een 6-cijferige code die u op het oude toestel invoert, wordt **het oude toestel volledig gewist**. Uw gegevens bestaan dus op één toestel tegelijk.

## 8. Toestemmingen en waarom
- **Camera**: streepjescodes, QR-codes en GS1 DataMatrix scannen; de verpakking fotograferen. Beelden blijven op het toestel.
- **Meldingen**: herinneringen en waarschuwingen tonen.
- **Exacte alarmen** (Android): herinneringen op het gevraagde tijdstip laten afgaan. Zonder deze toestemming kunnen herinneringen te laat komen.
- **Locatie** (bij benadering of nauwkeurig, alleen terwijl de app open is): de kaart op u centreren en diensten in de buurt vinden. Optioneel; u kunt in de plaats een adres typen.
- **Bestanden**: u kiest bestanden via de bestandskiezer van het systeem om back-ups te importeren of op te slaan; de app vraagt geen toegang tot al uw bestanden.

U kunt elke toestemming weigeren of intrekken in de instellingen van uw toestel; de betrokken functies zijn dan beperkt.

## 9. Bewaartermijn
Gegevens blijven op uw toestel tot u ze verwijdert of de app verwijdert. De inname-historiek wordt na 400 dagen automatisch opgeschoond. "Alles wissen" in de app verwijdert onmiddellijk alle gegevens, na een dubbele bevestiging. Op Android is de cloudback-up voor de app uitgeschakeld (allowBackup=false), zodat niets het toestel verlaat via systeemback-ups.

## 10. Uw rechten
Inzage, overdraagbaarheid en wissing zijn rechtstreeks in de app beschikbaar: leesbare JSON-export (artikel 20 AVG) en "Alles wissen" (artikel 17 AVG); u kunt gegevens op elk moment verbeteren. Aangezien wij geen gegevens over u bewaren, kunnen verzoeken aan ons enkel onze eigen correspondentie betreffen (bijvoorbeeld e-mails die u ons stuurt). U kunt schrijven naar barracudapps@gmail.com.

Zorgverleners die het professionele profiel gebruiken, blijven als verwerkingsverantwoordelijken zelf verantwoordelijk voor de gegevens van hun patiënten (inclusief informatieplicht, rechtsgrond en bewaartermijn).

## 11. Kinderen
Huishoudleden kunnen kinderen zijn. Hun gegevens blijven op het toestel van de ouder of voogd, onder de verantwoordelijkheid van die volwassene. De app is **niet gericht op kinderen jonger dan 16 jaar als gebruikers**; wij verzamelen niet bewust gegevens van kinderen.

## 12. Beveiliging
- versleuteling in rust met **Argon2id** (sleutelafleiding) en **XChaCha20-Poly1305**;
- optionele appvergrendeling met een pincode van 6 cijfers of een wachtwoord van minstens 10 tekens, automatische vergrendeling na inactiviteit en toenemende wachttijden na 5 foute pogingen;
- **een vergeten pincode of wachtwoord kan niet worden hersteld**: uw gegevens zouden onleesbaar zijn. Maak back-ups.

## 13. Toezichthoudende autoriteit
U kunt een klacht indienen bij de Belgische Gegevensbeschermingsautoriteit (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) of bij de autoriteit van uw land van verblijf.

## 14. Wijzigingen
Wij kunnen dit beleid bijwerken, bijvoorbeeld wanneer een functie verandert. De versie en datum staan bovenaan. Belangrijke wijzigingen worden vermeld in de release-opmerkingen.

## 15. Contact
BarracudApps, België — barracudapps@gmail.com
