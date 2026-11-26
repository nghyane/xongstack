// Maven Central through Google's mirror first, Central itself as the fallback (same files).
// Behind a shared cloud/CI IP, Central answers 429: "Your ip has exceeded rate limits" during a
// cold resolve, and "per-IP download limit for this file" for Robolectric's large jars.
pluginManagement {
    repositories {
        google()
        maven("https://maven-central.storage-download.googleapis.com/maven2")
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        maven("https://maven-central.storage-download.googleapis.com/maven2")
        mavenCentral()
    }
}
rootProject.name = "TodoApp"
include(":app", ":core")
