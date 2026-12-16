plugins {
    id("com.android.application")
}

val appVersion: String = providers.gradleProperty("appVersion").getOrElse("0.0.0")
val shrink = providers.gradleProperty("shrink").isPresent
val releaseSigning = mapOf(
    "ANDROID_KEYSTORE_PATH" to providers.environmentVariable("ANDROID_KEYSTORE_PATH"),
    "ANDROID_KEYSTORE_PASSWORD" to providers.environmentVariable("ANDROID_KEYSTORE_PASSWORD"),
    "ANDROID_KEY_ALIAS" to providers.environmentVariable("ANDROID_KEY_ALIAS"),
    "ANDROID_KEY_PASSWORD" to providers.environmentVariable("ANDROID_KEY_PASSWORD"),
)
val releaseRequested = gradle.startParameter.taskNames.any { it.contains("Release", ignoreCase = true) }
val missingReleaseSigning = releaseSigning.filterValues { it.orNull.isNullOrBlank() }.keys
if (releaseRequested && missingReleaseSigning.isNotEmpty()) {
    throw org.gradle.api.GradleException("Release signing is not configured; set ${missingReleaseSigning.joinToString(", ")}")
}

android {
    namespace = "com.dmitriy.aquilum"
    compileSdk = 36
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "dev.milly.app"
        minSdk = 26
        targetSdk = 36
        versionName = appVersion
        versionCode = appVersion.split('.').fold(0) { code, part -> code * 100 + part.toInt() }
    }

    signingConfigs {
        getByName("debug") {
            storeFile = file("${System.getProperty("user.home")}/.android/debug.keystore")
        }
        create("release") {
            releaseSigning["ANDROID_KEYSTORE_PATH"]?.orNull?.let { storeFile = file(it) }
            releaseSigning["ANDROID_KEYSTORE_PASSWORD"]?.orNull?.let { storePassword = it }
            releaseSigning["ANDROID_KEY_ALIAS"]?.orNull?.let { keyAlias = it }
            releaseSigning["ANDROID_KEY_PASSWORD"]?.orNull?.let { keyPassword = it }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = shrink
            isShrinkResources = shrink
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.core:core:1.16.0")
    implementation("androidx.games:games-activity:4.4.0")
}
