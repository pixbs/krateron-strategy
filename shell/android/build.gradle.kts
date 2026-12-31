// `gradle assembleDebug` builds the Rust library and the app: build/outputs/apk/debug/krateron-debug.apk.
// `gradle bundleRelease` makes the bundle for Google Play, not signed: docs/google-play.md.
// It needs the Android SDK, the NDK below and the two Rust targets. .github/workflows/phones.yml has all.
plugins {
    id("com.android.application") version "9.5.3"
}

val root = file("../..")
val commits = providers.exec {
    workingDir = root
    commandLine("git", "rev-list", "--count", "HEAD")
}.standardOutput.asText.get().trim().toInt()
val oldest = 30
val targets = mapOf("arm64-v8a" to "aarch64-linux-android", "x86_64" to "x86_64-linux-android")

android {
    namespace = "co.dimm.krateron"
    compileSdk = 36
    ndkVersion = "29.0.14206865"
    defaultConfig {
        applicationId = "co.dimm.krateron"
        minSdk = oldest
        targetSdk = 36
        versionCode = commits
        versionName = root.resolve("Cargo.toml").readLines().first { it.startsWith("version = ") }.split('"')[1]
    }
    // The same key on every machine, so a new build installs over the old one. Never used for a store.
    signingConfigs.getByName("debug") {
        storeFile = file("debug.keystore")
        storeType = "pkcs12"
        storePassword = "android"
        keyAlias = "androiddebugkey"
        keyPassword = "android"
    }
    sourceSets.getByName("main") {
        jniLibs.directories.add("build/rust")
        assets.directories.add("../sounds")
        assets.directories.add("build/licence")
    }
}

dependencies {
    // Only in the bundle for Google Play: the app from GitHub has no code of Google.
    releaseImplementation("com.google.android.gms:play-services-games-v2:22.1.0")
}

val cargo = tasks.register<Exec>("cargo") {
    val tools = androidComponents.sdkComponents.ndkDirectory.get().dir("toolchains/llvm/prebuilt").asFile
    workingDir = root
    commandLine("cargo", "build", "--release", "--package", "phone")
    for (target in targets.values) {
        args("--target", target)
        val name = target.uppercase().replace('-', '_')
        environment("CARGO_TARGET_${name}_LINKER", "${tools.listFiles()!!.first()}/bin/$target$oldest-clang")
    }
}
val rust = tasks.register<Sync>("rust") {
    dependsOn(cargo)
    into("build/rust")
    for ((folder, target) in targets) from("$root/target/$target/release/libphone.so") { into(folder) }
}
val licence = tasks.register<Sync>("licence") {
    from("$root/LICENSE-LETTERS")
    into("build/licence")
}
tasks.named("preBuild") { dependsOn(rust, licence) }
