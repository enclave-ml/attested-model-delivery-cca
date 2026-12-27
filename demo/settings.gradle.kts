// The demo app, built with the realm library in ../android.
pluginManagement {
    repositories { google(); mavenCentral(); gradlePluginPortal() }
}
dependencyResolutionManagement {
    repositories { google(); mavenCentral() }
}

rootProject.name = "demo"

include(":app")
include(":realm")
project(":realm").projectDir = file("../android")
