//! Cargador de modelos .glb exportados por Sculta y Blender.
//! Extrae vértices, normales y colores lineales PBR directamente desde bytes en memoria
//! (compatible con AAssetManager en Android y archivos locales en pruebas) para subirlos a Vulkan 1.1.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::path::Path;

/// Vértice 3D empaquetado (48 bytes) consumido por `engine/shaders/escena.vert`.
/// Al incrustar `baseColorFactor` y `emissiveFactor`, cada modelo .glb puede
/// dibujarse en una sola llamada `vkCmdDrawIndexed` sin cambiar descriptor sets.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Vertex3D {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    pub emissive: f32,
    pub pad: f32,
}

/// Malla indexada lista para copiarse a un vertex/index buffer de Vulkan 1.1.
#[derive(Debug, Clone, Default)]
pub struct CpuMesh {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u32>,
}

impl CpuMesh {
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty() || self.indices.is_empty()
    }

    pub fn merge(&mut self, other: &CpuMesh) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }
}

#[derive(Debug, Clone)]
pub struct LoadedModelSummary {
    pub path: String,
    pub node_count: usize,
    pub mesh_count: usize,
}

/// Inspecciona un archivo .glb y valida que pueda parsearse antes de crear buffers Vulkan.
pub fn inspect_glb_file(path: &Path) -> Result<LoadedModelSummary, String> {
    let (doc, _, _) = gltf::import(path).map_err(|e| format!("Error leyendo GLB: {e}"))?;
    Ok(LoadedModelSummary {
        path: path.display().to_string(),
        node_count: doc.nodes().len(),
        mesh_count: doc.meshes().len(),
    })
}

/// Carga un .glb completo desde memoria aplicando toda la jerarquía de transformaciones.
pub fn load_glb_from_bytes(bytes: &[u8]) -> Result<CpuMesh, String> {
    load_glb_from_bytes_filtered(bytes, &[])
}

/// Carga un .glb omitiendo cualquier rama de nodos cuyo nombre empiece por alguno de los prefijos dados.
/// Se usa con `bosque_tactico_5v5.glb` para aprovechar su terreno/rocas/caminos/trincheras
/// y reemplazar sus pinos, cabaña y soldados estáticos por instancias vivas destructibles.
pub fn load_glb_from_bytes_filtered(
    bytes: &[u8],
    exclude_prefixes: &[&str],
) -> Result<CpuMesh, String> {
    let (doc, buffers, _) =
        gltf::import_slice(bytes).map_err(|e| format!("Error parseando GLB en memoria: {e}"))?;

    let mut out = CpuMesh::default();
    let scene = doc
        .default_scene()
        .or_else(|| doc.scenes().next())
        .ok_or_else(|| "El GLB no contiene escenas.".to_string())?;

    for node in scene.nodes() {
        walk_node(&node, Mat4::IDENTITY, &buffers, exclude_prefixes, &mut out);
    }

    Ok(out)
}

fn should_exclude(name: Option<&str>, exclude_prefixes: &[&str]) -> bool {
    let Some(n) = name else { return false };
    let lower = n.to_ascii_lowercase();
    exclude_prefixes
        .iter()
        .any(|prefix| lower.starts_with(&prefix.to_ascii_lowercase()))
}

fn walk_node(
    node: &gltf::Node<'_>,
    parent_xf: Mat4,
    buffers: &[gltf::buffer::Data],
    exclude_prefixes: &[&str],
    out: &mut CpuMesh,
) {
    if should_exclude(node.name(), exclude_prefixes) {
        return;
    }

    let local = Mat4::from_cols_array_2d(&node.transform().matrix());
    let world = parent_xf * local;

    if let Some(mesh) = node.mesh() {
        let normal_mat = world.inverse().transpose();
        for prim in mesh.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let reader = prim.reader(|b| Some(&buffers[b.index()]));
            let Some(positions_iter) = reader.read_positions() else {
                continue;
            };
            let positions: Vec<[f32; 3]> = positions_iter.collect();
            if positions.is_empty() {
                continue;
            }

            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|it| it.collect())
                .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);

            let prim_indices: Vec<u32> = reader
                .read_indices()
                .map(|it| it.into_u32().collect())
                .unwrap_or_else(|| (0..positions.len() as u32).collect());

            let mat = prim.material();
            let base_color = mat.pbr_metallic_roughness().base_color_factor();
            let emissive_rgb = mat.emissive_factor();
            let emissive_strength = emissive_rgb[0]
                .max(emissive_rgb[1])
                .max(emissive_rgb[2]);
            // Si el material es emisivo (fogonazo_762), potenciamos su brillo para el shader.
            let emissive = if emissive_strength > 0.02 {
                (1.5 + emissive_strength * 4.5).min(6.0)
            } else {
                0.0
            };

            let vertex_base = out.vertices.len() as u32;
            let has_real_normals = reader.read_normals().is_some();

            for i in 0..positions.len() {
                let p = world.transform_point3(Vec3::from(positions[i]));
                let raw_n = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
                let wn = normal_mat
                    .transform_vector3(Vec3::from(raw_n))
                    .normalize_or_zero();
                let n = if wn.length_squared() > 0.0001 {
                    wn
                } else {
                    Vec3::Y
                };

                out.vertices.push(Vertex3D {
                    pos: p.to_array(),
                    normal: n.to_array(),
                    color: base_color,
                    emissive,
                    pad: 0.0,
                });
            }

            if !has_real_normals {
                for tri in prim_indices.chunks_exact(3) {
                    let i0 = (vertex_base + tri[0]) as usize;
                    let i1 = (vertex_base + tri[1]) as usize;
                    let i2 = (vertex_base + tri[2]) as usize;
                    let p0 = Vec3::from(out.vertices[i0].pos);
                    let p1 = Vec3::from(out.vertices[i1].pos);
                    let p2 = Vec3::from(out.vertices[i2].pos);
                    let fnrm = (p1 - p0).cross(p2 - p0).normalize_or_zero();
                    let n = if fnrm.length_squared() > 0.0001 {
                        fnrm.to_array()
                    } else {
                        [0.0, 1.0, 0.0]
                    };
                    out.vertices[i0].normal = n;
                    out.vertices[i1].normal = n;
                    out.vertices[i2].normal = n;
                }
            }

            out.indices
                .extend(prim_indices.into_iter().map(|i| vertex_base + i));
        }
    }

    for child in node.children() {
        walk_node(&child, world, buffers, exclude_prefixes, out);
    }
}

/// Genera un prisma/cubo unitario centrado en origen para astillas, escombros y trazadoras 7.62.
pub fn build_box_mesh(half: Vec3, color: [f32; 4], emissive: f32) -> CpuMesh {
    let x = half.x;
    let y = half.y;
    let z = half.z;

    let faces: [([[f32; 3]; 4], [f32; 3]); 6] = [
        // +Z
        ([[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]], [0.0, 0.0, 1.0]),
        // -Z
        ([[x, -y, -z], [-x, -y, -z], [-x, y, -z], [x, y, -z]], [0.0, 0.0, -1.0]),
        // +X
        ([[x, -y, z], [x, -y, -z], [x, y, -z], [x, y, z]], [1.0, 0.0, 0.0]),
        // -X
        ([[-x, -y, -z], [-x, -y, z], [-x, y, z], [-x, y, -z]], [-1.0, 0.0, 0.0]),
        // +Y
        ([[-x, y, z], [x, y, z], [x, y, -z], [-x, y, -z]], [0.0, 1.0, 0.0]),
        // -Y
        ([[-x, -y, -z], [x, -y, -z], [x, -y, z], [-x, -y, z]], [0.0, -1.0, 0.0]),
    ];

    let mut mesh = CpuMesh::default();
    for (quad, normal) in faces {
        let base = mesh.vertices.len() as u32;
        for pos in quad {
            mesh.vertices.push(Vertex3D {
                pos,
                normal,
                color,
                emissive,
                pad: 0.0,
            });
        }
        mesh.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh
}
