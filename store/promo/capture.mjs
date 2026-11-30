// Captures the 7 promo screens of the real app (demo data) for every locale.
// Prerequisite: the dev server runs on http://localhost:1422 (see README.md).
// Usage: node capture.mjs [fr-FR en-US ...]   (default: all locales)
// Output: .cache/raw/<locale>/<n>.png  (412 x 915 CSS px, device scale 3)
import { chromium } from 'playwright-core';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const BASE = process.env.PP_URL || 'http://localhost:1422/';
const SCALE = Number(process.env.PP_SCALE || 3);
// Fixed clock: the morning dose is taken, the next ones are still to take.
const NOW = process.env.PP_NOW || '2026-12-02T12:40:00+01:00';
const PIN = '482913';
const LOCALES = process.argv.slice(2).length ? process.argv.slice(2)
  : ['fr-FR', 'en-US', 'nl-NL', 'de-DE', 'it-IT', 'pt-PT', 'es-ES'];

function dict(locale) {
  const lang = locale.slice(0, 2);
  return JSON.parse(fs.readFileSync(path.join(ROOT, 'crates/pp-core/locales', `${lang}.json`), 'utf8'));
}

async function open(browser, locale, query) {
  const ctx = await browser.newContext({
    viewport: { width: 412, height: 915 }, deviceScaleFactor: SCALE, locale,
    colorScheme: 'light', timezoneId: 'Europe/Brussels',
  });
  const page = await ctx.newPage();
  await page.clock.setFixedTime(new Date(NOW));
  page.on('pageerror', e => console.log('  pageerror', e.message));
  await page.goto(BASE + query);
  await page.waitForSelector('.main', { timeout: 180000 });
  await page.waitForTimeout(900);
  return { ctx, page };
}

const tab = (page, i) => page.locator('.bottom-nav .tab').nth(i).click().then(() => page.waitForTimeout(500));
async function top(page) {
  await page.evaluate(() => { window.scrollTo(0, 0); document.querySelectorAll('.main').forEach(m => (m.scrollTop = 0)); });
  await page.waitForTimeout(200);
}
async function scrollTo(page, locator, offset = 16) {
  await locator.first().evaluate((e, o) => { e.scrollIntoView({ block: 'start' }); window.scrollBy(0, -o); }, offset);
  await page.waitForTimeout(300);
}

async function captureLocale(browser, locale) {
  const T = dict(locale);
  const out = path.join(HERE, '.cache/raw', locale);
  fs.mkdirSync(out, { recursive: true });
  const shot = async (page, n) => {
    await page.waitForTimeout(400);
    await page.screenshot({ path: path.join(out, `${n}.png`) });
    console.log(`  ${locale} ${n}`);
  };
  const { ctx, page } = await open(browser, locale, '?demo');
  const btn = text => page.locator('button', { hasText: text });

  // 1. Today
  await shot(page, 1);
  // 2. Cabinet
  await tab(page, 1); await shot(page, 2);
  // 3. Medicine card (syrup: bottle illustration)
  await page.locator('.list-btn', { hasText: /Amox/ }).first().click(); await page.waitForTimeout(500);
  await top(page); await shot(page, 3);
  // 4. Quick-add treatment for Emma: 2 drops twice a day for 7 days
  await tab(page, 2); await top(page);
  await page.locator(`[aria-label="${T['treat.new']}"]`).click(); await page.waitForTimeout(400);
  await page.locator('.chip', { hasText: 'Emma' }).click(); await page.waitForTimeout(200);
  const saline = page.locator('.list-btn', { hasText: /physiolog|Saline|Kochsalz|fisiol|Fysiolog/i }).first();
  await saline.click(); await page.waitForTimeout(800);
  await page.fill('#tr-dose', '2');
  await page.locator('.chip', { hasText: /^\s*(✓\s*)?2×\s*$/ }).first().click();
  await page.locator('.chip', { hasText: T['treat.days_short'].replace('{n}', '7') }).first().click();
  // Hide the other medicines of the picker so that person, medicine and schedule fit on one screen.
  await page.evaluate(() => document.querySelectorAll('.list-btn').forEach(b => {
    if (!/physiolog|Saline|Kochsalz|fisiol|Fysiolog/i.test(b.innerText)) (b.closest('li') || b).style.display = 'none';
  }));
  await page.waitForTimeout(300);
  await scrollTo(page, page.locator('.chip', { hasText: 'Emma' }), 60);
  await shot(page, 4);
  await page.locator('button', { hasText: T['common.cancel'] }).first().click().catch(() => {});
  // 5. Symptom helper: headache -> red flags + "in your cabinet"
  await tab(page, 3); await top(page);
  await page.locator('.chip', { hasText: T['sym.headache'] }).first().click(); await page.waitForTimeout(700);
  await scrollTo(page, page.getByText(T['sym.red_flags'], { exact: true }), 62);
  await shot(page, 5);
  await page.locator('.chip', { hasText: T['sym.headache'] }).first().click();
  // 6. Share with a professional: anonymised code + QR
  await top(page); await tab(page, 4);
  await page.locator('.list-btn').nth(3).click(); await page.waitForTimeout(400);
  await btn(T['share.generate']).first().click(); await page.waitForTimeout(900);
  await btn(T['common.qr']).first().click(); await page.waitForTimeout(600);
  // Show only the first lines of the (long) code so the QR fits on screen.
  await page.addStyleTag({ content: '.kbd-code{max-height:4.2em!important;overflow:hidden!important}' });
  await scrollTo(page, page.getByText(T['share.with_pro'], { exact: true }), 66);
  await shot(page, 6);
  // 7. Privacy: set a PIN, then show the security settings
  await top(page); await tab(page, 0); await tab(page, 4);
  await page.locator('.list-btn').nth(4).click(); await page.waitForTimeout(400);
  await btn(T['lock.change']).first().click(); await page.waitForTimeout(400);
  await page.fill('#sec-1', PIN); await page.fill('#sec-2', PIN);
  await page.locator('.modal button[type=submit]').click();
  await page.waitForTimeout(3000);
  await page.locator('.modal').waitFor({ state: 'detached', timeout: 20000 }).catch(() => console.log('  modal still open'));
  await scrollTo(page, page.locator('h2', { hasText: T['settings.security'] }), 70);
  await shot(page, 7);
  await ctx.close();
}

const browser = await chromium.launch({ channel: 'chrome', headless: true });
for (const l of LOCALES) await captureLocale(browser, l);
await browser.close();
