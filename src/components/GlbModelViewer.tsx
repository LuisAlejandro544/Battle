/**
 * Visor 3D interactivo para archivos .glb generados por Sculta v0.6.0.
 * Incluye iluminación de estudio (RoomEnvironment), detección automática de WebGL
 * por software (SwiftShader), renderizado bajo demanda y barra inferior plegable.
 */

import { useEffect, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { ChevronDown, ChevronUp, RotateCcw } from 'lucide-react';

type CameraPreset = 'iso' | 'front' | 'side' | 'top';

interface GlbModelViewerProps {
  glbUrl: string;
  label: string;
  fallbackImage?: string;
}

const detectSoftwareGl = (): boolean => {
  const probe = document.createElement('canvas').getContext('webgl2');
  if (!probe) return true;
  const ext = probe.getExtension('WEBGL_debug_renderer_info');
  const param = ext ? ext.UNMASKED_RENDERER_WEBGL : probe.RENDERER;
  const gpu = String(probe.getParameter(param));
  probe.getExtension('WEBGL_lose_context')?.loseContext();
  return /SwiftShader|llvmpipe|softpipe|Software|Basic Render/i.test(gpu);
};

export function GlbModelViewer({ glbUrl, label, fallbackImage }: GlbModelViewerProps) {
  const mountRef = useRef<HTMLDivElement | null>(null);
  const presetRef = useRef<(preset: CameraPreset) => void>(() => {});
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [dockOpen, setDockOpen] = useState(true);
  const [activePreset, setActivePreset] = useState<CameraPreset>('iso');

  useEffect(() => {
    const container = mountRef.current;
    if (!container) return;

    const isSoftwareGl = detectSoftwareGl();
    const width = Math.max(container.clientWidth, 320);
    const height = Math.max(container.clientHeight, 320);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color('#181d18');
    scene.fog = new THREE.Fog('#181d18', 14, 34);

    const camera = new THREE.PerspectiveCamera(38, width / height, 0.05, 80);
    camera.position.set(2.2, 1.5, 2.4);

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: !isSoftwareGl,
        powerPreference: 'high-performance',
      });
    } catch {
      setStatus('error');
      return;
    }

    renderer.setSize(width, height);
    renderer.setPixelRatio(isSoftwareGl ? 1 : Math.min(window.devicePixelRatio, 2));
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.15;
    renderer.shadowMap.enabled = !isSoftwareGl;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    const pmrem = new THREE.PMREMGenerator(renderer);
    const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    scene.environment = envTex;
    pmrem.dispose();

    // Iluminación de tres puntos cálida/fría para resaltar metales y madera
    const hemi = new THREE.HemisphereLight('#bfd4e6', '#2a3026', 1.1);
    scene.add(hemi);

    const key = new THREE.DirectionalLight('#fff1d6', 2.4);
    key.position.set(4.5, 6.0, 4.0);
    key.castShadow = !isSoftwareGl;
    key.shadow.bias = -0.0005;
    key.shadow.normalBias = 0.02;
    scene.add(key);

    const rim = new THREE.DirectionalLight('#9ec5e8', 1.1);
    rim.position.set(-4.0, 2.5, -4.0);
    scene.add(rim);

    // Pedestal sutil con sombra de contacto para que el modelo no flote
    const floorGeo = new THREE.CircleGeometry(14, 48);
    const floorMat = new THREE.MeshStandardMaterial({
      color: '#171c17',
      roughness: 0.96,
      metalness: 0.02,
    });
    const floor = new THREE.Mesh(floorGeo, floorMat);
    floor.rotation.x = -Math.PI / 2;
    floor.receiveShadow = true;
    scene.add(floor);

    const grid = new THREE.GridHelper(8, 16, '#2f382f', '#212821');
    grid.position.y = 0.004;
    scene.add(grid);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = !isSoftwareGl;
    controls.dampingFactor = 0.08;
    controls.minDistance = 0.6;
    controls.maxDistance = 12;
    controls.maxPolarAngle = Math.PI * 0.49;

    let frameId = 0;
    let renderBusy = false;
    let renderDirty = false;
    let disposed = false;
    let modelRoot: THREE.Object3D | null = null;
    let targetGoal: THREE.Vector3 | null = null;
    let posGoal: THREE.Vector3 | null = null;
    let modelRadius = 1.6;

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

    const requestRender = () => {
      if (disposed) return;
      if (renderBusy) {
        renderDirty = true;
        return;
      }
      renderBusy = true;
      frameId = requestAnimationFrame(() => {
        renderDirty = false;
        if (posGoal && targetGoal) {
          camera.position.lerp(posGoal, isSoftwareGl ? 1 : 0.16);
          controls.target.lerp(targetGoal, isSoftwareGl ? 1 : 0.16);
          if (camera.position.distanceTo(posGoal) < 0.02) {
            camera.position.copy(posGoal);
            controls.target.copy(targetGoal);
            posGoal = null;
            targetGoal = null;
          } else {
            renderDirty = true;
          }
        }
        controls.update();
        renderer.render(scene, camera);
        const done = () => {
          renderBusy = false;
          if (renderDirty && !disposed) requestRender();
        };
        if (isSoftwareGl) afterDraw(done);
        else done();
      });
    };

    const applyPreset = (preset: CameraPreset) => {
      const d = Math.max(modelRadius * 2.15, 1.35);
      const center = new THREE.Vector3(0, modelRadius * 0.24, 0);
      targetGoal = center;
      if (preset === 'front') posGoal = new THREE.Vector3(0, center.y + 0.15, d);
      else if (preset === 'side') posGoal = new THREE.Vector3(d, center.y + 0.15, 0);
      else if (preset === 'top') posGoal = new THREE.Vector3(0.01, d * 1.15, d * 0.25);
      else posGoal = new THREE.Vector3(d * 0.78, d * 0.48, d * 0.78);
      setActivePreset(preset);
      requestRender();
    };
    presetRef.current = applyPreset;

    controls.addEventListener('change', requestRender);
    controls.addEventListener('start', () => {
      posGoal = null;
      targetGoal = null;
    });

    const onContextLost = (e: Event) => {
      e.preventDefault();
      setStatus('error');
    };
    renderer.domElement.addEventListener('webglcontextlost', onContextLost);

    setStatus('loading');
    const loader = new GLTFLoader();
    loader.load(
      glbUrl,
      (gltf) => {
        if (disposed) return;
        const root = gltf.scene;
        const box = new THREE.Box3().setFromObject(root);
        const size = new THREE.Vector3();
        const center = new THREE.Vector3();
        box.getSize(size);
        box.getCenter(center);

        const maxDim = Math.max(size.x, size.y, size.z, 0.001);
        const scale = 2.4 / maxDim;
        root.scale.setScalar(scale);

        // Apoya la base del modelo exactamente sobre Y = 0
        root.position.set(-center.x * scale, -box.min.y * scale, -center.z * scale);
        root.traverse((obj) => {
          if ((obj as THREE.Mesh).isMesh) {
            const mesh = obj as THREE.Mesh;
            mesh.castShadow = !isSoftwareGl;
            mesh.receiveShadow = true;
          }
        });

        modelRoot = root;
        scene.add(root);
        const scaledBox = new THREE.Box3().setFromObject(root);
        const sphere = new THREE.Sphere();
        scaledBox.getBoundingSphere(sphere);
        modelRadius = Math.max(sphere.radius, 0.8);
        setStatus('ready');
        applyPreset('iso');
      },
      undefined,
      () => {
        if (!disposed) setStatus('error');
      },
    );

    const onResize = () => {
      if (!container || disposed) return;
      const w = Math.max(container.clientWidth, 240);
      const h = Math.max(container.clientHeight, 240);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
      requestRender();
    };
    window.addEventListener('resize', onResize);

    return () => {
      disposed = true;
      cancelAnimationFrame(frameId);
      clearTimeout(frameId);
      window.removeEventListener('resize', onResize);
      controls.dispose();
      renderer.domElement.removeEventListener('webglcontextlost', onContextLost);
      if (modelRoot) {
        modelRoot.traverse((obj) => {
          const m = obj as THREE.Mesh;
          if (m.isMesh) {
            m.geometry?.dispose();
            const mats = Array.isArray(m.material) ? m.material : [m.material];
            mats.forEach((mat) => mat?.dispose());
          }
        });
      }
      floorGeo.dispose();
      floorMat.dispose();
      envTex.dispose();
      renderer.dispose();
    };
  }, [glbUrl]);

  const cameraButtons: Array<{ id: CameraPreset; text: string }> = [
    { id: 'iso', text: 'Isométrica' },
    { id: 'front', text: 'Frontal' },
    { id: 'side', text: 'Lateral' },
    { id: 'top', text: 'Superior' },
  ];

  return (
    <div className="relative w-full h-[460px] md:h-[520px] rounded-xl overflow-hidden border border-[#2a332a] bg-[#181d18]">
      <div ref={mountRef} className="w-full h-full" aria-label={`Visor 3D de ${label}`} data-testid="glb-viewer-canvas" />

      <div className="pointer-events-none absolute top-4 left-4 z-10 bg-[#121612]/90 border border-[#2c362c] rounded-lg px-3 py-1.5 text-xs text-[#d6dcd1]">
        {label}
      </div>

      {status === 'loading' && (
        <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-[#181d18]/80 text-sm text-[#c8cfc3]">
          Cargando modelo 3D...
        </div>
      )}

      {status === 'error' && fallbackImage && (
        <div className="absolute inset-0 flex flex-col items-center justify-center bg-[#181d18] p-4 gap-2">
          <img src={fallbackImage} alt={label} referrerPolicy="no-referrer" className="max-h-72 object-contain rounded" />
          <span className="text-xs text-[#b5bdb0]">Vista renderizada por Sculta (WebGL no disponible).</span>
        </div>
      )}

      <div className="absolute bottom-3 left-1/2 -translate-x-1/2 z-10 flex flex-col items-center max-w-[94%]">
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
            {cameraButtons.map((btn) => (
              <button
                key={btn.id}
                type="button"
                onClick={() => presetRef.current(btn.id)}
                className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 ${
                  activePreset === btn.id
                    ? 'bg-[#c89b3c] text-[#141711]'
                    : 'text-[#cfd6c9] hover:bg-[#232b23]'
                }`}
              >
                {btn.text}
              </button>
            ))}
            <button
              type="button"
              onClick={() => presetRef.current('iso')}
              aria-label="Restablecer cámara"
              className="p-1.5 rounded-md text-[#cfd6c9] hover:bg-[#232b23] shrink-0"
            >
              <RotateCcw className="w-3.5 h-3.5" />
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
