// Text rules shared by the data generator and the parity fixtures.
'use strict';

// The app shows volumes in mL, never cc, and uses a plain "-" for the website's
// en dash and em dash. A unit that says the same unit twice in mL ("cc/hr (mL/hr)")
// shows once. The app names a drug by its generic name only: "Naloxone (Narcan)" shows
// as "Naloxone" (Android 0.1 review finding F7). These are the only changes the app makes to
// website text.
function toAppText(s) {
  return String(s)
    .replace(/Naloxone \(Narcan\)/g, 'Naloxone')
    .replace(/mL \(cc\)/g, 'mL')
    .replace(/(\d)\s*cc\b/g, '$1 mL')
    .replace(/\bcc\b/g, 'mL')
    .replace(/(\d)\s*ml\b/g, '$1 mL')
    .replace(/\bml\b/g, 'mL')
    .replace(/mL\/hr \(mL\/hr\)/g, 'mL/hr')
    .replace(/[–—]/g, '-');
}

// Symbols that the parity comparison ignores on both sides: emoji, dingbats, and
// their joiners. The app may show or leave out these icons.
const SYMBOLS = /[\u2139\u{1F000}-\u{1FAFF}\u{2600}-\u{27BF}\u{2B00}-\u{2BFF}\uFE0F\u200D]/gu;

function normalizeLine(s) {
  return toAppText(s).replace(SYMBOLS, '').replace(/\s+/g, ' ').trim();
}

// Text lines of an HTML fragment, in reading order. Inline tags join their text;
// every other tag starts a new line. Inputs have no text. Lines without a letter
// or a digit (icons, a lone "-") are dropped.
function htmlLines(html) {
  const inline = /^(strong|em|b|i|u|sub|sup|small|code|a|abbr|mark)$/i;
  const text = String(html)
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<(script|style)\b[\s\S]*?<\/\1>/gi, '')
    .replace(/<\/?([a-zA-Z0-9]+)\b[^>]*>/g, (all, tag) => (inline.test(tag) ? '' : '\n'))
    .replace(/&nbsp;/g, ' ').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
  return text.split('\n').map(normalizeLine).filter(l => /[\p{L}\p{N}]/u.test(l));
}

module.exports = { toAppText, normalizeLine, htmlLines };
