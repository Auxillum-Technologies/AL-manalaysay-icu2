// Scenarios for the Custom Drip calculator (renderCustomDripPanel, recalculateCustomDrip).
//
// Two page facts live outside the panel HTML string, so this suite puts them in the lines:
// - recalculateCustomDrip hides the weight group (style.display = 'none') for a dose unit
//   without /kg/; a hidden group shows no text.
// - the dose unit 'change' listener writes the new unit into the dose field suffix.
// The "actions" field records each onclick and each select option as the app action
// setBasicInput("id=value"), so the app test can check its choices.
'use strict';

const { htmlLines } = require('../text');
const { actions: clickActions } = require('./fentanyl');

function visibleLines(o) {
  let html = o.pageHtml();
  const suffix = o.has('customDoseUnitSuffix') ? o.text('customDoseUnitSuffix') : '';
  if (suffix) {
    html = html.replace(/(<span[^>]*id="customDoseUnitSuffix"[^>]*>)[^<]*(<\/span>)/, `$1${suffix}$2`);
  }
  if (o.style('customWeightGroup').display === 'none') {
    const start = html.indexOf('<div class="input-group" id="customWeightGroup">');
    const end = html.indexOf('<!-- Mode Specific Computation -->');
    if (start < 0 || end < start) throw new Error('custom drip weight group not found');
    html = html.slice(0, start) + html.slice(end);
  }
  return htmlLines(html);
}

function actions(o) {
  const out = clickActions(o).map(a => JSON.stringify(a));
  const html = o.pageHtml();
  for (const id of ['customDrugUnit', 'customDoseUnit']) {
    const start = html.indexOf(`id="${id}"`);
    const body = html.slice(start, html.indexOf('</select>', start));
    for (const m of body.matchAll(/<option value="([^"]*)"/g)) out.push(JSON.stringify(['setBasicInput', `${id}=${m[1]}`]));
  }
  return [...new Set(out)].sort().map(s => JSON.parse(s));
}

const DRUG_UNITS = ['mg', 'mcg', 'g', 'units'];
const DOSE_UNITS = ['mcg/kg/min', 'mcg/kg/hr', 'mg/kg/min', 'mg/kg/hr', 'mcg/min', 'mcg/hr', 'mg/min', 'mg/hr',
  'units/hr', 'units/kg/hr'];

exports.scenarios = ({ rng }) => {
  const r = rng(5179);
  const open = ['call', 'openCalculator', 'customDrip'];
  const reverse = ['call', 'setCalcMode', 'rateToDose'];
  const forward = ['call', 'setCalcMode', 'doseToRate'];
  const out = [];
  const add = (name, steps, withActions) =>
    out.push({ name, steps, extra: o => (withActions ? { lines: visibleLines(o), actions: actions(o) } : { lines: visibleLines(o) }) });

  add('custom open', [open], true);
  add('custom open reverse', [open, reverse], true);

  // Every drug unit with every dose unit, in both modes: the units check, the weight
  // group, and both results. Each unit is picked before its number: the app clears a number
  // when its unit changes (Android review 2 finding F18), so a unit after the number would
  // leave no result to compare.
  for (const u of DRUG_UNITS) {
    for (const d of DOSE_UNITS) {
      const base = [open, ['set', 'customDrugUnit', u], ['set', 'customDrugAmount', '200'],
        ['set', 'customTotalVol', '250'], ['set', 'customDoseUnit', d], ['set', 'calcWeight', '70']];
      add(`custom ${u} ${d} dose`, [...base, ['set', 'calcDose', '5']]);
      add(`custom ${u} ${d} rate`, [...base, reverse, ['set', 'calcRate', '12.5']]);
    }
  }

  // Each blank or invalid input stops the result at its own check.
  add('custom amount only', [open, ['set', 'customDrugAmount', '50']]);
  add('custom no weight', [open, ['set', 'customDrugAmount', '400'], ['set', 'customTotalVol', '250'],
    ['set', 'calcDose', '5']]);
  add('custom zero weight', [open, ['set', 'customDrugAmount', '400'], ['set', 'customTotalVol', '250'],
    ['set', 'calcWeight', '0'], ['set', 'calcDose', '5']]);
  add('custom no weight not needed', [open, ['set', 'customDrugAmount', '400'], ['set', 'customTotalVol', '250'],
    ['set', 'customDoseUnit', 'mcg/min'], ['set', 'calcDose', '5']]);
  add('custom mismatch before dose', [open, ['set', 'customDrugUnit', 'units'], ['set', 'customDrugAmount', '25000'],
    ['set', 'customTotalVol', '500']]);

  // The weight warning above 300 kg and the weight and dose messages, with a mixture and a
  // /kg dose unit.
  const mix = [open, ['set', 'customDrugAmount', '400'], ['set', 'customDrugUnit', 'mg'],
    ['set', 'customTotalVol', '250'], ['set', 'customDoseUnit', 'mcg/kg/min']];
  add('custom weight 350 shows the weight warning', [...mix, ['set', 'calcWeight', '350'], ['set', 'calcDose', '5']]);
  add('custom weight -1 shows the weight message', [...mix, ['set', 'calcWeight', '-1'], ['set', 'calcDose', '5']]);
  add('custom dose -1 shows the dose message', [...mix, ['set', 'calcWeight', '70'], ['set', 'calcDose', '-1']]);

  // The inputs stay in state across a mode change and across a new open.
  add('custom mode change keeps inputs', [open, ['set', 'customDrugAmount', '4'], ['set', 'customDrugUnit', 'mg'],
    ['set', 'customTotalVol', '250'], ['set', 'customDoseUnit', 'mcg/min'], ['set', 'calcDose', '8'], reverse,
    ['set', 'calcRate', '30'], forward]);
  // Every input resets when the calculator opens again (captain decision O2, 2026-12-11: no
  // typed value carries over; a kept mg/mcg unit can cause a 1000x dose error). One scenario
  // per input: the input is set, another calculator opens, Custom Drip opens again, and the
  // other inputs are typed again.
  const away = ['call', 'openCalculator', 'fentanyl'];
  const typed = {
    customDrugUnit: ['set', 'customDrugUnit', 'mcg'],
    customDrugAmount: ['set', 'customDrugAmount', '200'],
    customTotalVol: ['set', 'customTotalVol', '250'],
    customDoseUnit: ['set', 'customDoseUnit', 'mcg/min'],
  };
  const kept = {
    customDrugAmount: ['set', 'customDrugAmount', '400'],
    customDrugUnit: ['set', 'customDrugUnit', 'g'],
    customTotalVol: ['set', 'customTotalVol', '100'],
    customDoseUnit: ['set', 'customDoseUnit', 'mg/hr'],
  };
  for (const id of Object.keys(kept)) {
    const after = Object.keys(typed).filter(k => k !== id).map(k => typed[k]);
    after.push(['set', 'calcWeight', '70'], ['set', 'calcDose', '5']);
    out.push({
      name: `custom reopen resets ${id}`,
      steps: [open, kept[id], away, open, ...after],
      extra: o => ({ lines: visibleLines(o) }),
    });
  }

  // A unit change after its number (Android review 2 finding F18). The app clears the
  // number in that unit; the website keeps it, so 5 mcg/kg/min becomes 5 mg/kg/min. The flow
  // rate in the reverse mode is in mL/hr, so a dose unit change keeps it.
  const filled = [open, ['set', 'customDrugAmount', '200'], ['set', 'customTotalVol', '50'],
    ['set', 'calcWeight', '70']];
  add('custom dose unit change after the dose', [...filled, ['set', 'calcDose', '5'],
    ['set', 'customDoseUnit', 'mg/kg/min']]);
  add('custom drug unit change after the amount', [...filled, ['set', 'calcDose', '5'],
    ['set', 'customDrugUnit', 'mcg']]);
  add('custom same dose unit keeps the dose', [...filled, ['set', 'calcDose', '5'],
    ['set', 'customDoseUnit', 'mcg/kg/min']]);
  add('custom dose unit change keeps the rate', [...filled, reverse, ['set', 'calcRate', '5.25'],
    ['set', 'customDoseUnit', 'mg/kg/min']]);

  // Random inputs with edge values.
  const amounts = ['', '0', '1', '2.5', '200', '400', '25000', '0.25', '-3'];
  const vols = ['', '0', '50', '100', '250', '500', '33.3', '-1'];
  const weights = ['', '0', '3.5', '58.25', '70', '120'];
  const values = ['', '0', '0.05', '1', '2.5', '5', '12.5', '100', '0.333'];
  for (let i = 0; i < 70; i++) {
    const unit = r.pick(DRUG_UNITS);
    const steps = [open];
    if (r.chance(0.4)) steps.push(reverse);
    // The unit goes before the amount (see the unit matrix above). The random draws keep
    // their order, so each scenario keeps its values.
    const amount = r.pick(amounts);
    if (r.chance(0.8)) steps.push(['set', 'customDrugUnit', unit]);
    steps.push(['set', 'customDrugAmount', amount]);
    steps.push(['set', 'customTotalVol', r.pick(vols)]);
    if (r.chance(0.8)) {
      const matching = DOSE_UNITS.filter(d => (unit === 'units') === d.startsWith('units'));
      steps.push(['set', 'customDoseUnit', r.chance(0.85) ? r.pick(matching) : r.pick(DOSE_UNITS)]);
    }
    if (r.chance(0.8)) steps.push(['set', 'calcWeight', r.pick(weights)]);
    steps.push(['set', 'calcDose', r.pick(values)]);
    steps.push(['set', 'calcRate', r.pick(values)]);
    if (r.chance(0.2)) {
      steps.push(r.chance(0.5) ? forward : reverse);
      steps.push(['set', 'calcDose', r.pick(values)]);
      steps.push(['set', 'calcRate', r.pick(values)]);
    }
    add(`custom mixed #${i}`, steps);
  }
  return out;
};
