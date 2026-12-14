/* ============================================================
   AI Critical Care Pharmacy Assistant (Chatbot Engine)
   Knowledge Base sourced from:
   - Comprehensive Critical Care Pharmacy Data
   - Vasopressin ICU Computation & Dosing Reference Guide
   - Bedside ICU Pharmacotherapy Protocol Database
   ============================================================ */

// These are scoped book checks, not blanket endorsements of dosing or protocols.
const BOOK_CLASSES = {
  heparin: 'anticoagulant', dopamine: 'adrenergic vasopressor',
  dobutamine: 'adrenergic inotrope', epinephrine: 'adrenergic vasopressor',
  isoket: 'nitrate vasodilator', nicardipine: 'calcium channel blocker',
  cordarone: 'class III antiarrhythmic', esmolol: 'beta blocker',
  midazolam: 'benzodiazepine', milrinone: 'inotrope',
  nitroprusside: 'vasodilator', labetalol: 'beta blocker', furosemide: 'diuretic'
};

const PRODUCT_LABELS = {
  "heparin": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=a3041c04-0ea8-4d36-81ce-c5091c906316",
  "dopamine": "https://www.dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?audience=consumer&setid=1f306ad2-3606-4525-5a8a-ce78f426c1a2",
  "dobutamine": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=dc537761-d5f4-488d-24ab-b2bcd2b17b7a",
  "norepinephrine": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=4b054c27-ed64-40e2-8eba-b7f2ec780a82",
  "epinephrine": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=614b10a6-7c9f-452e-b1af-f06321058fbb",
  "vasopressin": "https://www.dailymed.nlm.nih.gov/dailymed/fda/fdaDrugXsl.cfm?setid=971f9b1c-6094-4f80-920b-cb5d7e62950a&type=display",
  "isoket": "https://www.medicines.org.uk/emc/medicine/35032/spc",
  "ntg": "https://www.dailymed.nlm.nih.gov/dailymed/fda/fdaDrugXsl.cfm?setid=9453bd8b-5d54-5dc8-e053-2995a90a95b2&type=display",
  "nicardipine": "https://www.dailymed.nlm.nih.gov/dailymed/fda/fdaDrugXsl.cfm?setid=372a4381-7302-4df7-81bb-a9521907f867&type=display",
  "cordarone": "https://dailymed.nlm.nih.gov/dailymed/downloadpdffile.cfm?setId=545e9d26-0b4a-4784-b9c4-f8d62caf3a7c#page=2",
  "esmolol": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=9c1e3a64-0ef0-4071-ad6f-63ff8789b198",
  "precedex": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=1896a96e-25f8-494e-9a96-6463b52fb102",
  "streptokinase": "https://pdf.hres.ca/dpd_pm/00003639.PDF#page=4",
  "lidocaine": "https://dailymed.nlm.nih.gov/dailymed/fda/fdaDrugXsl.cfm?setid=4e46cac7-00cd-4a01-ba11-9af4960cfbe9&type=display",
  "mgso4": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=5a0f9db9-b8be-c923-e063-6394a90a7dd7",
  "potassium": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=bf8e8ac7-e6a8-4571-a0ea-7bcab89290f6",
  "sodium": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=f2475fa3-ab1d-4b81-8127-b58cd0790a54",
  "nahco3": "https://dailymed.nlm.nih.gov/dailymed/lookup.cfm?setid=8664c7ce-707b-4c6c-9ce4-7160b5f877f8",
  "propofol": "https://www.dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?audience=professional&setid=3acf8e6c-827d-11e2-9e96-0800200c9a66",
  "fentanyl": "https://dailymed.nlm.nih.gov/dailymed/downloadpdffile.cfm?setId=aacf276b-e133-4199-ad3f-67b894744c04#page=1",
  "midazolam": "https://dailymed.nlm.nih.gov/dailymed/downloadpdffile.cfm?setId=f051776f-94c5-4e34-80ed-f45b9c36881e#page=1",
  "ketamine": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=76d6aad3-0515-49da-a6e1-3fe2a1938a24",
  "milrinone": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=07dddead-22ed-004c-e063-6294a90a76fc",
  "nitroprusside": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=820eadcb-1230-4b17-a652-e69b52b3c12f",
  "phenylephrine": "https://dailymed.nlm.nih.gov/dailymed/getFile.cfm?setid=c2ba1b3e-94bc-494d-b0fe-4ab9dd61dddc#page=1",
  "labetalol": "https://dailymed.nlm.nih.gov/dailymed/getFile.cfm?setid=1c9d496d-cace-4283-82bb-6dcd3828b73e#page=2",
  "rocuronium": "https://www.dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=04c9812d-5aa3-4949-ad02-c618028f1bb0",
  "sugammadex": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=8e685b67-6804-4d97-b43e-0259b3fe231f",
  "furosemide": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=d76bd85a-8e57-477e-9607-c9435f1e26fb",
  "nac": "https://www.dailymed.nlm.nih.gov/dailymed/fda/fdaDrugXsl.cfm?setid=3b0310d2-4e70-4b94-8d69-cb5999a32b54&type=display",
  "calciumGluconate": "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid=3cbf6bf7-2415-4435-b3df-41855514a05d"
};

// Related reading only. Generated from titles named in the 19 guide sections.
const GUIDE_READING = {
 "dopamine": [
  "1.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "Rnotes: Nurse’s Clinical Pocket Guide",
   "ICU Drug Study Review"
  ]
 ],
 "dobutamine": [
  "1.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "ICU Drug Study Review"
  ]
 ],
 "norepinephrine": [
  "1.3",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "Handbook of Local Anesthesia",
   "Notes in Neuroanaesthesia and Critical Care",
   "ICU Drug Study Review"
  ]
 ],
 "epinephrine": [
  "1.4",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "ICU Drug Study Review"
  ]
 ],
 "vasopressin": [
  "1.5",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "Rnotes: Nurse’s Clinical Pocket Guide",
   "ICU Drug Study Review"
  ]
 ],
 "isoket": [
  "2.1",
  [
   "Davis’s Drug Guide for Nurses",
   "BRS Pharmacology"
  ]
 ],
 "ntg": [
  "2.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology"
  ]
 ],
 "nicardipine": [
  "2.3",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "ICU Drug Study Review"
  ]
 ],
 "cordarone": [
  "3.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology"
  ]
 ],
 "esmolol": [
  "3.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology"
  ]
 ],
 "precedex": [
  "4.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "ICU Drug Study Review"
  ]
 ],
 "fentanyl": [
  "4.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "Oxford Handbook of Dialysis",
   "Lippincott’s Fast Facts for NCLEX-RN",
   "ICU Drug Study Review"
  ]
 ],
 "heparin": [
  "5.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "ABC of Antithrombotic Therapy",
   "ICU Drug Study Review"
  ]
 ],
 "streptokinase": [
  "5.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "ABC of Antithrombotic Therapy"
  ]
 ],
 "mgso4": [
  "6.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide"
  ]
 ],
 "potassium": [
  "6.2",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "Rnotes: Nurse’s Clinical Pocket Guide",
   "Oxford Handbook of Dialysis"
  ]
 ],
 "sodium": [
  "6.3",
  [
   "Critical Care Notes: Clinical Pocket Guide",
   "Rnotes: Nurse’s Clinical Pocket Guide",
   "Notes in Neuroanaesthesia and Critical Care",
   "ICU Drug Study Review"
  ]
 ],
 "nahco3": [
  "6.4",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "Rnotes: Nurse’s Clinical Pocket Guide",
   "Oxford Handbook of Dialysis",
   "ICU Drug Study Review"
  ]
 ],
 "lidocaine": [
  "7.1",
  [
   "Davis’s Drug Guide for Nurses",
   "Critical Care Notes: Clinical Pocket Guide",
   "BRS Pharmacology",
   "Handbook of Local Anesthesia"
  ]
 ]
};
const BOOK_TITLE = 'Deglin & Vallerand, Davis’s Drug Guide for Nurses, 11th ed. (2009)';
const SOURCE_TAG = /\[\[ref:([a-zA-Z0-9_]+)\]\]/g;

function pharmacyReferences(answer, online) {
  const own = (obj, key) => Object.prototype.hasOwnProperty.call(obj, key);
  const ids = new Set(Array.from(answer.matchAll(SOURCE_TAG), m => m[1]));
  const lines = [];
  let book = false;
  for (const id of ids) {
    if (own(PHARMACY_KB.monographs, id)) {
      const name = escapeChatHtml(PHARMACY_KB.monographs[id].name);
      lines.push('App guide · ' + name);
      if (own(BOOK_CLASSES, id)) {
        book = true;
        lines.push(BOOK_TITLE + ' · ' + name + ' · Classification only — ' + BOOK_CLASSES[id]);
      }
      if (own(GUIDE_READING, id)) {
        const [section, titles] = GUIDE_READING[id];
        if (titles.length) lines.push('Related reading · ICU guide v2 §' + section + ' — ' +
          titles.map(escapeChatHtml).join(' · '));
      }
      if (own(PRODUCT_LABELS, id)) {
        const label = id === 'isoket' ? 'emc product information' :
          id === 'streptokinase' ? 'Canadian product monograph (historical)' : 'DailyMed label';
        lines.push('Cross-check · <a style="color:inherit;text-decoration:underline" target="_blank" rel="noopener noreferrer" href="' +
          escapeChatHtml(PRODUCT_LABELS[id]) + '">' + name + ' — ' + label + '</a>');
      }
    } else if (own(PHARMACY_KB.guidelines, id)) {
      lines.push('App guideline summary · ' + escapeChatHtml(PHARMACY_KB.guidelines[id].split('\n')[0].replace(/^#+ */, '')));
    } else if (id === 'ysite' || id === 'amioLasix') {
      lines.push('NotebookLM · IV Y-site search, 13 Dec 2026');
      if (id === 'amioLasix') lines.push('<a style="color:inherit;text-decoration:underline" target="_blank" rel="noopener noreferrer" href="https://www.dailymed.nlm.nih.gov/dailymed/getFile.cfm?setid=3a53668c-adda-44c2-a743-e79e467437e3#page=5">DailyMed · Amiodarone, Table 3 · Y-site precipitation in D5W at amiodarone 6 mg/mL and furosemide 10 mg/mL</a>');
    }
  }
  if (!lines.length) lines.push(online ? 'AI response · No matched reference.' : 'ICU pharmacy app · Offline guide');
  if (!book) lines.push('No verified book citation for this response.');
  if (online && ids.size) lines.push('AI-selected references. Verify the individual claims.');
  lines.push('Check doses and IV compatibility with pharmacy and local protocols.');
  return '<div class="chat-references" style="margin-top:12px;padding-top:8px;border-top:1px solid currentColor;font-size:0.9em;overflow-wrap:anywhere"><strong>References</strong><br>' +
    lines.join('<br>') + '</div>';
}

const PHARMACY_KB = {
  bookClassifications: BOOK_CLASSES,
  // ── Complete Drug Monographs ──
  monographs: {
    basicFormulas: {
      name: 'Drug Calculations Made Easy Formulas',
      class: 'Bedside Clinical Math & Dosing Formulas',
      mechanism: '6 Fundamental Formulas: 1. Tablet (Prescribed ÷ Available), 2. Liquid ((Prescribed ÷ Available) × Vol), 3. Injection ((Prescribed ÷ Available) × Vol), 4. IV Flow Rate (Vol ÷ Hours), 5. Drops/min ((Vol × Drop Factor) ÷ Min), 6. Weight-based (Dose/kg × Weight).',
      dosing: 'Tablet Qty = Prescribed / Available. Liquid Vol = (Prescribed / Available) * Vol. Injection Vol = (Prescribed / Available) * Vol. IV Rate (mL/hr) = Volume / Hours. gtt/min = (Volume * Drop Factor) / Minutes. Weight Dose = Dose/kg * kg.',
      pharmacokinetics: 'Immediate bedside calculations for accurate drug administration and infusion pump settings.',
      adverseEffects: 'Prevents dosing errors, underdosing, or overdose.',
      warnings: 'Always double-check drop factor (10, 15, 20, 60 gtt/mL) and confirm units (mg vs mcg, mL/hr vs gtt/min).'
    },
    heparin: {
      name: 'Heparin (Unfractionated)',
      class: 'Parenteral Anticoagulant (Indirect Thrombin & Factor Xa Inhibitor)',
      mechanism: 'Binds to Antithrombin III (ATIII), causing a conformational change that accelerates ATIII inactivation of Thrombin (Factor IIa) and Factor Xa by 1,000-fold.',
      dosing: 'ACS / VTE Loading: 60–80 units/kg IV bolus (max 4,000–5,000 units). Continuous Infusion: 12–18 units/kg/h, titrated against institutional nomogram to target aPTT (1.5–2.5x control) or Anti-Xa (0.3–0.7 IU/mL).',
      pharmacokinetics: 'Onset: Immediate IV. Half-life: 1–2 hours (dose-dependent). Clearance via reticuloendothelial system and hepatic metabolism.',
      adverseEffects: 'Bleeding, Heparin-Induced Thrombocytopenia (HIT), osteopenia (chronic use), hyperkalemia (aldosterone suppression).',
      warnings: '⚠️ Heparin-Induced Thrombocytopenia (HIT Type II): Immune-mediated PF4-heparin antibody activation causing severe thrombocytopenia (>50% drop) and life-threatening arterial/venous thrombosis. Immediately discontinue all heparin and start Argatroban or Bivalirudin. Reversal Agent: Protamine Sulfate (1 mg protamine neutralizes ~100 units heparin; max 50 mg slow IV).'
    },
    dopamine: {
      name: 'Dopamine',
      class: 'Inotropic & Vasopressor Catecholamine',
      mechanism: 'Dose-dependent agonist: Low (1–5 mcg/kg/min) = D1 renal/splanchnic vasodilation; Mid (5–10) = β1 cardiac inotropy/chronotropy; High (>10) = α1 peripheral vasoconstriction.',
      dosing: 'Renal: 1–5 mcg/kg/min. Inotropic: 5–10 mcg/kg/min. Pressor: 10–20 mcg/kg/min. (Weight-based weightPerMin).',
      pharmacokinetics: 'Onset: <5 min. Half-life: <2 min. Metabolized by MAO and COMT.',
      adverseEffects: 'Tachyarrhythmias, sinus tachycardia, myocardial ischemia, peripheral gangrene at pressor doses.',
      warnings: '⚠️ Higher tachyarrhythmia and mortality rate compared to Norepinephrine in septic shock. Second-line agent reserved for symptomatic bradycardia with low arrhythmia risk.'
    },
    dobutamine: {
      name: 'Dobutamine',
      class: 'Inotropic Sympathomimetic (Predominant β1 Agonist)',
      mechanism: 'Direct β1-adrenergic agonist that increases myocardial cAMP, enhancing contractility (inotropy) and stroke volume with mild β2-mediated vasodilation.',
      dosing: 'Continuous Infusion: 2.5–20 mcg/kg/min. (Weight-based weightPerMin).',
      pharmacokinetics: 'Onset: 1–2 min. Half-life: 10–15 min. Hepatic methylation and glucuronidation.',
      adverseEffects: 'Tachycardia, ventricular ectopy/arrhythmias, hypotension (β2 vasodilation if hypovolemic), angina.',
      warnings: '⚠️ First-line inotrope in cardiogenic shock or persistent septic shock hypoperfusion with adequate blood pressure. Ensure intravascular volume repletion before initiating.'
    },
    norepinephrine: {
      name: 'Norepinephrine',
      class: 'Potent α1 & β1 Adrenergic Vasopressor',
      mechanism: 'Potent α1 agonist causing intense arterial and venous vasoconstriction (increases SVR & MAP), with moderate β1 cardiac inotropic support.',
      dosing: 'Continuous Infusion: 0.01–3.0 mcg/kg/min. Standard 50cc Prep: 4 mg/50cc (80 mcg/cc) → 0.05 mcg/kg/min in 70kg = 2.6 mL/hr.',
      pharmacokinetics: 'Onset: 1–2 min. Half-life: 1–2 min. Rapid enzymatic inactivation by COMT & MAO.',
      adverseEffects: 'Severe peripheral/splanchnic ischemia, extravasation tissue necrosis, reflex bradycardia, anxiety.',
      warnings: '⚠️ First-line vasopressor for septic and distributive shock. Administer via CENTRAL LINE. Central line extravasation antidote: Phentolamine 5–10 mg diluted in 10 mL NS local infiltration.'
    },
    epinephrine: {
      name: 'Epinephrine',
      class: 'Potent Non-selective α1, α2, β1, β2 Adrenergic Agonist',
      mechanism: 'Low doses (0.01–0.05 mcg/kg/min) = β1/β2 agonist (cardiac output & bronchodilation); High doses (>0.05) = α1 vasoconstriction.',
      dosing: 'Anaphylaxis IM: 0.3–0.5 mg IM (1:1,000). ACLS Cardiac Arrest: 1 mg IV q3-5min (1:10,000). Continuous Pressor: 0.01–0.5 mcg/kg/min.',
      pharmacokinetics: 'Onset: Immediate IV / 5–10 min IM. Half-life: 3–5 min.',
      adverseEffects: 'Tachyarrhythmias, myocardial ischemia, elevated serum lactate (β2 stimulation of glycolysis), hyperglycemia, anxiety.',
      warnings: '⚠️ First-line for Anaphylaxis & ACLS. Third-line pressor in septic shock. High doses cause profound splanchnic vasoconstriction.'
    },
    vasopressin: {
      name: 'Vasopressin',
      class: 'Direct V1 & V2 Receptor Agonist (Non-adrenergic Vasopressor)',
      mechanism: 'Stimulates vascular smooth muscle V1 receptors (vasoconstriction) and renal collecting duct V2 receptors (water reabsorption).',
      dosing: 'Septic Shock Fixed Dose: 0.03 units/min (1.8 units/hr). Range: 0.01–0.04 units/min. NOT weight-based!',
      pharmacokinetics: 'Onset: 5–15 min. Half-life: 10–20 min. Cleaved by tissue peptidases.',
      adverseEffects: 'Peripheral/mesenteric ischemia, hyponatremia (V2 action), bradycardia, chest pain.',
      warnings: '⚠️ Administer via CENTRAL VENOUS LINE. Standard prep: 20 units / 100 mL (0.2 u/mL) → 0.03 u/min = 9.0 mL/hr.'
    },
    isoket: {
      name: 'Isosorbide Dinitrate',
      class: 'Nitrate Vasodilator (Venous & Coronary Arterial Dilator)',
      mechanism: 'Releases nitric oxide in vascular smooth muscle, increasing cGMP to cause venodilation (reduces preload) and coronary vasodilation.',
      dosing: 'Continuous Infusion: 1–10 mg/hr (non-weight based). Standard 100cc Prep: 10 mg/100cc (0.1 mg/cc) → 2 mg/hr = 20 mL/hr.',
      pharmacokinetics: 'Onset: 2–5 min. Half-life: 1 hour. Active metabolite isosorbide-5-mononitrate.',
      adverseEffects: 'Hypotension, throbbing headache, reflex tachycardia, methemoglobinemia, nitrate tolerance.',
      warnings: '⚠️ Contraindicated with PDE-5 inhibitors (Sildenafil, Tadalafil) due to fatal hypotension.'
    },
    ntg: {
      name: 'Nitroglycerin',
      class: 'Direct Nitrate Vasodilator',
      mechanism: 'Venous dilator at low doses (reduces preload/LVEDP); arterial & coronary dilator at higher doses (reduces afterload & relieves ischemia).',
      dosing: 'Continuous Infusion: 0.5–10 mg/hr (5–200 mcg/min). IV Push Bolus: 0.1 mg/cc (1 mg + 9 cc PNSS).',
      pharmacokinetics: 'Onset: 1–2 min. Duration: 3–5 min. Elimination half-life: 1–4 min.',
      adverseEffects: 'Headache, hypotension, reflex tachycardia, methemoglobinemia, tolerance after 24–48h continuous use.',
      warnings: '⚠️ Requires non-PVC glass or polyethylene tubing to prevent drug absorption. Absolute contraindication with PDE-5 inhibitors.'
    },
    nicardipine: {
      name: 'Nicardipine',
      class: 'Dihydropyridine Calcium Channel Blocker (Arterial Vasodilator)',
      mechanism: 'Selectively blocks L-type calcium channels in vascular smooth muscle, producing potent arterial vasodilation with minimal cardiac inotropic effect.',
      dosing: 'Continuous Infusion: Start 5 mg/hr, increase by 2.5 mg/hr q5-15min to max 15 mg/hr. Maintenance: 3 mg/hr.',
      pharmacokinetics: 'Onset: 5–15 min. Half-life: 15–30 min. Extensive hepatic metabolism (CYP3A4).',
      adverseEffects: 'Hypotension, reflex tachycardia, flushing, headache, peripheral edema, phlebitis at peripheral site.',
      warnings: '⚠️ Change peripheral IV line site q12h to prevent thrombophlebitis. Preferred in neurocritical care (ischemic/hemorrhagic stroke & SAH).'
    },
    cordarone: {
      name: 'Amiodarone',
      class: 'Class III Antiarrhythmic Agent (Multi-channel Blocker)',
      mechanism: 'Blocks K+ channels (prolongs action potential duration/QT interval), Na+ channels, Ca2+ channels, and non-competitively blocks α/β receptors.',
      dosing: 'VF / Pulseless VT ACLS: 300 mg IV push, optional 150 mg second dose. VT with Pulse Loading: 150 mg over 10 min. Continuous Infusion: 1 mg/min x 6 hr (360 mg), then 0.5 mg/min x 18 hr (540 mg).',
      pharmacokinetics: 'Extensive tissue distribution (Vd ~60 L/kg). Half-life: 40–55 days! Hepatic CYP3A4/2C8 metabolism.',
      adverseEffects: 'Hypotension, bradycardia, AV block, QT prolongation / Torsades, pulmonary toxicity, thyroid dysfunction, phlebitis.',
      warnings: '⚠️ INCOMPATIBLE with Furosemide, Heparin, Bicarbonate at Y-site (precipitates!). Requires volumetric pump & in-line 0.22 micron filter for >2 hrs.'
    },
    esmolol: {
      name: 'Esmolol',
      class: 'Ultra-Short Acting Selective β1-Adrenergic Blocker',
      mechanism: 'Competitively blocks β1-adrenergic receptors in cardiac tissue, decreasing heart rate, AV nodal conduction, and myocardial oxygen demand.',
      dosing: 'Loading Dose: 500 mcg/kg over 1 min. Maintenance Infusion: 50–300 mcg/kg/min (0.05–0.3 mg/kg/min).',
      pharmacokinetics: 'Onset: 2–10 min. Elimination half-life: 9 minutes! Rapidly hydrolyzed by red blood cell esterases.',
      adverseEffects: 'Hypotension, bradycardia, heart block, bronchospasm, heart failure decompensation.',
      warnings: '⚠️ Ultra-short half-life allows rapid offset within 10–30 min of stopping infusion. Incompatible with Furosemide and Bicarbonate.'
    },
    precedex: {
      name: 'Dexmedetomidine',
      class: 'Selective Central α2-Adrenergic Receptor Agonist',
      mechanism: 'Stimulates central presynaptic α2 receptors in the locus coeruleus, inhibiting norepinephrine release to produce sedation without respiratory depression.',
      dosing: 'Loading Dose: 1 mcg/kg over 10 min (frequently omitted to avoid bradycardia/hypotension). Maintenance Infusion: 0.2–1.5 mcg/kg/h.',
      pharmacokinetics: 'Onset: 15–30 min. Distribution t1/2: 6 min. Elimination t1/2: 2–3 hrs. Hepatic glucuronidation.',
      adverseEffects: 'Bradycardia, sinus arrest, hypotension, transient hypertension (with rapid load), dry mouth.',
      warnings: '⚠️ Does NOT cause respiratory depression (ideal for non-intubated patients or extubation weaning). Recommended over benzodiazepines by SCCM PADIS.'
    },
    streptokinase: {
      name: 'Streptokinase',
      class: 'Fibrinolytic / Thrombolytic Agent',
      mechanism: 'Complexes with plasminogen to form an active complex that converts uncomplexed plasminogen into plasmin, dissolving fibrin clots.',
      dosing: 'Acute MI: 1,500,000 IU in 100 cc PNSS over 30–60 min. Intracoronary: 250,000–500,000 IU over 30–60 min. DVT / PE: 250,000 IU load over 30 min, then 100,000 IU/hr x 24–72 hr.',
      pharmacokinetics: 'Half-life: 20 minutes. Cleared by circulating antistreptococcal antibodies and hepatic clearance.',
      adverseEffects: 'Severe internal/intracranial hemorrhage, fever, allergic reactions, anaphylaxis, hypotension.',
      warnings: '⚠️ Antigenic (bacterial protein from Beta-hemolytic Streptococcus). Avoid re-administration within 6 months to 5 years due to neutralizing antibodies and anaphylaxis risk.'
    },
    lidocaine: {
      name: 'Lidocaine',
      class: 'Class IB Antiarrhythmic & Local Anesthetic',
      mechanism: 'Blocks fast voltage-gated Na+ channels in ischemic cardiac Purkinje fibers and ventricular myocardium, shortening action potential duration.',
      dosing: 'Ventricular Arrhythmias / Cardiac Arrest: 1–1.5 mg/kg IV push (repeat 0.5–0.75 mg/kg q5-10min, max 3 mg/kg). Continuous Infusion: 1–4 mg/min (20–50 mcg/kg/min).',
      pharmacokinetics: 'Onset: 45–90 sec. Half-life: 1.5–2 hours. Deethylated in liver by CYP1A2/3A4 to active MEGX metabolite.',
      adverseEffects: 'Dizziness, paresthesias, confusion, slurred speech, muscle twitching, seizures, respiratory arrest, bradycardia.',
      warnings: '⚠️ Toxicity signs (Lidocaine toxicity / LAST): Circumoral numbness, metallic taste, visual changes → progressing to seizures and cardiac arrest. Hepatic impairment increases toxicity.'
    },
    mgso4: {
      name: 'MgSO4 (Magnesium Sulfate)',
      class: 'Electrolyte Replacement & Anticonvulsant / Antiarrhythmic',
      mechanism: 'Cofactor in Na+/K+-ATPase pump, L-type Ca2+ channel blocker, and NMDA receptor blocker. Stabilizes excitable cardiac and neuronal membranes.',
      dosing: 'Torsades de Pointes ACLS: 1–2 g IV push diluted in 10 mL D5W/NS over 15 min. Eclampsia / Preeclampsia: 4–6 g IV loading over 20 min, then 1–2 g/hr continuous infusion. Severe Asthma: 2 g IV over 20 min.',
      pharmacokinetics: 'Onset: Immediate IV. Duration: 30 minutes. Excreted exclusively by kidneys.',
      adverseEffects: 'Flushing, diaphoresis, hypotension, hyporeflexia (loss of patellar reflexes at 8–10 mEq/L), respiratory depression (>12 mEq/L), cardiac arrest (>15 mEq/L).',
      warnings: '⚠️ Monitor patellar tendon reflexes, respiratory rate (>16/min), and urine output (>30 mL/hr). Antidote for Magnesium Toxicity: Calcium Gluconate 1 g IV push over 3–5 minutes.'
    },
    potassium: {
      name: 'K+ Replacement (Potassium Chloride)',
      class: 'Essential Intracellular Electrolyte Replacement',
      mechanism: 'Restores intracellular K+ gradient critical for cardiac action potential repolarization, resting membrane potential, and neuromuscular conduction.',
      dosing: 'Peripheral Line Max: 10 mEq/hr (concentration max 40 mEq/L). Central Line Max: 20 mEq/hr (continuous cardiac monitoring required). 10 mEq KCl raises serum K+ by ~0.1 mEq/L.',
      pharmacokinetics: 'Excreted 90% by kidneys. Renal failure leads to rapid toxic hyperkalemia.',
      adverseEffects: 'Severe peripheral burning/phlebitis, hyperkalemia, muscle weakness, fatal cardiac arrhythmias (PEA, VF, asystole).',
      warnings: '⚠️ NEVER GIVE AS AN UNDILUTED IV PUSH (FATAL!). Always infuse using a calibrated IV pump. Check renal function and concurrent Magnesium level (hypomagnesemia makes hypokalemia refractory).'
    },
    sodium: {
      name: 'Na+ Replacement (Hypertonic 3% NaCl)',
      class: 'Hypertonic Electrolyte Replacement & Osmotic Agent',
      mechanism: 'Creates an osmotic gradient across the blood-brain barrier, drawing free water from cerebral parenchyma into vascular space to reduce ICP.',
      dosing: 'Symptomatic Hyponatremia / Raised ICP: 3% NaCl 100–150 mL IV over 10–20 min (repeat x1-2 if severe symptoms persist). Goal: raise serum Na+ by 4–6 mEq/L acutely.',
      pharmacokinetics: 'Immediate intravascular volume expansion and cerebral dehydration.',
      adverseEffects: 'Central Pontine Myelinolysis (Osmotic Demyelination Syndrome), fluid overload, pulmonary edema, hyperchloremic metabolic acidosis.',
      warnings: '⚠️ Central Pontine Myelinolysis (ODS): Never exceed serum Na+ correction of >8–10 mEq/L in 24 hours! Monitor serum sodium q2-4h during active 3% NaCl infusion.'
    },
    nahco3: {
      name: 'NaHCO3 (Sodium Bicarbonate 8.4%)',
      class: 'Systemic Alkalinizing Agent & Electrolyte Restorer',
      mechanism: 'Dissociates into Sodium and Bicarbonate ions, buffering excess Hydrogen ions to raise plasma pH and drive K+ into cells.',
      dosing: 'Hyperkalemia / Severe Acidosis (pH <7.1): 50 mEq (1 ampule 50 mL of 8.4%) IV push over 2–5 min. Sodium Channel Blocker Overdose (Tricyclic Antidepressants / Cocaine): 1–2 mEq/kg IV push until QRS narrows.',
      pharmacokinetics: 'Onset: 15 minutes. Duration: 1–2 hours. Excreted renally as CO2 and water.',
      adverseEffects: 'Hypernatremia, hypokalemia, metabolic alkalosis, paradoxical intracellular acidosis (CO2 accumulation), tetany.',
      warnings: '⚠️ INCOMPATIBLE with Catecholamines (Norepinephrine, Epinephrine), Amiodarone, Milrinone, and Calcium salts (forms insoluble Calcium Carbonate precipitate).'
    },
    propofol: {
      name: 'Propofol',
      class: 'Short-acting lipophilic alkylphenol IV hypnotic agent',
      mechanism: 'Positive allosteric modulator of GABAA receptor chloride channels, causing neural hyperpolarization. Mild NMDA inhibition.',
      dosing: 'ICU Sedation: Start 5 mcg/kg/min (0.3 mg/kg/h), titrate by 5–10 mcg/kg/min q5-10min. Usual maintenance: 5–50 mcg/kg/min. RSI Bolus: 0.5–1.5 mg/kg.',
      pharmacokinetics: 'Onset: 30–60 sec. Distribution half-life: 2–4 min. Terminal elimination half-life: 3–12 hrs. Rapid hepatic glucuronidation.',
      adverseEffects: 'Hypotension, venodilation, myocardial depression, respiratory depression, hypertriglyceridemia.',
      warnings: '⚠️ Propofol Infusion Syndrome (PRIS): High-dose (>50 mcg/kg/min) or >48 hrs risks refractory metabolic acidosis, hyperkalemia, rhabdomyolysis, hepatomegaly, renal failure, and cardiac arrest. 1% lipid emulsion provides 1.1 kcal/mL. Change IV tubing q12h due to lipid bacterial growth risk.',
      compatibilities: 'Incompatible with Furosemide at Y-site.'
    },
    fentanyl: {
      name: 'Fentanyl',
      class: 'Potent synthetic phenylpiperidine derivative (Selective μ-opioid agonist)',
      mechanism: 'Binds μ-opioid receptors, inhibiting presynaptic voltage-gated Ca²⁺ channels (reducing substance P/glutamate) and opening postsynaptic K⁺ channels.',
      dosing: 'RSI / Acute Pain: 1–2 mcg/kg (50–100 mcg) slow IV push over 1–2 min. Continuous ICU Infusion: 0.7–10 mcg/kg/h (25–200 mcg/h).',
      pharmacokinetics: 'Onset: 1–2 min. Peak: 7–15 min. Duration: 30–60 min. Hepatic CYP3A4 to inactive norfentanyl. Preferred in acute kidney injury.',
      adverseEffects: 'Hypoventilation, respiratory depression, constipation, ileus, bradycardia, rigid chest syndrome.',
      warnings: '⚠️ Rigid Chest Syndrome: Rapid IV push impairs chest wall compliance & ventilation; treat with prompt neuromuscular blockade or naloxone. CYP3A4 inhibitors increase fentanyl levels.'
    },
    midazolam: {
      name: 'Midazolam',
      class: 'Short-acting imidazobenzodiazepine derivative',
      mechanism: 'Binds stereospecific GABAA receptor sites, increasing GABA affinity and chloride channel opening frequency.',
      dosing: 'Acute Agitation / Sedation Loading: 0.02–0.1 mg/kg (1–4 mg) over 2 min q10-15min. Continuous Infusion: 0.02–0.1 mg/kg/h (1–7 mg/h).',
      pharmacokinetics: 'Onset: 1–5 min. Elimination half-life: 1.5–3.5 hrs. Metabolized by CYP3A4 to active 1-hydroxymidazolam.',
      adverseEffects: 'Respiratory depression, hypotension, paradoxical agitation, delirium, prolonged emergence.',
      warnings: '⚠️ Accumulates substantially in renal impairment, hepatic dysfunction, and low cardiac output. Linked to longer mechanical ventilation and delirium compared to propofol/dexmedetomidine.'
    },
    ketamine: {
      name: 'Ketamine',
      class: 'Arylcyclohexylamine derivative (NMDA receptor antagonist / Dissociative anesthetic)',
      mechanism: 'Non-competitive NMDA receptor blocker. Also engages opioid receptors, monoamines, and voltage-gated Na⁺/Ca²⁺ channels.',
      dosing: 'RSI Induction: 1–2 mg/kg IV push over 60 sec. Sub-dissociative Analgesia Infusion: 0.1–0.5 mg/kg/h (2–10 mcg/kg/min). Status Asthmaticus: 0.5–2 mg/kg/h.',
      pharmacokinetics: 'Distribution t1/2: 2–4 min. Elimination t1/2: 2–3 hrs. Hepatic CYP2B6/3A4 to active norketamine.',
      adverseEffects: 'Emergence delirium, hallucinations, elevated ICP/IOP, hypersalivation, transient hypertension/tachycardia.',
      warnings: '⚠️ Indirectly stimulates sympathetic drive (useful in shock), but can exert direct myocardial depression if endogenous catecholamines are depleted. Attenuate emergence with small benzodiazepine or propofol doses.'
    },
    milrinone: {
      name: 'Milrinone',
      class: 'Bipyridine derivative (Phosphodiesterase-3 inhibitor / Inodilator)',
      mechanism: 'Inhibits PDE-3, elevating intracellular cAMP in myocardium (increases contractility/lusitropy) and vascular smooth muscle (vasodilation).',
      dosing: 'Continuous Infusion: 0.375–0.75 mcg/kg/min. Loading dose (50 mcg/kg over 10 min) is usually omitted to prevent severe hypotension.',
      pharmacokinetics: 'Onset: 5–15 min. Half-life: 2.3 hrs in normal renal function. 80–90% excreted unchanged in urine.',
      adverseEffects: 'Hypotension, reflex tachycardia, ventricular arrhythmias, hypokalemia, thrombocytopenia.',
      warnings: '⚠️ Requires significant dose reduction in renal impairment (t1/2 extends to 6–10 hrs). Incompatible with Furosemide (causes physical precipitation). Works independently of β-receptors (effective during β-blocker therapy).'
    },
    nitroprusside: {
      name: 'Sodium Nitroprusside',
      class: 'Direct arterial & venous vasodilator (Nitric oxide donor)',
      mechanism: 'Releases nitric oxide on contact with RBCs, activating guanylyl cyclase to increase cGMP and relax vascular smooth muscle.',
      dosing: 'Continuous Infusion: 0.25–0.5 mcg/kg/min initially, titrate q5min up to max 10 mcg/kg/min (do not exceed 10 mcg/kg/min for >10 min).',
      pharmacokinetics: 'Onset: Immediate (<1 min). Duration: 1–2 min after stopping infusion. Converted to cyanide then thiocyanate by rhodanese.',
      adverseEffects: 'Precipitous hypotension, reflex tachycardia, coronary steal, methemoglobinemia, cyanide & thiocyanate toxicity.',
      warnings: '⚠️ Cyanide Toxicity: Manifests as cellular hypoxia, lactic acidosis, and cardiac arrest (treat with Hydroxocobalamin or Sodium Thiosulfate). Thiocyanate toxicity causes hyperreflexia, tinnitus, and seizures. Protect solution from light.'
    },
    phenylephrine: {
      name: 'Phenylephrine',
      class: 'Pure direct-acting α1-adrenergic agonist vasopressor',
      mechanism: 'Selectively stimulates postsynaptic α1-adrenergic receptors, causing potent arterial vasoconstriction and increased SVR.',
      dosing: 'IV Bolus: 50–200 mcg q2-5min. Continuous Infusion: 0.5–5.0 mcg/kg/min (40–180 mcg/min).',
      pharmacokinetics: 'Onset: Immediate. Duration: 15–20 min. Metabolized by monoamine oxidase (MAO) in liver/GI tract.',
      adverseEffects: 'Reflex bradycardia, decreased cardiac output/stroke volume (due to increased afterload), severe peripheral & splanchnic ischemia.',
      warnings: '⚠️ Lacks β1 inotropic effect. Useful in sepsis with severe tachyarrhythmias or neurogenic shock. Contraindicated with MAO inhibitors.'
    },
    labetalol: {
      name: 'Labetalol',
      class: 'Combined α1, β1, and β2 adrenergic receptor antagonist (1:7 IV ratio)',
      mechanism: 'Blockade of α1 causes peripheral vasodilation; blockade of β1 prevents reflex tachycardia and reduces myocardial contractility.',
      dosing: 'IV Push: 10–20 mg over 2 min, repeat double doses (20, 40, 80 mg) q10min up to max 300 mg. Continuous Infusion: 0.5–2 mg/min (30–120 mg/h).',
      pharmacokinetics: 'Onset: 2–5 min. Peak: 5–15 min. Duration: 2–4 hrs. Hepatic glucuronide conjugation.',
      adverseEffects: 'Bradycardia, AV block, bronchospasm, heart failure exacerbation, orthostatic hypotension.',
      warnings: '⚠️ First-line in acute aortic dissection (reduces dP/dt and BP). Contraindicated in severe bradycardia, 2nd/3rd degree AV block, cardiogenic shock, and severe asthma.'
    },
    rocuronium: {
      name: 'Rocuronium',
      class: 'Aminosteroid non-depolarizing neuromuscular blocking agent',
      mechanism: 'Competitive antagonist at postsynaptic nicotinic acetylcholine (NM) receptors at the neuromuscular junction.',
      dosing: 'RSI Induction: 0.6–1.2 mg/kg IV push. Continuous Infusion: 8–12 mcg/kg/min (0.5–0.7 mg/kg/h) target 1–2 twitches on TOF.',
      pharmacokinetics: 'Intubating conditions in 45–60 sec at 1.2 mg/kg. Duration: 30–60 min. 70% biliary elimination, 30% renal.',
      adverseEffects: 'Prolonged paralysis, critical illness myopathy (especially with steroids).',
      warnings: '⚠️ Must only be administered with deep sedation & analgesia! Reversed rapidly with Sugammadex.'
    },
    sugammadex: {
      name: 'Sugammadex',
      class: 'Selective relaxant binding agent (Modified γ-cyclodextrin)',
      mechanism: 'Encapsulates rocuronium or vecuronium molecules 1:1 in plasma, creating a concentration gradient that clears blockade.',
      dosing: 'Moderate Block (2+ TOF twitches): 2 mg/kg IV. Deep Block (1–2 post-tetanic counts): 4 mg/kg IV. Immediate RSI Reversal (after 1.2 mg/kg rocuronium): 16 mg/kg IV.',
      pharmacokinetics: 'Restores TOF >0.9 within 2 minutes. Excreted unchanged in urine (t1/2 ~2 hrs).',
      adverseEffects: 'Bradycardia, hypotension, anaphylaxis (0.3%), mild PT/aPTT prolongation.',
      warnings: '⚠️ Not recommended in CrCl <30 mL/min. Reduces hormonal contraceptive efficacy for 7 days (requires non-hormonal backup).'
    },
    furosemide: {
      name: 'Furosemide',
      class: 'Short-acting sulfonamide loop diuretic',
      mechanism: 'Inhibits luminal Na⁺/K⁺/2Cl⁻ cotransporter (NKCC2) in thick ascending limb of loop of Henle.',
      dosing: 'IV Push: 20–80 mg slow IV over 1–2 min (max 200 mg in severe renal failure). Continuous Infusion: 20–40 mg load, then 5–40 mg/h.',
      pharmacokinetics: 'Onset: 5–10 min. Peak: 30 min. Duration: 2–3 hrs. Protein binding 91–99%. Hepatic & tubular secretion.',
      adverseEffects: 'Hypokalemia, hypomagnesemia, hyponatremia, hypochloremic metabolic alkalosis, azotemia, ototoxicity.',
      warnings: '⚠️ Ototoxicity risk with rapid IV push (>4 mg/min). Highly alkaline formulation (pH 8.5–9.5); INCOMPATIBLE with acidic drugs (Amiodarone, Dobutamine, Midazolam, Esmolol, Milrinone).'
    },
    nac: {
      name: 'N-Acetylcysteine (NAC)',
      class: 'Sulfhydryl donor / Glutathione precursor & Antioxidant',
      mechanism: 'Restores hepatic glutathione stores to detoxify NAPQI metabolite in acetaminophen toxicity. Scavenges free radicals in liver failure.',
      dosing: 'IV 3-Bag Protocol (300 mg/kg total over 21h): Bag 1: 150 mg/kg in 250 mL D5W over 1h; Bag 2: 50 mg/kg in 500 mL D5W over 4h; Bag 3: 100 mg/kg in 1000 mL D5W over 16h.',
      pharmacokinetics: 'Rapidly deacetylated in liver to L-cysteine. Elimination t1/2: 5.6 hrs.',
      adverseEffects: 'Non-IgE anaphylactoid reaction (flushing, urticaria, bronchospasm, hypotension), nausea.',
      warnings: '⚠️ If anaphylactoid reaction occurs during loading bag, pause infusion, treat with antihistamines, and restart at slower rate once resolved.'
    }
  },

  // ── Y-Site Physical Compatibility Matrix ──
  ySiteMatrix: {
    furosemide: {
      amiodarone: '❌ INCOMPATIBLE (Forms immediate precipitate due to alkaline vs acidic pH mismatch)',
      dobutamine: '❌ INCOMPATIBLE',
      midazolam: '❌ INCOMPATIBLE',
      milrinone: '❌ INCOMPATIBLE',
      esmolol: '❌ INCOMPATIBLE',
      norepinephrine: '✅ COMPATIBLE',
      epinephrine: '✅ COMPATIBLE',
      vasopressin: '✅ COMPATIBLE',
      heparin: '✅ COMPATIBLE',
      sodiumBicarbonate: '✅ COMPATIBLE',
      calciumGluconate: '✅ COMPATIBLE'
    },
    amiodarone: {
      furosemide: '❌ INCOMPATIBLE',
      sodiumBicarbonate: '❌ INCOMPATIBLE',
      calciumGluconate: '❌ INCOMPATIBLE',
      heparin: '❌ INCOMPATIBLE',
      norepinephrine: '✅ COMPATIBLE',
      epinephrine: '✅ COMPATIBLE',
      vasopressin: '✅ COMPATIBLE',
      milrinone: '✅ COMPATIBLE',
      propofol: '✅ COMPATIBLE'
    },
    norepinephrine: {
      sodiumBicarbonate: '❌ INCOMPATIBLE (Alkaline bicarbonate inactivates catecholamines)',
      furosemide: '✅ COMPATIBLE',
      amiodarone: '✅ COMPATIBLE',
      epinephrine: '✅ COMPATIBLE',
      vasopressin: '✅ COMPATIBLE',
      milrinone: '✅ COMPATIBLE',
      calciumGluconate: '✅ COMPATIBLE',
      heparin: '✅ COMPATIBLE',
      propofol: '✅ COMPATIBLE'
    },
    epinephrine: {
      sodiumBicarbonate: '❌ INCOMPATIBLE',
      furosemide: '✅ COMPATIBLE',
      amiodarone: '✅ COMPATIBLE',
      norepinephrine: '✅ COMPATIBLE',
      vasopressin: '✅ COMPATIBLE',
      milrinone: '✅ COMPATIBLE',
      calciumGluconate: '✅ COMPATIBLE',
      heparin: '✅ COMPATIBLE',
      propofol: '✅ COMPATIBLE'
    },
    vasopressin: {
      furosemide: '✅ COMPATIBLE',
      amiodarone: '✅ COMPATIBLE',
      norepinephrine: '✅ COMPATIBLE',
      epinephrine: '✅ COMPATIBLE',
      milrinone: '✅ COMPATIBLE',
      sodiumBicarbonate: '✅ COMPATIBLE',
      calciumGluconate: '✅ COMPATIBLE',
      heparin: '✅ COMPATIBLE',
      propofol: '✅ COMPATIBLE'
    },
    sodiumBicarbonate: {
      norepinephrine: '❌ INCOMPATIBLE (Catecholamine oxidation & inactivation)',
      epinephrine: '❌ INCOMPATIBLE',
      amiodarone: '❌ INCOMPATIBLE',
      milrinone: '❌ INCOMPATIBLE',
      calciumGluconate: '❌ INCOMPATIBLE (Forms insoluble Calcium Carbonate precipitate)',
      furosemide: '✅ COMPATIBLE',
      vasopressin: '✅ COMPATIBLE',
      heparin: '✅ COMPATIBLE'
    }
  },

  // ── Practice Guidelines ──
  guidelines: {
    sepsis: `### 🛡️ Surviving Sepsis Campaign Guidelines (Vasopressors & Inotropes)
* **First-Line Vasopressor**: **Norepinephrine** is the primary agent to maintain MAP ≥ 65 mmHg.
* **Second-Line Adjunct**: **Vasopressin** at a fixed, non-titrated dose of **0.03 units/min** (9.0 mL/hr of 20u/100mL) to reduce norepinephrine requirements.
* **Third-Line Agent**: **Epinephrine** added if MAP goal is unmet.
* **Inotropic Support**: Add **Dobutamine** if persistent hypoperfusion occurs despite adequate intravascular volume and vasopressor support.
* **Steroids**: Hydrocortisone 200 mg/day IV reserved for refractory septic shock.`,

    padis: `### 🧠 SCCM PADIS Guidelines (Pain, Agitation, Delirium, Immobility, Sleep)
* **Analgesia-First Approach**: Always assess and manage pain (Fentanyl or Ketamine) before initiating sedatives.
* **Sedative Preference**: **Propofol** or **Dexmedetomidine (Precedex)** are recommended over benzodiazepines (Midazolam).
* **Benefits**: Non-benzodiazepines significantly shorten mechanical ventilation duration, decrease ICU stay, and reduce delirium incidence.
* **Target Sedation**: Target light sedation depth (RASS -2 to 0) unless clinical indications (RSI, severe ARDS, raised ICP) demand deep sedation.`,

    ards: `### 🫁 ARDS Neuromuscular Blockade Guidelines
* **Continuous NMB Protocol**: Routine continuous paralysis is NOT recommended for all ARDS.
* **Indication**: Reserved for early, severe ARDS (PaO₂/FiO₂ < 150) with severe ventilator dyssynchrony or refractory hypoxemia.
* **Agent & Duration**: Non-depolarizing blocker (**Rocuronium**) limited to ≤48 hours to prevent Critical Illness Myopathy.
* **Prerequisite**: Strict deep sedation and analgesia MUST be established prior to NMB.`,

    glycemic: `### 🩸 ICU Glycemic Control Guidelines
* **Blood Glucose Target**: Maintain blood glucose between **140 – 180 mg/dL** (7.8 – 10.0 mmol/L) using continuous insulin infusion.
* **Avoid Tight Control**: Strict normoglycemia (80–110 mg/dL) increases severe hypoglycemia risk and overall mortality (NICE-SUGAR trial).`
  }
};

// Helper function to build interactive options HTML
function buildOptionsGrid(title, options) {
  let html = `<div class="chat-options-container">
    <div class="chat-options-title">${title}</div>
    <div class="chat-options-grid">`;
  options.forEach(opt => {
    html += `<button class="chat-option-btn" onclick="askSuggestedQuestion('${opt.query}')">${opt.label}</button>`;
  });
  html += `</div></div>`;
  return html;
}

// Interactive Options Menu Generator for Vague/Unrecognized Queries
function generateOptionsMenu(userQuery) {
  const isVagueOrGreeting = !userQuery || ['hi', 'hello', 'hey', 'help', 'options', 'menu', 'dose', 'drug', 'drugs', 'query', 'info', 'what'].includes(userQuery);

  let headerText = isVagueOrGreeting 
    ? `### 🩺 How can I assist you with Critical Care Pharmacy today?`
    : `### 🔍 Option Suggestions for "${escapeChatHtml(userQuery)}"\nI couldn't find an exact match for your prompt. Please select one of the clinical options below:`;

  const drugOptions = [
    { label: '🩸 Heparin Protocol & HIT', query: 'Tell me about Heparin dosing, HIT, and Protamine reversal' },
    { label: '💧 Vasopressin Protocol', query: 'What is the standard fixed dose for Vasopressin?' },
    { label: '💉 Dopamine Pressor', query: 'Tell me about Dopamine dosing and indications' },
    { label: '🫀 Dobutamine Inotrope', query: 'Tell me about Dobutamine inotrope dosing' },
    { label: '⚡ Norepinephrine', query: 'Norepinephrine vasopressor dosing and extravasation' },
    { label: '💉 Epinephrine Protocol', query: 'Epinephrine anaphylaxis and pressor dosing' },
    { label: '🫀 Amiodarone', query: 'Amiodarone ACLS dosing and Y-site incompatibility' },
    { label: '💤 Dexmedetomidine', query: 'Dexmedetomidine ICU sedation protocol' },
    { label: '⚡ Esmolol Beta-Blocker', query: 'Esmolol infusion dosing and half-life' },
    { label: '🫁 Streptokinase Thrombolytic', query: 'Streptokinase thrombolytic protocol' },
    { label: '🧪 Propofol & PRIS', query: 'Tell me about Propofol Infusion Syndrome (PRIS)' },
    { label: '💉 Fentanyl & Chest Rigidity', query: 'Tell me about Fentanyl and Rigid Chest Syndrome' },
    { label: '💤 Midazolam Monograph', query: 'Midazolam monograph and sedation loading' },
    { label: '🌀 Ketamine Analgesia', query: 'Ketamine induction and sub-dissociative infusion' },
    { label: '🫀 Milrinone Inodilator', query: 'Milrinone inodilator dosing and renal adjustment' },
    { label: '⚡ Nitroprusside Toxicity', query: 'Sodium Nitroprusside cyanide toxicity' },
    { label: '🧊 Rocuronium & RSI', query: 'Rocuronium RSI dosing and paralysis protocol' },
    { label: '🔄 Sugammadex Reversal', query: 'How do I dose Sugammadex for Rocuronium reversal?' },
    { label: '💧 Furosemide Diuretic', query: 'Furosemide loop diuretic dosing and ototoxicity' },
    { label: '🛡️ N-Acetylcysteine (NAC)', query: 'N-Acetylcysteine 3-bag protocol' },
    { label: '💊 MgSO4 Magnesium', query: 'Magnesium Sulfate Torsades and Eclampsia protocol' },
    { label: '⚡ K+ Potassium Protocol', query: 'Potassium replacement IV rate limits' },
    { label: '💧 Na+ Hypertonic 3%', query: 'Hypertonic 3% NaCl hyponatremia and ODS warning' },
    { label: '🧪 NaHCO3 Bicarbonate', query: 'Sodium Bicarbonate IV push indications' }
  ];

  const compatOptions = [
    { label: '❌ Furosemide + Amiodarone', query: 'Is Furosemide compatible with Amiodarone at Y-site?' },
    { label: '❌ Bicarbonate + Pressors', query: 'Is Sodium Bicarbonate compatible with Norepinephrine?' },
    { label: '❌ Bicarbonate + Calcium', query: 'Is Sodium Bicarbonate compatible with Calcium Gluconate?' },
    { label: '🧪 Full Y-Site Matrix', query: 'Y-site physical line compatibility summary' }
  ];

  const guidelineOptions = [
    { label: '🛡️ Surviving Sepsis Pressors', query: 'What are the Surviving Sepsis Campaign pressor guidelines?' },
    { label: '🧠 SCCM PADIS Sedation', query: 'What are the SCCM PADIS guidelines for ICU sedation?' },
    { label: '🫁 ARDS Neuromuscular Blockade', query: 'ARDS neuromuscular blockade guidelines' },
    { label: '🩸 ICU Glycemic Target', query: 'ICU glycemic control target guidelines' }
  ];

  let response = headerText + '\n\n';
  response += buildOptionsGrid('💊 Extended Drug Monographs', drugOptions);
  response += buildOptionsGrid('❌ Y-Site Line Compatibility', compatOptions);
  response += buildOptionsGrid('📋 Clinical Practice Guidelines', guidelineOptions);

  return response;
}

// ── NLP Query Matcher ──
const lineDrugs = ["Heparin", "Dopamine", "Dobutamine", "Norepinephrine", "Epinephrine", "Vasopressin", "Isosorbide dinitrate", "Nitroglycerin", "Nicardipine", "Amiodarone", "Esmolol", "Dexmedetomidine", "Streptokinase", "Lidocaine", "Magnesium sulfate", "Potassium chloride", "3% sodium chloride", "Sodium bicarbonate", "Propofol", "Fentanyl", "Midazolam", "Ketamine", "Milrinone", "Sodium nitroprusside", "Phenylephrine", "Labetalol", "Rocuronium", "Sugammadex", "Furosemide", "Acetylcysteine", "Calcium gluconate", "Regular insulin"];
const lineEvidence = {
  "1-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Dopamine p. 450 (C)"
  ],
  "2-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Dobutamine p. 438 (C)"
  ],
  "3-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C)"
  ],
  "4-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Epinephrine (C)"
  ],
  "5-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C)"
  ],
  "7-9": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Nitroglycerin p. 894 (C)"
  ],
  "9-10": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Esmolol (C)"
  ],
  "9-11": [
    "Reported compatible",
    "Amiodarone p. 147 (C)"
  ],
  "9-13": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Lidocaine (C)"
  ],
  "9-15": [
    "Reported compatible",
    "Amiodarone p. 147 (C)"
  ],
  "9-19": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Fentanyl (C)"
  ],
  "9-20": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Midazolam (C)"
  ],
  "9-22": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Milrinone p. 830 (C)"
  ],
  "9-24": [
    "Reported compatible",
    "Amiodarone p. 147 (C)"
  ],
  "9-25": [
    "Reported compatible",
    "Amiodarone p. 147 (C) · Labetalol (C)"
  ],
  "2-30": [
    "Reported compatible",
    "Calcium gluconate (C) · Dobutamine p. 438 (C)"
  ],
  "4-30": [
    "Reported compatible",
    "Calcium gluconate (C) · Epinephrine (C)"
  ],
  "9-30": [
    "Conflict",
    "Calcium gluconate (C) · ICU Drug Study Review (secondary only) (I)"
  ],
  "11-30": [
    "Reported compatible",
    "Calcium gluconate (C)"
  ],
  "15-30": [
    "Reported compatible",
    "Calcium gluconate (C)"
  ],
  "18-30": [
    "Reported compatible",
    "Calcium gluconate (C)"
  ],
  "20-30": [
    "Reported compatible",
    "Calcium gluconate (C) · Midazolam (C)"
  ],
  "22-30": [
    "Reported compatible",
    "Calcium gluconate (C) · Milrinone p. 830 (C)"
  ],
  "25-30": [
    "Reported compatible",
    "Calcium gluconate (C) · Labetalol (C)"
  ],
  "1-2": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Dopamine p. 450 (C)"
  ],
  "2-3": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-4": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Epinephrine (C)"
  ],
  "2-5": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-7": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Nitroglycerin p. 894 (C)"
  ],
  "2-8": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Nicardipine (C)"
  ],
  "2-10": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Esmolol (C)"
  ],
  "2-11": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-12": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-13": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Lidocaine (C)"
  ],
  "2-14": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Magnesium sulfate (C)"
  ],
  "2-15": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-18": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-19": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Fentanyl (C)"
  ],
  "2-22": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Milrinone p. 830 (C)"
  ],
  "2-24": [
    "Reported compatible",
    "Dobutamine p. 438 (C)"
  ],
  "2-25": [
    "Reported compatible",
    "Dobutamine p. 438 (C) · Labetalol (C)"
  ],
  "0-1": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Heparin (C)"
  ],
  "1-3": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-4": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Epinephrine (C)"
  ],
  "1-5": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-7": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Nitroglycerin p. 894 (C)"
  ],
  "1-8": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Nicardipine (C)"
  ],
  "1-10": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Esmolol (C)"
  ],
  "1-11": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-12": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-13": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Lidocaine (C)"
  ],
  "1-14": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Magnesium sulfate (C)"
  ],
  "1-15": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-18": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-19": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Fentanyl (C)"
  ],
  "1-20": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Midazolam (C)"
  ],
  "1-22": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Milrinone p. 830 (C)"
  ],
  "1-23": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Sodium nitroprusside (C)"
  ],
  "1-24": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "1-25": [
    "Reported compatible",
    "Dopamine p. 450 (C) · Labetalol (C)"
  ],
  "1-30": [
    "Reported compatible",
    "Dopamine p. 450 (C)"
  ],
  "0-4": [
    "Reported compatible",
    "Epinephrine (C) · Heparin (C)"
  ],
  "3-4": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-5": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-7": [
    "Reported compatible",
    "Epinephrine (C) · Nitroglycerin p. 894 (C)"
  ],
  "4-8": [
    "Reported compatible",
    "Epinephrine (C) · Nicardipine (C)"
  ],
  "4-10": [
    "Reported compatible",
    "Epinephrine (C) · Esmolol (C)"
  ],
  "4-11": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-13": [
    "Reported compatible",
    "Epinephrine (C) · Lidocaine (C)"
  ],
  "4-14": [
    "Reported compatible",
    "Epinephrine (C) · Magnesium sulfate (C)"
  ],
  "4-15": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-18": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-19": [
    "Reported compatible",
    "Epinephrine (C) · Fentanyl (C)"
  ],
  "4-20": [
    "Reported compatible",
    "Epinephrine (C) · Midazolam (C)"
  ],
  "4-22": [
    "Reported compatible",
    "Epinephrine (C) · Milrinone p. 830 (C)"
  ],
  "4-23": [
    "Reported compatible",
    "Epinephrine (C) · Sodium nitroprusside (C)"
  ],
  "4-24": [
    "Reported compatible",
    "Epinephrine (C)"
  ],
  "4-25": [
    "Reported compatible",
    "Epinephrine (C) · Labetalol (C)"
  ],
  "4-28": [
    "Reported compatible",
    "Epinephrine (C) · Furosemide p. 589 (C)"
  ],
  "0-10": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "3-10": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "5-10": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "7-10": [
    "Reported compatible",
    "Esmolol (C) · Nitroglycerin p. 894 (C)"
  ],
  "8-10": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-11": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-13": [
    "Reported compatible",
    "Esmolol (C) · Lidocaine (C)"
  ],
  "10-14": [
    "Reported compatible",
    "Esmolol (C) · Magnesium sulfate (C)"
  ],
  "10-15": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-17": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-18": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-19": [
    "Reported compatible",
    "Esmolol (C) · Fentanyl (C)"
  ],
  "10-20": [
    "Reported compatible",
    "Esmolol (C) · Midazolam (C)"
  ],
  "10-23": [
    "Reported compatible",
    "Esmolol (C) · Sodium nitroprusside (C)"
  ],
  "10-24": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "10-25": [
    "Reported compatible",
    "Esmolol (C) · Labetalol (C)"
  ],
  "10-30": [
    "Reported compatible",
    "Esmolol (C)"
  ],
  "0-19": [
    "Reported compatible",
    "Fentanyl (C) · Heparin (C)"
  ],
  "3-19": [
    "Reported compatible",
    "Fentanyl (C)"
  ],
  "7-19": [
    "Reported compatible",
    "Fentanyl (C) · Nitroglycerin p. 894 (C)"
  ],
  "8-19": [
    "Reported compatible",
    "Fentanyl (C) · Nicardipine (C)"
  ],
  "15-19": [
    "Reported compatible",
    "Fentanyl (C)"
  ],
  "18-19": [
    "Reported compatible",
    "Fentanyl (C)"
  ],
  "19-20": [
    "Reported compatible",
    "Fentanyl (C) · Midazolam (C)"
  ],
  "19-22": [
    "Reported compatible",
    "Fentanyl (C) · Milrinone p. 830 (C)"
  ],
  "19-25": [
    "Reported compatible",
    "Fentanyl (C) · Labetalol (C)"
  ],
  "19-28": [
    "Reported compatible",
    "Fentanyl (C) · Furosemide p. 589 (C)"
  ],
  "0-28": [
    "Reported compatible",
    "Furosemide p. 589 (C) · Heparin (C)"
  ],
  "7-28": [
    "Reported compatible",
    "Furosemide p. 589 (C) · Nitroglycerin p. 894 (C)"
  ],
  "13-28": [
    "Reported compatible",
    "Furosemide p. 589 (C) · Lidocaine (C)"
  ],
  "15-28": [
    "Reported compatible",
    "Furosemide p. 589 (C)"
  ],
  "17-28": [
    "Reported compatible",
    "Furosemide p. 589 (C)"
  ],
  "18-28": [
    "Conflict",
    "Furosemide p. 589 (C) · ICU Drug Study Review (secondary only) (I)"
  ],
  "23-28": [
    "Reported compatible",
    "Furosemide p. 589 (C) · Sodium nitroprusside (C)"
  ],
  "28-30": [
    "Reported compatible",
    "Furosemide p. 589 (C)"
  ],
  "0-3": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-5": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-7": [
    "Reported compatible",
    "Heparin (C) · Nitroglycerin p. 894 (C)"
  ],
  "0-14": [
    "Reported compatible",
    "Heparin (C) · Magnesium sulfate (C)"
  ],
  "0-15": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-17": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-18": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-20": [
    "Reported compatible",
    "Heparin (C) · Midazolam (C)"
  ],
  "0-22": [
    "Reported compatible",
    "Heparin (C) · Milrinone p. 830 (C)"
  ],
  "0-23": [
    "Reported compatible",
    "Heparin (C) · Sodium nitroprusside (C)"
  ],
  "0-24": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "0-30": [
    "Reported compatible",
    "Heparin (C)"
  ],
  "3-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "5-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "7-25": [
    "Reported compatible",
    "Labetalol (C) · Nitroglycerin p. 894 (C)"
  ],
  "8-25": [
    "Reported compatible",
    "Labetalol (C) · Nicardipine (C)"
  ],
  "13-25": [
    "Reported compatible",
    "Labetalol (C) · Lidocaine (C)"
  ],
  "14-25": [
    "Reported compatible",
    "Labetalol (C) · Magnesium sulfate (C)"
  ],
  "15-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "17-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "18-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "20-25": [
    "Reported compatible",
    "Labetalol (C) · Midazolam (C)"
  ],
  "22-25": [
    "Reported compatible",
    "Labetalol (C) · Milrinone p. 830 (C)"
  ],
  "23-25": [
    "Reported compatible",
    "Labetalol (C) · Sodium nitroprusside (C)"
  ],
  "24-25": [
    "Reported compatible",
    "Labetalol (C)"
  ],
  "0-13": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "3-13": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "5-13": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "7-13": [
    "Reported compatible",
    "Lidocaine (C) · Nitroglycerin p. 894 (C)"
  ],
  "8-13": [
    "Reported compatible",
    "Lidocaine (C) · Nicardipine (C)"
  ],
  "11-13": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "12-13": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-14": [
    "Reported compatible",
    "Lidocaine (C) · Magnesium sulfate (C)"
  ],
  "13-15": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-17": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-18": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-19": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-20": [
    "Reported compatible",
    "Lidocaine (C) · Midazolam (C)"
  ],
  "13-23": [
    "Reported compatible",
    "Lidocaine (C) · Sodium nitroprusside (C)"
  ],
  "13-24": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "13-30": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "3-14": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "5-14": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "7-14": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "8-14": [
    "Reported compatible",
    "Magnesium sulfate (C) · Nicardipine (C)"
  ],
  "11-14": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-15": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-17": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-18": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-19": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-20": [
    "Reported compatible",
    "Magnesium sulfate (C) · Midazolam (C)"
  ],
  "14-22": [
    "Reported compatible",
    "Magnesium sulfate (C) · Milrinone p. 830 (C)"
  ],
  "14-23": [
    "Reported compatible",
    "Magnesium sulfate (C) · Sodium nitroprusside (C)"
  ],
  "14-24": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "14-30": [
    "Reported compatible",
    "Magnesium sulfate (C)"
  ],
  "3-20": [
    "Reported compatible",
    "Midazolam (C)"
  ],
  "7-20": [
    "Reported compatible",
    "Midazolam (C) · Nitroglycerin p. 894 (C)"
  ],
  "8-20": [
    "Reported compatible",
    "Midazolam (C) · Nicardipine (C)"
  ],
  "15-20": [
    "Reported compatible",
    "Midazolam (C)"
  ],
  "20-22": [
    "Reported compatible",
    "Midazolam (C) · Milrinone p. 830 (C)"
  ],
  "20-23": [
    "Reported compatible",
    "Midazolam (C) · Sodium nitroprusside (C)"
  ],
  "20-24": [
    "Reported compatible",
    "Midazolam (C)"
  ],
  "3-8": [
    "Reported compatible",
    "Nicardipine (C)"
  ],
  "7-8": [
    "Reported compatible",
    "Nicardipine (C)"
  ],
  "8-15": [
    "Reported compatible",
    "Nicardipine (C)"
  ],
  "8-22": [
    "Reported compatible",
    "Nicardipine (C) · Milrinone p. 830 (C)"
  ],
  "8-23": [
    "Reported compatible",
    "Nicardipine (C) · Sodium nitroprusside (C)"
  ],
  "8-30": [
    "Reported compatible",
    "Nicardipine (C)"
  ],
  "3-7": [
    "Reported compatible",
    "Nitroglycerin p. 894 (C)"
  ],
  "7-18": [
    "Reported compatible",
    "Nitroglycerin p. 894 (C)"
  ],
  "7-23": [
    "Reported compatible",
    "Nitroglycerin p. 894 (C) · Sodium nitroprusside (C)"
  ],
  "3-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "5-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "15-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "17-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "18-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "19-23": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "22-23": [
    "Reported compatible",
    "Sodium nitroprusside (C) · Milrinone p. 830 (C)"
  ],
  "23-24": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "23-30": [
    "Reported compatible",
    "Sodium nitroprusside (C)"
  ],
  "22-28": [
    "Conflict",
    "Milrinone p. 830 (C) · Furosemide p. 589 (I)"
  ],
  "7-22": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "3-22": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "15-22": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "18-22": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "22-26": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "17-22": [
    "Conflict",
    "Milrinone p. 830 (C) · ICU Drug Study Review (secondary only) (I)"
  ],
  "5-22": [
    "Reported compatible",
    "Milrinone p. 830 (C)"
  ],
  "9-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Amiodarone p. 147 (C)"
  ],
  "2-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Dobutamine p. 438 (C)"
  ],
  "10-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Esmolol (C)"
  ],
  "0-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Heparin (C)"
  ],
  "14-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C)"
  ],
  "20-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C)"
  ],
  "22-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Milrinone p. 830 (C)"
  ],
  "7-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Nitroglycerin p. 894 (C)"
  ],
  "23-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C) · Sodium nitroprusside (C)"
  ],
  "15-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C)"
  ],
  "18-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C)"
  ],
  "17-31": [
    "Reported compatible",
    "Regular insulin p. 682 (C)"
  ],
  "28-31": [
    "Reported compatible",
    "Furosemide p. 589 (C)"
  ],
  "13-31": [
    "Reported compatible",
    "Lidocaine (C)"
  ],
  "9-28": [
    "Reported incompatible",
    "Amiodarone p. 147 (I)"
  ],
  "0-9": [
    "Reported incompatible",
    "Amiodarone p. 147 (I) · Heparin (I)"
  ],
  "9-17": [
    "Reported incompatible",
    "Amiodarone p. 147 (I)"
  ],
  "2-17": [
    "Reported incompatible",
    "Dobutamine p. 438 (I)"
  ],
  "10-28": [
    "Reported incompatible",
    "Esmolol (I) · Furosemide p. 589 (I)"
  ],
  "25-28": [
    "Reported incompatible",
    "Furosemide p. 589 (I) · Labetalol (I)"
  ],
  "20-28": [
    "Reported incompatible",
    "Furosemide p. 589 (I) · Midazolam (I)"
  ],
  "8-28": [
    "Reported incompatible",
    "Furosemide p. 589 (I) · Nicardipine (I)"
  ],
  "17-20": [
    "Reported incompatible",
    "Midazolam (I)"
  ],
  "1-31": [
    "Reported incompatible",
    "Regular insulin p. 682 (I) · Dopamine p. 450 (I)"
  ],
  "3-31": [
    "Reported incompatible",
    "Regular insulin p. 682 (I)"
  ],
  "25-31": [
    "Reported incompatible",
    "Labetalol (I)"
  ],
  "2-28": [
    "Review only",
    "ICU Drug Study Review (secondary only) (I)"
  ],
  "4-17": [
    "Review only",
    "ICU Drug Study Review (secondary only) (I)"
  ],
  "3-17": [
    "Review only",
    "ICU Drug Study Review (secondary only) (I)"
  ],
  "17-30": [
    "Review only",
    "ICU Drug Study Review (secondary only) (I)"
  ],
  "17-18": [
    "Review only",
    "ICU Drug Study Review (secondary only) (I)"
  ],
  "9-18": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "3-30": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "5-30": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "3-28": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "5-28": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "3-18": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "5-18": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "3-5": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ],
  "5-17": [
    "Review only",
    "ICU Drug Study Review (secondary only) (C)"
  ]
};

// NotebookLM extraction, 2026-12-13. See reference/ysite-*.md for limits.
function simpleChatAnswer(input) {
  const q = input.toLowerCase().trim().replace(/[?.!]+$/, '').replace(/\s+/g, ' ');
  if (/^(hi|hello|hey|help|menu|options|who are you|what can you do|what can you help (me )?with|how do i use this)$/.test(q))
    return 'Hi! I can help with ICU medications, drip calculations and Y-site compatibility. Try “What is norepinephrine?” For a Y-site question, name both IV drugs. Leave out patient identifiers.';
  if (/^(what is map|what does map stand for|map meaning)$/.test(q))
    return 'In critical care, MAP stands for mean arterial pressure. It’s the average pressure in the arteries over one heartbeat.';
}

function lineQuestion(input, history = []) {
  const normalize = s => s.toLowerCase().replace(/[-‐‑–]/g, ' ').replace(/\s+/g, ' ').trim();
  const aliases = {
    0:['ufh'],3:['norepi','noradrenaline','levophed','nor epinephrine'],
    4:['epi','adrenaline'],6:['isoket'],7:['ntg'],8:['cardene'],9:['cordarone','amio'],
    11:['precedex'],14:['mgso4'],15:['kcl','k cl','k c l'],16:['3% nacl'],
    17:['nahco3','bicarb','bicarbonate'],18:['diprivan'],20:['versed','dormicum'],
    23:['nitroprusside'],28:['lasix'],29:['nac'],31:['insulin regular']
  };
  function identify(s) {
    const words = ' '+s.replace(/[^a-z0-9%]+/g,' ')+' ';
    return lineDrugs.map((name,i)=>[name.toLowerCase(),...(aliases[i] || [])]
      .some(term=>words.includes(' '+term+' ')) ? i : -1).filter(i=>i>=0);
  }
  const intent = /compatib|\b(?:y|why) ?(?:site|port|sight)|same (?:iv )?(?:line|port|lumen|access|tubing)|co ?infus|piggyback|\bmix|run together|infuse together|share (?:a |the )?line/;
  let q = normalize(input);
  const prior = history.at(-1)?.content || '';
  if (prior.startsWith('Which potassium') && /^(yes|kcl|potassium chloride|k cl)[.!? ]*$/.test(q)) {
    q = normalize(history.at(-2)?.content || '').replace(/\bpotassium\b/g,'potassium chloride');
  } else if (prior.startsWith('Which other IV drug') && lineDrugs.some((name,i) =>
    [name.toLowerCase(), ...(aliases[i] || [])].includes(q.replace(/[?.!]+$/, '')) && !identify(normalize(prior)).includes(i))) {
    q = normalize(history.at(-2)?.content || '')+' '+q;
  }
  if (!intent.test(q)) return null;
  if (/\b(bag|syringe|admixture)\b|\bmix/.test(q) && !/y ?(site|port)/.test(q))
    return 'Do you mean separate infusions meeting at a Y-site? This lookup cannot assess mixing in one container.';
  const ids = identify(q);
  if (ids.length>2) return 'Three or more drugs require a dedicated review by pharmacy. Pair results cannot establish multi-drug compatibility.';
  if (/\bpotassium\b(?! chloride)/.test(q)) return 'Which potassium product do you mean? Is it potassium chloride (KCl)?';
  if (/\binsulin\b/.test(q) && !ids.includes(31)) return 'Which insulin product and other infusion are you asking about? Please name both.';
  if (ids.length!==2) return ids.length ? 'Which other IV drug would share the Y-site with '+lineDrugs[ids[0]]+'?' : 'Which two IV drugs are you asking about? Please include concentrations and diluents.';
  const key=ids.join('-'), pair=ids.map(i=>lineDrugs[i]).join(' + ');
  const note=' Verify both products, concentrations and diluents with pharmacy before sharing a line.';
  if (key==='9-28') return '**Incompatible under the tested conditions** — '+pair+'. Precipitation in D5W at amiodarone 6 mg/mL and furosemide 10 mg/mL. Davis’s Drug Guide for Nurses, 11th ed., amiodarone p. 147 (notebook index).'+note+'[[ref:amioLasix]]';
  const entry=lineEvidence[key];
  if (!entry || entry[0]==='Review only') return '**Y-site compatibility unconfirmed** — '+pair+'. '+(key==='3-15'?'The Davis chart columns could not be read reliably.':'No direct book entry was retrieved for this pair.')+note+'[[ref:ysite]]';
  const [status,source]=entry;
  return '**Y-site '+(status==='Conflict'?'sources disagree':'result requires verification')+'** — '+pair+'. No pair-specific test conditions verified.'+note+
    '\n\nNotebookLM extraction for review only · '+status+' · Davis’s Drug Guide for Nurses, 11th ed. (2009), IV Y-site lists · '+source.replaceAll('(C)','(reported compatible)').replaceAll('(I)','(reported incompatible)')+'[[ref:ysite]]';
}

function processPharmacyQuery(input) {
  const simple = simpleChatAnswer(input);
  if (simple) return simple;
  const query = input.toLowerCase().trim();

  if (!query) {
    return generateOptionsMenu('');
  }

  const result = lineQuestion(input, chatHistory);
  if (result) return result;

  // 2. Specific Drug Monograph Search
  if (query.includes('heparin') || query.includes('aptt') || query.includes('anti-xa') || query.includes('hit') || query.includes('protamine')) {
    const mono = PHARMACY_KB.monographs.heparin;
    return `### 🩸 ${mono.name} Monograph & Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **ICU Dosing**: **${mono.dosing}**
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Critical Warning & Reversal**: ${mono.warnings}[[ref:heparin]]`;
  }

  if (query.includes('dopamine') || query.includes('intropin')) {
    const mono = PHARMACY_KB.monographs.dopamine;
    return `### 💉 ${mono.name} Monograph & Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **Dosing Ranges**: **${mono.dosing}**
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Clinical Warning**: ${mono.warnings}[[ref:dopamine]]`;
  }

  if (query.includes('dobutamine') || query.includes('dobutrex')) {
    const mono = PHARMACY_KB.monographs.dobutamine;
    return `### 🫀 ${mono.name} Inotrope Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **Dosing**: **${mono.dosing}**
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Clinical Warning**: ${mono.warnings}[[ref:dobutamine]]`;
  }

  if (/\bnorepi\b/.test(query) || query.includes('norepinephrine') || query.includes('levophed') || query.includes('noradrenalin')) {
    const mono = PHARMACY_KB.monographs.norepinephrine;
    return `### ⚡ ${mono.name} Vasopressor Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **ICU Dosing**: **${mono.dosing}**
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Safety & Central Line Warning**: ${mono.warnings}[[ref:norepinephrine]]`;
  }

  if (query.includes('epinephrine') || query.includes('adrenaline') || query.includes('anaphylaxis')) {
    const mono = PHARMACY_KB.monographs.epinephrine;
    return `### 💉 ${mono.name} Monograph & Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **Dosing Protocols**: **${mono.dosing}**
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Clinical Considerations**: ${mono.warnings}[[ref:epinephrine]]`;
  }

  if (query.includes('vasopressin') || query.includes('argipressin') || query.includes('adh')) {
    const mono = PHARMACY_KB.monographs.vasopressin;
    return `### 💧 ${mono.name} Monograph & ICU Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism of Action**: ${mono.mechanism}
* **ICU Dosing (Fixed)**: **${mono.dosing}**
* **Standard Preparation**: 20 units / 100 mL (0.2 u/mL) → **0.03 units/min = 9.0 mL/hr**
* **Fluid-Restricted Prep**: 40 units / 100 mL (0.4 u/mL) → **0.03 units/min = 4.5 mL/hr**
* **Safety & Line Requirement**: ${mono.warnings}[[ref:vasopressin]]`;
  }

  if (query.includes('isoket') || query.includes('isosorbide dinitrate')) {
    const mono = PHARMACY_KB.monographs.isoket;
    return `### 🫀 ${mono.name} Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Warning**: ${mono.warnings}[[ref:isoket]]`;
  }

  if (query.includes('ntg') || query.includes('nitroglycerin') || query.includes('glyceryl trinitrate')) {
    const mono = PHARMACY_KB.monographs.ntg;
    return `### 🫀 ${mono.name} Vasodilator Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Tubing & Line Warning**: ${mono.warnings}[[ref:ntg]]`;
  }

  if (query.includes('nicardipine') || query.includes('cardene')) {
    const mono = PHARMACY_KB.monographs.nicardipine;
    return `### 🩸 ${mono.name} Vasodilator Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Site Warning**: ${mono.warnings}[[ref:nicardipine]]`;
  }

  if (query.includes('cordarone') || query.includes('amiodarone')) {
    const mono = PHARMACY_KB.monographs.cordarone;
    return `### 🫀 ${mono.name} Antiarrhythmic Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing Protocols**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Filter & Y-Site Warning**: ${mono.warnings}[[ref:cordarone]]`;
  }

  if (query.includes('esmolol') || query.includes('brevibloc')) {
    const mono = PHARMACY_KB.monographs.esmolol;
    return `### ⚡ ${mono.name} Beta-Blocker Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Warning**: ${mono.warnings}[[ref:esmolol]]`;
  }

  if (query.includes('precedex') || query.includes('dexmedetomidine')) {
    const mono = PHARMACY_KB.monographs.precedex;
    return `### 💤 ${mono.name} Sedation Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **ICU Sedation Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **PADIS Advantage**: ${mono.warnings}[[ref:precedex]]`;
  }

  if (query.includes('streptokinase') || query.includes('thrombolytic') || query.includes('clot buster')) {
    const mono = PHARMACY_KB.monographs.streptokinase;
    return `### 🫁 ${mono.name} Thrombolytic Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing Protocols**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Antibody & Allergic Warning**: ${mono.warnings}[[ref:streptokinase]]`;
  }

  if (query.includes('lidocaine') || query.includes('xylocaine') || query.includes('last')) {
    const mono = PHARMACY_KB.monographs.lidocaine;
    return `### ⚡ ${mono.name} Antiarrhythmic Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Toxicity (LAST) Warning**: ${mono.warnings}[[ref:lidocaine]]`;
  }

  if (query.includes('mgso4') || query.includes('magnesium') || query.includes('torsades') || query.includes('eclampsia')) {
    const mono = PHARMACY_KB.monographs.mgso4;
    return `### 💊 ${mono.name} Monograph & Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Toxicity Antidote Warning**: ${mono.warnings}[[ref:mgso4]]`;
  }

  if (query.includes('potassium') || query.includes('k+') || query.includes('kcl') || query.includes('hypokalemia')) {
    const mono = PHARMACY_KB.monographs.potassium;
    return `### ⚡ ${mono.name} Replacement Protocol
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **IV Infusion Rate Limits**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Fatal IV Push Warning**: ${mono.warnings}[[ref:potassium]]`;
  }

  if (query.includes('sodium') || query.includes('na+') || query.includes('hypertonic') || query.includes('3%') || query.includes('ods')) {
    const mono = PHARMACY_KB.monographs.sodium;
    return `### 💧 ${mono.name} Hypertonic Saline Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Central Pontine Myelinolysis (ODS) Warning**: ${mono.warnings}[[ref:sodium]]`;
  }

  if (query.includes('bicarbonate') || query.includes('nahco3') || query.includes('bicarb')) {
    const mono = PHARMACY_KB.monographs.nahco3;
    return `### 🧪 ${mono.name} Systemic Alkalinizer Monograph
* **Pharmacologic Class**: ${mono.class}
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Y-Site Precipitation Warning**: ${mono.warnings}[[ref:nahco3]]`;
  }

  if (query.includes('propofol') || query.includes('diprivan') || query.includes('pris')) {
    const mono = PHARMACY_KB.monographs.propofol;
    return `### 🧪 ${mono.name} Extended Monograph
* **Mechanism**: ${mono.mechanism}
* **ICU Sedation Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects**: ${mono.adverseEffects}
* **Critical Warning**: ${mono.warnings}[[ref:propofol]]`;
  }

  if (query.includes('fentanyl') || query.includes('rigid chest')) {
    const mono = PHARMACY_KB.monographs.fentanyl;
    return `### 💉 ${mono.name} Extended Monograph
* **Mechanism**: ${mono.mechanism}
* **ICU Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects & Rigidity Warning**: ${mono.warnings}[[ref:fentanyl]]`;
  }

  if (query.includes('midazolam') || query.includes('dormicum')) {
    const mono = PHARMACY_KB.monographs.midazolam;
    return `### 💤 ${mono.name} Monograph
* **Mechanism**: ${mono.mechanism}
* **ICU Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Guideline Warning**: ${mono.warnings}[[ref:midazolam]]`;
  }

  if (query.includes('ketamine') || query.includes('ketalar')) {
    const mono = PHARMACY_KB.monographs.ketamine;
    return `### 🌀 ${mono.name} Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing (RSI & Analgesia)**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Clinical Considerations**: ${mono.warnings}[[ref:ketamine]]`;
  }

  if (query.includes('milrinone') || query.includes('primacor')) {
    const mono = PHARMACY_KB.monographs.milrinone;
    return `### 🫀 ${mono.name} Inodilator Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Pharmacokinetics**: ${mono.pharmacokinetics}
* **Adverse Effects & Line Compatibility**: ${mono.warnings}[[ref:milrinone]]`;
  }

  if (query.includes('nitroprusside') || query.includes('cyanide') || query.includes('nipride')) {
    const mono = PHARMACY_KB.monographs.nitroprusside;
    return `### ⚡ ${mono.name} Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Toxicity Warnings**: ${mono.warnings}[[ref:nitroprusside]]`;
  }

  if (query.includes('phenylephrine') || query.includes('neo-synephrine')) {
    const mono = PHARMACY_KB.monographs.phenylephrine;
    return `### 💉 ${mono.name} Vasopressor Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Hemodynamic Profile**: ${mono.warnings}[[ref:phenylephrine]]`;
  }

  if (query.includes('labetalol') || query.includes('trandate')) {
    const mono = PHARMACY_KB.monographs.labetalol;
    return `### 🩸 ${mono.name} Antihypertensive Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Clinical Indications**: ${mono.warnings}[[ref:labetalol]]`;
  }

  if (query.includes('rocuronium') || query.includes('zemuron') || query.includes('paralysis') || query.includes('rsi')) {
    const mono = PHARMACY_KB.monographs.rocuronium;
    return `### 🧊 ${mono.name} Neuromuscular Blocker Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Reversal**: ${mono.warnings}[[ref:rocuronium]]`;
  }

  if (query.includes('sugammadex') || query.includes('bridion')) {
    const mono = PHARMACY_KB.monographs.sugammadex;
    return `### 🔄 ${mono.name} Reversal Agent Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing by Blockade Depth**: ${mono.dosing}
* **Pharmacokinetics & Warnings**: ${mono.warnings}[[ref:sugammadex]]`;
  }

  if (query.includes('furosemide') || query.includes('lasix') || query.includes('ototoxicity')) {
    const mono = PHARMACY_KB.monographs.furosemide;
    return `### 💧 ${mono.name} Loop Diuretic Monograph
* **Mechanism**: ${mono.mechanism}
* **Dosing**: ${mono.dosing}
* **Incompatibilities & Ototoxicity Warning**: ${mono.warnings}[[ref:furosemide]]`;
  }

  if (query.includes('nac') || query.includes('acetylcysteine') || query.includes('paracetamol') || query.includes('acetaminophen')) {
    const mono = PHARMACY_KB.monographs.nac;
    return `### 🛡️ ${mono.name} Antidote Monograph
* **Mechanism**: ${mono.mechanism}
* **IV 3-Bag Protocol**: ${mono.dosing}
* **Anaphylactoid Reaction Warning**: ${mono.warnings}[[ref:nac]]`;
  }

  // 3. Guideline Queries
  if (query.includes('sepsis') || query.includes('shock') || query.includes('surviving')) {
    return PHARMACY_KB.guidelines.sepsis + '[[ref:sepsis]]';
  }

  if (query.includes('padis') || query.includes('sedation') || query.includes('rass') || query.includes('delirium')) {
    return PHARMACY_KB.guidelines.padis + '[[ref:padis]]';
  }

  if (query.includes('ards') || query.includes('ventilator') || query.includes('dyssynchrony')) {
    return PHARMACY_KB.guidelines.ards + '[[ref:ards]]';
  }

  if (query.includes('glucose') || query.includes('glycemic') || query.includes('insulin') || query.includes('sugar')) {
    return PHARMACY_KB.guidelines.glycemic + '[[ref:glycemic]]';
  }

  // Unrecognized or vague prompt fallback -> Options Menu!
  return generateOptionsMenu(input);
}

// ── Chatbot UI Controller ──
// One utterance per tap. Never send dictated text or store audio here.
// Optional read-aloud. Only completed replies enter this path.
let playback = null;
let autoRead = false;
function stopReading() {
  if (!playback) return;
  const current = playback;
  playback = null;
  current.controller.abort();
  current.audio.pause();
  if (current.url) URL.revokeObjectURL(current.url);
  if (current.utterance) window.speechSynthesis.cancel();
  current.button.textContent = '▶ Listen';
}

function speechChunks(value) {
  const words = value.trim().split(/\s+/);
  const result = [];
  let part = '';
  for (const word of words) {
    if (word.length > 230) return [];
    if (part && (part.length + word.length > 229 || (part.length > 85 && /[.!?]$/.test(part)))) {
      result.push(part);
      part = '';
    }
    part += (part ? ' ' : '') + word;
  }
  if (part) result.push(part);
  return result;
}

function readReply(button, bubble) {
  const toggled = playback?.button === button;
  stopReading();
  if (toggled || voiceSession || document.hidden) return;
  const body = bubble.cloneNode(true);
  body.querySelectorAll('button, .chat-references, .chat-mode-note, .read-controls, .chat-options-grid').forEach(el => el.remove());
  body.querySelectorAll('table').forEach(el => el.replaceWith(' See the table in the written reply. '));
  body.querySelectorAll('br, p, li, h2, h3, h4, div').forEach(el => el.append(' '));
  const chunks = speechChunks(body.textContent);
  if (!chunks.length) { button.textContent = 'Audio unavailable'; return; }
  const state = {button, audio: new Audio(), controller: new AbortController()};
  playback = state;
  let local = false;
  function failed() {
    if (playback !== state) return;
    stopReading();
    button.textContent = 'Retry audio';
  }
  async function next(index) {
    if (playback !== state) return;
    if (state.url) URL.revokeObjectURL(state.url);
    state.url = null;
    if (index >= chunks.length) return stopReading();
    const text = chunks[index];
    const advance = () => next(index + 1);
    if (!local) {
      button.textContent = '■ Loading…';
      const request = new AbortController();
      const cancel = () => request.abort();
      state.controller.signal.addEventListener('abort', cancel);
      const timer = setTimeout(cancel, 4500);
      try {
        const response = await fetch('/api/tts', {
          method: 'POST', headers: {'Content-Type':'application/json'},
          body: JSON.stringify({text}), signal: request.signal, cache: 'no-store'
        });
        if (!response.ok || !response.headers.get('content-type')?.startsWith('audio/')) throw Error();
        const blob = await response.blob();
        if (playback !== state) return;
        state.url = URL.createObjectURL(blob);
        state.audio.src = state.url;
        state.audio.onended = advance;
        state.audio.onerror = failed;
        button.textContent = '■ Stop';
        await state.audio.play();
        return;
      } catch {
        if (playback !== state) return;
        local = true;
      } finally {
        clearTimeout(timer);
        state.controller.signal.removeEventListener('abort', cancel);
      }
    }
    // Use only a local voice so a fallback cannot forward text to another provider.
    const voice = window.speechSynthesis?.getVoices().find(v => v.localService && /^en/i.test(v.lang));
    if (!voice) return failed();
    const u = new SpeechSynthesisUtterance(text);
    state.utterance = u;
    u.voice = voice;
    u.onend = advance;
    u.onerror = failed;
    button.textContent = '■ Stop · Device';
    window.speechSynthesis.speak(u);
  }
  next(0).catch(failed);
}

function addReadButton(bubble) {
  const modal = document.getElementById('chatbotModal');
  if (!bubble || !bubble.textContent.trim() || bubble.querySelector('[onclick]')) return;
  const bar = document.createElement('div');
  bar.className = 'read-controls';
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'chatbot-suggestion-pill';
  button.textContent = '▶ Listen';
  button.addEventListener('click', () => readReply(button, bubble));
  bar.append(button, ' Check written doses and units.');
  bubble.prepend(bar);
  if (autoRead && modal?.classList.contains('open')) readReply(button, bubble);
}

let voiceSession = null;
function initVoiceInput(input) {
  const mic = document.getElementById('chatbotMic');
  const status = document.getElementById('chatbotVoiceStatus');
  const send = document.getElementById('chatbotSendBtn');
  const Recognition = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!mic || !status || !send || !window.isSecureContext || !Recognition) return;
  mic.hidden = false;
  const privacy = 'Chrome may process audio online. Keep patient identifiers out of dictation.';
  status.textContent = privacy;
  mic.addEventListener('click', () => {
    if (voiceSession) return voiceSession.stop();
    if (chatBusy || input.disabled) return;
    stopReading();
    let recognizer;
    try { recognizer = new Recognition(); }
    catch { status.textContent = 'Voice unavailable. Type your question.'; return; }
    const draft = input.value;
    let timer, stopping = false;
    function finish(message, abort = false) {
      if (voiceSession !== session) return;
      voiceSession = null;
      clearTimeout(timer);
      if (abort) { try { recognizer.abort(); } catch {} }
      input.readOnly = false;
      send.disabled = chatBusy;
      mic.setAttribute('aria-pressed', 'false');
      mic.setAttribute('aria-label', 'Dictate question');
      status.textContent = message;
    }
    const session = {
      cancel: () => finish(privacy, true),
      stop() {
        if (stopping) return;
        stopping = true;
        clearTimeout(timer);
        status.textContent = 'Finishing dictation…';
        timer = setTimeout(() => finish('No final transcript. Try again.', true), 5000);
        try { recognizer.stop(); } catch { session.cancel(); }
      }
    };
    voiceSession = session;
    recognizer.lang = navigator.language?.startsWith('en') ? navigator.language : 'en-PH';
    recognizer.continuous = false;
    recognizer.interimResults = true;
    recognizer.onstart = () => {
      if (voiceSession === session && !stopping) status.textContent = 'Listening… Tap the square to stop.';
    };
    recognizer.onresult = event => {
      if (voiceSession !== session) return;
      const parts = Array.from(event.results);
      const words = parts.map(r => r[0].transcript.trim()).join(' ').trim();
      if (!words) return;
      if (!parts.every(r => r.isFinal)) {
        status.textContent = 'Listening… ' + words.slice(-100);
        return;
      }
      const next = draft + (draft && !/\s$/.test(draft) ? ' ' : '') + words;
      if (next.length > input.maxLength) return finish('Message too long. Shorten your draft and retry.', true);
      input.value = next;
      finish('Check drug names, doses and units before sending. Omit patient identifiers.', true);
      input.scrollLeft = input.scrollWidth;
    };
    recognizer.onerror = event => {
      const messages = {
        'not-allowed': 'Allow microphone access in Chrome site settings, or type instead.',
        'service-not-allowed': 'Speech recognition is blocked. Type your question.',
        'no-speech': 'No speech detected. Tap the microphone to retry.',
        'audio-capture': 'Microphone unavailable. Check your device.',
        network: 'Voice service unavailable. Check your connection or type instead.'
      };
      finish(messages[event.error] || 'Dictation stopped. Try again or type.');
    };
    recognizer.onend = () => finish('No final transcript. Tap the microphone to retry.');
    input.readOnly = true;
    send.disabled = true;
    mic.setAttribute('aria-pressed', 'true');
    mic.setAttribute('aria-label', 'Stop dictation');
    status.textContent = 'Starting microphone…';
    timer = setTimeout(session.stop, 45000);
    try { recognizer.start(); } catch { finish('Cannot start dictation. Type your question.', true); }
  });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) voiceSession?.cancel();
  });
  window.addEventListener('pagehide', () => voiceSession?.cancel());
}

function initPharmacyChatbot() {
  const readToggle = document.getElementById('chatReadToggle');
  readToggle?.addEventListener('click', () => {
    autoRead = !autoRead;
    readToggle.setAttribute('aria-pressed', String(autoRead));
    readToggle.textContent = autoRead ? 'Read replies · On' : 'Read replies · Off';
    if (!autoRead) stopReading();
  });
  document.addEventListener('visibilitychange', () => { if (document.hidden) stopReading(); });
  window.addEventListener('pagehide', stopReading);
  const modal = document.getElementById('chatbotModal');
  const overlay = document.getElementById('chatbotOverlay');
  const chatInput = document.getElementById('chatbotInput');

  if (chatInput) {
    initVoiceInput(chatInput);
    chatInput.addEventListener('keydown', function (e) {
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        sendChatMessage();
      }
    });
  }

  if (overlay) {
    overlay.addEventListener('click', closeChatbot);
  }

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && modal && modal.classList.contains('open')) closeChatbot();
  });

  setChatMode(/^https?:$/.test(window.location.protocol) ? 'unknown' : 'offline');
}

function openChatbot() {
  const modal = document.getElementById('chatbotModal');
  const overlay = document.getElementById('chatbotOverlay');
  if (modal) modal.classList.add('open');
  if (overlay) overlay.classList.add('open');
  probeAiChat();
  
  // Focus input
  setTimeout(() => {
    const chatInput = document.getElementById('chatbotInput');
    if (chatInput) chatInput.focus();
  }, 150);
}

function closeChatbot() {
  stopReading();
  voiceSession?.cancel();
  const modal = document.getElementById('chatbotModal');
  const overlay = document.getElementById('chatbotOverlay');
  if (modal) modal.classList.remove('open');
  if (overlay) overlay.classList.remove('open');
}

function toggleChatbot() {
  const modal = document.getElementById('chatbotModal');
  if (modal && modal.classList.contains('open')) {
    closeChatbot();
  } else {
    openChatbot();
  }
}

// ── AI (online) mode ──
// The browser sends the conversation to /api/chat, which holds the API key.
// Offline builds (desktop, APK, file://) and any API failure use the local KB above.
const CHAT_API_PATH = '/api/chat';
const CHAT_FIRST_BYTE_TIMEOUT_MS = 30000;
const chatHistory = [];
let chatMode = 'unknown';
let chatBusy = false;

function aiChatPossible() {
  return /^https?:$/.test(window.location.protocol) && chatMode !== 'offline';
}

function setChatMode(mode) {
  chatMode = mode;
  const badge = document.getElementById('chatbotModeBadge');
  if (!badge) return;
  badge.classList.toggle('is-ai', mode === 'ai');
  badge.classList.toggle('is-offline', mode === 'offline' || mode === 'unavailable');
  badge.textContent = {
    ai: 'AI online',
    offline: 'Offline guide',
    unavailable: 'AI unavailable'
  }[mode] || 'Connecting';
  badge.title = mode === 'ai'
    ? 'Answers come from an AI model grounded in the app drug reference.'
    : 'Answers come from the built-in drug reference. No internet needed.';
}

// Asks the server once whether AI is configured, so the badge is right before the first question.
let chatProbe = null;
function probeAiChat() {
  if (chatProbe || !/^https?:$/.test(window.location.protocol)) return chatProbe;
  chatProbe = fetch(CHAT_API_PATH, { method: 'GET', cache: 'no-store' })
    .then(res => (res.ok ? res.json() : { ai: false }))
    .then(data => setChatMode(data && data.ai ? 'ai' : 'offline'))
    .catch(() => setChatMode('offline'));
  return chatProbe;
}

function setChatBusy(busy) {
  chatBusy = busy;
  const mic = document.getElementById('chatbotMic');
  if (mic) mic.disabled = busy;
  const inputEl = document.getElementById('chatbotInput');
  const sendBtn = document.getElementById('chatbotSendBtn');
  if (inputEl) inputEl.disabled = busy;
  if (sendBtn) sendBtn.disabled = busy;
}

async function streamAiReply() {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), CHAT_FIRST_BYTE_TIMEOUT_MS);
  let res;
  try {
    res = await fetch(CHAT_API_PATH, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ messages: chatHistory }),
      signal: controller.signal
    });
  } finally {
    clearTimeout(timer);
  }

  if (!res.ok || !res.body) {
    const err = new Error('AI request failed: ' + res.status);
    err.status = res.status;
    throw err;
  }

  const reader = res.body.getReader();
  const decoder = new TextDecoder();
  let text = '';
  let bubble = null;
  let frame = 0;
  const paint = () => {
    frame = 0;
    bubble.innerHTML = renderAiMarkdown(text.replace(SOURCE_TAG, '').replace(/\[\[ref:[a-zA-Z0-9_]*\]?$/, '')) +
      (res.headers.get('X-ICU-Source') === 'guide-v2' ? '' : pharmacyReferences(text, true));
    scrollChatToBottom();
  };

  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    text += decoder.decode(value, { stream: true });
    if (!text.trim()) continue;
    if (!bubble) {
      removeTypingIndicator();
      bubble = appendChatMessage('', 'bot');
      bubble.classList.add('ai-bubble');
    }
    if (!frame) frame = requestAnimationFrame(paint);
  }
  text += decoder.decode();
  if (!text.trim()) throw new Error('Empty AI reply');
  if (frame) cancelAnimationFrame(frame);
  paint();
  addReadButton(bubble);
  return text;
}

function answerOffline(text, note) {
  removeTypingIndicator();
  const reply = processPharmacyQuery(text);
  chatHistory.push({role:'user',content:text}, {role:'assistant',content:reply});
  let html = formatMarkdownResponse(reply.replace(SOURCE_TAG, '')) + pharmacyReferences(reply, false);
  if (note) html = `<div class="chat-mode-note">${note}</div>` + html;
  addReadButton(appendChatMessage(html, 'bot'));
}

async function sendChatMessage() {
  stopReading();
  if (voiceSession) return;
  const inputEl = document.getElementById('chatbotInput');
  if (!inputEl || chatBusy) return;
  const text = inputEl.value.trim();
  if (!text) return;

  appendChatMessage(text, 'user');
  inputEl.value = '';
  showTypingIndicator();

  if (lineQuestion(text, chatHistory)) return answerOffline(text);
  if (chatMode === 'unknown') await probeAiChat();

  if (!aiChatPossible()) {
    setTimeout(() => answerOffline(text), 300);
    return;
  }

  setChatBusy(true);
  chatHistory.push({ role: 'user', content: text });
  try {
    const reply = await streamAiReply();
    chatHistory.push({ role: 'assistant', content: reply });
    setChatMode('ai');
  } catch (err) {
    chatHistory.pop();
    let note = 'AI is unavailable right now. Showing the offline guide.';
    if (err.status === 429) {
      note = 'Question limit reached. Showing the offline guide. Try AI again in a few minutes.';
    } else if (err.status === 404 || err.status === 405) {
      note = 'AI is not set up on this site yet. Showing the offline guide.';
      setChatMode('offline');
    } else if (err.status === 503) {
      note = 'AI has no API key on this server. Showing the offline guide.';
      setChatMode('offline');
    } else if (!err.status) {
      note = 'Cannot reach the AI server (no connection). Showing the offline guide.';
      setChatMode('unavailable');
    } else {
      // Transient failure: show it, but try AI again on the next question.
      setChatMode('unavailable');
    }
    answerOffline(text, note);
  } finally {
    setChatBusy(false);
    inputEl.focus();
  }
}

function resetChat() {
  stopReading();
  voiceSession?.cancel();
  chatHistory.length = 0;
  const messagesEl = document.getElementById('chatbotMessages');
  if (!messagesEl) return;
  const greeting = messagesEl.firstElementChild;
  messagesEl.replaceChildren();
  if (greeting) messagesEl.appendChild(greeting);
  const inputEl = document.getElementById('chatbotInput');
  if (inputEl && !chatBusy) inputEl.focus();
}

function askSuggestedQuestion(text) {
  if (voiceSession) return;
  const inputEl = document.getElementById('chatbotInput');
  if (inputEl) {
    inputEl.value = text;
    sendChatMessage();
  }
}

function appendChatMessage(content, sender) {
  const messagesEl = document.getElementById('chatbotMessages');
  if (!messagesEl) return;

  const msgDiv = document.createElement('div');
  msgDiv.className = `chat-bubble ${sender}-bubble`;

  if (sender === 'user') {
    msgDiv.textContent = content;
  } else {
    msgDiv.innerHTML = content;
  }

  messagesEl.appendChild(msgDiv);
  scrollChatToBottom();
  return msgDiv;
}

function scrollChatToBottom() {
  const messagesEl = document.getElementById('chatbotMessages');
  if (messagesEl) messagesEl.scrollTop = messagesEl.scrollHeight;
}

function showTypingIndicator() {
  const messagesEl = document.getElementById('chatbotMessages');
  if (!messagesEl) return;

  const indicator = document.createElement('div');
  indicator.id = 'chatbotTypingIndicator';
  indicator.className = 'chat-bubble bot-bubble typing-dots';
  indicator.innerHTML = '<span>.</span><span>.</span><span>.</span>';
  messagesEl.appendChild(indicator);
  messagesEl.scrollTop = messagesEl.scrollHeight;
}

function removeTypingIndicator() {
  const indicator = document.getElementById('chatbotTypingIndicator');
  if (indicator) indicator.remove();
}

function formatMarkdownResponse(markdown) {
  // Simple custom renderer for markdown headers, bolding, lists, and code/table formatting
  let html = markdown
    .replace(/^### (.*$)/gim, '<h4 class="chat-h4">$1</h4>')
    .replace(/^## (.*$)/gim, '<h3 class="chat-h3">$1</h3>')
    .replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')
    .replace(/\*(.*?)\*/g, '<em>$1</em>')
    .replace(/^\* (.*$)/gim, '<li class="chat-li">$1</li>')
    .replace(/\n\n/g, '<br><br>');

  // Wrap lists
  html = html.replace(/(<li class="chat-li">.*<\/li>)/gms, '<ul class="chat-ul">$1</ul>');
  return html;
}

function escapeChatHtml(text) {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

// Safe Markdown for AI text: escape everything first, then add a small set of tags.
function renderAiInline(text) {
  return escapeChatHtml(text)
    .replace(/`([^`]+)`/g, '<code class="chat-code">$1</code>')
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*\w])\*([^*\s][^*]*?)\*(?!\w)/g, '$1<em>$2</em>')
    .replace(/(^|[^_\w])_([^_\s][^_]*?)_(?!\w)/g, '$1<em>$2</em>');
}

function renderAiMarkdown(markdown) {
  const lines = String(markdown).replace(/\r/g, '').split('\n');
  const out = [];
  let list = null;
  let para = [];

  const flushPara = () => {
    if (para.length) out.push(`<p class="chat-p">${para.map(renderAiInline).join('<br>')}</p>`);
    para = [];
  };
  const closeList = () => {
    if (list) out.push(`</${list}>`);
    list = null;
  };
  const isTableRow = line => /^\s*\|.*\|\s*$/.test(line);
  const cells = line => line.trim().replace(/^\||\|$/g, '').split('|').map(c => c.trim());

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const heading = line.match(/^\s*(#{1,4})\s+(.*)$/);
    const bullet = line.match(/^\s*[-*•]\s+(.*)$/);
    const numbered = line.match(/^\s*\d+[.)]\s+(.*)$/);

    if (isTableRow(line) && i + 1 < lines.length && /^\s*\|?[\s:|-]+\|?\s*$/.test(lines[i + 1]) && lines[i + 1].includes('-')) {
      flushPara();
      closeList();
      const head = cells(line);
      let html = '<div class="chat-table-wrap"><table class="chat-table"><thead><tr>' +
        head.map(c => `<th>${renderAiInline(c)}</th>`).join('') + '</tr></thead><tbody>';
      i += 2;
      while (i < lines.length && isTableRow(lines[i])) {
        html += '<tr>' + cells(lines[i]).map(c => `<td>${renderAiInline(c)}</td>`).join('') + '</tr>';
        i++;
      }
      i--;
      out.push(html + '</tbody></table></div>');
    } else if (heading) {
      flushPara();
      closeList();
      const tag = heading[1].length <= 2 ? 'h3' : 'h4';
      out.push(`<${tag} class="chat-${tag}">${renderAiInline(heading[2])}</${tag}>`);
    } else if (bullet || numbered) {
      flushPara();
      const type = bullet ? 'ul' : 'ol';
      if (list !== type) {
        closeList();
        out.push(`<${type} class="chat-${type}">`);
        list = type;
      }
      out.push(`<li class="chat-li">${renderAiInline((bullet || numbered)[1])}</li>`);
    } else if (!line.trim()) {
      flushPara();
      closeList();
    } else if (/^\s*(---|\*\*\*)\s*$/.test(line)) {
      flushPara();
      closeList();
      out.push('<hr class="chat-hr">');
    } else {
      closeList();
      para.push(line.trim());
    }
  }
  flushPara();
  closeList();
  return out.join('');
}

document.addEventListener('DOMContentLoaded', initPharmacyChatbot);
