# Third-party notices

PocketPharma includes or uses the data and software below. A complete, machine-readable list of dependencies (SBOM) is attached to each release. Verify licence texts and exact versions in `Cargo.lock` and `package-lock.json` before each release.

## Data

| Data | Provider | Licence | Required attribution |
|---|---|---|---|
| French medicines (BDPM) | ANSM, Base de donnees publique des medicaments | Licence Ouverte / Open Licence (Etalab 1.0) | Source: ANSM - Base de donnees publique des medicaments; date of the extraction shown in the app (about screen) |
| Spanish medicines (Nomenclator de prescripcion) | AEMPS, Agencia Espanola de Medicamentos y Productos Sanitarios | Reuse authorised with citation of the source (AEMPS legal notice, https://www.aemps.gob.es/aviso-legal/) | Source: AEMPS - Nomenclator de prescripcion / CIMA, with the data date |
| Spanish official pack photos (CIMA) | AEMPS, Agencia Espanola de Medicamentos y Productos Sanitarios | Reuse authorised with citation of the source (AEMPS legal notice, https://www.aemps.gob.es/aviso-legal/) | "Photo: AEMPS – CIMA" shown under each downloaded photo |
| French supply status (BDPM `CIS_CIP_Dispo_Spec`) | ANSM, Base de donnees publique des medicaments | Licence Ouverte / Open Licence (Etalab 1.0) | "Source: ANSM – BDPM, data of <date>" on the medicine sheet, with the link to the ANSM page; no endorsement suggested |
| Spanish supply problems (CIMA REST `psuministro`) | AEMPS | Reuse authorised with citation of the source and date (AEMPS legal notice, https://www.aemps.gob.es/avisoLegal/) | "Source: AEMPS – CIMA, data of <date>" on the medicine sheet; agency note shown as published |
| Belgian supply problems (SAM v2 `SupplyProblem`) | AFMPS/FAMHP and the other SAM managers | SAM reuse licence of 8 June 2023 (see the SAM row) | "Source: AFMPS – SAM v2, data of <date>" on the sheet, next to the SAM attribution; reason shown untranslated |
| Product names of unknown barcodes (optional online look-up) | Open Food Facts / Open Products Facts / Open Beauty Facts (non-profit association, servers in France) | Open Database Licence (ODbL) 1.0 for the database; individual contents under DbCL 1.0 | "Source: Open Food Facts (ODbL)" stored in the item's notes and shown under the form where the name was pre-filled. Only the barcode number is sent, after consent |
| Belgian medicines (SAM v2, Source Authentique des Médicaments) | AFMPS/FAMHP, CBIP/BCFI, INAMI/RIZIV and FPS Economy (managers), published through the eHealth platform | SAM reuse licence of 8 June 2023 (https://www.inami.fgov.be/SiteCollectionDocuments/accord_licence_reutilisation_software_20230608.docx): free reuse, commercial use allowed | Source: AFMPS/FAMHP – SAM v2 (export id and date in the catalogue header); logos of the managers; last update date; "unofficial reuse, not approved by the licensor"; own translations flagged as unofficial |
| Italian medicines (confezioni.csv) | AIFA, Agenzia Italiana del Farmaco | CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/) | Source: AIFA open data; indicate that the data was transformed (filtered, normalised, compressed) |
| Supplements and parapharmacy catalogue (`supp.tsv.z`) | Open Food Facts association, https://world.openfoodfacts.org (CSV export) | Open Database Licence (ODbL) 1.0 for the database; individual contents under the Database Contents Licence | (c) Open Food Facts contributors, shown in Settings > Sources. The derived catalogue (`crates/pp-ui/assets/catalogue/supp.tsv.z`) is a derived database and stays under ODbL 1.0 (attribution, share-alike) |
| Map data and tiles, points of interest, geocoding | OpenStreetMap contributors via OpenStreetMap Foundation tile servers, Overpass API, Nominatim | Open Database Licence (ODbL) 1.0 for the data; tiles under the OSM tile usage policy | (c) OpenStreetMap contributors, shown on the map |
| Self-medication knowledge base | Curated by the project from public patient leaflets and product information (EMA, FAMHP/AFMPS, ANSM, BCFI/CBIP) | Project content, general information only | Sources named in `crates/pp-core/data/kb.json` |

## Illustrations

The illustrations in `crates/pp-ui/assets/art/` (empty states, onboarding, dosage forms) and the Play Store header were generated with Midjourney on the owner's paid plan (Pro). Midjourney's terms give paid subscribers ownership of the images they generate, commercial use included; the owner confirmed commercial use on 2026-12-26. Prompts and choices: `docs/assets/illustrations/PROMPTS.md`. No real person, brand or logo is depicted.

Belgian medicines come from SAM v2 (see the Data table): the licence requires the source and SAM v2 version, the logos of the managers (AFMPS/FAMHP, CBIP/BCFI, INAMI/RIZIV, FPS Economy), the date of the last update and a notice that the reuse is not official and not approved by the licensor to be shown by the app, and the licence to be imposed on its users.

The catalogues are produced by `tools/catalogue-builder` and carry source, licence and generation date in their header and in `index.json`.

## Software

| Component | Licence |
|---|---|
| Leaflet (map library) | BSD-2-Clause, (c) Vladimir Agafonkin and contributors |
| Tauri 2 and its plugins | MIT or Apache-2.0 |
| Leptos | MIT |
| RustCrypto crates (`argon2`, `chacha20poly1305`, `sha2`, `zeroize`) | MIT or Apache-2.0 |
| `serde`, `serde_json`, `chrono`, `uuid`, `getrandom`, `base64`, `thiserror` | MIT or Apache-2.0 |
| `miniz_oxide` | MIT, Zlib or Apache-2.0 |
| `qrcode` | MIT or Apache-2.0 |
| `unicode-normalization` | MIT or Apache-2.0 |
| Catalogue builder only: `ureq`, `zip`, `quick-xml`, `encoding_rs`, `flate2` | MIT or Apache-2.0 (`encoding_rs`: (Apache-2.0 OR MIT) AND BSD-3-Clause) |

All other transitive dependencies are listed in the SBOM with their licences. The project is proprietary (see [LICENSE](LICENSE)); only permissive or weak-copyleft dependencies are accepted, and any copyleft dependency must be reviewed before it is added.
