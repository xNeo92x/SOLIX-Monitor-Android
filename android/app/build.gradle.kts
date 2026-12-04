// Verpackt die Rust-Bibliothek libsolix_monitor.so (GPUI-Oberfläche) in eine
// APK mit NativeActivity. Die Bibliothek wird vor jedem Build per cargo-ndk
// erzeugt; mit -PskipRust lässt sich das überspringen (z. B. in der CI, wenn
// sie bereits gebaut wurde).

plugins {
    id("com.android.application")
}

val repoRoot = rootProject.projectDir.parentFile
val cargoVersion = Regex("""(?m)^version\s*=\s*"([^"]+)"""")
    .find(repoRoot.resolve("Cargo.toml").readText())!!.groupValues[1]
val versionParts = cargoVersion.split(".").map { it.takeWhile(Char::isDigit).toIntOrNull() ?: 0 }

android {
    namespace = "de.solixmonitor.android"
    compileSdk = 36

    defaultConfig {
        applicationId = "de.solixmonitor.android"
        minSdk = 26 // Vulkan 1.0 ist ab API 26 verpflichtend
        targetSdk = 36
        versionName = cargoVersion
        versionCode = versionParts[0] * 10000 + versionParts[1] * 100 + versionParts[2]
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
        manifestPlaceholders["nativeLibraryName"] = "solix_monitor"
    }

    signingConfigs {
        // Optionaler Release-Schlüssel über Umgebungsvariablen (siehe README).
        create("release") {
            val keystore = System.getenv("SOLIX_KEYSTORE")
            if (keystore != null) {
                storeFile = file(keystore)
                storePassword = System.getenv("SOLIX_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("SOLIX_KEY_ALIAS")
                keyPassword = System.getenv("SOLIX_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = if (System.getenv("SOLIX_KEYSTORE") != null) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
        }
        debug {
            isJniDebuggable = true
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

dependencies {
    implementation("androidx.core:core:1.12.0")
    implementation("androidx.core:core-splashscreen:1.0.1")
}

// ── Rust-Bibliothek bauen ───────────────────────────────────────────────────
val buildRust = tasks.register<Exec>("buildRust") {
    group = "rust"
    description = "Baut libsolix_monitor.so für arm64-v8a mit cargo-ndk."
    workingDir = repoRoot
    val release = gradle.startParameter.taskNames.any { it.contains("Release", ignoreCase = true) }
    val args = mutableListOf("cargo", "ndk", "-t", "arm64-v8a", "-P", "26", "-o", "android/app/src/main/jniLibs", "build")
    if (release) args += "--release"
    commandLine(args)
}

if (!project.hasProperty("skipRust")) {
    tasks.named("preBuild") { dependsOn(buildRust) }
}
