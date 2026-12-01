# Politique de confidentialité — PocketPharma

*Version 1.0 — 30 novembre 2026*

## 1. Qui sommes-nous
PocketPharma (l’« application ») est éditée par **BarracudApps**, Belgique (numéro d’entreprise BCE : BE0786897157 ; siège : Rue de la Station 290, 5621 Morialmé, Belgique). Contact : barracudapps@gmail.com.

## 2. Principe essentiel : vos données restent sur votre appareil
Toutes les données que vous saisissez dans l’application, y compris les données concernant la santé (catégorie particulière de données, article 9 du RGPD), sont stockées **uniquement sur votre appareil**, dans un fichier chiffré. **L’éditeur ne reçoit, ne voit et ne traite jamais ces données.** Nous n’avons aucun serveur contenant vos données et aucun moyen de les lire.

## 3. Ce que l’application enregistre sur votre appareil
- votre armoire à pharmacie (noms, substances actives, dosages, quantités, dates de péremption, numéros de lot, codes-barres, notes, photos des boîtes) ;
- les membres du foyer que vous créez (prénom ou libellé, date de naissance, poids, conditions déclarées utilisées par l’aide à l’automédication) ;
- les traitements, ordonnances, rappels et l’historique des prises ;
- les coordonnées de vos professionnels de santé ;
- les réglages de l’application (langue, seuils d’alerte, verrouillage).

Dans la version web (PWA installable), ces données sont conservées dans le stockage IndexedDB de votre navigateur, sur votre appareil.

## 4. Ce que nous ne faisons pas
- aucun compte ni inscription ;
- aucun outil d’analyse, aucune statistique d’usage, aucun service de rapport de plantage ;
- aucune publicité et aucun SDK publicitaire ;
- aucun cookie, aucun traçage, aucune empreinte numérique, aucun traceur tiers ;
- aucune vente ni partage de données. Nous ne disposons d’aucune donnée à vendre ou à partager.

## 5. Services en ligne facultatifs
L’application fonctionne entièrement hors ligne. Seules les fonctions suivantes contactent Internet, et uniquement lorsque vous les utilisez. Avant la première recherche cartographique en ligne, et avant la première recherche de photo officielle de boîte, l’application demande votre consentement.
- **Serveurs de tuiles OpenStreetMap** (affichage de la carte) : reçoivent votre adresse IP et la zone de carte affichée (requêtes de tuiles).
- **API Overpass** (pharmacies, hôpitaux, médecins, etc. à proximité) : reçoit les coordonnées de la zone recherchée.
- **Nominatim** (recherche d’adresse) : reçoit l’adresse ou le lieu que vous saisissez.
- **Photos officielles de boîtes AEMPS – CIMA (Espagne, facultatif)**: pour les boîtes espagnoles (code-barres 847000…), vous pouvez récupérer la photo officielle de la boîte. Uniquement après votre accord (demandé la première fois, retirable dans Réglages > Services en ligne), l’application envoie le code national espagnol à 6 chiffres (CN) du produit, ainsi que votre adresse IP inhérente à toute requête HTTPS, à cima.aemps.es (AEMPS, autorité publique espagnole, dans l’UE). L’image est stockée chiffrée dans votre coffre avec la mention « AEMPS – CIMA ». Rien d’autre n’est envoyé et l’éditeur ne reçoit rien. Sans accord, une illustration intégrée de la forme galénique s’affiche (aucun réseau).
- **Open Food Facts (codes-barres inconnus, facultatif)**: pour un code-barres scanné qui n’est dans aucun catalogue (un complément alimentaire, par exemple), vous pouvez rechercher le produit en ligne. Uniquement après votre accord (demandé la première fois, retirable dans Réglages > Services en ligne), l’application envoie le numéro du code-barres, ainsi que votre adresse IP inhérente à toute requête HTTPS, à Open Food Facts, Open Products Facts ou Open Beauty Facts (world.openfoodfacts.org et sites frères ; association à but non lucratif, serveurs en France). Le nom, la marque et la quantité renvoyés (données ODbL) pré-remplissent la fiche avec la mention « Open Food Facts (ODbL) ». Rien d’autre n’est envoyé et l’éditeur ne reçoit rien.
- **GitHub Releases** (versions pour ordinateur uniquement, vérification des mises à jour) : reçoit votre adresse IP et la version installée. Les mises à jour sont signées cryptographiquement.
- **Version web** : les pages sont servies par GitHub Pages, qui reçoit votre adresse IP lorsque vous chargez l’application, conformément à la déclaration de confidentialité de GitHub.
- **Google Play** (Android) et l’**App Store d’Apple** (iOS) gèrent l’installation et les mises à jour selon leurs propres politiques de confidentialité. Nous ne recevons aucune donnée personnelle de leur part par le biais de l’application.

Ces services sont exploités par des tiers, qui agissent selon leurs propres politiques de confidentialité. Nous ne recevons aucune de ces informations. La carte peut rester inutilisée ; le reste de l’application n’en dépend pas.

## 6. Fonctions de partage (toujours déclenchées par vous)
Rien n’est envoyé tant que vous ne lancez pas une action de partage, et vous choisissez le canal (SMS, e-mail, QR code, fichier ou copier-coller). L’application produit seulement un code ou un fichier ; elle ne le transmet pas elle-même.
- **Code anonymisé pour un professionnel (PPA1)** : contient les médicaments, quantités, dates de péremption, traitements et, pour chaque personne, une lettre anonyme (« A », « B ») avec son âge. Il **exclut** les noms, notes, numéros de série et photos.
- **Mise à jour d’un professionnel (PPU1)** : un code que vous recevez et décidez de fusionner dans votre armoire.
- **Partage au sein du foyer (PPH1)** : un code destiné à une autre personne de votre foyer, qui choisit comment le fusionner. Il est destiné à des personnes de confiance ; traitez-le comme confidentiel, car il peut contenir davantage que le code anonymisé.
- **Sauvegarde et export** : un fichier de sauvegarde chiffré et un export JSON lisible, enregistrés à l’endroit que vous choisissez. L’export lisible n’est pas chiffré : conservez-le avec soin.

Toute personne qui reçoit un code ou un fichier de votre part en devient responsable. Choisissez un canal sûr (le SMS et l’e-mail ne sont pas chiffrés de bout en bout).

## 6 bis. Applications de santé et fichiers FHIR (facultatif)
Uniquement si vous l’activez dans la fiche d’une personne (écran « Applications santé »), avec un accord distinct pour chaque sens, PocketPharma échange des données avec les applications de santé de votre appareil. Cet échange reste sur l’appareil : rien n’est envoyé à un serveur, et l’éditeur ne reçoit rien.
- **Lecture** depuis Health Connect (Android) ou Santé (iOS) : poids et taille (jusqu’à un an d’historique), et, si votre appareil les propose, allergies, maladies, médicaments et vaccinations de vos dossiers médicaux. Vous voyez un aperçu et choisissez ce qui est ajouté.
- **Écriture** vers Health Connect ou Santé : uniquement le poids que vous décidez d’envoyer.
- **Fichier FHIR** (format standard des dossiers patients) : vous pouvez exporter la fiche d’une personne dans un fichier lisible par d’autres applications, ou importer un tel fichier. Le fichier exporté n’est pas chiffré : conservez-le avec soin.
- Ces données de santé sont traitées sur la base de votre consentement explicite (RGPD, art. 9.2.a). Vous pouvez le retirer à tout moment dans PocketPharma et dans les réglages de Health Connect ou de Santé ; les données déjà importées restent dans votre coffre jusqu’à ce que vous les supprimiez. Les données obtenues via Health Connect ne servent qu’aux fonctions décrites ici, ne sont jamais vendues ni utilisées pour de la publicité.

## 7. Transfert vers un autre appareil
Le fichier de transfert chiffré (PPT1) est protégé par un code à usage unique. Lorsque le nouvel appareil confirme le transfert par un code à 6 chiffres saisi sur l’ancien appareil, **l’ancien appareil est entièrement effacé**. Vos données n’existent donc que sur un seul appareil.

## 8. Autorisations et raisons
- **Appareil photo** : scanner les codes-barres, QR codes et GS1 DataMatrix ; photographier la boîte. Les images restent sur l’appareil.
- **Notifications** : afficher les rappels de prise et les alertes.
- **Alarmes exactes** (Android) : déclencher les rappels à l’heure demandée. Sans cette autorisation, les rappels peuvent être retardés.
- **Localisation** (approximative ou précise, uniquement lorsque l’application est ouverte) : centrer la carte sur vous et trouver les services proches. Facultatif ; vous pouvez saisir une adresse à la place.
- **Fichiers** : vous choisissez les fichiers avec le sélecteur du système pour importer ou enregistrer des sauvegardes ; l’application ne demande pas l’accès à tous vos fichiers.

Vous pouvez refuser ou retirer toute autorisation dans les réglages de votre appareil ; les fonctions concernées seront alors limitées.

## 9. Conservation
Les données sont conservées sur votre appareil jusqu’à ce que vous les supprimiez ou désinstalliez l’application. L’historique des prises est automatiquement purgé après 400 jours. La fonction « Tout effacer » de l’application supprime immédiatement toutes les données, après une double confirmation. Sur Android, la sauvegarde dans le cloud est désactivée pour l’application (allowBackup=false) : rien ne quitte l’appareil via les sauvegardes du système.

## 10. Vos droits
L’accès, la portabilité et l’effacement sont disponibles directement dans l’application : export JSON lisible (article 20 du RGPD) et « Tout effacer » (article 17 du RGPD) ; vous pouvez corriger vos données à tout moment. Comme nous ne détenons aucune donnée vous concernant, les demandes qui nous sont adressées ne peuvent porter que sur notre propre correspondance (par exemple, les e-mails que vous nous envoyez). Vous pouvez écrire à barracudapps@gmail.com.

Les professionnels qui utilisent le profil professionnel restent responsables, en tant que responsables du traitement, des données de leurs patients (y compris information, base légale et durée de conservation).

## 11. Enfants
Les membres du foyer peuvent être des enfants. Leurs données restent sur l’appareil du parent ou du tuteur, sous la responsabilité de cet adulte. L’application **ne s’adresse pas aux enfants de moins de 16 ans en tant qu’utilisateurs** ; nous ne collectons pas sciemment de données d’enfants.

## 12. Sécurité
- chiffrement au repos avec **Argon2id** (dérivation de clé) et **XChaCha20-Poly1305** ;
- verrouillage facultatif de l’application par code PIN à 6 chiffres ou mot de passe d’au moins 10 caractères, verrouillage automatique après inactivité et délais croissants après 5 tentatives erronées ;
- **un code PIN ou un mot de passe oublié ne peut pas être récupéré** : vos données seraient illisibles. Faites des sauvegardes.

## 13. Autorité de contrôle
Vous pouvez introduire une réclamation auprès de l’Autorité de protection des données belge (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) ou auprès de l’autorité de votre pays de résidence.

## 14. Modifications
Nous pouvons mettre à jour cette politique, par exemple lorsqu’une fonction change. La version et la date figurent en haut du document. Les modifications importantes seront mentionnées dans les notes de version.

## 15. Contact
BarracudApps, Belgique — barracudapps@gmail.com
