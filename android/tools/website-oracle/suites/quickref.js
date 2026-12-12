// Scenarios for the Quick Reference panel: renderQuickRef and attachConverterListeners.
//
// The oracle registers elements only for the calculator panel, so this suite gives the
// Quick Reference inputs and result spans their own elements, then runs the website
// attachConverterListeners on them. Each element keeps its value as a browser number
// input does: a value that is not a valid floating-point number (for example "abc" or
// "Infinity"), or that is not finite (for example "1e400"), becomes "". This applies to
// typed text and to values that a listener sets.
//
// The fixture records, after each typed value, the value of every input and the text
// of the two result spans. It also records the page lines at the end.
'use strict';

const { htmlLines, normalizeLine } = require('../text');

const INPUTS = ['convKg', 'convLb', 'convC', 'convF', 'convMgdl', 'convMmol', 'convMmhg', 'convCmh2o',
  'mapSys', 'mapDia', 'pediaAge'];
const RESULTS = ['mapResult', 'pediaBpResult'];

// HTML "valid floating-point number".
const VALID_FLOAT = /^-?(\d+(\.\d+)?|\.\d+)([eE][+-]?\d+)?$/;

function numberInput(id) {
  const listeners = {};
  let value = '';
  return {
    id,
    get value() { return value; },
    set value(v) { v = String(v); value = VALID_FLOAT.test(v) && isFinite(Number(v)) ? v : ''; },
    textContent: '',
    style: {},
    addEventListener(type, fn) { (listeners[type] = listeners[type] || []).push(fn); },
    fire(type) { (listeners[type] || []).forEach(fn => fn({ target: this, type })); },
  };
}

function snapshot(o) {
  const doc = o.sandbox.document;
  return INPUTS.map(id => doc.getElementById(id).value)
    .concat(RESULTS.map(id => normalizeLine(doc.getElementById(id).textContent)));
}

function run(actions) {
  return (o) => {
    const doc = o.sandbox.document;
    const body = o.html('quickRefBody');
    for (const id of INPUTS) doc.__els.set(id, numberInput(id));
    for (const id of RESULTS) {
      const el = numberInput(id);
      el.textContent = new RegExp(`id="${id}"[^>]*>([^<]*)<`).exec(body)[1];
      doc.__els.set(id, el);
    }
    o.call('attachConverterListeners');
    const after = [snapshot(o)];
    for (const [id, text] of actions) {
      const el = doc.getElementById(id);
      el.value = text;
      el.fire('input');
      el.fire('change');
      after.push(snapshot(o));
    }
    // The page with the current text of each result span.
    const page = body.replace(/(<span id="(mapResult|pediaBpResult)"[^>]*>)[^<]*(<\/span>)/g,
      (all, open, id, close) => open + doc.getElementById(id).textContent + close);
    return { qr_actions: actions, qr_after: after, qr_lines: htmlLines(page) };
  };
}

exports.scenarios = ({ rng }) => {
  const r = rng(20261211);
  const values = ['', '0', '-0', '70', '-5', '3.25', '.5', '1e3', '1e-7', '1e400', '98.6', '37', '180',
    '0.0555', '12.345678', 'abc', '-', '100', '2.2', '1.36'];
  const out = [];
  const pairs = [['convKg', 'convLb'], ['convC', 'convF'], ['convMgdl', 'convMmol'], ['convMmhg', 'convCmh2o']];
  // Every converter direction with every value.
  for (const [a, b] of pairs) {
    for (const id of [a, b]) {
      out.push({ name: `${id} each value`, steps: [['call', 'renderQuickRef']], page: false,
        extra: run(values.map(v => [id, v])) });
    }
  }
  out.push({ name: 'static page', steps: [['call', 'renderQuickRef']], page: false, extra: run([]) });
  out.push({ name: 'map normal', steps: [['call', 'renderQuickRef']], page: false,
    extra: run([['mapSys', '120'], ['mapDia', '80']]) });
  out.push({ name: 'map one side then cleared', steps: [['call', 'renderQuickRef']], page: false,
    extra: run([['mapDia', '60'], ['mapSys', '90'], ['mapSys', ''], ['mapSys', '95.5'], ['mapDia', 'abc']]) });
  out.push({ name: 'pedia age values', steps: [['call', 'renderQuickRef']], page: false,
    extra: run(['', '0', '1', '2.5', '10', '-40', '1e400', 'abc', '0.25', '17'].map(v => ['pediaAge', v])) });
  out.push({ name: 'map large and non-finite values', steps: [['call', 'renderQuickRef']], page: false,
    extra: run([['mapSys', '1e400'], ['mapDia', '-1e400'], ['mapSys', '1e308'], ['mapDia', '1e308'],
      ['mapDia', '-1e308'], ['mapSys', '-1e308']]) });
  // A browser number input empties text that is not a valid floating-point number: a "."
  // without a digit after it, and spaces around the number (review finding F6).
  out.push({ name: 'text that a number input empties', steps: [['call', 'renderQuickRef']], page: false,
    extra: run([['convKg', '5.'], ['convKg', '70'], ['convLb', ' 70 '], ['convC', '37.'], ['mapSys', '120'],
      ['mapDia', '80.'], ['mapDia', ' 80'], ['pediaAge', '5. '], ['pediaAge', '.5'], ['convF', '5.e2']]) });
  // Random sequences over all inputs.
  for (let i = 0; i < 24; i++) {
    const actions = [];
    const n = 4 + Math.floor(r.next() * 10);
    for (let k = 0; k < n; k++) actions.push([r.pick(INPUTS), r.pick(values)]);
    out.push({ name: `random #${i}`, steps: [['call', 'renderQuickRef']], page: false, extra: run(actions) });
  }
  return out;
};
