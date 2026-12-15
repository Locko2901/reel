// The library on this PC to the paired server: what is here, which clips, what becomes of the
// copies here, where new clips go, and the run, which the app keeps going on its own.
import { $, $$, MARK, invoke, listen, toast } from './shell.js';
import { bindCards, pick } from './cards.js';
import { renderStepNav } from './steps.js';
import { size } from './library.js';

const ALL = [['here', 'On this PC'], ['which', 'Which clips'], ['after', 'Afterwards'], ['mode', 'New clips'], ['run', 'To the server']];
const KEPT = 'reel-carry-choices';
let view = null;
let step = 'here';
let seen = new Set();
let choice = { which: 'all', after: 'keep', mode: 'connected' };
let starting = false;

const steps = () => ALL.filter(([id]) => id !== 'mode' || (view && view.standalone));
const clipsWord = (n) => (n === 1 ? '1 clip' : `${n} clips`);
const toSend = () => (view ? view.clips.filter((c) => !c.on_server) : []);
const picked = () => (view && view.picked) || [];
const older = () => !!view && view.carries === false;

function keep() {
  try { sessionStorage.setItem(KEPT, JSON.stringify(choice)); } catch { /* the choices stay for this page only */ }
}

function kept() {
  try { return JSON.parse(sessionStorage.getItem(KEPT) || 'null'); } catch { return null; }
}

function notice(words) {
  $('#carry-notice').hidden = !words;
  $('#carry-notice-line').textContent = words || '';
}

function kv(dl, rows) {
  dl.replaceChildren();
  for (const [k, v] of rows) {
    const dt = document.createElement('dt');
    dt.textContent = k;
    const dd = document.createElement('dd');
    dd.append(...(Array.isArray(v) ? v : [v]));
    dl.append(dt, dd);
  }
}

function renderHere() {
  const all = view.clips.length, there = all - toSend().length;
  const bytes = toSend().reduce((n, c) => n + c.bytes, 0);
  const lib = view.library || {};
  const path = document.createElement('span');
  path.className = 'mono';
  path.textContent = lib.dir || '';
  const open = document.createElement('button');
  open.type = 'button';
  open.className = 'small';
  open.textContent = 'Open folder';
  open.onclick = () => invoke('open_folder', { path: lib.dir }).catch((e) => toast(String(e.message || e), 'err'));
  const folder = document.createElement('span');
  folder.className = 'folder-line';
  folder.append(path, open);
  kv($('#here-kv'), [
    ['Clips', view.local ? `${clipsWord(all)}${there ? `, ${there} on the server already` : ''}` : 'counted once reel on this PC is up'],
    ['Library', lib.bytes != null ? `${size(lib.bytes)} on this PC` : ''],
    ['Folder', folder],
    ['To send', view.local ? `${size(bytes)}: each clip's original, from which the server makes its edits again` : ''],
    ['Server', `${view.server}${view.user ? `, as ${view.user}` : ''}`],
  ]);
}

function renderWhich() {
  const rest = toSend();
  $('#which-all').textContent = rest.length
    ? `the ${clipsWord(rest.length)} the server does not have yet, ${size(rest.reduce((n, c) => n + c.bytes, 0))}`
    : 'the server has every clip already';
  pick($('#which-row'), choice.which);
  const ids = new Set(picked());
  const chosen = view.clips.filter((c) => ids.has(c.id));
  $('#pick-row').hidden = choice.which !== 'pick';
  $('#pick-count').textContent = chosen.length ? `${clipsWord(chosen.length)} picked, ${size(chosen.reduce((n, c) => n + c.bytes, 0))}` : 'None picked yet';
  $('#pick-go').textContent = chosen.length ? 'Pick again' : 'Pick in the library';
  const pickCard = $('#which-row [data-value="pick"]');
  pickCard.disabled = !view.standalone;
  if (!view.standalone) $('#which-pick').textContent = 'in the library on this PC, which the window shows while Mode is standalone';
  $('section[data-step="which"] .intro').textContent = older()
    ? 'Each goes with its title, date and game: this server keeps no more of it. One the server has already is not sent again.'
    : 'Each goes with its title, description, date, game, star, collections and edits. One the server has already is not sent again.';
}

function renderAfter() {
  $('#after-remove').textContent = `once the server has it, the clip goes to the library's trash here, which keeps it ${view.trash_days} days before the room is free`;
  const remove = $('#after-row [data-value="remove"]');
  remove.disabled = older();
  if (older() && choice.after === 'remove') choice.after = 'keep';
  pick($('#after-row'), choice.after);
  $('#after-older').hidden = !older();
  $('#after-older').textContent = older()
    ? `${view.server} runs reel ${view.server_version || 'of an older version'}, which keeps each clip's file, title, game and date, but not its description, star, collections or edits: the copies here stay. A newer server keeps all of it.`
    : '';
}

function renderMode() {
  $('#mode-connected').textContent = `Mode switches to connected now: each new clip goes up to ${view.server}, and the window shows its library`;
  pick($('#mode-row'), choice.mode);
}

function rowState(c) {
  const cell = document.createElement('td');
  cell.className = 'sub';
  const word = (cls, text) => { const s = document.createElement('span'); s.className = cls; s.textContent = text; return s; };
  if (c.step === 'failed') {
    const why = document.createElement('span');
    why.className = 'faint small';
    why.textContent = ` ${c.reason || ''}`;
    cell.append(word('st-err', 'failed'), why);
  } else if (c.step === 'removed') cell.append(word('st-ok', 'on the server; the copy here is in the trash'));
  else if (c.step === 'done') cell.append(word('st-ok', 'on the server'));
  else if (c.step === 'server') cell.append(word('st-active', c.making && c.making.of ? `on the server, its edits made: ${c.making.made} of ${c.making.of}` : 'on the server, being published'));
  else if (c.sending) {
    const pct = c.sending.total ? Math.round((c.sending.sent / c.sending.total) * 100) : 0;
    const bar = document.createElement('span');
    bar.className = 'bar';
    const i = document.createElement('i');
    i.style.width = `${pct}%`;
    bar.append(i);
    cell.append(bar, word(view.paused ? 'st-warn' : 'st-active', view.paused ? `paused at ${pct}%` : `${pct}%`));
  } else cell.append(word('st-neutral', c.queued ? 'in the queue' : 'waiting'));
  return cell;
}

function renderRun() {
  const tbody = $('#run tbody');
  tbody.replaceChildren();
  const run = view.run || [];
  for (const c of run) {
    const tr = document.createElement('tr');
    const name = document.createElement('td');
    name.className = 'clip';
    name.textContent = c.title;
    const acts = document.createElement('td');
    acts.className = 'right acts';
    if (c.step === 'failed') {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'small';
      b.textContent = 'Retry';
      b.onclick = () => invoke('carry_retry', { id: c.id }).then(refresh).catch((e) => toast(String(e.message || e), 'err'));
      acts.append(b);
    }
    tr.append(name, rowState(c), acts);
    tbody.append(tr);
  }
  const done = run.filter((c) => c.step === 'done' || c.step === 'removed').length;
  const failed = run.filter((c) => c.step === 'failed').length;
  const open = run.some((c) => c.step === 'waiting' || c.step === 'server');
  $('#run-head').textContent = clipsWord(run.length);
  $('#run-line').textContent = open ? `${done} of ${run.length} done${failed ? `, ${failed} failed` : ''}` : failed ? `${done} done, ${failed} failed` : 'all done';
  $('#run-line').className = `desc ${failed ? 'st-err' : open ? 'st-active' : 'st-ok'}`;
  $('#run-retry').hidden = !failed || open;
  const removed = run.some((c) => c.step === 'removed');
  const after = [];
  if (open && view.paused) after.push('Uploads are paused: while a game has the screen, or by Pause uploads.');
  if (removed) after.push(`The copies removed here wait in the library's trash for ${view.trash_days} days, where Restore brings one back.`);
  if (removed && !view.standalone) after.push('reel on this PC stays up beside the server until then, to empty it.');
  $('#run-after').textContent = after.join(' ');
  $('#next').textContent = 'Close';
}

const RENDER = { here: renderHere, which: renderWhich, after: renderAfter, mode: renderMode, run: renderRun };

function renderFooter() {
  const all = steps(), at = all.findIndex(([k]) => k === step);
  const last = at === all.length - 2;
  $('#back').hidden = at <= 0 || step === 'run';
  $('#later').hidden = step === 'run';
  $('#step-line').textContent = step === 'run' ? '' : `step ${at + 1} of ${all.length}`;
  if (step !== 'run') $('#next').textContent = last ? 'Start' : 'Next';
  const nothing = step === 'which' && (choice.which === 'pick' ? !picked().length : !toSend().length);
  $('#next').disabled = starting || !view.paired || (!view.local && step !== 'run') || nothing;
}

function render() {
  if (!view) return;
  $('#carry-to').textContent = `the library on this PC to ${view.server}`;
  notice(!view.paired ? 'Pair the app with a server first: Settings, Connection.'
    : !view.local ? `reel on this PC is not up yet${view.local_line ? `: ${view.local_line}` : ''}. The clips show once it is.` : '');
  renderStepNav($('#steps'), steps(), step, seen);
  RENDER[step]();
  renderFooter();
}

function go(id) {
  if (id === 'run' && !(view.run || []).length) return;
  if (step !== id) seen.add(step);
  step = id;
  $('#wizard').dataset.step = id;
  $$('section[data-step]').forEach((s) => { s.hidden = s.dataset.step !== id; });
  $('#next-err').hidden = true;
  render();
  window.scrollTo(0, 0);
  if (location.hash !== `#${id}`) history.replaceState(null, '', `#${id}`);
}

async function refresh() {
  try { view = await invoke('carry_get'); } catch (e) { toast(String(e.message || e), 'err'); return; }
  render();
}

async function start() {
  starting = true;
  renderFooter();
  try {
    await invoke('carry_start', {
      ids: choice.which === 'pick' ? picked() : null,
      remove: choice.after === 'remove',
      connected: !!view.standalone && choice.mode === 'connected',
    });
    try { sessionStorage.removeItem(KEPT); } catch { /* nothing kept */ }
    await refresh();
    go('run');
  } catch (e) {
    $('#next-err').textContent = String(e.message || e);
    $('#next-err').hidden = false;
  } finally {
    starting = false;
    renderFooter();
  }
}

async function leave() {
  const run = view ? view.run || [] : [];
  const finished = run.length && !run.some((c) => c.step === 'waiting' || c.step === 'server' || c.step === 'failed');
  try {
    if (finished) await invoke('carry_dismiss');
    await invoke('carry_close');
  } catch (e) { /* the window goes on either way */ }
  invoke('view_show', { view: 'library' }).catch(() => {});
}

function bind() {
  bindCards($('#which-row'), (v) => { choice.which = v; keep(); render(); });
  bindCards($('#after-row'), (v) => { choice.after = v; keep(); render(); });
  bindCards($('#mode-row'), (v) => { choice.mode = v; keep(); render(); });
  $('#pick-go').onclick = () => { keep(); invoke('carry_pick').catch((e) => toast(String(e.message || e), 'err')); };
  $('#steps').addEventListener('click', (e) => {
    const a = e.target.closest('a[data-step]');
    if (!a) return;
    e.preventDefault();
    if (step !== 'run') go(a.dataset.step);
  });
  $('#back').onclick = () => { const all = steps(), i = all.findIndex(([k]) => k === step); if (i > 0) go(all[i - 1][0]); };
  $('#next').onclick = () => {
    const all = steps(), i = all.findIndex(([k]) => k === step);
    if (step === 'run') leave();
    else if (i === all.length - 2) start();
    else go(all[i + 1][0]);
  };
  $('#later').onclick = leave;
  $('#run-retry').onclick = () => invoke('carry_retry', { id: null }).then(refresh).catch((e) => toast(String(e.message || e), 'err'));
}

async function main() {
  $('header.top .wordmark').insertAdjacentHTML('afterbegin', MARK);
  bind();
  choice = { ...choice, ...(kept() || {}) };
  try { await invoke('carry_open'); } catch (e) { toast(`no shell: ${String(e.message || e)}`, 'err'); return; }
  await refresh();
  if (!view) return;
  if (picked().length) choice.which = 'pick';
  const want = location.hash.replace('#', '');
  const run = view.run || [];
  const going = run.some((c) => c.step !== 'done' && c.step !== 'removed') || view.running;
  go(going ? 'run' : picked().length ? 'which' : steps().some(([k]) => k === want) && (want !== 'run' || run.length) ? want : 'here');
  let pending = 0;
  await listen('status', () => {
    clearTimeout(pending);
    pending = setTimeout(refresh, 300);
  });
  setInterval(() => { if (!document.hidden && (step === 'run' || !view.local)) refresh(); }, 1500);
}

main();
