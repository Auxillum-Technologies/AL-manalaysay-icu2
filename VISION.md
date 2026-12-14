<!-- vision: author-approved 2026-12-11 -->

# ICU Drip Vision

`ICU Drip` exists so that an ICU nurse can turn a prescribed dose and a known mixture into the correct flow rate, and back, without bedside arithmetic.
It serves ICU nurses, physicians, and pharmacists, and its default content follows Philippine hospital practice.
It reaches them through www.icudrip.com, an Android app that works offline, and AI assistants that connect to its tools.
It owns exactly one thing: correct, checkable bedside calculations for critical care.

## One tested calculator behind every screen

Every flow rate, dose, dosing table, and deficit that a calculator screen shows comes from one tested calculation core.
The core is a pure library with no user interface, and a channel drops its own copy of a formula when the core reaches it.
Until the Rust core reaches the website, a channel may keep its own copy of a formula only if that copy has its own tests.
A formula change ships with tests whose expected values come from the standard formula or a pharmacist-checked reference case, never from the code under test.
The calculator never fills a blank number field: a blank or mismatched value gets a message, and no typed value carries over from the last drug or panel.
Each result shows its unit and the arithmetic behind it, so a nurse can check it by hand.
The Android app writes volumes in mL, never cc.

## AI answers show their work

The website chat may do dose arithmetic and may give the first-line dose first in an emergency, and it shows each step with its units.
The on-device model in the Android app only explains and searches the reviewed study guide, and it never computes or recommends a dose.
Basic drug questions are answered from the study guide before any model runs.
Tools that ICU Drip gives to outside assistants are read-only, and the arithmetic tool takes a prescribed dose, a confirmed concentration, and a weight only for a weight-based dose.
A tool may return the typical dose range of a drug from ICU Drip data.
No tool selects a dose for a patient or fills in a missing input, and every AI surface tells the user to verify the answer before use.

## Identifiers stay with the clinician

Patient data means anything that identifies a patient, such as a name, a record number, a bed, or a birth date.
ICU Drip never sends patient data, and every AI surface tells users not to enter patient identifiers.
A weight and a dose without an identifier may go to an AI service when the user asks for arithmetic.
The website may count use without cookies, such as page views, country, device type, and which calculator opens, but never a typed value.
The sponsor may receive these usage events in raw form, which carry no identifier and no typed value.
Version 0.1 of the Android app has no internet permission.
A later version may add one network use: a daily download of signed, pharmacist-checked drug-data corrections, whose request carries nothing but the app version.
The privacy policy states what each channel actually sends, and a change that makes the policy false ships together with the policy change.

## Reviewed, neutral, and honest clinical content

A pharmacist signs off drug data and clinical text, and that sign-off gates each Android release and each drug-data update.
On the website, a correction of a known error ships at once, and a pharmacist checks it afterwards.
A hospital may load its own preset mixtures in place of the default set.
Drug names are generic, and no drug brand appears in clinical content.
ICU Drip makes no claim it cannot show: no unverified rating, no implied institutional endorsement, and no clinical reliability claim without evidence.
Each calculator opens behind the liability disclaimer.
The author's identity and clinical affiliations stay private.

## Sponsors buy visibility, not influence

ICU Drip is free to use, and a sponsor buys labelled visibility and usage reports, never influence.
A sponsor may appear on the website home page above the drug grid, on each drug reference page below its tables, and as one credit line on the About screen of the Android app.
A chat answer about a drip set or a pump may use a pharmacist-checked catalogue of the sponsor's devices, labelled Sponsor information.
No sponsor content appears in a calculator, a dosing table or its export, or the disclaimer.
A sponsor never shapes drug data or clinical text, and never pays for or takes part in the pharmacist review.

## Scope

ICU Drip is not a prescribing tool, an order-entry system, a patient record, or a substitute for clinical judgment, institutional protocol, or a pharmacist.
Its calculators cover bedside critical care: drips, electrolyte deficits, basic dose formulas, and arterial blood gas interpretation.
The website stays permanently, and the Android app is a second channel, not a replacement.
Signing keys, API keys, and patient data never enter the repository.

A change aligns when it makes a computed number more correct, more checkable, or faster to reach at the bedside, with tests from an outside source, or when it moves a channel onto the one calculation core.
A change should be resisted when it ships a formula without tests, fills a value the nurse did not type, or lets the on-device model produce a dose.
A change should be resisted when it sends a patient identifier, sends a typed value without a user action, puts a sponsor into a calculator, a dosing table, or the pharmacist review, or makes a claim the project cannot show.

Status: approved by the project owner on 2026-12-11.

## Evidence

Each principle above comes from the repository history or from a decision of the project owner.
Commit hashes refer to the `main` branch of the ICU Drip repository.
"Owner decision" means a decision that the project owner made on 2026-12-11, during the planning of the Android app or the review of this vision, and that is not yet in the repository.

### Identity

- `llms.txt` describes a free bedside calculator that converts a desired dose to a pump flow rate and back.
- `README.md` describes a drip rate calculator for bedside clinical use, with dose-to-rate and rate-to-dose modes.
- `llms.txt` names the audience: ICU nurses, physicians, and pharmacists.
- `iv-end-time.js` assumes Philippine time, and `README.md` says that some mixtures follow local hospital standards.
- Owner decision: www.icudrip.com stays permanently, and the Android app is a second channel.

### One tested calculator behind every screen

- Owner decision: the Android app is 100% Rust, and its calculation core is a separate library that can also compile to WebAssembly, so that the website can move onto it later.
- `scripts/load-drugs.cjs` already loads the calculator's own `calculateDoseToRate` for the drug reference pages, so those pages and the calculator share one formula.
- `lib/chatgpt-tools.js` has its own formula with its own tests in `tests/chatgpt-mcp.test.cjs`, which the interim rule allows until the core reaches the website.
- Commits 9817c05 and a8b86c1 fixed calculator defects and added `tests/calc-defects.test.cjs` and `tests/small-defects.test.cjs`.
  The first test file takes its expected values from the standard infusion formulas, and the second from the defect reports and the injection formula, never from the code.
- Commit 9817c05 clears the weight and the custom mix when a drug opens, and shows a message for a blank volume instead of a default of 250 mL.
- Commit a8b86c1 clears lab values when a panel opens, and makes the injection proof show both doses in one unit.
- Owner decision: the Android app writes volumes in mL, never cc.

### AI answers show their work

- `api/chat.js` tells the website chat to show each calculation step with units, and to give the first-line dose first in an emergency.
- Owner decision: the planned on-device model only explains and searches the reviewed study guide, and never computes or recommends a dose.
- Commit 0136536 and `lib/drug-reference.js` answer basic drug questions from `reference/icu-drug-study-guide-v2.md` before any model runs.
- Commit a729055, `api/mcp.js`, `lib/chatgpt-tools.js`, and `docs/chatgpt-integration.md` define read-only tools that never select a dose or assume a missing input.
- Owner decision: a tool may return the typical dose range of a drug.
- The chat window in `index.html` and the tool warning in `lib/chatgpt-tools.js` tell the user to verify each dose.

### Identifiers stay with the clinician

- `agent-guide/index.html` says that calculator links do not encode patient details.
- `api/mcp.js` and `docs/chatgpt-integration.md` tell users not to send patient identifiers.
- Owner decisions: a weight and a dose without an identifier may go to an AI tool, the website may count use without cookies, and the sponsor may receive those usage events.
- Owner decision: version 0.1 of the Android app has no internet permission, and a later version may add a signed drug-data download.
- Owner decision: the Android dosing table export goes through the Android share menu, which the user starts.
- `privacy-policy.html` describes the offline apps, the website chat, and the AI assistant connector, so any usage counting needs a policy change before or with its release.

### Reviewed, neutral, and honest clinical content

- Owner decision: a signed pharmacist checklist, with its corrections applied, gates the Android release.
- Commit a8e96e5 corrected a norepinephrine bolus note that was 10 times too low.
  The wrong value was in `app.js` from the first commit, and the fix shipped 14 minutes after commit a8990ca put it on a drug reference page, with no recorded pharmacist check.
- Owner decision: a hospital may load its own preset mixtures.
- Commits 318ea36 and 562fa38 replaced brand names with generic names.
- Commit a8990ca removed an unverified rating, and `about/index.html` states that reported testing is not an institutional endorsement or an independent validation.
- `docs/chatgpt-integration.md` says not to submit an unsupported clinical reliability claim.
- `index.html` shows the liability disclaimer before a calculator opens, and the owner decided to keep it in the Android app.
- Commit df2cb54 made the author anonymous and removed the clinical affiliations.

### Sponsors buy visibility, not influence

- Owner decisions: a labelled sponsor may appear on the home page above the drug grid, on each drug reference page below its tables, and as one credit line on the About screen of the Android app.
- Owner decision: a chat answer about a drip set or a pump may use a pharmacist-checked catalogue of the sponsor's devices, labelled Sponsor information.
- Owner decisions: no sponsor content goes on a dosing table or its export, and a sponsor never pays for the pharmacist review.

### Scope

- `index.html` states that the app is a bedside calculation aid and not a substitute for clinical judgment, institutional protocol, or a pharmacist.
- `lib/chatgpt-tools.js` states that its arithmetic does not select or validate a drug dose.
- Owner decision: arterial blood gas interpretation is in scope.
- Owner decision: the Android signing key never goes into git, and `.gitignore` keeps the `.env` file with the API keys out of the repository.
