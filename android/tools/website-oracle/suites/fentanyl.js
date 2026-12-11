// Scenarios for the Fentanyl mL to mcg calculator (renderFentanylPanel, recalculateFentanyl).
// A preset chip calls setBasicInput(id, value): the steps record it as typing String(value),
// which is what setBasicInput writes. The "actions" field records each website onclick, so
// the app test can check that its buttons call the same actions with the same values.
'use strict';

// The distinct onclick actions of the page, as [name, arg] with the app's arg text:
// setBasicInput(id, value) gives "id=String(value)", other actions join their args.
function actions(o) {
  const out = new Set();
  for (const m of o.pageHtml().matchAll(/onclick="(\w+)\(([^)]*)\)"/g)) {
    const args = new Function(`return [${m[2]}];`)();
    const arg = m[1] === 'setBasicInput' ? `${args[0]}=${String(args[1])}` : args.map(String).join(',');
    out.add(JSON.stringify([m[1], arg]));
  }
  return [...out].sort().map(s => JSON.parse(s));
}

exports.actions = actions;

// App rule (review finding F13): the syringe recommendation is the smallest standard
// syringe that holds the volume. The website stops at "5 mL Syringe", also for 10 mL.
// The volume comes from the dose and the concentration that the page shows.
const SYRINGE_SIZES_ML = [1, 3, 5, 10, 20, 30, 50, 60];

function syringeFor(vol) {
  const size = SYRINGE_SIZES_ML.find(s => vol <= s);
  if (size === undefined) return 'More than 60 mL: use more than one syringe';
  return size === 1 ? '1 mL Tuberculin Syringe' : `${size} mL Syringe`;
}

function appSyringe(page) {
  const lines = page.lines;
  const i = lines ? lines.indexOf('Syringe Recommendation') : -1;
  if (i < 0) return null;
  const dose = parseFloat(lines[lines.indexOf('Target Dose') + 1]);
  const conc = parseFloat(lines[lines.indexOf('Solution Concentration') + 1]);
  const old = lines[i + 1];
  const text = syringeFor(dose / conc);
  if (text === old) return null;
  // The formula steps and the final value also name the syringe.
  return { ...page, lines: lines.map(l => l.split(old).join(text)) };
}
appSyringe.reason = 'review finding F13: the smallest standard syringe that holds the volume';

exports.scenarios = ({ rng }) => {
  const r = rng(20261211);
  const open = ['call', 'openCalculator', 'fentanyl'];
  const reverse = ['call', 'setCalcMode', 'rateToDose'];
  const forward = ['call', 'setCalcMode', 'doseToRate'];
  const toggle = ['call', 'toggleFormulaBreakdown'];
  const concPresets = [50, 20, 10, 4];
  const volPresets = [0.1, 0.2, 0.3, 0.5, 0.75, 1.0, 2.0, 5.0];
  const dosePresets = [5, 10, 15, 25, 37.5, 50, 100, 250];
  const out = [];

  out.push({ name: 'fentanyl open', steps: [open], extra: o => ({ actions: actions(o) }) });
  out.push({ name: 'fentanyl open reverse', steps: [open, reverse], extra: o => ({ actions: actions(o) }) });
  out.push({
    name: 'fentanyl forward result actions',
    steps: [open, ['set', 'fentanylVol', '1'], toggle],
    extra: o => ({ actions: actions(o) }),
  });
  out.push({
    name: 'fentanyl reverse result actions',
    steps: [open, reverse, ['set', 'fentanylDose', '50'], toggle],
    extra: o => ({ actions: actions(o) }),
  });

  // The website keeps the concentration when Fentanyl opens again. The app resets it
  // (captain decision O2, 2026-12-11). The app must show the website page of a fresh open.
  out.push({
    name: 'fentanyl reopen resets fentanylConc',
    steps: [open, ['set', 'fentanylConc', '10'], ['call', 'openCalculator', 'dopamine'], open, ['set', 'fentanylVol', '5']],
    appDiffers: {
      reason: 'captain decision O2: every input resets when a calculator opens',
      steps: [open, ['set', 'fentanylVol', '5']],
    },
  });

  // Every concentration preset with every volume preset, and with every dose preset.
  for (const c of concPresets) {
    for (const v of volPresets) {
      const steps = [open, ['set', 'fentanylConc', String(c)], ['set', 'fentanylVol', String(v)]];
      if (r.chance(0.5)) steps.push(toggle);
      out.push({ name: `fentanyl conc ${c} vol ${v}`, steps });
    }
    for (const d of dosePresets) {
      const steps = [open, ['set', 'fentanylConc', String(c)], reverse, ['set', 'fentanylDose', String(d)]];
      if (r.chance(0.5)) steps.push(toggle);
      out.push({ name: `fentanyl conc ${c} dose ${d}`, steps });
    }
  }

  // The syringe guide limits: up to 1 mL, up to 3 mL, up to 5 mL, then the larger sizes.
  for (const d of ['49.5', '50', '50.5', '149', '150', '150.5', '151', '250', '250.5', '500', '1000', '3000',
    '3000.5']) {
    out.push({ name: `fentanyl syringe dose ${d}`, steps: [open, reverse, ['set', 'fentanylDose', d], toggle] });
  }

  // Typed and edge values, the concentration kept across a mode change, and the toggle.
  const concs = ['', '0', '50', '25', '12.5', '0.5', '-5', '100'];
  const vols = ['', '0', '0.05', '1.25', '3.333', '10', '-2', '1e3'];
  const doses = ['', '0', '3', '12.5', '49.99', '150', '333.3', '-1'];
  for (let i = 0; i < 40; i++) {
    const steps = [open];
    if (r.chance(0.6)) steps.push(['set', 'fentanylConc', r.pick(concs)]);
    if (r.chance(0.5)) {
      steps.push(reverse);
      steps.push(['set', 'fentanylDose', r.pick(doses)]);
    } else {
      steps.push(['set', 'fentanylVol', r.pick(vols)]);
    }
    if (r.chance(0.4)) steps.push(toggle);
    if (r.chance(0.3)) steps.push(['set', 'fentanylConc', r.pick(concs)]);
    if (r.chance(0.25)) {
      steps.push(r.chance(0.5) ? forward : reverse);
      steps.push(['set', 'fentanylVol', r.pick(vols)]);
      steps.push(['set', 'fentanylDose', r.pick(doses)]);
    }
    if (r.chance(0.2)) steps.push(toggle);
    out.push({ name: `fentanyl mixed #${i}`, steps });
  }
  return out.map(sc => ({ ...sc, appEdit: appSyringe }));
};
