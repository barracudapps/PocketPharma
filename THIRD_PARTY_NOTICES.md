# Third-party notices

PocketPharma includes or uses the data and software below. A complete, machine-readable list of dependencies (SBOM) is attached to each release. Verify licence texts and exact versions in `Cargo.lock` and `package-lock.json` before each release.

## Data

| Data | Provider | Licence | Required attribution |
|---|---|---|---|
| French medicines (BDPM) | ANSM, Base de donnees publique des medicaments | Licence Ouverte / Open Licence (Etalab 1.0) | Source: ANSM - Base de donnees publique des medicaments; date of the extraction shown in the app (about screen) |
| Spanish medicines (Nomenclator de prescripcion) | AEMPS, Agencia Espanola de Medicamentos y Productos Sanitarios | Reuse authorised with citation of the source (AEMPS legal notice, https://www.aemps.gob.es/aviso-legal/) | Source: AEMPS - Nomenclator de prescripcion / CIMA, with the data date |
| Spanish official pack photos (CIMA) | AEMPS, Agencia Espanola de Medicamentos y Productos Sanitarios | Reuse authorised with citation of the source (AEMPS legal notice, https://www.aemps.gob.es/aviso-legal/) | "Photo: AEMPS – CIMA" shown under each downloaded photo |
| Italian medicines (confezioni.csv) | AIFA, Agenzia Italiana del Farmaco | CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/) | Source: AIFA open data; indicate that the data was transformed (filtered, normalised, compressed) |
| Map data and tiles, points of interest, geocoding | OpenStreetMap contributors via OpenStreetMap Foundation tile servers, Overpass API, Nominatim | Open Database Licence (ODbL) 1.0 for the data; tiles under the OSM tile usage policy | (c) OpenStreetMap contributors, shown on the map |
| Self-medication knowledge base | Curated by the project from public patient leaflets and product information (EMA, FAMHP/AFMPS, ANSM, BCFI/CBIP) | Project content, general information only | Sources named in `crates/pp-core/data/kb.json` |

Belgian SAM v2 data is **not** included: reuse terms are pending confirmation with FAMHP/Smals.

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
| Catalogue builder only: `ureq`, `zip`, `quick-xml`, `encoding_rs` | MIT or Apache-2.0 (`encoding_rs`: (Apache-2.0 OR MIT) AND BSD-3-Clause) |

All other transitive dependencies are listed in the SBOM with their licences. The project is proprietary (see [LICENSE](LICENSE)); only permissive or weak-copyleft dependencies are accepted, and any copyleft dependency must be reviewed before it is added.
