// Scenarios for the protocol panel and the electrolyte calculators (K+, Na+, bicarbonate).
'use strict';

// App rule (Android 0.1 review finding F3): the potassium IVF volume field starts empty (the website
// field starts at "250"), and the result needs a volume above 0. The website uses 250 mL for
// a blank field. A panel render (openCalculator, setPatientType) puts the field back to its
// start value, so the app volume is the last value typed after the last render. Without a
// volume, the app shows a card that asks for it in place of the K+ result and mixing rows.
const IVF_CARD = ['Enter IVF Volume',
  'Enter the IVF volume in mL to calculate the K⁺ deficit and the mixing volumes.'];

function appIvfVolume(page, o, steps) {
  let ivf = '';
  for (const st of steps) {
    if (st[0] === 'call' && (st[1] === 'openCalculator' || st[1] === 'setPatientType')) ivf = '';
    if (st[0] === 'set' && st[1] === 'calcIvfVol') ivf = st[2];
  }
  const lines = page.lines;
  const start = lines.indexOf('K⁺ Deficit');
  if (start < 0 || parseFloat(ivf) > 0) return null;
  // The note of the drug is the last line.
  return { ...page, lines: [...lines.slice(0, start), ...IVF_CARD, lines[lines.length - 1]] };
}
appIvfVolume.reason = 'Android 0.1 review finding F3: the IVF volume starts empty and a blank or 0 volume asks for it';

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
      out.push({ name: `${key} #${i}`, steps, appEdits: [appIvfVolume] });
    }
  }
  for (let i = 0; i < 12; i++) {
    out.push({
      name: `bicarb #${i}`,
      steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', r.pick(weights)],
        ['set', 'calcBaseDeficit', r.pick(['', '0', '5', '12.5', '-3'])]],
    });
  }

  // The weight warning above 300 kg and the message for a weight of 0 or less.
  out.push({ name: 'potassium 350 kg shows the weight warning', appEdits: [appIvfVolume],
    steps: [['call', 'openCalculator', 'potassium'], ['set', 'calcWeight', '350'], ['set', 'calcLabValue', '3.1'],
      ['set', 'calcIvfVol', '500']] });
  out.push({ name: 'sodium 350 kg shows the weight warning',
    steps: [['call', 'openCalculator', 'sodium'], ['set', 'calcWeight', '350'], ['set', 'calcLabValue', '128.5']] });
  out.push({ name: 'bicarb 350 kg shows the weight warning',
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '350'], ['set', 'calcBaseDeficit', '5']] });
  out.push({ name: 'bicarb -2 kg shows the weight message',
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '-2'], ['set', 'calcBaseDeficit', '5']] });
  return out;
};
