# catalogue-builder

Downloads official open medicine datasets and writes the compact per-country catalogue files
that PocketPharma ships (`crates/pp-ui/assets/catalogue/<cc>.tsv.z` plus `index.json`).
The output format is defined by `pp_core::catalogue` (DEFLATE-compressed TSV:
`gtin14 name ingredients(;) strength form rx strength_mg`, first line a `#` header with
source, licence, date and product count). Only commercialised / active packs are kept and
rows are de-duplicated by GTIN.

## Sources and licences

| Country | Source | Licence | Notes |
|---|---|---|---|
| FR | ANSM, Base de données publique des médicaments (BDPM) | Licence Ouverte / Open Licence (Etalab 1.0) | GTIN = `0` + CIP13; Rx from CIS_CPD (liste I/II, stupéfiant, prescription, hospitalier) |
| ES | AEMPS Nomenclátor de prescripción / CIMA (`prescripcion.zip`) | Reutilización con cita de la fuente (Aviso legal AEMPS) | EAN-13 = `847000` + CN + GS1 check digit, GTIN = `0` + EAN-13; only `sw_comercializado = 1` |
| IT | AIFA open data (`confezioni.csv`) | CC BY 4.0 | Only the 9-digit AIC exists, stored left-padded with zeros to 14 digits (same as `gs1::to_gtin14`); no Rx flag; strength only when the pack description starts with one |

Belgium (SAM v2) is intentionally not implemented: `--with-be` prints
"not implemented: reuse terms of SAM v2 must be confirmed with FAMHP/Smals" and exits non-zero.

## Run

```
cargo run -p catalogue-builder --release -- [--only fr,es,it] [--out crates/pp-ui/assets/catalogue] [--cache tools/catalogue-builder/cache]
```

Downloads go to the (git-ignored) cache directory and are reused for one day. A source that
fails (network or format change) is skipped with a message; the other countries are still
written and the process exits with status 1. Tests: `cargo test -p catalogue-builder`.

## Refresh cadence

Run monthly (CI job): run the command above, then commit the changed files in
`crates/pp-ui/assets/catalogue/`.
