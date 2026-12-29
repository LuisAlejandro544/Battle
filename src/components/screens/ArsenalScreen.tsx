/**
 * Pantalla de Arsenal dedicada al Fusil Asalto 7.62.
 * Carga el archivo real `/models/fusil_asalto_762.glb` exportado por Sculta v0.6.0
 * junto con las estadísticas declaradas en `lua/config/armas.lua` y los renders PNG.
 */

import { GlbModelViewer } from '../GlbModelViewer';
import { FUSIL_ASALTO_762 } from '../../game/forestSim';
import { RENDERS } from '../../data/projectData';

export function ArsenalScreen() {
  const stats = [
    { label: 'Calibre', value: FUSIL_ASALTO_762.calibre },
    { label: 'Daño base', value: `${FUSIL_ASALTO_762.dano} PV` },
    { label: 'Daño a estructuras', value: `${FUSIL_ASALTO_762.danoEstructura} PV` },
    { label: 'Cadencia', value: `${FUSIL_ASALTO_762.cadenciaRpm} RPM` },
    { label: 'Cargador', value: `${FUSIL_ASALTO_762.cargador} / ${FUSIL_ASALTO_762.reserva}` },
    { label: 'Recarga', value: `${FUSIL_ASALTO_762.recargaSeg} s` },
  ];

  return (
    <div className="space-y-8">
      <div className="space-y-2">
        <h1 className="font-display text-3xl font-bold text-[#edf0ea]">Arsenal · {FUSIL_ASALTO_762.nombre}</h1>
        <p className="text-sm text-[#b9c2b3] max-w-2xl">
          Modelo 3D real exportado por Sculta v0.6.0 en formato GLB. Arrastra para rotar 360 grados
          y usa la barra inferior para inspeccionar cada ángulo.
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
        <div className="lg:col-span-8">
          <GlbModelViewer
            glbUrl="/models/fusil_asalto_762.glb"
            label="fusil_asalto_762.glb · 23 piezas"
            fallbackImage={RENDERS.rifleIsoImg}
          />
        </div>

        <div className="lg:col-span-4 rounded-xl border border-[#2a332a] bg-[#1b211b] p-5 space-y-5">
          <div>
            <h2 className="font-display text-lg font-semibold text-[#edf0ea]">Balance en Lua 5.5.1</h2>
            <p className="text-xs text-[#9ca696] mt-1 font-mono-data">lua/config/armas.lua</p>
          </div>

          <dl className="divide-y divide-[#262e26]">
            {stats.map((row) => (
              <div key={row.label} className="py-2.5 flex items-center justify-between text-sm">
                <dt className="text-[#b5beb0]">{row.label}</dt>
                <dd className="font-mono-data text-[#edf0ea] font-medium">{row.value}</dd>
              </div>
            ))}
          </dl>

          <p className="text-xs text-[#9ca696] leading-relaxed">
            Para evitar riesgos de derechos de autor en tiendas APK de terceros, el archivo se nombra
            de forma genérica y se regenera desde su receta Sculta y Blender Python.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        <figure className="rounded-xl overflow-hidden border border-[#2a332a] bg-[#f6f8fc]">
          <img
            src={RENDERS.rifleIsoImg}
            alt="Vista isométrica renderizada del fusil 7.62"
            referrerPolicy="no-referrer"
            className="w-full h-72 object-contain"
          />
          <figcaption className="bg-[#1b211b] border-t border-[#2a332a] px-4 py-2.5 text-xs text-[#b9c2b3]">
            Render isométrico real desde Sculta (acero pavonado, nogal y cargador curvo extruido)
          </figcaption>
        </figure>

        <figure className="rounded-xl overflow-hidden border border-[#2a332a] bg-[#eef2f5]">
          <img
            src={RENDERS.rifleQuadImg}
            alt="Vista ortográfica cuádruple del fusil 7.62"
            referrerPolicy="no-referrer"
            className="w-full h-72 object-contain"
          />
          <figcaption className="bg-[#1b211b] border-t border-[#2a332a] px-4 py-2.5 text-xs text-[#b9c2b3]">
            Planos cuádruples (frontal, lateral, isométrico trasero y delantero)
          </figcaption>
        </figure>
      </div>
    </div>
  );
}
