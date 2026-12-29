# README_AI.md — Arranque rápido para agentes de IA

Lee este archivo primero para entender el estado del proyecto en menos de 30 segundos.

## Orden de lectura recomendado

1. `AI_CONTEXT.md` — Stack exacto, versiones (`Rust 1.101.0`, `Vulkan 1.1`, `Lua 5.5.1`, `Kotlin 2.5.0`, `Sculta v0.6.0`), restricciones legales y estado real.
2. `AGENTS.md` — Reglas innegociables de arquitectura, licencias, Gradle/Rust y comportamiento web.
3. `STRUCTURE.md` — Dónde vive cada módulo y qué ha sido probado realmente.
4. `ROADMAP.md` — Qué falta por construir en la fase actual.

## Resumen en 5 líneas

- Juego móvil Android **64 bits (`arm64-v8a`)** con **Vulkan `1.1` obligatorio**: escaramuza **5vs5** en un bosque destructible con tala progresiva realista (`Intacto` → `Astillado` → `Debilitado` → `Cayendo` → `Caido`).
- Motor en `engine/` (**Rust `1.101.0`** + `ash` + `mlua` Lua `5.5.1` + `clay-layout` Zlib + módulo `animation/` para `fogonazo_762`); menús en `android/` (**Kotlin `2.5.0` + Jetpack Compose**).
- Assets regenerables en `assets_src/sculta/` y `assets_src/blender/` (**7 `.glb` y 9 `.png`** ya generados realmente con **Sculta `v0.6.0`**, incluidos `fogonazo_762.glb` y `arbol_pino_danado.glb`).
- El compilado completo (Blender headless con scripts NLA de animaciones + `cargo check`/`cargo test` + APK `arm64-v8a`) está definido en `.github/workflows/build_android_vulkan.yml`.
- **La web (`src/App.tsx`) es solo un `Hello World` por decisión expresa del usuario.**

## Comandos clave

```bash
# Regenerar modelos solo con Sculta (si está en PATH o SCULTA_BIN)
SKIP_BLENDER=1 SCULTA_BIN=/ruta/a/sculta python3 assets_src/blender/regenerar_todo.py

# Regenerar con Sculta + Blender (incluye horneado de animaciones NLA)
python3 assets_src/blender/regenerar_todo.py

# Validar sintaxis de scripts Blender sin tener Blender instalado
python3 -m py_compile assets_src/blender/*.py

# Ejecutar pruebas unitarias de tala progresiva y fogonazo (espejo TS)
npx tsx --test src/game/forestSim.test.ts

# En un entorno con Rust 1.101.0 instalado
cd engine && cargo check --all-targets && cargo test
```

## Trampas comunes que debes evitar

1. **No** pongas `cabaña` ni caracteres con `ñ`/tildes en identificadores Lua (ya se corrigió a `cabana_destruida`; usa siempre ASCII en `lua/`).
2. **No** cambies `src/App.tsx` para volver a montar pantallas web si el usuario no lo pide.
3. **No** añadas **Slint** ni metas **Sculta** como librería dentro de `engine/Cargo.toml`.
4. **No** quites `dependsOn("compilarMotorRustArm64")` de `android/app/build.gradle.kts`.
5. **No** uses nombres de marcas comerciales registradas en archivos de armas o modelos.
6. **No** afirmes haber ejecutado `cargo check` o `blender` si no existen en el entorno actual; verifica con `command -v` primero.
