import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

// The game's Java (its activities and SDL's), which must match the game's libraries: it comes in dw-android's game bundle,
// unpacked into src/main by the release workflow (game-java/game and game-java/sdl next to jniLibs and assets), or staged
// there by dw-android's tools/stage_game.sh for a local build.
val gameJava = file("src/main/game-java")
val gameJavaDirs = listOf(File(gameJava, "game"), File(gameJava, "sdl"))

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    compileSdk = 37
    // One package for everything (ADR 0027): the namespace is the package of the launcher's Kotlin, of the game's Java
    // (game-java/game/org/indiemoddinggames/dwe) and of the Rust JNI names, and it is the app's id.
    namespace = "org.indiemoddinggames.dwe"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "org.indiemoddinggames.dwe"
        // The game's own minimum (ADR 0027 asks for 29 for the launcher alone): Vulkan 1.3 and the window metrics of Android 13.
        minSdk = 33
        targetSdk = 37
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
        }
        getByName("release") {
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    packaging {
        // The program libraries (libdwx.so, which the launcher runs as a program) must be files on disk, not read from the APK.
        jniLibs.useLegacyPackaging = true
    }
    sourceSets {
        getByName("main") {
            // The game bundle's Java: the game's activities and SDL's (unchanged, third party) (docs/android-bridge.md).
            gameJavaDirs.forEach { java.srcDir(it) }
        }
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

// Without the bundle the build would fail later on missing classes (DweActivity, SDLActivity); say what is missing instead.
val checkGameJava by tasks.registering {
    val dirs = gameJavaDirs
    doLast {
        val missing = dirs.filter { !it.isDirectory }
        if (missing.isNotEmpty()) {
            throw GradleException(
                "The game's Java is missing: ${missing.joinToString()}. Unpack dw-android's game bundle " +
                    "(dwe-android-game-<version>.tar.xz from a dw-android release) into src/main, or run " +
                    "dw-android's tools/stage_game.sh, so that src/main/game-java/game and src/main/game-java/sdl exist."
            )
        }
    }
}

tasks.named("preBuild") {
    dependsOn(checkGameJava)
}

apply(from = file("tauri.build.gradle.kts"))
