import org.gradle.internal.os.OperatingSystem

plugins {
    id("yokai.android.library")
    kotlin("android")
}

val rustDir = rootProject.layout.projectDirectory.dir("rust")
val bindingsDir = layout.buildDirectory.dir("generated/uniffi")
val jniLibsDir = layout.buildDirectory.dir("generated/jniLibs")

val hostLibrary = OperatingSystem.current().let {
    when {
        it.isMacOsX -> "libyokai.dylib"
        it.isWindows -> "yokai.dll"
        else -> "libyokai.so"
    }
}

// The bindings are generated from the metadata of a library built for the machine running Gradle.
val buildHostLibrary by tasks.registering(Exec::class) {
    group = "rust"
    workingDir = rustDir.asFile
    commandLine("cargo", "build", "-p", "yokai-ffi", "--features", "bindgen")
    inputs.files(fileTree(rustDir) { include("**/*.rs", "**/Cargo.toml", "Cargo.lock") })
    outputs.file(rustDir.file("target/debug/$hostLibrary"))
}

val generateBindings by tasks.registering(Exec::class) {
    group = "rust"
    dependsOn(buildHostLibrary)
    workingDir = rustDir.asFile
    commandLine(
        "target/debug/uniffi-bindgen", "generate",
        "--library", "target/debug/$hostLibrary",
        "--language", "kotlin",
        "--no-format",
        "--out-dir", bindingsDir.get().asFile.absolutePath,
    )
    outputs.dir(bindingsDir)
    doFirst { bindingsDir.get().asFile.deleteRecursively() }
}

// Requires `cargo install cargo-ndk` and the Android targets of rustup.
val buildAndroidLibraries by tasks.registering(Exec::class) {
    group = "rust"
    workingDir = rustDir.asFile
    doFirst { environment("ANDROID_NDK_HOME", android.ndkDirectory.absolutePath) }
    commandLine(
        "cargo", "ndk",
        "-t", "armeabi-v7a", "-t", "arm64-v8a", "-t", "x86", "-t", "x86_64",
        "--platform", android.defaultConfig.minSdk.toString(),
        "-o", jniLibsDir.get().asFile.absolutePath,
        "build", "-p", "yokai-ffi", "--release",
    )
    inputs.files(fileTree(rustDir) { include("**/*.rs", "**/Cargo.toml", "Cargo.lock") })
    outputs.dir(jniLibsDir)
}

android {
    namespace = "yokai.core.rust"
    sourceSets.getByName("main") {
        kotlin.srcDir(bindingsDir)
        jniLibs.srcDir(jniLibsDir)
    }
}

tasks.named("preBuild") {
    dependsOn(generateBindings, buildAndroidLibraries)
}

dependencies {
    // UniFFI bindings load the native library through JNA.
    api(variantOf(libs.jna) { artifactType("aar") })
}
