// The docs' pictures of the server's pages in Chromium, from the seeded demo (signed in as sam)
// and from a fresh server for its first run. clips.example.com, the demo's public name, is routed
// to the demo. Each shot lands under <out> at its path under docs/, as taken: put() in lib.sh
// brings it to 256 colours.
// node web.mjs <demo> <demo.json> <out> [--fresh <url> --code <setup code>] [--upload <file>] [name ...]
import { launch } from '../browser/browsers.mjs';
import { signInContext } from '../browser/session.mjs';
import { picker } from './names.mjs';
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const args = process.argv.slice(2);
const opt = (n) => (args.includes(n) ? args[args.indexOf(n) + 1] : null);
const [live, stateFile, out, ...names] = args.filter((a, i) => !a.startsWith('--') && !(i > 0 && args[i - 1].startsWith('--')));
const want = picker(names);
const state = JSON.parse(readFileSync(stateFile, 'utf8'));
const ids = state.ids;
let failed = 0;
const check = (ok, what) => { if (!ok) { console.log('FAIL', what); failed++; } };
// a job the run started (a collection's link makes one) would show as "Jobs 1" in the header
const quiet = async (p) => {
  for (let n = 0; n < 240; n++) {
    const c = await p.evaluate(async () => (await fetch('/api/jobs/counts')).json()).catch(() => ({}));
    if (!c.queued && !c.running) return;
    await p.waitForTimeout(500);
  }
};
const shot = async (target, name, o = {}) => {
  const page = typeof target.page === 'function' ? target.page() : target;
  if (!/\/(signin|setup|s\/)/.test(page.url())) {
    await quiet(page);
    // the header's count follows the jobs a moment later
    await page.waitForTimeout(1500);
  }
  mkdirSync(dirname(join(out, name)), { recursive: true });
  await target.screenshot({ path: join(out, name), ...o });
  console.log('shot', name);
};
const publicUrl = 'https://clips.example.com';
const toDemo = (c) => c.route(`${publicUrl}/**`, async (route) => {
  route.fulfill({ response: await route.fetch({ url: route.request().url().replace(publicUrl, live) }) });
});
const settle = (p) => p.waitForFunction(() => [...document.images].every((i) => i.complete), null, { timeout: 15000 }).catch(() => {});
const panelOf = (l) => l.locator('xpath=ancestor::div[contains(@class,"panel")][1]');

const browser = await launch('chromium');
const context = async (width = 1280, height = 800, signedIn = true) => {
  const c = await browser.newContext({ viewport: { width, height }, locale: 'en-US', timezoneId: 'UTC' });
  await toDemo(c);
  if (signedIn) await signInContext(c, live);
  return c;
};

// a fresh server's first run: the setup code, then the steps that show something of this server
const first = ['setup/img/server-first-admin.png', 'setup/img/server-setup-1-welcome.png', 'setup/img/server-setup-2-folders.png',
  'setup/img/server-setup-3-hardware.png', 'setup/img/server-setup-6-done.png'];
if (opt('--fresh') && first.some(want)) {
  const fresh = opt('--fresh');
  const c = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: 'en-US', timezoneId: 'UTC' });
  const p = await c.newPage();
  await p.goto(`${fresh}/signin`, { waitUntil: 'networkidle' });
  await p.fill('input[name=code]', opt('--code'));
  await p.fill('input[name=name]', 'sam');
  await p.fill('input[name=password]', 'a long enough password');
  await shot(p, first[0]);
  await Promise.all([p.waitForURL(/\/setup/), p.click('button[type=submit]')]);
  for (const [step, name] of [[1, 'welcome'], [2, 'folders'], [3, 'hardware'], [6, 'done']]) {
    await p.goto(`${fresh}/setup?step=${step}`, { waitUntil: 'networkidle' });
    await p.waitForTimeout(500);
    await shot(p, `setup/img/server-setup-${step}-${name}.png`);
  }
  await c.close();
}

const c = await context();
const p = await c.newPage();
p.on('pageerror', (e) => check(false, `page error: ${e.message}`));
const clip = async (name) => {
  await p.goto(`${live}/clips/${ids[name]}`, { waitUntil: 'networkidle' });
  await settle(p);
};

if (want('setup/img/library.png')) {
  await p.goto(`${live}/`, { waitUntil: 'networkidle' });
  await settle(p);
  await shot(p, 'setup/img/library.png');
}
if (want('img/hero.png')) {
  const h = await context(1440, 900);
  const hp = await h.newPage();
  await hp.goto(`${live}/`, { waitUntil: 'networkidle' });
  await settle(hp);
  await shot(hp, 'img/hero.png');
  await h.close();
}
if (want('setup/img/server-status.png')) {
  await p.goto(`${live}/status`, { waitUntil: 'networkidle' });
  await shot(p, 'setup/img/server-status.png');
}
if (want('setup/img/clip-new-link.png')) {
  await clip('xon-catharsis-cap');
  await p.click('#new-link');
  await p.waitForSelector('dialog[open]');
  await p.fill('#link-form input[name=label]', 'for the clan');
  await shot(p, 'setup/img/clip-new-link.png');
  await p.click('#link-cancel');
}
if (want('img/share-page.png')) {
  const anon = await context(1280, 800, false);
  const s = await anon.newPage();
  await s.goto(`${live}/s/${state.shares['xon-catharsis-cap']}`, { waitUntil: 'networkidle' });
  await settle(s);
  check(await s.locator('meta[property="og:video"]').count() > 0, 'the share page carries og:video');
  await shot(s, 'img/share-page.png');
  await anon.close();
}
if (want('img/share-dialog.png') || want('img/editor-versions.png')) {
  await clip('xon-solarium-run');
  await p.click('#new-link');
  await p.fill('#link-form input[name=label]', 'for the squad');
  if (want('img/share-dialog.png')) await shot(p, 'img/share-dialog.png');
  await p.click('#link-cancel');
  if (want('img/editor-versions.png')) {
    await p.locator('#versions').scrollIntoViewIfNeeded();
    await shot(panelOf(p.locator('#versions')), 'img/editor-versions.png');
  }
}
if (want('img/collection-link.png')) {
  await p.goto(`${live}/collections/${state.collections['Best of the week']}`, { waitUntil: 'networkidle' });
  if (await p.locator('#set-link .copy').count() === 0) {
    await p.click('#set-link-make');
    await p.waitForSelector('#set-link .copy');
  }
  await settle(p);
  await shot(p, 'img/collection-link.png');
}
if (want('img/shares-page.png')) {
  await p.goto(`${live}/shares?state=active`, { waitUntil: 'networkidle' });
  await settle(p);
  await shot(p, 'img/shares-page.png');
}
if (want('img/editor-trim.png')) {
  await clip('stk-bf-start');
  await p.locator('#edit').scrollIntoViewIfNeeded();
  await p.fill('#t-start', '0:05.00');
  await p.press('#t-start', 'Enter');
  await p.waitForFunction(() => !/nothing selected yet/.test(document.querySelector('#plan')?.textContent || ''));
  await shot(p.locator('#edit'), 'img/editor-trim.png');
}
if (want('img/editor-audio-tracks.png')) {
  await clip('xon-afterslime-massacre');
  await p.locator('#edit').scrollIntoViewIfNeeded();
  const mic = p.getByRole('switch', { name: 'Mute Microphone' });
  if (await mic.count()) await mic.click();
  await p.waitForTimeout(500);
  check(await p.locator('#tracks [data-track]').count() === 3, 'a row per track');
  await shot(p.locator('#edit'), 'img/editor-audio-tracks.png');
}
if (want('img/send-panel.png')) {
  await clip('xon-afterslime-massacre');
  const send = panelOf(p.locator('h2', { hasText: 'Send' }));
  await send.scrollIntoViewIfNeeded();
  await shot(send, 'img/send-panel.png');
}
if (want('img/editor-picture.png')) {
  await clip('0ad-city');
  await p.selectOption('#reframe', 'tall');
  await p.waitForTimeout(400);
  const x = p.locator('#reframe-x');
  if (await x.count()) { await x.fill('0.7'); await x.dispatchEvent('input'); }
  await p.waitForTimeout(600);
  await p.evaluate(() => window.scrollTo(0, 0));
  await shot(p, 'img/editor-picture.png');
}
if (want('img/select-bar.png')) {
  await p.goto(`${live}/`, { waitUntil: 'networkidle' });
  await settle(p);
  await p.click('#select-btn');
  const cards = p.locator('.card');
  for (const i of [4, 5, 7]) await cards.nth(i).locator('.card-link').click();
  await p.waitForTimeout(500);
  await p.evaluate(() => window.scrollTo(0, 260));
  await p.mouse.move(1275, 70);
  await p.waitForTimeout(800);
  await shot(p, 'img/select-bar.png');
}
if (want('img/montage-editor.png')) {
  await p.goto(`${live}/montage?from=${state.montage}`, { waitUntil: 'networkidle' });
  await settle(p);
  await p.waitForTimeout(800);
  await shot(p, 'img/montage-editor.png');
}
if (opt('--upload') && want('setup/img/upload.png')) {
  const u = await (await context()).newPage();
  await u.goto(`${live}/upload`, { waitUntil: 'networkidle' });
  await u.setInputFiles('#file', opt('--upload'));
  await u.waitForFunction(() => document.querySelector('[data-job]')?.textContent === 'ready', null, { timeout: 300000 });
  await shot(u, 'setup/img/upload.png');
}
await browser.close();
process.exit(failed ? 1 : 0);
