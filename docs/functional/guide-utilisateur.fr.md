# PocketPharma - Guide utilisateur

*English version: [user-guide.en.md](user-guide.en.md)*

PocketPharma vous aide à **organiser les médicaments que vous gardez à la maison** : ce qu'il y a dans l'armoire, quand prendre quoi, ce qui périme, et qui sont vos professionnels de santé. Tout reste **sur votre appareil**, chiffré. Il n'y a ni compte, ni serveur, ni publicité.

> **Important.** PocketPharma n'est pas un dispositif médical. Il ne pose pas de diagnostic, ne calcule pas de dose pour une personne et ne remplace ni votre médecin ni votre pharmacien. En cas d'urgence, appelez le **112**.

## Sommaire

1. [Premiers pas](#1-premiers-pas)
2. [Ajouter un médicament](#2-ajouter-un-médicament)
3. [Les membres du foyer](#3-les-membres-du-foyer)
4. [Ajouter un traitement](#4-ajouter-un-traitement)
5. [Les prises du jour et les rappels](#5-les-prises-du-jour-et-les-rappels)
6. [Les alertes](#6-les-alertes)
7. [L'aide à l'automédication](#7-laide-à-lautomédication)
8. [La carte](#8-la-carte)
9. [Mes professionnels](#9-mes-professionnels)
10. [Partager avec un professionnel](#10-partager-avec-un-professionnel)
11. [Recevoir une mise à jour d'un professionnel](#11-recevoir-une-mise-à-jour-dun-professionnel)
12. [Partage au sein du foyer et fusion](#12-partage-au-sein-du-foyer-et-fusion)
13. [Changer d'appareil](#13-changer-dappareil)
14. [Sauvegarde et export](#14-sauvegarde-et-export)
15. [Tout effacer](#15-tout-effacer)
16. [Profil professionnel](#16-profil-professionnel)
17. [Réglages](#17-réglages)
18. [FAQ](#18-faq)

---

## 1. Premiers pas

![Premier lancement](../assets/screenshots/onboarding.png)

Au premier lancement :

1. **Langue.** Elle est détectée automatiquement (français, néerlandais, anglais, allemand, italien, portugais, espagnol) et modifiable à tout moment dans les réglages.
2. **Avertissement.** Lisez et acceptez : PocketPharma est un outil d'organisation et d'information, pas un dispositif médical.
3. **Choix du profil.** Ce choix est **définitif et exclusif** :
   - **Personnel** : votre pharmacie, vos traitements, votre foyer.
   - **Professionnel de santé** (médecin, pharmacien, infirmier...) : une liste de patients importés depuis leurs codes. Voir [section 16](#16-profil-professionnel).
4. **Verrouillage.** Choisissez :
   - un **code PIN à 6 chiffres** (pas de suite comme 123456, pas de chiffres identiques) ;
   - ou un **mot de passe** d'au moins 10 caractères (recommandé : une phrase) ;
   - ou aucun verrou. Vos données restent chiffrées, mais sans secret elles sont protégées de façon très limitée.
5. **Pays.** Il sert à choisir le catalogue de médicaments et la carte.

**Le PIN ne peut pas être récupéré.** Si vous l'oubliez, vos données sont perdues, par conception : personne, pas même nous, ne peut les lire. Faites des [sauvegardes](#14-sauvegarde-et-export).

Après 5 mauvais essais, un délai d'attente s'applique et s'allonge (30 secondes, puis 5 minutes, puis 15 minutes). L'application se **verrouille automatiquement** après une période d'inactivité (5 minutes par défaut).

## 2. Ajouter un médicament

![Tableau de bord](../assets/screenshots/dashboard.png)

![Ma pharmacie](../assets/screenshots/pharmacy.png)

Dans **Pharmacie**, appuyez sur **Ajouter**. Quatre façons de faire, de la plus rapide à la plus manuelle :

### Scanner (code-barres, QR, DataMatrix)

![Scan](../assets/screenshots/scan.png)

Visez la boîte. Pour les boîtes européennes avec un **DataMatrix** (la plupart des médicaments sur prescription), l'application remplit automatiquement le code produit (GTIN), la **date de péremption**, le **numéro de lot** et le **numéro de série**. Si le produit est connu (catalogue ou scan précédent), le nom, la substance active, le dosage et la forme sont aussi remplis. Vérifiez toujours avec la boîte.

### Photos

Photographiez le **recto** et le **verso**. Les photos sont stockées (chiffrées) avec la fiche et l'application cherche aussi un code-barres dedans.

Pour les boîtes espagnoles (code-barres 847000...), vous pouvez récupérer en option la **photo officielle de la boîte** publiée par l'AEMPS (CIMA). Une fenêtre d'accord apparaît la première fois ; seuls le code national à 6 chiffres du produit et votre adresse IP sont envoyés à cima.aemps.es. Vous pouvez retirer votre accord dans Réglages > Services en ligne. Sans accord, une illustration intégrée de la forme galénique s'affiche.

Quand un code-barres scanné n'est dans aucun catalogue (un complément alimentaire, par exemple), l'application peut en option chercher le nom du produit sur **Open Food Facts** (association à but non lucratif, serveurs en France ; aussi Open Products Facts et Open Beauty Facts). Une fenêtre d'accord apparaît la première fois ; seuls le numéro du code-barres et votre adresse IP sont envoyés. Le nom, la marque et la quantité pré-remplissent la fiche, avec la mention « Open Food Facts (ODbL) » dans les notes. Vous pouvez retirer votre accord dans Réglages > Services en ligne.

### Recherche dans le catalogue

Tapez quelques lettres du nom ou de la substance. Le catalogue officiel fourni avec l'application propose les produits correspondants.

### Saisie manuelle

![Fiche médicament](../assets/screenshots/item-edit.png)

Remplissez la fiche : nom, substance(s) active(s), dosage, forme, quantité restante, péremption, lot, emplacement (salle de bain, frigo...), notes, **seuil de stock bas**, **maximum d'unités par 24 h**, indicateur « sur ordonnance ».

Conseils :
- Renseignez le **dosage en mg** quand il est connu : il sert à la vérification de la dose maximale par substance.
- Un produit saisi avec un code-barres est **mémorisé** : la prochaine fois, un simple scan suffit.

## 3. Les membres du foyer

Dans **Foyer** (ou depuis un traitement), ajoutez les personnes qui prennent des médicaments : « Moi », « Emma », « Papa »... Indiquez la **date de naissance** (utilisée pour l'âge dans l'aide à l'automédication et les alertes) et le **poids** (à titre informatif seulement). Supprimer une personne supprime aussi ses traitements et son historique.

## 4. Ajouter un traitement

![Ajout rapide d'un traitement](../assets/screenshots/regimen.png)

Un traitement associe : un **médicament** (de votre pharmacie, ou texte libre), une **personne**, une **dose**, une **fréquence**, des **dates** de début et de fin, des instructions et le prescripteur.

Fréquences possibles :

| Type | Exemple |
|---|---|
| N fois par jour (heures proposées par défaut) | 3 fois par jour : 08:00, 13:00, 20:00 |
| Heures précises | 07:30 et 19:30 |
| Jours de la semaine | lundi et jeudi à 09:00 |
| Toutes les N heures | toutes les 8 heures à partir de 06:00 |
| Si besoin | au moins 6 h entre deux prises, 4 prises maximum par 24 h |

**Exemples d'ajout rapide**

- « **1 comprimé 3 fois par jour pendant 5 jours pour Emma** » : choisissez le médicament, la personne *Emma*, dose *1*, fréquence *3 fois par jour*, durée *5 jours*. Les prises seront à 08:00, 13:00 et 20:00 ; vous pouvez modifier les heures.
- « **2 gélules le matin et le soir, sans date de fin** » : dose *2*, *2 fois par jour*, pas de date de fin.
- « **Paracétamol si besoin, 6 h minimum entre deux prises, 4 par jour maximum** » : fréquence *si besoin*. L'application vous dit quand la prochaine prise est possible.

Quand une prise est marquée *prise*, le **stock** du médicament diminue.

## 5. Les prises du jour et les rappels

Le **tableau de bord** liste les doses du jour, par heure et par personne. Pour chacune :

- **Prise** : enregistre la prise et diminue le stock ;
- **Passée** : vous ne la prendrez pas ;
- **Annuler** : revient en arrière (le stock est rétabli).

**Rappels.** Des notifications du système vous préviennent à l'heure prévue. Sur mobile, elles sont programmées pour les **48 prochaines heures** (elles sonnent même si l'application est fermée). Sur ordinateur et sur le web, elles fonctionnent **tant que l'application est ouverte**. Autorisez les notifications quand le système le demande. Sur Android récent, une autorisation « alarmes et rappels » peut améliorer la ponctualité.

Une dose non confirmée 2 heures après l'heure prévue devient une alerte « dose manquée ».

## 6. Les alertes

Les alertes sont **calculées en direct** à partir de vos données. Elles sont une information, jamais un blocage. Vous pouvez en ignorer une ; elle revient si la situation change.

| Alerte | Quand | Ce qu'il faut faire |
|---|---|---|
| **Périmé** | La date de péremption est dépassée | Ne pas utiliser ; rapporter en pharmacie |
| **Bientôt périmé** | Péremption dans moins de 30 jours (réglable) | Utiliser ou remplacer |
| **Stock bas / épuisé** | La quantité atteint le seuil que vous avez fixé, ou 0 | Racheter |
| **Dose maximale dépassée** | Plus d'unités en 24 h que le maximum fixé pour ce produit, ou plus de mg d'une même substance (tous noms commerciaux confondus, adulte) que le maximum de la notice | Arrêter et demander conseil à un pharmacien ou médecin. Vérifiez la notice |
| **Même substance deux fois** | Deux traitements en cours pour la même personne contiennent la même substance (par ex. deux marques de paracétamol) | Vérifier avec un pharmacien |
| **Dose manquée** | Une prise prévue n'est pas confirmée depuis plus de 2 heures | Voir la notice avant de rattraper : ne doublez pas sans avis |
| **Traitement sans stock** | Le produit d'un traitement en cours est épuisé ou en a pour moins de 3 jours | Racheter à temps |

Les alertes de dose maximale dépendent du dosage et des prises que vous avez saisis : elles ne remplacent pas la notice.

## 7. L'aide à l'automédication

![Aide à l'automédication](../assets/screenshots/symptoms.png)

Choisissez ou tapez un ou plusieurs **symptômes** (mal de tête, fièvre, toux sèche, brûlures d'estomac...). L'aide indique les **substances que les notices publiques de médicaments sans ordonnance mentionnent** pour ce symptôme. Elle :

- tient compte de **l'âge** de la personne et des **situations** déclarées (grossesse, maladie du foie ou des reins, anticoagulants, asthme...) et vous dit pourquoi une substance est déconseillée ;
- affiche les avertissements de la notice et la **dose maximale adulte par jour** ;
- indique avec un badge « **dans votre pharmacie** » si vous avez déjà un produit contenant la substance (non périmé, en quantité) ;
- liste les **signes d'alerte** pour lesquels il faut consulter.

**Urgences.** Douleur thoracique, difficulté à respirer, signes d'AVC, allergie sévère : l'application n'affiche que **« Appelez le 112 »**, sans autre suggestion.

**Limites.** C'est de l'information générale, pas un diagnostic ni une prescription. Elle ne calcule pas de dose pour vous (ni selon le poids), ne connaît pas vos autres traitements non saisis, et la liste de substances est volontairement courte. **Demandez toujours conseil à votre pharmacien ou médecin**, surtout pour un enfant, pendant une grossesse, en cas de maladie chronique ou si les symptômes durent plus de quelques jours.

## 8. La carte

![Carte](../assets/screenshots/map.png)

Hôpitaux, pharmacies, cliniques, médecins et dentistes **autour de vous ou d'une adresse**, avec boutons **Appeler** et **Itinéraire**. Une liste des résultats accompagne la carte.

La carte et la photo officielle de boîte (voir « Photos ») sont les seules fonctions qui utilisent Internet. La carte interroge OpenStreetMap (fonds de carte), Overpass (lieux) et Nominatim (recherche d'adresse) avec votre position approximative ou l'adresse tapée. **Votre accord est demandé avant la première recherche** et peut être retiré dans les réglages. Ces services reçoivent votre adresse IP.

## 9. Mes professionnels

![Mes professionnels](../assets/screenshots/contacts.png)

Gardez vos contacts : médecin généraliste, radiologue, psychiatre, pharmacien... Nom, spécialité, téléphone, e-mail, adresse, notes, favori. Un appui pour **appeler** ou **écrire**.

## 10. Partager avec un professionnel

![Partager](../assets/screenshots/share.png)

À la demande, vous créez un **code anonymisé** `PPA1.…` à envoyer à votre médecin ou pharmacien :

1. Ouvrez **Partager**, choisissez *avec un professionnel*, et si vous voulez inclure vos traitements en cours.
2. L'application affiche ce que contient le code : le contenu de la pharmacie sans nom, sans notes, sans emplacement, **sans numéros de série ni photos** ; les personnes deviennent « A », « B » avec leur âge.
3. Envoyez par **SMS**, **e-mail**, **QR code** (à montrer ou à scanner) ou **copier-coller**.

Attention : le code **n'est pas chiffré**. Il ne contient pas votre nom, mais il reste une donnée de santé (âge, médicaments, lots). Envoyez-le uniquement à la personne voulue. Un code trop long pour un SMS se partage par e-mail.

## 11. Recevoir une mise à jour d'un professionnel

Votre médecin peut vous renvoyer un code `PPU1.…` (pharmacie corrigée, traitements proposés, message). Collez-le ou scannez-le (le code peut être au milieu d'un message : il est retrouvé automatiquement). L'application montre les changements :

- les produits sont **fusionnés** dans votre pharmacie (voir section suivante) ;
- les **traitements proposés** sont attribués à la personne du foyer que vous choisissez.

Si l'application répond « code corrompu », la copie est incomplète : redemandez le code.

## 12. Partage au sein du foyer et fusion

Pour partager la pharmacie avec votre conjoint ou votre famille, créez un code `PPH1.…`. Il contient la pharmacie **avec notes, emplacements et numéros de série** (sans les photos) : n'envoyez-le qu'à un proche. Côté réception, l'application compare les produits (même fiche, même code-barres et lot, ou même nom, dosage et péremption) puis propose une **stratégie de fusion** :

| Stratégie | Effet en cas de différence |
|---|---|
| **Garder l'existant** | Votre version est conservée |
| **Écraser** | La version reçue remplace la vôtre (vos photos restent si la version reçue n'en a pas) |
| **Décider un par un** | Pour chaque conflit, vous choisissez *la mienne* ou *celle reçue* |

Les produits nouveaux sont toujours ajoutés ; les identiques ne changent pas. Un résumé indique les produits ajoutés, mis à jour, gardés et inchangés.

## 13. Changer d'appareil

Le transfert garantit que **vos données n'existent que sur un seul appareil**.

1. Sur **l'ancien** appareil : *Transférer vers un nouvel appareil*. L'application crée un **fichier chiffré** `PPT1.…` et affiche un **code à usage unique** (par exemple `K7QM-2XPA-9RTE-WHCN`). Notez-le.
2. Transmettez le fichier au nouvel appareil (câble, AirDrop, messagerie...). Ne transmettez **pas** le code dans le même message.
3. Sur le **nouvel** appareil : *Recevoir un transfert*, ouvrez le fichier, saisissez le code. Un **code de confirmation à 6 chiffres** s'affiche.
4. Sur l'**ancien** appareil, saisissez ce code de confirmation. L'ancien appareil est alors **entièrement effacé**.

Tant que le code de confirmation n'est pas saisi, rien n'est effacé. Supprimez ensuite le fichier de transfert de vos messageries.

## 14. Sauvegarde et export

- **Sauvegarde chiffrée** : un fichier que vous pouvez restaurer plus tard, protégé par un secret. Sans ce secret, il est illisible.
- **Export lisible (JSON)** : toutes vos données en clair (droit à la portabilité, RGPD art. 20). Ce fichier n'est **pas protégé** : conservez-le avec soin.

Il n'y a pas de sauvegarde automatique dans le cloud (Android : `allowBackup` désactivé). **Les sauvegardes sont de votre responsabilité.**

## 15. Tout effacer

*Réglages > Tout effacer* supprime immédiatement toutes vos données de l'appareil (RGPD art. 17), après **deux confirmations**. C'est irréversible.

## 16. Profil professionnel

![Patients](../assets/screenshots/pro-patients.png)

Le profil professionnel est destiné aux médecins, pharmaciens, infirmiers... Il gère une **liste de patients**.

- **Importer** : collez ou scannez le code `PPA1.…` d'un patient. Soit un **nouveau patient** (vous tapez un libellé, par exemple « M. D., 1958 » : le code ne contient aucun nom), soit la **mise à jour d'un patient existant** avec les stratégies de fusion.
- **Consulter et modifier** la copie de la pharmacie du patient et ses traitements ; les **alertes** sont calculées sur cette copie.
- **Envoyer une mise à jour** : créez un code `PPU1.…` (avec votre nom et un message) à renvoyer au patient.
- **Supprimer un patient** : **deux confirmations**, la seconde exige de **saisir le libellé du patient**. La fiche, la copie de pharmacie, les traitements et les photos sont supprimés et le coffre réécrit : **aucune trace ne subsiste** dans l'application.

Vous êtes responsable des données de vos patients (secret professionnel, RGPD) : verrouillez l'appareil avec un mot de passe, et ne partagez pas l'appareil.

## 17. Réglages

![Réglages](../assets/screenshots/settings.png)

Langue ; thème (système, clair, sombre) ; verrou (PIN, mot de passe) et verrouillage automatique ; délai d'alerte de péremption ; notifications ; pays ; accord pour la carte ; sauvegarde, export, transfert ; tout effacer ; à propos (version, sources de données et licences).

## 18. FAQ

**J'ai oublié mon PIN.** Vos données ne peuvent pas être récupérées, par conception : elles sont chiffrées avec un secret que nous ne connaissons pas. Restaurez une sauvegarde si vous en avez une, sinon réinitialisez l'application.

**Pourquoi pas de cloud ni de compte ?** Vos données de santé sont sensibles. En ne les envoyant nulle part, personne ne peut les perdre, les vendre ou se les faire voler sur un serveur. Le compromis : sauvegardes et transferts sont à votre charge.

**Pour quels pays les codes-barres sont-ils reconnus ?** Le catalogue embarqué couvre **la Belgique** (base SAM, code CNK ou DataMatrix ; acceptez une fois la licence SAM dans les Réglages ou à l'ajout d'un médicament), **la France, l'Espagne et l'Italie**, ainsi que près de 17 000 **compléments alimentaires et produits de parapharmacie** vendus en Europe (Open Food Facts). Si un code reste inconnu, l'application peut, avec votre accord, le chercher en ligne sur Open Food Facts : seul le numéro du code-barres est envoyé. Pour les autres pays (dont les Pays-Bas, l'Allemagne, le Portugal, le Luxembourg), le scan DataMatrix remplit tout de même code, péremption, lot et série ; le nom et le dosage viennent de **vos saisies précédentes** (produits mémorisés) ou de la **saisie manuelle**.

**Le scan ne reconnaît rien.** Essayez avec plus de lumière, ou saisissez le code. Un code non reconnu peut toujours être ajouté à la main.

**Mes rappels ne sonnent pas.** Vérifiez l'autorisation de notifications, l'économie de batterie et l'autorisation d'alarmes exactes. Sur ordinateur et web, l'application doit être ouverte.

**Le code de partage dit « corrompu ».** Il a été coupé en route. Copiez-le en entier ou envoyez-le par e-mail.

**Puis-je utiliser l'application sur deux appareils ?** Non : un transfert déplace les données. Un partage de foyer envoie une copie fusionnée à l'autre personne.

**Est-ce un dispositif médical ?** Non. Voir l'avertissement en tête de ce guide.

**Où signaler un problème de sécurité ?** Voir `SECURITY.md` dans le dépôt.
