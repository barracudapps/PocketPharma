<div align="center">

# PocketPharma

**Votre armoire à pharmacie, rangée, rappelée, privée.**

[![CI](https://github.com/barracudapps/PocketPharma/actions/workflows/ci.yml/badge.svg)](https://github.com/barracudapps/PocketPharma/actions/workflows/ci.yml)
![Plateformes](https://img.shields.io/badge/plateformes-Android%20%7C%20iOS%20%7C%20Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Web-2f7d6d)
![Langues](https://img.shields.io/badge/langues-FR%20NL%20EN%20DE%20IT%20PT%20ES-blue)
![Rust](https://img.shields.io/badge/Rust-Tauri%202%20%2B%20Leptos-orange)
![Données](https://img.shields.io/badge/donn%C3%A9es-100%25%20locales-brightgreen)

<img src="docs/assets/demo.gif" alt="Démonstration de PocketPharma" width="320">

</div>

PocketPharma aide à **organiser les médicaments gardés à la maison** : ce qu'il y a dans l'armoire, quand prendre quoi, ce qui périme, qui contacter. Aucun compte, aucun serveur, aucune publicité : tout reste **chiffré sur l'appareil**.

## Aperçu

| | | |
|---|---|---|
| ![Premier lancement](docs/assets/screenshots/onboarding.png) | ![Tableau de bord](docs/assets/screenshots/dashboard.png) | ![Pharmacie](docs/assets/screenshots/pharmacy.png) |
| Premier lancement | Tableau de bord | Pharmacie |
| ![Fiche](docs/assets/screenshots/item-edit.png) | ![Catalogue officiel](docs/assets/screenshots/scan.png) | ![Traitement](docs/assets/screenshots/regimen.png) |
| Fiche médicament | Catalogue officiel | Traitement |
| ![Symptômes](docs/assets/screenshots/symptoms.png) | ![Carte](docs/assets/screenshots/map.png) | ![Contacts](docs/assets/screenshots/contacts.png) |
| Automédication | Carte | Mes professionnels |
| ![Partage](docs/assets/screenshots/share.png) | ![Patients](docs/assets/screenshots/pro-patients.png) | ![Réglages](docs/assets/screenshots/settings.png) |
| Partage | Profil professionnel | Réglages |

## Fonctionnalités

**Pharmacie**
- Fiches : nom, substances, dosage, forme, quantité, péremption, lot, code-barres, emplacement, seuil de stock, photos recto/verso.
- Saisie rapide : scan code-barres / QR / **DataMatrix GS1** (GTIN, péremption, lot, série), catalogues officiels (FR, ES, IT), produits mémorisés, saisie manuelle.
- Images des fiches : vos photos recto/verso, **photo officielle de la boîte** publiée par l'agence espagnole du médicament (AEMPS – CIMA, sur demande et avec consentement), sinon une **illustration de la forme** (comprimé, sirop, spray, tube…) sans aucun accès réseau.

**Traitements & rappels**
- Foyer (« Moi », « Emma »...), ajout rapide : N fois par jour, heures précises, jours de la semaine, toutes les N heures, si besoin.
- Prises du jour (prise / passée / annuler, stock décrémenté) et notifications.

**Alertes** (calculées en direct) : périmé, bientôt périmé, stock bas, dose maximale dépassée (par produit ou par substance), même substance en double, dose manquée, traitement sans stock.

**Automédication encadrée** : symptômes vers substances citées par les notices publiques, filtrées par âge et situation, avertissements, signes d'alerte, urgences vers le **112**.

**Carte** : pharmacies, hôpitaux, médecins, dentistes ; appeler / itinéraire (après consentement).

**Pros de santé** : carnet de contacts ; profil professionnel avec liste de patients.

**Partage & fusion** : code anonymisé `PPA1` (SMS, e-mail, QR), retour `PPU1`, foyer `PPH1` avec fusion (garder / écraser / au cas par cas).

**Transfert** : fichier chiffré `PPT1`, code à usage unique, effacement de l'ancien appareil après confirmation.

**Sécurité & vie privée** : Argon2id + XChaCha20-Poly1305, PIN 6 chiffres ou mot de passe, verrouillage auto, pas de cloud, `allowBackup=false`, export JSON, effacement total.

## Ce que PocketPharma n'est pas

PocketPharma est un outil d'**organisation et d'information**. **Ce n'est pas un dispositif médical** (règlement UE 2017/745) : il ne pose pas de diagnostic, ne calcule pas de dose pour une personne et ne remplace pas un médecin ou un pharmacien. En cas d'urgence : **112**. Voir [l'analyse](docs/compliance/mdr-intended-purpose.md).

## Plateformes

| Plateforme | Distribution |
|---|---|
| Android | Google Play (AAB) |
| iOS | App Store |
| Windows, macOS, Linux | Installeurs GitHub Releases, mise à jour automatique signée |
| Web | PWA installable (GitHub Pages) |

## Démarrage rapide (développeurs)

```bash
rustup target add wasm32-unknown-unknown && cargo install trunk
cargo test -p pp-core              # domaine, crypto, i18n
cd crates/pp-ui && trunk serve     # version web
npm install && npm run tauri dev   # application de bureau
npm run tauri android dev          # Android
```

Détails : [build et release](docs/technical/build-and-release.md).

## Architecture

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

Le même cœur `pp-core` tourne en WebAssembly dans l'interface et en natif dans les tests. Détails : [architecture](docs/technical/architecture.md).

## Documentation

| Public | Documents |
|---|---|
| Utilisateurs | [Guide FR](docs/functional/guide-utilisateur.fr.md), [Guide EN](docs/functional/user-guide.en.md) |
| Développeurs | [Index technique](docs/README.md) : [modèle de données](docs/technical/data-model.md), [sécurité](docs/technical/security.md), [protocoles de partage](docs/technical/sharing-protocols.md), [workflow Git](docs/technical/git-workflow.md) |
| Conformité | [RGPD](docs/compliance/gdpr.md), [MDR](docs/compliance/mdr-intended-purpose.md), [accessibilité](docs/compliance/accessibility.md), [CRA](docs/compliance/cra-and-security-process.md), [stores](docs/compliance/eprivacy-and-stores.md) |
| Référence | [Spécification produit](docs/PRODUCT_SPEC.md), [CHANGELOG](CHANGELOG.md) |

## Sources de données et licences

| Données | Licence |
|---|---|
| France : ANSM BDPM | Licence Ouverte (Etalab) |
| Espagne : AEMPS Nomenclátor | Réutilisation avec citation de la source |
| Espagne : photos des boîtes AEMPS – CIMA | Réutilisation avec citation de la source (crédit affiché sous chaque photo) |
| Italie : AIFA | CC BY 4.0 |
| Carte : © contributeurs OpenStreetMap | ODbL |
| Leaflet | BSD-2-Clause |

La Belgique (SAM v2) n'est pas incluse : conditions de réutilisation en attente de confirmation. Voir [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.md) et [le catalogue](docs/technical/catalogue.md).

## Conformité (résumé)

- **RGPD** : traitement local, l'éditeur ne reçoit aucune donnée de santé ; effacement et export intégrés.
- **MDR** : positionné hors dispositif médical ; l'aide à l'automédication et les alertes de dose maximale demandent une **revue réglementaire** avant toute communication commerciale.
- **Accessibilité** : WCAG 2.2 AA / EN 301 549.
- **CRA** (UE 2024/2847) : SBOM par release, mises à jour signées, [SECURITY.md](SECURITY.md).

## Contribuer

Branches stables `1.0`, `1.1`... et `main`, commits `[TAG] scope: résumé` à la manière d'Odoo : voir [CONTRIBUTING](CONTRIBUTING.md). Vulnérabilités : [SECURITY](SECURITY.md).

## Licence

Propriétaire, tous droits réservés © 2026 BarracudApps. Code source visible publiquement par transparence, sans licence d’utilisation. Voir [LICENSE](LICENSE).

---

## English summary

**PocketPharma** is a privacy-first medicine-cabinet organiser: inventory with GS1 DataMatrix scanning, per-person treatments with reminders, computed alerts (expiry, stock, maximum daily dose, duplicate ingredients, missed doses), a bounded self-medication information helper, a map of nearby care, and an address book of health professionals. Data is encrypted on the device (Argon2id + XChaCha20-Poly1305); there is no account, server, analytics or ads. Users can share an anonymised code with a professional, merge a household cabinet, transfer to a new device (the old one is wiped after confirmation), export their data and erase everything. A professional profile manages imported patient copies.

It is **not a medical device**: it does not diagnose or compute patient-specific doses; emergencies point to 112. Built with one Rust code base (`pp-core` + Leptos/WebAssembly UI in Tauri 2) for Android, iOS, Windows, macOS, Linux and as a PWA; seven languages (FR, NL, EN, DE, IT, PT, ES). Barcode catalogues: France, Spain, Italy. Documentation: [docs/README.md](docs/README.md). Licence: proprietary, all rights reserved.
