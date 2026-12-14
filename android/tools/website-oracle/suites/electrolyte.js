// Scenarios for the protocol panel and the electrolyte calculators (K+, Na+, bicarbonate).
'use strict';

// App rule (Android 0.1 review finding F3): the potassium IVF volume field starts empty (the website
// field starts at "250"), and the result needs a volume above 0. The website uses 250 mL for
// a blank field. openCalculator puts the field back to empty, so the app volume is the last
// value typed after the last open. A patient type change keeps it (Android review 2 finding
// F17). Without a volume, the app shows a card that asks for it in place of the K+ result
// and mixing rows.
const IVF_CARD = ['Enter IVF Volume',
  'Enter the IVF volume in mL to calculate the K⁺ deficit and the mixing volumes.'];

function appIvfVolume(page, o, steps) {
  let ivf = '';
  for (const st of steps) {
    if (st[0] === 'call' && st[1] === 'openCalculator') ivf = '';
    if (st[0] === 'set' && st[1] === 'calcIvfVol') ivf = st[2];
  }
  const lines = page.lines;
  const start = lines.indexOf('K⁺ Deficit');
  if (start < 0 || parseFloat(ivf) > 0) return null;
  // The note of the drug is the last line.
  return { ...page, lines: [...lines.slice(0, start), ...IVF_CARD, lines[lines.length - 1]] };
}
appIvfVolume.reason = 'Android 0.1 review finding F3: the IVF volume starts empty and a blank or 0 volume asks for it';

// App rule (Android review 2 finding F19): a lab value at or above the normal value of the
// website drug (normalValue) gives no result. The app shows a message after the fields in
// place of the result area (the K+ result and mixing rows, the IVF card, or the Na+ rows),
// also without a weight. The website shows a deficit of 0 and, for sodium, a replacement.
function appLabNotLow(page, o, steps) {
  let key = null;
  let lab = '';
  for (const st of steps) {
    if (st[0] === 'call' && st[1] === 'openCalculator') {
      key = st[2];
      lab = '';
    }
    if (st[0] === 'set' && st[1] === 'calcLabValue') lab = st[2];
  }
  const drug = o.app.DRUGS[key];
  // A browser number input keeps only a valid number ("5 mg" or "+5" is empty), so the
  // lab value is read as one.
  const text = lab.trim();
  const value = /^-?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$/.test(text) ? Number(text) : NaN;
  if (!drug || drug.normalValue === undefined || !Number.isFinite(value) || !(value >= drug.normalValue)) return null;
  const isK = drug.formulaType === 'electrolyteDeficit';
  const ion = isK ? 'K⁺' : 'Na⁺';
  const lines = page.lines;
  // The last field of the panel: its title, then its suffix.
  const lastField = lines.indexOf(isK ? 'IVF Volume (for mixing)' : `Patient's ${ion} Level`);
  if (lastField < 0) throw new Error(`${key}: last field not found`);
  const message = `The ${ion} level is at or above the normal value of ${drug.normalValue} mEq/L. `
    + 'There is no deficit to replace.';
  // The note of the drug is the last line.
  return { ...page, lines: [...lines.slice(0, lastField + 2), message, lines[lines.length - 1]] };
}
appLabNotLow.reason = 'Android review 2 finding F19: a lab value at or above normal gives a message and no result';

// App rule (Android review 2 defect X2, by the F19 rule): a base deficit of 0 is no deficit,
// so it gives no result. The website shows a full and a half correction of 0 mEq. As for a
// lab value of 0, a partial zero (only "0" and at most one ".") shows no message. Another 0
// ("0e0") shows a message after the fields in place of the correction rows, also without a
// weight. A negative value is the F1 rule's (withoutNegative makes it empty first).
function appNoBaseDeficit(page, o, steps) {
  let bd = '';
  for (const st of steps) {
    if (st[0] === 'call' && st[1] === 'openCalculator') bd = '';
    if (st[0] === 'set' && st[1] === 'calcBaseDeficit') bd = st[2];
  }
  // A browser number input keeps only a valid number, so the base deficit is read as one.
  const text = bd.trim();
  const value = /^-?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?$/.test(text) ? Number(text) : NaN;
  if (!Object.is(value, 0)) return null;
  const lines = page.lines;
  // The last field of the panel: its title, then its suffix.
  const lastField = lines.indexOf('Base Deficit');
  if (lastField < 0) throw new Error('bicarb: base deficit field not found');
  const partialZero = /^[0.]+$/.test(text) && text.split('.').length <= 2;
  const message = partialZero ? [] : ['The base deficit is 0 mEq/L. There is no deficit to replace.'];
  // The note of the drug is the last line.
  return { ...page, lines: [...lines.slice(0, lastField + 2), ...message, lines[lines.length - 1]] };
}
appNoBaseDeficit.reason = 'Android review 2 defect X2: a base deficit of 0 gives a message and no result';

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
      out.push({ name: `${key} #${i}`, steps, appEdits: [appIvfVolume, appLabNotLow] });
    }
  }
  for (let i = 0; i < 12; i++) {
    out.push({
      name: `bicarb #${i}`,
      steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', r.pick(weights)],
        ['set', 'calcBaseDeficit', r.pick(['', '0', '5', '12.5', '-3'])]],
      appEdits: [appNoBaseDeficit],
    });
  }

  // The weight warning above 300 kg and the message for a weight of 0 or less.
  out.push({ name: 'potassium 350 kg shows the weight warning', appEdits: [appIvfVolume],
    steps: [['call', 'openCalculator', 'potassium'], ['set', 'calcWeight', '350'], ['set', 'calcLabValue', '3.1'],
      ['set', 'calcIvfVol', '500']] });
  out.push({ name: 'sodium 350 kg shows the weight warning',
    steps: [['call', 'openCalculator', 'sodium'], ['set', 'calcWeight', '350'], ['set', 'calcLabValue', '128.5']] });
  // A base deficit of 0 without a weight, and other spellings of 0 (defect X2). A partial zero
  // shows no message; "0e0" shows the message.
  out.push({ name: 'bicarb base deficit 0 without a weight', appEdits: [appNoBaseDeficit],
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcBaseDeficit', '0']] });
  out.push({ name: 'bicarb base deficit 0.0 at 70 kg', appEdits: [appNoBaseDeficit],
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '70'], ['set', 'calcBaseDeficit', '0.0']] });
  out.push({ name: 'bicarb base deficit 0e0 at 70 kg', appEdits: [appNoBaseDeficit],
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '70'], ['set', 'calcBaseDeficit', '0e0']] });
  out.push({ name: 'bicarb base deficit 0e0 without a weight', appEdits: [appNoBaseDeficit],
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcBaseDeficit', '0e0']] });
  out.push({ name: 'bicarb 350 kg shows the weight warning',
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '350'], ['set', 'calcBaseDeficit', '5']] });
  out.push({ name: 'bicarb -2 kg shows the weight message',
    steps: [['call', 'openCalculator', 'bicarb'], ['set', 'calcWeight', '-2'], ['set', 'calcBaseDeficit', '5']] });
  return out;
};
