'use strict';
/* ============================================================
   Drug reference lookup (ICU Critical Care Drug Study Guide v2)
   - Answers basic medication inquiries from the guide before Jev or the AI model runs.
   - Reads reference/icu-drug-study-guide-v2.md once and caches the parsed sections.
   - Returns null for calculations, compatibility, and patient-specific questions,
     so those continue to the Jev gate and the AI model.
   ============================================================ */

const fs = require('fs');
const path = require('path');

// Only sources explicitly named within the returned section.
const GUIDE_TITLES = {
  "Davis's Drug Guide": "Davis’s Drug Guide for Nurses",
  "Critical Care Notes": "Critical Care Notes: Clinical Pocket Guide",
  "BRS Pharmacology": "BRS Pharmacology",
  "ABC of Antithrombotic Therapy": "ABC of Antithrombotic Therapy",
  "Handbook of Local Anesthesia": "Handbook of Local Anesthesia",
  "Rnotes": "Rnotes: Nurse’s Clinical Pocket Guide",
  "Notes in Neuroanaesthesia and Critical Care": "Notes in Neuroanaesthesia and Critical Care",
  "Oxford Handbook of Dialysis": "Oxford Handbook of Dialysis",
  "Lippincott's Fast Facts": "Lippincott’s Fast Facts for NCLEX-RN",
  "ICU Drug Study Review": "ICU Drug Study Review"
};
const GUIDE_PATH = path.join(__dirname, '..', 'reference', 'icu-drug-study-guide-v2.md');
const MAX_DRUGS_PER_REPLY = 2;
const FOOTER = 'Reference: ICU Critical Care Drug Study Guide v2. ' +
  'Verify against the prescriber order and institutional protocol.';

// Guide section id and the names a nurse may type for that medication.
// Sections 1.1 to 7.1 cover medications 1 to 19.
const DRUG_ENTRIES = [
  { section: '1.1', aliases: ['dopamine', 'intropin', 'revimine'] },
  { section: '1.2', aliases: ['dobutamine', 'dobutrex'] },
  { section: '1.3', aliases: ['norepinephrine', 'norepi', 'levophed', 'noradrenaline', 'noradrenalin'] },
  { section: '1.4', aliases: ['epinephrine', 'adrenaline', 'adrenalin', 'epipen'] },
  { section: '1.5', aliases: ['vasopressin', 'pitressin', 'argipressin'] },
  { section: '2.1', aliases: ['isosorbide dinitrate', 'isordil', 'dilatrate', 'isoket'] },
  { section: '2.2', aliases: ['nitroglycerin', 'nitroglycerine', 'nitrostat', 'nitro-bid', 'ntg'] },
  { section: '2.3', aliases: ['nicardipine', 'cardene'] },
  { section: '3.1', aliases: ['amiodarone', 'cordarone'] },
  { section: '3.2', aliases: ['esmolol', 'brevibloc'] },
  { section: '4.1', aliases: ['dexmedetomidine', 'precedex'] },
  { section: '4.2', aliases: ['fentanyl'] },
  { section: '5.1', aliases: ['heparin'] },
  { section: '5.2', aliases: ['streptokinase', 'streptase'] },
  { section: '6.1', aliases: ['magnesium sulfate', 'magnesium', 'mgso4', 'mgso₄'] },
  { section: '6.2', aliases: ['potassium', 'potassium chloride', 'kcl', 'k+'] },
  { section: '6.3', aliases: ['sodium replacement', 'hypertonic saline', 'hypertonic sodium', '3% nacl', 'na+'] },
  { section: '6.4', aliases: ['sodium bicarbonate', 'bicarbonate', 'nahco3', 'nahco₃'] },
  { section: '7.1', aliases: ['lidocaine', 'xylocaine', 'lidoderm'] }
];

// A question that matches any of these needs applied reasoning, so it is not a basic inquiry.
const NON_BASIC_PATTERN = new RegExp([
  'calculat',
  'how (many|much|long|fast)',
  '\\bdrips?\\b',
  '\\bgtt',
  '\\bdrops? per',
  '\\bml\\s*/\\s*h',
  'convert',
  'conversion',
  '\\bweigh',
  '\\d+(\\.\\d+)?\\s*kg\\b',
  '\\d+(\\.\\d+)?\\s*(mg|mcg|µg|units?|ml|meq|g|mmol)\\b',
  'patient',
  'compatib',
  'y-?site',
  'incompatib',
  '\\bmix',
  'co-?infus'
].join('|'), 'i');

const ALIAS_MATCHERS = DRUG_ENTRIES.map(entry => ({
  section: entry.section,
  pattern: new RegExp(
    '(?<![a-z0-9])(' + entry.aliases.map(escapeRegExp).join('|') + ')(?![a-z0-9])',
    'i'
  )
}));

let cachedSections = null;

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

// Splits the guide into one block per "### N.N" heading. Lines end at the next "##" or "###" heading.
function parseGuide(markdown) {
  const sections = new Map();
  let current = null;
  for (const line of markdown.split(/\r?\n/)) {
    const heading = line.match(/^(#{2,3}) /);
    if (heading) {
      const numbered = heading[1] === '###' && line.match(/^### (\d+\.\d+) /);
      current = numbered ? { lines: [line] } : null;
      if (numbered) sections.set(numbered[1], current);
      continue;
    }
    if (current) current.lines.push(line);
  }
  return sections;
}

function loadSections() {
  if (cachedSections) return cachedSections;
  try {
    cachedSections = parseGuide(fs.readFileSync(GUIDE_PATH, 'utf8'));
  } catch (err) {
    console.error('[drug-reference] guide not readable:', err.message);
    cachedSections = new Map();
  }
  return cachedSections;
}

// Converts the guide's inline LaTeX to plain text that the chat renderer shows as written.
function latexToText(markdown) {
  return markdown.replace(/\$([^$\n]+)\$/g, (_, math) => math
    .replace(/\\text\{([^}]*)\}/g, '$1')
    .replace(/_\{([^}]*)\}/g, '$1')
    .replace(/_(\w)/g, '$1')
    .replace(/\^\{?\+\}?/g, '⁺')
    .replace(/\^\{([^}]*)\}/g, '^$1')
    .replace(/\\%/g, '%')
    .replace(/\\times/g, '×')
    .replace(/\\(geq?|ge)\b/g, '≥')
    .replace(/\\(leq?|le)\b/g, '≤')
    .replace(/\\approx/g, '≈')
    .replace(/\\sim/g, '~')
    .replace(/\\pm/g, '±')
    .replace(/\\cdot/g, '·')
    .replace(/\\(rightarrow|to)\b/g, '→')
    .replace(/\\beta/g, 'β')
    .replace(/\\alpha/g, 'α')
    .replace(/\\mu/g, 'μ')
    .replace(/\\[,;]/g, ' ')
    .replace(/\\[a-zA-Z]+/g, '')
    .replace(/[{}]/g, '')
    .replace(/\s+/g, ' ')
    .trim());
}

function sectionText(section) {
  return latexToText(section.lines.join('\n').replace(/\n+-{3,}\s*$/, '').trim());
}

// Returns the guide entries named in the question, in the order the question names them.
function matchSections(question) {
  const hits = [];
  for (const matcher of ALIAS_MATCHERS) {
    const found = question.match(matcher.pattern);
    if (found) hits.push({ section: matcher.section, index: found.index });
  }
  return hits
    .sort((a, b) => a.index - b.index)
    .map(hit => hit.section);
}

// Returns the reference reply for a basic medication question, or null when the question must go on to Jev and the AI.
function answerBasicInquiry(question) {
  if (!question || NON_BASIC_PATTERN.test(question)) return null;
  const sectionIds = [...new Set(matchSections(question))];
  if (!sectionIds.length) return null;

  const sections = loadSections();
  const found = sectionIds.filter(id => sections.has(id));
  if (!found.length) return null;

  const shown = found.slice(0, MAX_DRUGS_PER_REPLY).map(id => {
    const text = sectionText(sections.get(id));
    const titles = Object.entries(GUIDE_TITLES)
      .filter(([short]) => text.toLowerCase().includes(short.toLowerCase()))
      .map(([, full]) => full);
    return text + '\n\n**References · Guide v2 §' + id + '**\n' +
      (titles.length ? titles.map(title => '- ' + title).join('\n') : 'No book named in this section.');
  });
  const lines = [shown.join('\n\n')];
  if (found.length > MAX_DRUGS_PER_REPLY) {
    lines.push('Ask about one medication at a time for the others.');
  }
  lines.push(FOOTER);
  return lines.join('\n\n');
}

module.exports = { answerBasicInquiry, latexToText, _internal: { parseGuide, matchSections, NON_BASIC_PATTERN } };
