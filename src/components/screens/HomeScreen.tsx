/**
 * Pantalla de Inicio del proyecto Bosque Táctico 5vs5.
 * Presenta las vistas reales renderizadas con Sculta v0.6.0 y ofrece accesos directos
 * a cada pantalla independiente del juego y su pipeline técnico.
 */

import { ArrowRight } from 'lucide-react';
import { ASSETS_CATALOG, RENDERS, ScreenId } from '../../data/projectData';

interface HomeScreenProps {
  onNavigate: (screen: ScreenId) => void;
}

export function HomeScreen({ onNavigate }: HomeScreenProps) {
  return (
    <div className="space-y-12">
      <section className="grid grid-cols-1 lg:grid-cols-12 gap-8 items-stretch">
        <div className="lg:col-span-5 flex flex-col justify-between space-y-6">
          <div className="space-y-4">
            <p className="text-xs font-medium text-[#c89b3c] tracking-wide">
              Prototipo móvil 5vs5 · Android 64 bits · Vulkan 1.1
            </p>
            <h1 className="font-display text-4xl md:text-5xl font-bold tracking-tight text-[#edf0ea] leading-[1.08] text-balance">
              Bosque Táctico con destrucción modular
            </h1>
            <p className="text-[15px] leading-relaxed text-[#b9c2b3] max-w-prose">
              Shooter de guerra moderna con personajes y armas estilo bloque, árboles y cabaña
              destructibles con mejores formas, motor propio en Rust 1.101.0, lógica y bots en
              Lua 5.5.1, menús en Kotlin Compose y activos regenerables desde Sculta y Blender.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-3 pt-2">
            <button
              type="button"
              onClick={() => onNavigate('mapa')}
              className="inline-flex items-center gap-2 px-5 py-2.5 rounded-lg bg-[#c89b3c] text-[#141711] text-sm font-semibold hover:bg-[#d6ab4e] transition-colors whitespace-nowrap shrink-0"
            >
              Probar mapa 5vs5
              <ArrowRight className="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={() => onNavigate('arsenal')}
              className="px-5 py-2.5 rounded-lg border border-[#323d32] bg-[#1b211b] text-[#e6ebe2] text-sm font-medium hover:bg-[#242c24] transition-colors whitespace-nowrap shrink-0"
            >
              Ver fusil 7.62 en 3D
            </button>
          </div>
        </div>

        <div className="lg:col-span-7 rounded-xl overflow-hidden border border-[#2a332a] bg-[#f6f8fc] flex items-center justify-center">
          <img
            src={RENDERS.mapIsoImg}
            alt="Render isométrico real del claro Bosque Táctico 5vs5 generado con Sculta"
            referrerPolicy="no-referrer"
            className="w-full h-full max-h-[420px] object-contain"
          />
        </div>
      </section>

      <section className="grid grid-cols-2 md:grid-cols-4 gap-4 border-y border-[#262e26] py-6">
        <div>
          <div className="text-xs text-[#9ca696]">Escaramuza máxima</div>
          <div className="font-mono-data text-2xl font-semibold text-[#edf0ea] mt-1">5 vs 5</div>
        </div>
        <div>
          <div className="text-xs text-[#9ca696]">API gráfica obligatoria</div>
          <div className="font-mono-data text-2xl font-semibold text-[#edf0ea] mt-1">Vulkan 1.1</div>
        </div>
        <div>
          <div className="text-xs text-[#9ca696]">Modelos GLB reales</div>
          <div className="font-mono-data text-2xl font-semibold text-[#edf0ea] mt-1">{ASSETS_CATALOG.length}</div>
        </div>
        <div>
          <div className="text-xs text-[#9ca696]">Arquitectura móvil</div>
          <div className="font-mono-data text-2xl font-semibold text-[#edf0ea] mt-1">arm64-v8a</div>
        </div>
      </section>

      <section className="space-y-5">
        <div className="flex items-end justify-between gap-4">
          <h2 className="font-display text-2xl font-semibold text-[#edf0ea]">
            Renders generados en consola con Sculta
          </h2>
          <button
            type="button"
            onClick={() => onNavigate('modelos')}
            className="text-sm text-[#c89b3c] hover:text-[#ddb65c] whitespace-nowrap shrink-0"
          >
            Abrir galería y scripts
          </button>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
          {ASSETS_CATALOG.slice(0, 4).map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => onNavigate(item.id === 'fusil_asalto_762' ? 'arsenal' : 'modelos')}
              className="group text-left rounded-xl overflow-hidden border border-[#2a332a] bg-[#1b211b] hover:border-[#495749] transition-colors flex flex-col"
            >
              <div className="aspect-[4/3] w-full bg-[#eef2f5] overflow-hidden flex items-center justify-center">
                <img
                  src={item.renderIso}
                  alt={`Render de ${item.nombre} generado con Sculta`}
                  referrerPolicy="no-referrer"
                  className="w-full h-full object-contain group-hover:scale-[1.03] transition-transform duration-200"
                />
              </div>
              <div className="p-4 space-y-1">
                <div className="text-xs text-[#9ca696]">
                  {item.categoria} · {item.pesoKb}
                </div>
                <div className="font-semibold text-[15px] text-[#edf0ea]">{item.nombre}</div>
              </div>
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}
