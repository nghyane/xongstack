import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.roborazzi)
}

android {
    namespace = "dev.starter.app"
    compileSdk = 36
    defaultConfig {
        applicationId = "dev.starter.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    buildFeatures {
        compose = true
        buildConfig = true // BuildConfig.DEBUG hides developer affordances in release
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    testOptions {
        unitTests.isReturnDefaultValues = true
        // Screenshot tests (Robolectric + Roborazzi) render with the real fonts and drawables.
        unitTests.isIncludeAndroidResources = true
        // Robolectric fetches android-all at test time: same Central mirror as settings.gradle.kts.
        unitTests.all {
            it.systemProperty("robolectric.dependency.repo.url", "https://maven-central.storage-download.googleapis.com/maven2")
        }
    }
}

// JDK 21 compiles and runs the unit tests (Robolectric's SDK 36 jar is Java 21 bytecode); the bytecode
// stays Java 17 for both javac (compileOptions) and Kotlin.
kotlin {
    jvmToolchain(21)
    compilerOptions { jvmTarget.set(JvmTarget.JVM_17) }
}

// Unit tests (and their screenshots) run on the library versions the app ships: a test-only
// library (Molecule wants androidx.core 1.17, the app has 1.15) must not upgrade them, or
// androidx code meets the app's older R classes (NoSuchFieldError: R$id.tag_compat_insets_dispatch).
configurations.matching { it.name.endsWith("UnitTestRuntimeClasspath") }.configureEach {
    shouldResolveConsistentlyWith(configurations.getByName(name.removeSuffix("UnitTestRuntimeClasspath") + "RuntimeClasspath"))
}

dependencies {
    implementation(project(":core"))
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    implementation(libs.compose.ui.tooling.preview)
    implementation(libs.activity.compose)
    implementation(libs.coroutines.android)
    debugImplementation(libs.compose.ui.tooling)

    testImplementation(libs.junit)
    testImplementation(libs.coroutines.test)
    testImplementation(libs.molecule)
    testImplementation(libs.turbine)

    // Screenshot tests: src/test/.../*ScreenshotTest.kt -> target/snapshots-android/
    testImplementation(libs.compose.ui.test.junit4)
    testImplementation(libs.robolectric)
    testImplementation(libs.roborazzi)
    debugImplementation(libs.compose.ui.test.manifest) // the empty activity createComposeRule() starts
}
