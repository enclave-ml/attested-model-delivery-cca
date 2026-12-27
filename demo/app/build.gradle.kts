// Demo chat app: a model delivered to, and run in, a CCA realm through the realm library.
plugins {
    id("com.android.application")
}

// Copies the CA from ca/generate.sh into the APK's assets. It signs the server's TLS certificate,
// and the app pins it. The owner's public key is not here: it is in the realm's initramfs.
abstract class CopyCa : DefaultTask() {
    @get:InputFiles abstract val serverCa: ConfigurableFileCollection
    @get:OutputDirectory abstract val output: DirectoryProperty

    @TaskAction
    fun copy() {
        val file = serverCa.singleFile
        check(file.isFile) { "$file is missing: run ca/generate.sh, or set -PserverCaFile" }
        file.copyTo(output.file("server_ca.crt").get().asFile, overwrite = true)
    }
}

val copyCa = tasks.register<CopyCa>("copyCa") {
    serverCa.from(findProperty("serverCaFile") ?: "../../ca/out/ca.crt")
}

androidComponents {
    onVariants { variant -> variant.sources.assets?.addGeneratedSourceDirectory(copyCa, CopyCa::output) }
}

android {
    namespace = "io.github.enclaveml.realmapp"
    compileSdk = 35

    defaultConfig {
        applicationId = "io.github.enclaveml.realmapp"
        minSdk = 35
        targetSdk = 35
        versionCode = 1
        versionName = "0.1"
        // The default reaches the server on your computer over USB, with adb reverse.
        val serverUrl = findProperty("serverUrl") ?: "https://127.0.0.1:8443"
        buildConfigField("String", "SERVER_URL", "\"$serverUrl\"")
    }
    buildFeatures { buildConfig = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":realm"))
}