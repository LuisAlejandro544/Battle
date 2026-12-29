/**
 * Pantalla dedicada al mapa Bosque Táctico 5vs5.
 * Integra la escena 3D interactiva donde se pueden destruir pinos y muros de la cabaña.
 */

import { ForestArena3D } from '../ForestArena3D';
import { RENDERS } from '../../data/projectData';

export function MapScreen() {
  return (
    <div className="space-y-8">
      <div className="space-y-2">
        <h1 className="font-display text-3xl font-bold text-[#edf0ea]">Mapa Bosque Táctico 5vs5</h1>
        <p className="text-sm text-[#b9c2b3] max-w-2xl">
          Claro central con 5 soldados Alpha al sur y 5 Bravo al norte. Haz clic sobre cualquier
          pino o pared de la cabaña para disparar munición 7.62 y ver cómo cae en fragmentos.
        </p>
      </div>

      <ForestArena3D />

      <div className="grid grid-cols-1 md:grid-cols-12 gap-6 items-center border-t border-[#262e26] pt-8">
        <div className="md:col-span-7 space-y-2">
          <h2 className="font-display text-xl font-semibold text-[#edf0ea]">Referencia isométrica de Sculta</h2>
          <p className="text-sm text-[#b9c2b3]">
            Esta vista fue exportada directamente desde <span className="font-mono-data text-[#e1e6dd]">assets_src/sculta/bosque_tactico_5v5.sculta</span>.
            En GitHub Actions, Blender añade relieve ondulado y un radio más amplio alrededor del claro.
          </p>
          <div className="text-xs text-[#9ca696] pt-1">
            Alpha: sur (-Z) · Bravo: norte (+Z) · Máx. 10 combatientes · Cabaña y 12 pinos destructibles
          </div>
        </div>
        <div className="md:col-span-5 rounded-xl overflow-hidden border border-[#2a332a] bg-[#f6f8fc]">
          <img
            src={RENDERS.mapIsoImg}
            alt="Vista isométrica de Sculta del mapa 5vs5"
            referrerPolicy="no-referrer"
            className="w-full h-56 object-contain"
          />
        </div>
      </div>
    </div>
  );
}
