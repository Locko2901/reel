// A group's head on the app's own pages, as web/templates/head.html writes one on the server's:
// its name and the words behind its question mark, with their place in the docs (tip.js makes the
// question mark). A page writes a head as <header data-name data-line data-docs>, with
// data-standalone-name and data-standalone-line where standalone says it otherwise; what stays in
// sight (a line the app fills, its buttons) goes inside it.
export function head(name, line, docs) {
  const h2 = document.createElement('h2');
  h2.textContent = name;
  const words = document.createElement('span');
  words.className = 'desc';
  words.dataset.docs = docs;
  words.textContent = line;
  return [h2, words];
}

export function heads(root) {
  for (const el of root.querySelectorAll('header[data-name]')) {
    const [h2, words] = head(el.dataset.name, el.dataset.line, el.dataset.docs);
    if (el.dataset.standaloneName) h2.dataset.standaloneText = el.dataset.standaloneName;
    if (el.dataset.standaloneLine) words.dataset.standaloneText = el.dataset.standaloneLine;
    el.prepend(h2, words);
  }
}
