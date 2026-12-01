// Generates the Android launcher icons from assets/brand/*.svg (renders with headless Chrome).
// Usage: node scripts/android-icons.mjs   (playwright-core from store/promo/node_modules)
// Output: src-tauri/gen/android/app/src/main/res/mipmap-*/ and mipmap-anydpi-v26/
//   adaptive icon = background (gradient) + foreground (artwork in the 66 % safe zone) + monochrome (themed icons)
//   legacy ic_launcher.png (rounded square) and ic_launcher_round.png (circle) for Android < 8.
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(path.join(ROOT, 'store/promo/package.json'));
const { chromium } = require('playwright-core');
const RES = path.join(ROOT, 'src-tauri/gen/android/app/src/main/res');
const brand = f => fs.readFileSync(path.join(ROOT, 'assets/brand', f), 'utf8');

const DENSITIES = { mdpi: 1, hdpi: 1.5, xhdpi: 2, xxhdpi: 3, xxxhdpi: 4 };
const fg = brand('icon-foreground.svg');
const mono = brand('icon-monochrome.svg');
const full = brand('icon-maskable.svg'); // gradient full-bleed + artwork
const bg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#1f6f63"/><stop offset="1" stop-color="#2f9d89"/></linearGradient></defs><rect width="1024" height="1024" fill="url(#bg)"/></svg>`;

async function render(page, svg, size, clip) {
  const radius = clip === 'circle' ? '50%' : clip === 'square' ? '22%' : '0';
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<html><body style="margin:0;background:transparent">
    <div style="width:${size}px;height:${size}px;border-radius:${radius};overflow:hidden">
      <img style="width:100%;height:100%;display:block" src="data:image/svg+xml;base64,${Buffer.from(svg).toString('base64')}">
    </div></body></html>`);
  await page.waitForTimeout(50);
  return page.screenshot({ omitBackground: true, clip: { x: 0, y: 0, width: size, height: size } });
}

const browser = await chromium.launch({ channel: 'chrome' });
const page = await browser.newPage();
for (const [d, k] of Object.entries(DENSITIES)) {
  const dir = path.join(RES, `mipmap-${d}`);
  fs.mkdirSync(dir, { recursive: true });
  const a = Math.round(108 * k), l = Math.round(48 * k);
  fs.writeFileSync(path.join(dir, 'ic_launcher_foreground.png'), await render(page, fg, a));
  fs.writeFileSync(path.join(dir, 'ic_launcher_background.png'), await render(page, bg, a));
  fs.writeFileSync(path.join(dir, 'ic_launcher_monochrome.png'), await render(page, mono, a));
  fs.writeFileSync(path.join(dir, 'ic_launcher.png'), await render(page, full, l, 'square'));
  fs.writeFileSync(path.join(dir, 'ic_launcher_round.png'), await render(page, full, l, 'circle'));
  console.log(d, a, l);
}
await browser.close();

const adaptive = `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background"/>
    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
`;
const any = path.join(RES, 'mipmap-anydpi-v26');
fs.mkdirSync(any, { recursive: true });
fs.writeFileSync(path.join(any, 'ic_launcher.xml'), adaptive);
fs.writeFileSync(path.join(any, 'ic_launcher_round.xml'), adaptive);
console.log('adaptive icon written');
