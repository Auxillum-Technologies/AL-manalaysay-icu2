const { test, afterEach } = require('node:test');
const assert = require('node:assert/strict');
const { EventEmitter } = require('node:events');

const { answerBasicInquiry, latexToText, _internal } = require('../lib/drug-reference');
const handler = require('../api/chat');

const savedKey = process.env.OPENROUTER_API_KEY;
const savedTypesafe = process.env.TYPESAFE_API_KEY;
const savedFetch = globalThis.fetch;

afterEach(() => {
  restoreEnv('OPENROUTER_API_KEY', savedKey);
  restoreEnv('TYPESAFE_API_KEY', savedTypesafe);
  globalThis.fetch = savedFetch;
});

function restoreEnv(name, value) {
  if (value === undefined) delete process.env[name];
  else process.env[name] = value;
}

function fakeRes() {
  const res = new EventEmitter();
  res.statusCode = 200;
  res.headers = {};
  res.body = '';
  res.writableEnded = false;
  res.setHeader = (k, v) => { res.headers[k.toLowerCase()] = v; };
  res.write = chunk => { res.body += chunk; return true; };
  res.end = chunk => { if (chunk) res.body += chunk; res.writableEnded = true; };
  return res;
}

function fakeReq(body, ip) {
  return { method: 'POST', body, headers: { 'x-forwarded-for': ip }, socket: {} };
}

test('guide parses all 19 medication sections', () => {
  const md = require('node:fs').readFileSync(
    require('node:path').join(__dirname, '..', 'reference', 'icu-drug-study-guide-v2.md'), 'utf8');
  const sections = _internal.parseGuide(md);
  const ids = ['1.1', '1.2', '1.3', '1.4', '1.5', '2.1', '2.2', '2.3', '3.1', '3.2',
    '4.1', '4.2', '5.1', '5.2', '6.1', '6.2', '6.3', '6.4', '7.1'];
  for (const id of ids) assert.ok(sections.has(id), `missing section ${id}`);
  assert.equal(sections.size, 19);
});

test('basic dose question returns the guide section for that drug', () => {
  const reply = answerBasicInquiry('What is the dopamine dose?');
  assert.ok(reply);
  assert.match(reply, /^### 1\.1 Dopamine/m);
  assert.match(reply, /Dosing and Dilution/);
  assert.match(reply, /Verify against the prescriber order/);
});

test('reply has no raw LaTeX markers', () => {
  const reply = answerBasicInquiry('Tell me about dobutamine');
  assert.ok(reply);
  assert.doesNotMatch(reply, /\$|\\text|\\mcg|\\%/);
  assert.match(reply, /2–20 mcg\/kg\/min/);
});

test('two named medications return two sections in question order', () => {
  const reply = answerBasicInquiry('Compare norepinephrine and vasopressin adverse effects');
  assert.ok(reply);
  const norepi = reply.indexOf('### 1.3 Norepinephrine');
  const vaso = reply.indexOf('### 1.5 Vasopressin');
  assert.ok(norepi !== -1 && vaso !== -1 && norepi < vaso);
});

test('brand and short names match the guide section', () => {
  assert.match(answerBasicInquiry('levophed side effects'), /### 1\.3 Norepinephrine/);
  assert.match(answerBasicInquiry('what is cordarone used for'), /### 3\.1 Amiodarone/);
  assert.match(answerBasicInquiry('magnesium sulfate indications'), /### 6\.1 Magnesium Sulfate/);
});

test('three or more medications show two sections and ask for one at a time', () => {
  const reply = answerBasicInquiry('dopamine, dobutamine and heparin basics');
  assert.ok(reply);
  assert.match(reply, /### 1\.1 Dopamine/);
  assert.match(reply, /### 1\.2 Dobutamine/);
  assert.doesNotMatch(reply, /### 5\.1 Heparin/);
  assert.match(reply, /one medication at a time/);
});

test('calculation questions skip the reference', () => {
  assert.equal(answerBasicInquiry('How many mL/hr of dopamine for 5 mcg/kg/min in a 70 kg patient?'), null);
  assert.equal(answerBasicInquiry('Calculate the drip rate for heparin 25000 units in 250 mL'), null);
  assert.equal(answerBasicInquiry('dopamine 5 mcg/kg/min'), null);
});

test('compatibility and patient-specific questions skip the reference', () => {
  assert.equal(answerBasicInquiry('Is heparin compatible with amiodarone at Y-site?'), null);
  assert.equal(answerBasicInquiry('My patient is on esmolol, what should I watch?'), null);
});

test('drugs outside the guide and greetings skip the reference', () => {
  assert.equal(answerBasicInquiry('Furosemide dose?'), null);
  assert.equal(answerBasicInquiry('hello'), null);
  assert.equal(answerBasicInquiry(''), null);
});

test('short names do not match inside other words', () => {
  assert.equal(answerBasicInquiry('Which ntgs are used in trauma?'), null);
  assert.equal(answerBasicInquiry('Which dopaminergic drugs treat Parkinson disease?'), null);
});

test('latexToText converts the guide math', () => {
  assert.equal(latexToText('$2\\text{–}20\\text{ mcg/kg/min}$'), '2–20 mcg/kg/min');
  assert.equal(latexToText('$\\text{MgSO}_4$'), 'MgSO4');
  assert.equal(latexToText('$<10\\%$ excreted'), '<10% excreted');
  assert.equal(latexToText('$\\ge 2.0$'), '≥ 2.0');
  assert.equal(latexToText('$V_1$ and $V_2$'), 'V1 and V2');
});

test('POST answers a basic medication question with no key, no Jev, and no model call', async () => {
  delete process.env.OPENROUTER_API_KEY;
  process.env.TYPESAFE_API_KEY = 'test-key';
  let calls = 0;
  globalThis.fetch = async () => { calls += 1; throw new Error('fetch must not run'); };

  const res = fakeRes();
  await handler(fakeReq({ messages: [{ role: 'user', content: 'Heparin protamine reversal?' }] }, '10.0.1.1'), res);

  assert.equal(res.statusCode, 200);
  assert.match(res.body, /### 5\.1 Heparin/);
  assert.equal(calls, 0);
});

test('POST sends a calculation question on to the normal flow', async () => {
  delete process.env.OPENROUTER_API_KEY;
  const res = fakeRes();
  await handler(fakeReq({ messages: [{ role: 'user', content: 'How many mL/hr for dopamine 5 mcg/kg/min?' }] }, '10.0.1.2'), res);
  assert.equal(res.statusCode, 503);
});
