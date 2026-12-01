# Informativa sulla privacy — PocketPharma

*Versione 1.0 — 30 novembre 2026*

## 1. Chi siamo
PocketPharma (l’« app ») è pubblicata da **BarracudApps**, Belgio (numero d’impresa BE0786897157; sede: Rue de la Station 290, 5621 Morialmé, Belgio). Contatto: barracudapps@gmail.com.

## 2. Principio fondamentale: i Suoi dati restano sul Suo dispositivo
Tutti i dati che inserisce nell’app, compresi i dati relativi alla salute (categoria particolare di dati, art. 9 GDPR), sono memorizzati **soltanto sul Suo dispositivo**, in un file cifrato. **L’editore non riceve, non vede e non tratta mai questi dati.** Non disponiamo di alcun server con i Suoi dati né di alcun mezzo per leggerli.

## 3. Che cosa memorizza l’app sul Suo dispositivo
- il Suo armadietto dei medicinali (nomi, principi attivi, dosaggi, quantità, date di scadenza, numeri di lotto, codici a barre, note, foto delle confezioni);
- i membri del nucleo familiare che crea (nome o etichetta, data di nascita, peso, condizioni dichiarate utilizzate dall’assistente all’automedicazione);
- terapie, prescrizioni, promemoria e storico delle assunzioni;
- i recapiti dei Suoi professionisti sanitari;
- le impostazioni dell’app (lingua, soglie di avviso, blocco).

Nella versione web (PWA installabile) questi dati sono conservati nell’archivio IndexedDB del Suo browser, sul Suo dispositivo.

## 4. Che cosa non facciamo
- nessun account né registrazione;
- nessuno strumento di analisi, nessuna statistica d’uso, nessun servizio di segnalazione dei crash;
- nessuna pubblicità e nessun SDK pubblicitario;
- nessun cookie, nessun tracciamento, nessun fingerprinting, nessun tracker di terzi;
- nessuna vendita né condivisione di dati. Non disponiamo di dati da vendere o condividere.

## 5. Servizi online facoltativi
L’app funziona interamente offline. Solo le funzioni seguenti si collegano a Internet, e soltanto quando le utilizza. Prima della prima ricerca online sulla mappa e prima della prima ricerca di una foto ufficiale della confezione, l’app chiede il Suo consenso.
- **Server di tessere OpenStreetMap** (visualizzazione della mappa): ricevono il Suo indirizzo IP e l’area di mappa visualizzata (richieste di tessere).
- **API Overpass** (farmacie, ospedali, medici ecc. nelle vicinanze): riceve le coordinate dell’area cercata.
- **Nominatim** (ricerca di indirizzi): riceve l’indirizzo o il luogo che digita.
- **Foto ufficiali delle confezioni AEMPS – CIMA (Spagna, facoltativo)**: per le confezioni spagnole (codice a barre 847000…) può scaricare la foto ufficiale della scatola. Solo dopo il suo consenso (richiesto la prima volta, revocabile in Impostazioni > Servizi online), l’app invia il codice nazionale spagnolo a 6 cifre (CN) del prodotto, più il suo indirizzo IP, inerente a qualsiasi richiesta HTTPS, a cima.aemps.es (AEMPS, autorità pubblica spagnola, all’interno dell’UE). L’immagine è memorizzata cifrata nella sua cassaforte con il credito «AEMPS – CIMA». Non viene inviato altro e l’editore non riceve nulla. Senza consenso viene mostrata un’illustrazione integrata della forma farmaceutica (nessuna rete).
- **Open Food Facts (codici a barre sconosciuti, facoltativo)**: per un codice a barre scansionato che non è in nessun catalogo (ad esempio un integratore alimentare) puoi cercare il prodotto online. Solo dopo il tuo consenso (chiesto la prima volta, revocabile in Impostazioni > Servizi online) l’app invia il numero del codice a barre, insieme al tuo indirizzo IP inerente a ogni richiesta HTTPS, a Open Food Facts, Open Products Facts o Open Beauty Facts (world.openfoodfacts.org e siti gemelli; associazione senza scopo di lucro, server in Francia). Nome, marca e quantità restituiti (dati ODbL) precompilano la scheda con la nota «Open Food Facts (ODbL)». Non viene inviato altro e l’editore non riceve nulla.
- **GitHub Releases** (solo versioni desktop, verifica degli aggiornamenti): riceve il Suo indirizzo IP e la versione installata. Gli aggiornamenti sono firmati crittograficamente.
- **Versione web**: le pagine sono fornite da GitHub Pages, che riceve il Suo indirizzo IP quando carica l’app, secondo l’informativa sulla privacy di GitHub.
- **Google Play** (Android) e **Apple App Store** (iOS) gestiscono installazione e aggiornamenti secondo le rispettive informative sulla privacy. Tramite l’app non riceviamo da essi alcun dato personale.

Questi servizi sono gestiti da terzi, che operano secondo le proprie informative sulla privacy. Noi non riceviamo nessuna di queste informazioni. La mappa può restare inutilizzata; il resto dell’app non ne dipende.

## 6. Funzioni di condivisione (sempre avviate da Lei)
Non viene inviato nulla finché non avvia un’azione di condivisione, e il canale (SMS, e-mail, codice QR, file o copia e incolla) lo sceglie Lei. L’app si limita a produrre un codice o un file; non lo trasmette da sola.
- **Codice anonimizzato per un professionista (PPA1)**: contiene medicinali, quantità, date di scadenza, terapie e, per ciascuna persona, una lettera anonima (« A », « B ») con l’età. **Esclude** nomi, note, numeri di serie e foto.
- **Aggiornamento da un professionista (PPU1)**: un codice che riceve e che decide Lei di unire al Suo armadietto.
- **Condivisione nel nucleo familiare (PPH1)**: un codice per un’altra persona del Suo nucleo, che sceglie come unirlo. È destinato a persone di fiducia; lo tratti come riservato, perché può contenere più informazioni del codice anonimizzato.
- **Backup ed esportazione**: un file di backup cifrato e un’esportazione JSON leggibile, salvati dove decide Lei. L’esportazione leggibile non è cifrata: la conservi con cura.

Chiunque riceva un codice o un file da Lei ne diventa responsabile. Scelga un canale sicuro (SMS ed e-mail non sono cifrati end-to-end).

## 6 bis. App per la salute e file FHIR (facoltativo)
Solo se lo attiva nella scheda di una persona (schermata «App per la salute»), con un consenso distinto per ogni direzione, PocketPharma scambia dati con le app per la salute del Suo dispositivo. Lo scambio resta sul dispositivo: nulla viene inviato a un server e l’editore non riceve nulla.
- **Lettura** da Health Connect (Android) o Salute (iOS): peso e altezza (fino a un anno di storico) e, se il dispositivo li offre, allergie, patologie, medicinali e vaccinazioni dalle Sue cartelle cliniche. Vede un’anteprima e sceglie cosa aggiungere.
- **Scrittura** in Health Connect o Salute: solo il peso che decide di inviare.
- **File FHIR** (formato standard delle cartelle cliniche): può esportare la scheda di una persona in un file leggibile da altre app, o importare un file del genere. Il file esportato non è cifrato: lo conservi con cura.
- Questi dati sanitari sono trattati sulla base del Suo consenso esplicito (GDPR, art. 9.2.a). Può revocarlo in qualsiasi momento in PocketPharma e nelle impostazioni di Health Connect o Salute; i dati già importati restano nella Sua cassaforte finché non li elimina. I dati ottenuti tramite Health Connect sono usati solo per le funzioni qui descritte e non sono mai venduti né usati per pubblicità.

## 7. Trasferimento su un altro dispositivo
Il file di trasferimento cifrato (PPT1) è protetto da un codice monouso. Quando il nuovo dispositivo conferma il trasferimento con un codice di 6 cifre inserito sul vecchio dispositivo, **il vecchio dispositivo viene completamente cancellato**. I Suoi dati esistono quindi su un solo dispositivo.

## 8. Autorizzazioni e motivi
- **Fotocamera**: scansionare codici a barre, codici QR e GS1 DataMatrix; fotografare la confezione. Le immagini restano sul dispositivo.
- **Notifiche**: mostrare promemoria e avvisi.
- **Sveglie esatte** (Android): far scattare i promemoria all’ora richiesta. Senza questa autorizzazione i promemoria possono arrivare in ritardo.
- **Posizione** (approssimativa o precisa, solo mentre l’app è aperta): centrare la mappa su di Lei e trovare servizi vicini. Facoltativa; può digitare un indirizzo.
- **File**: sceglie i file con il selettore di sistema per importare o salvare i backup; l’app non richiede l’accesso a tutti i Suoi file.

Può negare o revocare ogni autorizzazione nelle impostazioni del dispositivo; le funzioni interessate saranno limitate.

## 9. Conservazione
I dati restano sul Suo dispositivo finché non li elimina o disinstalla l’app. Lo storico delle assunzioni viene eliminato automaticamente dopo 400 giorni. « Cancella tutto » nell’app elimina immediatamente tutti i dati, dopo una doppia conferma. Su Android il backup nel cloud è disattivato per l’app (allowBackup=false): nulla lascia il dispositivo tramite i backup di sistema.

## 10. I Suoi diritti
Accesso, portabilità e cancellazione sono disponibili direttamente nell’app: esportazione JSON leggibile (art. 20 GDPR) e « Cancella tutto » (art. 17 GDPR); può correggere i dati in qualsiasi momento. Poiché non deteniamo dati che La riguardano, le richieste a noi indirizzate possono riguardare solo la nostra corrispondenza (ad esempio le e-mail che ci invia). Può scrivere a barracudapps@gmail.com.

I professionisti che usano il profilo professionale restano responsabili, in qualità di titolari del trattamento, dei dati dei loro pazienti (compresi informativa, base giuridica e conservazione).

## 11. Minori
I membri del nucleo familiare possono essere minori. I loro dati restano sul dispositivo del genitore o tutore, sotto la responsabilità di tale adulto. L’app **non è rivolta ai minori di 16 anni come utenti**; non raccogliamo consapevolmente dati di minori.

## 12. Sicurezza
- cifratura dei dati a riposo con **Argon2id** (derivazione della chiave) e **XChaCha20-Poly1305**;
- blocco facoltativo dell’app con PIN di 6 cifre o password di almeno 10 caratteri, blocco automatico dopo inattività e ritardi crescenti dopo 5 tentativi errati;
- **un PIN o una password dimenticati non possono essere recuperati**: i Suoi dati sarebbero illeggibili. Faccia dei backup.

## 13. Autorità di controllo
Può proporre reclamo all’Autorità belga per la protezione dei dati (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) o all’autorità del Suo paese di residenza (in Italia, il Garante per la protezione dei dati personali).

## 14. Modifiche
Possiamo aggiornare questa informativa, ad esempio quando cambia una funzione. La versione e la data sono indicate in alto. Le modifiche rilevanti saranno riportate nelle note di rilascio.

## 15. Contatto
BarracudApps, Belgio — barracudapps@gmail.com
