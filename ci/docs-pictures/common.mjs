// What the browser tools of this folder share.

// Which pictures a run takes: all with no names, else each named by its path under docs/
// (img/app-settings.png) or by its file name alone (app-settings.png, every picture of that name).
export const picker = (names) => (path) => !names.length || names.some((n) => n === path || n === `docs/${path}` || n === path.split('/').pop());

// Waits until every picture on the page has loaded, at most 15 s.
export const settle = (page) => page.waitForFunction(() => [...document.images].every((i) => i.complete), null, { timeout: 15000 }).catch(() => {});

// The demo's public name, clips.example.com, answered by the demo itself.
export const PUBLIC = 'https://clips.example.com';
export const toDemo = (context, demo) => context.route(`${PUBLIC}/**`, async (route) => {
  route.fulfill({ response: await route.fetch({ url: route.request().url().replace(PUBLIC, demo) }) });
});
