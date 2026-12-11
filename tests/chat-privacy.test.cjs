const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.join(__dirname, '..');
const read = file => fs.readFileSync(path.join(root, file), 'utf8');
const indexHtml = read('index.html');

function chatModalHtml() {
  const start = indexHtml.indexOf('<div class="chatbot-modal" id="chatbotModal">');
  const end = indexHtml.indexOf('<script', start);
  assert.ok(start !== -1 && end !== -1, 'chat modal not found');
  return indexHtml.slice(start, end);
}

function noticeHtml() {
  const modal = chatModalHtml();
  const match = modal.match(/<div[^>]*id="chatbotPrivacyNotice"[^>]*>([\s\S]*?)<\/div>/);
  assert.ok(match, 'chat privacy notice not found in the chat modal');
  return { tag: match[0], inner: match[1], index: modal.indexOf(match[0]), modal };
}

const text = html => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();

test('chat notice tells users not to enter patient identifiers', () => {
  const words = text(noticeHtml().inner);
  assert.match(words, /Do not enter patient names, record numbers, or other identifiers/);
});

test('chat notice says answers come from an AI service and must be verified', () => {
  const words = text(noticeHtml().inner);
  assert.match(words, /AI service/);
  assert.match(words, /AI can make mistakes/);
  assert.match(words, /verify every dose/i);
});

test('chat notice links to the privacy policy', () => {
  assert.match(noticeHtml().inner, /href="\/privacy-policy\.html"/);
});

test('chat notice shows before the first message, next to the input', () => {
  const { tag, index, modal } = noticeHtml();
  assert.doesNotMatch(tag, /\bhidden\b|display:\s*none/);
  const messages = modal.indexOf('id="chatbotMessages"');
  const inputBar = modal.indexOf('<div class="chatbot-input-bar"');
  assert.ok(messages !== -1 && inputBar !== -1);
  // Outside the message list, so it is there before the first message and a new chat does not remove it.
  assert.ok(index > inputBar, 'notice must follow the input bar');
  const between = text(modal.slice(inputBar, index).replace(/<svg[\s\S]*?<\/svg>/g, ''));
  assert.equal(between, '', 'nothing may sit between the input bar and the notice');
});

test('the site loads no font from Google Fonts', () => {
  for (const file of ['index.html', 'style.css', 'fonts/inter/inter.css']) {
    const code = read(file).replace(/\/\*[\s\S]*?\*\//g, '').replace(/<!--[\s\S]*?-->/g, '');
    assert.doesNotMatch(code, /fonts\.googleapis\.com|fonts\.gstatic\.com/, file);
  }
  assert.match(indexHtml, /<link rel="stylesheet" href="fonts\/inter\/inter\.css[^"]*">/);
});

test('every self-hosted Inter font file exists', () => {
  const css = read('fonts/inter/inter.css');
  const files = [...css.matchAll(/url\(([^)]+)\)/g)].map(m => m[1].replace(/['"]/g, ''));
  assert.ok(files.length >= 7);
  for (const file of new Set(files)) {
    assert.ok(fs.statSync(path.join(root, 'fonts/inter', file)).size > 1000, file);
  }
  for (const weight of [300, 400, 500, 600, 700, 800, 900]) {
    assert.match(css, new RegExp(`font-weight: ${weight};`));
  }
});
