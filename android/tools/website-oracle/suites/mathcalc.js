// Scenarios for the math calculator: mathCalcInput and evalMathOp.
//
// Each scenario presses keys with the website mathCalcInput and records, after each key,
// the text of the display (#mathCalcOutput) and of the history line (#mathCalcHistory).
'use strict';

const KEYS = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', 'C', 'back', 'pm', '%', '+', '-', '*', '/', '='];

function run(keys) {
  return (o) => {
    const after = keys.map(k => {
      o.call('mathCalcInput', k);
      return [o.text('mathCalcOutput'), o.text('mathCalcHistory')];
    });
    return { mc_keys: keys, mc_after: after };
  };
}

const seq = (s) => s.split(' ');

exports.scenarios = ({ rng }) => {
  const r = rng(5284);
  const fixed = {
    'float sum 0.1 + 0.2': '. 1 + . 2 =',
    'chained operators': '1 2 + 7 * 3 - 4 / 5 =',
    'operator replaces operator': '9 + - * 3 =',
    'repeated equals': '6 * 7 = = = 2 =',
    'divide by zero': '8 / 0 =',
    'error chained': '8 / 0 = + 5 = * 2 = 3 - 1 =',
    'error as previous value': '8 / 0 + 5 + 4 - 1 =',
    'error string then divide': '8 / 0 + 2 / 0 = / 3 =',
    'divide by minus zero': '5 / 0 . pm =',
    'percent': '5 0 % % % + 1 0 % =',
    'percent of error': '1 / 0 = % pm',
    'sign changes': '7 pm pm pm + 3 pm = pm',
    'sign on zero': 'pm 0 pm . pm 5',
    'backspace': '1 2 3 back back back back 4 . 5 back back',
    'backspace negative': '5 pm back 7 back',
    'backspace after result': '9 + 1 = back back',
    'decimal point rules': '. . 5 . 2 + . = .',
    'leading zeros': '0 0 0 7 0 + 0 0 =',
    'clear midway': '4 + 5 C 6 * 2 =',
    'equals with no operator': '= 5 = = C =',
    'huge numbers': '9 9 9 9 9 9 9 9 9 * 9 9 9 9 9 9 9 9 9 = * = * = * = * = * =',
    'tiny numbers': '1 % % % % % % % % % % %',
    'infinity then digits': '9 9 9 * = * = * = * = * = * = * = * = * = 5',
    'operator after percent': '2 0 0 % + 3 =',
    'operator right after result': '3 * 3 = - 1 0 =',
    'nan history': '1 / 0 = - 1 = + 2 =',
    'subtract precision': '1 . 1 - 0 . 3 * 3 =',
    'multiply precision': '0 . 1 * 3 =',
    'divide repeating': '1 0 / 3 = * 3 =',
    'minus zero sign': '0 . pm 0 + 0 =',
    'all keys': KEYS.join(' '),
  };
  const out = Object.entries(fixed).map(([name, s]) => ({ name, steps: [], page: false, extra: run(seq(s)) }));
  // Random long sequences, weighted towards digits so that numbers form.
  const weighted = KEYS.concat(['1', '2', '3', '5', '7', '9', '.', '+', '*', '=']);
  for (let i = 0; i < 40; i++) {
    const n = 10 + Math.floor(r.next() * 30);
    const keys = [];
    for (let k = 0; k < n; k++) keys.push(r.pick(weighted));
    out.push({ name: `random #${i}`, steps: [], page: false, extra: run(keys) });
  }
  return out;
};
