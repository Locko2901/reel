// The short loops of reel in use, recorded with Playwright's video at 1280x800 from the seeded
// demo (signed in as sam): save (a clip the app saves lands in the library by itself, then the
// pointer rests on it and its preview plays), editor (a trim saved as a new version), share (a
// link made, then its page playing the clip). Each recording's marks (seconds from its start)
// are printed as "<name> {json}"; loops.sh cuts the loops at them.
// node loops.mjs <demo> <demo.json> <out> <clip file for the save> <save|editor|share>
import { launch } from '../browser/browsers.mjs';
import { signInContext } from '../browser/session.mjs';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, readdirSync, renameSync, rmSync } from 'node:fs';
import { join } from 'node:path';

const [live, stateFile, out, saveClip, which] = process.argv.slice(2);
const ids = JSON.parse(readFileSync(stateFile, 'utf8')).ids;
const publicUrl = 'https://clips.example.com';
const size = { width: 1280, height: 800 };
mkdirSync(out, { recursive: true });
const browser = await launch('chromium');

async function recording(name, fn) {
  const dir = join(out, `raw-${name}`);
  rmSync(dir, { recursive: true, force: true });
  const ctx = await browser.newContext({ viewport: size, recordVideo: { dir, size }, locale: 'en-US', timezoneId: 'UTC' });
  await ctx.route(`${publicUrl}/**`, async (route) => {
    route.fulfill({ response: await route.fetch({ url: route.request().url().replace(publicUrl, live) }) });
  });
  await signInContext(ctx, live);
  const p = await ctx.newPage();
  const t0 = Date.now();
  const marks = {};
  await fn(p, (m) => { marks[m] = (Date.now() - t0) / 1000; });
  await ctx.close();
  renameSync(join(dir, readdirSync(dir).find((f) => f.endsWith('.webm'))), join(out, `${name}.webm`));
  rmSync(dir, { recursive: true, force: true });
  console.log(name, JSON.stringify(marks));
}

const settle = (p) => p.waitForFunction(() => [...document.images].every((i) => i.complete), null, { timeout: 15000 }).catch(() => {});

async function deviceToken(p) {
  const code = await p.evaluate(async () => (await (await fetch('/api/devices/pair-code', { method: 'POST' })).json()).code);
  const r = await fetch(`${live}/api/device/pair`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ code, name: 'GAMING-PC' }) });
  return (await r.json()).token;
}

// the app's upload: what it sends for a clip OBS just saved
async function upload(token, file) {
  const blob = readFileSync(file);
  const now = new Date();
  const stamp = now.toISOString().slice(0, 19).replace('T', ' ').replaceAll(':', '-');
  const auth = { authorization: `Bearer ${token}` };
  const meta = { file_name: `Replay ${stamp}.mp4`, size: blob.length, sha256: createHash('sha256').update(blob).digest('hex'),
    recorded_at: `${now.toISOString().slice(0, 19)}Z`, game: 'Xonotic' };
  const up = await (await fetch(`${live}/api/device/uploads`, { method: 'POST', headers: { ...auth, 'content-type': 'application/json' }, body: JSON.stringify(meta) })).json();
  const step = up.chunk_bytes || 8 << 20;
  for (let off = up.offset || 0; off < blob.length; off += step) {
    await fetch(`${live}/api/device/uploads/${up.upload_id}?offset=${off}`, { method: 'PUT', headers: { ...auth, 'content-type': 'application/octet-stream' }, body: blob.subarray(off, off + step) });
  }
  return (await (await fetch(`${live}/api/device/uploads/${up.upload_id}/finish`, { method: 'POST', headers: { ...auth, 'content-type': 'application/json' }, body: '{}' })).json()).clip_id;
}

if (which === 'save') {
  await recording('save', async (p, mark) => {
    await p.goto(`${live}/`, { waitUntil: 'networkidle' });
    const token = await deviceToken(p);
    await settle(p);
    await p.mouse.move(1000, 700);
    const before = await p.locator('.card').count();
    await p.waitForTimeout(1500);
    mark('upload');
    const id = await upload(token, saveClip);
    await p.waitForFunction((n) => document.querySelectorAll('.card').length > n, before, { timeout: 60000 });
    mark('card');
    const card = p.locator(`.card:has(a[href*="${id}"])`).first();
    await p.waitForFunction((cid) => {
      const i = document.querySelector(`.card a[href*="${cid}"]`)?.closest('.card')?.querySelector('img');
      return i && i.complete && i.naturalWidth > 0;
    }, id, { timeout: 120000 }).catch(() => {});
    mark('poster');
    await p.waitForTimeout(1500);
    for (let quiet = 0, n = 0; quiet < 12 && n < 400; n++) {
      const c = await p.evaluate(async () => (await fetch('/api/jobs/counts')).json());
      quiet = c.queued || c.running ? 0 : quiet + 1;
      await p.waitForTimeout(1000);
    }
    mark('idle');
    const box = await card.boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 3, { steps: 25 });
    await p.waitForTimeout(5000);
    mark('end');
  });
}

if (which === 'editor') {
  await recording('editor', async (p, mark) => {
    await p.goto(`${live}/clips/${ids['stk-bf-lead']}`, { waitUntil: 'networkidle' });
    await settle(p);
    await p.locator('#edit').scrollIntoViewIfNeeded();
    await p.waitForTimeout(1000);
    mark('start');
    await p.click('#t-start', { clickCount: 3 });
    await p.keyboard.type('0:12.00', { delay: 90 });
    await p.keyboard.press('Enter');
    await p.waitForTimeout(500);
    await p.click('#t-end', { clickCount: 3 });
    await p.keyboard.type('0:26.00', { delay: 90 });
    await p.keyboard.press('Enter');
    await p.waitForTimeout(1200);
    await p.click('#render');
    await p.locator('#versions').scrollIntoViewIfNeeded();
    await p.waitForFunction(() => document.querySelectorAll('#versions .v').length > 1, null, { timeout: 30000 });
    await p.waitForFunction(() => !document.querySelector('#versions .badge.pulse'), null, { timeout: 120000 }).catch(() => {});
    mark('ready');
    await p.waitForTimeout(2500);
    mark('end');
  });
}

if (which === 'share') {
  await recording('share', async (p, mark) => {
    await p.goto(`${live}/clips/${ids['xon-catharsis-cap']}`, { waitUntil: 'networkidle' });
    await settle(p);
    await p.waitForTimeout(1000);
    mark('start');
    await p.click('#new-link');
    await p.waitForSelector('dialog[open]');
    await p.fill('#link-form input[name=label]', '');
    await p.type('#link-form input[name=label]', 'for the squad', { delay: 80 });
    await p.waitForTimeout(500);
    const made = p.waitForResponse((r) => r.url().includes('/shares') && r.request().method() === 'POST');
    await p.click('#link-create');
    const share = await (await made).json();
    await p.waitForTimeout(1800);
    mark('made');
    await p.goto(`${live}/s/${share.token || share.share?.token}`, { waitUntil: 'networkidle' });
    await settle(p);
    mark('page');
    await p.waitForTimeout(800);
    await p.locator('video').first().evaluate((v) => { v.muted = true; return v.play(); }).catch(() => {});
    await p.waitForTimeout(5000);
    mark('end');
  });
}

await browser.close();
