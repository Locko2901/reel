import { $$ } from './lib.js';
import { precise as fmt, parseTime } from './format.js';
import { isOn } from './switch.js';

// A range on a filmstrip of `o.whole()` seconds: its two handles (dragged or moved with the
// arrows), the start and end fields, the keyframe ticks and the snap switch, and the start or end
// at the moment shown. The editor keeps the range: `o.range()` reads it, `o.set(which, t)` stores
// a checked time, then `o.redraw()` draws it, through `draw()` for the strip and the fields.
//   o.ready()     a range to edit at all (default: always)
//   o.shortest    the shortest range, in seconds
//   o.step        an arrow's step without shift, in seconds (default: a frame)
//   o.keepTyped   a field that has the focus keeps what was typed in it
//   o.dragged(t)  a handle was dragged to `t`
//   o.clicked(t)  the strip was clicked at `t`
//   o.now()       the moment shown on the strip, or null
export function trimmer(el, o) {
  const ready = o.ready || (() => true);
  let kf = [], frame = 1 / 30;
  const nearest = (t) => (kf.length ? kf.reduce((a, b) => (Math.abs(b - t) < Math.abs(a - t) ? b : a)) : null);
  const snapIf = (t) => {
    if (!isOn(el.snap) || !kf.length || !ready()) return t;
    const k = nearest(t), radius = (10 / el.strip.clientWidth) * o.whole();
    return Math.abs(k - t) <= radius ? k : t;
  };
  const setStart = (t) => { if (!ready()) return; o.set('start', Math.min(Math.max(0, t), o.range().end - o.shortest)); o.redraw(); };
  const setEnd = (t) => { if (!ready()) return; o.set('end', Math.max(Math.min(o.whole(), t), o.range().start + o.shortest)); o.redraw(); };
  const at = (t) => `${(t / o.whole()) * 100}%`;
  const xToTime = (x) => { const r = el.strip.getBoundingClientRect(); return Math.min(o.whole(), Math.max(0, ((x - r.left) / r.width) * o.whole())); };
  let dragging = null;
  for (const [h, which] of [[el.hs, 'start'], [el.he, 'end']]) {
    h.addEventListener('pointerdown', (e) => { dragging = which; h.setPointerCapture(e.pointerId); e.preventDefault(); h.focus({ preventScroll: true }); });
    h.addEventListener('pointermove', (e) => {
      if (dragging !== which || !ready()) return;
      const t = xToTime(e.clientX);
      if (which === 'start') setStart(snapIf(t)); else setEnd(t);
      o.dragged(o.range()[which]);
    });
    h.addEventListener('pointerup', () => { dragging = null; });
    h.addEventListener('keydown', (e) => {
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
      e.preventDefault();
      const d = e.shiftKey ? 1 : (o.step ?? frame), dt = e.key === 'ArrowLeft' ? -d : d;
      if (which === 'start') setStart(o.range().start + dt); else setEnd(o.range().end + dt);
    });
  }
  el.strip.addEventListener('pointerdown', (e) => {
    if (!ready() || e.target.classList.contains('handle')) return;
    o.clicked(xToTime(e.clientX));
  });
  el.start.addEventListener('change', () => { const t = parseTime(el.start.value); if (!isNaN(t)) setStart(snapIf(t)); else o.redraw(); });
  el.end.addEventListener('change', () => { const t = parseTime(el.end.value); if (!isNaN(t)) setEnd(t); else o.redraw(); });
  el.snap.addEventListener('change', () => { if (isOn(el.snap) && ready()) setStart(snapIf(o.range().start)); });
  const field = (input, t) => { if (!o.keepTyped || document.activeElement !== input) input.value = fmt(t); };
  return {
    nearest, setStart, setEnd,
    startHere: () => { const t = o.now(); if (t !== null) setStart(snapIf(t)); },
    endHere: () => { const t = o.now(); if (t !== null) setEnd(t); },
    // the keyframes of what the strip shows, and the length of a frame there
    ticks(list, f = frame) {
      kf = list; frame = f;
      el.ticks.replaceChildren(...kf.map((t) => { const i = document.createElement('i'); i.style.left = at(t); return i; }));
    },
    draw() {
      const { start, end } = o.range(), l = (start / o.whole()) * 100, r = (end / o.whole()) * 100;
      el.shadeL.style.width = `${l}%`; el.shadeR.style.left = `${r}%`;
      el.range.style.left = `${l}%`; el.range.style.width = `${r - l}%`;
      el.hs.style.left = `calc(${l}% - 3px)`; el.he.style.left = `calc(${r}% - 3px)`;
      el.hs.setAttribute('aria-valuetext', fmt(start)); el.he.setAttribute('aria-valuetext', fmt(end));
      $$('i', el.ticks).forEach((i, n) => i.classList.toggle('near', Math.abs(kf[n] - start) <= frame + 0.001));
      field(el.start, start); field(el.end, end);
    },
    // the playhead at `t` on the strip, hidden for none
    head(t) { el.head.hidden = t === null; if (t !== null) el.head.style.left = at(t); },
  };
}
