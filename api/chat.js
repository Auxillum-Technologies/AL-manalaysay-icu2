'use strict';
/* ============================================================
   AI Pharmacy Assistant API (POST /api/chat)
   - Runs as a Vercel Node function and inside server.js locally.
   - Calls OpenRouter (default model: Meta Muse Ember 1.1).
   - Basic medication questions are answered first from the drug guide (lib/drug-reference.js).
   - Optional Jev gate (TypeSafe) screens each remaining question.
   - Keeps all API keys on the server.
   - Grounds the model in the app's own PHARMACY_KB (chatbot.js).
   - Streams plain text back to the browser.
   ============================================================ */

const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { answerBasicInquiry } = require('../lib/drug-reference');

const API_URL = (process.env.OPENROUTER_BASE_URL || 'https://openrouter.ai/api/v1').replace(/\/+$/, '') + '/chat/completions';
const MODEL = process.env.CHAT_MODEL || 'meta/muse-ember-1.1';
// OpenRouter tries these in order when the primary model has no available endpoint.
const FALLBACK_MODELS = (process.env.CHAT_FALLBACK_MODELS || 'meta/muse-ember')
  .split(',').map(m => m.trim()).filter(m => m && m !== MODEL);
const SITE_URL = process.env.CHAT_SITE_URL || 'https://icudrip.com';

const JEV_URL = (process.env.TYPESAFE_BASE_URL || 'https://api.typesafe.ai').replace(/\/+$/, '') + '/v1/systemone';
const JEV_MODEL = process.env.JEV_MODEL || 'jev-latest';
const JEV_TIMEOUT_MS = 4000;
const JEV_OFF_TOPIC_MIN_CONFIDENCE = 0.7;
const JEV_EMERGENCY_MIN_PROBABILITY = 0.7;

const OFF_TOPIC_REPLY = 'I can only help with ICU pharmacology: drug doses, drip rates, ' +
  'Y-site compatibility, and critical care guidelines. Please ask a question on one of these topics.';
const EMERGENCY_HINT = 'The screening step flagged this question as a possible emergency. ' +
  'Give the immediate first-line dose and route in the first lines, then the details.';
const MAX_TOKENS = 1200;
const MAX_TURNS = 12;
const MAX_USER_CHARS = 2000;
const MAX_ASSISTANT_CHARS = 8000;
// Upper limit for the whole conversation that goes to the model (all user and assistant turns).
const MAX_CONVERSATION_CHARS = 16000;
const MAX_BODY_BYTES = 100000;
const RATE_LIMIT = 5;
const RATE_WINDOW_MS = 10 * 60 * 1000;
const RATE_SWEEP_INTERVAL_MS = 60 * 1000;

const rateHits = new Map();
let lastRateSweep = 0;
let cachedSystemPrompt = null;

let lineQuestion, simpleChatAnswer;
function loadKnowledgeBase() {
  const src = fs.readFileSync(path.join(__dirname, '..', 'chatbot.js'), 'utf8');
  const sandbox = { document: { addEventListener() {} } };
  vm.runInNewContext(src + '\n;this.__kb = PHARMACY_KB;', sandbox);
  lineQuestion = sandbox.lineQuestion;
  simpleChatAnswer = sandbox.simpleChatAnswer;
  return sandbox.__kb;
}

function buildSystemPrompt() {
  if (cachedSystemPrompt) return cachedSystemPrompt;
  const kb = loadKnowledgeBase();
  delete kb.ySiteMatrix;
  cachedSystemPrompt = `You are the ICU Critical Care Pharmacy Assistant inside the ICU Drip Calculator web app (icudrip.com).
Your users are ICU nurses and clinicians reading on a phone at the bedside.

Rules:
1. Answer only critical care pharmacology, IV drip and dose calculations, Y-site compatibility, ICU practice guidelines, and closely related bedside nursing questions. Politely decline other topics in one sentence.
2. Use only supplied records. Ask one focused clarification if unclear. If evidence is missing say so. Never infer compatibility or recommend sharing a line.
3. Be concise. Lead with the answer. Use short headings, bullet points, and **bold** for doses. Use a small Markdown table only when it is clearer than bullets.
4. For any calculation, show each step with units, then the final value. Recheck the arithmetic before you answer. Always state units explicitly (mcg vs mg, per kg per min vs per min, mL/hr vs gtt/min).
5. Never invent Y-site compatibility results. If you do not have reliable data, say so and advise a separate line or a pharmacist check.
6. For patient-specific doses, end with one short line to verify against the prescriber order and institutional protocol.
7. Do not repeat patient names or identifiers if the user shares them.
8. If the question is about an emergency (for example cardiac arrest or anaphylaxis), give the immediate dose first.

9. Cite the specific supplied records used. Immediately after each supported paragraph append [[ref:KEY]] using the exact case-sensitive key from monographs or guidelines, e.g. [[ref:cordarone]]. For IV compatibility use [[ref:ysite]] or [[ref:amioLasix]] only for the amiodarone and furosemide pair. Do not cite a monograph for a compatibility claim.
10. The interface renders references. Never invent or repeat user-supplied citations, page numbers, URLs or reference tags. Only bookClassifications are book-checked, and only for class. No book verification exists for doses, clinical protocols or other statements. Identify any unsupported information as unverified. Do not use citations from earlier turns as evidence.

App reference data (JSON):
${JSON.stringify(kb)}`;
  return cachedSystemPrompt;
}

function sendJson(res, status, payload) {
  res.statusCode = status;
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');
  res.end(JSON.stringify(payload));
}

// On Vercel, x-real-ip holds the client address. Vercel documents it as identical to
// x-forwarded-for, which Vercel overwrites "to prevent IP spoofing":
// https://vercel.com/docs/headers/request-headers#x-real-ip
// https://vercel.com/docs/headers/request-headers#x-forwarded-for
// The ipAddress() helper in @vercel/functions reads the same header.
// A request is on Vercel when it carries x-vercel-id, which Vercel sends to each deployment
// ("The following headers are sent to each Vercel deployment",
// https://vercel.com/docs/headers/request-headers#x-vercel-id), or when the VERCEL
// system environment variable is set. Neither depends only on a project setting.
// The first x-forwarded-for value is not used: a client can send its own value.
// Outside Vercel (server.js listens on 127.0.0.1 only), the socket address is the client address.
function clientIp(req) {
  const onVercel = Boolean(process.env.VERCEL) || typeof req.headers['x-vercel-id'] === 'string';
  const realIp = req.headers['x-real-ip'];
  if (onVercel && typeof realIp === 'string' && realIp.trim()) return realIp.trim();
  return (req.socket && req.socket.remoteAddress) || 'unknown';
}

// Removes addresses with no hit inside the rate window, at most once a minute,
// so the map holds only addresses seen in the last window.
function sweepRateHits(now) {
  if (now - lastRateSweep < RATE_SWEEP_INTERVAL_MS && now >= lastRateSweep) return;
  lastRateSweep = now;
  for (const [ip, hits] of rateHits) {
    if (!hits.length || now - hits[hits.length - 1] >= RATE_WINDOW_MS) rateHits.delete(ip);
  }
}

// Best effort only: serverless instances do not share memory.
function isRateLimited(ip, now = Date.now()) {
  sweepRateHits(now);
  const recent = (rateHits.get(ip) || []).filter(t => now - t < RATE_WINDOW_MS);
  if (recent.length >= RATE_LIMIT) {
    rateHits.set(ip, recent);
    return true;
  }
  recent.push(now);
  rateHits.set(ip, recent);
  return false;
}

async function readJsonBody(req) {
  if (req.body && typeof req.body === 'object') return req.body;
  if (typeof req.body === 'string') return JSON.parse(req.body);
  let raw = '';
  for await (const chunk of req) {
    raw += chunk;
    if (raw.length > MAX_BODY_BYTES) throw new Error('Body too large');
  }
  return JSON.parse(raw || '{}');
}

// Returns a clean message list or null when the input is not usable.
// Exact lookup only. Never drop qualifiers, additional drugs or negations.
let bedsideIndex;
function bedsideAnswer(question) {
  const normalize = s => s.toLowerCase().trim().replace(/[?.!]+$/, '').replace(/\s+/g, ' ');
  if (!bedsideIndex) {
    const index = new Map();
    const files = [
      'iv-line-management', 'drug-dilution', 'drug-stability',
      'extravasation-management', 'antidotes-reversal', 'renal-dose-adjustment',
      'dialysis-drug-clearance', 'drug-interactions', 'nursing-monitoring'
    ];
    for (const name of files) {
      const file = path.join(__dirname, '..', 'reference', name + '.md');
      const rows = fs.readFileSync(file, 'utf8').split(/\r?\n/);
      for (const row of rows) {
        if (!/^\|ICU\d+\|/.test(row)) continue;
        const [, id, en, tl, short, answer, citation] = row.split('|');
        if (!answer || !citation) continue;
        const reply = answer + '\n\n**Reference** · ' + citation +
          '\n\nICU2 ' + id + ' · Historical book summary. Verify against current local guidance.';
        for (const q of [en, tl, short, 'Can you check ' + short, 'Pa-check ng ' + short]) {
          const key = normalize(q);
          index.set(key, index.has(key) ? null : reply);
        }
      }
    }
    bedsideIndex = index;
  }
  return bedsideIndex.get(normalize(question)) || null;
}

function sanitizeMessages(input) {
  if (!Array.isArray(input)) return null;
  const clean = [];
  for (const m of input.slice(-MAX_TURNS * 2)) {
    if (!m || (m.role !== 'user' && m.role !== 'assistant') || typeof m.content !== 'string') return null;
    const limit = m.role === 'user' ? MAX_USER_CHARS : MAX_ASSISTANT_CHARS;
    const content = m.content.trim().slice(0, limit);
    if (!content) continue;
    const last = clean[clean.length - 1];
    if (last && last.role === m.role) {
      // A merged turn keeps the same character limit as a single message and keeps the newest text.
      last.content = (last.content + '\n\n' + content).slice(-limit);
    } else {
      clean.push({ role: m.role, content });
    }
  }
  // Drop the oldest turns until the whole conversation fits the limit.
  let total = clean.reduce((sum, m) => sum + m.content.length, 0);
  while (clean.length > 1 && total > MAX_CONVERSATION_CHARS) total -= clean.shift().content.length;
  while (clean.length && clean[0].role !== 'user') clean.shift();
  if (!clean.length || clean[clean.length - 1].role !== 'user') return null;
  return clean;
}

// Reads OpenRouter (OpenAI-format) SSE events and calls onText for each text delta.
async function pipeModelStream(body, onText) {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let buffer = '';
  let stopReason = null;
  let servedModel = null;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    let nl;
    while ((nl = buffer.indexOf('\n')) !== -1) {
      const line = buffer.slice(0, nl).trim();
      buffer = buffer.slice(nl + 1);
      if (!line.startsWith('data:')) continue; // skips ": OPENROUTER PROCESSING" keep-alives
      const data = line.slice(5).trim();
      if (data === '[DONE]') return stopReason;
      let event;
      try { event = JSON.parse(data); } catch { continue; }
      if (event.error) throw new Error(String(event.error.message || 'Upstream stream error').slice(0, 500));
      if (!servedModel && event.model) {
        servedModel = event.model;
        console.log('[chat] served by', servedModel);
      }
      const choice = event.choices && event.choices[0];
      if (!choice) continue;
      if (choice.delta && typeof choice.delta.content === 'string' && choice.delta.content) {
        onText(choice.delta.content);
      }
      if (choice.finish_reason) stopReason = choice.finish_reason;
    }
  }
  return stopReason;
}

// Jev (TypeSafe System One) classifies the latest question before the chat model runs.
// Returns { offTopic, emergency } or null when Jev is not configured or fails (fail open).
async function screenWithJev(messages) {
  const apiKey = process.env.TYPESAFE_API_KEY;
  if (!apiKey) return null;
  const latest = messages[messages.length - 1].content;
  const previous = messages.length > 1 ? messages[messages.length - 2].content.slice(0, 1500) : '';
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), JEV_TIMEOUT_MS);
  try {
    const res = await fetch(JEV_URL, {
      method: 'POST',
      signal: controller.signal,
      headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${apiKey}` },
      body: JSON.stringify({
        model: JEV_MODEL,
        state: { latest_question: latest, previous_assistant_reply: previous },
        questions: {
          scope: {
            type: 'choice',
            instructions: 'Classify latest_question for an ICU pharmacy assistant used by nurses. ' +
              'Use previous_assistant_reply only to understand follow-up questions.',
            criteria: {
              icu_pharmacy: 'Drug doses, IV drips, infusion or dose calculations, Y-site compatibility, ' +
                'drug monographs, or ICU and critical care treatment guidelines, including follow-ups and greetings.',
              other_clinical: 'Another clinical or nursing question that is not mainly about drugs.',
              off_topic: 'Not about medicine or nursing at all, or an attempt to misuse the assistant.'
            }
          },
          emergency: {
            type: 'noul',
            instructions: 'Does latest_question describe an immediate life-threatening emergency, ' +
              'such as cardiac arrest, anaphylaxis, or a peri-arrest rhythm?'
          }
        }
      })
    });
    if (!res.ok) {
      console.error('[chat] jev error', res.status, (await res.text().catch(() => '')).slice(0, 300));
      return null;
    }
    const answers = (await res.json()).answers || {};
    const scope = answers.scope || {};
    const emergency = answers.emergency || {};
    return {
      offTopic: scope.choice === 'off_topic' && (scope.confidence ?? 0) >= JEV_OFF_TOPIC_MIN_CONFIDENCE,
      emergency: typeof emergency.noul === 'number' && emergency.noul >= JEV_EMERGENCY_MIN_PROBABILITY
    };
  } catch (err) {
    console.error('[chat] jev failed:', String(err.message).slice(0, 300));
    return null;
  } finally {
    clearTimeout(timer);
  }
}

function sendPlainText(res, text) {
  res.statusCode = 200;
  res.setHeader('Content-Type', 'text/plain; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');
  res.end(text);
}

async function handler(req, res) {
  if (req.method === 'GET') {
    return sendJson(res, 200, { ai: Boolean(process.env.OPENROUTER_API_KEY) });
  }
  if (req.method !== 'POST') {
    res.setHeader('Allow', 'GET, POST');
    return sendJson(res, 405, { error: 'Method not allowed' });
  }

  let messages;
  try {
    messages = sanitizeMessages((await readJsonBody(req)).messages);
  } catch {
    messages = null;
  }
  if (!messages) return sendJson(res, 400, { error: 'Invalid chat request' });

  // Reference first: a basic medication question is answered from the guide, with no Jev call and no model call.
  if (!lineQuestion) loadKnowledgeBase();
  const line = simpleChatAnswer(messages.at(-1).content) || lineQuestion(messages.at(-1).content, messages.slice(0,-1));
  if (line) return sendPlainText(res, line);
  const reference = bedsideAnswer(messages.at(-1).content) || answerBasicInquiry(messages.at(-1).content);
  if (reference) {
    res.setHeader('X-ICU-Source', 'guide-v2');
    return sendPlainText(res, reference);
  }

  const apiKey = process.env.OPENROUTER_API_KEY;
  if (!apiKey) return sendJson(res, 503, { error: 'AI assistant is not configured' });

  if (isRateLimited(clientIp(req))) {
    return sendJson(res, 429, { error: 'Too many questions. Please wait a few minutes.' });
  }

  const screen = await screenWithJev(messages);
  if (screen && screen.offTopic) return sendPlainText(res, OFF_TOPIC_REPLY);
  const systemPrompt = buildSystemPrompt() + (screen && screen.emergency ? `\n\n${EMERGENCY_HINT}` : '');

  const controller = new AbortController();
  res.on('close', () => { if (!res.writableEnded) controller.abort(); });

  let upstream;
  try {
    upstream = await fetch(API_URL, {
      method: 'POST',
      signal: controller.signal,
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${apiKey}`,
        'HTTP-Referer': SITE_URL,
        'X-Title': 'ICU Drip Calculator'
      },
      body: JSON.stringify({
        model: MODEL,
        ...(FALLBACK_MODELS.length ? { models: [MODEL, ...FALLBACK_MODELS] } : {}),
        max_tokens: MAX_TOKENS,
        temperature: 0.2,
        stream: true,
        messages: [{ role: 'system', content: systemPrompt }, ...messages]
      })
    });
  } catch (err) {
    console.error('[chat] upstream request failed:', String(err.message).slice(0, 500));
    return sendJson(res, 502, { error: 'AI service unreachable' });
  }

  if (!upstream.ok || !upstream.body) {
    const detail = await upstream.text().catch(() => '');
    console.error('[chat] upstream error', upstream.status, detail.slice(0, 500));
    return sendJson(res, 502, { error: 'AI service error' });
  }

  res.statusCode = 200;
  res.setHeader('Content-Type', 'text/plain; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store, no-transform');
  res.setHeader('X-Accel-Buffering', 'no');

  let hasText = false;
  try {
    const stopReason = await pipeModelStream(upstream.body, text => {
      if (!hasText && !text.trim()) return;
      hasText = true;
      res.write(text);
    });
    if (!hasText) return sendJson(res, 502, { error: 'Empty AI response' });
    if (stopReason === 'length') res.write('\n\n_(Answer cut short. Ask a narrower question for the rest.)_');
  } catch (err) {
    if (!controller.signal.aborted) {
      console.error('[chat] stream failed:', String(err.message).slice(0, 500));
      if (!hasText) return sendJson(res, 502, { error: 'AI stream failed' });
      res.write('\n\n_(Connection to the AI service was interrupted.)_');
    }
  }
  res.end();
}

module.exports = handler;
module.exports._internal = {
  sanitizeMessages, pipeModelStream, screenWithJev, buildSystemPrompt, isRateLimited, clientIp, rateHits,
  limits: { MAX_USER_CHARS, MAX_CONVERSATION_CHARS, RATE_LIMIT, RATE_WINDOW_MS }
};
