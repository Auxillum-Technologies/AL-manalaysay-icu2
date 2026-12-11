const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..');
const { loadDrugs, loadDoseToRate } = require('../scripts/load-drugs.cjs');
const { SLUGS } = require('../scripts/build-seo.cjs');

const read = rel => fs.readFileSync(path.join(ROOT, rel), 'utf8');
const drugs = loadDrugs(ROOT);

test('every drug has a slug and a generated page', () => {
  for (const key of Object.keys(drugs)) {
    assert.ok(SLUGS[key], `missing slug for ${key}`);
    const html = read(`drugs/${SLUGS[key]}/index.html`);
    assert.match(html, new RegExp(`<link rel="canonical" href="https://icudrip.com/drugs/${SLUGS[key]}/">`));
    assert.match(html, new RegExp(`href="/\\?drug=${key}"`));
  }
});

test('generated pages are up to date with app.js', () => {
  // A stale page means someone changed DRUGS without running the build.
  for (const [key, drug] of Object.entries(drugs)) {
    const html = read(`drugs/${SLUGS[key]}/index.html`);
    assert.ok(html.includes(drug.formulation.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')),
      `${key} page does not show its current formulation; run node scripts/build-seo.cjs`);
  }
});

test('worked example uses the calculator formula', () => {
  const doseToRate = loadDoseToRate(ROOT);
  const ne = drugs.levophed;
  const row = ne.concentrations['50cc'][0];
  assert.equal(doseToRate(ne, 0.3, 70, row).rate, 15.75);
  assert.match(read('drugs/norepinephrine/index.html'), /0\.3 mcg\/kg\/min for a 70 kg patient, using 4 mg in 50 mL \(80 mcg\/mL\), runs at 15\.75 mL\/hr/);
});

test('drug pages carry valid JSON-LD', () => {
  const html = read('drugs/norepinephrine/index.html');
  const json = html.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)[1];
  const data = JSON.parse(json);
  const page = data['@graph'].find(n => n['@type'] === 'MedicalWebPage');
  assert.equal(page.about['@type'], 'Drug');
  assert.equal(page.about.nonProprietaryName, 'Norepinephrine Bitartrate');
});

test('sitemap lists every drug page and llms.txt links them', () => {
  const sitemap = read('sitemap.xml');
  const llms = read('llms.txt');
  for (const slug of Object.values(SLUGS)) {
    assert.ok(sitemap.includes(`<loc>https://icudrip.com/drugs/${slug}/</loc>`), `sitemap missing ${slug}`);
    assert.ok(llms.includes(`(https://icudrip.com/drugs/${slug}/)`), `llms.txt missing ${slug}`);
  }
});

test('home page has no unverified rating claim', () => {
  const html = read('index.html');
  assert.doesNotMatch(html, /AggregateRating/);
  assert.doesNotMatch(html, /148 Bedside/);
  assert.match(html, /href="\/drugs\/"/);
});
