// Gradle build for the Android app (APK for sideloading, AAB for Google Play).
// The game itself is Rust: android/native builds it as libemberfall.so, and this project
// wraps it with miniquad's Java activity, the manifest, icons and signing.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "emberfall"
include(":app")
