# Promotional video

A 39-second French ad for PocketPharma, in two formats, made from the **real app** running on
demo data. AniCraft did the motion design and FilmCraft did the edit.

| File | Format | Use |
|---|---|---|
| `pocketpharma-pub-9x16.mp4` | 1080 x 1920, 30 fps, 39.0 s, about 17 MB | Reels, Shorts, TikTok, stories |
| `pocketpharma-pub-16x9.mp4` | 1920 x 1080, 30 fps, 39.0 s, about 18 MB | YouTube, Google Play promo video (through a YouTube URL) |
| `pocketpharma-pub-9x16-poster.jpg`, `pocketpharma-pub-16x9-poster.jpg` | Same frame size | Thumbnails / posters (logo and tagline frame) |
| `../../../docs/assets/promo/video-preview.gif` | 480 x 270, 8 fps, 18 s excerpt, about 1.6 MB | README preview |

Encoding: H.264 High, yuv420p, 30 fps, about 3.3 Mbit/s two-pass VBR; AAC-LC 48 kHz stereo;
`moov` atom at the start (faststart); integrated loudness -16 LUFS, true peak about -1.7 dBFS.
There is no voice-over: on-screen text, music and light UI sounds only.

## Storyboard (both formats)

| Time | Shot | Made with |
|---|---|---|
| 0.0-3.0 s | Hook "Votre armoire à pharmacie… c'est le bazar ?": scattered pills snap into a tidy shelf | AniCraft (`hook`), FilmCraft title |
| 3.0-6.0 s | Logo reveal: icon pop, ring burst, sparks; "PocketPharma" + "Vos médicaments, rangés et sous contrôle" | AniCraft (`logo`), FilmCraft titles |
| 6.0-10.0 s | Add a medicine: barcode scan button, search in the official catalogue | App footage, phone slides in |
| 10.0-13.5 s | Cabinet: expiry and stock badges, "expiring soon" filter | App footage |
| 13.5-17.0 s | Quick-add a treatment: "« 2× par jour pour Emma », c'est noté" | App footage |
| 17.0-20.0 s | Today's doses: a dose marked as taken ("Les prises du jour, avec rappels") | App footage |
| 20.0-24.0 s | Self-medication helper: "Des repères, pas un diagnostic", "En cas d'urgence : 112" | App footage |
| 24.0-27.5 s | Share with a professional: anonymised code and QR | App footage |
| 27.5-30.5 s | Household sharing and device transfer | App footage, phone slides out |
| 30.5-34.0 s | "100 % local · chiffré · sans compte · sans pub": shield and padlock that clicks shut | AniCraft (`privacy`), FilmCraft titles |
| 34.0-39.0 s | End card: icon, "PocketPharma", platforms, URL, "PocketPharma n'est pas un dispositif médical." | AniCraft (`endcard`), FilmCraft titles |

The wording follows `docs/PRODUCT_SPEC.md`: no diagnosis or medical advice, not a medical device,
112 for emergencies, 100 % local, no account. No official store badges or logos are used.

## Regenerate

Requirements: Node 20+ and Google Chrome (Playwright, `npm install` in `store/promo`), Trunk and
the Rust wasm toolchain, `anicraft-cli` (AniCraft 0.3+), `filmcraft-cli` (FilmCraft 0.21+),
`ffmpeg` and ImageMagick (`magick`), Python 3 (standard library only).

```sh
store/promo/video/build.sh                 # everything, about 2 minutes once the app is built
SKIP_RECORD=1 store/promo/video/build.sh   # reuse the footage already recorded in .cache/
```

`build.sh` starts the dev server on port 1423 if nothing answers there (debug build, absolute
`CARGO_TARGET_DIR=<repo>/target-video`, deleted at the end), then:

1. `record.mjs` records the app (`?demo`, fresh browser context per clip, clock frozen on
   2 December 2026 at 12:40, viewport 412 x 915 at device scale 2). Each frame is captured on its
   own: scrolling, typing and the tap ripple are stepped frame by frame, so the footage is smooth,
   sharp and identical on every run. Held frames are hard links. The tap times go to
   `.cache/footage/taps.json` (each gets a click sound). Output: `.cache/footage/<clip>/`.
2. `anicraft_scenes.py` writes one AniCraft command script per document, runs it with
   `anicraft-cli run`, saves the editable documents in `anicraft/` and exports them
   (transparent PNG sequences for the animations, PNG stills for the rest) into `.cache/ani/`.
3. `music.py` synthesises the music bed and the sound effects into `.cache/audio/`.
4. `edit.py 9x16` and `edit.py 16x9` drive the headless FilmCraft engine and save the projects in
   `filmcraft/`. They export the MP4 files, and FilmCraft renders the poster frames.
5. ffmpeg makes the README GIF.

Variables: `PP_URL` / `PP_PORT` (dev server), `PP_SCALE` (capture scale, default 2), `PP_NOW`
(frozen clock), `PP_DEBUG=1` (also saves the last frame of each clip).
`.cache/` (about 300 MB of frames) is git-ignored. Delete it when you are done.

## What each tool did

**AniCraft** (`anicraft-cli` 0.3.0, headless). All vector motion design is in `anicraft/*.anicraft`.
Open these files in AniCraft to edit them, or change `anicraft_scenes.py` and rebuild.
- `hook`: 9 pills, tablets and cross tiles drawn as shapes. Each one is a motion tween with
  property keyframes (pop-in with BackOut ease, drift, then a snap onto a 3 x 3 grid), plus a
  shelf that scales in behind them.
- `logo`: the app icon (`src-tauri/icons/icon.png`, a bitmap symbol scaled and turned about its
  centre), two expanding rings and 8 sparks.
- `privacy`: shield (pen path), padlock body and shackle; the shackle drops and bounces ("click"),
  a pulse ring, and 4 dots that orbit around it.
- `endcard`: the icon settling in, with three soft ring pulses.
- `bg-9x16`, `bg-16x9`: brand gradient (rgb(28,106,94) to rgb(32,115,102) to rgb(46,153,134),
  turned -55°) with translucent circles.
- `phone`, `phone-shadow`: the phone bezel (rounded rectangle punched by the screen) and its
  blurred shadow (movie clip with a Blur filter).

**FilmCraft** (`filmcraft-cli` 0.21.0, headless engine over its MCP server). The edit is in
`filmcraft/pocketpharma-<format>.fcproj`; open it in FilmCraft. Media paths are relative
(`../.cache/...`), so run the build first. Every command that was sent is logged in
`filmcraft/pocketpharma-<format>.jsonl`, a `filmcraft-cli run` script that replays the edit from
this folder.
- Imports the footage and the AniCraft renders as 30 fps image sequences. The "indeterminate media
  timebase" preference is set to 30 during the import, then put back.
- A nested **"Téléphone"** sequence: shadow, the 7 app clips cut back to back with 8-frame cross
  dissolves, and the bezel on top.
- The main sequence: background with a slow push-in (scale keyframes), the AniCraft animations
  placed, scaled and faded per format, and the phone sequence nested with keyframed position
  (slide in and out) and scale (a push-in or pull-back on every feature) using continuous-Bézier
  easing.
- All texts are made with the FilmCraft text engine (Inter Bold, SemiBold and Regular). Each title
  is keyframed: it fades in while rising 36 px, then fades out.
- Music on A1. Sound effects on A2/A3, placed on every recorded tap and on the transitions, with
  clip gain.
- Export: `file.exportMedia` as H.264 High, two-pass VBR, AAC, loudness normalised to -16 LUFS
  (no ffmpeg post-processing needed: the files come out with faststart). Posters come from
  `filmcraft-cli render`, converted to JPEG with ImageMagick.

**ffmpeg** is used only for the README GIF. FilmCraft's own GIF export works, but it has no
palette or dither control, and the same 18 s excerpt came out at about 5 MB. The ffmpeg two-pass
palette (96 colours, Bayer dither, rectangle diff) gets it to about 1.6 MB. ffmpeg also runs
inside AniCraft and FilmCraft as their media back end, and ffprobe/ebur128 were used to check the
output.

### Limitations found (early versions of the tools)
- `filmcraft-cli run` reads its whole script before it runs anything, so a script cannot use the
  ids that commands return. `edit.py` therefore talks to `filmcraft-cli mcp` (JSON-RPC over
  stdio). `fcclient.py` is the small client.
- FilmCraft imports image sequences at the "indeterminate media timebase" preference (29.97 fps
  by default). `edit.py` switches it to 30 for the import and then restores it.
- AniCraft: `anicraft-cli run --save` and `new --out` refuse to overwrite an existing file, so the
  script deletes the old one first. `render-seq` always paints the stage colour, so transparent
  frames go through `export --format png-sequence --options '{"background":false}'`. A bitmap
  symbol scales about its top-left corner unless a transformation point is set
  (`modify.transformation_point`). `timeline.insert_frame` can make a layer one frame longer than
  asked, so exports are clamped with `--to`.

## Licences of every asset

| Asset | Source | Licence |
|---|---|---|
| App footage | Recorded from PocketPharma itself (this repository, demo data, fictitious people) | Project licence (see `LICENSE`) |
| App icon | `src-tauri/icons/icon.png` (this repository) | Project licence |
| Animations, background, phone bezel | Drawn for this video in AniCraft (`anicraft/`) | Project licence |
| Music and sound effects | Synthesised from scratch by `music.py`, with no samples (D major, 100 BPM, D-A-Bm-G) | Project licence; no third-party rights |
| Font | Inter, shipped with FilmCraft (`assets/fonts/Inter-*.ttf`) | SIL Open Font License 1.1 (glyphs rendered into the video; the font is not redistributed) |
| Tools | AniCraft, FilmCraft, ffmpeg, ImageMagick, Playwright, Chrome | Used as tools; no third-party media in the output |
