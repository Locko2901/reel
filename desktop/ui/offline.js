// Shown when the server cannot be reached, so it must never need the server. In standalone it is
// also the page a start waits on for reel on this PC, unseen for its first second (data-wait):
// a quick start goes straight on to the library.
import { $, invoke, listen, mount, renderParts, toast } from './shell.js';
import { bindAsk, renderAsk } from './ask.js';

let status = null;

function render() {
  if (!status) return;
  renderParts(status);
  renderAsk(status);
  const off = status.offline;
  const here = status.mode === 'standalone';
  const starting = !off && here && !status.local;
  if (off) {
    $('#offline-title').textContent = off.title || 'Cannot reach the server';
    $('#offline-words').textContent = off.words || '';
    $('#offline-code').textContent = off.code || '';
    $('#offline-retry-line').textContent = off.retry_line || '';
  } else if (starting) {
    const line = status.local_line || '';
    const plain = !line || line === 'starting reel on this PC';
    $('#offline-title').textContent = plain ? 'Starting reel on this PC' : 'reel on this PC is not up yet';
    $('#offline-words').textContent = 'The library opens here as soon as reel on this PC answers.';
    $('#offline-code').textContent = plain ? '' : line;
    $('#offline-retry-line').textContent = '';
  }
  // the server answered and its page broke: advice about the connection would mislead
  const pageError = !!(off && off.page_error);
  $('#offline-ways').hidden = pageError || starting;
  $('#offline-retry').hidden = starting;
  $('#offline-standalone').hidden = here || pageError;
  if (here) $('#offline-ways').textContent = 'The library stays on this PC as it was. The app\'s settings are always there, in the tray\'s Open settings and with Ctrl+, in this window.';
  if (!starting) delete document.documentElement.dataset.wait;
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
  try { status = await invoke('status_get'); render(); } catch (e) { $('#offline-words').textContent = 'no shell'; }
  // reached from the history once the server is back, the page leaves for the server's pages
  if (status && !status.offline) invoke('offline_retry').catch(() => {});
  await listen('status', (ev) => { status = ev.payload; render(); });
}

main();
