/**
 * Lógica pura compartida del claro Bosque Táctico 5vs5.
 * Replica las reglas de `engine/src/ecs/mod.rs`, `engine/src/destruction/mod.rs`
 * y `lua/config/armas.lua` para poder probar destrucción y balance en el navegador.
 */

export type TeamId = 'Alpha' | 'Bravo';

export interface RifleConfig {
  id: string;
  nombre: string;
  calibre: string;
  dano: number;
  danoEstructura: number;
  cadenciaRpm: number;
  cargador: number;
  reserva: number;
  recargaSeg: number;
  retrocesoVertical: number;
  alcanceOptimoM: number;
}

export const FUSIL_ASALTO_762: RifleConfig = {
  id: 'fusil_asalto_762',
  nombre: 'Fusil Asalto 7.62',
  calibre: '7.62x39',
  dano: 34,
  danoEstructura: 22,
  cadenciaRpm: 600,
  cargador: 30,
  reserva: 120,
  recargaSeg: 2.25,
  retrocesoVertical: 1.45,
  alcanceOptimoM: 45,
};

export interface UnitSpawn {
  id: string;
  team: TeamId;
  x: number;
  z: number;
  yaw: number;
  isPlayer: boolean;
}

export type DestructibleKind = 'pino' | 'muro' | 'techo' | 'sacos';

export interface DestructibleState {
  id: string;
  label: string;
  kind: DestructibleKind;
  x: number;
  y: number;
  z: number;
  hp: number;
  maxHp: number;
  destroyed: boolean;
}

/** Genera exactamente 10 soldados (5 Alpha al sur, 5 Bravo al norte). */
export function createForest5v5Spawns(): UnitSpawn[] {
  const spawns: UnitSpawn[] = [];
  for (let i = 0; i < 5; i += 1) {
    const x = -6 + i * 3;
    spawns.push({
      id: `alpha-${i + 1}`,
      team: 'Alpha',
      x,
      z: -16 - (i % 2 === 0 ? 1.5 : 0.5),
      yaw: 0,
      isPlayer: i === 2,
    });
    spawns.push({
      id: `bravo-${i + 1}`,
      team: 'Bravo',
      x,
      z: 16 + (i % 2 === 0 ? 1.5 : 0.5),
      yaw: Math.PI,
      isPlayer: false,
    });
  }
  return spawns;
}

/** Lista determinista de módulos de cabaña y pinos destructibles del claro central. */
export function createDestructibleForestState(): DestructibleState[] {
  const cabin: DestructibleState[] = [
    { id: 'muro-sur-izq', label: 'Muro frontal izq.', kind: 'muro', x: -1.85, y: 1.6, z: -2.4, hp: 66, maxHp: 66, destroyed: false },
    { id: 'muro-sur-der', label: 'Muro frontal der.', kind: 'muro', x: 1.85, y: 1.6, z: -2.4, hp: 66, maxHp: 66, destroyed: false },
    { id: 'muro-norte-izq', label: 'Muro trasero izq.', kind: 'muro', x: -1.5, y: 1.6, z: 2.4, hp: 66, maxHp: 66, destroyed: false },
    { id: 'muro-norte-der', label: 'Muro trasero der.', kind: 'muro', x: 1.5, y: 1.6, z: 2.4, hp: 66, maxHp: 66, destroyed: false },
    { id: 'muro-oeste', label: 'Muro oeste', kind: 'muro', x: -3.0, y: 1.6, z: 0, hp: 88, maxHp: 88, destroyed: false },
    { id: 'muro-este', label: 'Muro este', kind: 'muro', x: 3.0, y: 1.6, z: 0, hp: 88, maxHp: 88, destroyed: false },
    { id: 'techo-sur', label: 'Techo sur', kind: 'techo', x: 0, y: 3.7, z: -1.35, hp: 88, maxHp: 88, destroyed: false },
    { id: 'techo-norte', label: 'Techo norte', kind: 'techo', x: 0, y: 3.7, z: 1.35, hp: 88, maxHp: 88, destroyed: false },
  ];

  const pineCoords: Array<[number, number]> = [
    [-11.5, -10.0], [-14.5, -2.0], [-11.0, 8.0], [-15.5, 13.5],
    [-6.5, 14.5], [11.0, -11.0], [14.8, -3.5], [12.0, 8.5],
    [16.0, 12.5], [7.5, -14.5], [-18.5, -14.0], [18.5, -14.5],
  ];

  const pines: DestructibleState[] = pineCoords.map(([x, z], idx) => ({
    id: `pino-${idx + 1}`,
    label: `Pino ${idx + 1}`,
    kind: 'pino',
    x,
    y: 0,
    z,
    hp: 44,
    maxHp: 44,
    destroyed: false,
  }));

  const covers: DestructibleState[] = [
    { id: 'sacos-alpha', label: 'Sacos sur', kind: 'sacos', x: -4.2, y: 0.45, z: -11.5, hp: 66, maxHp: 66, destroyed: false },
    { id: 'sacos-bravo', label: 'Sacos norte', kind: 'sacos', x: 4.2, y: 0.45, z: 11.5, hp: 66, maxHp: 66, destroyed: false },
  ];

  return [...cabin, ...pines, ...covers];
}

/** Aplica daño a un elemento destructible y devuelve la nueva lista + si cayó en este disparo. */
export function applyDamageToProp(
  list: DestructibleState[],
  targetId: string,
  damage: number,
): { next: DestructibleState[]; destroyedNow: boolean } {
  let destroyedNow = false;
  const next = list.map((item) => {
    if (item.id !== targetId || item.destroyed) return item;
    const hp = Math.max(0, item.hp - Math.max(0, damage));
    if (hp === 0) destroyedNow = true;
    return { ...item, hp, destroyed: hp === 0 };
  });
  return { next, destroyedNow };
}

/** Cuenta cuántos elementos siguen intactos y cuántos fueron destruidos. */
export function summarizeDestruction(list: DestructibleState[]): {
  total: number;
  intact: number;
  destroyed: number;
  pinesDestroyed: number;
  cabinDestroyed: number;
} {
  let destroyed = 0;
  let pinesDestroyed = 0;
  let cabinDestroyed = 0;
  for (const item of list) {
    if (item.destroyed) {
      destroyed += 1;
      if (item.kind === 'pino') pinesDestroyed += 1;
      if (item.kind === 'muro' || item.kind === 'techo') cabinDestroyed += 1;
    }
  }
  return {
    total: list.length,
    intact: list.length - destroyed,
    destroyed,
    pinesDestroyed,
    cabinDestroyed,
  };
}

export type TreeDamageStage = 'Intacto' | 'Astillado' | 'Debilitado' | 'Cayendo' | 'Caido';

export interface ProgressiveTreeState {
  id: string;
  hp: number;
  maxHp: number;
  stage: TreeDamageStage;
  fallDirX: number;
  fallDirZ: number;
  tiltRad: number;
  angularVel: number;
  bounceCount: number;
  branchesBroken: number;
  creakTriggered: boolean;
  coverReady: boolean;
  useDamagedMesh: boolean;
}

const GRAVITY = 9.81;
const PINE_LENGTH_M = 6.4;
const RESTITUTION = 0.24;

/** Crea un pino intacto con los mismos parámetros físicos del motor Rust. */
export function createProgressiveTree(id = 'pino-1', maxHp = 110): ProgressiveTreeState {
  return {
    id,
    hp: maxHp,
    maxHp,
    stage: 'Intacto',
    fallDirX: 1,
    fallDirZ: 0,
    tiltRad: 0,
    angularVel: 0,
    bounceCount: 0,
    branchesBroken: 0,
    creakTriggered: false,
    coverReady: false,
    useDamagedMesh: false,
  };
}

/** Registra un impacto direccional en un pino y actualiza etapa, muesca e inclinación. */
export function hitProgressiveTree(
  tree: ProgressiveTreeState,
  damage: number,
  dirX = 1,
  dirZ = 0,
): ProgressiveTreeState {
  if (damage <= 0 || tree.stage === 'Cayendo' || tree.stage === 'Caido') return tree;
  const len = Math.hypot(dirX, dirZ) || 1;
  const nx = dirX / len;
  const nz = dirZ / len;
  const hp = Math.max(0, tree.hp - damage);
  const ratio = tree.maxHp > 0 ? hp / tree.maxHp : 0;

  if (ratio <= 0) {
    return {
      ...tree,
      hp: 0,
      stage: 'Cayendo',
      fallDirX: nx,
      fallDirZ: nz,
      tiltRad: Math.max(tree.tiltRad, 0.14),
      angularVel: Math.max(tree.angularVel, 0.45),
      branchesBroken: tree.branchesBroken + 2,
      creakTriggered: true,
      useDamagedMesh: true,
    };
  }
  if (ratio < 0.4) {
    const lean = 0.14 + (0.4 - ratio) * 0.48;
    return {
      ...tree,
      hp,
      stage: 'Debilitado',
      fallDirX: nx,
      fallDirZ: nz,
      tiltRad: Math.max(tree.tiltRad, lean),
      branchesBroken: tree.stage === 'Debilitado' ? tree.branchesBroken : tree.branchesBroken + 1,
      creakTriggered: true,
      useDamagedMesh: true,
    };
  }
  if (ratio < 0.7) {
    return {
      ...tree,
      hp,
      stage: 'Astillado',
      fallDirX: nx,
      fallDirZ: nz,
      branchesBroken: tree.stage === 'Intacto' ? tree.branchesBroken + 1 : tree.branchesBroken,
    };
  }
  return { ...tree, hp, fallDirX: nx, fallDirZ: nz };
}

/** Avanza la caída angular con torque gravitatorio, rebote al suelo y cobertura final. */
export function stepProgressiveTree(tree: ProgressiveTreeState, dtSecs: number): ProgressiveTreeState {
  if (tree.stage !== 'Cayendo' || dtSecs <= 0) return tree;
  const alpha = 1.5 * (GRAVITY / PINE_LENGTH_M) * Math.sin(Math.max(tree.tiltRad, 0.08));
  let angularVel = tree.angularVel + alpha * dtSecs;
  let tiltRad = tree.tiltRad + angularVel * dtSecs;
  let bounceCount = tree.bounceCount;
  let stage: TreeDamageStage = tree.stage;
  let coverReady = tree.coverReady;

  if (tiltRad >= Math.PI / 2) {
    tiltRad = Math.PI / 2;
    if (bounceCount < 2 && Math.abs(angularVel) > 0.35) {
      angularVel = -angularVel * RESTITUTION;
      bounceCount += 1;
    } else {
      angularVel = 0;
      stage = 'Caido';
      coverReady = true;
    }
  }

  return { ...tree, tiltRad, angularVel, bounceCount, stage, coverReady };
}

export interface MuzzleFlashSample {
  visible: boolean;
  scaleLength: number;
  scaleRadius: number;
  emissiveIntensity: number;
}

/** Evalúa la envolvente del fogonazo 7.62 (~72 ms) igual que `engine/src/animation/mod.rs`. */
export function sampleMuzzleFlash(
  elapsedSecs: number,
  durationSecs = 0.072,
  peakEmissive = 8.5,
): MuzzleFlashSample {
  if (elapsedSecs < 0 || elapsedSecs >= durationSecs || durationSecs <= 0) {
    return { visible: false, scaleLength: 0, scaleRadius: 0, emissiveIntensity: 0 };
  }
  const t = Math.min(1, Math.max(0, elapsedSecs / durationSecs));
  const peakT = 0.22;
  const envelope = t <= peakT ? t / peakT : Math.pow(Math.max(0, (1 - t) / (1 - peakT)), 1.35);
  const flicker = 0.9 + 0.14 * Math.abs(Math.sin(t * Math.PI * 5));
  return {
    visible: envelope > 0.02,
    scaleLength: 1.28 * envelope * flicker,
    scaleRadius: 1.15 * envelope,
    emissiveIntensity: peakEmissive * envelope * flicker,
  };
}

