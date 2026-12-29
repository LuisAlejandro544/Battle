import test from 'node:test';
import assert from 'node:assert/strict';
import {
  FUSIL_ASALTO_762,
  applyDamageToProp,
  createDestructibleForestState,
  createForest5v5Spawns,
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
