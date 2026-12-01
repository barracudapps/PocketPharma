# Medicine catalogue and barcodes

Sources: `crates/pp-core/src/catalogue.rs`, `crates/pp-core/src/gs1.rs`, `tools/catalogue-builder/` (see its [README](../../tools/catalogue-builder/README.md)). Attributions: [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES.md).

## Official sources

| Country | Source | Licence / reuse | Barcode | Status |
|---|---|---|---|---|
| France | ANSM, Base de donnees publique des medicaments (BDPM): `CIS_bdpm`, `CIS_CIP_bdpm`, `CIS_COMPO_bdpm`, `CIS_CPD_bdpm` | Licence Ouverte / Open Licence (Etalab 1.0) | CIP13 as GTIN | Shipped |
| Spain | AEMPS, Nomenclator de prescripcion (`prescripcion.zip`) | Reuse with attribution of the source (AEMPS legal notice) | `847000` + CN + check digit | Shipped |
| Italy | AIFA open data, `confezioni.csv` | CC BY 4.0 | AIC code only (real EAN not in open data) | Shipped |
| Belgium | SAM v2 (CNK, packs, ingredients) | **Reuse terms pending confirmation with FAMHP/Smals** | CNK / GTIN | **Not shipped**; the builder refuses `--with-be` |
| Netherlands | CBG Geneesmiddeleninformatiebank, EMA product lists | Open | No barcodes | Not usable for scanning |
| Germany, Portugal, Luxembourg | none | No open barcode dataset known | n/a | Learned products and manual entry only |

Belgium is the primary market of the project, so the absence of a shipped Belgian catalogue is the largest functional gap: Belgian users get GS1 fields (GTIN, expiry, batch, serial) from DataMatrix scans and the learned-products memory, but not an automatic name.

Before enabling any new source, record the licence text, attribution wording and the date checked in this table and in `THIRD_PARTY_NOTICES.md`. A licence the publisher has not confirmed in writing is treated as "not allowed".

## Catalogue format

Per country, `<cc>.tsv.z` is a DEFLATE-compressed TSV; `index.json` lists countries, product counts, source, licence and generation date. First line is a header:

```
# <source> | <licence> | generated <date> | <n> products | country <CC>
gtin14 \t name \t ingredients(;) \t strength \t form_code \t rx(0|1) \t strength_mg \t leaflet
```

Format 2 (`"format": 2` in `index.json`) adds the `leaflet` column and the `country` header field; format-1 files (7 columns) still parse with an empty leaflet.

- `gtin14`: 14 digits, unique per row (`build_tsv` drops duplicates and non-14-digit codes).
- `form_code`: three-letter code (`tab cap syr drp sac spr crm oin gel sup inj inh pat loz eye oth`), from `catalogue::guess_form` on the free-text form (FR/ES/IT/EN/NL/DE keywords).
- `strength_mg`: parsed by `parse_strength_mg` for plain mg/g/ug strengths; empty for ratios and percentages (`mg/ml`, `%`). It feeds the mg/24 h alert, so empty means "no mg check for this product".
- `leaflet`: identifier of the official patient leaflet; `Product::leaflet_url()` builds the URL (identifiers are validated, a bad value gives `None`):
  - FR: CIS → `https://base-donnees-publique.medicaments.gouv.fr/medicament/<CIS>/extrait#tab-notice`;
  - ES: nregistro → `https://cima.aemps.es/cima/dochtml/p/<n>/P_<n>.html` (parallel imports, non-numeric: PDF `https://cima.aemps.es/cima/pdfs/es/p/<n>/<n>_p.pdf`); empty when CIMA has no leaflet;
  - IT: `<SIS>/<AIC6>` → `https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/<SIS>/farmaci/<AIC6>/stampati?ts=FI` (PDF; about 1 product in 5, e.g. homeopathic, has none and returns 404).
- `Catalogue::from_deflated` inflates (cap 512 MiB), `by_code` looks up by normalised GTIN-14, `search` matches accent-folded name + ingredients where every query word is a prefix of a word (minimum 2 characters).

A monthly CI job reruns the builder and opens a pull request with the refreshed files (see [build-and-release](build-and-release.md)).

## GTIN normalisation

`gs1::to_gtin14` left-pads any numeric code of 1 to 14 digits to 14 digits. `same_product_code` compares codes after padding, so these all match:

| Country | Printed / source code | Normalised key |
|---|---|---|
| France | CIP13 `3400930000019` | `0` + CIP13 = `03400930000019` |
| Spain | CN (6 digits) -> EAN-13 `847000` + CN + GS1 check digit | `0` + EAN-13 |
| Italy | AIC (9 digits) | zero-padded to 14 digits |
| Any | EAN-13 / GTIN-14 from a DataMatrix | padded to 14 |

`cip13_from_gtin` returns the CIP13 when the GTIN starts with `3400` after the leading zero. `gtin_checksum_ok` validates the GS1 mod-10 digit for GTIN-8/12/13/14.

Open question to verify with real packs: whether Italian boxes present the AIC in a form that pads to the same key as the AIFA data. The AIFA file does not contain EAN barcodes, so lookups by full GTIN may miss; manual search by name works.

## GS1 DataMatrix parsing (`gs1::parse`)

The EU Falsified Medicines Directive (2011/62/EU) and Delegated Regulation (EU) 2016/161 require a 2D barcode with product code, serial number, batch and expiry on most prescription medicines (and a few others). Scanning fills the form.

| AI | Field in `ScanData` |
|---|---|
| `01` (or `02`) | `gtin` (normalised to 14 digits) |
| `17` | `expiry` (YYMMDD; day `00` means last day of the month) |
| `10` | `batch` |
| `21` | `serial` |
| `710`-`714` | `national_code` (DE PZN, FR, ES, BR, PT national codes) |

Accepted inputs: symbology identifier prefixes (`]d2`, `]C1`, `]Q3`, `]e0`), FNC1/GS (`0x1D`) separators or their text renderings (`<GS>`, `~1`), the human-readable form `(01)...(17)...(10)...`, a raw element string beginning with `01`, and plain numeric EAN/UPC/GTIN/CNK/PZN codes of up to 14 digits. Anything else is returned as `raw_text` (for example a share code in a QR, which the UI then routes to `share::decode`).

Fixed-length AIs handled: `00`, `01`, `02`, `11`-`13`, `15`-`17`, `20`; others are read until the next GS separator.

Privacy note: the serial number identifies a single pack; it is stored locally, cleared from anonymised packages, and kept only in household shares.

## Lookup order in the UI

1. Scan or type a code and parse it.
2. `Vault::learned_product` (user's earlier entries).
3. Bundled catalogue for `Settings.country` (and other shipped countries).
4. Manual form, optionally filled from `Catalogue::search`. On save, `Vault::learn_product` remembers the mapping.

## Official pack photos (Spain)

Optional, opt-in (consent in Settings > Online services), only for Spanish GTINs (`847000...`).

- Endpoint: `GET https://cima.aemps.es/cima/rest/medicamento?cn=<CN>` (6-digit national code); CORS is allowed.
- The response lists `fotos[]` with `tipo` `materialas` (pack) or `formafarmac` (dosage form). The app prefers `materialas`, downloads the `full` image and downscales it to an 800 px JPEG, stored encrypted in the vault.
- The attribution "AEMPS – CIMA" is shown under the photo.
- Other countries have no official open image source: medicines without user photos show a built-in dosage-form illustration (no network).
