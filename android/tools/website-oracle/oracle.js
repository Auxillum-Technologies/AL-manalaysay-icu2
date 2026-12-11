// Website oracle: runs the website app.js in node, so that tests get their expected
// values from the website itself and never from the Rust code under test.
//
// app.js is browser code. This file gives it a small DOM:
// - Each element with an id in rendered HTML becomes an element object.
//   An <input> keeps its value attribute; a <select> keeps its selected option.
// - Event listeners are kept, so setField() fires 'input' and 'change' like typing does.
// - requestAnimationFrame runs its callback at once, so results are ready after each action.
// - The page text puts each result element's innerHTML back in its place in the panel.

'use strict';

const fs = require('fs');
const path = require('path');
const vm = require('vm');

const REPO = path.resolve(__dirname, '..', '..', '..');

function makeElement(id) {
  const listeners = {};
  return {
    id,
    value: '',
    innerHTML: '',
    textContent: '',
    style: {},
    dataset: {},
    disabled: false,
    checked: false,
    classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
    addEventListener(type, fn) { (listeners[type] = listeners[type] || []).push(fn); },
    removeEventListener() {},
    dispatchEvent(ev) { (listeners[ev.type] || []).forEach(fn => fn({ target: this, type: ev.type })); return true; },
    fire(type) { (listeners[type] || []).forEach(fn => fn({ target: this, type })); },
    focus() {},
    blur() {},
    select() {},
    scrollIntoView() {},
    setAttribute() {},
    getAttribute() { return null; },
    appendChild() {},
    querySelector() { return null; },
    querySelectorAll() { return []; },
    closest() { return null; },
    getBoundingClientRect() { return { top: 0, left: 0, width: 0, height: 0 }; },
  };
}

function decodeEntities(s) {
  return s
    .replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&');
}

// Registers each element with an id in html. Inputs keep their value attribute.
// Selects take the value of the option marked selected, else the first option.
function registerElements(doc, html) {
  const tagRe = /<(input|select|textarea|div|span|button|table|tbody|p|section|td)\b([^>]*)>/gi;
  let m;
  while ((m = tagRe.exec(html))) {
    const attrs = m[2];
    const idMatch = /\bid="([^"]+)"/.exec(attrs);
    if (!idMatch) continue;
    const id = idMatch[1];
    const el = makeElement(id);
    const tag = m[1].toLowerCase();
    if (tag === 'input') {
      const v = /\bvalue="([^"]*)"/.exec(attrs);
      el.value = v ? decodeEntities(v[1]) : '';
    } else if (tag === 'select') {
      const end = html.indexOf('</select>', tagRe.lastIndex);
      const body = html.slice(tagRe.lastIndex, end);
      const opts = [...body.matchAll(/<option\b([^>]*)>/gi)].map(o => o[1]);
      const sel = opts.find(o => /\bselected\b/.test(o)) || opts[0];
      const v = sel ? /\bvalue="([^"]*)"/.exec(sel) : null;
      el.value = v ? decodeEntities(v[1]) : '';
    }
    doc.__els.set(id, el);
  }
}

function createOracle() {
  const doc = {
    __els: new Map(),
    getElementById(id) { return this.__els.get(id) || null; },
    querySelector() { return null; },
    querySelectorAll() { return []; },
    addEventListener() {},
    createElement() { return makeElement(''); },
    body: makeElement('body'),
    documentElement: makeElement('html'),
    readyState: 'complete',
  };
  // Fixed elements of index.html that app.js writes to outside the panel.
  for (const id of ['calcPanelContent', 'calcDrugName', 'calcDrugGeneric', 'calcDrugFormulation',
    'calcOverlay', 'calcPanel', 'disclaimerOverlay', 'drugGrid', 'categoryPills', 'searchInput',
    'mathCalcOverlay', 'mathCalcOutput', 'mathCalcHistory', 'quickRefOverlay', 'quickRefPanel',
    'quickRefBody', 'dosingTableOverlay', 'dosingTableBody', 'dosingTableTitle', 'dosingTableSub',
    'basicFormulasOverlay']) {
    doc.__els.set(id, makeElement(id));
  }

  // The panel element re-registers its children each time app.js sets its HTML.
  const fixed = new Map(doc.__els);
  function setterFor(el) {
    let html = '';
    Object.defineProperty(el, 'innerHTML', {
      get() { return html; },
      set(v) {
        html = String(v);
        // Drop elements of the old panel, keep the fixed page elements.
        for (const id of [...doc.__els.keys()]) if (!fixed.has(id)) doc.__els.delete(id);
        registerElements(doc, html);
      },
    });
  }
  setterFor(doc.__els.get('calcPanelContent'));

  const sandbox = {
    document: doc,
    console,
    setTimeout: (fn) => { fn(); return 0; },
    clearTimeout() {},
    setInterval() { return 0; },
    clearInterval() {},
    requestAnimationFrame: (fn) => { fn(0); return 0; },
    cancelAnimationFrame() {},
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    navigator: { clipboard: { writeText: () => Promise.resolve() } },
    location: { href: 'https://www.icudrip.com/', hash: '', search: '' },
    history: { pushState() {}, replaceState() {} },
    Event: function Event(type) { this.type = type; },
    Intl, Date, Math, JSON, Number, String, Object, Array, parseFloat, parseInt, isNaN, isFinite,
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  sandbox.addEventListener = () => {};
  sandbox.matchMedia = () => ({ matches: false, addEventListener() {} });
  vm.createContext(sandbox);
  vm.runInContext(fs.readFileSync(path.join(REPO, 'iv-end-time.js'), 'utf8'), sandbox, { filename: 'iv-end-time.js' });
  const src = fs.readFileSync(path.join(REPO, 'app.js'), 'utf8')
    + '\n;globalThis.__app = { DRUGS, CATEGORIES, state, mathCalcState };';
  vm.runInContext(src, sandbox, { filename: 'app.js' });

  function el(id) {
    const e = doc.getElementById(id);
    if (!e) throw new Error(`no element #${id} on the page`);
    return e;
  }

  return {
    sandbox,
    app: sandbox.__app,
    call(fn, ...args) { return sandbox[fn](...args); },
    // Types text into a field: sets the value, then fires 'input' and 'change'.
    setField(id, value) {
      const e = el(id);
      e.value = String(value);
      e.fire('input');
      e.fire('change');
    },
    has(id) { return !!doc.getElementById(id); },
    value(id) { return el(id).value; },
    html(id) { return el(id).innerHTML; },
    text(id) { return el(id).textContent; },
    style(id) { return el(id).style; },
    // The panel HTML with each result element's content put back in its place.
    pageHtml() {
      let html = doc.getElementById('calcPanelContent').innerHTML;
      for (let i = 0; i < 3; i++) {
        html = html.replace(/(<(div|span|p|td)\b[^>]*\bid="([^"]+)"[^>]*>)(<\/\2>)/g, (all, open, tag, id, close) => {
          const e = doc.getElementById(id);
          if (!e) return all;
          const inner = e.innerHTML || decodeEntitiesForText(e.textContent);
          return open + inner + close;
        });
      }
      return html;
    },
    header() {
      return [this.text('calcDrugName'), this.text('calcDrugGeneric'), this.text('calcDrugFormulation')];
    },
  };
}

function decodeEntitiesForText(s) {
  return String(s || '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

module.exports = { createOracle, REPO };
