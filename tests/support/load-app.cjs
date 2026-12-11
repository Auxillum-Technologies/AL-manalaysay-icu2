'use strict';
// Loads the browser app.js into an isolated VM context with a minimal stub page,
// so tests can drive the real calculator and dosing table code the way a user does:
// set the inputs, run recalculate or generateDosingTableData, then read the output.
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');

// Every element id exists and keeps what the code writes to it.
function makeDocument() {
  const elements = new Map();
  const classList = () => {
    const set = new Set();
    return {
      add: c => set.add(c),
      remove: c => set.delete(c),
      contains: c => set.has(c),
      toggle: c => (set.has(c) ? set.delete(c) : set.add(c)),
    };
  };
  const getElementById = id => {
    if (!elements.has(id)) {
      elements.set(id, {
        id,
        value: '',
        innerHTML: '',
        textContent: '',
        style: {},
        classList: classList(),
        addEventListener() {},
        dispatchEvent() {},
        setAttribute() {},
        querySelector: () => null,
        querySelectorAll: () => [],
      });
    }
    return elements.get(id);
  };
  return {
    getElementById,
    querySelector: () => null,
    querySelectorAll: () => [],
    addEventListener() {},
    createElement: () => getElementById(`tmp-${elements.size}`),
    body: { appendChild() {}, removeChild() {} },
  };
}

function loadApp() {
  const document = makeDocument();
  const context = {
    document,
    requestAnimationFrame: fn => fn(),
    localStorage: { getItem: () => null, setItem() {} },
    location: { search: '' },
    URLSearchParams,
    console,
    alert() {},
  };
  context.window = context;
  vm.createContext(context);
  // Same scripts, same order as index.html.
  vm.runInContext(fs.readFileSync(path.join(ROOT, 'iv-end-time.js'), 'utf8'), context, { filename: 'iv-end-time.js' });
  const src = fs.readFileSync(path.join(ROOT, 'app.js'), 'utf8');
  vm.runInContext(`${src}\n;globalThis.__app = { state, DRUGS };`, context, { filename: 'app.js' });
  const { state, DRUGS } = context.__app;
  const el = id => document.getElementById(id);
  return { app: context, state, DRUGS, el };
}

module.exports = { loadApp };
