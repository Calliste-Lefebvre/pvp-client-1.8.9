// PvP Client pour Minecraft 1.7.10 (Forge 10.13.4.1614).
// Compile avec RetroFuturaGradle : ./gradlew build -> build/libs/pvpclient-1.7.10-<version>.jar
plugins {
    id("java")
    id("com.gtnewhorizons.retrofuturagradle") version "2.0.2"
}

group = "fr.pvpclient"
version = "2.0.0"

base {
    archivesName.set("pvpclient-1.7.10")
}

java {
    toolchain {
        languageVersion.set(JavaLanguageVersion.of(8))
        vendor.set(org.gradle.jvm.toolchain.JvmVendorSpec.AZUL)
    }
}

minecraft {
    mcVersion.set("1.7.10")
    username.set("Developer")
}

repositories {
    maven {
        name = "GTNH Maven"
        url = uri("https://nexus.gtnewhorizons.com/repository/public/")
    }
}

tasks.withType<JavaCompile>().configureEach {
    options.encoding = "UTF-8"
}

tasks.processResources {
    inputs.property("version", project.version)
    filesMatching("mcmod.info") {
        expand(mapOf("version" to project.version, "mcversion" to "1.7.10"))
    }
}
