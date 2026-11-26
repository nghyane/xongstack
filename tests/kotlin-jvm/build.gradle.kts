// JVM smoke test of the Android Kotlin layer (generated bindings + RustTodoRepository)
// against the host build of the Rust library. Runs on Linux CI without an Android SDK.
//   scripts/test-kotlin-jvm.sh
plugins {
    kotlin("jvm") version "2.2.21"
    application
}

repositories { mavenCentral() }

dependencies {
    implementation("net.java.dev.jna:jna:5.18.1")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.2")
}

kotlin { jvmToolchain(21) }

val repoRoot = rootDir.resolve("../..").canonicalFile
sourceSets["main"].kotlin.srcDirs(
    "src/main/kotlin",
    "build/generated/uniffi", // JVM flavour of the bindings (android_cleaner = false)
    repoRoot.resolve("apps/android/core/src/main/kotlin/dev/starter/core/todo"),
)

application {
    mainClass.set("SmokeKt")
    applicationDefaultJvmArgs = listOf("-Djna.library.path=${repoRoot.resolve("target/debug")}")
}
