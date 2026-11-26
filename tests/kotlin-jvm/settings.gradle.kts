// Same repositories as apps/android/settings.gradle.kts: Maven Central through Google's mirror
// first (a shared CI/cloud IP gets 429 from Central itself), Central as the fallback.
pluginManagement {
    repositories {
        maven("https://maven-central.storage-download.googleapis.com/maven2")
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        maven("https://maven-central.storage-download.googleapis.com/maven2")
        mavenCentral()
    }
}
rootProject.name = "kjvm"
