// A clip's state on its row, as the Queue on Settings, Status and the library's wizard draw it.

const WORDS = {
  found: ['st-neutral', 'found'],
  waiting: ['st-neutral', 'waiting'],
  queued: ['st-neutral', 'queued'],
  paused: ['st-warn', 'paused'],
  done: ['st-ok', 'on the server'],
  removed: ['st-ok', 'on the server; the copy here is in the trash'],
};

function span(cls, text) {
  const s = document.createElement('span');
  s.className = cls;
  s.textContent = text;
  return s;
}

export function rowState(r) {
  const cell = document.createElement('td');
  cell.className = 'sub';
  if (r.state === 'failed') cell.append(span('st-err', 'failed'), span('faint small', ` ${r.reason || ''}`));
  else if (r.state === 'server') cell.append(span('st-active', r.making && r.making.of ? `on the server, its edits made: ${r.making.made} of ${r.making.of}` : 'on the server, being published'));
  else if (r.sending) {
    const pct = r.sending.total ? Math.round((r.sending.sent / r.sending.total) * 100) : 0;
    const bar = document.createElement('span');
    bar.className = 'bar';
    const i = document.createElement('i');
    i.style.width = `${pct}%`;
    bar.append(i);
    const held = r.state === 'paused';
    cell.append(bar, span(held ? 'st-warn' : 'st-active', held ? `paused at ${pct}%` : `${pct}%`));
  } else {
    const [cls, text] = WORDS[r.state] || ['st-neutral', r.state];
    cell.append(span(r.waiting ? 'st-warn' : cls, text));
  }
  if (r.waiting) cell.append(span('faint small', ` ${r.waiting}`));
  return cell;
}
