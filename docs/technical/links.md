# Outgoing links from a scan

Source: `crates/pp-core/src/links.rs`, UI in `crates/pp-ui/src/pages/codes.rs`. Research: [research/pocketpharma_sources.md](../research/pocketpharma_sources.md) (2026-12-26), re-checked the same day on the official pages below.

The app never calls these sites itself. A link opens only when the user taps it, in the system browser, and nothing but the code goes in the URL.

## Official QR codes

`links::classify_qr` parses the QR text as an absolute URL (no user info, standard port only, no control characters or spaces) and compares the **exact host** with a whitelist. Only `https` counts as official; redirections are never followed by the app.

| Host | Country | Why it is official | What the app deduces |
|---|---|---|---|
| `cima.aemps.es` | ES | AEMPS note MUH 27/2015: QR codes on packs and leaflets must link "única y exclusivamente" to content on the AEMPS site (CIMA), e.g. `https://cima.aemps.es/info/753@12`; hospital packs without paper leaflet: `/cima/gtin/<GTIN>` | GTIN (`/cima/gtin/…`), leaflet `nregistro` (`/dochtml/p/<n>/`, `/pdfs/es/p/<n>/`, `?nregistro=`) |
| `base-donnees-publique.medicaments.gouv.fr` | FR | ANSM e-notice pilot: the QR leads to the medicine's page in the BDPM | CIS (`/medicament/<CIS>/…`, `extrait.php?specid=<CIS>`) |
| `app.fagg-afmps.be` | BE | official FAMHP leaflet files, the links published in SAM (`LeafletLink`) | leaflet file id (`/api/files/<24 hex>`) |
| `api.aifa.gov.it` | IT | AIFA leaflet service already used by the catalogue | `<SIS>/<AIC6>` |
| `www.ema.europa.eu` | EU | EMA product pages (ePI of centrally authorised medicines will be reachable from them; no separate public ePI host is confirmed, so none is listed) | nothing |

An official QR shows "Official QR code (agency)", the host, and an "Open the official leaflet" button. When the URL names a GTIN or a leaflet of the loaded catalogue (`Catalogue::by_code`, `Catalogue::by_leaflet`), the medicine is filled in.

Any other URL (including `http`, look-alike hosts, sub-domains and user-info tricks) is displayed in full with a phishing warning; it opens only after a confirmation dialog. Text that is not a URL keeps the former routing (PocketPharma share code, or "not a medicine code").

## "Search this code on…" links

Offered for an unknown code in the editor and on the medicine sheet, only for the country chosen in Settings, as text links (no logo, no brand in visuals), with the notice "Third-party commercial site, not affiliated. Only the code is sent." No affiliation or tracking parameter is ever added (a unit test rejects `utm_`, `affil`, `ref=`, `partner`, `awin`, `gclid`).

Configuration table `links::PHARMACY_LINKS`:

| Site | Country | Code | URL template | Checked | Check |
|---|---|---|---|---|---|
| aponeo.de | DE | PZN (8 digits) | `https://www.aponeo.de/suche/?s={code}` | 2026-12-26 | robots.txt allows `/suche/`; `?s=14190180` showed "Ibuprofen 400 mg Die Apotheke hilft Filmtabletten, 20 St", PZN 14190180 |
| amicafarmacia.com | IT | AIC (9 digits) | `https://www.amicafarmacia.com/search?q={code}` | 2026-12-26 | robots.txt has no rule on `/search`; `?q=012745168` showed "Tachipirina 500mg 30 compresse" |

Rejected:

- Medi-Market (BE, CNK): its robots.txt forbids `*/search` and `*?q=*` for every agent, so the template could not be re-verified without breaking it. Not listed.
- Every other site of the research: no working search URL, search forbidden, or inaccessible (403, anti-bot). France and Spain have better official links (BDPM, CIMA).

No data from these sites is read, stored or shipped: none grants a reuse licence and their catalogues are protected by the database right (Directive 96/9/EC); several terms of use forbid scraping explicitly.

To add a site: check its robots.txt and terms, open the search URL once by hand with a real code, record the date here and in the table, and add a test.
