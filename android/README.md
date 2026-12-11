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

## Differences from the website

The app shows the same results as the website, with these deliberate differences.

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

A number with a comma, for example "25,000", stays empty, as on the website.
The app does not read the comma as a decimal point or as a thousands separator.
