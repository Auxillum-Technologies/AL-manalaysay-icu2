// Scenarios for the protocol panel and the electrolyte calculators (K+, Na+, bicarbonate).
'use strict';

exports.scenarios = ({ rng }) => {
  const r = rng(11122026);
  const out = [{ name: 'streptokinase protocols', steps: [['call', 'openCalculator', 'streptokinase']] }];
  const weights = ['', '0', '70', '3.5', '58.25'];
  const labs = ['', '0', '2.8', '3.1', '4', '4.6', '120', '128.5', '140', '150'];
  for (const key of ['potassium', 'sodium']) {
    for (let i = 0; i < 16; i++) {
      const steps = [['call', 'openCalculator', key]];
      if (r.chance(0.4)) steps.push(['call', 'setPatientType', 'pedia']);
      steps.push(['set', 'calcWeight', r.pick(weights)]);
      steps.push(['set', 'calcLabValue', r.pick(labs)]);
      if (r.chance(0.5)) steps.push(['set', 'calcIvfVol', r.pick(['', '0', '100', '500', '37.5'])]);
      if (r.chance(0.2)) steps.push(['call', 'setPatientType', 'adult']);
      out.push({ name: `${key} #${i}`, steps });
    }
  }
  for (let i = 0; i < 12; i++) {
    out.push({
      name: `bicarb #${i}`,
      steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', r.pick(weights)],
        ['set', 'calcBaseDeficit', r.pick(['', '0', '5', '12.5', '-3'])]],
    });
  }
  return out;
};
