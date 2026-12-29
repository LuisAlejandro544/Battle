/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

/**
 * Componente principal de la entrada web.
 * Por indicación expresa, la web muestra únicamente "Hello World".
 * El juego real (Android 64 bits + Rust + Vulkan 1.1 + Lua 5.5 + Kotlin Compose)
 * vive en las carpetas /engine, /lua, /android, /assets_src y /.github/workflows.
 */
export default function App() {
  return (
    <main className="min-h-screen flex items-center justify-center bg-white text-neutral-900">
      <h1 className="text-4xl font-semibold tracking-tight">Hello World</h1>
    </main>
  );
}
