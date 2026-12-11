'use strict';
const { loadDrugs } = require('../scripts/load-drugs.cjs');
const { SLUGS } = require('../scripts/build-seo.cjs');
const drugs = loadDrugs();
const warning = 'Arithmetic and reference only. Verify the prescription, preparation, units, and result independently before clinical use. Do not send patient identifiers.';

function searchReferences(query) {
  const terms = query.toLowerCase().trim().split(/\s+/);
  return { results: Object.entries(drugs).filter(([key, d]) => {
    const text = `${key} ${d.name} ${d.generic} ${d.categoryLabel} ${SLUGS[key]}`.toLowerCase();
    return terms.every(term => text.includes(term));
  }).slice(0, 26).map(([id, d]) => ({ id, title: d.name, url: `https://icudrip.com/drugs/${SLUGS[id]}/` })) };
}

function fetchReference(id) {
  if (!Object.hasOwn(drugs, id)) throw new Error('Unknown reference ID. Use search first.');
  const d = drugs[id];
  return { id, title: d.name, url: `https://icudrip.com/drugs/${SLUGS[id]}/`,
    text: `${d.name} (${d.generic}). Category: ${d.categoryLabel}. Calculator dose unit: ${d.doseUnit}.`,
    calculator_url: `https://icudrip.com/?drug=${encodeURIComponent(id)}`,
    sources_url: 'https://icudrip.com/about/', warning };
}

function calculateInfusion({ dose, doseUnit, concentration, concentrationUnit, weightKg }) {
  for (const value of [dose, concentration]) if (!Number.isFinite(value) || value <= 0) throw new Error('Dose and concentration must be finite positive numbers.');
  const match = /^(mcg|mg|units)(\/kg)?\/(min|hr)$/.exec(doseUnit);
  if (!match || concentrationUnit !== `${match[1]}/mL`) throw new Error('Dose and concentration must use matching mass or activity units.');
  if (match[2] && (!Number.isFinite(weightKg) || weightKg <= 0)) throw new Error('Weight in kg is required for weight-based arithmetic.');
  if (!match[2] && weightKg !== undefined) throw new Error('Weight must be omitted for a non-weight-based dose.');
  const weight = match[2] ? weightKg : 1;
  const minutes = match[3] === 'min' ? 60 : 1;
  const rate = dose * weight * minutes / concentration;
  if (!Number.isFinite(rate) || rate <= 0) throw new Error('Result is outside the supported numeric range.');
  return { rate, unit: 'mL/hr', inputs: { dose, doseUnit, concentration, concentrationUnit, ...(match[2] ? { weightKg } : {}) },
    formula: `dose × ${weight} × ${minutes} ÷ concentration`,
    scope: 'Arithmetic for an already prescribed dose and confirmed final concentration. Does not select or validate a drug dose.',
    url: 'https://icudrip.com/', warning };
}
module.exports = { searchReferences, fetchReference, calculateInfusion };
