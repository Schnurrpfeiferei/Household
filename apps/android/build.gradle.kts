buildscript {
    dependencies {
        // AGP compiles Kotlin itself. This raises the compiler it uses to the
        // version the Compose plugin below needs.
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21")
    }
}

plugins {
    id("com.android.application") version "9.5.3" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21" apply false
}
