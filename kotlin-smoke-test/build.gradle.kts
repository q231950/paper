// Loads the build machine's libpaper through JNA with the generated Kotlin bindings.
// Run `make host kotlin-bindings` in ../paper first, then `gradle test`.

plugins {
    kotlin("jvm") version "2.0.21"
}

repositories {
    mavenCentral()
}

val paperDir = rootDir.resolve("../paper")
val bindingsDir: File = providers.gradleProperty("paper.bindingsDir")
    .map { file(it) }
    .getOrElse(paperDir.resolve("generated/android/kotlin"))
val hostLibDir: File = providers.gradleProperty("paper.hostLibDir")
    .map { file(it) }
    .getOrElse(paperDir.resolve("generated/host"))

kotlin.sourceSets.named("main") {
    kotlin.srcDir(bindingsDir)
}

dependencies {
    implementation("net.java.dev.jna:jna:5.14.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.9.0")
    testImplementation(kotlin("test"))
}

tasks.test {
    useJUnitPlatform()
    systemProperty("jna.library.path", hostLibDir.absolutePath)
    inputs.dir(hostLibDir)
    testLogging {
        events("passed", "failed", "skipped")
        showStandardStreams = true
    }
}
