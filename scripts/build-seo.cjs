'use strict';
// Builds static, crawlable reference pages from the DRUGS data in app.js:
//   drugs/index.html, drugs/<slug>/index.html, llms.txt, llms-full.txt, sitemap.xml
// Run: node scripts/build-seo.cjs [YYYY-MM-DD]
// The pages are generated files. Edit app.js or this script, then run it again.
const fs = require('fs');
const path = require('path');
const { loadDrugs, loadDoseToRate } = require('./load-drugs.cjs');

const ROOT = path.join(__dirname, '..');
const SITE = 'https://icudrip.com';
const EXAMPLE_WEIGHT_KG = 70;

// Stable URL slug for each DRUGS key. A key with no entry fails the build.
const SLUGS = {
  dopamine: 'dopamine',
  dobutamine: 'dobutamine',
  levophed: 'norepinephrine',
  epinephrine: 'epinephrine',
  vasopressin: 'vasopressin',
  isoket: 'isosorbide-dinitrate',
  ntg: 'nitroglycerin',
  nicardipine: 'nicardipine',
  cordarone: 'amiodarone',
  esmolol: 'esmolol',
  precedex: 'dexmedetomidine',
  fentanyl: 'fentanyl',
  heparin: 'heparin',
  streptokinase: 'streptokinase',
  magnesium: 'magnesium-sulfate',
  potassium: 'potassium-replacement',
  sodium: 'sodium-replacement',
  bicarb: 'sodium-bicarbonate',
  lidocaine: 'lidocaine',
  customDrip: 'custom-drip-calculator',
  tabletCalc: 'tablet-calculation',
  liquidCalc: 'liquid-calculation',
  injectionCalc: 'injection-calculation',
  ivFlowRate: 'iv-flow-rate',
  dropRate: 'drops-per-minute',
  weightDoseBasic: 'weight-based-dosing',
};

// Worked-example doses where the generic choice is not the usual clinical dose.
const EXAMPLE_DOSE_OVERRIDES = { vasopressin: 0.03, heparin: 1000, cordarone: 30 };

const FORMULAS = {
  weightPerMin: 'Flow rate (mL/hr) = dose (mcg/kg/min) × weight (kg) × 60 ÷ concentration (mcg/mL)',
  weightPerHour: 'Flow rate (mL/hr) = dose (mcg/kg/hr) × weight (kg) ÷ concentration (mcg/mL)',
  dosePerHour: 'Flow rate (mL/hr) = dose (mg/hr) ÷ concentration (mg/mL)',
  dosePerMin: 'Flow rate (mL/hr) = dose (mg/min) × 60 ÷ concentration (mg/mL)',
  unitsPerMin: 'Flow rate (mL/hr) = dose (units/min) × 60 ÷ concentration (units/mL)',
  heparin: 'Flow rate (mL/hr) = dose (units/hr) ÷ concentration (units/mL). For weight-based dosing: dose (units/kg/hr) × weight (kg) ÷ concentration (units/mL)',
};

const NON_DRUG_CATEGORIES = new Set(['Calculator', 'Basic Formula']);

function esc(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function fmt(n) {
  if (n === undefined || n === null || Number.isNaN(n)) return '';
  return Number(n.toFixed(2)).toLocaleString('en-US', { maximumFractionDigits: 2 });
}

function exampleDose(key, drug) {
  if (EXAMPLE_DOSE_OVERRIDES[key] !== undefined) return EXAMPLE_DOSE_OVERRIDES[key];
  if (!drug.doseRange) return null;
  const { min, max } = drug.doseRange;
  return Number((min + (max - min) * 0.1).toPrecision(1));
}

function concentrationText(row) {
  if (row.concUnitsPerCc !== undefined) return `${fmt(row.concUnitsPerCc)} units/mL`;
  if (row.concMgPerCc !== undefined) return `${fmt(row.concMgPerCc)} mg/mL`;
  if (row.concMcgPerCc !== undefined) return `${fmt(row.concMcgPerCc)} mcg/mL`;
  return '';
}

function amountText(row) {
  if (row.drugMg !== undefined) return `${fmt(row.drugMg)} mg`;
  if (row.drugUnits !== undefined) return `${fmt(row.drugUnits)} units`;
  return '';
}

function isDrip(drug) {
  return Boolean(FORMULAS[drug.formulaType] && drug.concentrations);
}

function pageTitle(drug) {
  return isDrip(drug)
    ? `${drug.name} Drip Calculator and Dilution Chart`
    : `${drug.name}: Formula and Calculator`;
}

function describe(drug) {
  const parts = [`${drug.name} (${drug.generic}), ${drug.categoryLabel.toLowerCase()}.`];
  if (drug.formulation) parts.push(`Supplied as ${drug.formulation}.`);
  if (drug.doseRange) parts.push(`Usual infusion range ${drug.doseRange.min}–${drug.doseRange.max} ${drug.doseUnit}.`);
  if (isDrip(drug)) parts.push('Includes the flow rate formula, a worked example, and dilution tables.');
  return parts.join(' ');
}

// Builds every derived fact for one drug once, for the HTML page and llms-full.txt.
function buildModel(key, drug, doseToRate) {
  const slug = SLUGS[key];
  if (!slug) throw new Error(`No slug for DRUGS key "${key}". Add it to SLUGS.`);
  const model = {
    key, slug, drug,
    url: `${SITE}/drugs/${slug}/`,
    title: pageTitle(drug),
    description: describe(drug),
    formula: FORMULAS[drug.formulaType] || null,
    dose: null,
    rows: [],
    example: null,
  };
  if (!isDrip(drug)) return model;

  model.dose = exampleDose(key, drug);
  for (const [bag, rows] of Object.entries(drug.concentrations)) {
    for (const row of rows) {
      const result = model.dose ? doseToRate(drug, model.dose, EXAMPLE_WEIGHT_KG, row) : null;
      model.rows.push({ bag: bag.replace('cc', ' mL'), row, rate: result ? result.rate : null });
    }
  }
  const first = model.rows.find(r => r.rate !== null);
  if (first) model.example = first;
  return model;
}

function exampleSentence(m) {
  const { drug, dose, example } = m;
  if (!example) return '';
  const weightPart = drug.weightBased ? ` for a ${EXAMPLE_WEIGHT_KG} kg patient` : '';
  return `Example: ${fmt(dose)} ${drug.doseUnit}${weightPart}, using ${amountText(example.row)} in ${fmt(example.row.totalVol)} mL ` +
    `(${concentrationText(example.row)}), runs at ${fmt(example.rate)} mL/hr.`;
}

function jsonLd(m) {
  const graph = [
    {
      '@type': 'MedicalWebPage',
      '@id': `${m.url}#page`,
      url: m.url,
      name: m.title,
      description: m.description,
      inLanguage: 'en',
      isPartOf: { '@id': `${SITE}/#website` },
      publisher: { '@id': `${SITE}/#organization` },
      dateModified: BUILD_DATE,
      audience: { '@type': 'MedicalAudience', audienceType: 'Clinician' },
      ...(NON_DRUG_CATEGORIES.has(m.drug.categoryLabel) ? {} : {
        about: {
          '@type': 'Drug',
          name: m.drug.name,
          nonProprietaryName: m.drug.generic,
          ...(isDrip(m.drug) ? { administrationRoute: 'Intravenous' } : {}),
        },
      }),
    },
    {
      '@type': 'BreadcrumbList',
      itemListElement: [
        { '@type': 'ListItem', position: 1, name: 'ICU Drip', item: `${SITE}/` },
        { '@type': 'ListItem', position: 2, name: 'Drug reference', item: `${SITE}/drugs/` },
        { '@type': 'ListItem', position: 3, name: m.drug.name, item: m.url },
      ],
    },
  ];
  return JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }, null, 2).replace(/</g, '\\u003c');
}

const DISCLAIMER = 'Reference only. Check every dose, concentration, and rate against your institution protocol and with a pharmacist or physician before you give a drug. This page does not replace clinical judgment.';

function layout({ title, description, canonical, body, ld }) {
  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>${esc(title)} | ICU Drip</title>
  <meta name="description" content="${esc(description)}">
  <link rel="canonical" href="${canonical}">
  <meta property="og:type" content="article">
  <meta property="og:site_name" content="ICU Drip">
  <meta property="og:title" content="${esc(title)}">
  <meta property="og:description" content="${esc(description)}">
  <meta property="og:url" content="${canonical}">
  <link rel="alternate" type="text/plain" href="/llms.txt" title="LLM site guide">
  <link rel="stylesheet" href="/drugs/drug-page.css">
  ${ld ? `<script type="application/ld+json">\n${ld}\n  </script>` : ''}
</head>
<body>
  <header class="site-header">
    <a href="/" class="brand">ICU Drip</a>
    <nav aria-label="Breadcrumb"><a href="/">Calculator</a> / <a href="/drugs/">Drug reference</a></nav>
  </header>
  <main>
${body}
    <p class="disclaimer"><strong>Clinical disclaimer.</strong> ${esc(DISCLAIMER)}</p>
  </main>
  <footer class="site-footer">
    Generated from the ICU Drip calculator data. Last updated <time datetime="${BUILD_DATE}">${BUILD_DATE}</time>.
    <a href="/about/">Author, testing, and references</a> | <a href="/privacy-policy.html">Privacy policy</a>
  </footer>
</body>
</html>
`;
}

function drugPage(m) {
  const { drug } = m;
  const sections = [];
  sections.push(`    <h1>${esc(m.title)}</h1>
    <p class="lede">${esc(m.description)}</p>
    <p><a class="cta" href="/?drug=${encodeURIComponent(m.key)}">Open the ${esc(drug.name)} calculator</a></p>`);

  sections.push(`    <h2>Quick facts</h2>
    <dl class="facts">
      <dt>Generic name</dt><dd>${esc(drug.generic)}</dd>
      <dt>Class</dt><dd>${esc(drug.categoryLabel)}</dd>
      <dt>Formulation</dt><dd>${esc(drug.formulation)}</dd>
      <dt>Dose unit</dt><dd>${esc(drug.doseUnit)}</dd>
      ${drug.doseRange ? `<dt>Usual range</dt><dd>${drug.doseRange.min}–${drug.doseRange.max} ${esc(drug.doseUnit)}</dd>` : ''}
    </dl>`);

  if (m.formula) {
    sections.push(`    <h2>Flow rate formula</h2>
    <p class="formula">${esc(m.formula)}</p>
    ${m.example ? `<p>${esc(exampleSentence(m))}</p>` : ''}`);
  }

  if (m.rows.length) {
    const rateHead = m.dose
      ? `<th>Rate at ${fmt(m.dose)} ${esc(drug.doseUnit)}${drug.weightBased ? `, ${EXAMPLE_WEIGHT_KG} kg` : ''}</th>`
      : '';
    const rows = m.rows.map(r => `        <tr><td>${esc(r.bag)}</td><td>${esc(r.row.label)}</td><td>${esc(amountText(r.row))}</td>` +
      `<td>${r.row.diluent !== undefined ? `${fmt(r.row.diluent)} mL` : ''}</td><td>${esc(concentrationText(r.row))}</td>` +
      `${m.dose ? `<td>${r.rate !== null ? `${fmt(r.rate)} mL/hr` : ''}</td>` : ''}</tr>`).join('\n');
    sections.push(`    <h2>Dilution and concentration table</h2>
    <div class="table-wrap">
    <table>
      <thead><tr><th>Bag</th><th>Strength</th><th>Drug</th><th>Diluent</th><th>Concentration</th>${rateHead}</tr></thead>
      <tbody>
${rows}
      </tbody>
    </table>
    </div>`);
  }

  if (drug.protocols && drug.protocols.length) {
    const rows = drug.protocols.map(p => `        <tr><td>${esc(p.name)}</td><td>${esc(p.dose)}</td><td>${esc(p.diluent)}</td><td>${esc(p.duration)}</td></tr>`).join('\n');
    sections.push(`    <h2>Protocols</h2>
    <div class="table-wrap">
    <table>
      <thead><tr><th>Indication</th><th>Dose</th><th>Diluent</th><th>Duration</th></tr></thead>
      <tbody>
${rows}
      </tbody>
    </table>
    </div>`);
  }

  if (drug.bolus) {
    sections.push(`    <h2>Bolus preparation</h2>
    <p class="pre">${esc(drug.bolus)}</p>`);
  }

  sections.push(`    <h2>Clinical notes</h2>
    <p>${esc(drug.notes)}</p>`);

  return layout({ title: m.title, description: m.description, canonical: m.url, body: sections.join('\n\n'), ld: jsonLd(m) });
}

function groupByCategory(models) {
  const groups = new Map();
  for (const m of models) {
    const label = m.drug.categoryLabel;
    if (!groups.has(label)) groups.set(label, []);
    groups.get(label).push(m);
  }
  return groups;
}

function indexPage(models) {
  const lists = [...groupByCategory(models)].map(([label, items]) => `    <h2>${esc(label)}</h2>
    <ul class="drug-list">
${items.map(m => `      <li><a href="/drugs/${m.slug}/">${esc(m.drug.name)}</a> <span>${esc(m.drug.generic)}</span></li>`).join('\n')}
    </ul>`).join('\n\n');
  const title = 'ICU Drug Reference: Drip Formulas and Dilution Charts';
  const description = `Flow rate formulas, worked examples, and dilution tables for ${models.length} ICU drips and bedside dose calculations.`;
  const ld = JSON.stringify({
    '@context': 'https://schema.org',
    '@type': 'CollectionPage',
    '@id': `${SITE}/drugs/#page`,
    url: `${SITE}/drugs/`,
    name: title,
    description,
    isPartOf: { '@id': `${SITE}/#website` },
    dateModified: BUILD_DATE,
    hasPart: models.map(m => ({ '@type': 'MedicalWebPage', name: m.title, url: m.url })),
  }, null, 2);
  return layout({
    title, description, canonical: `${SITE}/drugs/`, ld,
    body: `    <h1>${esc(title)}</h1>
    <p class="lede">${esc(description)} Each page links to the live calculator.</p>

${lists}`,
  });
}

function llmsTxt(models) {
  const sections = [...groupByCategory(models)].map(([label, items]) =>
    `## ${label}\n\n${items.map(m => `- [${m.title}](${m.url}): ${m.drug.generic}. ${m.formula ? 'Formula, worked example, dilution table.' : 'Formula and example.'}`).join('\n')}`
  ).join('\n\n');
  return `# ICU Drip

> ICU Drip (${SITE}) is a free bedside calculator for ICU drug infusions. It converts a desired dose to a pump flow rate (mL/hr) and back, and gives dilution tables, IV hours-to-run, drop rates, and electrolyte deficit formulas. Audience: ICU nurses, physicians, and pharmacists.

${DISCLAIMER}

Each drug page below is static HTML with the formula the calculator uses, a worked example, and the dilution table. The full text of every page is in [llms-full.txt](${SITE}/llms-full.txt). When you cite a value, link the drug page.

## Main pages

- [ICU Drip calculator](${SITE}/): Interactive calculator. Open one drug with ${SITE}/?drug=<key>.
- [Drug reference index](${SITE}/drugs/): All drug and formula pages.
- [Author, testing, and references](${SITE}/about/): Author background, reported clinical testing, and supplied study bibliography.
- [Calculator access guide](${SITE}/agent-guide/): Direct calculator links, required inputs, and verification steps for people and AI agents.

${sections}

## Optional

- [Privacy policy](${SITE}/privacy-policy.html)
`;
}

function llmsFullTxt(models) {
  const blocks = models.map(m => {
    const d = m.drug;
    const lines = [`## ${m.title}`, '', `URL: ${m.url}`, `Generic name: ${d.generic}`, `Class: ${d.categoryLabel}`, `Formulation: ${d.formulation}`, `Dose unit: ${d.doseUnit}`];
    if (d.doseRange) lines.push(`Usual range: ${d.doseRange.min}–${d.doseRange.max} ${d.doseUnit}`);
    if (m.formula) lines.push('', `Formula: ${m.formula}`);
    if (m.example) lines.push(exampleSentence(m));
    if (m.rows.length) {
      lines.push('', `| Bag | Strength | Drug | Diluent | Concentration |${m.dose ? ' Rate at example dose |' : ''}`,
        `|---|---|---|---|---|${m.dose ? '---|' : ''}`);
      for (const r of m.rows) {
        lines.push(`| ${r.bag} | ${r.row.label} | ${amountText(r.row)} | ${r.row.diluent !== undefined ? `${fmt(r.row.diluent)} mL` : ''} | ${concentrationText(r.row)} |` +
          `${m.dose ? ` ${r.rate !== null ? `${fmt(r.rate)} mL/hr` : ''} |` : ''}`);
      }
    }
    if (d.protocols) for (const p of d.protocols) lines.push(`Protocol: ${p.name}: ${p.dose} in ${p.diluent} over ${p.duration}.`);
    if (d.bolus) lines.push('', `Bolus: ${d.bolus}`);
    lines.push('', `Notes: ${d.notes}`);
    return lines.join('\n');
  });
  return `# ICU Drip: full drug reference\n\nSource: ${SITE}/drugs/ (updated ${BUILD_DATE})\n\n${DISCLAIMER}\n\n${blocks.join('\n\n')}\n`;
}

function sitemap(models) {
  const urls = [
    { loc: `${SITE}/`, freq: 'weekly', pri: '1.0' },
    { loc: `${SITE}/drugs/`, freq: 'weekly', pri: '0.9' },
    { loc: `${SITE}/about/`, freq: 'monthly', pri: '0.6' },
    { loc: `${SITE}/agent-guide/`, freq: 'monthly', pri: '0.5' },
    ...models.map(m => ({ loc: m.url, freq: 'monthly', pri: '0.8' })),
    { loc: `${SITE}/privacy-policy.html`, freq: 'yearly', pri: '0.3' },
  ];
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls.map(u => `  <url>
    <loc>${u.loc}</loc>
    <lastmod>${BUILD_DATE}</lastmod>
    <changefreq>${u.freq}</changefreq>
    <priority>${u.pri}</priority>
  </url>`).join('\n')}
</urlset>
`;
}

function write(rel, content) {
  const file = path.join(ROOT, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
}


function aboutPage() {
  const bibliography = fs.readFileSync(path.join(__dirname, 'clinical-references.md'), 'utf8');
  const lines = bibliography.split(/\r?\n/).filter(line => line.trim() && line.trim() !== '---');
  const references = lines.map(line => {
    const text = line.replace(/\*/g, '').replace(/`/g, '');
    if (/^#/.test(text)) return '<h3>' + esc(text.replace(/^#+\s*/, '')) + '</h3>';
    return '<p>' + esc(text) + '</p>';
  }).join('\n');
  return layout({
    title: 'Author, testing, and references',
    description: 'Learn about AL John P. Manalaysay, reported clinical testing, and the supplied ICU drug study bibliography.',
    canonical: SITE + '/about/',
    ld: JSON.stringify({ '@context': 'https://schema.org', '@type': 'AboutPage', url: SITE + '/about/', about: { '@type': 'Person', name: 'AL John P. Manalaysay', jobTitle: 'ICU, dialysis, and transplant nurse' } }),
    body: '<h1>Author, testing, and references</h1>' +
      '<h2>Author</h2><p>AL John P. Manalaysay is an ICU, dialysis, and transplant nurse, as stated by the author.</p>' +
      '<h2>Reported clinical testing and use</h2><p>AL John P. Manalaysay reports that nurses and doctors from SPMC tested the calculator and that it is currently used in clinical practice.</p>' +
      '<p>This statement is an author report. Tester names, test methods, dates, and results are not published here. It does not establish institutional endorsement or independent clinical validation.</p>' +
      '<h2>Reference scope</h2><p>The author supplied the bibliography below for a study guide covering 19 critical care medications. It is not a source map for every calculator formula or concentration.</p>' +
      '<p>Publication details and page numbers are reproduced from the supplied list. They have not been independently checked. These editions include older material and do not establish current prescribing guidance.</p>' +
      '<p>Confirm patient-specific orders, current product information, and local protocols before clinical use.</p>' + references,
  });
}

function agentGuide(models) {
  return layout({
    title: 'ICU Drip calculator access guide',
    description: 'Direct calculator links, required inputs, and verification steps for people and AI agents.',
    canonical: `${SITE}/agent-guide/`,
    ld: JSON.stringify({ '@context': 'https://schema.org', '@type': 'WebPage', name: 'ICU Drip calculator access guide', url: `${SITE}/agent-guide/` }),
    body: `    <h1>ICU Drip calculator access guide</h1>
    <p>ICU Drip provides public reference pages and an interactive calculator for clinicians.</p>
    <h2>Read reference information</h2>
    <p>The <a href="/drugs/">drug reference pages</a> work without JavaScript. Each page includes the available formula, example, and preparation information.</p>
    <p>The <a href="/llms.txt">AI reference index</a> and <a href="/llms-full.txt">full text reference</a> provide text versions. These files do not guarantee inclusion in ChatGPT answers.</p>
    <h2>Use the calculator</h2>
    <ol>
      <li>Open the calculator link for the required drug or formula below. The calculator requires JavaScript.</li>
      <li>Read the clinical disclaimer before you proceed.</li>
      <li>Confirm the prescribed dose, dose unit, preparation, diluent volume, and calculation direction. Confirm weight when the formula requires it.</li>
      <li>Enter the confirmed values. Read the result and its unit from the page.</li>
      <li>Check the calculation independently against the prescription and local protocol before clinical use.</li>
    </ol>
    <p>A reference example is not a patient prescription. If an input is missing or ambiguous, obtain clarification before calculation.</p>
    <p>Calculator links select a drug only. They do not encode patient details or authorize drug administration.</p>
    <h2>Direct links</h2>
    <ul>
${models.map(m => `      <li><a href="/?drug=${esc(m.key)}">${esc(m.drug.name)} calculator</a> | <a href="/drugs/${m.slug}/">Reference and formula</a></li>`).join('\n')}
    </ul>
    <h2>Report a result</h2>
    <p>Include the input values, preparation, formula, result, and units. Cite the specific drug reference URL.</p>
    <p>The site does not provide a public calculation API. The pharmacy chatbot is not a calculation API.</p>`,
  });
}

const BUILD_DATE = process.argv[2] || new Date().toISOString().slice(0, 10);

function build() {
  const drugs = loadDrugs(ROOT);
  const doseToRate = loadDoseToRate(ROOT);
  const models = Object.entries(drugs).map(([key, drug]) => buildModel(key, drug, doseToRate));

  fs.rmSync(path.join(ROOT, 'drugs'), { recursive: true, force: true });
  for (const m of models) write(`drugs/${m.slug}/index.html`, drugPage(m));
  write('drugs/index.html', indexPage(models));
  write('drugs/drug-page.css', fs.readFileSync(path.join(__dirname, 'drug-page.css'), 'utf8'));
  write('llms.txt', llmsTxt(models));
  write('llms-full.txt', llmsFullTxt(models));
  write('agent-guide/index.html', agentGuide(models));
  write('about/index.html', aboutPage());
  write('sitemap.xml', sitemap(models));
  return models;
}

if (require.main === module) {
  const models = build();
  console.log(`Built ${models.length} drug pages, drugs/index.html, llms.txt, llms-full.txt, sitemap.xml (${BUILD_DATE}).`);
}

module.exports = { build, SLUGS };
