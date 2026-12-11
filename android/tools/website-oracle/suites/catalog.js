// Scenarios for the drug list: renderCategoryPills, renderDrugGrid, selectCategory,
// handleSearch, and clearSearch.
//
// The oracle DOM has no querySelectorAll, so this suite gives #drugGrid its drug card
// elements (parsed from the grid HTML that the website writes) and gives the page its
// ".search-clear" button. Then the website functions hide and show the cards themselves.
//
// After each action the fixture records the active category pill, the keys of the
// visible cards in page order, whether the empty state shows, and whether the clear
// button shows. It also records the page lines (pills, visible cards, empty state) at the end.
'use strict';

const { htmlLines } = require('../text');

function attr(html, name) {
  const m = new RegExp(`\\b${name}="([^"]*)"`).exec(html);
  return m ? m[1] : null;
}

function setUp(o) {
  const doc = o.sandbox.document;
  const grid = doc.getElementById('drugGrid');
  const clearClasses = new Set();
  const clearBtn = {
    classList: {
      add(c) { clearClasses.add(c); },
      remove(c) { clearClasses.delete(c); },
      toggle(c, on) { if (on === undefined ? !clearClasses.has(c) : on) clearClasses.add(c); else clearClasses.delete(c); },
      contains(c) { return clearClasses.has(c); },
    },
  };
  doc.querySelector = (sel) => (sel === '.search-clear' ? clearBtn : null);
  // init(): renderCategoryPills() then renderDrugGrid(). The first grid render writes the cards.
  o.call('renderCategoryPills');
  o.call('renderDrugGrid');
  const html = grid.innerHTML;
  const starts = [...html.matchAll(/<div class="drug-card /g)].map(m => m.index);
  const cards = starts.map((start, i) => {
    const cardHtml = html.slice(start, i + 1 < starts.length ? starts[i + 1] : html.length);
    const open = /^<div[^>]*>/.exec(cardHtml)[0];
    return {
      key: attr(open, 'data-drug'),
      html: cardHtml,
      style: {},
      getAttribute(name) { return attr(open, name); },
    };
  });
  grid.querySelectorAll = (sel) => (sel === '.drug-card' ? cards : []);
  grid.appendChild = (el) => { doc.__els.set(el.id, el); };
  o.call('renderDrugGrid');
  return { doc, cards, clearBtn };
}

function record(o, env) {
  const pills = o.html('categoryPills');
  const active = [...pills.matchAll(/class="category-pill active"[\s\S]*?selectCategory\('([^']*)'\)/g)].map(m => m[1]);
  const visible = env.cards.filter(c => c.style.display !== 'none').map(c => c.key);
  const emptyEl = env.doc.getElementById('drugGridEmptyState');
  const empty = !!emptyEl && emptyEl.style.display === 'block';
  return { active, visible, empty, clear: env.clearBtn.classList.contains('visible') };
}

function run(actions) {
  return (o) => {
    const env = setUp(o);
    const after = [record(o, env)];
    for (const a of actions) {
      if (a[0] === 'category') o.call('selectCategory', a[1]);
      else if (a[0] === 'search') {
        // A one-line text input removes line breaks from its value.
        env.doc.getElementById('searchInput').value = a[1].replace(/[\r\n]/g, '');
        o.call('handleSearch', { target: env.doc.getElementById('searchInput') });
      } else if (a[0] === 'clear') o.call('clearSearch');
      else throw new Error(`unknown action ${a[0]}`);
      after.push(record(o, env));
    }
    const emptyEl = env.doc.getElementById('drugGridEmptyState');
    const lines = htmlLines(o.html('categoryPills'))
      .concat(...env.cards.filter(c => c.style.display !== 'none').map(c => htmlLines(c.html)))
      .concat(emptyEl && emptyEl.style.display === 'block' ? htmlLines(emptyEl.innerHTML) : []);
    return { cat_actions: actions, cat_after: after, cat_lines: lines };
  };
}

exports.scenarios = ({ rng, createOracle }) => {
  const r = rng(961);
  const cats = createOracle().app.CATEGORIES.map(c => c.key);
  const searches = ['', 'dop', 'DOPA', 'Dopamine', 'hcl', 'HCl', 'nOrEpInEpHrInE', 'bitartrate',
    'basic formula', 'BASIC', 'Vasopressor', 'inotrope', 'sedative / analgesic', 'electrolyte',
    'calculator', '  vaso  ', 'mg', 'ml', '(ml', '↔', 'mgso₄', 'k⁺', 'xyz', 'zzz no match',
    'antidiuretic', 'sodium', 'drip', 'flow', 'weight', 'thrombo', '×', '÷', 'a', ' ', 'dop\namine', 'hep\r\narin'];
  const out = [];
  // Every category alone, so the full card text of each category is checked.
  for (const c of cats) out.push({ name: `category ${c}`, steps: [], page: false, extra: run([['category', c]]) });
  out.push({ name: 'unknown category', steps: [], page: false, extra: run([['category', 'nope']]) });
  out.push({ name: 'empty category key', steps: [], page: false, extra: run([['category', '']]) });
  // Every search text alone.
  for (const s of searches) out.push({ name: `search ${JSON.stringify(s)}`, steps: [], page: false, extra: run([['search', s]]) });
  out.push({ name: 'no match then clear', steps: [], page: false,
    extra: run([['search', 'xyz'], ['clear'], ['search', 'heparin'], ['category', 'vasopressor'], ['clear']]) });
  // Random mixes of category, search, and clear.
  for (let i = 0; i < 30; i++) {
    const actions = [];
    const n = 2 + Math.floor(r.next() * 6);
    for (let k = 0; k < n; k++) {
      const x = r.next();
      if (x < 0.4) actions.push(['category', r.pick(cats)]);
      else if (x < 0.9) actions.push(['search', r.pick(searches)]);
      else actions.push(['clear']);
    }
    out.push({ name: `random #${i}`, steps: [], page: false, extra: run(actions) });
  }
  return out;
};
