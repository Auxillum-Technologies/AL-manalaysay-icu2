'use strict';
// Regression tests for the six website defects found during the Android app review (2026-12-11),
// plus the 300 kg weight warning. Each test drives the real app.js like a user.
// Expected values come from the formulas and the review findings, never from the code under test:
//   tablet:     tablets = ordered dose (mg) / tablet strength (mg), both converted to mg
//   fentanyl:   volume (mL) = dose (mcg) / concentration (mcg/mL)
//   syringe:    the smallest standard syringe (1, 3, 5, 10, 20, 30, 50, 60 mL) that holds the volume
//   mcg/kg/min: rate (cc/hr) = dose x weight x 60 / concentration (mcg/cc)
//   weight:     a weight above 300 kg shows a warning and keeps the result; 300 kg shows no warning
//   0 or less:  a weight or a dose of 0 or less shows a message and no result. A partial zero
//               (only "0" and at most one ".", such as "0", "0.", ".", ".0", "00") shows no result
//               and no message, because the user may still be typing a value below 1.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { loadApp } = require('./support/load-app.cjs');

const WEIGHT_WARNING = 'Weight is above 300 kg. Check that the patient weight is correct.';
const WEIGHT_NOT_POSITIVE = 'Weight must be more than 0 kg. Enter the patient weight.';
const DOSE_NOT_POSITIVE = 'Dose must be more than 0. Enter the dose.';

// Reads the main number of the result card, or null when the card is not on screen.
function shownValue(el) {
  const m = /class="result-value">\s*([^<]*?)\s*</.exec(el('calcResult').innerHTML);
  return m ? Number(m[1].replace(/,/g, '')) : null;
}

// Reads one detail of the result card by its label, or null.
function detail(el, label) {
  const re = new RegExp(`${label}</div>\\s*<div class="result-detail-value">([^<]*)</div>`);
  const m = re.exec(el('calcResult').innerHTML);
  return m ? m[1].trim() : null;
}

const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-9, `expected ${expected}, got ${actual}`);
// The result card rounds to 2 decimals, so a screen value can differ from the exact value by up to 0.005.
const nearScreen = (actual, expected) => assert.ok(actual !== null && Math.abs(actual - expected) <= 0.005 + 1e-9, `expected ${expected} on screen, got ${actual}`);

// Types into state-backed fields (weight, dose, custom mix), then recalculates as the input listener does.
function type(t, fields) {
  Object.assign(t.state, fields);
  t.app.recalculate(t.DRUGS[t.state.selectedDrug]);
}

// Types into fields that the calculator reads from the page (basic formulas and fentanyl).
function typeInputs(t, values) {
  for (const [id, value] of Object.entries(values)) t.el(id).value = String(value);
  t.app.recalculate(t.DRUGS[t.state.selectedDrug]);
}

// The text under a field: the message for a value of 0 or less, or the weight warning.
const messageOf = (t, id) => t.el(`${id}Message`).innerHTML;

// ── 1: tablet dosing table converts the tablet strength to mg ──

function tabletTable(t, avail, availUnit) {
  t.app.openCalculator('tabletCalc');
  typeInputs(t, { basicAvailableDose: avail, basicAvailableUnit: availUnit });
  return t.app.generateDosingTableData(t.DRUGS.tabletCalc);
}

test('1: tablet dosing table with a 300 mcg strength divides by 0.3 mg', () => {
  const t = loadApp();
  const data = tabletTable(t, 300, 'mcg');
  const row = data.rows.find(r => r.dose === 62.5);
  // 300 mcg = 0.3 mg. 62.5 mg / 0.3 mg = 208.33 tablets.
  near(row.rate, 62.5 / 0.3);
  assert.equal(row.col2, '208.33 Tabs');
  assert.equal(row.col4, '0.3 mg/tab');
  assert.equal(row.col6, '62.5 mg ÷ 0.3 mg/tab = 208.33 Tabs');
  assert.equal(data.concLabel, 'Tablet Strength: 300 mcg/tab');
});

test('1: tablet dosing table with a 0.5 g strength divides by 500 mg', () => {
  const t = loadApp();
  const data = tabletTable(t, 0.5, 'g');
  // 0.5 g = 500 mg. 250 mg / 500 mg = 0.5 tablet.
  const row = data.rows.find(r => r.dose === 250);
  near(row.rate, 250 / 500);
  assert.equal(row.col6, '250 mg ÷ 500 mg/tab = 0.5 Tabs');
});

test('1: tablet dosing table shows a converted strength without float noise', () => {
  const t = loadApp();
  // 1.005 g = 1,005 mg. 250 mg / 1,005 mg = 0.249 tablet.
  const data = tabletTable(t, 1.005, 'g');
  const row = data.rows.find(r => r.dose === 250);
  assert.ok(Math.abs(row.rate - 250 / 1005) < 1e-12);
  assert.equal(row.col4, '1005 mg/tab');
  assert.equal(row.col6, '250 mg ÷ 1005 mg/tab = 0.25 Tabs');
});

test('1: tablet dosing table keeps a very small mcg strength exact', () => {
  const t = loadApp();
  // 0.07 mcg = 0.00007 mg. The text must not round it to 0.0001 or 0.
  const data = tabletTable(t, 0.07, 'mcg');
  assert.equal(data.rows[0].col4, '0.00007 mg/tab');
});

test('1: tablet dosing table row agrees with the calculator for a mcg strength', () => {
  const t = loadApp();
  const data = tabletTable(t, 300, 'mcg');
  typeInputs(t, { basicPrescribedDose: 125, basicPrescribedUnit: 'mg' });
  // 125 mg / 0.3 mg = 416.67 tablets, on the result card and in the table.
  nearScreen(shownValue(t.el), 125 / 0.3);
  near(data.rows.find(r => r.dose === 125).rate, 125 / 0.3);
});

test('1: the tablet dosing table opens and its export text has the mg values', () => {
  const t = loadApp();
  tabletTable(t, 300, 'mcg');
  t.app.openDosingTable();
  assert.ok(t.el('dosingTableOverlay').classList.contains('open'));
  assert.match(t.el('dosingTableBody').innerHTML, /208\.33 Tabs/);
  let copied = '';
  t.app.navigator = { clipboard: { writeText: text => { copied = text; return Promise.resolve(); } } };
  t.app.copyDosingTableTSV();
  assert.match(copied, /62\.5 mg\t208\.33 Tabs/);
  assert.doesNotMatch(copied, /300 mg\/tab/);
});

// ── 2: Vasopressin custom mixture amount is in units ──

function customAmountField(t, drugKey) {
  t.app.openCalculator(drugKey);
  t.app.setConc('custom');
  return /<input[^>]*id="presetCustomAmt"[^>]*>\s*<span class="input-suffix">([^<]*)<\/span>/.exec(t.el('calcPanelContent').innerHTML);
}

test('2: Vasopressin custom mixture amount field says units in its label and accessible name', () => {
  const t = loadApp();
  const m = customAmountField(t, 'vasopressin');
  assert.ok(m, 'custom amount field is on screen');
  assert.equal(m[1], 'units');
  assert.match(m[0], /aria-label="[^"]*units[^"]*"/);
  assert.doesNotMatch(m[0], /aria-label="[^"]*\bmg\b/);
  // 20 units in the 100 cc bag = 0.2 units/cc, the same unit as the label.
  type(t, { presetCustomAmt: '20' });
  assert.match(t.el('presetCustomConcSummary').textContent, /0\.2 U\/cc/);
});

test('2: a mass drug custom mixture amount field still says mg', () => {
  const t = loadApp();
  const m = customAmountField(t, 'dopamine');
  assert.equal(m[1], 'mg');
  assert.match(m[0], /aria-label="[^"]*\bmg\b[^"]*"/);
});

// ── 3: fentanyl syringe holds the volume ──

const syringeCases = [
  // [dose mcg at 50 mcg/mL, volume mL, smallest standard syringe that holds the volume]
  [25, 0.5, '1 mL Tuberculin Syringe'],
  [50, 1, '1 mL Tuberculin Syringe'],
  [100, 2, '3 mL Syringe'],
  [250, 5, '5 mL Syringe'],
  [300, 6, '10 mL Syringe'],
  [500, 10, '10 mL Syringe'],
  [750, 15, '20 mL Syringe'],
  [1500, 30, '30 mL Syringe'],
  [2000, 40, '50 mL Syringe'],
  [3000, 60, '60 mL Syringe'],
];
for (const [dose, volume, syringe] of syringeCases) {
  test(`3: fentanyl ${dose} mcg at 50 mcg/mL = ${volume} mL recommends the ${syringe}`, () => {
    const t = loadApp();
    t.app.openCalculator('fentanyl');
    t.app.setCalcMode('rateToDose');
    typeInputs(t, { fentanylConc: 50, fentanylDose: dose });
    nearScreen(shownValue(t.el), dose / 50);
    assert.equal(detail(t.el, 'Syringe Recommendation'), syringe);
  });
}

test('3: fentanyl volume above 60 mL says to use more than one syringe', () => {
  const t = loadApp();
  t.app.openCalculator('fentanyl');
  t.app.setCalcMode('rateToDose');
  // 3,050 mcg / 50 mcg/mL = 61 mL, more than the largest standard syringe.
  typeInputs(t, { fentanylConc: 50, fentanylDose: 3050 });
  assert.match(detail(t.el, 'Syringe Recommendation'), /more than one syringe/i);
  assert.doesNotMatch(detail(t.el, 'Syringe Recommendation'), /^\d+ mL Syringe$/);
});

// ── 4: a weight or a dose of 0 or less ──

test('4: dopamine -70 kg and -5 mcg/kg/min shows no flow rate and both messages', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '-70', dose: '-5' });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_NOT_POSITIVE));
  assert.match(messageOf(t, 'calcDose'), new RegExp(DOSE_NOT_POSITIVE));
  // The negative dose gets no range check and the range marker stays at the start.
  assert.equal(t.el('doseWarning').innerHTML.trim(), '');
  assert.equal(t.el('doseMarker').style.left, '0%');
});

test('4: dopamine with a negative weight and a valid dose shows no flow rate', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '-70', dose: '5' });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_NOT_POSITIVE));
  assert.equal(messageOf(t, 'calcDose').trim(), '');
});

test('4: dopamine rate to dose with a negative weight shows no dose', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  t.app.setCalcMode('rateToDose');
  type(t, { weight: '-70', rate: '10' });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_NOT_POSITIVE));
});

test('4: dopamine dosing table never uses a negative weight', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '-70', dose: '5' });
  const data = t.app.generateDosingTableData(t.DRUGS.dopamine);
  for (const r of data.rows) assert.ok(!(r.rate < 0), `row ${r.dose} has rate ${r.rate}`);
});

test('4: weight-based dosing table never uses a negative dose per kg', () => {
  const t = loadApp();
  t.app.openCalculator('weightDoseBasic');
  typeInputs(t, { basicDosePerKg: -15 });
  const data = t.app.generateDosingTableData(t.DRUGS.weightDoseBasic);
  for (const r of data.rows) assert.ok(!(r.rate < 0), `row ${r.dose} kg has total ${r.rate}`);
  assert.doesNotMatch(data.rows[0].col4, /-/);
});

test('4: a dose of exactly 0 with other text such as "-0" shows the message', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '70', dose: '-0' });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'calcDose'), new RegExp(DOSE_NOT_POSITIVE));
});

for (const partial of ['0', '0.', '.', '.0', '00', '0.00']) {
  test(`4: a partial zero "${partial}" shows no result and no message`, () => {
    const t = loadApp();
    t.app.openCalculator('dopamine');
    type(t, { weight: partial, dose: partial });
    assert.equal(shownValue(t.el), null);
    assert.equal(messageOf(t, 'calcWeight').trim(), '');
    assert.equal(messageOf(t, 'calcDose').trim(), '');
  });
}

test('4: ".05" after the partial zero ".0" gives a flow rate', () => {
  const t = loadApp();
  t.app.openCalculator('levophed');
  type(t, { weight: '70', dose: '.0' });
  assert.equal(shownValue(t.el), null);
  type(t, { dose: '.05' });
  assert.ok(shownValue(t.el) > 0);
  assert.equal(messageOf(t, 'calcDose').trim(), '');
});

// Every weight and dose field, in each calculator that has it.
const stateFieldCases = [
  ['potassium', 'calcWeight', { labValue: '3', weight: '-70' }, WEIGHT_NOT_POSITIVE],
  ['sodium', 'calcWeight', { labValue: '130', weight: '-70' }, WEIGHT_NOT_POSITIVE],
  ['bicarb', 'calcWeight', { baseDeficit: '10', weight: '-70' }, WEIGHT_NOT_POSITIVE],
  ['heparin', 'calcDose', { dose: '-1000' }, DOSE_NOT_POSITIVE],
];
for (const [drugKey, id, fields, message] of stateFieldCases) {
  test(`4: ${drugKey} ${id} below 0 shows the message and no result`, () => {
    const t = loadApp();
    t.app.openCalculator(drugKey);
    type(t, fields);
    assert.equal(t.el('calcResult').innerHTML.trim(), '');
    assert.match(messageOf(t, id), new RegExp(message));
  });
}

test('4: Custom Drip negative weight and negative dose show the messages and no result', () => {
  const t = loadApp();
  t.app.openCalculator('customDrip');
  type(t, { customDrugAmount: '400', customTotalVol: '250', weight: '-70', dose: '-5' });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_NOT_POSITIVE));
  assert.match(messageOf(t, 'calcDose'), new RegExp(DOSE_NOT_POSITIVE));
});

const basicCases = [
  ['tabletCalc', 'basicPrescribedDose', { basicPrescribedDose: -500, basicAvailableDose: 250 }, DOSE_NOT_POSITIVE],
  ['liquidCalc', 'basicPrescribedDose', { basicPrescribedDose: -250, basicAvailableDose: 125, basicAvailVol: 5 }, DOSE_NOT_POSITIVE],
  ['injectionCalc', 'basicPrescribedDose', { basicPrescribedDose: -500, basicAvailableDose: 1000, basicAvailVol: 10 }, DOSE_NOT_POSITIVE],
  ['weightDoseBasic', 'basicDosePerKg', { basicDosePerKg: -15, basicWeight: 20 }, DOSE_NOT_POSITIVE],
  ['weightDoseBasic', 'basicWeight', { basicDosePerKg: 15, basicWeight: -20 }, WEIGHT_NOT_POSITIVE],
];
for (const [drugKey, id, values, message] of basicCases) {
  test(`4: ${drugKey} ${id} below 0 shows the message and no result`, () => {
    const t = loadApp();
    t.app.openCalculator(drugKey);
    typeInputs(t, values);
    assert.equal(shownValue(t.el), null);
    assert.match(messageOf(t, id), new RegExp(message));
  });
}

test('4: weight-based dosing total given dose below 0 shows the message and no result', () => {
  const t = loadApp();
  t.app.openCalculator('weightDoseBasic');
  t.app.setCalcMode('rateToDose');
  typeInputs(t, { basicTotalGivenDose: -300, basicWeight: 20 });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'basicTotalGivenDose'), new RegExp(DOSE_NOT_POSITIVE));
});

test('4: fentanyl dose below 0 shows the message and no volume', () => {
  const t = loadApp();
  t.app.openCalculator('fentanyl');
  t.app.setCalcMode('rateToDose');
  typeInputs(t, { fentanylConc: 50, fentanylDose: -500 });
  assert.equal(shownValue(t.el), null);
  assert.match(messageOf(t, 'fentanylDose'), new RegExp(DOSE_NOT_POSITIVE));
});

// ── 5: clearing a valid custom amount ──

test('5: clearing a valid custom amount removes the dose warning and resets the range marker', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  t.app.setConc('custom');
  type(t, { presetCustomAmt: '200', weight: '70', dose: '5' });
  assert.match(t.el('doseWarning').innerHTML, /Within range/);
  assert.notEqual(t.el('doseMarker').style.left, '0%');
  type(t, { presetCustomAmt: '' });
  assert.equal(shownValue(t.el), null);
  assert.equal(t.el('doseWarning').innerHTML.trim(), '');
  assert.equal(t.el('doseMarker').style.left, '0%');
});

// ── 6: every input resets when a calculator opens ──

// Values that are not shown or typed in a calculator: the drug list filters and a display toggle.
const NOT_CALCULATOR_INPUTS = new Set(['selectedDrug', 'selectedCategory', 'searchQuery', 'showFormulaBreakdown', 'currentDrug']);

function inputSnapshot(state) {
  return JSON.parse(JSON.stringify(Object.fromEntries(
    Object.entries(state).filter(([k]) => !NOT_CALCULATOR_INPUTS.has(k)),
  )));
}

for (const drugKey of ['customDrip', 'heparin', 'fentanyl', 'dopamine', 'vasopressin', 'tabletCalc']) {
  test(`6: every input of ${drugKey} resets when the calculator opens again`, () => {
    const t = loadApp();
    t.app.openCalculator(drugKey);
    const fresh = inputSnapshot(t.state);
    // The user changes every input, including the ones named in the review.
    t.app.setCalcMode('rateToDose');
    t.app.setHeparinMode('unitsPerKgPerHr');
    t.app.setPatientType('pedia');
    Object.assign(t.state, {
      customDrugAmount: '400', customDrugUnit: 'mcg', customTotalVol: '500', customDoseUnit: 'mg/hr',
      fentanylConc: 10, weight: '80', dose: '7', rate: '12', labValue: '3', baseDeficit: '8',
      presetCustomVol: '150', presetCustomAmt: '300', ivStart: '2026-12-11T08:00', ivCustomVolume: '500', ivDripSet: '60',
      selectedVolume: 'custom', selectedConc: 'custom',
      basicUnits: { prescribed: 'g', available: 'mcg', dosePerKg: 'mcg', totalGiven: 'g' },
    });
    for (const k of Object.keys(t.state)) {
      if (!NOT_CALCULATOR_INPUTS.has(k) && !(k in fresh)) assert.fail(`input ${k} has no value when the calculator opens`);
    }
    t.app.closeCalculator();
    t.app.openCalculator(drugKey);
    assert.deepEqual(inputSnapshot(t.state), fresh);
  });
}

test('6: Custom Drip opens with a blank amount, mg, a blank volume and mcg/kg/min on screen', () => {
  const t = loadApp();
  t.app.openCalculator('customDrip');
  type(t, { customDrugAmount: '400', customDrugUnit: 'mcg', customTotalVol: '500', customDoseUnit: 'mg/hr' });
  t.app.closeCalculator();
  t.app.openCalculator('customDrip');
  const html = t.el('calcPanelContent').innerHTML;
  assert.match(html, /id="customDrugAmount"[^>]*value=""/);
  assert.match(html, /id="customTotalVol"[^>]*value=""/);
  assert.match(html, /<option value="mg" selected>/);
  assert.doesNotMatch(html, /<option value="mcg" selected>/);
  assert.match(html, /<option value="mcg\/kg\/min" selected>/);
});

test('6: heparin opens in units/hr mode and fentanyl opens at 50 mcg/mL', () => {
  const t = loadApp();
  t.app.openCalculator('heparin');
  t.app.setHeparinMode('unitsPerKgPerHr');
  t.app.closeCalculator();
  t.app.openCalculator('heparin');
  assert.equal(t.state.heparinMode, 'unitsPerHr');
  assert.doesNotMatch(t.el('calcPanelContent').innerHTML, /id="calcWeight"/);

  t.app.openCalculator('fentanyl');
  typeInputs(t, { fentanylConc: 10, fentanylVol: 1 });
  t.app.closeCalculator();
  t.app.openCalculator('fentanyl');
  assert.match(t.el('calcPanelContent').innerHTML, /id="fentanylConc"[^>]*value="50"/);
});

// ── 300 kg weight warning ──

test('300 kg: dopamine at 300 kg shows no weight warning', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '300', dose: '5' });
  assert.doesNotMatch(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_WARNING));
  // 5 x 300 x 60 / 800 = 112.5 cc/hr.
  nearScreen(shownValue(t.el), (5 * 300 * 60) / 800);
});

test('300 kg: dopamine at 300.1 kg shows the weight warning and keeps the flow rate', () => {
  const t = loadApp();
  t.app.openCalculator('dopamine');
  type(t, { weight: '300.1', dose: '5' });
  assert.match(messageOf(t, 'calcWeight'), new RegExp(WEIGHT_WARNING));
  // 5 x 300.1 x 60 / 800 = 112.5375 cc/hr.
  nearScreen(shownValue(t.el), (5 * 300.1 * 60) / 800);
});

const weightFieldCases = [
  ['heparin', 'calcWeight', t => { t.app.setHeparinMode('unitsPerKgPerHr'); type(t, { dose: '18' }); }],
  ['customDrip', 'calcWeight', t => type(t, { customDrugAmount: '400', customTotalVol: '250', dose: '5' })],
  ['potassium', 'calcWeight', t => type(t, { labValue: '3' })],
  ['sodium', 'calcWeight', t => type(t, { labValue: '130' })],
  ['bicarb', 'calcWeight', t => type(t, { baseDeficit: '10' })],
];
for (const [drugKey, id, setup] of weightFieldCases) {
  test(`300 kg: ${drugKey} ${id} warns at 300.1 kg and not at 300 kg`, () => {
    const t = loadApp();
    t.app.openCalculator(drugKey);
    setup(t);
    type(t, { weight: '300' });
    assert.doesNotMatch(messageOf(t, id), new RegExp(WEIGHT_WARNING));
    type(t, { weight: '300.1' });
    assert.match(messageOf(t, id), new RegExp(WEIGHT_WARNING));
    assert.notEqual(t.el('calcResult').innerHTML.trim(), '', 'the result stays on screen');
  });
}

test('300 kg: weight-based dosing basicWeight warns at 300.1 kg and keeps the dose', () => {
  const t = loadApp();
  t.app.openCalculator('weightDoseBasic');
  typeInputs(t, { basicDosePerKg: 15, basicWeight: 300 });
  assert.doesNotMatch(messageOf(t, 'basicWeight'), new RegExp(WEIGHT_WARNING));
  typeInputs(t, { basicWeight: 300.1 });
  assert.match(messageOf(t, 'basicWeight'), new RegExp(WEIGHT_WARNING));
  // 15 mg/kg x 300.1 kg = 4,501.5 mg.
  nearScreen(shownValue(t.el), 15 * 300.1);
});
