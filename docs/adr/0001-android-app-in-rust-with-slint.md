# ADR 0001: The Android app is 100% Rust with a Slint user interface

Status: accepted, 2026-12-11.

## Context

The website www.icudrip.com stays.
The Android app is a second channel for the same calculators.
The old app in `android-apk/` is a WebView wrapper around the website.

The captain decided these points:

- The app is a full native rewrite of the calculator logic and the drug data, with no WebView.
- The app is written in Rust only, including the user interface.
- The user interface uses Slint.
- The calculation core is a separate library that also compiles to WebAssembly, so that a later task can move the website onto it.
- The app is fully offline and has no internet permission.
- The app runs on Android 8.0 (API 26) or newer.

A spike built one calculator (Dopamine) on Rust and Slint 1.19.1.
It passed 6 of 7 criteria on the emulator.
The APK was 6.5 MB, and the app started in about 0.2 s.
It failed the TalkBack criterion, because Slint 1.19.1 has no Android accessibility bridge.

## Decision

- `android/core` (`icudrip-core`) holds the drug data, the formulas, the number formatting, and the text of every calculator screen.
  It has no dependencies and builds for Android and for `wasm32-unknown-unknown`.
- `android/app` (`icudrip-app`) is the Slint user interface over the core.
  It draws the screen blocks that the core makes, with one generic view for each kind of block.
- `android/platform` is a small Gradle project that packages the Rust library as an Android App Bundle and an APK.
  It contains no Java or Kotlin code.
  The share menu for the dosing table export calls the AndroidX `FileProvider` from Rust through JNI.
- Version 0.1 uses the released Slint 1.19.1 (captain option O1).
  The public Google Play release waits for a Slint release that contains the Android accessibility bridge (Slint PR 14976 series).
  TalkBack is tested again on that release.
  Until then, every label, field, button, and result keeps its `accessible-role` and `accessible-label`.

## How the app stays equal to the website

The website `app.js` is the specification.
`android/tools/website-oracle` runs `app.js` in node with a small DOM.
Its suites play user steps on the website and record what the page shows.
The Rust tests in `android/core/tests` play the same steps on the core and compare the text line by line.
The expected values come only from the website, from standard formulas, or from the pharmacist-checked reference cases.
They never come from the Rust code under test.

The app differs from the website in these ways only.
The section "Differences from the website" in `android/README.md` has the same list, with the reason and the test for each.

- Volumes use mL, never cc.
  A unit that then says the same unit twice shows once.
- An en dash or an em dash becomes "-".
- The app leaves out the icons (emoji) and uses tone colours instead.
- Every input resets when a calculator opens (captain decision O2).
- The arrows "→" and "↔" become "->" and "<->".
- Quick Reference shows the basic formulas as cards, without the table header.
- The tablet dosing table divides the dose by the tablet strength in mg.
- While a weight or dose field holds a partial zero (only "0" and at most one ".", for example "0.", ".0", or "00"), the app shows no result and no message.
  Every other weight or dose of 0 or less, for example "-1" or "-0", shows a message and no result.
- The Fentanyl syringe recommendation is the smallest standard syringe that holds the volume.
- The Vasopressin custom mix field says "units", not "mg".
- When the user clears the custom mix amount, the dose warning and the range marker go away.
- The heparin units/kg/hr dosing table has 30 rows or fewer.
- A negative value in any other number field shows a message and no result (Android 0.1 review finding F1).
- A number that is too large for the calculator, for example "1e400", is an empty field (review finding F10).
- The calculator never fills a blank field with an example value (review findings F2 and F3).
  A dosing table or a result that needs a blank value asks for it: the patient weight, the formula inputs, the Fentanyl concentration, and the potassium IVF volume.
  A dosing table without a patient weight has no weight line.
- The electrolyte calculators and Custom Drip have no dosing table (review finding F4).
- A change of the heparin mode clears the dose (review finding F6).
- The app uses generic drug names, never brand names, also in the export file name and the Fentanyl notice (review finding F7).

## Consequences

- A change to the website calculators needs the same change in `android/core`.
  The parity tests show each difference.
- TalkBack does not read the app on Slint 1.19.1.
  The Play internal testing track can start, but the public release cannot.
- The app does not use a drop-down list or a popup window.
  On Slint 1.19.1, the Back key in a popup window closes the app (spike finding F12), so the app uses buttons and an in-window editor instead.
- The Rust library is about 15 MB for each processor type.
  Google Play delivers only the one that a phone needs.
