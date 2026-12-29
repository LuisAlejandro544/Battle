// Módulo principal Android (SOLO arm64-v8a / 64 bits, Vulkan 1.1 obligatorio).
// Compila el motor Rust 1.101.0 + Lua 5.5.1 mediante `cargo-ndk` durante el build de Gradle:
// nunca se salta ni se sustituye por un fallback en Kotlin.

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "com.bosquetactico.app"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "com.bosquetactico.app"
        // Vulkan 1.1 estable en Android se garantiza desde API 29 (Android 10)
        minSdk = 29
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"

        // Arquitectura exclusiva de 64 bits para máximo rendimiento y tamaño limpio
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    buildFeatures {
        compose = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            assets.srcDirs("src/main/assets", "../../lua")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

// Tarea obligatoria de compilación de shaders GLSL -> SPIR-V usando glslc del Android NDK
tasks.register("compilarShadersVulkan") {
    val shaderSrcDir = file("../../engine/shaders")
    val shaderOutDir = file("src/main/assets/shaders")
    inputs.dir(shaderSrcDir)
    outputs.dir(shaderOutDir)

    doLast {
        val ndkHome = System.getenv("ANDROID_NDK_HOME")
            ?: file("${System.getenv("ANDROID_HOME") ?: ""}/ndk/${android.ndkVersion}").takeIf { it.exists() }?.absolutePath
            ?: throw GradleException("ANDROID_NDK_HOME no definido; se requiere glslc del NDK para compilar shaders Vulkan 1.1.")
        val glslc = file("$ndkHome/shader-tools/linux-x86_64/glslc").takeIf { it.exists() }
            ?: file("$ndkHome/shader-tools/windows-x86_64/glslc.exe").takeIf { it.exists() }
            ?: file("$ndkHome/shader-tools/darwin-x86_64/glslc").takeIf { it.exists() }
            ?: throw GradleException("No se encontró glslc en $ndkHome/shader-tools.")

        shaderOutDir.mkdirs()
        val nombres = listOf("escena.vert", "escena.frag", "hud.vert", "hud.frag")
        nombres.forEach { nombre ->
            val src = file("${shaderSrcDir.absolutePath}/$nombre")
            val out = file("${shaderOutDir.absolutePath}/$nombre.spv")
            val proc = ProcessBuilder(glslc.absolutePath, "--target-env=vulkan1.1", src.absolutePath, "-o", out.absolutePath)
                .inheritIO()
                .start()
            val code = proc.waitFor()
            if (code != 0) {
                throw GradleException("Falló glslc al compilar $nombre (código $code).")
            }
        }
    }
}

// Tarea obligatoria de compilación nativa Rust (libmotor_bosque.so) para arm64-v8a
tasks.register<Exec>("compilarMotorRustArm64") {
    workingDir = file("../../engine")
    commandLine(
        "cargo", "ndk",
        "-t", "arm64-v8a",
        "-o", file("src/main/jniLibs").absolutePath,
        "build", "--release", "--features", "android-apk"
    )
}

tasks.named("preBuild") {
    dependsOn("compilarShadersVulkan", "compilarMotorRustArm64")
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2025.08.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.9.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
}
