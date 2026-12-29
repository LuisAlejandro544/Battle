//! Configuración e inicialización de Vulkan 1.1 obligatorio para Android 64 bits (arm64-v8a).
//! Este módulo evita cualquier fallback a OpenGL ES: el juego exige GPU compatible con Vulkan 1.1.

pub mod hud_builder;
pub mod vulkan_backend;

use ash::vk;

/// Parámetros del renderizador Vulkan 1.1 para dispositivos móviles.
#[derive(Debug, Clone)]
pub struct VulkanConfig {
    pub required_api_version: u32,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub target_fps: u32,
    pub quality_level: u32,
    pub max_frames_in_flight: usize,
}

impl VulkanConfig {
    /// Preset estricto para APK Android arm64-v8a con Vulkan 1.1 (`0x00401000`).
    pub fn mobile_strict_1_1(width: u32, height: u32) -> Self {
        Self {
            required_api_version: vk::API_VERSION_1_1,
            viewport_width: width.max(1),
            viewport_height: height.max(1),
            target_fps: 60,
            quality_level: 1,
            max_frames_in_flight: 2,
        }
    }
}

/// Estado resumido del contexto Vulkan 1.1 preparado para swapchain (`VK_KHR_android_surface`)
/// y render pass dual: geometría 3D (.glb) + overlay HUD táctil desde Lua 5.5.1.
#[derive(Debug)]
pub struct VulkanContext {
    pub config: VulkanConfig,
    pub api_version_major: u32,
    pub api_version_minor: u32,
    pub required_extensions: Vec<&'static str>,
}

impl VulkanContext {
    /// Valida requisitos mínimos de Vulkan 1.1 y prepara las extensiones Android requeridas.
    pub fn create_plan(config: VulkanConfig) -> Result<Self, String> {
        let major = vk::api_version_major(config.required_api_version);
        let minor = vk::api_version_minor(config.required_api_version);
        if major < 1 || (major == 1 && minor < 1) {
            return Err("Este motor exige Vulkan 1.1 o superior.".to_string());
        }

        Ok(Self {
            config,
            api_version_major: major,
            api_version_minor: minor,
            required_extensions: vec![
                "VK_KHR_surface",
                "VK_KHR_android_surface",
                "VK_KHR_swapchain",
            ],
        })
    }
}

/// Módulo reservado para exponer el re-export de los sub-módulos de render.
pub mod vulkan_core {
    pub use super::{VulkanConfig, VulkanContext};
}
