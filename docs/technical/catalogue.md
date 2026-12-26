# Medicine catalogue and barcodes

Sources: `crates/pp-core/src/catalogue.rs`, `crates/pp-core/src/gs1.rs`, `tools/catalogue-builder/` (see its [README](../../tools/catalogue-builder/README.md)). Attributions: [THIRD_PARTY_NOTICES](../../THIRD_PARTY_NOTICES.md).

## Official sources

| Country | Source | Licence / reuse | Barcode | Status |
|---|---|---|---|---|
| France | ANSM, Base de donnees publique des medicaments (BDPM): `CIS_bdpm`, `CIS_CIP_bdpm`, `CIS_COMPO_bdpm`, `CIS_CPD_bdpm` | Licence Ouverte / Open Licence (Etalab 1.0) | CIP13 as GTIN | Shipped |
| Spain | AEMPS, Nomenclator de prescripcion (`prescripcion.zip`) | Reuse with attribution of the source (AEMPS legal notice) | `847000` + CN + check digit | Shipped |
| Italy | AIFA open data, `confezioni.csv` | CC BY 4.0 | AIC code only (real EAN not in open data) | Shipped |
| Belgium | AFMPS/FAMHP, SAM v2 (Source Authentique des Médicaments) full export, XSD 5, `AMP-*.xml` | SAM reuse licence of the managers (AFMPS, CBIP, INAMI, FPS Economy, 8 June 2023): free, commercial use allowed, **with attribution duties** (see "Belgium: SAM v2 licence") | CNK (7 digits, zero-padded) and FMD GTIN-14 | Shipped (checked 2026-12-01) |
| Netherlands | CBG Geneesmiddeleninformatiebank, EMA product lists | Open | No barcodes | Not usable for scanning |
| Germany, Portugal, Luxembourg | none | No open barcode dataset known | n/a | Learned products and manual entry only |

Belgium is the primary market of the project: a scanned Belgian CNK barcode or FMD DataMatrix finds the medicine in `be.tsv.z` (about 10 200 commercialised packs, 326 KB).

Supply status sources (format 3, `supply` column, refreshed by the monthly catalogue job; checked 2026-12-26):

| Country | Source | Licence / reuse | Content used |
|---|---|---|---|
| France | ANSM, BDPM `CIS_CIP_Dispo_Spec.txt` (`https://base-donnees-publique.medicaments.gouv.fr/download/file/CIS_CIP_Dispo_Spec.txt`; columns from `Contenu_et_format_des_fichiers_telechargeables_dans_la_BDM_v5.pdf`) | Licence Ouverte, same as the catalogue: cite the BDPM and the update date, do not alter the meaning, do not suggest an endorsement by ANSM, HAS or UNCAM | status 1 shortage, 2 tension, 3 stopped, 4 back in supply; start date (date of return for 4); link to the ANSM page (only `https://ansm.sante.fr/…`) |
| Spain | AEMPS, CIMA REST `psuministro` (`https://cima.aemps.es/cima/rest/psuministro?pagina=<n>`, documented in "CIMA REST API v1.19", `https://sede.aemps.gob.es/docs/CIMA-REST-API_1_19.pdf`) | AEMPS legal notice (`https://www.aemps.gob.es/avisoLegal/`): reproduction allowed when the origin is cited, with the date of the data | active entries only (`activo`); `fini`, `ffin`, `observ` (Spanish, shown as published); matched by CN |
| Belgium | SAM v2 export, `Ampp/SupplyProblem` (XSD 5, `SupplyProblemFullDataType`: `Data from/to`, `ExpectedEndOn`, `Reason`…) | SAM reuse licence, as for the catalogue (attribution and "unofficial reuse" notice shown on the sheet) | entry valid on the build date: start, expected end, reason in French (Dutch if missing), untranslated |

Not used: `CIS_MITM.txt` (list of major therapeutic interest medicines: an obligation for manufacturers, of little use to a household), `CIS_InfoImportantes.txt` (generated on demand; the download of 2026-12-26 was empty, to revisit), SAM `Dmpp/Price` (a price per delivery environment, not clearly the public price without the SAM documentation tables; prices are therefore not shown).

Before enabling any new source, record the licence text, attribution wording and the date checked in this table and in `THIRD_PARTY_NOTICES.md`. A licence the publisher has not confirmed in writing is treated as "not allowed".

## Catalogue format

Per country, `<cc>.tsv.z` is a DEFLATE-compressed TSV; `index.json` lists countries, product counts, source, licence and generation date. First line is a header:

```
# <source> | <licence> | generated <date> | <n> products | country <CC>
gtin14 \t name \t ingredients(;) \t strength \t form_code \t rx(0|1) \t strength_mg \t leaflet \t supply
```

Format 2 (`"format": 2` in `index.json`) adds the `leaflet` column and the `country` header field; format-1 files (7 columns) still parse with an empty leaflet. Format 3 adds a trailing `supply` column (`status|since|until|as_of|note`, see `catalogue::Supply`; empty when the agency lists nothing); older readers ignore it.

- `gtin14`: 14 digits, unique per row (`build_tsv` drops duplicates and non-14-digit codes). A row may list several codes separated by commas (Belgium: the FMD GTIN-14 first, then each CNK); `Catalogue` indexes every code, `Product::gtin` is the first, and a search returns the product once.
- `form_code`: three-letter code (`tab cap syr drp sac spr crm oin gel sup inj inh pat loz eye oth`), from `catalogue::guess_form` on the free-text form (FR/ES/IT/EN/NL/DE keywords).
- `strength_mg`: parsed by `parse_strength_mg` for plain mg/g/ug strengths; empty for ratios and percentages (`mg/ml`, `%`). It feeds the mg/24 h alert, so empty means "no mg check for this product".
- `leaflet`: identifier of the official patient leaflet; `Product::leaflet_url()` builds the URL (identifiers are validated, a bad value gives `None`):
  - FR: CIS → `https://base-donnees-publique.medicaments.gouv.fr/medicament/<CIS>/extrait#tab-notice`;
  - ES: nregistro → `https://cima.aemps.es/cima/dochtml/p/<n>/P_<n>.html` (parallel imports, non-numeric: PDF `https://cima.aemps.es/cima/pdfs/es/p/<n>/<n>_p.pdf`); empty when CIMA has no leaflet;
  - BE: `<FR file id>/<NL file id>` (24 hex digits each, one side may be empty) → `https://app.fagg-afmps.be/pharma-status/api/files/<id>` (official FAMHP leaflet PDF, link published in SAM `LeafletLink`); `Product::leaflet_url_lang("nl")` picks the Dutch file, otherwise French;
  - IT: `<SIS>/<AIC6>` → `https://api.aifa.gov.it/aifa-bdf-eif-be/1.0.0/organizzazione/<SIS>/farmaci/<AIC6>/stampati?ts=FI` (PDF; about 1 product in 5, e.g. homeopathic, has none and returns 404).
- `Catalogue::from_deflated` inflates (cap 512 MiB), `by_code` looks up by normalised GTIN-14, `search` matches accent-folded name + ingredients where every query word is a prefix of a word (minimum 2 characters).

Open Food Facts data is crowd-sourced and unverified (names, brands and categories may be wrong or incomplete); many pharmacy products have no category tag, so the builder also keeps category-less products whose name has a supplement wording or whose brand is a known pharmacy brand. Sports nutrition (bodybuilding, protein, creatine, BCAA) is excluded. The `EU` header line reads `country EU`; `leaflet_url` returns `None` for it.

A monthly CI job reruns the builder and opens a pull request with the refreshed files (see [build-and-release](build-and-release.md)).

## GTIN normalisation

`gs1::to_gtin14` left-pads any numeric code of 1 to 14 digits to 14 digits. `same_product_code` compares codes after padding, so these all match:

| Country | Printed / source code | Normalised key |
|---|---|---|
| France | CIP13 `3400930000019` | `0` + CIP13 = `03400930000019` |
| Spain | CN (6 digits) -> EAN-13 `847000` + CN + GS1 check digit | `0` + EAN-13 |
| Italy | AIC (9 digits) | zero-padded to 14 digits |
| Belgium | CNK `3104965` (7 digits, what a CNK barcode scans as) | `00000003104965`; FMD GTIN-14 `05407010890013` is the other key of the same row |
| Any | EAN-13 / GTIN-14 from a DataMatrix | padded to 14 |

`cip13_from_gtin` returns the CIP13 when the GTIN starts with `3400` after the leading zero. `gtin_checksum_ok` validates the GS1 mod-10 digit for GTIN-8/12/13/14.

Italy: the AIFA file has no EAN; the Italian DataMatrix (mandatory since 2025-02-09) carries the AIC in AI 716 and the old bollino in Code 32, both looked up by AIC (see below). A plain EAN on an Italian box, if any, still misses; manual search by name works.

## GS1 DataMatrix parsing (`gs1::parse`)

The EU Falsified Medicines Directive (2011/62/EU) and Delegated Regulation (EU) 2016/161 require a 2D barcode with product code, serial number, batch and expiry on most prescription medicines (and a few others). Scanning fills the form.

| AI | Field in `ScanData` |
|---|---|
| `01` (or `02`) | `gtin` (normalised to 14 digits) |
| `17` | `expiry` (YYMMDD; day `00` means last day of the month) |
| `10` | `batch` |
| `21` | `serial` |
| `710`-`717` | `national_code` + `national_scheme`: 710 DE PZN, 711 FR CIP, 712 ES CN, 713 BR DRN, 714 PT AIM, 715 US NDC, 716 IT AIC, 717 other |

Accepted inputs: symbology identifier prefixes (`]d2`, `]C1`, `]Q3`, `]e0`), FNC1/GS (`0x1D`) separators or their text renderings (`<GS>`, `~1`), the human-readable form `(01)...(17)...(10)...`, a raw element string beginning with `01`, and plain numeric EAN/UPC/GTIN/CNK/PZN codes of up to 14 digits. Anything else is returned as `raw_text` (for example a share code in a QR, which the UI then routes to `share::decode`).

Other national formats (1.1.0, `CodeKind`):

| Input | Result |
|---|---|
| German IFA/ASC DataMatrix, ISO/IEC 15434 format 06: `[)>` RS `06` GS `9N<PPN>` GS `1T<batch>` GS `D<YYMMDD>` GS `S<serial>` RS EOT (any field order, `16D` and `8P` accepted, `]d1` prefix and `<GS>`/`<RS>`/`<EOT>` text renderings tolerated) | `IfaPpn`: PZN from the PPN (`11` + PZN + 2-digit check: ASCII codes weighted from 2, sum mod 97), batch, expiry, serial |
| German NTIN `04150` + PZN + GS1 check, in a GS1 DataMatrix | PZN in `national_code` |
| German PZN in Code 39 (`-` + 8 digits, or 7-digit legacy PZN), or typed `PZN 12345678` | `PznCode39`: PZN (check: digits 1-7 weighted 1-7, mod 11) |
| Italian bollino: Code 32 (6 characters, base 32 alphabet `0-9BCDFGHJKLMNPQRSTUVWXYZ`), `A` + 9 digits, 9-digit AIC in Code 39 | `ItalianCode32`: AIC (check digit: weights 1,2,1,2…, digit sum, mod 10) |

For a PZN without a GTIN, `gtin` is the NTIN built from the PZN: a stable 14-digit key in the IFA prefix `4150`, so learned German products never collide with padded CNK or AIC keys. The Italian AIC is padded to 14 digits, the key of the AIFA catalogue (this answers the former open question: AI 716, Code 32 and the 9-digit AIC all give it).

The scanner reads Code 39 too (`CODE_39` in ML Kit / AVFoundation, `code_39` in the web BarcodeDetector); `bridge.js` prefixes Code 39 payloads with the AIM identifier `]A0`, so a purely numeric Code 32 is only decoded when it really comes from a Code 39 symbol.

Fixed-length AIs handled: `00`, `01`, `02`, `11`-`13`, `15`-`17`, `20`; others are read until the next GS separator.

Privacy note: the serial number identifies a single pack; it is stored locally, cleared from anonymised packages, and kept only in household shares.

## Lookup order in the UI

1. Scan or type a code and parse it.
2. `Vault::learned_product` (user's earlier entries).
3. Bundled catalogue for `Settings.country` (and other shipped countries), then the shared `EU` supplements catalogue (`supp.tsv.z`, merged by `Catalogue::merge_missing`: a GTIN already in the national catalogue is never overridden).
4. Manual form, optionally filled from `Catalogue::search`. On save, `Vault::learn_product` remembers the mapping.

## Belgium: SAM v2 licence (checked 2026-12-01)

- Source: SAM v2 export, `https://www.vas.ehealth.fgov.be/websamcivics/samcivics/` (the page itself only carries "Smals © 2023"; the files are served anonymously by `download/samv2-download?type=FULL&xsd=5&version=<n>`, about 115 MB zipped, 2.5 GB of XML; `download/samv2-full-getLastVersion?xsd=5` gives the current `<n>`). FAMHP states that SAM is "made available as open data through the eHealth platform" ([FAMHP SAM page](https://www.famhp.be/en/human_use/medicines/medicines/information_about_medicines/authentic_source_of_medicines_sam)).
- Terms: "Contrat de licence réutilisateur base de données SAM" of 8 June 2023 ([INAMI/RIZIV](https://www.inami.fgov.be/SiteCollectionDocuments/accord_licence_reutilisation_software_20230608.docx); Dutch: [hergebuikerslicentieovereenkomst](https://www.inami.fgov.be/SiteCollectionDocuments/hergebuikerslicentieovereenkomst_software_20230608.docx)). Using, downloading or copying the data means accepting it. Key points: the SAM database "est une base de données ouverte dont le contenu peut être consulté et utilisé librement"; reuse is free, commercial or not (3.2); the information is free of copyright (3.3); the licensee may pass the data on if the licence is imposed on the recipient (3.4).
- Legal frame: loi du 4 mai 2016 relative à la réutilisation des informations du secteur public, as amended by the loi du 25 décembre 2023 (transposition of Directive (EU) 2019/1024); the licence itself refers to it (art. 9, 21).
- Duties for the app (3.2, 3.5), to be met in the About/Sources screen and wherever the data is shown: name of the source and the SAM v2 version; logos of the managers (AFMPS/FAMHP, CBIP/BCFI, INAMI/RIZIV, FPS Economy); date of the last update (the catalogue header and `index.json` carry the export id and date); statement that the reuse is not official and not approved by the licensor; for our own translations, "Ceci est une traduction non officielle qui n'a pas été approuvée par le donneur de licence." (in the language used); the licence must be imposed on third parties (acceptance by the user). The licence also contains an indemnity clause (art. 6) and lets the managers change the terms 30 days after publication (art. 11).
- How the app meets them (accepted by the publisher, Barracud'Apps, on 2026-12-01):
  - acceptance by each user: for country BE the catalogue is only loaded after the user ticks "I have read and accept the SAM database reuse licence" (`Settings.sam_licence_accepted`, `SamLicenceCard` in Settings and in the medicine editor, with a link to the licence text in FR or NL);
  - attribution: `SamCredit` (source, SAM v2 version and export date read from the catalogue header by `catalogue::sam_version`, the four managers' logos in `crates/pp-ui/assets/sources/`, "unofficial reuse, not approved" notice) is shown in Settings > Sources, in the medicine editor when the product or the catalogue search results come from SAM, and on the medicine sheet of a SAM product;
  - no translation: SAM names and substances are shown as published (FR, NL fallback).
- Not used: CBIP/BCFI data (copyrighted, no open licence found); only SAM, which CBIP co-manages and publishes under the licence above.
- Mapping: only AMPs with a current `AUTHORIZED` status and AMPPs `AUTHORIZED` and commercialised on the build date (`Commercialization/Data`). Name = SAM `Name` (FR, NL when FR is missing); ingredients = active substances (FR); strength from `Strength` (or `StrengthDescription`; homeopathic: the dilution, e.g. "5 CH"); form from the AMP component (FR + NL text, `guess_form`); `rx` = `DeliveryModus` is not a free-delivery code (`FD`, `TF`, `O`, `O1`, `FO`). Codes: `FMDProductCode` (GTIN-14, packs in FMD scope) and every current `Dmpp` CNK (public, ambulatory, hospital, residential).

## Official pack photos (Spain)

Optional, opt-in (consent in Settings > Online services), only for Spanish GTINs (`847000...`).

- Endpoint: `GET https://cima.aemps.es/cima/rest/medicamento?cn=<CN>` (6-digit national code); CORS is allowed.
- The response lists `fotos[]` with `tipo` `materialas` (pack) or `formafarmac` (dosage form). The app prefers `materialas`, downloads the `full` image and downscales it to an 800 px JPEG, stored encrypted in the vault.
- The attribution "AEMPS – CIMA" is shown under the photo.
- Other countries have no official open image source: medicines without user photos show a built-in dosage-form illustration (no network).
