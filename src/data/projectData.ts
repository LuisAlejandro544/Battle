/**
 * Catálogo central de renders generados con Sculta v0.6.0, rutas GLB reales,
 * extractos de scripts regenerables (.sculta y Blender .py) y metadatos de la arquitectura.
 */

import rifleIsoImg from '../assets/renders/fusil_asalto_762_iso.png';
import rifleQuadImg from '../assets/renders/fusil_asalto_762_quad.png';
import cabinIsoImg from '../assets/renders/casa_bosque_modulos_iso.png';
import soldierQuadImg from '../assets/renders/soldado_bloque_quad.png';
import pineIsoImg from '../assets/renders/arbol_pino_iso.png';
import mapIsoImg from '../assets/renders/bosque_tactico_5v5_iso.png';

export type ScreenId = 'inicio' | 'mapa' | 'arsenal' | 'modelos' | 'arquitectura';

export interface AssetRecord {
  id: string;
  nombre: string;
  categoria: 'Arma' | 'Personaje' | 'Estructura' | 'Vegetación' | 'Mapa';
  resumen: string;
  glbUrl: string;
  renderIso: string;
  renderAlt?: string;
  scriptScultaPath: string;
  scriptBlenderPath: string;
  partes: number;
  pesoKb: string;
  snippet: string;
}

export const RENDERS = {
  rifleIsoImg,
  rifleQuadImg,
  cabinIsoImg,
  soldierQuadImg,
  pineIsoImg,
  mapIsoImg,
};

export const ASSETS_CATALOG: AssetRecord[] = [
  {
    id: 'fusil_asalto_762',
    nombre: 'Fusil Asalto 7.62',
    categoria: 'Arma',
    resumen: 'Estética bloque táctica con cajón en acero pavonado, culata y guardamanos de nogal, cargador curvo extruido y punto de mira en latón.',
    glbUrl: '/models/fusil_asalto_762.glb',
    renderIso: rifleIsoImg,
    renderAlt: rifleQuadImg,
    scriptScultaPath: 'assets_src/sculta/fusil_asalto_762_piezas.sculta',
    scriptBlenderPath: 'assets_src/blender/generar_fusil_asalto_762.py',
    partes: 23,
    pesoKb: '86 KB',
    snippet: `cargador_cuerpo = extrude2d([
  (0.030, -0.028), (0.098, -0.028),
  (0.116, -0.096), (0.146, -0.162),
  (0.188, -0.214), (0.128, -0.242),
  (0.080, -0.182), (0.046, -0.106),
], -0.015, 0.015, plane="xz") | bakelite()`,
  },
  {
    id: 'casa_bosque_modulos',
    nombre: 'Cabaña Destructible',
    categoria: 'Estructura',
    resumen: 'Casa modular con buena forma: cimiento de piedra, vigas esquineras, muros con ventanas y puerta, techo a dos aguas, sacos de arena y caja táctica.',
    glbUrl: '/models/casa_bosque_modulos.glb',
    renderIso: cabinIsoImg,
    scriptScultaPath: 'assets_src/sculta/casa_bosque_modulos.sculta',
    scriptBlenderPath: 'assets_src/blender/generar_mapa_bosque.py',
    partes: 23,
    pesoKb: '67 KB',
    snippet: `muro_front_izq = box(2.05, 0.24, 2.80, at=(-1.85, -2.5, 1.80))
  | cut(box(1.10, 0.40, 1.05, at=(-1.85, -2.5, 1.95)))
  | wood_plank() | group("casa_bosque/muros")`,
  },
  {
    id: 'soldado_bloque_alpha',
    nombre: 'Soldado Bloque (5vs5)',
    categoria: 'Personaje',
    resumen: 'Operador estilo bloque con extremidades independientes para rig en Blender y animación procedural en Rust, chaleco porta-placas, mochila y gafas.',
    glbUrl: '/models/soldado_bloque_alpha.glb',
    renderIso: soldierQuadImg,
    scriptScultaPath: 'assets_src/sculta/personaje_bloque_piezas.sculta',
    scriptBlenderPath: 'assets_src/blender/generar_soldado_bloque.py',
    partes: 18,
    pesoKb: '32 KB',
    snippet: `brazo_der = box(0.20, 0.20, 0.50,
  at=(0.36, -0.18, 1.24), rot=(82, 0, 0))
  | uniform_alpha() | group("soldado/brazo_der")`,
  },
  {
    id: 'arbol_pino_destructible',
    nombre: 'Pino Destructible',
    categoria: 'Vegetación',
    resumen: 'Conífera con forma orgánica escalonada: raíces, tronco cónico, ramas bajas y tres niveles de copa separables al recibir daño.',
    glbUrl: '/models/arbol_pino_destructible.glb',
    renderIso: pineIsoImg,
    scriptScultaPath: 'assets_src/sculta/arbol_pino_destructible.sculta',
    scriptBlenderPath: 'assets_src/blender/generar_mapa_bosque.py',
    partes: 11,
    pesoKb: '43 KB',
    snippet: `copa_baja  = cone(1.95, 0.55, 2.00, segs=9, at=(0,0,2.95)) | foliage_dark()
copa_media = cone(1.48, 0.38, 1.90, segs=9, at=(0.04,-0.02,4.35)) | foliage_mid()
copa_alta  = cone(1.02, 0.16, 1.75, segs=8, at=(0.08,-0.05,5.65)) | foliage_mid()`,
  },
  {
    id: 'bosque_tactico_5v5',
    nombre: 'Mapa Bosque 5vs5',
    categoria: 'Mapa',
    resumen: 'Claro central de 48 × 48 m con cabaña disputada al centro, 14 pinos instanciados, trincheras de sacos, rocas y despliegue 5 Alpha vs 5 Bravo.',
    glbUrl: '/models/bosque_tactico_5v5.glb',
    renderIso: mapIsoImg,
    scriptScultaPath: 'assets_src/sculta/bosque_tactico_5v5.sculta',
    scriptBlenderPath: 'assets_src/blender/generar_mapa_bosque.py',
    partes: 62,
    pesoKb: '47 KB',
    snippet: `inst(_sold_a, at=[(-6,-18,0),(-3,-17,0),(0,-18.5,0),(3,-17,0),(6,-18,0)],
  group="mapa/spawns_alpha", name="equipo_alpha")
inst(_sold_b, at=[(-6,18,0),(-3,17,0),(0,18.5,0),(3,17,0),(6,18,0)],
  group="mapa/spawns_bravo", name="equipo_bravo")`,
  },
];

export const STACK_SPEC = [
  { capa: 'Motor y física', tecnologia: 'Rust 1.101.0', detalle: 'arm64-v8a obligatorio vía cargo-ndk en Gradle', licencia: 'MIT / Apache-2.0' },
  { capa: 'Gráficos 3D', tecnologia: 'Vulkan 1.1 (ash)', detalle: 'Exige API 0x401000 en AndroidManifest.xml', licencia: 'MIT / Apache-2.0' },
  { capa: 'Scripting y bots', tecnologia: 'Lua 5.5.1 (mlua)', detalle: 'Config de armas, reglas 5vs5, IA y HUD', licencia: 'MIT' },
  { capa: 'HUD en partida', tecnologia: 'clay-layout en Vulkan', detalle: 'Cero latencia JNI y sin atribución en pantalla', licencia: 'Zlib' },
  { capa: 'Menús y pantallas', tecnologia: 'Kotlin 2.5.0 + Compose', detalle: 'Pantallas separadas, teclado nativo y ajustes', licencia: 'Apache-2.0' },
  { capa: 'Assets externos', tecnologia: 'Sculta v0.6.0 + Blender .py', detalle: 'Solo fuera del APK; regeneran .glb en CI', licencia: 'GPL-3.0 (herramienta externa)' },
];
