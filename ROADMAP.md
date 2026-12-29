# Roadmap — Bosque Táctico 5vs5

Plan de evolución por fases pensado para construir sin PC (compilación en GitHub Actions y pruebas en teléfono Android de 64 bits con Vulkan 1.1).

## Estado actual (Base inicial completada)

- [x] Arquitectura modular definida: Rust `1.101.0` + Vulkan `1.1` + Lua `5.5.1` + Kotlin `2.5.0` / Jetpack Compose + `clay-layout`.
- [x] Verificación de licencias permisivas dentro del APK (MIT / Apache-2.0 / Zlib; Sculta y Blender solo externos).
- [x] Generación real de 5 modelos `.glb` y 6 renders PNG con Sculta `v0.6.0`.
- [x] Recetas regenerables en `assets_src/sculta/` y scripts Blender `bpy` en `assets_src/blender/`.
- [x] Base modular de simulación 5vs5, destrucción de pinos/muros y VM Lua `5.5.1` en `engine/` y `lua/`.
- [x] Pantallas separadas en Kotlin Compose y manifiesto Android con Vulkan `1.1` (`0x401000`) y `arm64-v8a`.
- [x] Workflow inicial de GitHub Actions (`.github/workflows/build_android_vulkan.yml`).

## Fase 1 — Prototipo jugable offline (5vs5 con bots)

- [ ] Completar renderizador swapchain Vulkan `1.1` real (`VK_KHR_android_surface`, pipelines PBR básicos, depth buffer y batcher 2D para `clay-layout`).
- [ ] Conectar `MotorNativo.kt` (JNI) con `android_main` y `SurfaceView` / `AndroidExternalSurface`.
- [ ] Dibujar los `.glb` reales en Vulkan (`mapa_bosque_5v5.glb`, `fusil_asalto_762.glb`, `soldado_bloque_alpha.glb`, `soldado_bloque_bravo.glb`).
- [ ] Controles táctiles reales desde `lua/ui/hud_combate.lua` (joystick, disparo, mira, recarga, agacharse, saltar).
- [ ] Bucle de escaramuza 5 Alpha vs 5 Bravo con bots controlados desde `lua/ai/bots_tacticos.lua`.
- [ ] Confirmar en GitHub Actions que `cargo check`, `cargo test`, Blender headless y `gradle assembleDebug` generan un APK instalable en teléfono.

## Fase 2 — Destrucción avanzada y sensación de disparo

- [ ] Física de caída completa para árboles (separar tronco, ramas y copas al recibir daño).
- [ ] Colapso estructural de módulos de la cabaña (si caen las vigas esquineras, cae la sección del techo).
- [ ] Sistema de animaciones esqueléticas en Rust usando el armature exportado por `generar_soldado_bloque.py`.
- [ ] Audio espacial para disparos 7.62, impactos en madera/tierra y derrumbes.
- [ ] Retroceso, dispersión, fogonazo desde `muzzle_anchor` y partículas de polvo/astillas.
- [ ] Optimización Vulkan `1.1` para teléfonos de gama media (instancing de pinos, frustum culling, budgets de memoria).

## Fase 3 — Multijugador real 5vs5

- [ ] Servidor autoritativo ligero (Rust) con tick fijo y sincronización de estado/destrucción.
- [ ] Predicción en cliente, interpolación de jugadores y reconciliación de impactos.
- [ ] Salas privadas / matchmaking básico en pantallas dedicadas de Kotlin Compose.
- [ ] Reemplazar bots gradualmente cuando falten jugadores humanos (backfill 5vs5).

## Fase 4 — Contenido y publicación APK de terceros

- [ ] Añadir más armas genéricas (subfusil, escopeta, rifle de cerrojo) desde recetas Sculta/Blender.
- [ ] Segundo mapa con más edificaciones destructibles.
- [ ] Firma release del APK `arm64-v8a` desde secretos de GitHub Actions.
- [ ] Pruebas de estabilidad térmica, batería y compatibilidad en distintos SoC con Vulkan `1.1`.
- [ ] Preparar paquete y ficha para publicación en Uptodown / distribución APK externa.
