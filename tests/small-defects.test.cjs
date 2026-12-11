'use strict';
// Regression tests for the small calculator defects N1 and N2 (found during the A1 calculator fix).
// Each test drives the real app.js like a user. Expected values come from the defect reports
// and the injection formula, never from the code under test:
//   injection: volume (mL) = (prescribed dose / vial dose, same unit) x diluent volume
//   N1: 500 mg from a 1 g vial in 10 mL gives 5 mL, and the proof must show both doses in one unit.
//   N2: a lab value typed in one panel must not show in the next panel opened.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { loadApp } = require('./support/load-app.cjs');

// Reads the main number of the result card, or null when the card is not on screen.
function shownValue(el) {
  const m = /class="result-value">\s*([^<]*?)\s*</.exec(el('calcResult').innerHTML);
  return m ? Number(m[1].replace(/,/g, '')) : null;
}

// Reads the "Formula Proof" text of the result card.
function proofText(el) {
  const m = /Formula Proof<\/div>\s*<div class="result-detail-value">([^<]*)<\/div>/.exec(el('calcResult').innerHTML);
  return m ? m[1].trim() : null;
}

const num = s => Number(s.replace(/,/g, ''));

// Types an injection order the way a nurse does: prescribed dose, vial dose and diluent volume, each with its unit.
function injection(t, { pres, presUnit, avail, availUnit, vol }) {
  t.app.openCalculator('injectionCalc');
  t.el('basicPrescribedDose').value = String(pres);
  t.el('basicPrescribedUnit').value = presUnit;
  t.el('basicAvailableDose').value = String(avail);
  t.el('basicAvailableUnit').value = availUnit;
  t.el('basicAvailVol').value = String(vol);
  t.app.recalculate(t.DRUGS.injectionCalc);
}

// The proof must read "(A unit ÷ B unit) × V mL" with one unit for both doses,
// and (A ÷ B) × V must equal the volume on the result card.
function assertProofMatchesVolume(t, expectedVolume) {
  const shown = shownValue(t.el);
  assert.ok(shown !== null && Math.abs(shown - expectedVolume) <= 0.005, `expected ${expectedVolume} mL on screen, got ${shown}`);
  const proof = proofText(t.el);
  assert.ok(proof, 'the result card shows a Formula Proof');
  const m = /^\(([\d.,]+)\s*(mcg|mg|g)\s*÷\s*([\d.,]+)\s*(mcg|mg|g)\)\s*×\s*([\d.,]+)\s*mL/.exec(proof);
  assert.ok(m, `proof shows a unit on both doses: "${proof}"`);
  assert.equal(m[2], m[4], `proof uses one unit for both doses: "${proof}"`);
  const arithmetic = (num(m[1]) / num(m[3])) * num(m[5]);
  assert.ok(Math.abs(arithmetic - expectedVolume) <= 0.005, `proof arithmetic ${arithmetic} equals ${expectedVolume} mL: "${proof}"`);
}

// ── N1: injection proof leaves out the unit conversion ──

test('N1: 500 mg from a 1 g vial in 10 mL gives 5 mL and the proof arithmetic gives 5 mL', () => {
  const t = loadApp();
  injection(t, { pres: 500, presUnit: 'mg', avail: 1, availUnit: 'g', vol: 10 });
  assertProofMatchesVolume(t, 5);
});

test('N1: 250 mcg from a 1 mg vial in 2 mL gives 0.5 mL and the proof arithmetic gives 0.5 mL', () => {
  const t = loadApp();
  injection(t, { pres: 250, presUnit: 'mcg', avail: 1, availUnit: 'mg', vol: 2 });
  assertProofMatchesVolume(t, 0.5);
});

test('N1: 2 g from a 500 mg vial in 5 mL gives 20 mL and the proof arithmetic gives 20 mL', () => {
  const t = loadApp();
  injection(t, { pres: 2, presUnit: 'g', avail: 500, availUnit: 'mg', vol: 5 });
  assertProofMatchesVolume(t, 20);
});

// A vial dose far smaller than the prescribed unit must not round to 0 in the proof.
// 0.001 g = 1,000 mcg, so the volume is (1,000 mcg / 7 mcg) x 1 mL = 142.857 mL.
test('N1: 0.001 g from a 7 mcg vial in 1 mL gives 142.86 mL and the proof arithmetic gives the same volume', () => {
  const t = loadApp();
  injection(t, { pres: 0.001, presUnit: 'g', avail: 7, availUnit: 'mcg', vol: 1 });
  assertProofMatchesVolume(t, 1000 / 7);
});

test('N1: 500 mg from a 1000 mg vial in 10 mL gives 5 mL and the proof shows mg on both doses', () => {
  const t = loadApp();
  injection(t, { pres: 500, presUnit: 'mg', avail: 1000, availUnit: 'mg', vol: 10 });
  assertProofMatchesVolume(t, 5);
});

// ── N2: lab value carries over between panels ──

function typeLab(t, field, value) {
  t.state[field] = value;
  t.app.recalculate(t.DRUGS[t.state.selectedDrug]);
}

// True when the result area shows any computed deficit or correction.
// K+ uses the result card, Na+ and NaHCO3 use the electrolyte rows.
function showsResult(t) {
  return /class="(result-value|electrolyte-result)"/.test(t.el('calcResult').innerHTML);
}

function inputValue(t, id) {
  const m = new RegExp(`id="${id}"[^>]*?value="([^"]*)"`).exec(t.el('calcPanelContent').innerHTML);
  assert.ok(m, `panel shows the ${id} input`);
  return m[1];
}

test('N2: K+ 3.0 typed, back, open Na+ Replacement: the Na+ lab field is blank', () => {
  const t = loadApp();
  t.app.openCalculator('potassium');
  typeLab(t, 'labValue', '3.0');
  t.app.closeCalculator();
  t.app.openCalculator('sodium');
  assert.equal(inputValue(t, 'calcLabValue'), '');
});

test('N2: after K+ 3.0, a nurse who types only the weight in Na+ Replacement gets no sodium deficit', () => {
  const t = loadApp();
  t.app.openCalculator('potassium');
  typeLab(t, 'labValue', '3.0');
  t.app.closeCalculator();
  t.app.openCalculator('sodium');
  typeLab(t, 'weight', '70');
  assert.equal(showsResult(t), false, 'no sodium deficit from the K+ level');
});

test('N2: Na+ 125 typed, back, open K+ Replacement: the K+ lab field is blank', () => {
  const t = loadApp();
  t.app.openCalculator('sodium');
  typeLab(t, 'labValue', '125');
  t.app.closeCalculator();
  t.app.openCalculator('potassium');
  assert.equal(inputValue(t, 'calcLabValue'), '');
});

test('N2: base deficit 8 typed in NaHCO3, back, open NaHCO3 again: the base deficit field is blank', () => {
  const t = loadApp();
  t.app.openCalculator('bicarb');
  typeLab(t, 'baseDeficit', '8');
  t.app.closeCalculator();
  t.app.openCalculator('bicarb');
  assert.equal(inputValue(t, 'calcBaseDeficit'), '');
  typeLab(t, 'weight', '70');
  assert.equal(showsResult(t), false, 'no bicarbonate dose from the last base deficit');
});

test('N2 control: a K+ level typed in the K+ panel still gives a deficit in that panel', () => {
  const t = loadApp();
  t.app.openCalculator('potassium');
  typeLab(t, 'weight', '70');
  typeLab(t, 'labValue', '3.0');
  assert.ok(showsResult(t), 'K+ 3.0 at 70 kg shows a deficit');
  assert.ok(shownValue(t.el) > 0, 'K+ 3.0 at 70 kg gives a positive deficit');
});

// ── N2 (decision O1): no shared input value from another panel may appear ──
// Expected values are the app's documented starting defaults: blank start time and bag volume,
// a 15 gtt/mL drip set, mg unit selects and the Adult patient type.

// The option marked selected inside the <select id="..."> of the open panel.
function selectedOption(t, id) {
  const m = new RegExp(`id="${id}"[\\s\\S]*?</select>`).exec(t.el('calcPanelContent').innerHTML);
  assert.ok(m, `panel shows the ${id} select`);
  const opt = /<option value="([^"]*)"\s*selected/.exec(m[0]);
  return opt ? opt[1] : null;
}

test('N2: an IV start time and bag volume typed for Dopamine do not appear in Dobutamine', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  Object.assign(t.state, { ivStart: '2026-12-11T08:00', ivCustomVolume: '150' });
  t.app.renderCalculatorPanel(t.DRUGS.dopamine);
  assert.equal(inputValue(t, 'ivStart'), '2026-12-11T08:00');
  t.app.closeCalculator();
  t.app.openCalculator('dobutamine');
  assert.equal(inputValue(t, 'ivStart'), '');
  assert.equal(inputValue(t, 'ivCustomVolume'), '');
});

test('N2: a 60 gtt/mL drip set picked for Dopamine does not carry into Dobutamine (default 15 gtt/mL)', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  t.state.ivDripSet = '60';
  t.app.closeCalculator();
  t.app.openCalculator('dobutamine');
  assert.equal(selectedOption(t, 'ivDripSet'), '15');
});

test('N2: g units picked in Injection Calculation do not carry into Liquid Calculation (default mg)', () => {
  const t = loadApp();
  t.app.openCalculator('injectionCalc');
  t.app.setBasicUnit('prescribed', 'g');
  t.app.setBasicUnit('available', 'g');
  t.app.closeCalculator();
  t.app.openCalculator('liquidCalc');
  assert.equal(selectedOption(t, 'basicPrescribedUnit'), 'mg');
  assert.equal(selectedOption(t, 'basicAvailableUnit'), 'mg');
});

test('N2: Pediatric picked in K+ Replacement does not carry into Na+ Replacement (default Adult)', () => {
  const t = loadApp();
  t.app.openCalculator('potassium');
  t.app.setPatientType('pedia');
  t.app.closeCalculator();
  t.app.openCalculator('sodium');
  assert.match(t.el('calcPanelContent').innerHTML, /class="vol-btn active"\s*onclick="setPatientType\('adult'\)"/);
  assert.doesNotMatch(t.el('calcPanelContent').innerHTML, /class="vol-btn active"\s*onclick="setPatientType\('pedia'\)"/);
});

test('N2 control: an IV start time survives a Dose/Rate mode switch in the same panel', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  t.state.ivStart = '2026-12-11T08:00';
  t.app.setCalcMode('rateToDose');
  assert.equal(inputValue(t, 'ivStart'), '2026-12-11T08:00');
});
