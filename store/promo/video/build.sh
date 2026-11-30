#!/usr/bin/env bash
# Regenerates the PocketPharma promotional video (9:16 and 16:9) from scratch:
# app footage (Playwright, real app on demo data) -> AniCraft animations -> original music ->
# FilmCraft edit and export -> posters and README GIF.
#
# Usage: store/promo/video/build.sh            (everything)
#        SKIP_RECORD=1 store/promo/video/build.sh   (reuse the recorded footage in .cache)
# Requirements: see README.md (Node 20+, Chrome, Trunk, anicraft-cli, filmcraft-cli, ffmpeg, magick).
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
PORT="${PP_PORT:-1423}"
export PP_URL="${PP_URL:-http://localhost:$PORT/}"
CACHE="$HERE/.cache"
TRUNK_PID=""

cleanup() {
  if [[ -n "$TRUNK_PID" ]]; then
    kill "$TRUNK_PID" 2>/dev/null || true
    wait "$TRUNK_PID" 2>/dev/null || true
    rm -rf "$ROOT/target-video"
  fi
}
trap cleanup EXIT

cd "$HERE"
mkdir -p "$CACHE"

# 1. App footage (debug build: ?demo only exists in debug builds).
if [[ -z "${SKIP_RECORD:-}" ]]; then
  if ! curl -sf "$PP_URL" >/dev/null; then
    echo "== starting the dev server on port $PORT (debug build)"
    (cd "$ROOT/crates/pp-ui" && CARGO_TARGET_DIR="$ROOT/target-video" trunk serve --port "$PORT" \
      >"$CACHE/trunk.log" 2>&1) &
    TRUNK_PID=$!
    for _ in $(seq 1 600); do curl -sf "$PP_URL" >/dev/null && break; sleep 1; done
  fi
  [[ -d ../node_modules/playwright-core ]] || (cd .. && npm install)
  echo "== recording the app"
  node record.mjs
fi

# 2. AniCraft: documents (anicraft/*.anicraft) and their renders (.cache/ani).
echo "== AniCraft"
python3 anicraft_scenes.py

# 3. Original music and sound effects, as long as the edit.
echo "== music"
TOTAL="$(python3 -c 'import edit; print(edit.TOTAL)')"
python3 music.py "$TOTAL" "$CACHE/audio"

# 4. FilmCraft: projects (filmcraft/*.fcproj, replay scripts *.jsonl) and H.264 exports.
for fmt in 9x16 16x9; do
  echo "== FilmCraft $fmt"
  python3 edit.py "$fmt"
  # Poster: a Program frame rendered by FilmCraft (logo and tagline), as JPEG.
  filmcraft-cli --project "filmcraft/pocketpharma-$fmt.fcproj" render --seconds 5.3 --out "$CACHE/poster-$fmt.png"
  magick "$CACHE/poster-$fmt.png" -quality 88 "pocketpharma-pub-$fmt-poster.jpg"
done

# 5. README preview GIF (18 s excerpt of the 16:9 film). FilmCraft exports GIF too, but without
#    palette control its GIF is about 4x larger, so ffmpeg's two-pass palette is used here.
echo "== README GIF"
ffmpeg -v error -y -ss 3 -t 18 -i pocketpharma-pub-16x9.mp4 \
  -vf "fps=8,scale=480:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
  -loop 0 "$ROOT/docs/assets/promo/video-preview.gif"

ls -lh pocketpharma-pub-*.mp4 pocketpharma-pub-*-poster.jpg "$ROOT/docs/assets/promo/video-preview.gif"
