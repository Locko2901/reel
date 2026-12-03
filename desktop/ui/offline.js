// Shown when the server cannot be reached, so it must never need the server. In standalone it is
// also the page a start waits on for reel on this PC: the library's own layout with its content
// still to come, so that the library fills it in.
import { $, invoke, listen, mount, renderParts, toast } from './shell.js';
import { bindAsk, renderAsk } from './ask.js';

let status = null;

// the widths of a card's title and line, so that the shapes do not read as one pattern
const TITLES = [72, 56, 84, 64, 48, 78, 60, 68];
const LINES = [46, 38, 54, 42, 50, 34];

function card(i) {
  return `<div class="card"><div class="poster"></div><div class="card-title"><i class="bone" style="width: ${TITLES[i % TITLES.length]}%"></i></div><div class="card-meta"><span><i class="bone" style="width: ${LINES[i % LINES.length]}%"></i></span></div></div>`;
}

// As many cards as the window shows and a row more, in the library's columns at this size; a
// window not laid out yet gets a few rows, not a loop without end.
function fill() {
  const grid = $('#start-grid');
  if (grid.hidden) return;
  if (!grid.firstElementChild) grid.innerHTML = '<div class="day"><i class="bone"></i></div>';
  const cols = getComputedStyle(grid).gridTemplateColumns.split(' ').length;
  let n = grid.children.length - 1;
  const short = () => grid.lastElementChild.getBoundingClientRect().top < innerHeight;
  while ((n % cols || short()) && n < 120) grid.insertAdjacentHTML('beforeend', card(n++));
}

function render() {
  if (!status) return;
  renderParts(status);
  renderAsk(status);
  const off = status.offline;
  const here = status.mode === 'standalone';
  // the library on this PC is on its way: its layout waits for it
  const waits = !off && here;
  const line = status.local_line || '';
  const stuck = waits && !status.local && !!line && line !== 'starting reel on this PC';
  const html = document.documentElement;
  html.classList.toggle('starting', waits);
  html.classList.toggle('stuck', stuck);
  $('main').classList.toggle('offline-page', !waits);
  $('#start-head').hidden = !waits;
  $('#start-grid').hidden = !waits;
  $('.panel.offline').hidden = waits && !stuck;
  // the menu's place in the bar, as the library draws it
  const avatar = $('#user-btn');
  if (waits && avatar.hidden) { avatar.hidden = false; avatar.classList.add('bone'); avatar.tabIndex = -1; avatar.setAttribute('aria-hidden', 'true'); }
  if (!waits && avatar.classList.contains('bone')) { avatar.hidden = true; avatar.classList.remove('bone'); avatar.removeAttribute('tabindex'); avatar.removeAttribute('aria-hidden'); }
  if (off) {
    $('#offline-title').textContent = off.title || 'Cannot reach the server';
    $('#offline-words').textContent = off.words || '';
    $('#offline-code').textContent = off.code || '';
    $('#offline-retry-line').textContent = off.retry_line || '';
  } else if (stuck) {
    $('#offline-title').textContent = 'reel on this PC is not up yet';
    $('#offline-words').textContent = 'The library opens here as soon as reel on this PC answers.';
    $('#offline-code').textContent = line;
    $('#offline-retry-line').textContent = '';
  }
  // the server answered and its page broke: advice about the connection would mislead
  const pageError = !!(off && off.page_error);
  $('#offline-ways').hidden = pageError || waits;
  $('#offline-retry').hidden = waits;
  $('#offline-standalone').hidden = here || pageError;
  if (here) $('#offline-ways').textContent = 'The library stays on this PC as it was. The app\'s settings are always there, in the tray\'s Open settings and with Ctrl+, in this window.';
  fill();
  delete html.dataset.wait;
}

async function main() {
  await mount('library');
  bindAsk();
  $('#offline-retry').onclick = () => invoke('offline_retry').catch(e => toast(String(e.message || e), 'err'));
  const section = () => status && status.offline && status.offline.page_error ? 'status/log' : status && status.mode === 'standalone' ? 'status' : 'server';
  $('#offline-settings').onclick = () => invoke('view_show', { view: 'settings', section: section() }).catch(e => toast(String(e.message || e), 'err'));
  $('#offline-standalone').onclick = async () => {
    try {
      const s = await invoke('settings_get');
      s.mode = 'standalone';
      await invoke('settings_save', { settings: s, force: true });
      toast('Standalone: reel starts on this PC', 'ok');
    } catch (e) { toast(String(e.message || e), 'err'); }
  };
  addEventListener('resize', fill);
  try { status = await invoke('status_get'); render(); } catch (e) { $('#offline-words').textContent = 'no shell'; }
  // reached from the history once the server is back, the page leaves for the server's pages
  if (status && !status.offline) invoke('offline_retry').catch(() => {});
  await listen('status', (ev) => { status = ev.payload; render(); });
}

main();
