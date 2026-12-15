// A row of cards that pick one value, as radios: Settings' rows of cards and the library's wizard.
const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));

export function pick(row, value) {
  for (const b of $$('[role="radio"]', row)) {
    const on = b.dataset.value === String(value);
    b.classList.toggle('on', on);
    b.setAttribute('aria-checked', String(on));
    b.tabIndex = on || (!row.querySelector('[role="radio"][data-value="' + value + '"]') && b === row.querySelector('[role="radio"]')) ? 0 : -1;
  }
}

// A click picks a card that is not on yet; the arrows move to the next card shown and pick it.
export function bindCards(row, picked) {
  for (const b of $$('[role="radio"]', row)) {
    b.addEventListener('click', () => {
      if (b.classList.contains('on') || b.disabled) return;
      pick(row, b.dataset.value);
      picked(b.dataset.value);
    });
    b.addEventListener('keydown', (e) => {
      const all = $$('[role="radio"]', row).filter((x) => !x.hidden && !x.disabled);
      const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
      if (!step) return;
      e.preventDefault();
      const next = all[(all.indexOf(b) + step + all.length) % all.length];
      next.focus();
      next.click();
    });
  }
}
