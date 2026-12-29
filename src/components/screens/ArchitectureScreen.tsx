/**
 * Pantalla de Arquitectura Técnica, Licencias y Compilación APK (GitHub Actions).
 * Explica claramente cómo se integran Rust 1.101.0, Vulkan 1.1, Lua 5.5.1, Kotlin 2.5.0,
 * Sculta externo y Blender .py en arm64-v8a sin licencias copyleft dentro del APK.
 */

import { STACK_SPEC } from '../../data/projectData';

export function ArchitectureScreen() {
  const carpetas = [
    { ruta: 'engine/', desc: 'Motor Rust 1.101.0 (Vulkan 1.1, ECS 5vs5, destrucción, glTF y mlua)' },
    { ruta: 'lua/', desc: 'Scripts Lua 5.5.1: balance de fusil 7.62, reglas 5vs5, bots y HUD' },
    { ruta: 'android/', desc: 'App Kotlin 2.5.0 + Jetpack Compose (arm64-v8a, Gradle compila Rust)' },
    { ruta: 'assets_src/sculta/', desc: 'Recetas Sculta-Pipe ejecutadas aquí para generar GLB y PNG reales' },
    { ruta: 'assets_src/blender/', desc: 'Scripts Blender (.py) para rigging, terreno extendido y regeneración' },
    { ruta: '.github/workflows/', desc: 'CI que instala Rust 1.101, Sculta y Blender, corre cargo check y genera APK' },
  ];

  return (
    <div className="space-y-10">
      <div className="space-y-2">
        <h1 className="font-display text-3xl font-bold text-[#edf0ea]">Arquitectura y compilación APK</h1>
        <p className="text-sm text-[#b9c2b3] max-w-2xl">
          Proyecto preparado para compilarse de forma remota en GitHub Actions desde el teléfono,
          exigiendo Vulkan 1.1 y arquitectura exclusiva de 64 bits (arm64-v8a) para Uptodown o APK de terceros.
        </p>
      </div>

      <section className="rounded-xl border border-[#2a332a] bg-[#1b211b] overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead>
            <tr className="border-b border-[#2a332a] text-xs text-[#9ca696]">
              <th className="py-3 px-4 font-medium">Capa</th>
              <th className="py-3 px-4 font-medium">Tecnología</th>
              <th className="py-3 px-4 font-medium">Rol</th>
              <th className="py-3 px-4 font-medium">Licencia</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#242c24]">
            {STACK_SPEC.map((row) => (
              <tr key={row.capa}>
                <td className="py-3 px-4 text-[#edf0ea] font-medium whitespace-nowrap">{row.capa}</td>
                <td className="py-3 px-4 font-mono-data text-[#d8b45f] whitespace-nowrap">{row.tecnologia}</td>
                <td className="py-3 px-4 text-[#c2cbbd]">{row.detalle}</td>
                <td className="py-3 px-4 text-[#a9b3a3] whitespace-nowrap">{row.licencia}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <section className="grid grid-cols-1 md:grid-cols-2 gap-6">
        <div className="rounded-xl border border-[#2a332a] bg-[#1b211b] p-6 space-y-4">
          <h2 className="font-display text-xl font-semibold text-[#edf0ea]">Estructura modular creada</h2>
          <dl className="divide-y divide-[#242c24]">
            {carpetas.map((c) => (
              <div key={c.ruta} className="py-2.5 space-y-0.5">
                <dt className="font-mono-data text-xs text-[#d8b45f]">{c.ruta}</dt>
                <dd className="text-sm text-[#b9c2b3]">{c.desc}</dd>
              </div>
            ))}
          </dl>
        </div>

        <div className="rounded-xl border border-[#2a332a] bg-[#1b211b] p-6 space-y-4">
          <h2 className="font-display text-xl font-semibold text-[#edf0ea]">Flujo de GitHub Actions</h2>
          <ol className="space-y-3 text-sm text-[#b9c2b3] list-decimal list-inside">
            <li>Instala Java 21, Rust 1.101.0 con target <span className="font-mono-data text-[#edf0ea]">aarch64-linux-android</span> y <span className="font-mono-data text-[#edf0ea]">cargo-ndk</span>.</li>
            <li>Descarga Sculta v0.6.0 y Blender headless en el runner Ubuntu.</li>
            <li>Ejecuta <span className="font-mono-data text-[#edf0ea]">regenerar_todo.py</span> para reconstruir todos los <span className="font-mono-data text-[#edf0ea]">.glb</span> desde texto.</li>
            <li>Corre <span className="font-mono-data text-[#edf0ea]">cargo check</span> y pruebas unitarias (con opción de <span className="font-mono-data text-[#edf0ea]">cargo clean</span>).</li>
            <li>Compila el APK de 64 bits con Gradle invocando Rust obligatoriamente y sube el APK más los PNG renderizados.</li>
          </ol>
          <p className="text-xs text-[#9ca696] pt-2 border-t border-[#262e26]">
            En esta consola no están instalados Blender ni Rust/Cargo, por eso los renders PNG y los GLB incluidos se generaron con Sculta v0.6.0 descargado directamente.
          </p>
        </div>
      </section>
    </div>
  );
}
