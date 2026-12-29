/**
 * Escena 3D interactiva del mapa Bosque Táctico 5vs5.
 * Combina soldados estilo bloque (5 Alpha vs 5 Bravo con fusiles 7.62),
 * cabaña central destructible por paneles y pinos orgánicos destructibles al hacer clic.
 */

import { useEffect, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { ChevronDown, ChevronUp, Crosshair, RotateCcw } from 'lucide-react';
import {
  DestructibleState,
  FUSIL_ASALTO_762,
  applyDamageToProp,
  createDestructibleForestState,
  createForest5v5Spawns,
  summarizeDestruction,
} from '../game/forestSim';

type ForestCam = 'aerea' | 'cabana' | 'alpha' | 'bravo';

const detectSoftwareGl = (): boolean => {
  const probe = document.createElement('canvas').getContext('webgl2');
  if (!probe) return true;
  const ext = probe.getExtension('WEBGL_debug_renderer_info');
  const param = ext ? ext.UNMASKED_RENDERER_WEBGL : probe.RENDERER;
  const gpu = String(probe.getParameter(param));
  probe.getExtension('WEBGL_lose_context')?.loseContext();
  return /SwiftShader|llvmpipe|softpipe|Software|Basic Render/i.test(gpu);
};

interface DebrisItem {
  mesh: THREE.Mesh;
  vel: THREE.Vector3;
  life: number;
}

/** Construye un soldado estilo Minecraft táctico con fusil 7.62 en bloque. */
function buildBlockySoldier(team: 'Alpha' | 'Bravo'): THREE.Group {
  const group = new THREE.Group();
  const uniformColor = team === 'Alpha' ? '#365f82' : '#853c33';
  const helmetColor = team === 'Alpha' ? '#264560' : '#632922';

  const skinMat = new THREE.MeshStandardMaterial({ color: '#c49873', roughness: 0.82 });
  const uniMat = new THREE.MeshStandardMaterial({ color: uniformColor, roughness: 0.88 });
  const vestMat = new THREE.MeshStandardMaterial({ color: '#2b302a', roughness: 0.68, metalness: 0.1 });
  const helmMat = new THREE.MeshStandardMaterial({ color: helmetColor, roughness: 0.65, metalness: 0.12 });
  const bootMat = new THREE.MeshStandardMaterial({ color: '#1b1a18', roughness: 0.78 });
  const metalMat = new THREE.MeshStandardMaterial({ color: '#222629', roughness: 0.35, metalness: 0.85 });
  const woodMat = new THREE.MeshStandardMaterial({ color: '#6b3818', roughness: 0.74 });

  const add = (w: number, h: number, d: number, x: number, y: number, z: number, mat: THREE.Material) => {
    const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat);
    m.position.set(x, y, z);
    m.castShadow = true;
    m.receiveShadow = true;
    group.add(m);
  };

  // Piernas, botas, torso, chaleco y cabeza bloque
  add(0.22, 0.56, 0.22, -0.12, 0.46, 0, uniMat);
  add(0.23, 0.18, 0.27, -0.12, 0.09, 0.03, bootMat);
  add(0.22, 0.56, 0.22, 0.12, 0.46, 0, uniMat);
  add(0.23, 0.18, 0.27, 0.12, 0.09, 0.03, bootMat);
  add(0.50, 0.62, 0.26, 0, 1.05, 0, uniMat);
  add(0.54, 0.44, 0.32, 0, 1.08, 0, vestMat);
  add(0.42, 0.42, 0.42, 0, 1.57, 0, skinMat);
  add(0.48, 0.22, 0.48, 0, 1.72, 0, helmMat);
  add(0.40, 0.12, 0.08, 0, 1.60, 0.22, metalMat);

  // Brazos y fusil 7.62 simplificado en bloque apuntando hacia +Z
  add(0.20, 0.50, 0.20, -0.36, 1.11, 0, uniMat);
  add(0.20, 0.20, 0.48, 0.36, 1.18, 0.18, uniMat);
  add(0.06, 0.09, 0.32, 0.36, 1.17, 0.46, metalMat);
  add(0.05, 0.08, 0.24, 0.36, 1.15, 0.22, woodMat);
  add(0.04, 0.04, 0.36, 0.36, 1.18, 0.72, metalMat);
  add(0.04, 0.20, 0.08, 0.36, 1.02, 0.56, woodMat);

  return group;
}

/** Construye un pino estilizado orgánico destructible (no un cubo). */
function buildStyledPine(seed: number): THREE.Group {
  const group = new THREE.Group();
  const s = 0.88 + (seed % 4) * 0.09;
  const barkMat = new THREE.MeshStandardMaterial({ color: '#4d3522', roughness: 0.94 });
  const leafDark = new THREE.MeshStandardMaterial({ color: '#1c4221', roughness: 0.88 });
  const leafMid = new THREE.MeshStandardMaterial({ color: '#28592b', roughness: 0.85 });
  const leafTip = new THREE.MeshStandardMaterial({ color: '#346e31', roughness: 0.82 });

  const trunk = new THREE.Mesh(new THREE.CylinderGeometry(0.11 * s, 0.38 * s, 4.9 * s, 9), barkMat);
  trunk.position.y = 2.45 * s;
  trunk.castShadow = true;
  trunk.receiveShadow = true;
  group.add(trunk);

  const tiers: Array<[number, number, number, THREE.Material]> = [
    [1.95, 2.25, 2.85, leafDark],
    [1.48, 2.05, 4.15, leafMid],
    [0.98, 1.85, 5.45, leafMid],
    [0.54, 1.35, 6.55, leafTip],
  ];
  tiers.forEach(([r, h, y, mat], i) => {
    const cone = new THREE.Mesh(new THREE.ConeGeometry(r * s, h * s, 8), mat);
    cone.position.y = y * s;
    cone.rotation.y = i * 0.42 + seed * 0.3;
    cone.castShadow = true;
    cone.receiveShadow = true;
    group.add(cone);
  });

  return group;
}

export function ForestArena3D() {
  const mountRef = useRef<HTMLDivElement | null>(null);
  const propsStateRef = useRef<DestructibleState[]>(createDestructibleForestState());
  const actionsRef = useRef<{
    setCam: (preset: ForestCam) => void;
    burstFire: () => void;
    resetMap: () => void;
  }>({
    setCam: () => {},
    burstFire: () => {},
    resetMap: () => {},
  });

  const [summary, setSummary] = useState(() => summarizeDestruction(propsStateRef.current));
  const [lastHit, setLastHit] = useState<string>('Toca un pino o muro de la cabaña para probar la destrucción');
  const [activeCam, setActiveCam] = useState<ForestCam>('aerea');
  const [dockOpen, setDockOpen] = useState(true);
  const [webglError, setWebglError] = useState(false);

  useEffect(() => {
    const container = mountRef.current;
    if (!container) return;

    const isSoftwareGl = detectSoftwareGl();
    const width = Math.max(container.clientWidth, 320);
    const height = Math.max(container.clientHeight, 360);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color('#27332b');
    scene.fog = new THREE.Fog('#27332b', 36, 95);

    const camera = new THREE.PerspectiveCamera(44, width / height, 0.2, 160);
    camera.position.set(24, 18, 26);

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: !isSoftwareGl,
        powerPreference: 'high-performance',
      });
    } catch {
      setWebglError(true);
      return;
    }

    renderer.setSize(width, height);
    renderer.setPixelRatio(isSoftwareGl ? 1 : Math.min(window.devicePixelRatio, 2));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.12;
    renderer.shadowMap.enabled = !isSoftwareGl;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    const pmrem = new THREE.PMREMGenerator(renderer);
    const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    scene.environment = envTex;
    pmrem.dispose();

    const hemi = new THREE.HemisphereLight('#a8c9e0', '#33402a', 1.15);
    scene.add(hemi);

    const sun = new THREE.DirectionalLight('#ffe9c2', 2.3);
    sun.position.set(22, 30, 18);
    sun.castShadow = !isSoftwareGl;
    sun.shadow.mapSize.set(1024, 1024);
    sun.shadow.camera.left = -28;
    sun.shadow.camera.right = 28;
    sun.shadow.camera.top = 28;
    sun.shadow.camera.bottom = -28;
    sun.shadow.bias = -0.0005;
    sun.shadow.normalBias = 0.02;
    scene.add(sun);

    // Terreno extendido hacia la niebla del horizonte para evitar bordes flotantes
    const ground = new THREE.Mesh(
      new THREE.PlaneGeometry(180, 180),
      new THREE.MeshStandardMaterial({ color: '#395229', roughness: 0.96 }),
    );
    ground.rotation.x = -Math.PI / 2;
    ground.receiveShadow = true;
    scene.add(ground);

    const pathMat = new THREE.MeshStandardMaterial({ color: '#614a30', roughness: 0.95, polygonOffset: true, polygonOffsetFactor: -1 });
    const pathNS = new THREE.Mesh(new THREE.PlaneGeometry(4.2, 58), pathMat);
    pathNS.rotation.x = -Math.PI / 2;
    pathNS.position.y = 0.03;
    scene.add(pathNS);

    const pathEO = new THREE.Mesh(new THREE.PlaneGeometry(52, 3.6), pathMat);
    pathEO.rotation.x = -Math.PI / 2;
    pathEO.position.y = 0.035;
    scene.add(pathEO);

    // Cimiento fijo y vigas de esquina de la cabaña central
    const baseMesh = new THREE.Mesh(
      new THREE.BoxGeometry(6.6, 0.36, 5.4),
      new THREE.MeshStandardMaterial({ color: '#696b67', roughness: 0.92 }),
    );
    baseMesh.position.set(0, 0.18, 0);
    baseMesh.receiveShadow = true;
    scene.add(baseMesh);

    const beamMat = new THREE.MeshStandardMaterial({ color: '#472c18', roughness: 0.88 });
    [[-3.0, -2.4], [3.0, -2.4], [-3.0, 2.4], [3.0, 2.4]].forEach(([bx, bz]) => {
      const post = new THREE.Mesh(new THREE.BoxGeometry(0.36, 2.9, 0.36), beamMat);
      post.position.set(bx, 1.75, bz);
      post.castShadow = true;
      scene.add(post);
    });
    const ridge = new THREE.Mesh(new THREE.BoxGeometry(7.1, 0.28, 0.32), beamMat);
    ridge.position.set(0, 4.46, 0);
    ridge.castShadow = true;
    scene.add(ridge);

    // Rocas de cobertura
    const rockMat = new THREE.MeshStandardMaterial({ color: '#6d706c', roughness: 0.9 });
    [[-7.5, -5.5, 1.3], [7.8, 5.2, 1.45]].forEach(([x, z, r]) => {
      const rock = new THREE.Mesh(new THREE.IcosahedronGeometry(r, 1), rockMat);
      rock.scale.set(1.2, 0.65, 0.95);
      rock.position.set(x, 0.42, z);
      rock.castShadow = true;
      rock.receiveShadow = true;
      scene.add(rock);
    });

    // Bosque lejano perimetral (InstancedMesh para alto rendimiento)
    const farCount = 36;
    const farTrunks = new THREE.InstancedMesh(
      new THREE.CylinderGeometry(0.18, 0.44, 5.8, 6),
      new THREE.MeshStandardMaterial({ color: '#3b291a', roughness: 0.94 }),
      farCount,
    );
    const farCrowns = new THREE.InstancedMesh(
      new THREE.ConeGeometry(2.4, 6.2, 7),
      new THREE.MeshStandardMaterial({ color: '#1b381e', roughness: 0.9 }),
      farCount,
    );
    const dummy = new THREE.Object3D();
    for (let i = 0; i < farCount; i += 1) {
      const angle = (i / farCount) * Math.PI * 2;
      const dist = 29 + (i % 4) * 5.2;
      const x = Math.cos(angle) * dist;
      const z = Math.sin(angle) * dist;
      const s = 0.85 + (i % 3) * 0.25;
      dummy.position.set(x, 2.9 * s, z);
      dummy.scale.setScalar(s);
      dummy.rotation.y = i;
      dummy.updateMatrix();
      farTrunks.setMatrixAt(i, dummy.matrix);
      dummy.position.set(x, 5.4 * s, z);
      dummy.updateMatrix();
      farCrowns.setMatrixAt(i, dummy.matrix);
    }
    farTrunks.computeBoundingSphere();
    farCrowns.computeBoundingSphere();
    scene.add(farTrunks, farCrowns);

    // 5 soldados Alpha vs 5 soldados Bravo
    const spawns = createForest5v5Spawns();
    spawns.forEach((sp) => {
      const soldier = buildBlockySoldier(sp.team);
      soldier.position.set(sp.x, 0, sp.z);
      soldier.rotation.y = sp.yaw;
      scene.add(soldier);
    });

    // Objetos destructibles interactivos
    const propObjects = new Map<string, THREE.Object3D>();
    const clickableMeshes: THREE.Object3D[] = [];
    const wallMat = new THREE.MeshStandardMaterial({ color: '#7d5630', roughness: 0.84 });
    const roofMat = new THREE.MeshStandardMaterial({ color: '#424852', roughness: 0.78, metalness: 0.12 });
    const sandMat = new THREE.MeshStandardMaterial({ color: '#a38d62', roughness: 0.95 });

    const spawnDestructibles = () => {
      propObjects.forEach((obj) => scene.remove(obj));
      propObjects.clear();
      clickableMeshes.length = 0;

      propsStateRef.current.forEach((st, idx) => {
        let obj: THREE.Object3D;
        if (st.kind === 'pino') {
          obj = buildStyledPine(idx + 1);
          obj.position.set(st.x, 0, st.z);
        } else if (st.kind === 'muro') {
          const isSide = st.id.includes('oeste') || st.id.includes('este');
          const geo = isSide ? new THREE.BoxGeometry(0.28, 2.75, 4.7) : new THREE.BoxGeometry(2.0, 2.75, 0.28);
          obj = new THREE.Mesh(geo, wallMat.clone());
          obj.position.set(st.x, st.y, st.z);
          obj.castShadow = true;
          obj.receiveShadow = true;
        } else if (st.kind === 'techo') {
          const mesh = new THREE.Mesh(new THREE.BoxGeometry(7.0, 0.24, 3.25), roofMat.clone());
          mesh.position.set(st.x, st.y, st.z);
          mesh.rotation.x = st.id.includes('sur') ? -0.48 : 0.48;
          mesh.castShadow = true;
          mesh.receiveShadow = true;
          obj = mesh;
        } else {
          obj = new THREE.Mesh(new THREE.BoxGeometry(3.8, 0.9, 0.72), sandMat.clone());
          obj.position.set(st.x, st.y, st.z);
          obj.castShadow = true;
          obj.receiveShadow = true;
        }

        obj.userData.propId = st.id;
        obj.traverse((child) => {
          child.userData.propId = st.id;
          if ((child as THREE.Mesh).isMesh) clickableMeshes.push(child);
        });
        obj.visible = !st.destroyed;
        propObjects.set(st.id, obj);
        scene.add(obj);
      });
    };

    spawnDestructibles();

    // Escombros balísticos
    const debrisList: DebrisItem[] = [];
    const debrisGeo = new THREE.BoxGeometry(0.32, 0.22, 0.36);

    const spawnDebris = (item: DestructibleState) => {
      const color = item.kind === 'pino' ? '#2c5c2e' : item.kind === 'techo' ? '#424852' : '#7d5630';
      const mat = new THREE.MeshStandardMaterial({ color, roughness: 0.9 });
      for (let i = 0; i < 6; i += 1) {
        const chunk = new THREE.Mesh(debrisGeo, mat);
        chunk.position.set(item.x, Math.max(item.y, 1.2), item.z);
        const a = (i / 6) * Math.PI * 2;
        debrisList.push({
          mesh: chunk,
          vel: new THREE.Vector3(Math.cos(a) * 4.2, 4.5 + Math.random() * 2.5, Math.sin(a) * 4.2),
          life: 1.8,
        });
        scene.add(chunk);
      }
    };

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = !isSoftwareGl;
    controls.dampingFactor = 0.08;
    controls.maxPolarAngle = Math.PI * 0.47;
    controls.minDistance = 8;
    controls.maxDistance = 58;

    let frameId = 0;
    let disposed = false;
    let posGoal: THREE.Vector3 | null = null;
    let targetGoal: THREE.Vector3 | null = null;
    let lastTime = performance.now();

    const afterDraw = (cb: () => void) => {
      const gl = renderer.getContext() as WebGL2RenderingContext;
      const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      gl.flush();
      const poll = () => {
        if (disposed) return;
        const st = sync && gl.getSyncParameter(sync, gl.SYNC_STATUS);
        if (st === gl.UNSIGNALED) {
          frameId = window.setTimeout(poll, 5);
        } else {
          if (sync) gl.deleteSync(sync);
          frameId = window.setTimeout(cb, 80);
        }
      };
      frameId = window.setTimeout(poll, 5);
    };

    const hitProp = (propId: string, damage: number) => {
      const res = applyDamageToProp(propsStateRef.current, propId, damage);
      propsStateRef.current = res.next;
      const item = res.next.find((p) => p.id === propId);
      if (!item) return;

      if (res.destroyedNow) {
        const obj = propObjects.get(propId);
        if (obj) obj.visible = false;
        spawnDebris(item);
        setLastHit(`Destruido: ${item.label}`);
      } else if (!item.destroyed) {
        setLastHit(`Impacto en ${item.label} (${Math.round(item.hp)}/${item.maxHp} PV)`);
      }
      setSummary(summarizeDestruction(res.next));
    };

    const setCam = (preset: ForestCam) => {
      setActiveCam(preset);
      if (preset === 'aerea') {
        posGoal = new THREE.Vector3(24, 18, 26);
        targetGoal = new THREE.Vector3(0, 1.2, 0);
      } else if (preset === 'cabana') {
        posGoal = new THREE.Vector3(9.5, 4.5, -10.5);
        targetGoal = new THREE.Vector3(0, 1.8, 0);
      } else if (preset === 'alpha') {
        posGoal = new THREE.Vector3(-4, 5.2, -25);
        targetGoal = new THREE.Vector3(0, 1.4, -2);
      } else {
        posGoal = new THREE.Vector3(4, 5.2, 25);
        targetGoal = new THREE.Vector3(0, 1.4, 2);
      }
    };

    actionsRef.current = {
      setCam,
      burstFire: () => {
        const alive = propsStateRef.current.filter((p) => !p.destroyed);
        if (alive.length === 0) {
          setLastHit('Todos los módulos fueron destruidos. Pulsa Reiniciar.');
          return;
        }
        const pick = alive[0];
        hitProp(pick.id, pick.maxHp);
      },
      resetMap: () => {
        propsStateRef.current = createDestructibleForestState();
        debrisList.forEach((d) => scene.remove(d.mesh));
        debrisList.length = 0;
        spawnDestructibles();
        setSummary(summarizeDestruction(propsStateRef.current));
        setLastHit('Mapa restaurado: cabaña y 12 pinos intactos');
      },
    };

    const raycaster = new THREE.Raycaster();
    const pointer = new THREE.Vector2();
    const onPointerDown = (e: PointerEvent) => {
      const rect = renderer.domElement.getBoundingClientRect();
      pointer.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;
      raycaster.setFromCamera(pointer, camera);
      const hits = raycaster.intersectObjects(clickableMeshes, false).filter((h) => {
        const root = propObjects.get(String(h.object.userData.propId));
        return root && root.visible;
      });
      if (hits.length > 0) {
        hitProp(String(hits[0].object.userData.propId), FUSIL_ASALTO_762.danoEstructura);
      }
    };
    renderer.domElement.addEventListener('pointerdown', onPointerDown);
    controls.addEventListener('start', () => {
      posGoal = null;
      targetGoal = null;
    });

    const tick = () => {
      if (disposed) return;
      const now = performance.now();
      const dt = Math.min((now - lastTime) / 1000, 0.05);
      lastTime = now;

      if (posGoal && targetGoal) {
        camera.position.lerp(posGoal, isSoftwareGl ? 1 : 0.14);
        controls.target.lerp(targetGoal, isSoftwareGl ? 1 : 0.14);
        if (camera.position.distanceTo(posGoal) < 0.08) {
          camera.position.copy(posGoal);
          controls.target.copy(targetGoal);
          posGoal = null;
          targetGoal = null;
        }
      }

      for (let i = debrisList.length - 1; i >= 0; i -= 1) {
        const d = debrisList[i];
        d.vel.y -= 11 * dt;
        d.mesh.position.addScaledVector(d.vel, dt);
        d.mesh.rotation.x += 4 * dt;
        d.mesh.rotation.y += 3 * dt;
        if (d.mesh.position.y < 0.12) {
          d.mesh.position.y = 0.12;
          d.vel.y *= -0.35;
          d.vel.x *= 0.72;
          d.vel.z *= 0.72;
        }
        d.life -= dt;
        if (d.life <= 0) {
          scene.remove(d.mesh);
          debrisList.splice(i, 1);
        }
      }

      controls.update();
      renderer.render(scene, camera);

      if (isSoftwareGl) afterDraw(tick);
      else frameId = requestAnimationFrame(tick);
    };
    tick();

    const onResize = () => {
      if (!container || disposed) return;
      const w = Math.max(container.clientWidth, 240);
      const h = Math.max(container.clientHeight, 300);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    window.addEventListener('resize', onResize);

    return () => {
      disposed = true;
      cancelAnimationFrame(frameId);
      clearTimeout(frameId);
      window.removeEventListener('resize', onResize);
      renderer.domElement.removeEventListener('pointerdown', onPointerDown);
      controls.dispose();
      envTex.dispose();
      debrisGeo.dispose();
      renderer.dispose();
    };
  }, []);

  if (webglError) {
    return (
      <div className="rounded-xl border border-[#2a332a] bg-[#1b211b] p-8 text-center text-sm text-[#cfd6c9]">
        No se pudo inicializar WebGL en este dispositivo. Revisa la pestaña Modelos para ver los renders PNG generados con Sculta.
      </div>
    );
  }

  const camOptions: Array<{ id: ForestCam; label: string }> = [
    { id: 'aerea', label: 'Aérea' },
    { id: 'cabana', label: 'Cabaña' },
    { id: 'alpha', label: 'Alpha (5)' },
    { id: 'bravo', label: 'Bravo (5)' },
  ];

  return (
    <div className="relative w-full h-[540px] md:h-[600px] rounded-xl overflow-hidden border border-[#2a332a] bg-[#1b211b]">
      <div ref={mountRef} className="w-full h-full cursor-crosshair" data-testid="forest-arena-canvas" />

      <div className="pointer-events-none absolute top-4 left-4 z-10 bg-[#121612]/90 border border-[#2c362c] rounded-lg px-3.5 py-2 text-xs text-[#e5eae0] space-y-0.5 max-w-[90%]">
        <div className="font-semibold">Bosque Táctico · 5 Alpha vs 5 Bravo</div>
        <div className="text-[#b8c1b2] font-mono-data">
          Intactos: {summary.intact}/{summary.total} · Pinos caídos: {summary.pinesDestroyed} · Módulos cabaña: {summary.cabinDestroyed}
        </div>
        <div className="text-[#d4b05c]">{lastHit}</div>
      </div>

      <div className="absolute bottom-3 left-1/2 -translate-x-1/2 z-10 flex flex-col items-center max-w-[95%]">
        <button
          type="button"
          onClick={() => setDockOpen((v) => !v)}
          className="flex items-center gap-1.5 px-3 py-1 rounded-t-md bg-[#121612] border border-b-0 border-[#2e382e] text-xs text-[#cbd2c6] hover:text-white whitespace-nowrap shrink-0"
          aria-expanded={dockOpen}
        >
          {dockOpen ? <ChevronDown className="w-3.5 h-3.5" /> : <ChevronUp className="w-3.5 h-3.5" />}
          {dockOpen ? 'Ocultar controles' : 'Mostrar controles'}
        </button>

        {dockOpen && (
          <div className="flex items-center gap-1.5 p-1.5 rounded-lg bg-[#121612] border border-[#2e382e] shadow-lg overflow-x-auto">
            {camOptions.map((cam) => (
              <button
                key={cam.id}
                type="button"
                onClick={() => actionsRef.current.setCam(cam.id)}
                className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 ${
                  activeCam === cam.id ? 'bg-[#c89b3c] text-[#141711]' : 'text-[#cfd6c9] hover:bg-[#232b23]'
                }`}
              >
                {cam.label}
              </button>
            ))}
            <button
              type="button"
              onClick={() => actionsRef.current.burstFire()}
              className="flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-md bg-[#2d382c] text-[#f0f3ec] hover:bg-[#3a4938] whitespace-nowrap shrink-0"
            >
              <Crosshair className="w-3.5 h-3.5" />
              Disparar objetivo
            </button>
            <button
              type="button"
              onClick={() => actionsRef.current.resetMap()}
              className="flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-md text-[#cfd6c9] hover:bg-[#232b23] whitespace-nowrap shrink-0"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              Reiniciar
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
