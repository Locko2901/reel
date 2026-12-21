// The docs' phone pictures from the seeded demo: the library and Upload in WebKit as an iPhone
// (390x844), and the share sheet sending a clip in Chromium as an Android phone (412x915): the clip
// shared through the web app's share target, its upload slowed so the progress shows; the page
// closes before the upload ends, so nothing lands in the library.
// node phone.mjs <demo, on its http address> <clip file> <out> [name ...]
import { launch } from '../browser/browsers.mjs';
import { signInContext } from '../browser/session.mjs';
import { picker } from './names.mjs';
import { mkdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';

const [live, file, out, ...names] = process.argv.slice(2);
const want = picker(names);
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
const shot = async (p, name) => {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  await p.screenshot({ path: join(out, name) });
  console.log('shot', name);
};
const settle = (p) => p.waitForFunction(() => [...document.images].every((i) => i.complete), null, { timeout: 15000 }).catch(() => {});

if (want('setup/img/phone-library.png') || want('setup/img/phone-upload.png')) {
  const wk = await launch('webkit');
  const c = await wk.newContext({ viewport: { width: 390, height: 844 }, screen: { width: 390, height: 844 }, deviceScaleFactor: 2,
    isMobile: true, hasTouch: true, userAgent: IPHONE, locale: 'en-US', timezoneId: 'UTC' });
  await signInContext(c, live);
  const p = await c.newPage();
  if (want('setup/img/phone-library.png')) {
    await p.goto(`${live}/`, { waitUntil: 'networkidle' });
    await settle(p);
    await shot(p, 'setup/img/phone-library.png');
  }
  if (want('setup/img/phone-upload.png')) {
    await p.goto(`${live}/upload`, { waitUntil: 'networkidle' });
    await shot(p, 'setup/img/phone-upload.png');
  }
  await wk.close();
}

if (want('setup/img/phone-share-sending.png')) {
  const browser = await launch('chromium');
  const c = await browser.newContext({ viewport: { width: 412, height: 915 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, locale: 'en-US', timezoneId: 'UTC' });
  await signInContext(c, live);
  const p = await c.newPage();
  await p.goto(`${live}/`, { waitUntil: 'networkidle' });
  // the share target is the service worker's: wait for it to be in charge of the page
  await p.evaluate(async () => (await navigator.serviceWorker.ready).active.scriptURL);
  await p.reload({ waitUntil: 'networkidle' });
  const cdp = await c.newCDPSession(p);
  await cdp.send('Network.emulateNetworkConditions', { offline: false, latency: 20, downloadThroughput: -1, uploadThroughput: Math.max(40000, statSync(file).size / 40) });
  await p.evaluate(() => {
    const f = document.createElement('form');
    f.method = 'post'; f.enctype = 'multipart/form-data'; f.action = '/share-target'; f.id = 'os-share';
    f.innerHTML = '<input type="hidden" name="title" value=""><input type="file" name="clip">';
    document.body.append(f);
  });
  await p.setInputFiles('#os-share input[type="file"]', file);
  await p.evaluate(() => document.getElementById('os-share').submit());
  await p.waitForURL(/\/share-target$/);
  await p.waitForFunction(() => +(document.querySelector('#uploads .notice.active .mono')?.textContent || '0').replace('%', '') >= 40, null, { timeout: 120000 });
  await shot(p, 'setup/img/phone-share-sending.png');
  await c.close();
  await browser.close();
}
