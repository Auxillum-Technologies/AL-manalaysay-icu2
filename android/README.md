# ICU Drip for Android

ICU Drip for Android is the second channel of the ICU Drip calculators at www.icudrip.com.
It is written 100% in Rust, with a Slint user interface.
It works fully offline and has no internet permission.
It runs on Android 8.0 (API 26) or newer.

The decision and its reasons are in [ADR 0001](../docs/adr/0001-android-app-in-rust-with-slint.md).
The domain terms are in the [glossary](../docs/GLOSSARY.md).

## Folders

| Folder | Contents |
|---|---|
| `core/` | `icudrip-core`: drug data, formulas, number formatting, and the screen blocks. It has no dependencies and builds for WebAssembly. |
| `core/tests/` | Parity tests against the website, with recorded fixtures. |
| `app/` | `icudrip-app`: the Slint user interface, the `.xlsx` export, and the Android share menu. |
| `platform/` | The Gradle project that makes the App Bundle (`.aab`) and the APK. It contains no Java or Kotlin code. |
| `tools/website-oracle/` | Runs the website `app.js` in node and records the fixtures. |
| `scripts/` | Tool installation, the release build, the emulators, and the host cargo wrapper. |

## Tools

All tools go into `android/.tools`, which git ignores.
Nothing is installed outside that folder.

```sh
android/scripts/install-tools.sh             # Rust, cargo-ndk, JDK 21, SDK 36, NDK r30
android/scripts/install-tools.sh --emulator  # also the emulator and the API 35 and API 26 images
android/scripts/install-tools.sh --host      # also the headers for the desktop build (Debian or Ubuntu)
```

## Tests

```sh
android/scripts/host-cargo.sh test --workspace
```

The core tests compare each calculator screen with the website.
To record the fixtures again after a website change, run the oracle with node:

```sh
node android/tools/website-oracle/fixtures.js            # all suites
node android/tools/website-oracle/fixtures.js quickref   # one suite
```

The core also builds for WebAssembly:

```sh
source android/scripts/env.sh
cargo build --manifest-path android/Cargo.toml -p icudrip-core --target wasm32-unknown-unknown --release
```

A desktop window of the app is available for quick checks of the user interface:

```sh
android/scripts/host-cargo.sh run -p icudrip-app --bin icudrip-desktop
```

## Release build

```sh
android/scripts/build-release.sh
```

The script does these steps:

1. It builds the Rust library for `arm64-v8a` (phones) and `x86_64` (emulator) with cargo-ndk.
2. It runs Gradle `bundleRelease` and `assembleRelease`.
3. It prints the paths and sizes of the outputs:
   - `platform/app/build/outputs/bundle/release/app-release.aab`, for the Google Play internal testing track.
   - `platform/app/build/outputs/apk/release/app-release.apk`, to install with `adb install`.
     Without a signing key, Gradle names this file `app-release-unsigned.apk`.

The package is `com.almanalaysay.icudripcalculator`, version name 0.1, version code 2.

## Signing

The signing key never goes into git.
The release build reads the signing values from these environment variables:

| Variable | Value |
|---|---|
| `ICUDRIP_KEYSTORE` | Absolute path to the keystore file (`.jks` or `.keystore`). |
| `ICUDRIP_KEYSTORE_PASSWORD` | Password of the keystore. |
| `ICUDRIP_KEY_ALIAS` | Alias of the key in the keystore. |
| `ICUDRIP_KEY_PASSWORD` | Password of the key. |

Example:

```sh
export ICUDRIP_KEYSTORE=/secure/place/icudrip-upload.jks
export ICUDRIP_KEY_ALIAS=upload
read -rs -p "Keystore password: " ICUDRIP_KEYSTORE_PASSWORD; export ICUDRIP_KEYSTORE_PASSWORD; echo
read -rs -p "Key password: " ICUDRIP_KEY_PASSWORD; export ICUDRIP_KEY_PASSWORD; echo
android/scripts/build-release.sh
```

Keep the keystore outside the repository.
Do not put the passwords in a file in the repository.
When `ICUDRIP_KEYSTORE` is not set, the build makes unsigned outputs.
Google Play does not accept an unsigned App Bundle.
Android does not install an unsigned APK.
For emulator checks, sign with a test key that you make with `keytool -genkeypair` outside the repository.

## Emulator checks

Install a signed APK (see Signing):

```sh
android/scripts/emulator.sh create                # once: AVDs icudrip35 and icudrip26
android/scripts/emulator.sh start icudrip35 5584
source android/scripts/env.sh
adb -s emulator-5584 install -r android/platform/app/build/outputs/apk/release/app-release.apk
android/scripts/emulator.sh stop icudrip35 5584
```

The adb server uses port 5137, so it does not touch another adb server on the computer.

## Known limits of version 0.1

- TalkBack does not read the app.
  Slint 1.19.1 has no Android accessibility bridge.
  Every label, field, button, and result has an accessible role and label, so TalkBack works when a Slint release has the bridge (Slint PR 14976 series).
  The public Google Play release waits for that Slint release.
- The app does not use a drop-down list or a popup window.
  On Slint 1.19.1, the Back key closes the app when a popup window is open.
  The app uses buttons and an in-window date and time editor instead.
- The app is for the Philippines (Asia/Manila, UTC+8, no daylight saving time).
  The IV end time adds the infusion minutes to the clock time and does not use time zone rules.
  In a time zone with daylight saving time, an infusion that runs across the change shows an end time that is 1 hour different from the website.

## Differences from the website

The app shows the same results as the website, with these deliberate differences.
The ADR (`docs/adr/0001-android-app-in-rust-with-slint.md`) has the same list.
Each difference that changes a page has an "app" record in the parity fixtures or a core test, and the test fails if the app goes back to the website behavior.
The tests for the Android 0.1 review findings are in `android/core/tests/review_findings.rs`, `android/app/src/export.rs`, and `android/app/src/lib.rs`.

- Volumes use mL, never cc.
  A unit that then says the same unit twice, for example "cc/hr (mL/hr)", shows once as "mL/hr".
- An en dash or an em dash becomes "-".
- The app leaves out the icons (emoji) and uses tone colours instead.
- Every input resets when a calculator opens.
  The parity fixtures record this difference, and a test fails if the reset is not visible on the page.
  The website keeps the Custom Drip drug amount, drug unit, total volume, and dose unit, the heparin mode, and the Fentanyl concentration from the last calculator.
  The app clears them, so no typed value or unit carries over to the next drug (captain decision O2, 2026-12-11).
  A kept mcg or mg unit can cause a 1000x dose error.
- The app writes the arrow "→" as "->" and the two-way arrow "↔" as "<->".
  Roboto, the Android system font, has no arrow glyphs, and Android 8 shows an empty box for them.
  The arrows keep their meaning, for example the steps in the Amiodarone note.
- Quick Reference shows the basic formulas as cards with an "Open" button.
  The website shows them in a table, so the app does not show the table header "Formula | Core Equation | Launch".
- The tablet dosing table and its export divide the dose by the tablet strength in mg, as the tablet calculator does.
  The website table throws a ReferenceError (an undeclared `availUnit`).
  Its code also divides by the strength in the unit of the strength, so 300 mcg/tab gives 0.21 tablets for 62.5 mg instead of 208.33.
  The table fixtures take the tablet count from the dose divided by the strength, both in mg.
- While a weight or dose field holds a partial zero, the app shows no result and no message, because the user may still be typing a value below 1.
  A partial zero is text of only the character "0" and at most one ".", with at least one character, for example "0", "0.", ".0", or "00".
  Every other weight or dose of 0 or less, for example "-1" or "-0", shows a message, and the calculator shows no result.
  The website shows a normal-looking rate: -70 kg and -5 mcg/kg/min give 26.25 mL/hr.
  The dosing table reads such a weight as empty, as the website reads a weight of 0.
  A weight above 300 kg stays a warning.
- The Fentanyl syringe recommendation is the smallest standard syringe (1, 3, 5, 10, 20, 30, 50, or 60 mL) that holds the volume.
  The website recommends a 5 mL syringe also for 10 mL.
- The Vasopressin custom mix field says "units", not "mg".
  The custom mix reads the amount in units and shows U/mL.
- When the user clears the custom mix amount, the dose warning and the range marker go away.
  The website keeps the old warning and marker on the page.
- The heparin units/kg/hr dosing table has 30 rows or fewer.
  For a weight below about 0.14 kg, the website table has more rows, and a very low weight can stop the page.
- A negative value in any other number field of a calculator shows the message "Value must not be negative. Check this field.", and the calculator shows no result (Android 0.1 review finding F1).
  This includes rates, volumes, concentrations, tablet strengths, and lab values, and also "-0".
  The partial-zero rule above does not change.
  The website calculates with the negative value: a Dopamine rate of -10 mL/hr gives -1.9048 mcg/kg/min, and a potassium lab value of -3 gives 126 mEq.
- A number that is too large for the calculator, for example a pasted "1e400", is an empty field (review finding F10).
  The website shows "Infinity mL/hr".
- The calculator never fills a blank field with an example value (review findings F2 and F3).
  When a value that a result or a table needs is blank or not above 0, the app shows a message that asks for it.
  - The drip dosing table of a drug with a weight field needs the weight.
    Without it, the table shows "Enter the patient weight in the calculator first." and has no rows and no export.
    The website table uses 70 kg.
  - A dosing table without a patient weight, for example heparin units/hr, Isosorbide Dinitrate, or a formula table, has no weight line in the subtitle, the information boxes, or the export.
    The website shows "Weight: 70 kg" for these tables also.
  - The formula tables (tablet, liquid, injection, IV flow rate, drop rate, and weight-based dose) and the Fentanyl table ask for each blank input.
    The website uses example values: 250 mg/tab, 125 mg / 5 mL, 1000 mg / 10 mL, 1000 mL, 500 mL with 20 gtt/mL, 15 mg/kg, and 50 mcg/mL.
  - The Fentanyl calculator shows "Enter Concentration or Tap a Preset" when the concentration is blank or 0.
    The website uses 50 mcg/mL.
    The concentration field starts at 50 mcg/mL, a standard stock, and keeps a blank value across a mode change.
  - The potassium IVF volume field starts empty, and the K⁺ result and the mixing volumes need a volume above 0.
    The website field starts at 250 mL and uses 250 mL for a blank field.
- The electrolyte calculators and Custom Drip have no dosing table (review finding F4).
  The app has no button that opens these tables.
  The old electrolyte table had rows of up to 100 mEq/hr of potassium, which is not safe.
- A change of the heparin mode clears the dose (review finding F6).
  The website keeps the number: 1000 units/hr becomes 80000 units/hr after a change to units/kg/hr with 80 kg.
- The app uses generic drug names, never brand names (review finding F7).
  The export file name uses the generic name, for example "ICU-Drip-norepinephrine-dosing-table.xlsx", as the website CSV file name does.
  The Fentanyl notice says "Naloxone", where the website says "Naloxone (Narcan)".

A number with a comma, for example "25,000", stays empty, as on the website.
The app does not read the comma as a decimal point or as a thousands separator.
