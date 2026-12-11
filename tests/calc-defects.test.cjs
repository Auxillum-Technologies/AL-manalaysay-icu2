'use strict';
// Regression tests for the calculator and dosing table defects F1 to F5, F13 and F33 to F35
// (icudrip scout review, 2026-12-11). Each test drives the real app.js like a user.
// Expected values come from the standard infusion formulas, never from the code under test:
//   mcg/kg/min: rate (cc/hr) = dose x weight x 60 / concentration (mcg/cc)
//   units/hr:   rate (cc/hr) = dose / concentration (units/cc)
//   units/kg/hr: rate (cc/hr) = dose x weight / concentration (units/cc)
//   units/min:  rate (cc/hr) = dose x 60 / concentration (units/cc)
//   liquid or injection: volume (mL) = (ordered dose / stock dose, same unit) x stock volume
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { loadApp } = require('./support/load-app.cjs');

// Reads the main number of the result card, or null when the card is not on screen.
function shownValue(el) {
  const m = /class="result-value">\s*([^<]*?)\s*</.exec(el('calcResult').innerHTML);
  return m ? Number(m[1]) : null;
}

function open(t, drugKey) {
  t.app.openCalculator(drugKey);
  return t.DRUGS[drugKey];
}

function type(t, fields) {
  Object.assign(t.state, fields);
  t.app.recalculate(t.DRUGS[t.state.selectedDrug]);
}

function table(t) {
  return t.app.generateDosingTableData(t.DRUGS[t.state.selectedDrug]);
}

function rowFor(data, dose) {
  return data.rows.find(r => r.dose === dose);
}

const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-9, `expected ${expected}, got ${actual}`);
// The result card rounds to 2 decimals, so a screen value can differ from the exact rate by up to 0.005.
const nearScreen = (actual, expected) => assert.ok(actual !== null && Math.abs(actual - expected) <= 0.005 + 1e-9, `expected ${expected} on screen, got ${actual}`);

// ── F1: heparin weight-based mode ──

test('F1: heparin units/kg/hr mode shows a patient weight input', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  assert.match(t.el('calcPanelContent').innerHTML, /id="calcWeight"/);
});

test('F1: heparin 18 units/kg/hr for 70 kg at 40 units/cc runs at 31.5 cc/hr', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  type(t, { weight: '70', dose: '18' });
  nearScreen(shownValue(t.el), (18 * 70) / 40);
});

test('F1: heparin units/kg/hr range check uses the hourly dose (dose x weight)', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  // 18 x 70 = 1,260 units/hr, inside the 500 to 2,500 units/hr range of the drug data.
  type(t, { weight: '70', dose: '18' });
  assert.match(t.el('doseWarning').innerHTML, /dose-warning success/);
  assert.doesNotMatch(t.el('doseWarning').innerHTML, /Below typical range/);
  // 500 x 70 = 35,000 units/hr, far above 2,500 units/hr.
  type(t, { dose: '500' });
  assert.match(t.el('doseWarning').innerHTML, /dose-warning danger/);
  // The range bar labels carry the unit of the range data, units/hr.
  assert.doesNotMatch(t.el('calcPanelContent').innerHTML, /500 units\/kg\/hr/);
});

test('F1: heparin units/kg/hr dosing table uses the typed weight, the per-kg unit and divisor 40', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  type(t, { weight: '70', dose: '18' });
  const data = table(t);
  const row = rowFor(data, 18);
  assert.ok(row, 'table has a row for 18 units/kg/hr');
  assert.match(row.doseFormatted, /units\/kg\/hr/);
  near(row.rate, (18 * 70) / 40);
  assert.match(row.formulaProof, /÷ 40 =/);
  // Every row stays inside 500 to 2,500 units/hr for 70 kg.
  for (const r of data.rows) assert.ok(r.dose * 70 >= 500 && r.dose * 70 <= 2500, `row ${r.dose} out of range`);
});

test('F1: heparin units/kg/hr dosing table needs a typed weight', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  const data = table(t);
  assert.equal(data.rows.length, 0);
  assert.match(data.message, /weight/i);
  t.app.openDosingTable();
  assert.doesNotMatch(t.el('dosingTableSub').textContent, /70 kg/);
});

// A table that a nurse can read: a bounded number of rows, each inside 500 to 2,500 units/hr.
for (const weight of [3, 0.5, 3000]) {
  test(`F1: heparin units/kg/hr dosing table for ${weight} kg stays readable and in range`, () => {
    const t = loadApp();
    open(t, 'heparin');
    t.app.setHeparinMode('unitsPerKgPerHr');
    type(t, { weight: String(weight), dose: '18' });
    const data = table(t);
    assert.ok(data.rows.length > 0 && data.rows.length <= 30, `${data.rows.length} rows`);
    for (const r of data.rows) {
      const hourly = r.dose * weight;
      assert.ok(hourly >= 500 && hourly <= 2500, `row ${r.dose} units/kg/hr = ${hourly} units/hr`);
      near(r.rate, (r.dose * weight) / 40);
    }
  });
}

// ── F13: weight kept between drugs ──

test('F13: the weight from the last drug does not carry into the next drug', () => {
  const t = loadApp();
  open(t, 'dopamine');
  type(t, { weight: '80' });
  t.app.closeCalculator();
  open(t, 'levophed');
  assert.equal(t.state.weight, '');
  assert.match(t.el('calcPanelContent').innerHTML, /id="calcWeight"[^>]*value=""/);
  t.app.closeCalculator();
  open(t, 'heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  type(t, { dose: '18' });
  assert.equal(shownValue(t.el), null, 'no flow rate before the user types a weight');
});

// ── F2: one custom mix for the calculator and the dosing table ──

test('F2: custom mix in the 100cc soluset gives the same rate in the calculator and the table', () => {
  const t = loadApp();
  open(t, 'dopamine');
  t.app.setVolume('100cc');
  t.app.setConc('custom');
  type(t, { presetCustomAmt: '200', weight: '70', dose: '5' });
  // 200 mg in 100 cc = 2,000 mcg/cc. 5 x 70 x 60 / 2,000 = 10.5 cc/hr.
  const expected = (5 * 70 * 60) / ((200 * 1000) / 100);
  nearScreen(shownValue(t.el), expected);
  const data = table(t);
  near(rowFor(data, 5).rate, expected);
  assert.match(data.concLabel, /2000 mcg\/cc/);
});

// ── F3: stale custom volume ──

test('F3: a custom volume typed earlier is not used after the user selects a bag', () => {
  const t = loadApp();
  open(t, 'dopamine');
  t.app.setVolume('custom');
  type(t, { presetCustomVol: '500', presetCustomAmt: '400' });
  t.app.setVolume('250cc');
  t.app.setConc('custom');
  type(t, { weight: '70', dose: '5' });
  // 400 mg in 250 cc = 1,600 mcg/cc. 5 x 70 x 60 / 1,600 = 13.125 cc/hr.
  const expected = (5 * 70 * 60) / ((400 * 1000) / 250);
  nearScreen(shownValue(t.el), expected);
  near(rowFor(table(t), 5).rate, expected);
});

test('F3: a custom volume from another drug does not reach Vasopressin', () => {
  const t = loadApp();
  open(t, 'dopamine');
  t.app.setVolume('custom');
  type(t, { presetCustomVol: '500', presetCustomAmt: '400' });
  t.app.closeCalculator();
  open(t, 'vasopressin');
  t.app.setConc('custom');
  type(t, { presetCustomAmt: '20', dose: '0.03' });
  // 20 units in the 100 cc bag = 0.2 units/cc. 0.03 x 60 / 0.2 = 9 cc/hr.
  nearScreen(shownValue(t.el), (0.03 * 60) / (20 / 100));
});

// ── F4: Custom Drip unit check ──

test('F4: Custom Drip refuses a units drug with a mcg/kg/min dose', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '25000', customDrugUnit: 'units', customTotalVol: '250', weight: '70', dose: '18' });
  assert.equal(t.state.customDoseUnit, 'mcg/kg/min');
  assert.equal(shownValue(t.el), null, 'no flow rate for mismatched units');
  assert.match(t.el('calcResult').innerHTML, /do not match/i);
  // Rate to dose has the same check.
  t.app.setCalcMode('rateToDose');
  type(t, { rate: '10' });
  assert.equal(shownValue(t.el), null);
  assert.match(t.el('calcResult').innerHTML, /do not match/i);
});

test('F4: Custom Drip accepts a units drug with a units/kg/hr dose', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '25000', customDrugUnit: 'units', customTotalVol: '250', customDoseUnit: 'units/kg/hr', weight: '70', dose: '18' });
  // 25,000 units in 250 mL = 100 units/mL. 18 x 70 / 100 = 12.6 cc/hr.
  nearScreen(shownValue(t.el), (18 * 70) / 100);
});

test('F4: Custom Drip refuses a mass drug with a units dose', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '200', customDrugUnit: 'mg', customTotalVol: '250', customDoseUnit: 'units/hr', dose: '1000' });
  assert.equal(shownValue(t.el), null);
  assert.match(t.el('calcResult').innerHTML, /do not match/i);
});

test('F2/F4: Custom Drip dosing table uses the Custom Drip mix of the calculator', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '400', customDrugUnit: 'mg', customTotalVol: '250', customDoseUnit: 'mcg/kg/min', weight: '70', dose: '5' });
  // 400 mg in 250 mL = 1,600 mcg/mL. 5 x 70 x 60 / 1,600 = 13.125 cc/hr.
  const expected = (5 * 70 * 60) / 1600;
  nearScreen(shownValue(t.el), expected);
  near(rowFor(table(t), 5).rate, expected);
});

test('F2/F4: Custom Drip dosing table uses units math for a units drug', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '25000', customDrugUnit: 'units', customTotalVol: '250', customDoseUnit: 'units/kg/hr', weight: '70', dose: '18' });
  // 25,000 units in 250 mL = 100 units/mL. 12 x 70 / 100 = 8.4 cc/hr.
  near(rowFor(table(t), 12).rate, (12 * 70) / 100);
  type(t, { customDoseUnit: 'units/hr' });
  // 10 / 100 = 0.1 cc/hr.
  near(rowFor(table(t), 10).rate, 10 / 100);
});

test('F4/F33: Custom Drip dosing table gives a message and no rows on a unit mismatch or a blank volume', () => {
  const t = loadApp();
  open(t, 'customDrip');
  type(t, { customDrugAmount: '25000', customDrugUnit: 'units', customTotalVol: '250', customDoseUnit: 'mcg/kg/min', weight: '70' });
  let data = table(t);
  assert.equal(data.rows.length, 0);
  assert.match(data.message, /do not match/i);

  type(t, { customDrugAmount: '400', customDrugUnit: 'mg', customTotalVol: '' });
  data = table(t);
  assert.equal(data.rows.length, 0);
  assert.match(data.message, /solution volume/);
  t.app.openDosingTable();
  assert.ok(t.el('dosingTableOverlay').classList.contains('open'));
  assert.match(t.el('dosingTableBody').innerHTML, /solution volume/);
  assert.doesNotMatch(t.el('dosingTableBody').innerHTML, /<table/);
});

// ── F5: heparin and vasopressin dosing tables with a custom mix ──

test('F5: heparin custom mix dosing table uses units/cc', () => {
  const t = loadApp();
  open(t, 'heparin');
  t.app.setConc('custom');
  type(t, { presetCustomAmt: '25000', dose: '1000' });
  // 25,000 units in the 250 cc bag = 100 units/cc. 1,000 / 100 = 10 cc/hr.
  nearScreen(shownValue(t.el), 1000 / 100);
  const data = table(t);
  assert.ok(data.rows.length > 0);
  near(rowFor(data, 500).rate, 500 / 100);
  assert.match(rowFor(data, 500).formulaProof, /500 ÷ 100 = 5 cc\/hr/);
  assert.doesNotMatch(data.concLabel, /mcg/);
});

test('F5: vasopressin custom mix dosing table has rows', () => {
  const t = loadApp();
  open(t, 'vasopressin');
  t.app.setConc('custom');
  type(t, { presetCustomAmt: '20', dose: '0.03' });
  const data = table(t);
  // 20 units in 100 cc = 0.2 units/cc. 0.01 x 60 / 0.2 = 3 cc/hr.
  near(rowFor(data, 0.01).rate, (0.01 * 60) / 0.2);
  t.app.openDosingTable();
  assert.ok(t.el('dosingTableOverlay').classList.contains('open'));
});

// ── F33: blank custom volume ──

test('F33: a blank custom volume gives no rate and asks for the volume', () => {
  const t = loadApp();
  open(t, 'dopamine');
  t.app.setVolume('custom');
  type(t, { presetCustomAmt: '200', weight: '70', dose: '5' });
  assert.equal(shownValue(t.el), null);
  assert.match(t.el('presetCustomConcSummary').textContent, /volume/i);
  const data = table(t);
  assert.equal(data.rows.length, 0);
  assert.match(data.message, /volume/i);
  t.app.openDosingTable();
  assert.ok(t.el('dosingTableOverlay').classList.contains('open'));
  assert.match(t.el('dosingTableBody').innerHTML, /solution volume/);
  assert.doesNotMatch(t.el('dosingTableBody').innerHTML, /<table/);
});

// ── F34: unit selectors in the basic formula dosing tables ──

function basicInputs(t, values) {
  for (const [id, value] of Object.entries(values)) t.el(id).value = String(value);
  t.app.recalculate(t.DRUGS[t.state.selectedDrug]);
}

test('F34: liquid dosing table converts a stock in g', () => {
  const t = loadApp();
  open(t, 'liquidCalc');
  basicInputs(t, { basicPrescribedDose: 50, basicPrescribedUnit: 'mg', basicAvailableDose: 1, basicAvailableUnit: 'g', basicAvailVol: 5 });
  // 1 g = 1,000 mg. (50 / 1,000) x 5 = 0.25 mL.
  nearScreen(shownValue(t.el), 0.25);
  const data = table(t);
  near(rowFor(data, 50).rate, (50 / 1000) * 5);
  assert.match(rowFor(data, 50).col6, /= 0\.25 mL/);
  assert.match(data.concLabel, /1 g/);
});

test('F34: injection dosing table converts a vial in g', () => {
  const t = loadApp();
  open(t, 'injectionCalc');
  basicInputs(t, { basicPrescribedDose: 500, basicPrescribedUnit: 'mg', basicAvailableDose: 1, basicAvailableUnit: 'g', basicAvailVol: 10 });
  // (500 mg / 1,000 mg) x 10 mL = 5 mL.
  near(rowFor(table(t), 500).rate, (500 / 1000) * 10);
});

test('F34: liquid dosing table rows follow the ordered dose unit', () => {
  const t = loadApp();
  open(t, 'liquidCalc');
  basicInputs(t, { basicPrescribedDose: 125, basicPrescribedUnit: 'mcg', basicAvailableDose: 0.25, basicAvailableUnit: 'mg', basicAvailVol: 5 });
  const data = table(t);
  // 0.25 mg = 250 mcg. (125 / 250) x 5 = 2.5 mL.
  const row = rowFor(data, 125);
  assert.match(row.col1, /125 mcg/);
  near(row.rate, (125 / 250) * 5);
});

test('F34: weight-based dosing table keeps the mcg/kg unit', () => {
  const t = loadApp();
  open(t, 'weightDoseBasic');
  basicInputs(t, { basicDosePerKg: 15, basicDosePerKgUnit: 'mcg', basicWeight: 20 });
  const data = table(t);
  const row = rowFor(data, 20);
  // 15 mcg/kg x 20 kg = 300 mcg.
  assert.equal(row.col2, '300 mcg');
  assert.match(row.col6, /15 mcg\/kg × 20 kg = 300 mcg/);
  assert.match(data.customHeaders[1], /\(mcg\)/);
  assert.doesNotMatch(data.concLabel, /mg\/kg/);
});

// ── F35: proof divisor on units-based tables ──

test('F35: heparin table proof divides by 40 units/cc', () => {
  const t = loadApp();
  open(t, 'heparin');
  const row = rowFor(table(t), 500);
  near(row.rate, 500 / 40);
  assert.match(row.formulaProof, /^500 ÷ 40 = 12\.5 cc\/hr$/);
});

test('F35: vasopressin table proof divides by 0.2 units/cc', () => {
  const t = loadApp();
  open(t, 'vasopressin');
  const row = rowFor(table(t), 0.01);
  near(row.rate, (0.01 * 60) / 0.2);
  assert.match(row.formulaProof, /^\(0\.01 × 60\) ÷ 0\.2 = 3 cc\/hr$/);
});
