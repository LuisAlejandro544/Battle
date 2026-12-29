# Bosque Táctico 5vs5

Juego móvil 3D de guerra moderna ambientado en un bosque con cabaña y árboles destructibles con buenas formas, combinado con personajes y armas de estética estilo bloque. Está diseñado exclusivamente para **Android 64 bits (`arm64-v8a`)** con **Vulkan 1.1 obligatorio**, orientado a distribución como APK de terceros (por ejemplo, Uptodown).

> Nota: La vista web de este repositorio muestra intencionadamente solo **Hello World**. El proyecto real del juego y sus recursos se encuentran en `engine/`, `lua/`, `android/`, `assets_src/` y `.github/workflows/`.

## Stack principal

- **Motor y física:** Rust `1.101.0` (`engine/`), compilado para `aarch64-linux-android` con `cargo-ndk` desde Gradle.
- **Gráficos:** Vulkan `1.1` obligatorio (`ash`, API `0x401000`, sin fallback a OpenGL ES).
- **Scripting y lógica:** Lua `5.5.1` embebido mediante `mlua` (licencia MIT).
- **HUD táctil en partida:** Layout declarativo en Lua `5.5.1` procesado con `clay-layout` (licencia Zlib) y renderizado dentro de Vulkan `1.1`.
- **Menús y pantallas móviles:** Kotlin `2.5.0` + Jetpack Compose (pantallas separadas, corrutinas fuera del hilo principal).
- **Modelado 3D externo:** Sculta `v0.6.0` (CLI headless para geometría rígida y modular) + Blender (`bpy` headless en scripts `.py` para rigging, terreno y exportación `.glb`).

Ninguna dependencia con licencia copyleft ni atribución obligatoria en pantalla se incluye dentro del APK. Sculta y Blender se ejecutan únicamente como herramientas externas para regenerar archivos `.glb`.

## Qué incluye actualmente

- **7 modelos `.glb` generados realmente con Sculta `v0.6.0`** (guardados en `android/app/src/main/assets/models/` y `public/models/`):
  - `fusil_asalto_762.glb`
  - `fogonazo_762.glb` (fogonazo 3D emisivo multicapa que envuelve la bala al salir)
  - `casa_bosque_modulos.glb`
  - `soldado_bloque_alpha.glb`
  - `arbol_pino_destructible.glb`
  - `arbol_pino_danado.glb` (pino inclinado con muesca CSG y madera astillada expuesta)
  - `bosque_tactico_5v5.glb`
- **9 vistas previas PNG renderizadas con Sculta** en `src/assets/renders/` (incluye `fogonazo_762_iso.png`, `fogonazo_762_quad.png` y `arbol_pino_danado_iso.png`).
- **Scripts regenerables** en texto plano:
  - Recetas Sculta-Pipe en `assets_src/sculta/` (7 scripts `.sculta`)
  - Scripts Blender Python (`bpy`) en `assets_src/blender/` (incluye `generar_fogonazo_animado.py` y `generar_animaciones_combate.py` para acciones NLA a 60 FPS)
- **Motor modular en Rust (`engine/`)** con:
  - Animaciones de combate (`engine/src/animation/mod.rs`): explosión del fogonazo (~72 ms), retroceso, ciclo de cerrojo, recarga y estados del soldado bloque.
  - Destrucción progresiva realista de árboles (`engine/src/destruction/mod.rs`): etapas `Intacto` → `Astillado` → `Debilitado` → `Cayendo` → `Caido`, astillas direccionales, muesca CSG, inclinación permanente, torque gravitatorio en bisagra, rebote contra el suelo y cobertura táctica final.
- **Scripts Lua `5.5.1` (`lua/`)**, incluidos `lua/config/destruccion_arboles.lua` y `lua/config/animaciones.lua` (identificadores estrictamente ASCII).
- **Proyecto Android Kotlin Compose (`android/`)** y **CI de GitHub Actions** (`.github/workflows/build_android_vulkan.yml`).

## Cómo regenerar modelos y compilar el APK

Como el desarrollo se realiza desde teléfono (sin PC local con Blender/Rust/NDK), la compilación y regeneración se ejecutan mediante **GitHub Actions**:

1. Sube el repositorio a GitHub.
2. Abre la pestaña **Actions** y ejecuta el workflow **Compilar Bosque Tactico APK (Vulkan 1.1 arm64-v8a)**.
3. El runner de Ubuntu instala Java `21`, Rust `1.101.0`, `cargo-ndk`, Sculta `v0.6.0` y Blender headless.
4. Regenera todos los `.glb` con `python3 assets_src/blender/regenerar_todo.py`.
5. Ejecuta `cargo check --all-targets` y `cargo test` dentro de `engine/` (con opción manual de `cargo clean`).
6. Compila el APK de 64 bits con Gradle invocando Rust obligatoriamente y publica el APK, los `.glb` y los PNG como artefactos.

## Regeneración manual solo con Sculta

```bash
python3 assets_src/blender/regenerar_todo.py
```

Si no hay Blender instalado en la máquina, define `SKIP_BLENDER=1` y `SCULTA_BIN=/ruta/a/sculta`.

## Documentación adicional

- `STRUCTURE.md` — Mapa detallado de carpetas y archivos.
- `ROADMAP.md` — Plan por fases hasta la versión jugable y multijugador 5vs5.
- `AI_CONTEXT.md` — Contexto técnico exacto para sesiones de IA.
- `AGENTS.md` — Reglas obligatorias para agentes que modifiquen el repositorio.
- `README_AI.md` — Guía rápida de arranque para agentes de IA.
