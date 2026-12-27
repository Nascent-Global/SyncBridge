import java.util.Properties

plugins {
  alias(libs.plugins.android.application)
  alias(libs.plugins.kotlin.compose)
}

// One version for the phone app, the desktop app and the engine: the VERSION file at the top of
// the repository, which is also what a release is named after. The number Android compares to
// tell a newer app from an older one is made from it, so it grows with every release.
val appVersion = rootProject.file("../VERSION").readText().trim()
val (versionMajor, versionMinor, versionPatch) = appVersion.split(".").map(String::toInt)

// The release key and its password are in android/signing/, which is never in git. Without that
// folder a release build still works, and is left unsigned.
val signing =
  rootProject.file("signing/keystore.properties").takeIf { it.exists() }?.let { file ->
    Properties().apply { file.inputStream().use(::load) }
  }

android {
  namespace = "com.nascent.syncbridge"
  compileSdk {
    version = release(37)
  }

  defaultConfig {
    applicationId = "com.nascent.syncbridge"
    minSdk = 31
    targetSdk = 37
    versionCode = versionMajor * 10_000 + versionMinor * 100 + versionPatch
    versionName = appVersion

    testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
  }

  signingConfigs {
    if (signing != null) {
      create("release") {
        storeFile = rootProject.file(signing.getProperty("storeFile"))
        storePassword = signing.getProperty("storePassword")
        keyAlias = signing.getProperty("keyAlias")
        keyPassword = signing.getProperty("keyPassword")
      }
    }
  }

  buildTypes {
    release {
      signingConfig = signingConfigs.findByName("release")
      // The shrinker is off. Switched on for the libraries only, it moved a class of theirs out of
      // its package while the class it extends stayed private to that package, and the app
      // stopped at its first line on a real phone (IllegalAccessError, 2026-12-26). It can come
      // back once a release build has been tried screen by screen.
      optimization {
        enable = false
      }
    }
  }
  compileOptions {
    sourceCompatibility = JavaVersion.VERSION_11
    targetCompatibility = JavaVersion.VERSION_11
  }
  buildFeatures {
    compose = true
  }
}

dependencies {
  implementation(platform(libs.androidx.compose.bom))
  implementation(libs.androidx.activity.compose)
  implementation(libs.androidx.compose.material3)
  implementation(libs.androidx.compose.ui)
  implementation(libs.androidx.compose.ui.graphics)
  implementation(libs.androidx.compose.ui.tooling.preview)
  implementation(libs.androidx.core.ktx)
  implementation(libs.androidx.lifecycle.runtime.ktx)
  // The camera, and reading QR codes from its pictures.
  implementation(libs.androidx.camera.camera2)
  implementation(libs.androidx.camera.lifecycle)
  implementation(libs.androidx.camera.compose)
  implementation(libs.zxing.core)
  // Lets the Kotlin half of the bridge call into the engine (libsyncbridge.so).
  implementation(variantOf(libs.jna) { artifactType("aar") })
  testImplementation(libs.junit)
  androidTestImplementation(platform(libs.androidx.compose.bom))
  androidTestImplementation(libs.androidx.compose.ui.test.junit4)
  androidTestImplementation(libs.androidx.espresso.core)
  androidTestImplementation(libs.androidx.junit)
  debugImplementation(libs.androidx.compose.ui.test.manifest)
  debugImplementation(libs.androidx.compose.ui.tooling)
}