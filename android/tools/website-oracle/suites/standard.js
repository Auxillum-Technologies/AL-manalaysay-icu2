// Scenarios for the drip calculators with preset mixtures.
'use strict';

exports.scenarios = ({ rng, createOracle }) => {
  const { DRUGS } = createOracle().app;
  const r = rng(20261211);
  const keys = Object.keys(DRUGS).filter(k => ['weightPerMin', 'weightPerHour', 'dosePerHour', 'dosePerMin',
    'heparin', 'unitsPerMin'].includes(DRUGS[k].formulaType));
  const out = [];

  // Review reference cases (spike report): the flow rate for Dopamine at 5 mcg/kg/min and 70 kg.
  const ref = (name, steps) => out.push({ name, steps: [['call', 'openCalculator', 'dopamine'], ...steps] });
  ref('dopamine single 250 mL 5 mcg/kg/min 70 kg = 26.25', [['set', 'calcWeight', '70'], ['set', 'calcDose', '5']]);
  ref('dopamine double = 13.13', [['call', 'setConc', 1], ['set', 'calcWeight', '70'], ['set', 'calcDose', '5']]);
  ref('dopamine triple 100 mL = 8.75', [['call', 'setVolume', '100cc'], ['call', 'setConc', 2], ['set', 'calcWeight', '70'], ['set', 'calcDose', '5']]);
  ref('dopamine custom 200 mg in 100 mL = 10.5', [['call', 'setVolume', '100cc'], ['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', '200'], ['set', 'calcWeight', '70'], ['set', 'calcDose', '5']]);
  out.push({ name: 'dobutamine single 1000 mcg/mL 5 mcg/kg/min 70 kg = 21', steps: [['call', 'openCalculator', 'dobutamine'], ['set', 'calcWeight', '70'], ['set', 'calcDose', '5']] });

  // Review finding F12: a weight or a dose of 0 or less shows a message and no result, on the
  // website and in the app.
  ref('dopamine -70 kg -5 mcg/kg/min shows no result', [['set', 'calcWeight', '-70'], ['set', 'calcDose', '-5']]);
  ref('dopamine 70 kg 0 mcg/kg/min shows no result', [['set', 'calcWeight', '70'], ['set', 'calcDose', '0']]);
  ref('dopamine -1 kg shows the weight message', [['set', 'calcWeight', '-1'], ['set', 'calcDose', '5']]);
  ref('dopamine 0. kg shows no message and no result', [['set', 'calcWeight', '0.'], ['set', 'calcDose', '5']]);

  // A weight above 300 kg shows a warning and keeps the result (captain decision 2026-12-11).
  ref('dopamine 300 kg shows no weight warning', [['set', 'calcWeight', '300'], ['set', 'calcDose', '5']]);
  ref('dopamine 300.1 kg shows the weight warning', [['set', 'calcWeight', '300.1'], ['set', 'calcDose', '5']]);

  // Review finding F9: when the user clears the custom amount, the dose warning and the range
  // marker go away.
  {
    const open = ['call', 'openCalculator', 'dopamine'];
    const custom = ['call', 'setConc', 'custom'];
    const typed = [['set', 'calcWeight', '70'], ['set', 'calcDose', '30']];
    out.push({
      name: 'dopamine custom amount cleared removes the dose warning',
      steps: [open, custom, ['set', 'presetCustomAmt', '200'], ...typed, ['set', 'presetCustomAmt', '']],
    });
  }

  // Review finding F11: the Vasopressin custom mix amount is in units.
  out.push({ name: 'vasopressin custom mix 20 units', steps: [['call', 'openCalculator', 'vasopressin'], ['call', 'setConc', 'custom'],
    ['set', 'presetCustomAmt', '20'], ['set', 'calcDose', '0.03']] });

  // The heparin mode resets when Heparin opens again (captain decision O2, 2026-12-11).
  {
    const hep = ['call', 'openCalculator', 'heparin'];
    // No weight: the units/hr page has no weight field.
    const after = [['set', 'calcDose', '1000']];
    out.push({
      name: 'heparin reopen resets heparin mode',
      steps: [hep, ['call', 'setHeparinMode', 'unitsPerKgPerHr'], ['call', 'openCalculator', 'dopamine'], hep, ...after],
    });
    // The weight warning and the weight message in units/kg/hr.
    const perKg = [hep, ['call', 'setHeparinMode', 'unitsPerKgPerHr']];
    out.push({ name: 'heparin units/kg/hr 350 kg shows the weight warning',
      steps: [...perKg, ['set', 'calcWeight', '350'], ['set', 'calcDose', '18']] });
    out.push({ name: 'heparin units/kg/hr -1 kg shows the weight message',
      steps: [...perKg, ['set', 'calcWeight', '-1'], ['set', 'calcDose', '18']] });
  }

  // A fixed grid: every drug, both modes, the formula steps on, with a preset mixture and a custom mix.
  for (const key of keys) {
    const d = DRUGS[key];
    const vols = Object.keys(d.concentrations);
    const typical = String((d.doseRange || { min: 1 }).min * 3);
    const heparinModes = d.formulaType === 'heparin' ? ['unitsPerHr', 'unitsPerKgPerHr'] : [null];
    for (const hm of heparinModes) {
      for (const mode of ['doseToRate', 'rateToDose']) {
        for (const mix of ['preset', 'customMix', 'customVolume']) {
          if (mix === 'customVolume' && vols.length < 2) continue;
          for (const weight of ['70', '']) {
            const steps = [['call', 'openCalculator', key]];
            if (hm) steps.push(['call', 'setHeparinMode', hm]);
            if (mix === 'customMix') steps.push(['call', 'setConc', 'custom'], ['set', 'presetCustomAmt', d.formulaType === 'heparin' ? '25000' : '200']);
            if (mix === 'customVolume') steps.push(['call', 'setVolume', 'custom'], ['set', 'presetCustomVol', '150'], ['set', 'presetCustomAmt', '40']);
            if (mode === 'rateToDose') steps.push(['call', 'setCalcMode', 'rateToDose']);
            steps.push(['set', 'calcWeight', weight]);
            steps.push(mode === 'rateToDose' ? ['set', 'calcRate', '12.5'] : ['set', 'calcDose', typical]);
            steps.push(['set', 'ivStart', '2026-10-12T10:17'], ['call', 'toggleFormulaBreakdown']);
            out.push({ name: `${key} grid ${hm || ''} ${mode} ${mix} weight=${weight}`, steps });
          }
        }
      }
    }
  }

  const num = (x) => String(Number(x.toPrecision(3)));
  for (const key of keys) {
    const d = DRUGS[key];
    const vols = Object.keys(d.concentrations);
    const { min, max } = d.doseRange || { min: 1, max: 10 };
    const doses = ['', '0', String(min), String(max), num(max * 1.5), num(max * 1.5 + max * 0.01), num((min + max) / 2),
      num(min / 2), num(min + (max - min) * 0.37), '0.015', '2.5', '1e1'];
    const weights = ['', '0', '70', '3.5', '58.25', '150'];
    const rates = ['', '0', '5', '12.5', '0.75', '100', '21', '3.333'];
    for (let i = 0; i < 26; i++) {
      const steps = [['call', 'openCalculator', key]];
      const actions = [];
      if (d.formulaType === 'heparin' && r.chance(0.5)) actions.push(['call', 'setHeparinMode', 'unitsPerKgPerHr']);
      if (d.formulaType === 'heparin' && r.chance(0.2)) actions.push(['call', 'setHeparinMode', 'unitsPerHr']);
      if (vols.length > 1 && r.chance(0.6)) actions.push(['call', 'setVolume', r.chance(0.25) ? 'custom' : r.pick(vols)]);
      const mixCount = (d.concentrations[vols[0]] || []).length;
      if (r.chance(0.6)) actions.push(['call', 'setConc', r.chance(0.25) ? 'custom' : Math.floor(r.next() * Math.min(mixCount, 3))]);
      const rateMode = r.chance(0.35);
      if (rateMode) actions.push(['call', 'setCalcMode', 'rateToDose']);
      const fields = [];
      fields.push(['set', 'calcWeight', r.pick(weights)]);
      fields.push(rateMode ? ['set', 'calcRate', r.pick(rates)] : ['set', 'calcDose', r.pick(doses)]);
      if (r.chance(0.5)) fields.push(['set', 'presetCustomAmt', r.pick(['200', '0', '25000', '4', '12.5'])]);
      if (r.chance(0.4)) fields.push(['set', 'presetCustomVol', r.pick(['150', '0', '50', '1000'])]);
      if (r.chance(0.4)) fields.push(['set', 'ivStart', r.pick(['2026-10-12T10:17', '2026-12-31T23:30', '2024-02-29T00:00', '2026-02-30T10:00'])]);
      if (r.chance(0.4)) fields.push(['set', 'ivCustomVolume', r.pick(['150', '0', '1000', '37.5'])]);
      if (r.chance(0.3)) fields.push(['set', 'ivDripSet', r.pick(['15', '20', '60'])]);
      // Most users pick the mixture first; some type first and then change the mixture.
      if (r.chance(0.7)) steps.push(...actions, ...fields);
      else steps.push(...fields, ...actions);
      if (r.chance(0.5)) steps.push(['call', 'toggleFormulaBreakdown']);
      out.push({ name: `${key} #${i}`, steps });
    }
  }
  return out;
};
