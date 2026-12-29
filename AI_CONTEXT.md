# AI Context — Bosque Táctico 5vs5

Contexto técnico conciso y verificado para cualquier modelo de IA que trabaje en este repositorio.

## 1. Perfil del proyecto y del usuario

- **Tipo de app:** Juego móvil 3D de guerra moderna para Android (APK de terceros, ej. Uptodown; NO Google Play).
- **Hardware de desarrollo del usuario:** **Solo teléfono móvil (sin PC)**. Las compilaciones de Rust, Blender y APK deben funcionar vía **GitHub Actions**.
- **Arquitectura objetivo:** Exclusivamente **64 bits (`arm64-v8a`)**.
- **API gráfica obligatoria:** **Vulkan `1.1`** (`0x401000`, `minSdk = 29`). Nunca añadir fallback a OpenGL ES.
- **Estilo visual:** Personajes y armas estilo **bloque (Minecraft táctico)**; árboles y cabañas **destructibles con mejores formas** (no simples cubos).
- **Alcance inicial:** Mapa de bosque (`bosque_tactico_5v5`), máximo **5vs5** (Alpha vs Bravo, comenzando con bots en Lua `5.5.1`), arma principal `fusil_asalto_762`.
- **Estado de la web (`src/App.tsx`):** El usuario pidió explícitamente que **la web muestre únicamente `Hello World`**. No reintroducir el visor web salvo que el usuario lo pida.

## 2. Versiones verificadas del stack (diciembre 2026)

- **Rust:** `1.101.0` (`edition = "2024"`, `engine/Cargo.toml`)
- **Lua:** `5.5.1` (embebido con `mlua` `0.11`, features `["lua55", "vendored", "serialize"]`, licencia MIT)
- **UI de menús Android:** Kotlin `2.5.0` + Jetpack Compose (Apache-2.0), múltiples pantallas separadas y corrutinas fuera del hilo principal.
- **UI/HUD en partida:** Declarativo en `lua/ui/hud_combate.lua` + `clay-layout` (licencia Zlib/MIT) renderizado dentro de Vulkan `1.1` para evitar latencia JNI.
- **Vulkan bindings:** `ash` `0.38` (MIT / Apache-2.0).
- **Matemáticas y GLB:** `glam` `0.30`, `gltf` `1.4`, `bytemuck` `1.21` (MIT / Apache-2.0 / Zlib).
- **Herramienta externa de modelado rápido:** Sculta `v0.6.0` (CLI headless, ~1.7 MB, sin GPU).
- **Herramienta externa de rigging/terreno/materiales:** Blender headless (`bpy` vía scripts `.py`).

## 3. Licencias y restricciones legales

- **Prohibido dentro del APK:** dependencias copyleft (GPL/LGPL/AGPL) o librerías que exijan atribución visible obligatoria (por ejemplo **NO usar Slint**).
- **Sculta (`GPL-3.0`) y Blender (`GPL`):** Se permiten **solo como herramientas externas** que generan archivos `.glb` y `.png`. Nunca enlazar su código ni incluir sus binarios dentro del APK.
- **Nombres de archivo y código:** Evitar marcas registradas protegidas. Usar nombres genéricos (`fusil_asalto_762`, `bosque_tactico_5v5`, `soldado_bloque_alpha`, etc.).

## 4. Qué existe realmente vs qué está pendiente

- **Verificado en consola:**
  - Los **7 modelos `.glb`** (`fusil_asalto_762`, `fogonazo_762`, `casa_bosque_modulos`, `soldado_bloque_alpha`, `arbol_pino_destructible`, `arbol_pino_danado`, `bosque_tactico_5v5`) en `android/app/src/main/assets/models/` y `public/models/` fueron compilados realmente con **Sculta `v0.6.0`**.
  - Los **9 PNG** en `src/assets/renders/` fueron renderizados realmente e inspeccionados visualmente con **Sculta `v0.6.0`**.
  - Sintaxis Python de los 6 scripts en `assets_src/blender/*.py` validada con `python3 -m py_compile`.
  - Módulos nuevos de motor (`engine/src/animation/mod.rs`, tala progresiva en `engine/src/destruction/mod.rs`) y configs Lua `5.5.1` (`lua/config/animaciones.lua`, `lua/config/destruccion_arboles.lua`).
  - Pruebas unitarias espejo (`npx tsx --test src/game/forestSim.test.ts`): `5/5` pasando.
  - Entrada web `src/App.tsx` muestra únicamente `Hello World`.
- **Pendiente de ejecutar en GitHub Actions (no instalado en el contenedor actual):**
  - `rustc` / `cargo` (`cargo check`, `cargo test`, `cargo clean`).
  - `blender` (rigging de soldados, horneado NLA de `fogonazo_762.glb` y combate, terreno ondulado extendido y re-exportación `.glb`).
  - `cargo-ndk` + Android SDK/NDK + Gradle (`assembleDebug` para `arm64-v8a`).
- **Pendiente de implementar en el motor Rust:**
  - Swapchain real de Vulkan `1.1` con `VK_KHR_android_surface` y render pass 3D + HUD `clay-layout`.
  - Conexión JNI real (`#[unsafe(no_mangle)]` / `jni` crate) en `engine/src/lib.rs` coincidiendo con `MotorNativo.kt`.
