# AGENTS.md — Reglas para agentes de IA

Sigue estas reglas de forma estricta antes de proponer o aplicar cambios en este repositorio.

## 1. Razonamiento y lectura selectiva

- Razona paso a paso antes de editar cualquier archivo: qué herramientas usarás, qué impacto tiene el cambio y qué licencias/arquitecturas afecta.
- No abras archivos que no sean necesarios para la tarea actual.
- Explica claramente al inicio de cada archivo de código qué hace su lógica y qué contiene.

## 2. Arquitectura y alcance

- **Desarrollo modular:** mantén separados motor (`engine/`), scripts (`lua/`), app Android (`android/`), recetas 3D (`assets_src/`) y CI (`.github/workflows/`). No metas toda la lógica en un solo archivo.
- **No cambiar diseño ni lógica existente sin motivo:** si el usuario pide un ajuste puntual, no refactorices pantallas, iconos ni sistemas ajenos al pedido.
- **Web en `Hello World`:** `src/App.tsx` debe permanecer mostrando únicamente `Hello World` a menos que el usuario pida expresamente añadir interfaz web.
- **UI móvil multipantalla:** en Android (`Kotlin` + `Jetpack Compose`), cada apartado debe tener su propia pantalla (menú, mapa 5vs5, arsenal, ajustes, partida) o diálogo cuando corresponda; no amontones todo en una sola pantalla.

## 3. Reglas obligatorias de Android, Rust y Vulkan

- **Solo 64 bits (`arm64-v8a`)** y **Vulkan `1.1` obligatorio (`0x401000`)**.
- **Sin fallbacks ni atajos:** Gradle (`android/app/build.gradle.kts`) debe compilar el motor Rust (`cargo-ndk`) siempre; prohibido saltárselo o crear funciones simuladas de reemplazo en Kotlin.
- **Corrutinas en Android:** las cargas de I/O, scripts Lua y llamadas pesadas van fuera del hilo principal (`Dispatchers.IO`).
- **Rust sin `target/` pesado:** para validar código Rust en entornos con toolchain disponible, usa `cargo check` y `cargo clean` cuando corresponda. Si `rustc`/`cargo`/`blender` no están instalados en el entorno actual, actualiza/usa `.github/workflows/build_android_vulkan.yml` para validarlos allí.
- **Pruebas en entornos sin PC:** recuerda que el usuario trabaja desde teléfono; no le pidas ejecutar herramientas locales de PC si pueden automatizarse en GitHub Actions.

## 4. Dependencias, licencias y nombres

- **No uses dependencias con licencias que obliguen a abrir el código o dar créditos visibles** dentro del APK (evitar GPL/LGPL/AGPL y librerías como Slint).
- Prefiere dependencias reales y funcionales bajo licencias permisivas (`MIT`, `Apache-2.0`, `Zlib`, `BSD`). No improvises reinvenciones frágiles "sin dependencias" si una crate madura resuelve mejor el problema.
- **Sculta y Blender solo externos:** úsalos únicamente para generar `.glb` y `.png` en tiempo de build/pipeline; nunca los incluyas en el APK.
- **Sin marcas registradas en nombres de archivos:** usa nombres genéricos (`fusil_asalto_762`, `soldado_bloque`, `casa_bosque_modulos`, etc.).

## 5. Modelos 3D regenerables y animaciones

- Nunca guardes cambios solo en un `.glb` sin reflejar la receta en `assets_src/sculta/*.sculta` y/o `assets_src/blender/*.py`.
- Siempre que modifiques una receta `.sculta` y Sculta esté disponible en la consola, vuelve a exportar el `.glb` y renderiza el `.png` para inspeccionarlo visualmente antes de darlo por bueno.
- Mantén la distinción estética: personajes/armas en bloques; árboles (intacto y dañado con muesca CSG) y cabaña con formas trabajadas y módulos destructibles.
- Conserva el eje de disparo **`+X` desde `X=0`** en `fogonazo_762.glb` para anclarlo directo a `muzzle_anchor`, y mantén sincronizados los umbrales de tala progresiva entre `lua/config/destruccion_arboles.lua`, `engine/src/destruction/mod.rs` y `src/game/forestSim.ts`.
