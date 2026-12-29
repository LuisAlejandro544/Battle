import test from 'node:test';
import assert from 'node:assert/strict';
import {
  FUSIL_ASALTO_762,
  applyDamageToProp,
  createDestructibleForestState,
  createForest5v5Spawns,
  createProgressiveTree,
  hitProgressiveTree,
  sampleMuzzleFlash,
  stepProgressiveTree,
  summarizeDestruction,
} from './forestSim';

test('el despliegue inicial genera exactamente 5 Alpha y 5 Bravo', () => {
  const spawns = createForest5v5Spawns();
  assert.equal(spawns.length, 10);
  assert.equal(spawns.filter((u) => u.team === 'Alpha').length, 5);
  assert.equal(spawns.filter((u) => u.team === 'Bravo').length, 5);
  assert.equal(spawns.filter((u) => u.isPlayer).length, 1);
});

test('dos impactos de estructura del fusil 7.62 derriban un pino', () => {
  const initial = createDestructibleForestState();
  const hit1 = applyDamageToProp(initial, 'pino-1', FUSIL_ASALTO_762.danoEstructura);
  assert.equal(hit1.destroyedNow, false);
  const hit2 = applyDamageToProp(hit1.next, 'pino-1', FUSIL_ASALTO_762.danoEstructura);
  assert.equal(hit2.destroyedNow, true);
  const summary = summarizeDestruction(hit2.next);
  assert.equal(summary.pinesDestroyed, 1);
  assert.equal(summary.destroyed, 1);
});

test('un objeto ya destruido no vuelve a contarse ni bajar de 0 HP', () => {
  const initial = createDestructibleForestState();
  const destroyed = applyDamageToProp(initial, 'muro-oeste', 200);
  assert.equal(destroyed.destroyedNow, true);
  const repeat = applyDamageToProp(destroyed.next, 'muro-oeste', 50);
  assert.equal(repeat.destroyedNow, false);
  const wall = repeat.next.find((item) => item.id === 'muro-oeste');
  assert.equal(wall?.hp, 0);
});

test('un pino progresa Intacto -> Astillado -> Debilitado -> Cayendo -> Caido con rebote', () => {
  let tree = createProgressiveTree('pino-fisica', 110);
  assert.equal(tree.stage, 'Intacto');

  // 110 -> 70 HP (63%): Astillado
  tree = hitProgressiveTree(tree, 40, 0, 1);
  assert.equal(tree.stage, 'Astillado');
  assert.equal(tree.branchesBroken, 1);

  // 70 -> 30 HP (27%): Debilitado con muesca CSG e inclinación
  tree = hitProgressiveTree(tree, 40, 0, 1);
  assert.equal(tree.stage, 'Debilitado');
  assert.equal(tree.useDamagedMesh, true);
  assert.equal(tree.creakTriggered, true);
  assert.ok(tree.tiltRad > 0.14);

  // 30 -> 0 HP: inicia caída angular direccional
  tree = hitProgressiveTree(tree, 35, 0, 1);
  assert.equal(tree.stage, 'Cayendo');

  for (let i = 0; i < 240; i += 1) {
    tree = stepProgressiveTree(tree, 0.016);
  }
  assert.equal(tree.stage, 'Caido');
  assert.equal(tree.coverReady, true);
  assert.ok(tree.bounceCount >= 1);
  assert.ok(Math.abs(tree.tiltRad - Math.PI / 2) < 0.001);
});

test('el fogonazo 7.62 alcanza su pico y se apaga tras 72 ms', () => {
  const before = sampleMuzzleFlash(-0.01);
  assert.equal(before.visible, false);

  const peak = sampleMuzzleFlash(0.016);
  assert.equal(peak.visible, true);
  assert.ok(peak.emissiveIntensity > 5.0);
  assert.ok(peak.scaleLength > 1.0);

  const after = sampleMuzzleFlash(0.075);
  assert.equal(after.visible, false);
  assert.equal(after.emissiveIntensity, 0);
});
