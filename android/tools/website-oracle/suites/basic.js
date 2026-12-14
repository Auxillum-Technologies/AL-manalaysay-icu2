// Scenarios for the six basic formula calculators: tablets, liquids, injections,
// IV flow rate, drops per minute, and weight-based dosing.
//
// A preset button runs setBasicInput(id, value) or setBasicMultiInputs({id: value}).
// Each sets the field value and fires 'input', as typing does. The scenarios play each
// preset as 'set' steps with the same values, and this file checks on the website that
// the onclick call and the 'set' steps give the same page.
// A unit select change is a 'set' step on the select (its inline onchange only stores the
// unit for the next render).
'use strict';

// The fields of each calculator and mode: [id, values]. The first value is a typical value.
const FIELDS = {
  tabletCalc: {
    doseToRate: [
      ['basicPrescribedDose', ['500', '', '0', '650', '62.5', '1000', '-250', '0.125']],
      ['basicPrescribedUnit', ['mg', 'mcg', 'g']],
      ['basicAvailableDose', ['250', '', '0', '500', '0.5', '1000', '325']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
    ],
    rateToDose: [
      ['basicGivenTabs', ['2', '', '0', '0.5', '1.5', '3', '0.25']],
      ['basicAvailableDose', ['250', '', '0', '500', '0.5', '-10']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
    ],
  },
  liquidCalc: {
    doseToRate: [
      ['basicPrescribedDose', ['250', '', '0', '375', '62.5', '1000']],
      ['basicPrescribedUnit', ['mg', 'mcg', 'g']],
      ['basicAvailableDose', ['125', '', '0', '250', '400', '12.5']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
      ['basicAvailVol', ['5', '', '0', '10', '2.5', '1']],
    ],
    rateToDose: [
      ['basicAdminVol', ['10', '', '0', '2.5', '7.5', '15']],
      ['basicAvailableDose', ['125', '', '0', '250', '-5', '33.3']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
      ['basicAvailVol', ['5', '', '0', '10', '2.5', '3']],
    ],
  },
  injectionCalc: {
    doseToRate: [
      ['basicPrescribedDose', ['500', '', '0', '750', '1', '2000', '7']],
      ['basicPrescribedUnit', ['mg', 'mcg', 'g']],
      ['basicAvailableDose', ['1000', '', '0', '500', '7', '2000', '3']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
      ['basicAvailVol', ['10', '', '0', '5', '20', '2.5', '3']],
    ],
    rateToDose: [
      ['basicAdminVol', ['5', '', '0', '2', '15', '0.5']],
      ['basicAvailableDose', ['1000', '', '0', '500', '2000', '7']],
      ['basicAvailableUnit', ['mg', 'mcg', 'g']],
      ['basicAvailVol', ['10', '', '0', '5', '20', '3']],
    ],
  },
  ivFlowRate: {
    doseToRate: [
      ['basicTotalVol', ['1000', '', '0', '250', '37.5', '2000']],
      ['basicTimeHours', ['8', '', '0', '0.5', '7.25', '24', '3']],
      ['ivStart', ['2026-10-12T10:17', '', '2026-12-31T23:59', '2026-02-28T22:30']],
    ],
    rateToDose: [
      ['basicTotalVol', ['1000', '', '0', '250', '37.5', '500']],
      ['basicPumpRate', ['125', '', '0', '83', '42.5', '200', '7']],
      ['ivStart', ['2026-10-12T10:17', '', '2026-12-31T23:59', '2026-02-28T22:30']],
    ],
  },
  dropRate: {
    doseToRate: [
      ['basicTotalVol', ['500', '', '0', '1000', '250', '37.5']],
      ['basicDropFactor', ['20', '10', '15', '60']],
      ['basicTimeVal', ['4', '', '0', '0.75', '30', '240', '7']],
      ['basicTimeUnit', ['hours', 'minutes']],
    ],
    rateToDose: [
      ['basicTotalVol', ['500', '', '0', '1000', '250', '37.5']],
      ['basicDropFactor', ['20', '10', '15', '60']],
      ['basicTargetGtt', ['42', '', '0', '31', '12.5', '83', '7']],
    ],
  },
  weightDoseBasic: {
    doseToRate: [
      ['basicDosePerKg', ['15', '', '0', '2.5', '0.1', '50', '0.0333']],
      ['basicDosePerKgUnit', ['mg', 'mcg', 'g']],
      ['basicWeight', ['20', '', '0', '70', '3.25', '-5']],
    ],
    rateToDose: [
      ['basicTotalGivenDose', ['300', '', '0', '750', '12.5', '1']],
      ['basicTotalGivenUnit', ['mg', 'mcg', 'g']],
      ['basicWeight', ['20', '', '0', '70', '3.25', '7']],
    ],
  },
};

const UNIT_SELECTS = ['basicPrescribedUnit', 'basicAvailableUnit', 'basicDosePerKgUnit', 'basicTotalGivenUnit'];
// The unit selects whose change clears their number in the app (Android review 2 defect X1).
const CLEARING_SELECTS = [...UNIT_SELECTS, 'basicTimeUnit'];

// The preset buttons of the panel on screen: [{fn, args, pairs: [[id, value], ...], text}].
function panelPresets(o) {
  const html = o.html('calcPanelContent');
  const out = [];
  const re = /onclick="(setBasicInput|setBasicMultiInputs)\((.*?)\)">([^<]*)</g;
  let m;
  while ((m = re.exec(html))) {
    // The onclick arguments are literals in app.js.
    const args = new Function(`return [${m[2]}];`)();
    const pairs = m[1] === 'setBasicInput' ? [[args[0], args[1]]] : Object.entries(args[0]);
    out.push({ fn: m[1], args, pairs, text: m[3].trim() });
  }
  return out;
}

exports.scenarios = ({ rng, createOracle }) => {
  const r = rng(20261212);
  const out = [];
  const open = (key, mode) => {
    const steps = [['call', 'openCalculator', key]];
    if (mode === 'rateToDose') steps.push(['call', 'setCalcMode', 'rateToDose']);
    return steps;
  };
  const typical = (fields, skip = []) => fields.filter(([id]) => !skip.includes(id)).map(([id, vals]) => ['set', id, vals[0]]);

  for (const key of Object.keys(FIELDS)) {
    for (const mode of ['doseToRate', 'rateToDose']) {
      const fields = FIELDS[key][mode];

      // The empty panel, and the panel after a switch to the other mode and back.
      out.push({ name: `${key} ${mode} empty`, steps: open(key, mode) });
      out.push({
        name: `${key} ${mode} mode round trip`,
        steps: [...open(key, mode), ...typical(fields), ['call', 'setCalcMode', mode === 'rateToDose' ? 'doseToRate' : 'rateToDose'],
          ['call', 'setCalcMode', mode], ...typical(fields).slice(0, 1)],
      });

      // Typical values with the formula steps on, for each pair of units. Each mass or time
      // unit is picked before the numbers: the app clears a number when its unit changes
      // (Android review 2 defect X1), so a unit after its number would leave no result to
      // compare.
      const units = fields.filter(([id]) => UNIT_SELECTS.includes(id) || id === 'basicTimeUnit' || id === 'basicDropFactor');
      const combos = units.length === 0 ? [[]]
        : units.length === 1 ? units[0][1].map(v => [[units[0][0], v]])
          : units[0][1].flatMap(a => units[1][1].map(b => [[units[0][0], a], [units[1][0], b]]));
      for (const combo of combos) {
        const first = combo.filter(([id]) => CLEARING_SELECTS.includes(id));
        const steps = [...open(key, mode), ...first.map(([id, v]) => ['set', id, v]),
          ...typical(fields, combo.map(c => c[0]))];
        for (const [id, v] of combo) if (!CLEARING_SELECTS.includes(id)) steps.push(['set', id, v]);
        steps.push(['call', 'toggleFormulaBreakdown']);
        out.push({ name: `${key} ${mode} formula ${combo.map(c => c.join('=')).join(' ')}`, steps });
      }

      // Each preset button, played as 'set' steps after typical values.
      const o = createOracle();
      for (const [fn, arg] of open(key, mode).map(s => [s[1], s[2]])) o.call(fn, arg);
      for (const p of panelPresets(o)) {
        const base = [...open(key, mode), ...typical(fields)];
        const presetSteps = p.pairs.map(([id, v]) => ['set', id, v]);
        // The website gives the same page for the onclick call and for the 'set' steps.
        const page = (last) => {
          const w = createOracle();
          for (const s of base) {
            if (s[0] === 'call') w.call(s[1], s[2]); else if (w.has(s[1])) w.setField(s[1], s[2]);
          }
          last(w);
          return w.pageHtml();
        };
        const byCall = page(w => w.call(p.fn, ...p.args));
        const bySet = page(w => presetSteps.forEach(([, id, v]) => w.setField(id, v)));
        if (byCall !== bySet) throw new Error(`${key} ${mode}: preset ${p.text} differs from its 'set' steps`);
        const steps = [...base, ...presetSteps];
        if (r.chance(0.3)) steps.push(['call', 'toggleFormulaBreakdown']);
        out.push({ name: `${key} ${mode} preset ${p.fn} ${p.text}`, steps });
      }

      // Random values, including blank, zero, decimal, and negative inputs.
      for (let i = 0; i < 9; i++) {
        const steps = open(key, mode);
        for (const [id, vals] of fields) {
          if (r.chance(0.9)) steps.push(['set', id, r.pick(vals)]);
        }
        if (r.chance(0.5)) steps.push(['call', 'toggleFormulaBreakdown']);
        if (r.chance(0.3)) {
          const [id, vals] = r.pick(fields);
          steps.push(['set', id, r.pick(vals)]);
        }
        out.push({ name: `${key} ${mode} random #${i}`, steps });
      }
    }
  }

  // A unit change after its number (Android review 2 defect X1). The app clears the number in
  // that unit; the website keeps it, so 500 mg becomes 500 g (2000 tablets in place of 2). The
  // same unit again keeps the number.
  const tablets = [...open('tabletCalc', 'doseToRate'), ['set', 'basicPrescribedDose', '500'],
    ['set', 'basicAvailableDose', '250']];
  out.push({ name: 'tabletCalc prescribed unit change after the dose',
    steps: [...tablets, ['set', 'basicPrescribedUnit', 'g'], ['call', 'toggleFormulaBreakdown']] });
  out.push({ name: 'tabletCalc available unit change after the dose',
    steps: [...tablets, ['set', 'basicAvailableUnit', 'mcg']] });
  out.push({ name: 'tabletCalc same units keep the doses',
    steps: [...tablets, ['set', 'basicPrescribedUnit', 'mg'], ['set', 'basicAvailableUnit', 'mg']] });
  out.push({ name: 'tabletCalc kept unit after a mode change is the same unit',
    steps: [...open('tabletCalc', 'doseToRate'), ['set', 'basicPrescribedUnit', 'g'], ['call', 'setCalcMode', 'rateToDose'],
      ['call', 'setCalcMode', 'doseToRate'], ['set', 'basicPrescribedDose', '0.5'], ['set', 'basicAvailableDose', '250'],
      ['set', 'basicPrescribedUnit', 'g']] });
  out.push({ name: 'weightDoseBasic dose per kg unit change after the dose',
    steps: [...open('weightDoseBasic', 'doseToRate'), ['set', 'basicDosePerKg', '15'], ['set', 'basicWeight', '20'],
      ['set', 'basicDosePerKgUnit', 'mcg']] });
  // The time unit (hours to minutes): the website gives 2500 gtt/min in place of about 41.7.
  const drops = [...open('dropRate', 'doseToRate'), ['set', 'basicTotalVol', '1000'], ['set', 'basicDropFactor', '20'],
    ['set', 'basicTimeVal', '8']];
  out.push({ name: 'dropRate time unit change after the time',
    steps: [...drops, ['set', 'basicTimeUnit', 'minutes'], ['call', 'toggleFormulaBreakdown']] });
  out.push({ name: 'dropRate same time unit keeps the time',
    steps: [...drops, ['set', 'basicTimeUnit', 'hours']] });
  out.push({ name: 'dropRate time unit after a mode change is hours again',
    steps: [...open('dropRate', 'doseToRate'), ['set', 'basicTimeUnit', 'minutes'], ['call', 'setCalcMode', 'rateToDose'],
      ['call', 'setCalcMode', 'doseToRate'], ['set', 'basicTimeVal', '8'], ['set', 'basicTimeUnit', 'hours']] });
  out.push({ name: 'weightDoseBasic total dose unit change after the dose',
    steps: [...open('weightDoseBasic', 'rateToDose'), ['set', 'basicTotalGivenDose', '300'], ['set', 'basicWeight', '20'],
      ['set', 'basicTotalGivenUnit', 'g']] });

  // The weight warning above 300 kg, on each basic weight field.
  for (const mode of ['doseToRate', 'rateToDose']) {
    const steps = [...open('weightDoseBasic', mode), ['set', 'basicWeight', '350']];
    steps.push(mode === 'doseToRate' ? ['set', 'basicDosePerKg', '15'] : ['set', 'basicTotalGivenDose', '300']);
    out.push({ name: `weightDoseBasic ${mode} 350 kg shows the weight warning`, steps });
  }

  // The dose message of 0 or less, after the unit choices of its field.
  for (const key of ['tabletCalc', 'liquidCalc', 'injectionCalc']) {
    out.push({ name: `${key} doseToRate dose -1 shows the dose message`,
      steps: [...open(key, 'doseToRate'), ...typical(FIELDS[key].doseToRate, ['basicPrescribedDose']),
        ['set', 'basicPrescribedDose', '-1']] });
  }
  out.push({ name: 'weightDoseBasic doseToRate dose per kg -1 shows the dose message',
    steps: [...open('weightDoseBasic', 'doseToRate'), ['set', 'basicWeight', '20'], ['set', 'basicDosePerKg', '-1']] });
  out.push({ name: 'weightDoseBasic rateToDose total dose -1 shows the dose message',
    steps: [...open('weightDoseBasic', 'rateToDose'), ['set', 'basicWeight', '20'], ['set', 'basicTotalGivenDose', '-1']] });
  return out;
};
