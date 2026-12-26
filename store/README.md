# PocketPharma — store publication kit

Publisher: **BarracudApps** (Belgium). Android package: `com.barracudapps.pocket_pharma`. Languages: fr, nl, en, de, it, pt (pt-PT), es. Scope source of truth: `docs/PRODUCT_SPEC.md`. Documents are version 1.0, dated 30 November 2026.

## Before publishing
- Legal texts were prepared carefully but not reviewed by a lawyer: have them checked before production.
- The accessibility statement is based on the publisher's self-assessment of 30 November 2026 (no third-party audit yet); review it at each major release.
- Check `play/permissions-justification.md` against the final `AndroidManifest.xml`.
- Publisher contact used everywhere: contact@barracudapps.com; legal pages are hosted at https://barracudapps.github.io/PocketPharma/legal/<file>.html.

## What is where
| Path | Content |
|---|---|
| `legal/index.html` | Static index of all legal pages (publish under `/legal/` on GitHub Pages) |
| `legal/privacy-policy.<lang>.{md,html}` | Privacy policy, 7 languages |
| `legal/terms.<lang>.{md,html}` | Terms of use incl. medical disclaimer |
| `legal/accessibility-statement.<lang>.{md,html}` | Accessibility statement (EAA / EN 301 549, WCAG 2.2 AA target) |
| `play/listing/<locale>/` | `title.txt` (<=30), `short_description.txt` (<=80), `full_description.txt` (<=4000) for fr-FR, nl-NL, en-US, de-DE, it-IT, pt-PT, es-ES |
| `play/whatsnew/whatsnew-<locale>` | Release notes 1.0.0 (<=500) |
| `play/data-safety.md`, `health-apps-declaration.md`, `content-rating.md`, `permissions-justification.md`, `graphics-checklist.md` | Answers for the Play Console forms |
| `apple/app-privacy.md`, `apple/metadata/<locale>/` | App Store privacy label, review notes, name/subtitle/description/keywords |
| `play/graphics/<locale>/phone-1..7.jpg`, `feature-graphic.jpg`, `play/graphics/icon-512.png` | Google Play screenshots (1080 x 1920), feature graphic (1024 x 500) and icon (512 x 512) |
| `apple/screenshots/<locale>/iphone-6.9-1..7.jpg`, `ipad-13-1..7.jpg` | App Store screenshots: iPhone 6.9" (1320 x 2868) and iPad 13" (2064 x 2752) |
| `promo/` | Generator of all the graphics above and of the README visuals (`captions.json` for the texts; see `promo/README.md` to regenerate) |
| `promo/video/pocketpharma-pub-16x9.mp4`, `pocketpharma-pub-9x16.mp4` (+ `-poster.jpg`) | 39 s promotional video in French (H.264, 30 fps, AAC, -16 LUFS), made with AniCraft and FilmCraft from the real app; sources and how to regenerate it are in `promo/video/README.md` |

## Promotional video
- **Google Play**: the promo video field takes a **YouTube URL**, not a file. `promo/video/pocketpharma-pub-16x9.mp4` (1920 x 1080, 39 s) is ready to upload to YouTube (public or unlisted, ads disabled). Then paste its URL in Store listing > Graphics > Video.
- **Social networks**: `promo/video/pocketpharma-pub-9x16.mp4` (1080 x 1920) is for Reels, Shorts, TikTok and stories. Its text stays out of the top 250 px and the bottom 400 px.
- **App Store**: app previews have their own specifications (exact device resolutions, 15-30 s, captured on the device). These videos do not meet them as they are and are not used there.

## URLs to enter in the stores (GitHub Pages)
Base: `https://barracudapps.github.io/PocketPharma/legal/`
- **Privacy policy (Play Console > App content; App Store Connect)**: `https://barracudapps.github.io/PocketPharma/legal/privacy-policy.en.html` (other languages: `privacy-policy.fr.html`, `.nl`, `.de`, `.it`, `.pt`, `.es`)
- **Terms of use**: `https://barracudapps.github.io/PocketPharma/legal/terms.en.html` (same pattern)
- **Accessibility statement**: `https://barracudapps.github.io/PocketPharma/legal/accessibility-statement.en.html` (the Pages job must copy `store/legal/` to the site's `legal/` folder)
- **Index of all documents**: `https://barracudapps.github.io/PocketPharma/legal/`
Play Console accepts a single privacy-policy URL: use the English page.

## Checklist: Google Play (internal -> closed -> production)
1. Developer account verified (organisation account recommended; personal accounts created after Nov 2023 must run a closed test with at least 12 testers for 14 days before production).
2. Create the app in Play Console: name, default language (en-US or fr-FR), App, Free; package `com.barracudapps.pocket_pharma` is fixed by the first upload. Enrol in **Play App Signing**.
3. App content: privacy policy URL; ads = No; app access = no restrictions; target audience 18+; content rating (`play/content-rating.md`); data safety (`play/data-safety.md`); health apps (`play/health-apps-declaration.md`); government/financial/news = No; exact-alarm declaration (`play/permissions-justification.md`).
4. Store listing, per language: title, short and full description from `play/listing/`, plus graphics from `play/graphics/<locale>/` (`play/graphics-checklist.md`); category Medical; contact email, website.
5. **Internal testing**: first AAB (versionCode unique and increasing), add testers, release notes from `play/whatsnew/`. The CI does this automatically from the second release (see below); if the API refuses the very first upload, upload the first AAB manually in the console.
6. Check pre-launch report, target API level requirement, permissions warnings.
7. **Closed testing** (alpha): promote the same AAB, invite testers (see item 1), collect feedback for the required period.
8. **Production**: apply for access if required, add countries (EU first), staged rollout (e.g. 10 % -> 50 % -> 100 %), then monitor Android vitals.
9. Keep policy pages online at the URLs above for as long as the app is listed.

## What the CI uploads automatically
On a `vX.Y.Z` tag, GitHub Actions builds the web app (GitHub Pages), desktop installers with the signed updater manifest, and the Android **AAB**. When the repository secret **`PLAY_SERVICE_ACCOUNT_JSON`** exists, the AAB is uploaded to the Google Play **internal** track. The same tag builds the iOS app: with the App Store Connect API key secrets (`APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_P8`) the signed IPA is uploaded to **TestFlight**. Everything else is manual: store listing text and graphics, declarations, release-notes upload (copy from `play/whatsnew/`), promotion to closed/production, App Store metadata, privacy label and submission for review. The service account must be invited in Play Console with release permissions.
