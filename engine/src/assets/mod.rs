//! Cargador de modelos .glb exportados por Sculta y Blender.
//! Mantiene la geometría lista para subirse a buffers de Vulkan 1.1.

use std::path::Path;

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
