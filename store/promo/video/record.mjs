// Records the app footage of the promotional video from the REAL app running on demo data.
// Prerequisite: the dev server runs on http://localhost:1423 (debug build, see README.md).
// Usage: node record.mjs [clip ...]   (default: every clip)
// Output: .cache/footage/<clip>/frame_00001.png ... (412 x 915 CSS px at device scale 2,
//         30 frames per second of video; held frames are hard links, so they cost no space).
//
// Every frame is captured deterministically (scroll positions, typing and the tap ripple are
// stepped frame by frame) instead of recording the screen in real time: the result is smooth,
// sharp and identical from one run to the next.
import { chromium } from 'playwright-core';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const BASE = process.env.PP_URL || 'http://localhost:1423/';
const SCALE = Number(process.env.PP_SCALE || 2);
const NOW = process.env.PP_NOW || '2026-12-02T12:40:00+01:00';
const OUT = path.join(HERE, '.cache/footage');
const DEBUG = !!process.env.PP_DEBUG;

const ease = t => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

class Recorder {
  constructor(page, name) {
    this.page = page; this.n = 0; this.last = null; this.taps = [];
    this.dir = path.join(OUT, name);
    fs.rmSync(this.dir, { recursive: true, force: true });
    fs.mkdirSync(this.dir, { recursive: true });
  }
  file(i) { return path.join(this.dir, `frame_${String(i).padStart(5, '0')}.png`); }
  // Captures one new frame, then holds it for `hold` frames in total.
  async frame(hold = 1) {
    this.n += 1;
    await this.page.screenshot({ path: this.file(this.n) });
    this.last = this.file(this.n);
    await this.hold(hold - 1);
  }
  async hold(frames) {
    for (let i = 0; i < frames; i++) { this.n += 1; fs.linkSync(this.last, this.file(this.n)); }
  }
  seconds() { return (this.n / 30).toFixed(2); }
}

async function open(browser, query = '?demo') {
  const ctx = await browser.newContext({
    viewport: { width: 412, height: 915 }, deviceScaleFactor: SCALE, locale: 'fr-FR',
    colorScheme: 'light', timezoneId: 'Europe/Brussels',
  });
  const page = await ctx.newPage();
  await page.clock.setFixedTime(new Date(NOW));
  page.on('pageerror', e => console.log('  pageerror', e.message));
  await page.goto(BASE + query);
  await page.waitForSelector('.main', { timeout: 300000 });
  await page.waitForTimeout(1200);
  // Tap ripple drawn by the recorder (not part of the app), hidden scrollbars, no caret blink.
  await page.addStyleTag({ content: `
    #pp-tap{position:fixed;left:0;top:0;width:64px;height:64px;margin:-32px 0 0 -32px;border-radius:50%;
      pointer-events:none;z-index:2147483647;opacity:0;background:rgba(32,115,102,.28);
      box-shadow:0 0 0 3px rgba(255,255,255,.95),0 2px 10px rgba(0,0,0,.25)}
    ::-webkit-scrollbar{display:none} *{caret-color:transparent!important}` });
  await page.evaluate(() => { const d = document.createElement('div'); d.id = 'pp-tap'; document.body.appendChild(d); });
  return { ctx, page };
}

async function setTap(page, x, y, scale, opacity) {
  await page.evaluate(([x, y, s, o]) => {
    const d = document.getElementById('pp-tap');
    d.style.left = `${x}px`; d.style.top = `${y}px`; d.style.opacity = o; d.style.transform = `scale(${s})`;
  }, [x, y, scale, opacity]);
}

// Shows a finger tap on the element (ripple in, click, ripple out), frame by frame.
async function tap(rec, locator, { settle = 500, after = 6 } = {}) {
  const el = locator.first();
  await el.scrollIntoViewIfNeeded();
  const box = await el.boundingBox();
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  const IN = [[0.5, 0.35], [0.75, 0.75], [0.9, 1], [0.95, 1]];
  for (const [s, o] of IN) { await setTap(rec.page, x, y, s, o); await rec.frame(1); }
  await el.click();
  rec.taps.push(rec.n);  // frame (0-based) at which the finger touches: a click sound goes there
  await rec.page.waitForTimeout(settle);
  const OUTF = [[1.05, 0.8], [1.2, 0.55], [1.35, 0.3], [1.5, 0.1]];
  for (const [s, o] of OUTF) { await setTap(rec.page, x, y, s, o); await rec.frame(1); }
  await setTap(rec.page, x, y, 1, 0);
  await rec.frame(after);
}

async function scrollY(page) {
  return page.evaluate(() => window.scrollY);
}

// Smooth scroll of the window to `to` (px) over `frames` frames.
async function scrollTo(rec, to, frames) {
  const from = await scrollY(rec.page);
  for (let i = 1; i <= frames; i++) {
    const y = from + (to - from) * ease(i / frames);
    await rec.page.evaluate(v => window.scrollTo(0, v), y);
    await rec.frame(1);
  }
}

async function targetY(page, locator, offset) {
  return locator.first().evaluate((e, o) => Math.max(0, e.getBoundingClientRect().top + window.scrollY - o), offset);
}

async function typeText(rec, locator, text, perChar = 3) {
  const el = locator.first();
  await el.focus();
  for (const ch of text) {
    await el.press(ch === ' ' ? 'Space' : ch);
    await rec.page.waitForTimeout(160);
    await rec.frame(perChar);
  }
}

const tab = async (page, i) => { await page.locator('.bottom-nav .tab').nth(i).click(); await page.waitForTimeout(500); };
const btn = (page, text) => page.locator('button', { hasText: text });

const CLIPS = {
  // 1. Add a medicine from the official catalogue (the scan button is on the same form).
  async add(rec) {
    const p = rec.page;
    await tab(p, 1); await rec.frame(14);
    await tap(rec, p.locator('[aria-label="Ajouter un médicament"]'), { settle: 700, after: 14 });
    await tap(rec, p.getByText('Rechercher dans le catalogue officiel'), { settle: 400, after: 4 });
    await typeText(rec, p.locator('input[aria-label="Rechercher dans le catalogue officiel"]'), 'ibupro', 3);
    await p.waitForTimeout(600); await rec.frame(10);
    await tap(rec, p.locator('details .list-btn').first(), { settle: 800, after: 4 });
    await scrollTo(rec, Math.max(0, (await targetY(p, p.locator('#item-name'), 140))), 14);
    await rec.frame(40);
  },
  // 2. Cabinet: expiry and stock badges, then the "expiring soon" filter.
  async cabinet(rec) {
    const p = rec.page;
    await tab(p, 1); await rec.frame(14);
    await scrollTo(rec, 330, 34); await rec.frame(8);
    await scrollTo(rec, 0, 22); await rec.frame(2);
    await tap(rec, p.locator('.chip', { hasText: 'Bientôt périmés' }), { settle: 500, after: 50 });
  },
  // 3. Quick-add a treatment: 2 drops twice a day for 7 days, for Emma.
  async treatment(rec) {
    const p = rec.page;
    await tab(p, 2);
    await p.locator('[aria-label="Nouveau traitement"]').click(); await p.waitForTimeout(500);
    // Keep only the saline in the medicine picker so that the whole form fits on one screen.
    await p.evaluate(() => document.querySelectorAll('.list-btn').forEach(b => {
      if (!/physiolog/i.test(b.innerText)) (b.closest('li') || b).style.display = 'none';
    }));
    await p.evaluate(() => window.scrollTo(0, 0));
    await rec.frame(10);
    await tap(rec, p.locator('.chip', { hasText: 'Emma' }), { settle: 300, after: 3 });
    await tap(rec, p.locator('.list-btn', { hasText: /physiolog/i }), { settle: 700, after: 3 });
    const y = await targetY(p, p.locator('.chip', { hasText: 'Emma' }), 60);
    await scrollTo(rec, y, 14);
    await tap(rec, p.locator('#tr-dose'), { settle: 200, after: 1 });
    await p.fill('#tr-dose', ''); await typeText(rec, p.locator('#tr-dose'), '2', 4);
    await tap(rec, p.locator('.chip', { hasText: /^\s*(✓\s*)?2×\s*$/ }), { settle: 300, after: 3 });
    await tap(rec, p.locator('.chip', { hasText: '7 j' }), { settle: 300, after: 40 });
  },
  // 4. Today: mark the 13:00 dose as taken.
  async today(rec) {
    const p = rec.page;
    await rec.frame(16);
    await scrollTo(rec, await targetY(p, p.getByText('Prises du jour', { exact: true }), 20), 18);
    await rec.frame(6);
    await tap(rec, p.locator('button', { hasText: /^\s*Pris\s*$/ }).nth(0), { settle: 700, after: 40 });
  },
  // 5. Self-medication helper: headache -> warning signs and "in your cabinet".
  async symptoms(rec) {
    const p = rec.page;
    await tab(p, 3); await rec.frame(8);
    await scrollTo(rec, await targetY(p, p.locator('.chip', { hasText: 'Mal de tête' }), 300), 18);
    await tap(rec, p.locator('.chip', { hasText: 'Mal de tête' }), { settle: 800, after: 6 });
    await scrollTo(rec, await targetY(p, p.locator('.chip', { hasText: 'Mal de tête' }), 160), 10);
    await rec.frame(6);
    await scrollTo(rec, await targetY(p, p.getByText('Consultez rapidement un médecin si', { exact: true }), 80), 30);
    await rec.frame(40);
  },
  // 6. Share with a professional: anonymised code + QR.
  async share(rec) {
    const p = rec.page;
    await tab(p, 4);
    await p.locator('.list-btn').nth(3).click(); await p.waitForTimeout(500);
    await rec.frame(12);
    await tap(rec, btn(p, 'Générer le code').first(), { settle: 900, after: 8 });
    await p.addStyleTag({ content: '.kbd-code{max-height:4.2em!important;overflow:hidden!important}' });
    await tap(rec, btn(p, 'QR').first(), { settle: 700, after: 2 });
    await scrollTo(rec, await targetY(p, p.getByText('Envoyer mon armoire à un professionnel', { exact: false }), 66), 18);
    await rec.frame(40);
  },
  // 7. Household sharing and device transfer.
  async household(rec) {
    const p = rec.page;
    await tab(p, 4);
    await p.locator('.list-btn').nth(3).click(); await p.waitForTimeout(500);
    await p.evaluate(y => window.scrollTo(0, y), await targetY(p, p.getByText('Partager avec mon foyer', { exact: true }), 120));
    await rec.frame(14);
    await scrollTo(rec, await targetY(p, p.getByText('Transfert vers un nouvel appareil', { exact: true }), 260), 40);
    await rec.frame(36);
  },
};

const wanted = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(CLIPS);
const TAIL = 24;  // extra frames at the end of every clip: handles for the transitions
const tapsFile = path.join(OUT, 'taps.json');
const taps = fs.existsSync(tapsFile) ? JSON.parse(fs.readFileSync(tapsFile, 'utf8')) : {};
const browser = await chromium.launch({ channel: 'chrome', headless: true });
for (const name of wanted) {
  const { ctx, page } = await open(browser);
  const rec = new Recorder(page, name);
  await CLIPS[name](rec);
  await rec.hold(TAIL);
  taps[name] = rec.taps;
  fs.writeFileSync(tapsFile, JSON.stringify(taps, null, 1));
  console.log(`  ${name}: ${rec.n} frames (${rec.seconds()} s)`);
  if (DEBUG) await page.screenshot({ path: path.join(OUT, `${name}-last.png`) });
  await ctx.close();
}
await browser.close();
