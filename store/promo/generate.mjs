// Renders the store and README promo images from the captures in .cache/raw
// (made by capture.mjs) and the captions in captions.json.
// Usage: node generate.mjs [fr-FR en-US ...]   (default: all locales in captions.json)
// Needs ImageMagick (`magick`) to flatten the PNGs (stores refuse alpha channels).
import { chromium } from 'playwright-core';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const RAW = path.join(HERE, '.cache/raw');
const TEMPLATE = pathToFileURL(path.join(HERE, 'templates/promo.html')).href;
const ICON = pathToFileURL(path.join(ROOT, 'src-tauri/icons/icon.png')).href;
const ICON_OPAQUE = path.join(ROOT, 'src-tauri/icons/ios/AppIcon-512@2x.png');
const BG = '#25836f';
// Store images: JPEG quality 85 keeps the 7 locales x 21 screenshots under ~40 MB.
// PP_FORMAT=png writes lossless 24-bit PNGs instead (about 4x larger).
const STORE_EXT = process.env.PP_FORMAT === 'png' ? 'png' : 'jpg';
const JPEG_QUALITY = process.env.PP_JPEG_QUALITY || '85';

const captions = JSON.parse(fs.readFileSync(path.join(HERE, 'captions.json'), 'utf8'));
const LOCALES = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(captions).filter(k => !k.startsWith('_'));
const raw = (locale, n) => pathToFileURL(path.join(RAW, locale, `${n}.png`)).href;

const browser = await chromium.launch({ channel: 'chrome', headless: true });

async function render(promo, out, { quantize = false } = {}) {
  const ctx = await browser.newContext({ viewport: { width: promo.w, height: promo.h }, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  await page.addInitScript(p => { window.PROMO = p; }, promo);
  await page.goto(TEMPLATE);
  await page.evaluate(() => window.__ready);
  await page.waitForTimeout(150);
  const warn = await page.evaluate(() => window.__overflow);
  if (warn) console.warn(`  ! ${path.relative(ROOT, out)}: ${warn}`);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  const tmp = out + '.tmp.png';
  await page.screenshot({ path: tmp });
  await ctx.close();
  // Flatten: 24-bit RGB, no alpha channel.
  const flat = [tmp, '-background', BG, '-alpha', 'remove', '-alpha', 'off', '-strip'];
  if (out.endsWith('.jpg')) execFileSync('magick', [...flat, '-quality', JPEG_QUALITY, out]);
  else execFileSync('magick', [...flat, `PNG24:${out}`]);
  fs.rmSync(tmp);
  if (quantize) {
    // Palette PNG without transparency (pngquant keeps it opaque because the input is opaque).
    try { execFileSync('pngquant', ['--force', '--skip-if-larger', '--quality=80-95', '--speed=1', '--output', out, out]); } catch { /* keep the 24-bit file */ }
  }
  console.log('  ' + path.relative(ROOT, out));
}

for (const locale of LOCALES) {
  const c = captions[locale];
  if (!fs.existsSync(path.join(RAW, locale, '7.png'))) { console.warn(`skip ${locale}: run capture.mjs first`); continue; }
  console.log(locale);
  for (let n = 1; n <= 7; n++) {
    const s = c.screens[n - 1];
    const base = { kind: 'screen', title: s.title, subtitle: s.subtitle, src: raw(locale, n) };
    await render({ ...base, w: 1080, h: 1920 }, path.join(ROOT, 'store/play/graphics', locale, `phone-${n}.${STORE_EXT}`));
    await render({ ...base, w: 1320, h: 2868 }, path.join(ROOT, 'store/apple/screenshots', locale, `iphone-6.9-${n}.${STORE_EXT}`));
    await render({ ...base, w: 2064, h: 2752 }, path.join(ROOT, 'store/apple/screenshots', locale, `ipad-13-${n}.${STORE_EXT}`));
  }
  await render({ kind: 'feature', w: 1024, h: 500, tagline: c.tagline, badges: c.badges, icon: ICON, src: raw(locale, 2) },
    path.join(ROOT, 'store/play/graphics', locale, `feature-graphic.${STORE_EXT}`));
}

// Play icon: opaque full-bleed icon, 512 x 512.
execFileSync('magick', [ICON_OPAQUE, '-resize', '512x512', '-strip', `PNG24:${path.join(ROOT, 'store/play/graphics/icon-512.png')}`]);
console.log('  store/play/graphics/icon-512.png');

// README (French).
if (fs.existsSync(path.join(RAW, 'fr-FR', '7.png'))) {
  const fr = captions['fr-FR'];
  await render({ kind: 'banner', w: 1600, h: 640, tagline: fr.tagline, badges: fr.badges, icon: ICON,
    srcs: [raw('fr-FR', 2), raw('fr-FR', 1), raw('fr-FR', 3)] }, path.join(ROOT, 'docs/assets/promo/banner.png'), { quantize: true });
  const pick = [1, 2, 4, 5, 6];
  await render({ kind: 'showcase', w: 2000, h: 930, icon: ICON,
    items: pick.map(n => ({ title: fr.screens[n - 1].title, src: raw('fr-FR', n) })) },
    path.join(ROOT, 'docs/assets/promo/showcase-fr.png'), { quantize: true });
}

await browser.close();
