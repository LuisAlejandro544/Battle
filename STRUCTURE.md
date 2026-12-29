# Estructura del Proyecto

Mapa de carpetas y propósito de cada parte del repositorio.

```text
/
├── README.md                                  # Documentación general del proyecto
├── ROADMAP.md                                 # Plan de desarrollo por fases
├── STRUCTURE.md                               # Este mapa de estructura
├── AI_CONTEXT.md                              # Contexto técnico compacto para IA
├── AGENTS.md                                  # Reglas obligatorias para agentes de código
├── README_AI.md                               # Onboarding rápido para agentes de IA
│
├── .github/
│   └── workflows/
│       └── build_android_vulkan.yml           # CI: Sculta + Blender + Rust 1.101 + cargo check/test + APK arm64-v8a
│
├── engine/                                    # Motor a medida en Rust 1.101.0 (sin GPL)
│   ├── Cargo.toml                             # Dependencias permisivas: ash, mlua (lua55), clay-layout, glam, gltf
│   └── src/
│       ├── lib.rs                             # EngineRuntime + trigger_shot/hit_tree_directional + tests unitarios
│       ├── animation/
│       │   └── mod.rs                         # MuzzleFlashAnim, WeaponAnimator, SoldierAnimator (fogonazo y combate)
│       ├── renderer/
│       │   └── mod.rs                         # Configuración estricta Vulkan 1.1 (0x401000) y extensiones Android
│       ├── ecs/
│       │   └── mod.rs                         # MatchState, equipos Alpha/Bravo (5vs5), RifleStats, CombatUnit
│       ├── destruction/
│       │   └── mod.rs                         # DestructibleWorld: tala progresiva (5 etapas, torque, rebote) y cabaña
│       ├── assets/
│       │   └── mod.rs                         # Lector/validador de modelos .glb mediante gltf
│       └── scripting/
│           └── mod.rs                         # VM Lua 5.5.1 (mlua) para armas y decisiones de bots
│
├── lua/                                       # Scripts de juego en Lua 5.5.1 (empaquetados en assets del APK)
│   ├── config/
│   │   ├── armas.lua                          # Estadísticas del fusil_asalto_762
│   │   ├── animaciones.lua                    # Tiempos y curvas del fogonazo 7.62, fusil y soldado bloque
│   │   ├── destruccion_arboles.lua            # Umbrales de tala, torque, rebote y astillas
│   │   └── partida_5v5.lua                    # Reglas, duración, bajas objetivo y puntos de aparición 5vs5
│   ├── ai/
│   │   └── bots_tacticos.lua                  # Lógica táctica de bots offline
│   └── ui/
│       └── hud_combate.lua                    # Layout declarativo táctil para clay-layout dentro de Vulkan 1.1
│
├── android/                                   # Proyecto móvil Kotlin 2.5.0 + Jetpack Compose
│   ├── settings.gradle.kts
│   ├── build.gradle.kts                       # Plugins globales (Kotlin 2.5.0 + Compose)
│   └── app/
│       ├── build.gradle.kts                   # Solo arm64-v8a; invoca cargo-ndk obligatoriamente en preBuild
│       └── src/main/
│           ├── AndroidManifest.xml            # Exige Vulkan 1.1 (0x401000) y orientación horizontal
│           ├── assets/models/                 # 7 modelos .glb listos para el APK (generados por Sculta)
│           │   ├── fusil_asalto_762.glb
│           │   ├── fogonazo_762.glb
│           │   ├── casa_bosque_modulos.glb
│           │   ├── soldado_bloque_alpha.glb
│           │   ├── arbol_pino_destructible.glb
│           │   ├── arbol_pino_danado.glb
│           │   └── bosque_tactico_5v5.glb
│           └── java/com/bosquetactico/app/
│               ├── MainActivity.kt            # Navegación multipantalla en Jetpack Compose
│               └── bridge/
│                   └── MotorNativo.kt         # Puente JNI hacia libmotor_bosque.so
│
├── assets_src/                                # Fuentes regenerables en texto (sin binarios pesados)
│   ├── sculta/                                # 7 recetas Sculta-Pipe v0.6.0 (ejecutables sin GPU)
│   │   ├── fusil_asalto_762_piezas.sculta
│   │   ├── fogonazo_762.sculta
│   │   ├── casa_bosque_modulos.sculta
│   │   ├── personaje_bloque_piezas.sculta
│   │   ├── arbol_pino_destructible.sculta
│   │   ├── arbol_pino_danado.sculta
│   │   └── bosque_tactico_5v5.sculta
│   └── blender/                               # Scripts Blender bpy para rigging, animaciones NLA y exportación
│       ├── generar_fusil_asalto_762.py
│       ├── generar_fogonazo_animado.py
│       ├── generar_animaciones_combate.py
│       ├── generar_soldado_bloque.py
│       ├── generar_mapa_bosque.py
│       └── regenerar_todo.py                  # Orquestador maestro Sculta + Blender
│
├── public/
│   └── models/                                # Copia web de los 7 .glb generados por Sculta
│
├── src/                                       # Aplicación web Vite (actualmente muestra solo Hello World)
│   ├── App.tsx                                # Renderiza únicamente <h1>Hello World</h1>
│   ├── index.css                              # Estilos Tailwind v4
│   ├── main.tsx                               # Entrada React
│   ├── assets/renders/                        # 9 PNG reales renderizados con Sculta v0.6.0
│   ├── data/                                  # Datos residuales del visor previo (no montado por App.tsx)
│   ├── game/                                  # Simulación pura TS + 5 tests unitarios (tala progresiva y fogonazo)
│   └── components/                            # Componentes previos del visor web (no montados por App.tsx)
│
├── index.html                                 # HTML base (título "Hello World")
├── metadata.json                              # Metadatos del entorno
├── package.json                               # Dependencias web
├── tsconfig.json                              # Configuración TypeScript
└── vite.config.ts                             # Configuración Vite
```

## Notas sobre generación de binarios

- Los 7 `.glb` y 9 `.png` existentes fueron generados realmente con **Sculta `v0.6.0`**.
- Los scripts `.py` de `assets_src/blender/` están validados en sintaxis con `py_compile`, pero **aún no se han ejecutado dentro de Blender** porque Blender no está instalado en este contenedor.
- `engine/` aún no ha sido compilado con `cargo check` ni `cargo test` en este contenedor porque `rustc`/`cargo` no están instalados aquí; esa verificación corre en GitHub Actions.
- La lógica espejo pura (`src/game/forestSim.ts`) se probó localmente con `node:test` (`5/5` tests pasando, cubriendo 5vs5, tala progresiva con rebote y envolvente del fogonazo).
