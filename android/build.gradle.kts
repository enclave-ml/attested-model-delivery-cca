// The realm Android library: PrivateModel, for a payload that runs in a CCA realm.
plugins {
    id("com.android.library")
}

android {
    namespace = "io.github.enclaveml.realm"
    compileSdk = 35

    defaultConfig {
        minSdk = 35
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    testOptions {
        unitTests.isReturnDefaultValues = true
    }
}

dependencies {
    implementation("com.fasterxml.jackson.dataformat:jackson-dataformat-cbor:2.17.2")
    api("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
    testImplementation("junit:junit:4.13.2")
}
