// Emberfall Android app. Two variants (product flavors):
//   real     - "Emberfall Tactics", com.tactics.emberfall          (the game as players get it)
//   playtest - "Emberfall Test",    com.tactics.test.emberfall     (Rust feature test-build:
//              every facility open, Chapter Select; installs beside Real with its own saves)
//
// Build with scripts/build-gradle.sh (APK and/or AAB into dist/gradle/), or directly:
//   ./gradlew assembleRealRelease  bundleRealRelease  assemblePlaytestRelease
// Each variant first compiles the Rust game (scripts/build-rust-android.sh) into
// build/rust/<flavor>/<abi>/libemberfall.so.

import java.util.Properties

plugins {
    id("com.android.application")
}

val repo: File = rootDir.parentFile

// Version code / name live in the main Cargo.toml ([package.metadata.android]), one place for both builds.
val cargoToml = File(repo, "Cargo.toml").readText()
fun cargoValue(key: String): String =
    Regex("""(?m)^$key\s*=\s*"?([^"\n]+)"?\s*$""").find(cargoToml)?.groupValues?.get(1)?.trim()
        ?: error("$key not found in Cargo.toml")

// Release signing: android/keystore.properties (never committed) names the upload key for
// Google Play. Without it, release builds use the debug key (~/.android/debug.keystore), the
// same key as the earlier sideloaded APKs, so they still install as updates.
val keystoreProps = Properties().apply {
    val f = rootProject.file("keystore.properties")
    if (f.exists()) f.inputStream().use { load(it) }
}

android {
    namespace = "com.tactics.emberfall"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.tactics.emberfall"
        minSdk = 21
        targetSdk = 36
        versionCode = cargoValue("version_code").toInt()
        versionName = cargoValue("version_name")
        ndk {
            // Phones (ARM). EMBERFALL_ABIS adds others, e.g. "arm64-v8a,armeabi-v7a,x86_64" for the emulator.
            abiFilters += (System.getenv("EMBERFALL_ABIS") ?: "arm64-v8a,armeabi-v7a").split(",")
        }
    }

    flavorDimensions += "build"
    productFlavors {
        create("real") {
            dimension = "build"
            resValue("string", "app_name", "Emberfall Tactics")
        }
        create("playtest") {
            dimension = "build"
            applicationId = "com.tactics.test.emberfall"
            resValue("string", "app_name", "Emberfall Test")
        }
    }

    signingConfigs {
        create("upload") {
            if (keystoreProps.isNotEmpty()) {
                storeFile = rootProject.file(keystoreProps.getProperty("storeFile"))
                storePassword = keystoreProps.getProperty("storePassword")
                keyAlias = keystoreProps.getProperty("keyAlias")
                keyPassword = keystoreProps.getProperty("keyPassword")
            } else {
                storeFile = File(System.getProperty("user.home"), ".android/debug.keystore")
                storePassword = "android"
                keyAlias = "androiddebugkey"
                keyPassword = "android"
            }
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false // the JNI classes (quad_native.QuadNative) must keep their names
            signingConfig = signingConfigs.getByName("upload")
        }
    }

    buildFeatures {
        resValues = true
    }

    sourceSets {
        getByName("main") {
            java.directories += "build/generated/quadJava"
            res.directories += File(repo, "res").path // launcher icons (mipmap-*)
        }
        getByName("real") { jniLibs.directories += "build/rust/real" }
        getByName("playtest") { jniLibs.directories += "build/rust/playtest" }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    packaging {
        jniLibs.keepDebugSymbols += "**/libemberfall.so"
    }
}

// miniquad's Java activity (vendor/miniquad/java), with the app package and library name
// filled in and its plugin markers (//%) removed, as cargo-quad-apk does.
val quadJava = tasks.register("generateQuadJava") {
    val src = File(repo, "vendor/miniquad/java")
    val out = layout.buildDirectory.dir("generated/quadJava")
    inputs.dir(src)
    outputs.dir(out)
    doLast {
        val dir = out.get().asFile
        dir.deleteRecursively()
        val activity = File(src, "MainActivity.java").readLines()
            .filterNot { it.trimStart().startsWith("//%") }
            .joinToString("\n")
            .replace("TARGET_PACKAGE_NAME", "com.tactics.emberfall")
            .replace("LIBRARY_NAME", "emberfall")
        File(dir, "com/tactics/emberfall").mkdirs()
        File(dir, "com/tactics/emberfall/MainActivity.java").writeText(activity + "\n")
        File(dir, "quad_native").mkdirs()
        File(src, "QuadNative.java").copyTo(File(dir, "quad_native/QuadNative.java"), overwrite = true)
    }
}
tasks.named("preBuild") { dependsOn(quadJava) }

// The Rust game, built per flavor before its native libraries are merged.
for (flavor in listOf("real", "playtest")) {
    val cap = flavor.replaceFirstChar { it.uppercase() }
    val rust = tasks.register<Exec>("buildRust$cap") {
        group = "build"
        description = "Builds libemberfall.so for the $flavor flavor"
        workingDir = repo
        commandLine("bash", File(repo, "scripts/build-rust-android.sh").path, flavor,
            layout.buildDirectory.dir("rust/$flavor").get().asFile.path)
        environment("EMBERFALL_ABIS", System.getenv("EMBERFALL_ABIS") ?: "arm64-v8a,armeabi-v7a")
    }
    tasks.matching { it.name.startsWith("merge${cap}") && it.name.endsWith("JniLibFolders") }
        .configureEach { dependsOn(rust) }
}
