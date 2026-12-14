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
The tests for the second Android review (findings F16 to F20) are in `android/core/tests/review2_findings.rs`.
The tests for the two defects that its fixes found outside their scope (X1 and X2) are in `android/core/tests/review2_outside_findings.rs`.

- Volumes use mL, never cc.
  A unit that then says the same unit twice, for example "cc/hr (mL/hr)", shows once as "mL/hr".
- An en dash or an em dash becomes "-".
- The app leaves out the icons (emoji) and uses tone colours instead.
- The app writes the arrow "→" as "->" and the two-way arrow "↔" as "<->".
  Roboto, the Android system font, has no arrow glyphs, and Android 8 shows an empty box for them.
  The arrows keep their meaning, for example the steps in the Amiodarone note.
- Quick Reference shows the basic formulas as cards with an "Open" button.
  The website shows them in a table, so the app does not show the table header "Formula | Core Equation | Launch".
- The heparin units/kg/hr dosing table has 30 rows or fewer.
  For a weight below about 0.14 kg, the website table has more rows, and a very low weight can stop the page.
- A negative value in a number field other than a weight or a dose shows the message "Value must not be negative. Check this field.", and the calculator shows no result (Android 0.1 review finding F1).
  This includes rates, volumes, concentrations, tablet strengths, and lab values, and also "-0".
  A weight or a dose of 0 or less shows the same message as the website, for example "Weight must be more than 0 kg. Enter the patient weight.".
  The website calculates with the negative value: a Dopamine rate of -10 mL/hr gives -1.9048 mcg/kg/min, and a potassium lab value of -3 gives 126 mEq.
- A number that is too large for the calculator, for example a pasted "1e400", is an empty field (review finding F10).
  The website shows "Infinity mL/hr".
- Text that is not a number, for example "5 mg", "1.2.3", "+5", or "1e400", is an empty field, and the field shows the message "Enter a number." (Android review 2 finding F20).
  Text that can still become a number while the user types, for example "-", ".", or "5e", shows no message.
- A result or a dosing table with a number that is not finite shows a message and no result (Android review 2 finding F20).
  A finite value can overflow in a formula: a Dopamine dose of "1e308" at 70 kg gives "Infinity mL/hr" on the website.
  The page shows "The result is too large to show. Check the values.", and the table has no rows and no export.
- The calculator never fills a blank field with an example value (review findings F2 and F3).
  When a value that a result or a table needs is blank or not above 0, the app shows a message that asks for it.
  - The drip dosing table of a drug with a weight field needs the weight.
    Without it, the table shows "Enter the patient weight in the calculator first." and has no rows and no export.
    The website table uses 70 kg.
  - A dosing table without a patient weight, for example heparin units/hr, Isosorbide Dinitrate, or a formula table, has no weight line in the subtitle, the information boxes, or the export.
    The website shows "Weight: 70 kg" for these tables also.
  - The formula tables (tablet, liquid, injection, IV flow rate, drop rate, and weight-based dose) and the Fentanyl table ask for each blank input.
    The website uses example values: 250 mg/tab, 125 mg / 5 mL, 1000 mg / 10 mL, 1000 mL, 500 mL with 20 gtt/mL, 15 mg/kg, and 50 mcg/mL.
  - In the Weight-Based Dosing mode "Total Dose -> Dose/kg", the table uses the calculated dose per kg, the total dose divided by the weight (Android review 2 finding F16).
    This mode has no dose per kg field.
    The website table uses 15 mg/kg.
  - The Fentanyl calculator shows "Enter Concentration or Tap a Preset" when the concentration is blank or 0.
    The website uses 50 mcg/mL.
    The concentration field starts at 50 mcg/mL, a standard stock, and keeps a blank value across a mode change.
  - The potassium IVF volume field starts empty, and the K⁺ result and the mixing volumes need a volume above 0.
    The website field starts at 250 mL and uses 250 mL for a blank field.
    A patient type change keeps the typed volume (Android review 2 finding F17).
    The website puts the field back to 250 mL.
- The electrolyte calculators and Custom Drip have no dosing table (review finding F4).
  The app has no button that opens these tables.
  The old electrolyte table had rows of up to 100 mEq/hr of potassium, which is not safe.
- A change of the heparin mode clears the dose (review finding F6).
  The website keeps the number: 1000 units/hr becomes 80000 units/hr after a change to units/kg/hr with 80 kg.
- A Custom Drip unit change clears the number in that unit (Android review 2 finding F18).
  A drug unit change clears the drug amount, and a dose unit change clears the dose.
  The flow rate stays, because it is in mL/hr in each dose unit.
  The website keeps the number: 5 mcg/kg/min becomes 5 mg/kg/min, and the flow rate becomes 5250 mL/hr in place of 5.25 mL/hr.
- A basic formula unit change clears the number in that unit, by the F18 rule (Android review 2 defect X1).
  This applies to the prescribed dose, the available dose, the dose per kilogram, the total given dose, and the Drops per Minute infusion time (hours or minutes).
  A pick of the unit that is already in use keeps the number.
  A time preset, for example "8 hrs", sets the unit first and then the time, so it keeps its time.
  The website keeps the number: 500 mg becomes 500 g, and 250 mg tablets give 2000 tablets in place of 2.
  For the time, 8 hours becomes 8 minutes, and 1000 mL at 20 gtt/mL gives 2500 gtt/min in place of about 41.7 gtt/min.
- A lab value at or above the normal value shows a message and no result (Android review 2 finding F19).
  The normal value is 4 mEq/L for K⁺ and 140 mEq/L for Na⁺.
  The message is, for example, "The K⁺ level is at or above the normal value of 4 mEq/L. There is no deficit to replace."
  The message shows also without a weight.
  The website shows a deficit of 0, and for sodium a maintenance and a total replacement: Na⁺ 150 mEq/L at 60 kg gives "Total Replacement 120 mEq".
- A lab value of 0 gives no result, as a weight of 0 does (Android review 2 finding F19).
  The partial-zero rule applies, so "0" shows no message.
  The website calculates with 0: K⁺ 0 mEq/L at 70 kg gives "K⁺ Deficit 84 mEq".
- A Bicarbonate base deficit of 0 gives no result, by the F19 rule (Android review 2 defect X2).
  The partial-zero rule applies, so "0" or "0.0" shows no message.
  Another 0, for example "0e0", shows the message "The base deficit is 0 mEq/L. There is no deficit to replace."
  The message shows also without a weight.
  The website shows "Full Correction 0 mEq" and "Half Correction 0 mEq".
- The app uses generic drug names, never brand names (review finding F7).
  The export file name uses the generic name, for example "ICU-Drip-norepinephrine-dosing-table.xlsx", as the website CSV file name does.
  The Fentanyl notice says "Naloxone", where the website says "Naloxone (Narcan)".

A number with a comma, for example "25,000", stays empty, as on the website, and the field shows "Enter a number.".
The app does not read the comma as a decimal point or as a thousands separator.
