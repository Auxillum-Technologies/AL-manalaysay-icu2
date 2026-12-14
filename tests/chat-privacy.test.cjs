const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { openSite } = require('./support/browser.cjs');

const root = path.join(__dirname, '..');

// The site runs in headless Chrome, so these tests check what a user sees, not the source text.
let site;
let skipReason;
// A missing Chrome fails these tests. ICU_SKIP_BROWSER_TESTS=1 skips them on purpose, with the reason printed.
before(async () => {
  if (process.env.ICU_SKIP_BROWSER_TESTS === '1') {
    skipReason = 'ICU_SKIP_BROWSER_TESTS=1 is set, so the browser tests did not run (they need Chrome)';
    return;
  }
  site = await openSite();
  if (!site) {
    throw new Error('Chrome not found. Set CHROME_PATH, or set ICU_SKIP_BROWSER_TESTS=1 to skip the browser tests.');
  }
});
after(async () => {
  if (site) await site.close();
});

const NOTICE_STATE = `(() => {
  const el = document.getElementById('chatbotPrivacyNotice');
  if (!el) return null;
  const style = getComputedStyle(el);
  const box = el.getBoundingClientRect();
  const hit = document.elementFromPoint(box.left + box.width / 2, box.top + Math.min(box.height / 2, 8));
  const link = el.querySelector('a');
  const linkBox = link && link.getBoundingClientRect();
  return {
    text: el.innerText.replace(/\\s+/g, ' ').trim(),
    shown: style.display !== 'none' && style.visibility === 'visible' && Number(style.opacity) > 0 &&
      box.width > 0 && box.height > 0 && box.top >= 0 && box.bottom <= innerHeight,
    onTop: Boolean(hit && el.contains(hit)),
    linkPath: link ? new URL(link.href).pathname : null,
    linkShown: Boolean(linkBox && linkBox.width > 0 && linkBox.height > 0),
    userMessages: document.querySelectorAll('#chatbotMessages .user-bubble').length
  };
})()`;

const pause = ms => `new Promise(r => setTimeout(r, ${ms}))`;

async function openChat() {
  await site.evaluate(`(async () => {
    if (!document.getElementById('chatbotModal').classList.contains('open')) document.querySelector('.chatbot-fab').click();
    await ${pause(700)};
  })()`);
}

function assertNoticeShown(state) {
  assert.ok(state, 'chat privacy notice not found on the page');
  assert.ok(state.shown, 'the notice must be visible inside the window');
  assert.ok(state.onTop, 'no other element may cover the notice');
  assert.match(state.text, /Do not enter patient names, record numbers, or other identifiers/);
  assert.match(state.text, /AI service/);
  assert.match(state.text, /verify every dose/i);
  assert.equal(state.linkPath, '/privacy-policy.html');
  assert.ok(state.linkShown, 'the privacy policy link must be visible');
}

test('opening the chat shows the patient-identifier notice before the first message', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  const state = await site.evaluate(NOTICE_STATE);
  assertNoticeShown(state);
  assert.equal(state.userMessages, 0);
});

test('the notice stays after a question and after New chat', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  await site.evaluate(`(async () => {
    document.getElementById('chatbotInput').value = 'Furosemide dose?';
    document.getElementById('chatbotSendBtn').click();
    await ${pause(1500)};
  })()`);
  assertNoticeShown(await site.evaluate(NOTICE_STATE));
  await site.evaluate(`(async () => {
    document.querySelector('.chatbot-new-btn').click();
    await ${pause(300)};
  })()`);
  assertNoticeShown(await site.evaluate(NOTICE_STATE));
});

test('the page loads the Inter font from its own origin and requests nothing from another origin', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  const fontReady = await site.evaluate(`document.fonts.ready.then(() => document.fonts.check('400 16px Inter'))`);
  assert.equal(fontReady, true, 'the Inter font did not load');
  const fontFiles = site.requests.filter(url => /\/fonts\/inter\/[^/]+\.woff2$/.test(url));
  assert.ok(fontFiles.length > 0, 'no Inter font file was requested');
  const foreign = site.requests.filter(url => !url.startsWith(`${site.origin}/`) && !url.startsWith('data:'));
  assert.deepEqual(foreign, []);
});

test('every self-hosted Inter font file exists', () => {
  const css = fs.readFileSync(path.join(root, 'fonts/inter/inter.css'), 'utf8');
  const files = [...css.matchAll(/url\(([^)]+)\)/g)].map(m => m[1].replace(/['"]/g, ''));
  assert.ok(files.length >= 7);
  for (const file of new Set(files)) {
    assert.ok(fs.statSync(path.join(root, 'fonts/inter', file)).size > 1000, file);
  }
});

// The site used Inter at weights 300 to 900 from Google Fonts before self-hosting (style.css @import wght@300..900).
test('the page loads every Inter weight from 300 to 900 from its own files', async t => {
  if (skipReason) return t.skip(skipReason);
  const weights = [300, 400, 500, 600, 700, 800, 900];
  const loaded = await site.evaluate(`Promise.all(${JSON.stringify(weights)}.map(async w => {
    const faces = await document.fonts.load(w + ' 16px Inter', 'Dose mcg/kg/min');
    return { w, faces: faces.map(f => ({ weight: f.weight, status: f.status })), check: document.fonts.check(w + ' 16px Inter') };
  }))`);
  for (const { w, faces, check } of loaded) {
    assert.ok(faces.some(f => f.weight === String(w) && f.status === 'loaded'), `Inter ${w} did not load: ${JSON.stringify(faces)}`);
    assert.equal(check, true, `Inter ${w} is not ready`);
  }
});

// Loads the privacy policy in a frame of the site page and returns the text a reader sees.
async function readPolicyText() {
  return site.evaluate(`new Promise((resolve, reject) => {
    const frame = document.createElement('iframe');
    frame.style.cssText = 'position:fixed;left:0;top:0;width:1000px;height:800px;border:0';
    frame.onload = () => {
      const text = frame.contentDocument.body.innerText.replace(/\\s+/g, ' ');
      frame.remove();
      resolve(text);
    };
    frame.onerror = reject;
    frame.src = '/privacy-policy.html';
    document.body.appendChild(frame);
  })`);
}

// MDN (Web Speech API, "Speech recognition"): depending on the browser, the audio can go to a server-based recognition service.
// So when the chat offers dictation, the privacy policy must say that the audio can leave the device.
test('the privacy policy discloses voice dictation when the chat shows the dictation button', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  const mic = await site.evaluate(`(() => {
    const el = document.getElementById('chatbotMic');
    const box = el && el.getBoundingClientRect();
    return {
      api: Boolean(window.SpeechRecognition || window.webkitSpeechRecognition),
      shown: Boolean(el && !el.hidden && getComputedStyle(el).display !== 'none' && box.width > 0 && box.height > 0)
    };
  })()`);
  if (!mic.api) return t.skip('this Chrome has no Web Speech API, so the chat cannot offer dictation');
  assert.equal(mic.shown, true, 'Chrome has the Web Speech API, so the chat must show the dictation button');
  const policy = await readPolicyText();
  assert.match(policy, /speech recognition/i);
  assert.match(policy, /online speech service/i);
  assert.match(policy, /audio of your dictation/i);
});

// The policy must name every chat feature that sends text off the device (review finding F1 on PR 4).
// The oracle is the request that the browser makes: a tap on Listen sends the answer text to /api/tts.
test('the privacy policy discloses read aloud when a chat answer sends its text to the server', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  const before = site.requests.length;
  const listen = await site.evaluate(`(async () => {
    document.getElementById('chatbotInput').value = 'Furosemide dose?';
    document.getElementById('chatbotSendBtn').click();
    await ${pause(1500)};
    const buttons = [...document.querySelectorAll('#chatbotMessages .read-controls button')];
    const button = buttons[buttons.length - 1];
    if (!button) return false;
    button.click();
    await ${pause(800)};
    return true;
  })()`);
  assert.equal(listen, true, 'the chat answer must show a Listen button');
  const tts = site.requests.slice(before).filter(url => url === `${site.origin}/api/tts`);
  assert.ok(tts.length > 0, 'a tap on Listen must send the answer text to /api/tts');
  const beforeAuto = site.requests.length;
  await site.evaluate(`(async () => {
    const toggle = document.getElementById('chatReadToggle');
    toggle.click();
    document.getElementById('chatbotInput').value = 'Furosemide dose?';
    document.getElementById('chatbotSendBtn').click();
    await ${pause(2300)};
    toggle.click();
  })()`);
  const autoTts = site.requests.slice(beforeAuto).filter(url => url === `${site.origin}/api/tts`);
  assert.ok(autoTts.length > 0, 'with Read replies on, a new answer must go to /api/tts with no tap');
  const policy = await readPolicyText();
  assert.match(policy, /If you turn on "Read replies", your browser sends each new answer to our server in the same way, with no tap/);
  assert.match(policy, /Read aloud: Each chat answer has a "Listen" button/);
  assert.match(policy, /sends the answer text to our server/);
  assert.match(policy, /answer text for read aloud/);
});

// The website owner gave these contact values for section 4 on PR 4 (2026-12-14), and the effective date December 14, 2026.
test('the privacy policy shows the owner contact values and no placeholder text', async t => {
  if (skipReason) return t.skip(skipReason);
  await openChat();
  const policy = await readPolicyText();
  assert.match(policy, /Effective Date: December 14, 2026/);
  assert.match(policy, /Contact person: Joel Don Untalan/);
  assert.match(policy, /Email address: jdmuntalan@gmail\.com/);
  assert.match(policy, /Phone: 09167969913/);
  assert.doesNotMatch(policy, /to be added by the website owner/i);
  assert.doesNotMatch(policy, /Postal address/i);
});
