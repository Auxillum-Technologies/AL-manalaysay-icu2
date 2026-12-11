// The Android package around the Rust library libicudrip_app.so.
// scripts/build-release.sh builds the Rust library into src/main/jniLibs first.

plugins {
    id("com.android.application")
}

// Release signing reads environment variables, so no key or password is in git.
// See android/README.md.
val keystorePath: String? = System.getenv("ICUDRIP_KEYSTORE")

android {
    namespace = "com.almanalaysay.icudripcalculator"
    compileSdk = 36
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "com.almanalaysay.icudripcalculator"
        minSdk = 26
        targetSdk = 36
        // Finding F2: set explicitly. Version code 1 is the old WebView app.
        versionCode = 2
        versionName = "0.1"
    }

    signingConfigs {
        if (keystorePath != null) {
            create("release") {
                storeFile = file(keystorePath)
                storePassword = System.getenv("ICUDRIP_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ICUDRIP_KEY_ALIAS")
                keyPassword = System.getenv("ICUDRIP_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            if (keystorePath != null) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = false
        aidl = false
        shaders = false
    }

    packaging {
        jniLibs {
            // The Rust library is already stripped by the cargo release profile.
            keepDebugSymbols += "**/libicudrip_app.so"
            // Compress the native library in the APK: a smaller download for the sideload APK.
            // Google Play makes its own split APKs from the App Bundle.
            useLegacyPackaging = true
        }
    }
}

dependencies {
    // FileProvider: the share menu for the exported .xlsx file (called from Rust over JNI).
    implementation("androidx.core:core:1.18.0")
}
