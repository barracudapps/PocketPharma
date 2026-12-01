# catalogue-builder

Downloads official open medicine datasets and writes the compact per-country catalogue files
that PocketPharma ships (`crates/pp-ui/assets/catalogue/<cc>.tsv.z` plus `index.json`).
The output format is defined by `pp_core::catalogue` (DEFLATE-compressed TSV:
`gtin14 name ingredients(;) strength form rx strength_mg leaflet`, first line a `#` header with
source, licence, date, product count and `country XX`). Only commercialised / active packs are
kept and rows are de-duplicated by GTIN (a row may list several codes, comma separated: Belgium). `index.json` carries `"format": 2` (format 1 files, without
the `leaflet` column and the country token, are still read by `pp_core::catalogue`). A partial
run (`--only`, or a failed source) keeps the previous `index.json` entries of the other countries.

## Patient leaflet links (`leaflet` column, `Product::leaflet_url`)

| Country | Identifier stored | Official leaflet URL |
|---|---|---|
| FR | CIS code | `https://base-donnees-publique.medicaments.gouv.fr/medicament/<CIS>/extrait#tab-notice` |
| ES | CIMA `nregistro` (`nro_definitivo`; empty when `url_prosp` is "No Disponible") | `https://cima.aemps.es/cima/dochtml/p/<n>/P_<n>.html`; parallel imports (non-numeric, e.g. `…IP1`) only have `https://cima.aemps.es/cima/pdfs/es/p/<n>/<n>_p.pdf` |
| BE | `<FR id>/<NL id>`: 24-hex file ids of SAM `LeafletLink` (either side may be empty) | `https://app.fagg-afmps.be/pharma-status/api/files/<id>` (PDF, French unless the app language is Dutch) |
| IT | `<CODICE_DITTA = codice SIS>/<COD_FARMACO = AIC6>` | `https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/<SIS>/farmaci/<AIC6>/stampati?ts=FI` (PDF, the link opened by medicinali.aifa.gov.it) |

## Sources and licences

| Country | Source | Licence | Notes |
|---|---|---|---|
| FR | ANSM, Base de données publique des médicaments (BDPM) | Licence Ouverte / Open Licence (Etalab 1.0) | GTIN = `0` + CIP13; Rx from CIS_CPD (liste I/II, stupéfiant, prescription, hospitalier) |
| ES | AEMPS Nomenclátor de prescripción / CIMA (`prescripcion.zip`) | Reutilización con cita de la fuente (Aviso legal AEMPS) | EAN-13 = `847000` + CN + GS1 check digit, GTIN = `0` + EAN-13; only `sw_comercializado = 1` |
| EU | Open Food Facts CSV export `en.openfoodfacts.org.products.csv.gz` (`--only supp`, file `supp.tsv.z`, ~1.5 GB download, streamed) | ODbL 1.0, (c) Open Food Facts contributors | Supplements / parapharmacy; pseudo-country `EU` loaded for all users; GTIN-8/12/13/14 with valid GS1 check digit, supplement category tag (or no category and a supplement name/brand), sold in an EU/EEA/CH/GB country; no ingredients, strength, leaflet or Rx. The derived database stays ODbL |
| IT | AIFA open data (`confezioni.csv`) | CC BY 4.0 | Only the 9-digit AIC exists, stored left-padded with zeros to 14 digits (same as `gs1::to_gtin14`); no Rx flag; strength only when the pack description starts with one |
| BE | FAMHP/AFMPS SAM v2 full export (XSD 5, `AMP-*.xml`, streamed with quick-xml) | SAM reuse licence of 8 June 2023 (free incl. commercial, attribution duties for the app) | Row codes: FMD GTIN-14 (`FMDProductCode`) + every current CNK left-padded to 14 digits; only AUTHORIZED and commercialised packs; Rx from `DeliveryModus` |

Belgium (SAM v2): the licence (checked 2026-12-01, see `docs/technical/catalogue.md`) allows free reuse
with attribution (source and SAM version, manager logos, last-update date, "not official" notice).
The builder asks `samv2-full-getLastVersion?xsd=5` for the current export id, downloads
`samv2-download?type=FULL&xsd=5&version=<id>` (about 115 MB, cached for one day as `be_sam-<id>.zip`),
and streams `AMP-*.xml` (1.4 GB) in about 2 minutes. `--only be` builds Belgium alone; `--with-be`
is a no-op kept for old scripts (Belgium is in the default list).

## Run

```
cargo run -p catalogue-builder --release -- [--only fr,es,it,be] [--out crates/pp-ui/assets/catalogue] [--cache tools/catalogue-builder/cache]
```

Downloads go to the (git-ignored) cache directory and are reused for one day. A source that
fails (network or format change) is skipped with a message; the other countries are still
written and the process exits with status 1. Tests: `cargo test -p catalogue-builder`.

## Refresh cadence

Run monthly (CI job): run the command above, then commit the changed files in
`crates/pp-ui/assets/catalogue/`.
