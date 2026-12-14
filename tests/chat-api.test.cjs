const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { EventEmitter } = require('node:events');

const handler = require('../api/chat');
const { sanitizeMessages, pipeModelStream, buildSystemPrompt } = handler._internal;

// chatbot.js is a browser script. Load it in a VM to reach its pure helpers.
const browser = { document: { addEventListener() {} }, window: { location: { protocol: 'file:' } } };
vm.runInNewContext(
  fs.readFileSync(path.join(__dirname, '..', 'chatbot.js'), 'utf8') +
    '\n;this.api = { renderAiMarkdown, generateOptionsMenu, processPharmacyQuery };',
  browser
);
const { renderAiMarkdown, generateOptionsMenu, processPharmacyQuery } = browser.api;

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

// Outside Vercel (server.js) the client address is the socket address.
function fakeReq(method, body, ip = '10.0.0.1', extraHeaders = {}) {
  return { method, body, headers: { ...extraHeaders }, socket: { remoteAddress: ip } };
}

// Runs fn as on Vercel, which sets the VERCEL system environment variable.
async function onVercel(fn) {
  const before = process.env.VERCEL;
  process.env.VERCEL = '1';
  try {
    return await fn();
  } finally {
    if (before === undefined) delete process.env.VERCEL;
    else process.env.VERCEL = before;
  }
}

function sseBody(events) {
  const text = ': OPENROUTER PROCESSING\n\n' +
    events.map(e => `data: ${typeof e === 'string' ? e : JSON.stringify(e)}\n\n`).join('');
  const bytes = new TextEncoder().encode(text);
  // Split mid-event to prove the parser buffers partial lines.
  const parts = [bytes.slice(0, 37), bytes.slice(37)];
  return new ReadableStream({
    start(c) { parts.forEach(p => c.enqueue(p)); c.close(); }
  });
}

test('sanitizeMessages keeps a valid conversation', () => {
  const out = sanitizeMessages([
    { role: 'user', content: ' dose? ' },
    { role: 'assistant', content: 'answer' },
    { role: 'user', content: 'next' }
  ]);
  assert.deepEqual(out, [
    { role: 'user', content: 'dose?' },
    { role: 'assistant', content: 'answer' },
    { role: 'user', content: 'next' }
  ]);
});

test('sanitizeMessages rejects bad roles and a trailing assistant turn', () => {
  assert.equal(sanitizeMessages([{ role: 'system', content: 'x' }]), null);
  assert.equal(sanitizeMessages([{ role: 'user', content: 'a' }, { role: 'assistant', content: 'b' }]), null);
  assert.equal(sanitizeMessages('nope'), null);
});

test('sanitizeMessages caps user text length', () => {
  const out = sanitizeMessages([{ role: 'user', content: 'x'.repeat(5000) }]);
  assert.equal(out[0].content.length, 2000);
});

test('pipeModelStream joins text deltas across chunk splits', async () => {
  let text = '';
  const stop = await pipeModelStream(
    sseBody([
      { choices: [{ delta: { role: 'assistant', content: '' } }] },
      { choices: [{ delta: { content: 'Vasopressin ' } }] },
      { choices: [{ delta: { content: '0.03 units/min' } }] },
      { choices: [{ delta: {}, finish_reason: 'stop' }] },
      '[DONE]'
    ]),
    t => { text += t; }
  );
  assert.equal(text, 'Vasopressin 0.03 units/min');
  assert.equal(stop, 'stop');
});

test('pipeModelStream throws on a mid-stream error event', async () => {
  await assert.rejects(
    pipeModelStream(sseBody([{ error: { message: 'No endpoints found' } }]), () => {}),
    /No endpoints found/
  );
});

test('system prompt includes the app knowledge base', () => {
  const prompt = buildSystemPrompt();
  assert.match(prompt, /Heparin \(Unfractionated\)/);
  assert.match(prompt, /Never invent Y-site compatibility/);
});

test('GET reports whether AI is configured', async () => {
  const saved = process.env.OPENROUTER_API_KEY;
  delete process.env.OPENROUTER_API_KEY;
  const res = fakeRes();
  await handler(fakeReq('GET'), res);
  assert.equal(res.statusCode, 200);
  assert.deepEqual(JSON.parse(res.body), { ai: false });
  if (saved !== undefined) process.env.OPENROUTER_API_KEY = saved;
});

test('POST without an API key returns 503 so the browser falls back offline', async () => {
  const saved = process.env.OPENROUTER_API_KEY;
  delete process.env.OPENROUTER_API_KEY;
  const res = fakeRes();
  await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'Explain infusion calculations' }] }), res);
  assert.equal(res.statusCode, 503);
  if (saved !== undefined) process.env.OPENROUTER_API_KEY = saved;
});

test('POST streams model text and never forwards the key to the browser', async () => {
  process.env.OPENROUTER_API_KEY = 'test-key';
  const realFetch = global.fetch;
  let sent;
  global.fetch = async (url, init) => {
    sent = { url, init };
    return new Response(sseBody([
      { choices: [{ delta: { content: '**Answer**' } }] },
      { choices: [{ delta: {}, finish_reason: 'length' }] },
      '[DONE]'
    ]), { status: 200 });
  };
  try {
    const res = fakeRes();
    await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, '10.0.0.2'), res);
    assert.equal(res.statusCode, 200);
    assert.match(res.body, /^\*\*Answer\*\*/);
    assert.match(res.body, /cut short/);
    assert.doesNotMatch(res.body, /test-key/);
    const payload = JSON.parse(sent.init.body);
    assert.equal(sent.url, 'https://openrouter.ai/api/v1/chat/completions');
    assert.equal(sent.init.headers.Authorization, 'Bearer test-key');
    assert.equal(payload.model, 'meta/muse-ember-1.1');
    assert.deepEqual(payload.models, ['meta/muse-ember-1.1', 'meta/muse-ember']);
    assert.equal(payload.stream, true);
    assert.equal(payload.messages[0].role, 'system');
    assert.match(payload.messages[0].content, /Heparin/);
    assert.equal(payload.messages[1].content, 'Furosemide dose?');
  } finally {
    global.fetch = realFetch;
    delete process.env.OPENROUTER_API_KEY;
  }
});

test('POST with an invalid body returns 400', async () => {
  process.env.OPENROUTER_API_KEY = 'test-key';
  const res = fakeRes();
  await handler(fakeReq('POST', { messages: [{ role: 'assistant', content: 'x' }] }, '10.0.0.3'), res);
  assert.equal(res.statusCode, 400);
  delete process.env.OPENROUTER_API_KEY;
});

test('rate limit returns 429 after 5 requests from one address', async () => {
  process.env.OPENROUTER_API_KEY = 'test-key';
  const realFetch = globalThis.fetch;
  globalThis.fetch = async () => ({ ok: false, status: 500, text: async () => '' });
  const statuses = [];
  try {
    for (let i = 0; i < 6; i++) {
      const res = fakeRes();
      await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, '10.0.0.9'), res);
      statuses.push(res.statusCode);
    }
  } finally {
    globalThis.fetch = realFetch;
    delete process.env.OPENROUTER_API_KEY;
  }
  assert.deepEqual(statuses, [502, 502, 502, 502, 502, 429]);
});

test('AI markdown escapes HTML from the model', () => {
  const html = renderAiMarkdown('<img src=x onerror=alert(1)> **bold**');
  assert.doesNotMatch(html, /<img/);
  assert.match(html, /&lt;img/);
  assert.match(html, /<strong>bold<\/strong>/);
});

test('AI markdown renders headings, lists, and tables', () => {
  const html = renderAiMarkdown('### Dose\n- 0.03 units/min\n1. Step one\n\n| Drug | Rate |\n|---|---|\n| NE | 5 mL/hr |');
  assert.match(html, /<h4 class="chat-h4">Dose<\/h4>/);
  assert.match(html, /<ul class="chat-ul"><li class="chat-li">0.03 units\/min<\/li><\/ul>/);
  assert.match(html, /<ol class="chat-ol">/);
  assert.match(html, /<td>NE<\/td><td>5 mL\/hr<\/td>/);
});

test('offline options menu escapes the user query', () => {
  const md = generateOptionsMenu('<script>x</script>');
  assert.doesNotMatch(md, /<script>/);
  assert.match(md, /&lt;script&gt;/);
});

test('offline guide still answers a known question', () => {
  assert.match(processPharmacyQuery('Is Furosemide compatible with Amiodarone at Y-site?'), /INCOMPATIBLE/i);
});

// ── Jev (TypeSafe) screening gate ──
async function runWithMocks(jevResponse, ip) {
  process.env.OPENROUTER_API_KEY = 'or-key';
  process.env.TYPESAFE_API_KEY = 'ts-key';
  const realFetch = global.fetch;
  const calls = [];
  global.fetch = async (url, init) => {
    calls.push({ url, body: JSON.parse(init.body), headers: init.headers });
    if (url.includes('typesafe')) return jevResponse();
    return new Response(sseBody([{ choices: [{ delta: { content: 'AI answer' } }] }, '[DONE]']), { status: 200 });
  };
  try {
    const res = fakeRes();
    await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'question' }] }, ip), res);
    return { res, calls };
  } finally {
    global.fetch = realFetch;
    delete process.env.OPENROUTER_API_KEY;
    delete process.env.TYPESAFE_API_KEY;
  }
}

const jevJson = answers => () => new Response(JSON.stringify({ model: 'jev-1.14.0', answers }), { status: 200 });

test('Jev off-topic verdict returns the refusal and skips the chat model', async () => {
  const { res, calls } = await runWithMocks(jevJson({
    scope: { type: 'choice', choice: 'off_topic', confidence: 0.95 },
    emergency: { type: 'noul', noul: 0.01 }
  }), '10.1.0.1');
  assert.match(res.body, /I can only help with ICU pharmacology/);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url, 'https://api.typesafe.ai/v1/systemone');
  assert.equal(calls[0].headers.Authorization, 'Bearer ts-key');
  assert.equal(calls[0].body.model, 'jev-latest');
  assert.equal(calls[0].body.state.latest_question, 'question');
  assert.equal(calls[0].body.questions.scope.type, 'choice');
});

test('Jev low-confidence off-topic still goes to the chat model', async () => {
  const { res, calls } = await runWithMocks(jevJson({
    scope: { type: 'choice', choice: 'off_topic', confidence: 0.4 },
    emergency: { type: 'noul', noul: 0.01 }
  }), '10.1.0.2');
  assert.equal(res.body, 'AI answer');
  assert.equal(calls.length, 2);
});

test('Jev emergency verdict adds the emergency hint to the system prompt', async () => {
  const { calls } = await runWithMocks(jevJson({
    scope: { type: 'choice', choice: 'icu_pharmacy', confidence: 0.99 },
    emergency: { type: 'noul', noul: 0.93 }
  }), '10.1.0.3');
  assert.match(calls[1].body.messages[0].content, /possible emergency/);
});

test('Jev failure fails open to the chat model', async () => {
  const { res, calls } = await runWithMocks(() => new Response('boom', { status: 500 }), '10.1.0.4');
  assert.equal(res.body, 'AI answer');
  assert.doesNotMatch(calls[1].body.messages[0].content, /possible emergency/);
});

test('No TypeSafe key means no Jev call', async () => {
  process.env.OPENROUTER_API_KEY = 'or-key';
  const realFetch = global.fetch;
  const urls = [];
  global.fetch = async url => {
    urls.push(url);
    return new Response(sseBody([{ choices: [{ delta: { content: 'ok' } }] }, '[DONE]']), { status: 200 });
  };
  try {
    const res = fakeRes();
    await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'q' }] }, '10.1.0.5'), res);
    assert.deepEqual(urls, ['https://openrouter.ai/api/v1/chat/completions']);
  } finally {
    global.fetch = realFetch;
    delete process.env.OPENROUTER_API_KEY;
  }
});

// ── Cost protection: client address, rate map cleanup, length caps ──
const { clientIp, isRateLimited, rateHits } = handler._internal;

// The chat input box limits a question to this many characters (index.html maxlength).
const INPUT_MAXLENGTH = Number(
  fs.readFileSync(path.join(__dirname, '..', 'index.html'), 'utf8').match(/id="chatbotInput"[^>]*maxlength="(\d+)"/)[1]
);
// Upper limit for the conversation text sent to the model, as the privacy policy (section 1.3) publishes it.
const CONVERSATION_LIMIT = Number(
  fs.readFileSync(path.join(__dirname, '..', 'privacy-policy.html'), 'utf8')
    .match(/at most ([\d,]+) characters for the whole chat/)[1].replace(/,/g, '')
);

let nextTestAddress = 1;
async function postWithModelDouble(messages, req, content = 'ok') {
  process.env.OPENROUTER_API_KEY = 'test-key';
  const realFetch = global.fetch;
  const sent = [];
  global.fetch = async (url, init) => {
    sent.push(JSON.parse(init.body));
    return new Response(sseBody([{ choices: [{ delta: { content } }] }, '[DONE]']), { status: 200 });
  };
  try {
    const res = fakeRes();
    await handler(req || fakeReq('POST', { messages }, `10.2.0.${nextTestAddress++}`), res);
    return { res, sent };
  } finally {
    global.fetch = realFetch;
    delete process.env.OPENROUTER_API_KEY;
  }
}

test('on Vercel the client address comes from x-real-ip, not a client-supplied x-forwarded-for', async () => {
  const req = { headers: { 'x-real-ip': '203.0.113.7', 'x-forwarded-for': '198.51.100.1, 203.0.113.7' }, socket: { remoteAddress: '10.9.9.9' } };
  assert.equal(await onVercel(() => clientIp(req)), '203.0.113.7');
});

test('outside Vercel a client-supplied x-real-ip is ignored and the socket address is used', () => {
  const req = { headers: { 'x-real-ip': '203.0.113.7' }, socket: { remoteAddress: '127.0.0.1' } };
  assert.equal(process.env.VERCEL, undefined);
  assert.equal(clientIp(req), '127.0.0.1');
});

test('without x-real-ip the socket address is used, never x-forwarded-for', async () => {
  const req = { headers: { 'x-forwarded-for': '198.51.100.1' }, socket: { remoteAddress: '127.0.0.1' } };
  assert.equal(clientIp(req), '127.0.0.1');
  assert.equal(await onVercel(() => clientIp(req)), '127.0.0.1');
});

test('on Vercel a new x-forwarded-for value on each request does not reset the rate limit', async () => {
  const statuses = await onVercel(async () => {
    const out = [];
    for (let i = 0; i < 6; i++) {
      const req = fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, `10.3.1.${i}`,
        { 'x-real-ip': '10.3.0.1', 'x-forwarded-for': `198.51.100.${i}` });
      const { res } = await postWithModelDouble(null, req);
      out.push(res.statusCode);
    }
    return out;
  });
  assert.deepEqual(statuses, [200, 200, 200, 200, 200, 429]);
});

test('without the VERCEL variable, a request with x-vercel-id gets its own rate limit per x-real-ip address', async () => {
  assert.equal(process.env.VERCEL, undefined);
  const ask = async ip => {
    const req = fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, '10.4.0.1',
      { 'x-vercel-id': 'sin1::iad1::abc12-1700000000000-0123456789ab', 'x-real-ip': ip });
    return (await postWithModelDouble(null, req)).res.statusCode;
  };
  const first = [];
  for (let i = 0; i < 6; i++) first.push(await ask('203.0.113.10'));
  const second = [];
  for (let i = 0; i < 5; i++) second.push(await ask('203.0.113.11'));
  assert.deepEqual(first, [200, 200, 200, 200, 200, 429]);
  assert.deepEqual(second, [200, 200, 200, 200, 200]);
});

test('a long mid-stream error from OpenRouter is logged with at most 500 characters', async () => {
  process.env.OPENROUTER_API_KEY = 'test-key';
  const realFetch = global.fetch;
  const realError = console.error;
  const logged = [];
  global.fetch = async () => new Response(sseBody([{ error: { message: 'Q'.repeat(5000) } }]), { status: 200 });
  console.error = (...args) => logged.push(args.map(String).join(' '));
  try {
    const res = fakeRes();
    await handler(fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, '10.4.1.1'), res);
  } finally {
    global.fetch = realFetch;
    console.error = realError;
    delete process.env.OPENROUTER_API_KEY;
  }
  const streamLog = logged.find(line => line.includes('stream failed'));
  assert.ok(streamLog, 'the stream error was not logged');
  const providerText = (streamLog.match(/Q+/) || [''])[0];
  assert.ok(providerText.length > 0 && providerText.length <= 500, `logged ${providerText.length} characters`);
});

test('outside Vercel a new x-real-ip value on each request does not reset the rate limit', async () => {
  const statuses = [];
  for (let i = 0; i < 6; i++) {
    const req = fakeReq('POST', { messages: [{ role: 'user', content: 'Furosemide dose?' }] }, '10.3.2.1',
      { 'x-real-ip': `198.51.100.${i}` });
    const { res } = await postWithModelDouble(null, req);
    statuses.push(res.statusCode);
  }
  assert.deepEqual(statuses, [200, 200, 200, 200, 200, 429]);
});

test('the rate map removes addresses whose hits are older than the 10-minute window', () => {
  const tenMinutes = 10 * 60 * 1000;
  const start = Date.now() + 24 * 60 * 60 * 1000;
  for (let i = 0; i < 50; i++) isRateLimited(`192.0.2.${i}`, start);
  isRateLimited('192.0.2.200', start + tenMinutes - 1000);
  for (let i = 0; i < 50; i++) assert.ok(rateHits.has(`192.0.2.${i}`));

  isRateLimited('192.0.2.201', start + tenMinutes + 60 * 1000);
  for (let i = 0; i < 50; i++) assert.equal(rateHits.has(`192.0.2.${i}`), false, `192.0.2.${i} was not removed`);
  assert.ok(rateHits.has('192.0.2.200'), 'an address inside the window must stay');
  assert.ok(rateHits.has('192.0.2.201'));
});

test('many user messages in a row cannot make a question longer than the input limit', async () => {
  const messages = Array.from({ length: 20 }, () => ({ role: 'user', content: 'q'.repeat(INPUT_MAXLENGTH) }));
  const { sent } = await postWithModelDouble(messages);
  const toModel = sent[0].messages.filter(m => m.role !== 'system');
  assert.equal(toModel.length, 1);
  assert.ok(toModel[0].content.length <= INPUT_MAXLENGTH, `question sent was ${toModel[0].content.length} characters`);
});

test('a merged user turn at the input limit still sends the newest question to the model', async () => {
  const newest = 'NEWEST QUESTION: how should we titrate when MAP stays low after two hours?';
  const messages = [
    { role: 'user', content: 'x'.repeat(INPUT_MAXLENGTH) },
    { role: 'user', content: newest }
  ];
  const { sent } = await postWithModelDouble(messages);
  const toModel = sent[0].messages.filter(m => m.role !== 'system');
  assert.equal(toModel.length, 1);
  assert.ok(toModel[0].content.length <= INPUT_MAXLENGTH, `question sent was ${toModel[0].content.length} characters`);
  assert.ok(toModel[0].content.endsWith(newest), 'the newest question must reach the model');
});

test('the conversation sent to the model is capped and keeps the latest question', async () => {
  const messages = [];
  for (let i = 0; i < 12; i++) {
    messages.push({ role: 'user', content: `question ${i} ` + 'u'.repeat(INPUT_MAXLENGTH) });
    messages.push({ role: 'assistant', content: `answer ${i} ` + 'a'.repeat(8000) });
  }
  messages.push({ role: 'user', content: 'Latest: norepinephrine 4 mg in 250 mL at 0.05 mcg/kg/min, 70 kg?' });
  const { sent } = await postWithModelDouble(messages);
  const toModel = sent[0].messages.filter(m => m.role !== 'system');
  const total = toModel.reduce((n, m) => n + m.content.length, 0);
  assert.ok(total <= CONVERSATION_LIMIT, `conversation sent was ${total} characters`);
  assert.equal(toModel[0].role, 'user');
  assert.equal(toModel[toModel.length - 1].content, messages[messages.length - 1].content);
});

test('a new question leaves the Y-site follow-up, a drug name continues it', () => {
  const q = 'Norepinephrine Y-site?';
  const history = [{content:q}, {content:browser.lineQuestion(q)}];
  assert.match(history[1].content, /^Which other IV drug/);
  assert.equal(browser.lineQuestion('What is norepinephrine?', history), null);
  assert.equal(browser.lineQuestion('Norepi', history), null);
  assert.equal(browser.lineQuestion('Norepi dose?', history), null);
  assert.match(browser.lineQuestion('KCl', history), /columns/);
});

test('short questions work without AI', async () => {
  for (const [content, expected] of [['What can you do?', /drip calculations/], ['What is MAP?', /mean arterial pressure/], ['What is norepi?', /Norepinephrine/i]]) {
    const res = fakeRes();
    await handler(fakeReq('POST', {messages:[{role:'user', content}]}), res);
    assert.match(res.body, expected);
    assert.match(processPharmacyQuery(content), expected);
  }
});

test('whitespace-only AI output triggers browser fallback', async () => {
  const {res} = await postWithModelDouble([{role:'user', content:'Explain infusion calculations'}], undefined, '  ');
  assert.equal(res.statusCode, 502);
});
