<div align="center">

# PocketPharma

**Votre armoire à pharmacie, rangée, rappelée, privée** : ce qu'il y a à la maison, qui prend quoi et quand, ce qui périme, qui appeler. Sans compte ni serveur ; tout reste chiffré sur votre appareil.

<img src="docs/assets/promo/banner.png" alt="PocketPharma : votre armoire à pharmacie, rangée et privée. 100 % local, chiffré, sans compte" width="100%">

[![CI](https://github.com/barracudapps/PocketPharma/actions/workflows/ci.yml/badge.svg)](https://github.com/barracudapps/PocketPharma/actions/workflows/ci.yml)
[![Dernière version](https://img.shields.io/github/v/release/barracudapps/PocketPharma)](https://github.com/barracudapps/PocketPharma/releases/latest)
![Plateformes](https://img.shields.io/badge/plateformes-Android%20%7C%20iOS%20%7C%20Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Web-2f7d6d)
![Langues](https://img.shields.io/badge/langues-FR%20NL%20EN%20DE%20IT%20PT%20ES-blue)
![Données](https://img.shields.io/badge/donn%C3%A9es-100%25%20locales-brightgreen)
![Licence](https://img.shields.io/badge/licence-propri%C3%A9taire%2C%20code%20visible-lightgrey)

<img src="docs/assets/gifs/tour.gif" alt="Visite guidée de PocketPharma : tableau de bord, armoire, traitements, symptômes, partage et réglages" width="300">

</div>

**Autres langues de la documentation :** [English (user guide)](docs/functional/user-guide.en.md) · [English summary](#english-summary) · [Guide utilisateur complet (FR)](docs/functional/guide-utilisateur.fr.md)

> **PocketPharma n'est pas un dispositif médical.** Il ne pose pas de diagnostic, ne calcule pas de dose pour une personne et ne remplace ni votre médecin ni votre pharmacien. En cas d'urgence, appelez le **112**.

## Aperçu

<p align="center"><img src="docs/assets/promo/showcase-fr.png" alt="Aperçu de PocketPharma : prises du jour, armoire, ajout rapide d'un traitement, aide à l'automédication et partage avec un soignant" width="100%"></p>

Les visuels des stores (Google Play, App Store, 7 langues) sont générés à partir de l'application réelle : voir [`store/promo/`](store/promo/README.md).

### Vidéo

<p align="center"><a href="store/promo/video/pocketpharma-pub-16x9.mp4"><img src="docs/assets/promo/video-preview.gif" alt="Extrait de la vidéo de présentation de PocketPharma : logo, ajout d'un médicament, péremptions, traitement et prises du jour" width="480"></a></p>

Vidéo de présentation de 39 s (en français, sans voix off) : [format 16:9](store/promo/video/pocketpharma-pub-16x9.mp4) (YouTube) et [format 9:16](store/promo/video/pocketpharma-pub-9x16.mp4) (Reels, Shorts, TikTok, stories). Elle a été réalisée avec AniCraft et FilmCraft à partir de l'application réelle, et se régénère avec [`store/promo/video/build.sh`](store/promo/video/README.md).

---

## Sommaire

1. [Pourquoi PocketPharma ?](#pourquoi-pocketpharma-)
2. [Installation](#installation)
3. [Premiers pas](#premiers-pas)
4. [Fonctionnalités](#fonctionnalités)
5. [Tutoriels pas à pas](#tutoriels-pas-à-pas)
6. [Profil professionnel](#profil-professionnel)
7. [Sécurité et vie privée](#sécurité-et-vie-privée)
8. [Conformité](#conformité)
9. [Mises à jour](#mises-à-jour)
10. [Développement](#développement)
11. [Licence](#licence)

---

## Pourquoi PocketPharma ?

Dans beaucoup de foyers, l'armoire à pharmacie est un tiroir où se mélangent boîtes entamées, sirops périmés et notices perdues. Les traitements des enfants se notent sur un coin de frigo, et le jour où le médecin demande « qu'est-ce que vous prenez déjà ? », personne ne sait répondre. PocketPharma remet de l'ordre, sans envoyer vos données de santé nulle part.

| Difficulté courante | Ce que propose PocketPharma |
|---|---|
| Ne plus savoir ce qu'il y a dans l'armoire | Une fiche par boîte (substance, dosage, forme, quantité, péremption, lot, emplacement), remplie par **scan du DataMatrix** ou par **recherche dans le catalogue officiel**. |
| Des boîtes périmées qu'on découvre trop tard | Alertes **périmé** et **bientôt périmé** (délai réglable, 30 jours par défaut), filtre dédié dans l'armoire. |
| Oublier une prise, surtout pour un enfant | Traitements par personne du foyer, **prises du jour** à cocher, **rappels** du système et alerte **dose manquée**. |
| Prendre deux fois la même substance sans le savoir | Alertes **même substance deux fois** (deux marques de paracétamol, par exemple) et **dose maximale dépassée** par produit ou par substance. |
| Tomber à court en plein traitement | Alertes **stock bas**, **épuisé** et **traitement sans stock** ; le stock diminue à chaque prise confirmée. |
| « Qu'est-ce que je peux prendre pour un mal de tête ? » | Une **aide à l'automédication** encadrée : substances citées par les notices publiques, filtrées par âge et situation, signes d'alerte, et uniquement « appelez le 112 » pour les urgences. |
| Montrer son traitement au médecin ou au pharmacien | Un **code anonymisé** à envoyer par SMS, e-mail, QR code ou fichier ; le professionnel peut renvoyer une **mise à jour**. |
| Partager l'armoire avec son conjoint | Un **code de foyer** et une **fusion** au choix : garder les miens, prendre les reçus ou décider un par un. |
| Changer de téléphone sans rien perdre ni laisser traîner | Un **transfert chiffré** avec code à usage unique ; l'ancien appareil s'efface après confirmation. |

L'application existe en **français, néerlandais, anglais, allemand, italien, portugais et espagnol**. Le catalogue de médicaments embarqué couvre la **France** (ANSM BDPM), l'**Espagne** (AEMPS) et l'**Italie** (AIFA).

---

## Installation

Téléchargez la dernière version sur la page [Releases](https://github.com/barracudapps/PocketPharma/releases/latest), ou utilisez directement l'application web.

| Plateforme | Fichier ou canal |
|---|---|
| Windows | Installeur `.exe` (`…_x64-setup.exe`) ou paquet `.msi` |
| macOS | Image disque `.dmg` : `aarch64` pour les Mac Apple Silicon (M1 et suivants), `x64` pour les Mac Intel |
| Linux | `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE) ou `.AppImage` (portable) |
| Android | Google Play (en cours de validation), ou l'**APK** `PocketPharma-vX.Y.Z.apk` des [releases GitHub](https://github.com/barracudapps/PocketPharma/releases/latest) (installation manuelle : autorisez « sources inconnues ») ; la release publie aussi le paquet `.aab` destiné au store |
| iOS | Distribution via TestFlight puis l'App Store (à venir) |
| Web | Application web installable (PWA) : <https://barracudapps.github.io/PocketPharma/> |

**À savoir**

- Les installeurs de bureau ne sont pas encore signés par Apple (notarisation) ni par Authenticode. macOS et Windows peuvent afficher un avertissement au premier lancement ; confirmez l'ouverture manuellement.
- Les applications de bureau installées se **mettent à jour toutes seules**, à partir d'un manifeste signé (voir [Mises à jour](#mises-à-jour)).
- **Web** : les données restent dans le navigateur (IndexedDB) de l'appareil utilisé. Effacer les données du site efface votre armoire ; faites une [sauvegarde](#sauvegarde-export-et-effacement).
- Android empêche la sauvegarde cloud de l'application (`allowBackup=false`) : rien ne quitte l'appareil par ce biais.

---

## Premiers pas

<img src="docs/assets/gifs/onboarding.gif" alt="Premier lancement : langue, profil, avertissement et choix d'un PIN" width="280" align="right">

Au premier lancement, un court assistant vous guide.

1. **Bienvenue et langue.** La langue est détectée automatiquement et se change dans la liste. Un encadré rappelle le principe : pas de compte, pas de cloud, données chiffrées sur l'appareil.
2. **Qui êtes-vous ?** Choisissez **Particulier** (votre armoire, votre foyer, vos traitements) ou **Professionnel de santé** (une liste de patients importés depuis leurs codes). Ce choix ne peut plus être modifié ensuite sans effacer l'application. Indiquez votre prénom (ou, pour un professionnel, le nom affiché sur vos mises à jour et votre spécialité).
3. **Important.** Lisez et acceptez l'avertissement : PocketPharma est un outil d'organisation, pas un dispositif médical.
4. **Protégez l'accès.** Choisissez un **code PIN à 6 chiffres**, un **mot de passe** d'au moins 10 caractères, ou aucune protection (déconseillé). Le pays du catalogue est déduit de la langue de l'appareil et se modifie dans les réglages.

Le bouton **« Je suis le nouvel appareil »** de l'écran d'accueil sert à recevoir un [transfert](#changer-dappareil) depuis votre ancien téléphone.

<br clear="right">

| Bienvenue | Profil | Avertissement | Verrouillage | Tableau de bord vide |
|---|---|---|---|---|
| <img src="docs/assets/screenshots/onboarding-welcome.png" width="160" alt="Écran de bienvenue"> | <img src="docs/assets/screenshots/onboarding-profile.png" width="160" alt="Choix du profil"> | <img src="docs/assets/screenshots/onboarding-disclaimer.png" width="160" alt="Avertissement"> | <img src="docs/assets/screenshots/onboarding-lock.png" width="160" alt="Choix du PIN"> | <img src="docs/assets/screenshots/home-empty.png" width="160" alt="Premier tableau de bord"> |

**Ensuite, en deux minutes :**

5. **Ajoutez votre premier médicament.** Dans **Armoire**, touchez **+** (ou **Scanner une boîte** depuis l'accueil). Visez le code de la boîte, ou ouvrez **Rechercher dans le catalogue officiel** et tapez quelques lettres. Complétez la quantité et la date de péremption, puis **Enregistrer**. Voir le [tutoriel détaillé](#ajouter-un-médicament).
6. **Créez votre premier traitement.** Dans **Traitements**, touchez **+** : choisissez la personne, le médicament, la dose et la fréquence (par exemple *2×* par jour pendant *7 j*). Voir le [tutoriel](#ajouter-un-traitement-et-cocher-les-prises).
7. **Cochez vos prises** sur l'écran **Aujourd'hui** : *Pris*, *Passer* ou *Annuler*.

**Le PIN ne peut pas être récupéré.** Si vous l'oubliez, vos données sont perdues, par conception : personne, pas même l'éditeur, ne peut les lire. Pensez aux [sauvegardes](#sauvegarde-export-et-effacement).

La navigation principale comprend : *Aujourd'hui*, *Armoire*, *Traitements*, *Symptômes* et *Plus* (foyer, soignants, carte, partage, réglages, et un bouton Urgences 112 toujours visible qui ouvre l'espace Urgences et premiers secours).

<img src="docs/assets/screenshots/more.png" width="220" alt="Menu Plus">

---

## Fonctionnalités

### Aujourd'hui : prises du jour et alertes

| Prises du jour | Alertes | Thème sombre |
|---|---|---|
| <img src="docs/assets/screenshots/home.png" width="240" alt="Tableau de bord"> | <img src="docs/assets/screenshots/home-alerts.png" width="240" alt="Alertes"> | <img src="docs/assets/screenshots/home-dark.png" width="240" alt="Tableau de bord en thème sombre"> |

- Accès direct à **Scanner une boîte**, **Ajouter un traitement**, **Je ne me sens pas bien** (aide à l'automédication) et **Urgences 112**.
- Les **prises du jour** sont classées par heure et par personne. Pour chacune : **Pris** (le stock diminue), **Passer**, ou **Annuler** pour revenir en arrière. Les traitements *si besoin* proposent **Prendre** et indiquent quand la prochaine prise est possible.
- Les **alertes** sont calculées en direct, du plus urgent au moins urgent : périmé, bientôt périmé, stock bas ou épuisé, dose maximale dépassée (unités par 24 h pour un produit, ou mg d'une même substance tous noms commerciaux confondus, adulte), même substance dans deux traitements en cours d'une personne, dose manquée (non confirmée 2 h après l'heure prévue), traitement sans stock. Une alerte informe, elle ne bloque rien ; vous pouvez l'**ignorer**.

### Armoire à pharmacie

| Liste | Fiche d'un médicament | Bon à savoir, doublons, traitements |
|---|---|---|
| <img src="docs/assets/screenshots/pharmacy-list.png" width="240" alt="Armoire"> | <img src="docs/assets/screenshots/item-sheet.png" width="240" alt="Fiche médicament : stock et péremption"> | <img src="docs/assets/screenshots/item-sheet-info.png" width="240" alt="Fiche médicament : informations générales"> |

- Recherche par nom ou principe actif, filtres **Tout**, **Périmés**, **Bientôt périmés**, **Stock bas** (avec leur nombre) et tri par **nom**, **péremption** ou **stock restant**.
- Toucher un médicament ouvre sa **fiche** :
  - photo agrandissable ;
  - stock avec boutons **−/+**, jauge de la boîte, bouton **Nouvelle boîte** et **jours de stock restants** au rythme des traitements ;
  - **compte à rebours de péremption** ;
  - **Bon à savoir** : code ATC, dose maximale adulte par 24 h convertie en unités, âge minimum, avertissements des notices ;
  - **autres médicaments de l'armoire avec le même principe actif** ;
  - traitements liés et dernières prises ;
  - alerte si une personne du foyer a déclaré une **allergie** à ce médicament, ou un problème de santé cité par la notice.
- Chaque fiche porte : nom, principes actifs, dosage, forme, quantité restante, péremption, emplacement (salle de bains, frigo…), et dans **Détails** : lot, code-barres, taille du conditionnement, mg par unité, seuil de stock bas, maximum d'unités par 24 h, numéro de série, indicateur « sur ordonnance », notes.
- **Photos recto et verso** de la boîte, chiffrées avec la fiche ; l'application y cherche aussi un code-barres. Pour les boîtes espagnoles, la **photo officielle** de l'AEMPS (CIMA) peut être récupérée, sur demande et après accord. Sans photo, une **illustration de la forme** (comprimé, sirop, spray…) s'affiche, sans accès réseau.
- Un rappel en bas de liste : rapportez les médicaments périmés ou inutilisés en pharmacie.

### Saisie rapide : scan et catalogue officiel

| Nouveau médicament | Recherche dans le catalogue | Fiche pré-remplie |
|---|---|---|
| <img src="docs/assets/screenshots/item-new.png" width="240" alt="Nouveau médicament"> | <img src="docs/assets/screenshots/item-catalogue-search.png" width="240" alt="Recherche dans le catalogue"> | <img src="docs/assets/screenshots/item-catalogue-filled.png" width="240" alt="Fiche remplie depuis le catalogue"> |

- **Scan** du code-barres, d'un QR code ou du **DataMatrix GS1** des boîtes européennes : code produit (GTIN), **péremption**, **lot** et **numéro de série** sont remplis automatiquement. Si le produit est connu, le nom, la substance, le dosage et la forme aussi.
- **Catalogue officiel embarqué** (Belgique, France, Espagne, Italie ; plus de 10 000 boîtes pour la Belgique, 17 000 pour la France), consultable hors ligne. En Belgique, le code **CNK** et le DataMatrix sont reconnus, après acceptation unique de la licence de la base SAM.
- **Autres codes reconnus** (1.1) : DataMatrix allemand IFA (PZN, lot, péremption, série), NTIN et Code 39 de la PZN, AIC italien (AI 716 du DataMatrix et Code 32 du bollino), AI 714 à 717. Sans catalogue ouvert (Allemagne, Portugal, Pays-Bas…), l'app dit ce qu'elle a reconnu et retient le nom saisi une fois. Le code imprimé peut aussi être **saisi à la main**.
- **QR officiels** (1.1) : un QR de boîte ou de notice qui mène à l'AEMPS (CIMA), à la BDPM, à l'AFMPS, à l'AIFA ou à l'EMA propose « Ouvrir la notice officielle » ; toute autre adresse est affichée et ne s'ouvre qu'après confirmation (hameçonnage).
- **Ruptures et tensions d'approvisionnement** (1.1) publiées par l'ANSM (BDPM), l'AEMPS (CIMA) et l'AFMPS (SAM v2), sur la fiche du médicament, avec la date des données.
- **Liens « Chercher ce code sur… »** (1.1) : liens texte vers deux pharmacies en ligne vérifiées (PZN en Allemagne, AIC en Italie), ouverts dans le navigateur ; seul le code part, rien n'est lu sur ces sites ([liens](docs/technical/links.md)).
- **Compléments alimentaires et parapharmacie** (probiotiques, vitamines…) : catalogue hors ligne de près de 17 000 produits vendus en Europe (Open Food Facts), et **recherche en ligne facultative** d'un code inconnu (seul le numéro du code-barres est envoyé).
- **Produits mémorisés** : un produit saisi une fois avec son code-barres est reconnu au scan suivant, y compris dans les pays non couverts par le catalogue (Pays-Bas, Allemagne, Portugal, Luxembourg…).
- **Saisie manuelle**, toujours possible.

### Traitements et rappels

| Liste par personne | Ajout rapide | Si besoin |
|---|---|---|
| <img src="docs/assets/screenshots/treatments-list.png" width="240" alt="Traitements"> | <img src="docs/assets/screenshots/treatment-quick-add.png" width="240" alt="Ajout rapide d'un traitement"> | <img src="docs/assets/screenshots/treatment-as-needed.png" width="240" alt="Traitement si besoin"> |

- Un traitement relie un **médicament** (de l'armoire, ou en texte libre), une **personne**, une **dose**, une **fréquence**, une **durée** et, en option, des instructions et le prescripteur (proposé depuis vos soignants).
- Fréquences : **tous les jours** (1×, 2×, 3×, 4×, 6× avec heures proposées et modifiables), **certains jours de la semaine**, **toutes les N heures**, **si besoin** (intervalle minimum, maximum de prises par 24 h).
- Durée en un toucher : *5 j*, *7 j*, *10 j*, *En cours*, ou dates de début et de fin.
- Chaque traitement peut être **modifié**, **mis en pause** ou **supprimé**, et garde son **historique** de prises (conservé 400 jours).
- **Rappels** par les notifications du système : programmés pour les 48 prochaines heures sur mobile (ils sonnent même application fermée), tant que l'application est ouverte sur ordinateur et sur le web.

### Foyer

| Membres du foyer | Modifier une personne |
|---|---|
| <img src="docs/assets/screenshots/people.png" width="240" alt="Foyer"> | <img src="docs/assets/screenshots/person-edit.png" width="240" alt="Modifier une personne"> |

Ajoutez les personnes qui prennent des médicaments (« Moi », « Emma », « Marc »…) avec **date de naissance** (âge utilisé par l'aide à l'automédication), **poids** (informatif) et une couleur. Pour les enfants, un rappel indique que les doses dépendent du poids et doivent être vérifiées auprès d'un pharmacien ou d'un médecin.

### Aide à l'automédication

| Symptômes et situations | Ce que disent les notices | Urgence |
|---|---|---|
| <img src="docs/assets/screenshots/symptoms-start.png" width="240" alt="Choix des symptômes"> | <img src="docs/assets/screenshots/symptoms-results.png" width="240" alt="Substances mentionnées par les notices"> | <img src="docs/assets/screenshots/symptoms-emergency.png" width="240" alt="Urgence : appelez le 112"> |

- Choisissez **pour qui**, d'éventuelles **situations particulières** (grossesse, allaitement, maladie du foie ou des reins, anticoagulants, asthme…) et un ou plusieurs **symptômes**.
- PocketPharma affiche les **substances que mentionnent les notices publiques** des médicaments sans ordonnance, avec leurs avertissements, la **dose maximale adulte par jour**, un badge **« Dans votre armoire »** (produit non périmé et en quantité) et un raccourci **Nouveau traitement**.
- Les **signes d'alerte** qui imposent de consulter sont listés pour chaque symptôme.
- Pour les symptômes d'urgence (douleur dans la poitrine, difficulté à respirer, signes d'AVC, réaction allergique grave), seul **« Appeler le 112 »** s'affiche.

C'est de l'information générale : aucun diagnostic, aucun calcul de dose. Demandez toujours conseil à votre pharmacien ou à votre médecin.

### Urgences et premiers secours

| Urgences | Premiers secours | Réanimation avec métronome | Fiches d'urgence |
|---|---|---|---|
| <img src="docs/assets/screenshots/sos.png" width="200" alt="Appeler le 112 et position GPS"> | <img src="docs/assets/screenshots/sos-first-aid.png" width="200" alt="Guides de premiers secours"> | <img src="docs/assets/screenshots/first-aid-cpr.png" width="200" alt="Réanimation cardio-pulmonaire"> | <img src="docs/assets/screenshots/sos-cards.png" width="200" alt="Fiches d'urgence du foyer"> |

- Un grand bouton **Appeler le 112**, puis **votre position GPS**, à lire aux secours si vous ne connaissez pas l'adresse.
- Les **numéros du pays où vous êtes** : ambulance, pompiers, police, centre antipoison, médecin de garde, écoute et prévention du suicide, écoute enfants, etc.
  - Ils couvrent les 27 pays de l'UE, l'Islande, le Liechtenstein, la Norvège, la Suisse et le Royaume-Uni, et ont été vérifiés auprès de sources officielles.
  - Le pays est **déduit de la position sans connexion**. Sinon, l'app prend le pays des réglages, et il reste modifiable à la main. Le 112 reste toujours en tête.
- **16 guides de premiers secours hors ligne** (recommandations 2021 du Conseil européen de réanimation, ERC) :
  - réanimation, avec un **métronome à 110 par minute** (bip, vibration, écran maintenu allumé) ;
  - position latérale de sécurité, étouffement (adulte et bébé), hémorragie, anaphylaxie, crise cardiaque, AVC, convulsions ;
  - intoxication, avec un appel direct au centre antipoison ;
  - brûlure, hypoglycémie, fracture, coup de chaleur, hypothermie, saignement de nez.
- **Fiches d'urgence** par personne : allergies, problèmes de santé, groupe sanguin, traitements en cours, contact d'urgence à appeler d'un geste.

#### Urgence par écrit (personnes sourdes, malentendantes ou sans voix)

| SMS d'urgence prêt à envoyer | À montrer à quelqu'un |
|---|---|
| <img src="docs/assets/screenshots/sos-text.png" width="240" alt="SMS d'urgence prérempli"> | <img src="docs/assets/screenshots/sos-show.png" width="240" alt="Carte à montrer : appelez le 112"> |

- Le bouton **« Je ne peux pas parler ou entendre »** prépare un **SMS d'urgence** :
  - écrit dans la langue des secours du pays, avec la situation, la position GPS, et vos allergies et problèmes de santé ;
  - il s'ouvre dans votre messagerie, il ne reste qu'à appuyer sur Envoyer (114 en France, 112 dans de nombreux pays).
- Il liste les **services accessibles officiels** du pays : applications de secours (Urgence 114, nora, 112 BE…), **appel vidéo en langue des signes**, services de relais, avec la mention « inscription préalable » quand elle est nécessaire.
- Il affiche une **carte plein écran** à montrer aux personnes autour : « Je suis sourd(e) ou je ne peux pas parler. Appelez le 112. »
- Sur la fiche d'urgence, l'option « communique par écrit ou en langue des signes » met ce parcours en avant.
- L'app ne demande aucune autorisation supplémentaire : la messagerie ou l'application officielle gère le SMS, la caméra et le micro.

| Alerte allergie sur une fiche médicament |
|---|
| <img src="docs/assets/screenshots/item-sheet-allergy.png" width="240" alt="Allergie déclarée"> |

### Effets indésirables, notice officielle et déclaration

| Effets possibles | Noter un effet ressenti | Déclarer à l'agence du médicament |
|---|---|---|
| <img src="docs/assets/screenshots/item-side-effects.png" width="240" alt="Effets indésirables possibles"> | <img src="docs/assets/screenshots/side-effect-note.png" width="240" alt="J'ai ressenti un effet"> | <img src="docs/assets/screenshots/side-effect-report.png" width="240" alt="Effets notés et déclaration"> |

- Pour les 25 principes actifs de la base, la fiche liste les **effets indésirables possibles** d'après les notices officielles (RCP, rubrique 4.8) :
  - en **langage simple**, avec les signes à repérer entre parenthèses ;
  - la **fréquence** en mots (« fréquent : jusqu'à 1 personne sur 10 ») et en barres ;
  - les **effets rares mais graves** dans un encadré rouge, avec la conduite à tenir (« Arrêtez le médicament et appelez le 112 »).
- Le bouton **Notice officielle** ouvre la notice du produit :
  - via la base publique du médicament en France, CIMA en Espagne ou l'AIFA en Italie, pour près de 200 000 produits du catalogue ;
  - sinon la base publique des médicaments du pays.
- **« J'ai ressenti un effet »** note l'effet, la personne, la date et une description, à montrer au médecin. L'app ne dit jamais si le médicament en est la cause.
- Un lien ouvre le **formulaire officiel de déclaration** (pharmacovigilance) de l'agence du médicament du pays, pour 32 pays. En Belgique, il existe en version francophone et néerlandophone.
- Les avertissements et les noms des substances ont été **réécrits sans jargon** : « médicament qui fluidifie le sang » plutôt que « antiagrégant plaquettaire », « glaucome (maladie de l'œil) »…

### Carte santé

| Accord préalable | Carte |
|---|---|
| <img src="docs/assets/screenshots/map-consent.png" width="240" alt="Accord pour la carte"> | <img src="docs/assets/screenshots/map.png" width="240" alt="Carte des lieux de soin"> |

Pharmacies, hôpitaux, cliniques, médecins et dentistes **autour de vous ou d'une adresse**, avec boutons **Appeler** et **Itinéraire**. La carte interroge OpenStreetMap, Overpass et Nominatim avec votre position approximative ou l'adresse tapée : **votre accord est demandé avant la première recherche** et peut être retiré dans les réglages.

### Mes soignants

<img src="docs/assets/screenshots/contacts-list.png" width="240" alt="Mes soignants">

Un carnet de contacts pour vos professionnels de santé (généraliste, pédiatre, radiologue, pharmacien…) : spécialité, téléphone, e-mail, adresse, notes, favoris. Un toucher pour **appeler**.

### Partage et transfert

| Hub de partage | Code anonymisé | QR code |
|---|---|---|
| <img src="docs/assets/screenshots/share-hub.png" width="240" alt="Partage et transfert"> | <img src="docs/assets/screenshots/share-pro-code.png" width="240" alt="Code anonymisé prêt"> | <img src="docs/assets/screenshots/share-pro-qr.png" width="240" alt="QR code du code anonymisé"> |

Tout se trouve dans **Plus › Partage** :

| Code | Usage | Contenu |
|---|---|---|
| `PPA1.…` | Envoyer mon armoire à un professionnel | Anonymisé : ni nom, ni notes, ni emplacements, ni numéros de série, ni photos ; les personnes deviennent « A », « B » avec leur âge. Traitements en cours en option. |
| `PPU1.…` | Recevoir une mise à jour de mon professionnel | Armoire corrigée, traitements proposés, message. |
| `PPH1.…` | Partager avec mon foyer | Armoire avec notes, emplacements et numéros de série (sans photos). À n'envoyer qu'à un proche. |
| `PPT1.…` | Transfert vers un nouvel appareil | Toutes les données, chiffrées par un code à usage unique. |

Envoi par **SMS**, **e-mail**, **QR code**, **fichier** ou **copier-coller** ; à la réception, le code peut être collé au milieu d'un message, scanné ou ouvert depuis un fichier. Les codes `PPA1`, `PPU1` et `PPH1` ne sont **pas chiffrés** : envoyez-les uniquement à la bonne personne.

### Verrouillage, réglages et données

| Écran verrouillé | Réglages | Sécurité et données |
|---|---|---|
| <img src="docs/assets/screenshots/lock-screen.png" width="240" alt="Écran verrouillé"> | <img src="docs/assets/screenshots/settings-general.png" width="240" alt="Réglages généraux"> | <img src="docs/assets/screenshots/settings-security.png" width="240" alt="Sécurité et données"> |

- **Réglages** : langue, pays du catalogue, thème (système, clair, sombre), rappels de prise, délai d'alerte de péremption, services en ligne (carte, photos officielles), PIN ou mot de passe et verrouillage automatique (5 minutes par défaut), verrouillage immédiat.
- **Verrouillage** : après 5 erreurs, un délai d'attente croissant s'applique.

#### Sauvegarde, export et effacement

- **Sauvegarde chiffrée** : un fichier protégé par votre PIN ou mot de passe actuel, à restaurer plus tard.
- **Export lisible (JSON)** : toutes vos données en clair (droit à la portabilité, RGPD art. 20). Ce fichier n'est pas protégé.
- **Tout effacer** : suppression immédiate et irréversible de toutes les données, après deux confirmations (RGPD art. 17).

Il n'y a pas de sauvegarde automatique dans le cloud : **les sauvegardes sont de votre responsabilité**.

---

## Tutoriels pas à pas

### Ajouter un médicament

<img src="docs/assets/gifs/add-medicine.gif" alt="Ajouter un médicament depuis le catalogue officiel" width="280" align="right">

**Par scan (le plus rapide).** Dans **Armoire**, touchez l'icône de scan (ou **Scanner une boîte** sur l'accueil) et visez la boîte. Avec un DataMatrix européen, le code produit, la péremption, le lot et le numéro de série se remplissent seuls ; si le produit est au catalogue ou a déjà été scanné, le nom, la substance, le dosage et la forme aussi. Vérifiez toujours avec la boîte.

**Par le catalogue (illustré ci-contre).**

1. Dans **Armoire**, touchez **+**.
2. Ouvrez **Rechercher dans le catalogue officiel** et tapez quelques lettres : `paracétamol 1000`.
3. Touchez le bon produit : nom, principe actif, dosage, forme et code-barres sont remplis.
4. Indiquez la **quantité restante**, la **date de péremption** et, si vous voulez, l'**emplacement**.
5. Dans **Détails**, ajoutez au besoin le lot, le seuil de stock bas ou le maximum d'unités par 24 h.
6. Touchez **Enregistrer** : le médicament apparaît dans l'armoire.

<br clear="right">

| Quantité et péremption | Détails | Résultat |
|---|---|---|
| <img src="docs/assets/screenshots/item-quantity-expiry.png" width="200" alt="Quantité et péremption"> | <img src="docs/assets/screenshots/item-details.png" width="200" alt="Champs détaillés"> | <img src="docs/assets/screenshots/pharmacy-first-item.png" width="200" alt="Premier médicament enregistré"> |

Conseil : renseignez le **dosage en mg** quand il est connu ; il sert à la vérification de la dose maximale par substance.

### Ajouter un traitement et cocher les prises

<img src="docs/assets/gifs/treatment.gif" alt="Ajouter un traitement 2 fois par jour pour Emma puis marquer une prise" width="280" align="right">

Exemple : **« 2 gouttes, 2 fois par jour pendant 7 jours, pour Emma »**.

1. Dans **Traitements**, touchez **+**.
2. **Pour** : choisissez *Emma*.
3. **Médicament** : touchez *Sérum physiologique* dans la liste de votre armoire (ou activez *Pas dans mon armoire* pour un texte libre).
4. **Dose** : `2`. L'unité suit la forme du produit (gouttes, comprimés, ml…).
5. **Fréquence** : *Tous les jours*, puis **2×**. Les heures 08:00 et 20:00 sont proposées ; modifiez-les ou **ajoutez une heure**.
6. **Durée** : **7 j**. La date de fin se calcule.
7. Facultatif : instructions et **Prescrit par**, puis **Enregistrer**.

Sur l'écran **Aujourd'hui**, chaque prise apparaît à son heure. Touchez **Pris** : la prise est enregistrée et le stock diminue. **Passer** indique que vous ne la prendrez pas ; **Annuler** revient en arrière et rétablit le stock. Une prise non confirmée deux heures après l'heure prévue est signalée comme **oubliée**.

<br clear="right">

| Traitement ajouté | Prise marquée « Pris » |
|---|---|
| <img src="docs/assets/screenshots/treatments-after-add.png" width="220" alt="Traitement ajouté"> | <img src="docs/assets/screenshots/home-dose-taken.png" width="220" alt="Prise confirmée"> |

Autres exemples : *1 comprimé 3 fois par jour pendant 5 jours* (3×, 5 j) ; *paracétamol si besoin, 6 h minimum entre deux prises, 4 par jour maximum* (Si besoin, intervalle 6, maximum 4).

### Partager avec un professionnel

<img src="docs/assets/gifs/share-pro.gif" alt="Le patient génère un code anonymisé, le professionnel l'importe" width="280" align="right">

**Côté patient**

1. **Plus › Partage**, section *Envoyer mon armoire à un professionnel*.
2. Cochez ou non **Inclure les traitements en cours**, puis **Générer le code**.
3. Envoyez le code `PPA1.…` par **SMS**, **e-mail**, **fichier**, ou montrez le **QR code**. Un code trop long pour un SMS se partage par e-mail ou fichier.

**Côté professionnel**

4. Dans **Patients**, touchez **Importer le code d'un patient**.
5. Collez le code (ou scannez le QR code, ou ouvrez le fichier), puis **Importer**.
6. Choisissez **Nouveau patient** et saisissez une **étiquette** à vous (« Famille Martin (2026-11) », un numéro de dossier…) : le code ne contient aucun nom. Ou choisissez **Mettre à jour un patient existant** pour fusionner.
7. Le patient apparaît dans la liste ; ouvrez-le pour voir sa copie d'armoire, ses traitements et les **alertes** calculées sur cette copie.

<br clear="right">

| Import par le professionnel | Fiche patient | Mise à jour renvoyée | Réception par le patient |
|---|---|---|---|
| <img src="docs/assets/screenshots/pro-import.png" width="180" alt="Import du code"> | <img src="docs/assets/screenshots/pro-patient-cabinet.png" width="180" alt="Fiche patient"> | <img src="docs/assets/screenshots/pro-send-update.png" width="180" alt="Code de mise à jour"> | <img src="docs/assets/screenshots/share-receive-update.png" width="180" alt="Mise à jour reçue"> |

**Retour vers le patient.** Sur la fiche, le professionnel écrit un **message**, touche **Générer le code** et renvoie le code `PPU1.…`. Le patient le colle dans *Recevoir une mise à jour de mon professionnel* : il voit l'auteur et le message, choisit à quelle personne du foyer **attribuer les traitements proposés**, puis la stratégie de fusion de l'armoire.

### Partager l'armoire au sein du foyer

<img src="docs/assets/gifs/household.gif" alt="Partage d'armoire entre conjoints et fusion au cas par cas" width="280" align="right">

1. **Personne A** : **Plus › Partage**, section *Partager avec mon foyer*, **Générer le code**, puis envoi du code `PPH1.…`.
2. **Personne B** : même écran, *Importer une armoire partagée*, collez le code et touchez **Importer**.
3. Un résumé s'affiche (par exemple *1 nouveau, 1 différent, 6 identiques*). Choisissez la stratégie :
   - **Garder les miens** : vos fiches existantes ne changent pas, les nouvelles sont ajoutées ;
   - **Prendre les reçus** : les fiches différentes sont remplacées par la version reçue (vos photos restent si la version reçue n'en a pas) ;
   - **Décider un par un** : pour chaque différence, choisissez *Le mien* ou *Reçu*.
4. Touchez **Fusionner**. Le bilan indique les médicaments ajoutés, mis à jour, conservés et inchangés.

Les fiches sont rapprochées par identifiant, par code-barres et lot, ou par nom, dosage et péremption.

<br clear="right">

| Code de foyer | Stratégies | Conflit au cas par cas | Bilan | Armoire fusionnée |
|---|---|---|---|---|
| <img src="docs/assets/screenshots/household-code.png" width="150" alt="Code de foyer"> | <img src="docs/assets/screenshots/household-merge-options.png" width="150" alt="Stratégies de fusion"> | <img src="docs/assets/screenshots/household-merge-manual.png" width="150" alt="Choix par conflit"> | <img src="docs/assets/screenshots/household-merge-done.png" width="150" alt="Bilan de la fusion"> | <img src="docs/assets/screenshots/household-after-merge.png" width="150" alt="Armoire après fusion"> |

### Changer d'appareil

<img src="docs/assets/gifs/transfer.gif" alt="Transfert de l'ancien vers le nouvel appareil avec code à usage unique et code de confirmation" width="280" align="right">

Le transfert garantit que **vos données n'existent que sur un seul appareil**.

1. **Ancien appareil** : **Réglages › Transfert vers un nouvel appareil**, puis **Préparer le transfert**. Un **code à usage unique** s'affiche (par exemple `K7QM-2XPA-9RTE-WHCN`). Enregistrez le **fichier de transfert** (ou copiez-le).
2. Transmettez le fichier au nouvel appareil (câble, AirDrop, messagerie…), **jamais dans le même message que le code**.
3. **Nouvel appareil** : au premier lancement, touchez **Je suis le nouvel appareil**, ouvrez ou collez le fichier, saisissez le code à usage unique, puis **Importer**. Un **code de confirmation à 6 chiffres** s'affiche ; choisissez votre PIN ou mot de passe.
4. **Ancien appareil** : saisissez le code de confirmation et touchez **Confirmer**. L'ancien appareil est alors **entièrement effacé** et revient à l'écran de bienvenue.

Tant que le code de confirmation n'est pas saisi, rien n'est effacé ; **Annuler le transfert** est possible. Supprimez ensuite le fichier de transfert de vos messageries.

<br clear="right">

| Code à usage unique | Réception | Code de confirmation | Confirmation sur l'ancien | Ancien effacé | Nouvel appareil prêt |
|---|---|---|---|---|---|
| <img src="docs/assets/screenshots/transfer-secret.png" width="130" alt="Code à usage unique"> | <img src="docs/assets/screenshots/transfer-receive.png" width="130" alt="Import sur le nouvel appareil"> | <img src="docs/assets/screenshots/transfer-confirmation-code.png" width="130" alt="Code de confirmation"> | <img src="docs/assets/screenshots/transfer-confirm-old.png" width="130" alt="Saisie sur l'ancien appareil"> | <img src="docs/assets/screenshots/transfer-old-wiped.png" width="130" alt="Ancien appareil effacé"> | <img src="docs/assets/screenshots/transfer-new-ready.png" width="130" alt="Nouvel appareil prêt"> |

---

## Profil professionnel

| Liste des patients | Fiche patient | Suppression : 1re confirmation | 2e confirmation (étiquette) |
|---|---|---|---|
| <img src="docs/assets/screenshots/pro-patients-list.png" width="190" alt="Patients"> | <img src="docs/assets/screenshots/pro-patient.png" width="190" alt="Fiche patient"> | <img src="docs/assets/screenshots/pro-delete-1.png" width="190" alt="Première confirmation"> | <img src="docs/assets/screenshots/pro-delete-2.png" width="190" alt="Saisie de l'étiquette du patient"> |

Pour les médecins, pharmaciens, infirmiers… Le profil professionnel remplace l'armoire personnelle par une **liste de patients** (onglets *Patients*, *Carte*, *Réglages*).

- **Importer** le code `PPA1` d'un patient : nouveau patient (avec une étiquette de votre choix, jamais partagée) ou **mise à jour** d'un patient existant avec les stratégies de fusion.
- **Consulter et modifier** la copie de l'armoire et les traitements ; ajouter des **notes professionnelles** ; les **alertes** sont calculées sur la copie.
- **Envoyer une mise à jour** (`PPU1`) avec un message au patient.
- **Supprimer un patient** : deux confirmations, la seconde exige de **saisir l'étiquette du patient**. La fiche, la copie de l'armoire, les traitements et les photos sont supprimés et le coffre réécrit ; aucune trace ne subsiste dans l'application.

Vous restez responsable des données de vos patients (secret professionnel, RGPD) : protégez l'appareil par un mot de passe et ne le partagez pas.

---

## Sécurité et vie privée

| Domaine | En bref |
|---|---|
| Données | **100 % locales** : pas de compte, pas de serveur, pas de statistiques d'usage, pas de publicité, pas de traceur. |
| Chiffrement | Un seul coffre chiffré : **Argon2id** (19 Mio, t=2) puis **XChaCha20-Poly1305**, écritures atomiques. Sur le web, le coffre chiffré est stocké dans IndexedDB. |
| Verrouillage | PIN à 6 chiffres (pas de suite ni de chiffres identiques) ou mot de passe de 10 caractères minimum ; verrouillage automatique après inactivité ; délai croissant après 5 erreurs. |
| Secret oublié | Données **irrécupérables**, par conception. |
| Sauvegardes | Fichier chiffré à la demande ; export JSON en clair à la demande ; aucune sauvegarde cloud (`allowBackup=false` sur Android). |
| Partage | Codes `PPA1` anonymisés ; `PPA1`, `PPU1`, `PPH1` non chiffrés, à n'envoyer qu'au destinataire voulu ; transfert `PPT1` chiffré par un code à usage unique, ancien appareil effacé après confirmation. |
| Réseau | Uniquement, et après votre accord : la **carte** (OpenStreetMap, Overpass, Nominatim) la **photo officielle** d'une boîte espagnole (AEMPS CIMA) et la **recherche d'un code-barres inconnu** (compléments alimentaires, cosmétiques : Open Food Facts, France ; seul le numéro du code-barres est envoyé). Les applications de bureau vérifient les mises à jour sur GitHub Releases. Rien d'autre ne sort de l'appareil. |

Détails : [modèle de sécurité](docs/technical/security.md), [protocoles de partage](docs/technical/sharing-protocols.md). Pour signaler une vulnérabilité : [SECURITY.md](SECURITY.md).

---

## Conformité

- **Pas un dispositif médical** (règlement UE 2017/745) : PocketPharma organise et informe ; il ne diagnostique pas, ne calcule pas de dose pour une personne et renvoie vers un professionnel ou le 112. L'aide à l'automédication et les alertes de dose maximale font l'objet d'une [analyse de la destination](docs/compliance/mdr-intended-purpose.md) et demandent une revue réglementaire avant toute communication commerciale.
- **RGPD** : traitement local, minimisation, l'éditeur ne reçoit aucune donnée de santé ; export (art. 20) et effacement (art. 17) intégrés ; accord demandé avant la première recherche sur la carte. Voir [gdpr](docs/compliance/gdpr.md) et [ePrivacy et stores](docs/compliance/eprivacy-and-stores.md).
- **Accessibilité** (European Accessibility Act) : objectif WCAG 2.2 AA / EN 301 549, lien d'évitement, focus sur le titre à chaque page, annonces pour lecteurs d'écran. Voir [accessibility](docs/compliance/accessibility.md).
- **Cyber Resilience Act** (UE 2024/2847) : SBOM à chaque release, mises à jour signées, procédure de signalement. Voir [cra-and-security-process](docs/compliance/cra-and-security-process.md).

Ces documents sont des analyses d'ingénierie, pas des avis juridiques.

### Sources de données et licences

| Données | Licence |
|---|---|
| Belgique : SAM v2 (AFMPS, CBIP, INAMI, SPF Économie) | Licence de réutilisation SAM (2023) : acceptation par l'utilisateur, source, logos, version et date affichés, réutilisation non officielle |
| France : ANSM BDPM | Licence Ouverte (Etalab) |
| Espagne : AEMPS Nomenclátor | Réutilisation avec citation de la source |
| Compléments alimentaires et parapharmacie : Open Food Facts (catalogue embarqué) ; Open Food Facts / Open Products Facts / Open Beauty Facts (recherche en ligne optionnelle de produits inconnus) | ODbL 1.0, source « Open Food Facts (ODbL) » notée dans la fiche |
| Espagne : photos des boîtes AEMPS – CIMA | Réutilisation avec citation de la source (crédit affiché sous chaque photo) |
| Italie : AIFA | CC BY 4.0 |
| Carte : © contributeurs OpenStreetMap | ODbL |
| Leaflet | BSD-2-Clause |

Détails des licences et de leurs obligations : [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md) et [le catalogue](docs/technical/catalogue.md).

---

## Mises à jour

Les versions suivent le [versionnage sémantique](https://semver.org/lang/fr/) ; les changements sont décrits dans le [CHANGELOG](CHANGELOG.md).

1. Une version est **étiquetée** (tag `vX.Y.Z`).
2. GitHub Actions construit l'application web (GitHub Pages), les installeurs de bureau avec un **manifeste de mise à jour signé**, le paquet Android `.aab` (envoyé sur la piste interne de Google Play) et l'APK signé et l'application iOS (TestFlight).
3. Les applications de bureau installées **détectent la nouvelle version**, vérifient sa signature avec la clé publique embarquée, la téléchargent et l'installent au redémarrage (un bandeau propose **Redémarrer**).
4. Android et iOS se mettent à jour par leur store ; l'application web est republiée sur GitHub Pages à chaque version.

Le catalogue de médicaments est rafraîchi chaque mois à partir des données officielles.

---

## Développement

PocketPharma est écrit en **Rust** : le cœur métier `pp-core` (Rust pur, testé) et l'interface `pp-ui` (Leptos compilé en WebAssembly), hébergés par **Tauri 2** sur Android, iOS, Windows, macOS et Linux, et servis comme PWA.

```bash
rustup target add wasm32-unknown-unknown && cargo install trunk
cargo test -p pp-core              # domaine, cryptographie, i18n
cd crates/pp-ui && trunk serve     # version web
npm install && npm run tauri dev   # application de bureau
npm run tauri android dev          # Android
```

En build de débogage, `http://localhost:1420/?demo` (profil particulier) ou `?demo=pro` (profil professionnel) charge des données de démonstration fictives sur un stockage vide ; c'est ainsi que les captures de ce README ont été produites.

```mermaid
flowchart LR
  subgraph App
    UI["pp-ui (Leptos / wasm)"] --> CORE["pp-core (Rust pur)"]
    UI -- invoke --> HOST["src-tauri (hôte natif)"]
  end
  HOST --> VAULT[("coffre chiffré")]
  UI -. web .-> IDB[("IndexedDB")]
  UI -- "carte (opt-in)" --> OSM["OSM / Overpass / Nominatim"]
  CAT["tools/catalogue-builder"] --> UI
```

| Public | Documents |
|---|---|
| Utilisateurs | [Guide FR](docs/functional/guide-utilisateur.fr.md), [User guide EN](docs/functional/user-guide.en.md) |
| Développeurs | [Index technique](docs/README.md) : [architecture](docs/technical/architecture.md), [modèle de données](docs/technical/data-model.md), [build et release](docs/technical/build-and-release.md), [workflow Git](docs/technical/git-workflow.md) |
| Référence | [Spécification produit](docs/PRODUCT_SPEC.md), [CHANGELOG](CHANGELOG.md) |

Branches stables `1.0`, `1.1`… et `main`, commits `[TAG] scope: résumé` à la manière d'Odoo : voir [CONTRIBUTING](CONTRIBUTING.md).

---

## Licence

Propriétaire, tous droits réservés © 2026 BarracudApps. Le code source est **visible publiquement par transparence** (revue de sécurité, vérification de la confidentialité) : vous pouvez le lire et signaler des problèmes ou des vulnérabilités, mais toute autre utilisation (copie, modification, distribution…) exige une autorisation écrite préalable. Les composants et données tiers restent sous leur propre licence. Voir [LICENSE](LICENSE) et [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md).

---

## English summary

**PocketPharma** is a privacy-first medicine-cabinet organiser: inventory with GS1 DataMatrix scanning, per-person treatments with reminders, computed alerts (expiry, stock, maximum daily dose, duplicate ingredients, missed doses), a bounded self-medication information helper, a map of nearby care, and an address book of health professionals. Data is encrypted on the device (Argon2id + XChaCha20-Poly1305); there is no account, server, analytics or ads. Users can share an anonymised code with a professional, merge a household cabinet, transfer to a new device (the old one is wiped after confirmation), export their data and erase everything. A professional profile manages imported patient copies.

It is **not a medical device**: it does not diagnose or compute patient-specific doses; emergencies point to 112. Built with one Rust code base (`pp-core` + Leptos/WebAssembly UI in Tauri 2) for Android, iOS, Windows, macOS, Linux and as a PWA; seven languages (FR, NL, EN, DE, IT, PT, ES). Barcode catalogues: France, Spain, Italy. Documentation: [docs/README.md](docs/README.md). Licence: proprietary, all rights reserved.
