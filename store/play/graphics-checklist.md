# Google Play — Graphic assets checklist

Generated files are in `store/play/graphics/` (one folder per listing locale: fr-FR, en-US, nl-NL, de-DE, it-IT, pt-PT, es-ES). They are rendered from the real app on demo data (never real names, real medicines of a real person, or personal photos); captions live in `store/promo/captions.json`. To regenerate, see `store/promo/README.md`.

| Asset | Requirement | Status |
|---|---|---|
| App icon | 512 x 512 px, 32-bit PNG (with alpha), max 1 MB. Google applies its own mask and shadow: keep it square, no rounded corners | [x] `icon-512.png` (opaque full-bleed) |
| Feature graphic | 1024 x 500 px, JPG or 24-bit PNG (no alpha). Keep key content centred; no text claiming health outcomes | [x] `<locale>/feature-graphic.jpg` |
| Phone screenshots | 2 to 8 per language; JPG or 24-bit PNG; each side 320 to 3840 px, longest side at most 2x the shortest; recommended 1080 x 1920 (9:16). Minimum 4 at 1080 px width or more makes the app eligible for wider promotion | [x] `<locale>/phone-1..7.jpg` (1080 x 1920) |
| 7-inch tablet screenshots | Up to 8; same format rules; recommended 1200 x 1920 | [ ] |
| 10-inch tablet screenshots | Up to 8; same format rules; recommended 1600 x 2560 (or 2560 x 1600 landscape) | [ ] |
| Promo video (optional) | YouTube URL, no age-restriction, not monetised | [ ] |

Screenshot order used: 1 Today (doses), 2 Cabinet (expiry/stock badges), 3 Medicine card, 4 Quick-add treatment, 5 Symptom helper (warning signs, not a diagnosis), 6 Share with a professional (anonymised code / QR), 7 Privacy (100 % local, encrypted, PIN). Tablet screenshots are not generated yet (optional).
Add short, factual captions only ("Scan your medicine boxes"); no medical claims.

Other store assets: the **Apple** screenshots (6.9" 1320 x 2868 or 1290 x 2796; 6.5" 1284 x 2778; iPad 13" 2064 x 2752 if iPad is supported) are generated in `store/apple/screenshots/<locale>/` (`iphone-6.9-1..7.jpg` 1320 x 2868, `ipad-13-1..7.jpg` 2064 x 2752).
