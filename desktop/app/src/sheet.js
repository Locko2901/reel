// Settings as a sheet over the library (sheet.rs): the body of a function the app runs at the
// start of every page of both its webviews, the sheet's (SHEET true) and the library's. The
// library's page dims under the open sheet, draws its edge and shadow, and closes it on a click
// beside it; the sheet's page loses reel's header and bar and gets a ×. Whatever the server's
// version, its pages get this from the app.
const CSS = `
html.in-sheet header.top, html.in-sheet footer.appbar, html.in-sheet nav.tabbar { display: none !important; }
html.in-sheet body, html.in-sheet body.has-appbar { padding-bottom: 0; }
html.in-sheet .page { padding: 24px 32px 40px; }
html.in-sheet .sections, html.in-sheet body.has-appbar .sections { top: 24px; max-height: calc(100vh - 112px); }
html.in-sheet .group, html.in-sheet #log-panel { scroll-margin-top: 24px; }
html.in-sheet .obs-bar { top: 0; }
html.in-sheet .page-head .tools { gap: 8px; }
html.in-sheet.sheet-opens body { animation: reel-sheet-up 160ms cubic-bezier(0.2, 0, 0, 1); }
@keyframes reel-sheet-up { from { opacity: 0; transform: translateY(14px); } }
.sheet-close { display: inline-flex; align-items: center; justify-content: center; flex: none; width: 32px; height: 32px; padding: 0; border: 0; border-radius: var(--radius); background: var(--raised); color: var(--text-2); cursor: pointer; }
.sheet-close:hover { color: var(--text); background: var(--raised-2); }
.sheet-close svg { width: 16px; height: 16px; stroke: currentColor; stroke-width: 1.6; fill: none; }
#reel-sheet-dim { position: fixed; inset: 0; z-index: 2147483000; background: rgba(6, 5, 9, 0.74); animation: reel-sheet-dim 140ms ease-out; }
#reel-sheet-dim[hidden] { display: none; }
#reel-sheet-dim > i { position: absolute; box-sizing: border-box; margin: -1px 0 0 -1px; border: 1px solid #36303f; background: var(--bg, #0d0b10); box-shadow: 0 32px 90px rgba(0, 0, 0, 0.6), 0 2px 8px rgba(0, 0, 0, 0.4); }
#reel-sheet-dim.full > i { margin: 0; border: 0; box-shadow: none; }
@keyframes reel-sheet-dim { from { opacity: 0; } }
@media (prefers-reduced-motion: reduce) { #reel-sheet-dim, html.in-sheet.sheet-opens body { animation: none; } }`;

const call = (cmd, args) => window.__TAURI__?.core?.invoke(cmd, args).catch(() => {});

// On Windows (HOLD): WebView2 draws the first moments of a page from another site, the app's after
// the server's or the server's after the app's, at 100 % before the sheet's zoom reaches it, so its
// content shrank for a moment. A page of the sheet paints nothing until its zoom is in: its pixel
// ratio is the one the app says it has with the zoom (sheet.rs, as the page starts), or it changed
// from the one the page started with; half a second at the most. As with the app's pages waiting
// for their script (data-wait), a page that paints nothing, not even its canvas, leaves the page
// before it on screen.
let hold = null;
let first = 0;
const letGo = () => {
  hold?.remove();
  hold = null;
  removeEventListener('resize', zoomed);
};
const zoomed = () => {
  if (!hold) return;
  const want = window.__reelSheetRatio, now = devicePixelRatio;
  if ((want && Math.abs(now - want) < 0.01) || Math.abs(now - first) > 0.01) letGo();
};
if (SHEET && HOLD) {
  hold = document.createElement('style');
  hold.textContent = 'html { color-scheme: normal !important; visibility: hidden !important; } html body { background: none !important; }';
  first = devicePixelRatio;
  window.__reelSheetZoomed = zoomed;
  // a change of zoom resizes the page
  addEventListener('resize', zoomed);
  setTimeout(letGo, 500);
}

// The library's page under the open sheet: the dim over all of it (header and bar too), the
// sheet's edge and shadow where the sheet is; a click on the dim closes Settings. `at` is where
// the sheet is, in the window's pixels, or 0 while it is closed.
const under = (at) => {
  const d = document.documentElement;
  if (!d || SHEET) return;
  let dim = document.getElementById('reel-sheet-dim');
  if (!at) {
    if (dim) dim.hidden = true;
    d.classList.remove('under-sheet');
    return;
  }
  if (!dim) {
    dim = document.createElement('div');
    dim.id = 'reel-sheet-dim';
    dim.append(document.createElement('i'));
    dim.addEventListener('click', () => call('app_close_settings'));
    dim.addEventListener('wheel', (e) => e.preventDefault(), { passive: false });
    (document.body || d).append(dim);
  }
  dim.hidden = false;
  dim.classList.toggle('full', !!at.full);
  const edge = at.full ? 0 : 2;
  Object.assign(dim.firstChild.style, { left: `${at.x}px`, top: `${at.y}px`, width: `${at.w + edge}px`, height: `${at.h + edge}px` });
  d.classList.add('under-sheet');
};

const start = () => {
  const d = document.documentElement;
  if (!d) return false;
  if (SHEET) d.classList.add('in-sheet');
  const style = document.createElement('style');
  style.dataset.sheet = '';
  style.textContent = CSS;
  (document.head || d).append(style);
  if (hold) {
    (document.head || d).append(hold);
    zoomed();
  }
  let at = 0;
  try { at = JSON.parse(sessionStorage.getItem('reel-sheet') || '0'); } catch {}
  under(at);
  return true;
};
// a page whose root is not there yet gets it all as the root comes, before it draws
if (!start()) {
  const root = new MutationObserver(() => { if (start()) root.disconnect(); });
  root.observe(document, { childList: true });
}

// From the app: where the sheet is now, for the library's page (a page loaded while it is open
// reads it at its start, before it draws).
window.__reelSheet = (at) => {
  try { sessionStorage.setItem('reel-sheet', JSON.stringify(at || 0)); } catch {}
  under(at);
};

// From the app as the sheet opens: its page comes up into place.
window.__reelSheetOpens = () => {
  const d = document.documentElement;
  d.classList.remove('sheet-opens');
  void d.offsetWidth;
  d.classList.add('sheet-opens');
};

// Esc closes the sheet, from it or from the dimmed page under it, once nothing on the page takes
// it: a tip, a menu, a dialog, a selection, a field with words in it.
const busy = () => {
  if (document.querySelector('.tip.open, .popover:not([hidden]), .menu:not([hidden]), dialog[open], body.selecting')) return true;
  if (document.fullscreenElement) return true;
  const a = document.activeElement;
  return !!(a && /^(INPUT|TEXTAREA|SELECT)$/.test(a.tagName) && a.value && a.type !== 'checkbox' && a.type !== 'radio');
};
addEventListener('keydown', (e) => {
  if (e.key !== 'Escape' || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
  if (!SHEET && !document.documentElement.classList.contains('under-sheet')) return;
  if (!busy()) call('app_close_settings');
}, true);

if (SHEET) {
  const button = () => {
    const tools = document.querySelector('.page-head .tools');
    if (!tools || tools.querySelector('.sheet-close')) return;
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'sheet-close';
    b.title = 'Close Settings (Esc)';
    b.setAttribute('aria-label', 'Close Settings');
    b.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg>';
    b.addEventListener('click', () => call('app_close_settings'));
    tools.append(b);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', button);
  else button();
}
