// The list of a wizard's steps beside its pages: the setup's and the library's to a server.
export function renderStepNav(nav, steps, now, seen) {
  nav.replaceChildren();
  const at = steps.findIndex(([id]) => id === now);
  steps.forEach(([id, name], i) => {
    const a = document.createElement('a');
    a.href = `#${id}`;
    a.dataset.step = id;
    a.className = id === now ? 'now' : (seen.has(id) && i < at ? 'done' : '');
    const n = document.createElement('i');
    n.textContent = String(i + 1);
    const w = document.createElement('span');
    w.textContent = name;
    a.append(n, w);
    nav.append(a);
  });
}
