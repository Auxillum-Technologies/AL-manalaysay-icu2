// Scenarios for the bedside dosing tables: openDosingTable, generateDosingTableData,
// and the cells of exportDosingTableCSV.
//
// Each scenario opens a calculator and types into it, then the extra() function records:
// - fields: the website inputs that the table reads, with their values (the app must
//   have the same fields);
// - data: the generateDosingTableData result (strings in app text, numbers as JS text);
// - opened, sub, modal: whether the modal opens, its subtitle, and its body text lines;
// - csv: the rows of the downloaded CSV, cell by cell, or null when nothing downloads.
//
// The tablet table (app.js generateDosingTableData, tabletCalc branch) reads `availUnit`,
// which that branch never declares, so the website throws a ReferenceError there. It also
// divides the dose in mg by the tablet strength in its own unit (300 mcg/tab gives 0.21
// tabs for 62.5 mg). The app table is a deliberate difference (review finding F4): it
// divides the dose by the strength in mg, as the tablet calculator does. For a tablet
// scenario this suite therefore supplies `availUnit` (the same
// basicUnitValue('basicAvailableUnit', 'available') that the liquid branch declares) and
// gives the website code the strength in mg (1 mg = 1000 mcg, 1 g = 1000 mg). The subtitle
// keeps the strength as the user typed it.
//
// appTable records the table that the app must show when it differs from the website table
// by a deliberate rule (Android 0.1 review findings F2, F3, F4). It is made from the website
// table and the website inputs with these rules, never from the Rust code:
// - The electrolyte calculators and Custom Drip have no table: no data rows, no screen, no
//   export.
// - A table never uses an example value for a blank input. When an input that the table
//   needs is blank or not above 0, the table is the message "Enter <inputs> in the
//   calculator first." with no rows and no export. The website uses 70 kg for a blank
//   weight and example values for the formula tables.
// - Only a drip table of a drug with a weight field (needsPatientWeight) has a patient
//   weight. Every other table (a drip without a weight field, a formula table, Fentanyl, a
//   protocol) has no weight line in the subtitle, the information boxes, and the export.
//   The weight-based dosing table lists the weights in a column.
'use strict';

const { toAppText, normalizeLine, htmlLines } = require('../text');

const TABLE_FIELDS = ['fentanylConc', 'basicAvailableDose', 'basicAvailVol', 'basicTotalVol', 'basicDropFactor',
  'basicDosePerKg', 'basicPrescribedUnit', 'basicAvailableUnit', 'basicDosePerKgUnit'];

const ROW_KEYS = ['doseFormatted', 'rateFormatted', 'macroGttsFormatted', 'microGttsFormatted',
  'hourlyDrugFormatted', 'formulaProof', 'col1', 'col2', 'col3', 'col4', 'col5', 'col6'];

// One line of the CSV text as cells. A quoted cell may hold commas and doubled quotes.
function csvCells(line) {
  if (line === '') return [];
  const cells = [];
  let i = 0;
  for (;;) {
    if (line[i] === '"') {
      let v = '';
      i++;
      while (i < line.length) {
        if (line[i] === '"') {
          if (line[i + 1] === '"') { v += '"'; i += 2; } else { i++; break; }
        } else v += line[i++];
      }
      cells.push(v);
      if (line[i] !== ',') break;
      i++;
    } else {
      const j = line.indexOf(',', i);
      if (j < 0) { cells.push(line.slice(i)); break; }
      cells.push(line.slice(i, j));
      i = j + 1;
    }
  }
  return cells;
}

function tableData(data) {
  if (!data) return null;
  const out = {
    concLabel: toAppText(data.concLabel),
    weight: data.weight === null || data.weight === undefined ? null : String(data.weight),
  };
  if (data.doseUnit !== undefined) out.doseUnit = toAppText(data.doseUnit);
  if (data.customHeaders) out.customHeaders = data.customHeaders.map(toAppText);
  if (data.message !== undefined) out.message = toAppText(data.message);
  // A row is an array, to keep the fixture small: [dose, rate, doseFormatted, rateFormatted,
  // macroGttsFormatted, microGttsFormatted, hourlyDrugFormatted, formulaProof], then
  // col1..col6 when the website row has them, with null for a column that equals its
  // formatted field. Numbers are JS text.
  out.rows = data.rows.map(r => {
    const row = [String(r.dose), String(r.rate), ...ROW_KEYS.slice(0, 6).map(k => toAppText(r[k]))];
    if (r.col1 !== undefined) {
      ROW_KEYS.slice(6).forEach((k, i) => {
        const v = toAppText(r[k]);
        row.push(v === row[2 + i] ? null : v);
      });
    }
    return row;
  });
  return out;
}

// The inputs that each formula table needs: field id and the name in the message.
const NEEDED = {
  fentanylCalc: [['fentanylConc', 'the fentanyl concentration']],
  tabletCalc: [['basicAvailableDose', 'the available dose per tablet']],
  liquidCalc: [['basicAvailableDose', 'the available dose'], ['basicAvailVol', 'the available volume']],
  injectionCalc: [['basicAvailableDose', 'the available dose'], ['basicAvailVol', 'the available volume']],
  ivFlowRateCalc: [['basicTotalVol', 'the total volume']],
  dropRateCalc: [['basicTotalVol', 'the total volume'], ['basicDropFactor', 'the drop factor']],
  weightDoseCalc: [['basicDosePerKg', 'the dose per kilogram']],
};
const NO_TABLE = new Set(['electrolyteDeficit', 'electrolyteDeficitNa', 'bicarbDeficit', 'customDrip']);

function messageTable(drug, missing) {
  const message = `Enter ${missing.join(' and ')} in the calculator first.`;
  return {
    data: { concLabel: '', weight: null, message, rows: [] },
    opened: true,
    sub: normalizeLine(`${drug.name} (${drug.generic})`),
    modal: [normalizeLine(message)],
    csv: null,
  };
}

// The app table, or null when it is the website table.
function appTable(site, o, drug) {
  const { state } = o.app;
  if (NO_TABLE.has(drug.formulaType)) {
    return {
      reason: 'Android 0.1 review finding F4: no table for the electrolyte calculators and Custom Drip',
      data: { concLabel: '', weight: null, rows: [] }, opened: false, sub: '', modal: [], csv: null,
    };
  }
  const reasonF3 = 'Android 0.1 review finding F3: a table needs its inputs, with no example values';
  const reasonF2 = 'Android 0.1 review finding F2: a table needs the weight of a weight-based drug';
  const needed = NEEDED[drug.formulaType];
  if (needed) {
    const missing = needed.filter(([id]) => !(parseFloat(o.has(id) ? o.value(id) : '') > 0)).map(([, name]) => name);
    if (missing.length) return { reason: reasonF3, ...messageTable(drug, missing) };
  }
  const isDrip = !needed && drug.formulaType !== 'protocol';
  const needsWeight = isDrip && o.call('needsPatientWeight', drug);
  if (needsWeight && !site.data.message && !(parseFloat(state.weight) > 0)) {
    return { reason: reasonF2, ...messageTable(drug, ['the patient weight']) };
  }
  if (needsWeight || site.data.message) return null;
  // No weight field: no weight line.
  const modal = [...site.modal];
  const w = modal.indexOf('Patient Weight');
  if (w >= 0) modal.splice(w, 2);
  return {
    reason: 'Android 0.1 review finding F2: no weight line for a table without a patient weight',
    data: { ...site.data, weight: null },
    opened: site.opened,
    sub: site.sub.replace(/ \| Weight: .*$/, ''),
    modal,
    csv: site.csv && site.csv.filter(r => !(r[0] || '').startsWith('Patient Weight:')),
  };
}

function record(o) {
  const s = o.sandbox;
  const doc = s.document;
  const { DRUGS, state } = o.app;

  let opened = false;
  doc.getElementById('dosingTableOverlay').classList = {
    add() { opened = true; }, remove() { opened = false; }, toggle() {}, contains() { return opened; },
  };
  let csv = null;
  s.Blob = function Blob(parts) { this.text = parts.join(''); };
  s.URL = { createObjectURL(blob) { csv = blob.text; return 'blob:table'; }, revokeObjectURL() {} };
  doc.createElement = () => ({ attrs: {}, style: {}, setAttribute(k, v) { this.attrs[k] = v; }, click() {} });
  doc.body.appendChild = () => {};
  doc.body.removeChild = () => {};

  const out = { fields: {} };
  for (const id of TABLE_FIELDS) if (o.has(id)) out.fields[id] = o.value(id);

  const drug = DRUGS[state.selectedDrug || 'dopamine'];
  if (drug.formulaType === 'tabletCalc') {
    const unit = s.basicUnitValue('basicAvailableUnit', 'available');
    Object.defineProperty(s, 'availUnit', { configurable: true, get() { return unit; } });
    const website = s.generateDosingTableData;
    s.generateDosingTableData = (d) => {
      const field = doc.getElementById('basicAvailableDose');
      const typed = field.value;
      const strength = parseFloat(typed) || d.example?.available || 250;
      field.value = String(unit === 'mcg' ? strength / 1000 : unit === 'g' ? strength * 1000 : strength);
      try {
        return { ...website(d), concLabel: `Tablet Strength: ${strength} ${unit}/tab` };
      } finally {
        field.value = typed;
      }
    };
  }
  try {
    o.call('generateDosingTableData', drug);
  } catch (e) {
    out.error = `${e.name}: ${e.message}`;
  }
  out.data = tableData(o.call('generateDosingTableData', drug));
  o.call('openDosingTable');
  out.opened = opened;
  out.sub = normalizeLine(doc.getElementById('dosingTableSub').textContent);
  out.modal = opened ? htmlLines(doc.getElementById('dosingTableBody').innerHTML) : [];
  o.call('exportDosingTableCSV');
  if (csv === null) {
    out.csv = null;
  } else {
    if (!csv.startsWith('﻿')) throw new Error('the CSV has no byte order mark');
    const lines = csv.slice(1).split('\n');
    if (lines.pop() !== '') throw new Error('the CSV does not end with a line break');
    out.csv = lines.map(l => csvCells(l).map(toAppText));
  }
  const app = appTable(out, o, drug);
  if (app) out.appTable = app;
  return out;
}

exports.scenarios = ({ rng, createOracle }) => {
  const { DRUGS } = createOracle().app;
  const r = rng(11122026);
  const out = [];
  const add = (name, key, steps = []) =>
    out.push({ name, page: false, extra: record, steps: [['call', 'openCalculator', key], ...steps] });

  // Standard drips: each dose list rule, each mixture source, and the weight rules.
  add('dopamine default weight (integer range 1-20)', 'dopamine');
  add('dopamine mixture index 2 58.25 kg', 'dopamine', [['call', 'setConc', 2], ['set', 'calcWeight', '58.25']]);
  add('dopamine 100 mL double 3.5 kg', 'dopamine', [['call', 'setVolume', '100cc'], ['call', 'setConc', 1], ['set', 'calcWeight', '3.5']]);
  add('dopamine weight 1e1', 'dopamine', [['set', 'calcWeight', '1e1']]);
  add('dopamine weight 0 uses 70', 'dopamine', [['set', 'calcWeight', '0']]);
  add('dopamine custom mix 200 mg', 'dopamine', [['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '200'], ['set', 'calcWeight', '70']]);
  add('dopamine custom mix no amount', 'dopamine', [['call', 'setConc', 'custom'], ['set', 'calcWeight', '70']]);
  add('dopamine custom volume 150 mL 40 mg', 'dopamine', [['call', 'setVolume', 'custom'], ['set', 'presetCustomVol', '150'], ['set', 'presetCustomAmt', '40']]);
  add('dopamine custom volume no volume', 'dopamine', [['call', 'setVolume', 'custom'], ['set', 'presetCustomAmt', '40']]);
  add('dopamine custom volume nothing', 'dopamine', [['call', 'setVolume', 'custom']]);
  add('dobutamine 80 kg (15 linear steps)', 'dobutamine', [['set', 'calcWeight', '80']]);
  add('levophed (decimal presets)', 'levophed', [['set', 'calcWeight', '70']]);
  add('levophed 100 mL index 1 no weight', 'levophed', [['call', 'setVolume', '100cc'], ['call', 'setConc', 1]]);
  add('epinephrine (decimal presets 0.1-0.9)', 'epinephrine', [['set', 'calcWeight', '62']]);
  add('vasopressin (unitsPerMin presets)', 'vasopressin');
  add('vasopressin custom mix 20 units', 'vasopressin', [['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '20']]);
  add('isoket (integer range, mg/hr)', 'isoket');
  add('nicardipine 50 mL', 'nicardipine', [['call', 'setVolume', '50cc']]);
  add('lidocaine (dosePerMin)', 'lidocaine');
  add('ntg (0.5-10 linear)', 'ntg');
  add('cordarone 100 mL (0.5-50 linear)', 'cordarone', [['call', 'setVolume', '100cc']]);
  add('magnesium (500-3000 linear)', 'magnesium');
  add('esmolol 65 kg (25-200 linear)', 'esmolol', [['set', 'calcWeight', '65']]);
  add('precedex (weightPerHour presets)', 'precedex', [['set', 'calcWeight', '70']]);
  add('precedex custom mix 0.2 mg', 'precedex', [['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '0.2']]);
  add('heparin units/hr (500-2500 linear)', 'heparin');
  add('heparin units/hr custom 25000 units', 'heparin', [['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '25000']]);
  add('heparin units/kg/hr no weight', 'heparin', [['call', 'setHeparinMode', 'unitsPerKgPerHr']]);
  add('heparin units/kg/hr custom mix no amount', 'heparin', [['call', 'setHeparinMode', 'unitsPerKgPerHr'], ['call', 'setConc', 'custom']]);
  for (const w of ['0', '0.5', '3', '70', '250']) {
    add(`heparin units/kg/hr ${w} kg`, 'heparin', [['call', 'setHeparinMode', 'unitsPerKgPerHr'], ['set', 'calcWeight', w]]);
  }
  add('heparin units/kg/hr 100 mL custom 25000 units 80 kg', 'heparin', [['call', 'setVolume', '100cc'],
    ['call', 'setHeparinMode', 'unitsPerKgPerHr'], ['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '25000'], ['set', 'calcWeight', '80']]);

  // Random mixtures and weights on every standard drip.
  const standard = Object.keys(DRUGS).filter(k => ['weightPerMin', 'weightPerHour', 'dosePerHour', 'dosePerMin',
    'heparin', 'unitsPerMin'].includes(DRUGS[k].formulaType));
  for (const key of standard) {
    const d = DRUGS[key];
    const vols = Object.keys(d.concentrations);
    const steps = [];
    if (d.formulaType === 'heparin' && r.chance(0.5)) steps.push(['call', 'setHeparinMode', 'unitsPerKgPerHr']);
    if (vols.length > 1 && r.chance(0.7)) steps.push(['call', 'setVolume', r.pick(vols)]);
    if (r.chance(0.6)) steps.push(['call', 'setConc', Math.floor(r.next() * 4)]);
    if (r.chance(0.3)) steps.push(['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', r.pick(['4', '12.5', '500'])]);
    steps.push(['set', 'calcWeight', r.pick(['', '45', '72.5', '110'])]);
    add(`${key} random`, key, steps);
  }

  // Protocol and electrolyte tables.
  add('streptokinase protocol', 'streptokinase');
  add('potassium default weight', 'potassium');
  add('potassium 58.25 kg', 'potassium', [['set', 'calcWeight', '58.25']]);
  add('sodium 70 kg', 'sodium', [['set', 'calcWeight', '70']]);
  add('bicarb 3.5 kg', 'bicarb', [['set', 'calcWeight', '3.5']]);

  // Custom Drip: each message rule, then doses 1-15 for each kind of dose unit.
  const drip = (name, fields) => add(`customDrip ${name}`, 'customDrip', fields.map(([id, v]) => ['set', id, v]));
  drip('nothing', []);
  drip('amount only', [['customDrugAmount', '200']]);
  drip('volume only', [['customTotalVol', '50']]);
  drip('amount 0', [['customDrugAmount', '0'], ['customTotalVol', '50']]);
  drip('units amount with mcg/kg/min', [['customDrugAmount', '25000'], ['customDrugUnit', 'units'], ['customTotalVol', '250']]);
  drip('mg amount with units/hr', [['customDrugAmount', '200'], ['customTotalVol', '50'], ['customDoseUnit', 'units/hr']]);
  drip('weight-based without weight', [['customDrugAmount', '200'], ['customTotalVol', '50']]);
  drip('mg mcg/kg/min 70 kg', [['customDrugAmount', '200'], ['customTotalVol', '50'], ['calcWeight', '70']]);
  drip('g mg/hr', [['customDrugAmount', '1'], ['customDrugUnit', 'g'], ['customTotalVol', '250'], ['customDoseUnit', 'mg/hr']]);
  drip('mcg mcg/min', [['customDrugAmount', '4000'], ['customDrugUnit', 'mcg'], ['customTotalVol', '250'], ['customDoseUnit', 'mcg/min']]);
  drip('units units/hr', [['customDrugAmount', '25000'], ['customDrugUnit', 'units'], ['customTotalVol', '500'], ['customDoseUnit', 'units/hr']]);
  drip('units units/kg/hr 80 kg', [['customDrugAmount', '25000'], ['customDrugUnit', 'units'], ['customTotalVol', '500'], ['customDoseUnit', 'units/kg/hr'], ['calcWeight', '80']]);
  drip('mg mg/kg/hr 3.5 kg', [['customDrugAmount', '50'], ['customTotalVol', '100'], ['customDoseUnit', 'mg/kg/hr'], ['calcWeight', '3.5']]);
  drip('mcg mcg/kg/hr 70 kg', [['customDrugAmount', '400'], ['customDrugUnit', 'mcg'], ['customTotalVol', '100'], ['customDoseUnit', 'mcg/kg/hr'], ['calcWeight', '70']]);
  drip('mg mg/min', [['customDrugAmount', '2000'], ['customTotalVol', '500'], ['customDoseUnit', 'mg/min']]);

  // Fentanyl volumes at the selected concentration.
  add('fentanyl default 50 mcg/mL', 'fentanyl');
  for (const c of ['10', '4', '', '0', '25.5']) add(`fentanyl ${c || 'blank'} mcg/mL`, 'fentanyl', [['set', 'fentanylConc', c]]);

  // Basic formula tables.
  add('tabletCalc default', 'tabletCalc');
  add('tabletCalc 500 mg/tab', 'tabletCalc', [['set', 'basicAvailableDose', '500']]);
  add('tabletCalc 300 mcg/tab', 'tabletCalc', [['set', 'basicAvailableDose', '300'], ['set', 'basicAvailableUnit', 'mcg']]);
  add('tabletCalc 0.5 g/tab', 'tabletCalc', [['set', 'basicAvailableDose', '0.5'], ['set', 'basicAvailableUnit', 'g']]);
  add('liquidCalc default', 'liquidCalc');
  add('liquidCalc 250 mg / 10 mL', 'liquidCalc', [['set', 'basicAvailableDose', '250'], ['set', 'basicAvailVol', '10']]);
  add('liquidCalc order in g', 'liquidCalc', [['set', 'basicPrescribedUnit', 'g']]);
  add('liquidCalc order in mcg, stock 0.5 g', 'liquidCalc', [['set', 'basicPrescribedUnit', 'mcg'], ['set', 'basicAvailableDose', '0.5'], ['set', 'basicAvailableUnit', 'g']]);
  add('injectionCalc default', 'injectionCalc');
  add('injectionCalc g and g', 'injectionCalc', [['set', 'basicPrescribedUnit', 'g'], ['set', 'basicAvailableDose', '1'], ['set', 'basicAvailableUnit', 'g'], ['set', 'basicAvailVol', '4']]);
  add('injectionCalc 500 mg / 4 mL', 'injectionCalc', [['set', 'basicAvailableDose', '500'], ['set', 'basicAvailVol', '4']]);
  add('ivFlowRate default', 'ivFlowRate');
  add('ivFlowRate 750 mL', 'ivFlowRate', [['set', 'basicTotalVol', '750']]);
  add('dropRate default', 'dropRate');
  add('dropRate 1000 mL 60 gtt/mL', 'dropRate', [['set', 'basicTotalVol', '1000'], ['set', 'basicDropFactor', '60']]);
  add('dropRate 15 gtt/mL', 'dropRate', [['set', 'basicDropFactor', '15']]);
  add('weightDoseBasic default', 'weightDoseBasic');
  add('weightDoseBasic 10 mcg/kg', 'weightDoseBasic', [['set', 'basicDosePerKg', '10'], ['set', 'basicDosePerKgUnit', 'mcg']]);
  add('weightDoseBasic 0.5 g/kg', 'weightDoseBasic', [['set', 'basicDosePerKg', '0.5'], ['set', 'basicDosePerKgUnit', 'g']]);
  add('weightDoseBasic 2.5 mg/kg', 'weightDoseBasic', [['set', 'basicDosePerKg', '2.5']]);
  return out;
};
