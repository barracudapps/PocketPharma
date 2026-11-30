# Store promotional graphics

Generates every promotional image from the **real app** running on demo data:

| Output | Size | Files |
|---|---|---|
| Google Play phone screenshots | 1080 x 1920 | `store/play/graphics/<locale>/phone-1..7.jpg` |
| Google Play feature graphic | 1024 x 500 | `store/play/graphics/<locale>/feature-graphic.jpg` |
| Google Play icon | 512 x 512 | `store/play/graphics/icon-512.png` (opaque full-bleed icon) |
| App Store iPhone 6.9" | 1320 x 2868 | `store/apple/screenshots/<locale>/iphone-6.9-1..7.jpg` |
| App Store iPad 13" | 2064 x 2752 | `store/apple/screenshots/<locale>/ipad-13-1..7.jpg` |
| README hero (French) | 1600 x 640 | `docs/assets/promo/banner.png` |
| README strip (French) | 2000 x 930 | `docs/assets/promo/showcase-fr.png` |

Locales: fr-FR, en-US, nl-NL, de-DE, it-IT, pt-PT, es-ES. Screens, in order:
1 Today (doses), 2 Cabinet (expiry/stock badges), 3 Medicine card, 4 Quick-add treatment,
5 Symptom helper (warning signs + "in your cabinet"), 6 Share with a professional (anonymised code + QR),
7 Privacy (PIN, encrypted backup).

All store files are flattened (no alpha channel). They are JPEG quality 85 to keep the
repository small; both stores accept JPEG. `PP_FORMAT=png` writes lossless 24-bit PNGs instead
(about 4x larger).

## Edit the captions

`captions.json` holds, per locale, the feature-graphic tagline, the three badges and the
headline/subline of each screen (headline <= 6 words, subline <= 10 words). Wording must stay
within `docs/PRODUCT_SPEC.md`: not a medical device, no diagnosis, 100 % local, no account.
Captions that do not fit in two lines are shrunk; `generate.mjs` prints a warning if they still
do not fit.

## Regenerate

Requirements: Node 20+, Google Chrome, Trunk (Rust wasm toolchain) and ImageMagick (`magick`).
`pngquant` is optional (README images).

```sh
# 1. Dev server (debug build: ?demo is only compiled in debug builds).
#    Use an ABSOLUTE target dir so the build does not land in crates/pp-ui.
cd crates/pp-ui
CARGO_TARGET_DIR="$PWD/../../target-promo" trunk serve --port 1422

# 2. In another terminal
cd store/promo
npm install            # installs playwright-core only (node_modules is git-ignored)
node capture.mjs       # -> .cache/raw/<locale>/1..7.png (412 x 915 CSS px, scale 3)
node generate.mjs      # -> store/play/graphics, store/apple/screenshots, docs/assets/promo

# 3. Clean up
rm -rf ../../target-promo .cache
```

Both scripts accept a list of locales (`node capture.mjs de-DE`). Useful variables:
`PP_URL` (default `http://localhost:1422/`), `PP_SCALE` (capture scale, default 3),
`PP_NOW` (frozen clock, default `2026-12-02T12:40:00+01:00` so that the morning dose is taken
and the next ones are due), `PP_FORMAT=png`, `PP_JPEG_QUALITY`.

## How it works

- `capture.mjs` opens `?demo` in a fresh headless Chrome context per locale (empty IndexedDB).
  The app picks its language from `navigator.language`, so the context locale sets the UI
  language. Buttons are found through the app's own translations (`crates/pp-core/locales`),
  so flows work in every language. The demo vault (`crates/pp-ui/src/demo.rs`) has
  localised medicine names. For screen 7 a PIN is set through Settings.
  Two cosmetic tweaks are applied before the shot: the quick-add picker only shows the selected
  medicine, and the long share code is clipped to two lines so the QR code fits.
- `templates/promo.html` draws everything (gradient background, soft shapes, a generic CSS
  phone frame, captions) from `window.PROMO`; `generate.mjs` renders it at the exact output
  size and flattens the result with ImageMagick.
