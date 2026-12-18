import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

// The version comes from the root Cargo.toml, the project's single source (D-016); the
// versionCode is a counter in tauri.android.conf.json, raised for each Play upload (D-033).
val cargoVersion: String = Regex("""(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"""")
    .find(rootProject.file("../../../../Cargo.toml").readText())
    ?.groupValues?.get(1)
    ?: error("no [workspace.package] version in Cargo.toml")
@Suppress("UNCHECKED_CAST")
val androidVersionCode: Int = (groovy.json.JsonSlurper().parse(rootProject.file("../../tauri.android.conf.json")) as Map<String, Any?>)
    .let { (it["bundle"] as Map<String, Any?>)["android"] as Map<String, Any?> }["versionCode"]
    .let { (it as? Number)?.toInt() ?: error("no bundle.android.versionCode in tauri.android.conf.json") }

// Release signing with the Play upload key (D-024), only when these are set: CI sets them from
// repository secrets; locally, point them at your own copy of the keystore.
val uploadKeystore: String? = System.getenv("ANDROID_KEYSTORE_FILE")

android {
    compileSdk = 36
    namespace = "io.github.dansm5.lockbox"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "io.github.dansm5.lockbox"
        minSdk = 24
        targetSdk = 36
        versionCode = androidVersionCode
        versionName = cargoVersion
    }
    signingConfigs {
        if (uploadKeystore != null) {
            create("upload") {
                storeFile = file(uploadKeystore)
                storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
            }
        }
    }
    buildTypes {
        getByName("debug") {
            applicationIdSuffix = ".debug"
            // Installs next to the release app (own data, "Lockbox (debug)" in src/debug), so
            // testing never needs uninstalling the real app and its key. The Tauri CLI writes
            // applicationIdSuffix here from bundle.android.debugApplicationIdSuffix.
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            if (uploadKeystore != null) signingConfig = signingConfigs.getByName("upload")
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
    // QR codes from pictures and the camera (D-037).
    implementation("com.google.zxing:core:3.5.4")
    implementation("androidx.camera:camera-camera2:1.5.3")
    implementation("androidx.camera:camera-lifecycle:1.5.3")
    implementation("androidx.camera:camera-view:1.5.3")
    // Fingerprint, face or screen lock before revealing the private key (D-038). 1.4 needs compileSdk 36.1.
    implementation("androidx.biometric:biometric:1.1.0")
    testImplementation("junit:junit:4.13.2")
}

apply(from = file("tauri.build.gradle.kts"))
