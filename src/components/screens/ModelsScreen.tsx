/**
 * Pantalla de Modelos y Scripts regenerables (.glb / .sculta / Blender .py).
 * Permite seleccionar cada activo generado, ver su render real de Sculta,
 * rotar su archivo GLB real y revisar el código fuente regenerable.
 */

import { useState } from 'react';
import { ASSETS_CATALOG } from '../../data/projectData';
import { GlbModelViewer } from '../GlbModelViewer';

export function ModelsScreen() {
  const [selectedId, setSelectedId] = useState(ASSETS_CATALOG[1].id);
  const selected = ASSETS_CATALOG.find((a) => a.id === selectedId) ?? ASSETS_CATALOG[0];

  return (
    <div className="space-y-8">
      <div className="space-y-2">
        <h1 className="font-display text-3xl font-bold text-[#edf0ea]">Modelos 3D y scripts regenerables</h1>
        <p className="text-sm text-[#b9c2b3] max-w-2xl">
          Todos los archivos <span className="font-mono-data text-[#e1e6dd]">.glb</span> se regeneran
          desde recetas en texto (<span className="font-mono-data text-[#e1e6dd]">.sculta</span> y{' '}
          <span className="font-mono-data text-[#e1e6dd]">.py</span> para Blender) sin saturar el repositorio con binarios pesados.
        </p>
      </div>

      <div className="flex flex-wrap gap-1.5 p-1.5 rounded-lg bg-[#1b211b] border border-[#2a332a]">
        {ASSETS_CATALOG.map((asset) => (
          <button
            key={asset.id}
            type="button"
            onClick={() => setSelectedId(asset.id)}
            className={`px-3.5 py-2 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 ${
              selected.id === asset.id
                ? 'bg-[#c89b3c] text-[#141711]'
                : 'text-[#cfd6c9] hover:bg-[#252d25]'
            }`}
          >
            {asset.nombre}
          </button>
        ))}
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
        <div className="lg:col-span-7">
          <GlbModelViewer
            glbUrl={selected.glbUrl}
            label={`${selected.id}.glb · ${selected.partes} piezas`}
            fallbackImage={selected.renderIso}
          />
        </div>

        <div className="lg:col-span-5 space-y-5">
          <div className="rounded-xl overflow-hidden border border-[#2a332a] bg-[#f6f8fc]">
            <img
              src={selected.renderIso}
              alt={`Render oficial Sculta de ${selected.nombre}`}
              referrerPolicy="no-referrer"
              className="w-full h-60 object-contain"
            />
          </div>

          <div className="rounded-xl border border-[#2a332a] bg-[#1b211b] p-5 space-y-3">
            <div className="text-xs text-[#9ca696]">
              {selected.categoria} · {selected.partes} piezas · {selected.pesoKb}
            </div>
            <h2 className="font-display text-xl font-semibold text-[#edf0ea]">{selected.nombre}</h2>
            <p className="text-sm text-[#b9c2b3] leading-relaxed">{selected.resumen}</p>
            <div className="space-y-1 pt-2 border-t border-[#262e26] text-xs font-mono-data text-[#cfd6c9]">
              <div>Sculta: {selected.scriptScultaPath}</div>
              <div>Blender: {selected.scriptBlenderPath}</div>
            </div>
            <pre className="mt-2 p-3 rounded-lg bg-[#121612] border border-[#262e26] text-[12px] text-[#dce2d6] font-mono-data overflow-x-auto leading-relaxed">
              {selected.snippet}
            </pre>
          </div>
        </div>
      </div>
    </div>
  );
}
