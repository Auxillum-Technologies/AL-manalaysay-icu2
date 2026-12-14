// Writes the parity fixtures: android/core/tests/fixtures/<suite>.jsonl.
// Run: node android/tools/website-oracle/fixtures.js [suite ...]
//
// Each suite in suites/ gives scenarios: a calculator and the user steps on it.
// This runner plays the steps on the website app.js and records what the page shows.
// The Rust test core/tests/parity.rs plays the same steps on the app and compares.
//
// A step is one of:
//   ["call", fn, ...args]   a website action, for example ["call", "setVolume", "100cc"]
//   ["set", id, text]       the user types text into the field with this id
// Args keep their JavaScript type here; the fixture records them as text.
//
// A scenario can record a deliberate difference of the app from the website:
//   appDiffers: { reason, steps }
// The runner also plays `steps` on a new website page and records that page under "app".
// The app must show that page (not the website page) after the scenario steps. So the
// expected app result still comes from the website code, never from the Rust code.
//
// A weight or a dose of 0 or less (POSITIVE_FIELDS) is not an app rule: the website shows
// the same message and no result, so the app page is the website page.
//
// More app rules make an "app" record when they change the page:
// - A negative value in any number field other than POSITIVE_FIELDS ("-0" included) shows
//   a message and no result (Android 0.1 review finding F1). The app page is the website
//   page with that field left empty; the parity test leaves out the message line.
// - A heparin mode change clears the dose (Android 0.1 review finding F6). The app page is
//   the website page with the dose field cleared after each mode change.
// - A lab value of 0 gives no result (Android review 2 finding F19). The app page is the
//   website page with that field left empty.
// - A patient type change keeps the potassium IVF volume (Android review 2 finding F17). The
//   app page is the website page with the last typed volume typed again after each change.
// - A Custom Drip unit change clears the number in that unit (Android review 2 finding F18):
//   a drug unit change clears the drug amount, and a dose unit change clears the dose. The
//   app page is the website page with that field cleared after each change.
// - A basic formula unit change clears the number in that unit (Android review 2 defect X1),
//   by the F18 rule. The app page is the website page with that field cleared after each
//   change.
// - A suite can give a scenario `appEdits`, a list of functions `edit(page, oracle, steps)`,
//   each with a `reason`. Each gets the app page so far and the app steps, and returns the
//   page that the app must show, made from the website page with an independent rule, or
//   null when the rule does not change the page.

'use strict';

process.env.TZ = 'Asia/Manila'; // The website assumes Philippine time for the IV end time.

const fs = require('fs');
const path = require('path');
const { createOracle, REPO } = require('./oracle');
const { htmlLines, normalizeLine } = require('./text');

// A small seeded random number generator, so the fixtures are the same on each run.
function rng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6D2B79F5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    next,
    pick: (arr) => arr[Math.floor(next() * arr.length)],
    chance: (p) => next() < p,
  };
}

function playSteps(scenarioSteps) {
  const o = createOracle();
  const steps = [];
  for (const step of scenarioSteps) {
    if (step[0] === 'set') {
      const [, id, text] = step;
      // A field that the panel does not show cannot take text.
      if (!o.has(id)) continue;
      o.setField(id, text);
      steps.push(['set', id, String(text)]);
    } else if (step[0] === 'call') {
      const [, fn, ...args] = step;
      o.call(fn, ...args);
      steps.push(['call', fn, args.map(a => (typeof a === 'object' ? JSON.stringify(a) : String(a))).join(',')]);
    } else {
      throw new Error(`unknown step ${step[0]}`);
    }
  }
  return { o, steps };
}

// What the page shows: the header, the panel lines, the dose marker, and the suite extras.
function record(scenario, o) {
  const out = {};
  if (scenario.page !== false) {
    out.header = o.header().map(normalizeLine).filter(Boolean);
    out.lines = htmlLines(o.pageHtml());
    out.marker = o.has('doseMarker') ? (o.style('doseMarker').left || '0%') : null;
  }
  if (scenario.extra) Object.assign(out, scenario.extra(o));
  return out;
}

const POSITIVE_FIELDS = new Set(['calcWeight', 'basicWeight', 'calcDose', 'fentanylDose', 'basicPrescribedDose',
  'basicDosePerKg', 'basicTotalGivenDose']);
const NEGATIVE_REASON = 'Android 0.1 review finding F1: a negative value shows a message and no result';
const HEPARIN_REASON = 'Android 0.1 review finding F6: a heparin mode change clears the dose';
const ZERO_LAB_REASON = 'Android review 2 finding F19: a lab value of 0 gives no result';
const IVF_KEPT_REASON = 'Android review 2 finding F17: a patient type change keeps the IVF volume';
const CUSTOM_UNIT_REASON = 'Android review 2 finding F18: a Custom Drip unit change clears the number in that unit';
const BASIC_UNIT_REASON = 'Android review 2 defect X1: a basic formula unit change clears the number in that unit';

// The steps with each negative number ("-0" included) outside POSITIVE_FIELDS typed as an
// empty field.
function withoutNegative(steps) {
  return steps.map(st => {
    if (st[0] !== 'set' || POSITIVE_FIELDS.has(st[1])) return st;
    const v = parseFloat(st[2]);
    return v < 0 || Object.is(v, -0) ? ['set', st[1], ''] : st;
  });
}

// The steps with the dose field cleared after each heparin mode change. openCalculator
// starts each drug in units/hr.
function withHeparinDoseCleared(steps) {
  const out = [];
  let mode = 'unitsPerHr';
  for (const st of steps) {
    out.push(st);
    if (st[0] !== 'call') continue;
    if (st[1] === 'openCalculator') mode = 'unitsPerHr';
    if (st[1] === 'setHeparinMode') {
      const next = st[2] === 'unitsPerKgPerHr' ? 'unitsPerKgPerHr' : 'unitsPerHr';
      if (next !== mode) out.push(['set', 'calcDose', '']);
      mode = next;
    }
  }
  return out;
}

// The steps with each lab value of 0 typed as an empty field. A negative value is
// withoutNegative's.
function withoutZeroLab(steps) {
  return steps.map(st => (st[0] === 'set' && st[1] === 'calcLabValue' && Object.is(parseFloat(st[2]), 0)
    ? ['set', st[1], ''] : st));
}

// The steps with the last typed IVF volume typed again after each patient type change. The
// website panel render puts the field back to "250"; the app keeps the typed volume until a
// calculator opens.
function withIvfVolumeKept(steps) {
  const out = [];
  let ivf = null;
  for (const st of steps) {
    out.push(st);
    if (st[0] === 'call' && st[1] === 'openCalculator') ivf = null;
    if (st[0] === 'set' && st[1] === 'calcIvfVol') ivf = st[2];
    if (st[0] === 'call' && st[1] === 'setPatientType' && ivf !== null) out.push(['set', 'calcIvfVol', ivf]);
  }
  return out;
}

// The steps with the Custom Drip drug amount cleared after each drug unit change, and the
// dose cleared after each dose unit change. openCalculator starts with mg and mcg/kg/min.
function withCustomDripNumberCleared(steps) {
  const out = [];
  let drugUnit = 'mg';
  let doseUnit = 'mcg/kg/min';
  for (const st of steps) {
    out.push(st);
    if (st[0] === 'call' && st[1] === 'openCalculator') {
      drugUnit = 'mg';
      doseUnit = 'mcg/kg/min';
    }
    if (st[0] !== 'set') continue;
    if (st[1] === 'customDrugUnit' && st[2] !== drugUnit) {
      out.push(['set', 'customDrugAmount', '']);
      drugUnit = st[2];
    }
    if (st[1] === 'customDoseUnit' && st[2] !== doseUnit) {
      out.push(['set', 'calcDose', '']);
      doseUnit = st[2];
    }
  }
  return out;
}

// The number field of each basic formula unit select.
const BASIC_UNIT_FIELDS = {
  basicPrescribedUnit: 'basicPrescribedDose',
  basicAvailableUnit: 'basicAvailableDose',
  basicDosePerKgUnit: 'basicDosePerKg',
  basicTotalGivenUnit: 'basicTotalGivenDose',
  basicTimeUnit: 'basicTimeVal',
};

// The steps with the number of a basic formula unit select cleared after each change of that
// unit. openCalculator starts each mass unit select with mg, and the time unit with hours. A
// mode change keeps the picked mass unit (app.js setBasicUnit), so it is not a change. A mode
// change puts the time unit back to hours (the panel render), and the time field is empty.
function withBasicNumberCleared(steps) {
  const out = [];
  let units = {};
  for (const st of steps) {
    out.push(st);
    if (st[0] === 'call' && st[1] === 'openCalculator') units = {};
    if (st[0] === 'call' && st[1] === 'setCalcMode') delete units.basicTimeUnit;
    if (st[0] !== 'set' || !(st[1] in BASIC_UNIT_FIELDS)) continue;
    if (st[2] !== (units[st[1]] || (st[1] === 'basicTimeUnit' ? 'hours' : 'mg'))) {
      out.push(['set', BASIC_UNIT_FIELDS[st[1]], '']);
      units[st[1]] = st[2];
    }
  }
  return out;
}

function play(scenario) {
  const { o, steps } = playSteps(scenario.steps);
  const site = record(scenario, o);
  const out = { name: scenario.name, steps, ...site };
  const reasons = [];
  let appSteps = scenario.steps;
  if (scenario.appDiffers) {
    reasons.push(scenario.appDiffers.reason);
    appSteps = scenario.appDiffers.steps;
  }
  for (const [rule, reason] of [[withoutNegative, NEGATIVE_REASON], [withHeparinDoseCleared, HEPARIN_REASON],
    [withoutZeroLab, ZERO_LAB_REASON], [withIvfVolumeKept, IVF_KEPT_REASON],
    [withCustomDripNumberCleared, CUSTOM_UNIT_REASON], [withBasicNumberCleared, BASIC_UNIT_REASON]]) {
    const next = rule(appSteps);
    if (JSON.stringify(next) !== JSON.stringify(appSteps)) {
      reasons.push(reason);
      appSteps = next;
    }
  }
  const app = reasons.length ? playSteps(appSteps) : { o, steps };
  let page = reasons.length ? record(scenario, app.o) : site;
  for (const edit of scenario.appEdits || []) {
    const edited = edit(page, app.o, appSteps);
    if (edited) {
      reasons.push(edit.reason);
      page = edited;
    }
  }
  if (scenario.appDiffers || JSON.stringify(page) !== JSON.stringify(site)) {
    out.app = { reason: reasons.join('; '), steps: app.steps, ...page };
  }
  return out;
}

function main() {
  const only = process.argv.slice(2);
  const dir = path.join(__dirname, 'suites');
  const outDir = path.join(REPO, 'android', 'core', 'tests', 'fixtures');
  for (const file of fs.readdirSync(dir).filter(f => f.endsWith('.js')).sort()) {
    const name = file.replace(/\.js$/, '');
    if (only.length && !only.includes(name)) continue;
    const suite = require(path.join(dir, file));
    const scenarios = suite.scenarios({ rng, createOracle });
    const lines = scenarios.map(s => JSON.stringify(play(s)));
    fs.writeFileSync(path.join(outDir, `${name}.jsonl`), lines.join('\n') + '\n');
    console.log(`${name}: ${lines.length} scenarios`);
  }
}

if (require.main === module) main();

module.exports = { rng, play, withoutNegative, withoutZeroLab, withIvfVolumeKept, withCustomDripNumberCleared,
  withBasicNumberCleared };
