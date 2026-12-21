// The repository's social preview (1280x640): the wordmark, the tagline and its line as the
// README has them, and the library as docs/img/hero.png shows it.
// node social.mjs <out png>
import { launch } from '../browser/browsers.mjs';
import { existsSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const types = { '.html': 'text/html', '.svg': 'image/svg+xml', '.png': 'image/png', '.woff2': 'font/woff2' };
const server = createServer((req, res) => {
  const want = decodeURIComponent(req.url.split('?')[0]);
  const file = want === '/' ? join(here, 'social.html') : want.startsWith('/assets/') ? resolve(root, `web${want}`) : resolve(root, `.${want}`);
  if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': types[extname(file)] || 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const browser = await launch('chromium');
const page = await browser.newPage({ viewport: { width: 1280, height: 640 } });
await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: 'networkidle' });
await page.evaluate(() => document.fonts.ready);
await page.screenshot({ path: process.argv[2] });
console.log('shot', process.argv[2]);
await browser.close();
server.close();
