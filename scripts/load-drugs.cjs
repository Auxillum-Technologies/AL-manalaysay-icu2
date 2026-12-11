'use strict';
// Reads the DRUGS object from app.js without running the browser code.
const fs = require('fs');
const path = require('path');
const vm = require('vm');

function extractObjectLiteral(src, marker) {
  const start = src.indexOf(marker);
  if (start === -1) throw new Error(`Marker not found: ${marker}`);
  let i = src.indexOf('{', start);
  const open = i;
  let depth = 0;
  let quote = null;
  for (; i < src.length; i++) {
    const ch = src[i];
    if (quote) {
      if (ch === '\\') { i++; continue; }
      if (ch === quote) quote = null;
      continue;
    }
    if (ch === '"' || ch === "'" || ch === '`') { quote = ch; continue; }
    if (ch === '/' && src[i + 1] === '/') { i = src.indexOf('\n', i); continue; }
    if (ch === '/' && src[i + 1] === '*') { i = src.indexOf('*/', i) + 1; continue; }
    if (ch === '{') depth++;
    if (ch === '}' && --depth === 0) return src.slice(open, i + 1);
  }
  throw new Error('Unbalanced braces');
}

function readApp(root) {
  return fs.readFileSync(path.join(root, 'app.js'), 'utf8');
}

function loadDrugs(root = path.join(__dirname, '..')) {
  return vm.runInNewContext('(' + extractObjectLiteral(readApp(root), 'const DRUGS =') + ')', {});
}

// Loads the app's own calculateDoseToRate, so the generated pages use the exact
// formula the calculator uses. Heparin is computed in units/hr mode.
function loadDoseToRate(root = path.join(__dirname, '..')) {
  const src = readApp(root);
  const marker = 'function calculateDoseToRate(';
  const start = src.indexOf(marker);
  const body = extractObjectLiteral(src, marker);
  const header = src.slice(start, src.indexOf('{', start));
  const context = { state: { heparinMode: 'unitsPerHr' } };
  vm.runInNewContext(header + body + '\nthis.calculateDoseToRate = calculateDoseToRate;', context);
  return context.calculateDoseToRate;
}

module.exports = { loadDrugs, loadDoseToRate, extractObjectLiteral };
