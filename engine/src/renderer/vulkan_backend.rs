//! Renderizador real Vulkan 1.1 (`ash 0.38`) para Android `arm64-v8a`.
//! Dibuja los modelos .glb (bosque, cabaña, pinos destructibles, soldados, fusil 7.62 y fogonazo)
//! y encima el HUD táctil en un único render pass con doble buffering y depth buffer.
//! Sin fallbacks a OpenGL ES ni simulaciones en Kotlin.

use ash::vk;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use std::ffi::CStr;

use crate::assets::{CpuMesh, Vertex3D};
use crate::renderer::hud_builder::Vertex2D;
use crate::renderer::VulkanConfig;

const MAX_FRAMES_IN_FLIGHT: usize = 2;
const MAX_HUD_VERTICES: usize = 12_288;

/// Identificadores de mallas residentes en VRAM de Vulkan 1.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeshId {
    Terrain,
    Cabin,
    PineIntact,
    PineDamaged,
    Soldier,
    Rifle762,
    FpsHands,
    MuzzleFlash762,
    BoxUnit,
    TracerUnit,
}

impl MeshId {
    pub const COUNT: usize = 10;
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Uniform Buffer global por frame (128 bytes, alineado std140).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct SceneUbo {
    pub view_proj: [[f32; 4]; 4],
    pub sun_dir_intensity: [f32; 4],
    pub camera_pos_time: [f32; 4],
    pub fog_color_gamma: [f32; 4],
    pub fog_params: [f32; 4],
}

/// Push constants por llamada de dibujo 3D (96 bytes <= 128 bytes mínimos de Vulkan 1.1).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct DrawPush {
    pub model: [[f32; 4]; 4],
    pub tint: [f32; 4],
    pub params: [f32; 4],
}

/// Comando de dibujo 3D encolado por el motor de juego para cada frame.
#[derive(Debug, Clone, Copy)]
pub struct SceneDrawCmd {
    pub mesh: MeshId,
    pub model: Mat4,
    pub tint: [f32; 4],
    pub emissive_boost: f32,
    pub damage_flash: f32,
    pub alpha_override: f32,
    pub is_viewmodel: bool,
}

struct GpuMesh {
    vbuf: vk::Buffer,
    vmem: vk::DeviceMemory,
    ibuf: vk::Buffer,
    imem: vk::DeviceMemory,
    index_count: u32,
}

struct FrameSync {
    cmd: vk::CommandBuffer,
    image_available: vk::Semaphore,
    render_finished: vk::Semaphore,
    in_flight: vk::Fence,
    ubo_buf: vk::Buffer,
    ubo_mem: vk::DeviceMemory,
    ubo_ptr: *mut u8,
    desc_set: vk::DescriptorSet,
    hud_vbuf: vk::Buffer,
    hud_vmem: vk::DeviceMemory,
    hud_ptr: *mut u8,
}

// Los punteros mapeados pertenecen exclusivamente al renderizador protegido por Mutex.
unsafe impl Send for FrameSync {}
unsafe impl Sync for FrameSync {}

/// Estado completo de Vulkan 1.1 activo sobre una `ANativeWindow` real.
pub struct VulkanBackend {
    _entry: ash::Entry,
    instance: ash::Instance,
    surface_loader: ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical_device: vk::PhysicalDevice,
    mem_props: vk::PhysicalDeviceMemoryProperties,
    device: ash::Device,
    graphics_queue: vk::Queue,
    queue_family: u32,
    swapchain_loader: ash::khr::swapchain::Device,
    swapchain: vk::SwapchainKHR,
    swapchain_format: vk::Format,
    extent: vk::Extent2D,
    swapchain_images: Vec<vk::Image>,
    swapchain_views: Vec<vk::ImageView>,
    depth_format: vk::Format,
    depth_image: vk::Image,
    depth_mem: vk::DeviceMemory,
    depth_view: vk::ImageView,
    render_pass: vk::RenderPass,
    framebuffers: Vec<vk::Framebuffer>,
    desc_set_layout: vk::DescriptorSetLayout,
    desc_pool: vk::DescriptorPool,
    pipeline_layout_3d: vk::PipelineLayout,
    pipeline_3d: vk::Pipeline,
    pipeline_layout_hud: vk::PipelineLayout,
    pipeline_hud: vk::Pipeline,
    cmd_pool: vk::CommandPool,
    frames: Vec<FrameSync>,
    meshes: [Option<GpuMesh>; MeshId::COUNT],
    current_frame: usize,
    pending_width: u32,
    pending_height: u32,
    swapchain_dirty: bool,
    pub device_name: String,
    pub api_version_label: String,
    pub is_srgb_swapchain: bool,
}

// Todos los handles de ash son u64/usize opacos y se sincronizan desde un único Mutex de render.
unsafe impl Send for VulkanBackend {}
unsafe impl Sync for VulkanBackend {}

pub struct VulkanShadersSpv<'a> {
    pub scene_vert: &'a [u8],
    pub scene_frag: &'a [u8],
    pub hud_vert: &'a [u8],
    pub hud_frag: &'a [u8],
}

impl VulkanBackend {
    /// Inicializa instancia Vulkan 1.1 estricta, superficie Android, swapchain,
    /// depth buffer, pipelines 3D + HUD y recursos de sincronización.
    #[cfg(feature = "android-apk")]
    pub fn new_android(
        native_window_ptr: *mut std::ffi::c_void,
        cfg: &VulkanConfig,
        shaders: VulkanShadersSpv<'_>,
        mesh_sources: &[(&MeshId, &CpuMesh)],
    ) -> Result<Self, String> {
        if native_window_ptr.is_null() {
            return Err("ANativeWindow nula al iniciar Vulkan 1.1.".to_string());
        }

        let entry = unsafe { ash::Entry::load() }
            .map_err(|e| format!("No se pudo cargar libvulkan.so: {e}"))?;

        let app_info = vk::ApplicationInfo::default()
            .application_name(c"Bosque Tactico 5vs5")
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(c"MotorBosque")
            .engine_version(vk::make_api_version(0, 0, 1, 0))
            .api_version(vk::API_VERSION_1_1);

        let ext_names = [
            ash::khr::surface::NAME.as_ptr(),
            ash::khr::android_surface::NAME.as_ptr(),
        ];
        let inst_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&ext_names);

        let instance = unsafe { entry.create_instance(&inst_info, None) }
            .map_err(|e| format!("Error creando VkInstance Vulkan 1.1: {e}"))?;

        let surface_loader = ash::khr::surface::Instance::new(&entry, &instance);
        let android_surface_loader = ash::khr::android_surface::Instance::new(&entry, &instance);
        let surf_info = vk::AndroidSurfaceCreateInfoKHR::default().window(native_window_ptr);
        let surface = unsafe { android_surface_loader.create_android_surface(&surf_info, None) }
            .map_err(|e| format!("Error creando VkSurfaceKHR Android: {e}"))?;

        Self::finish_init(
            entry,
            instance,
            surface_loader,
            surface,
            cfg,
            shaders,
            mesh_sources,
        )
    }

    fn finish_init(
        entry: ash::Entry,
        instance: ash::Instance,
        surface_loader: ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
        cfg: &VulkanConfig,
        shaders: VulkanShadersSpv<'_>,
        mesh_sources: &[(&MeshId, &CpuMesh)],
    ) -> Result<Self, String> {
        // Selección de GPU física con soporte Vulkan 1.1 y cola gráfica + present.
        let pdevs = unsafe { instance.enumerate_physical_devices() }
            .map_err(|e| format!("No se encontraron GPUs Vulkan: {e}"))?;

        let mut chosen: Option<(vk::PhysicalDevice, u32, String, u32)> = None;
        for pdev in pdevs {
            let props = unsafe { instance.get_physical_device_properties(pdev) };
            let major = vk::api_version_major(props.api_version);
            let minor = vk::api_version_minor(props.api_version);
            if major < 1 || (major == 1 && minor < 1) {
                continue;
            }
            let qfamilies = unsafe { instance.get_physical_device_queue_family_properties(pdev) };
            for (idx, qf) in qfamilies.iter().enumerate() {
                if !qf.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                    continue;
                }
                let present_ok = unsafe {
                    surface_loader
                        .get_physical_device_surface_support(pdev, idx as u32, surface)
                        .unwrap_or(false)
                };
                if present_ok {
                    let name = unsafe { CStr::from_ptr(props.device_name.as_ptr()) }
                        .to_string_lossy()
                        .into_owned();
                    chosen = Some((pdev, idx as u32, name, props.api_version));
                    break;
                }
            }
            if chosen.is_some() {
                break;
            }
        }

        let (physical_device, queue_family, device_name, api_ver) = chosen
            .ok_or_else(|| "La GPU no soporta Vulkan 1.1 con presentación Android.".to_string())?;

        let api_version_label = format!(
            "Vulkan {}.{}.{}",
            vk::api_version_major(api_ver),
            vk::api_version_minor(api_ver),
            vk::api_version_patch(api_ver)
        );
        let mem_props = unsafe { instance.get_physical_device_memory_properties(physical_device) };

        let q_priorities = [1.0f32];
        let q_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family)
            .queue_priorities(&q_priorities)];
        let dev_exts = [ash::khr::swapchain::NAME.as_ptr()];
        let dev_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&q_info)
            .enabled_extension_names(&dev_exts);

        let device = unsafe { instance.create_device(physical_device, &dev_info, None) }
            .map_err(|e| format!("Error creando VkDevice: {e}"))?;
        let graphics_queue = unsafe { device.get_device_queue(queue_family, 0) };
        let swapchain_loader = ash::khr::swapchain::Device::new(&instance, &device);

        let depth_format = pick_depth_format(&instance, physical_device)?;

        let (swapchain, swapchain_format, extent, swapchain_images, swapchain_views) =
            create_swapchain_bundle(
                &surface_loader,
                &swapchain_loader,
                physical_device,
                surface,
                &device,
                cfg.viewport_width,
                cfg.viewport_height,
                vk::SwapchainKHR::null(),
            )?;

        let is_srgb_swapchain = matches!(
            swapchain_format,
            vk::Format::B8G8R8A8_SRGB | vk::Format::R8G8B8A8_SRGB
        );

        let (depth_image, depth_mem, depth_view) =
            create_depth_resources(&device, &mem_props, extent, depth_format)?;

        let render_pass = create_render_pass(&device, swapchain_format, depth_format)?;
        let framebuffers = create_framebuffers(&device, render_pass, &swapchain_views, depth_view, extent)?;

        // Descriptor set layout (set 0, binding 0 = SceneUbo).
        let ubo_binding = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)];
        let dsl_info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&ubo_binding);
        let desc_set_layout = unsafe { device.create_descriptor_set_layout(&dsl_info, None) }
            .map_err(|e| format!("Error creando DescriptorSetLayout: {e}"))?;

        let pool_sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(MAX_FRAMES_IN_FLIGHT as u32)];
        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&pool_sizes)
            .max_sets(MAX_FRAMES_IN_FLIGHT as u32);
        let desc_pool = unsafe { device.create_descriptor_pool(&pool_info, None) }
            .map_err(|e| format!("Error creando DescriptorPool: {e}"))?;

        // Pipelines 3D y HUD 2D.
        let (pipeline_layout_3d, pipeline_3d) =
            create_scene_pipeline(&device, render_pass, desc_set_layout, shaders.scene_vert, shaders.scene_frag)?;
        let (pipeline_layout_hud, pipeline_hud) =
            create_hud_pipeline(&device, render_pass, shaders.hud_vert, shaders.hud_frag)?;

        // Command pool.
        let cp_info = vk::CommandPoolCreateInfo::default()
            .queue_family_index(queue_family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
        let cmd_pool = unsafe { device.create_command_pool(&cp_info, None) }
            .map_err(|e| format!("Error creando CommandPool: {e}"))?;

        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(cmd_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(MAX_FRAMES_IN_FLIGHT as u32);
        let cmd_bufs = unsafe { device.allocate_command_buffers(&alloc_info) }
            .map_err(|e| format!("Error asignando CommandBuffers: {e}"))?;

        let layouts = [desc_set_layout; MAX_FRAMES_IN_FLIGHT];
        let ds_alloc = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(desc_pool)
            .set_layouts(&layouts);
        let desc_sets = unsafe { device.allocate_descriptor_sets(&ds_alloc) }
            .map_err(|e| format!("Error asignando DescriptorSets: {e}"))?;

        let mut frames = Vec::with_capacity(MAX_FRAMES_IN_FLIGHT);
        let ubo_size = std::mem::size_of::<SceneUbo>() as vk::DeviceSize;
        let hud_buf_size = (MAX_HUD_VERTICES * std::mem::size_of::<Vertex2D>()) as vk::DeviceSize;

        for i in 0..MAX_FRAMES_IN_FLIGHT {
            let sem_info = vk::SemaphoreCreateInfo::default();
            let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
            let image_available = unsafe { device.create_semaphore(&sem_info, None) }
                .map_err(|e| format!("Error creando semáforo: {e}"))?;
            let render_finished = unsafe { device.create_semaphore(&sem_info, None) }
                .map_err(|e| format!("Error creando semáforo: {e}"))?;
            let in_flight = unsafe { device.create_fence(&fence_info, None) }
                .map_err(|e| format!("Error creando fence: {e}"))?;

            let (ubo_buf, ubo_mem) = create_buffer(
                &device,
                &mem_props,
                ubo_size,
                vk::BufferUsageFlags::UNIFORM_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            let ubo_ptr = unsafe { device.map_memory(ubo_mem, 0, ubo_size, vk::MemoryMapFlags::empty()) }
                .map_err(|e| format!("Error mapeando UBO: {e}"))? as *mut u8;

            let buf_info = [vk::DescriptorBufferInfo::default()
                .buffer(ubo_buf)
                .offset(0)
                .range(ubo_size)];
            let write_ds = [vk::WriteDescriptorSet::default()
                .dst_set(desc_sets[i])
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                .buffer_info(&buf_info)];
            unsafe { device.update_descriptor_sets(&write_ds, &[]) };

            let (hud_vbuf, hud_vmem) = create_buffer(
                &device,
                &mem_props,
                hud_buf_size,
                vk::BufferUsageFlags::VERTEX_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            let hud_ptr = unsafe { device.map_memory(hud_vmem, 0, hud_buf_size, vk::MemoryMapFlags::empty()) }
                .map_err(|e| format!("Error mapeando HUD buffer: {e}"))? as *mut u8;

            frames.push(FrameSync {
                cmd: cmd_bufs[i],
                image_available,
                render_finished,
                in_flight,
                ubo_buf,
                ubo_mem,
                ubo_ptr,
                desc_set: desc_sets[i],
                hud_vbuf,
                hud_vmem,
                hud_ptr,
            });
        }

        const NONE_MESH: Option<GpuMesh> = None;
        let mut meshes = [NONE_MESH; MeshId::COUNT];
        for (id, cpu) in mesh_sources {
            if !cpu.is_empty() {
                meshes[id.index()] = Some(upload_mesh(&device, &mem_props, cpu)?);
            }
        }

        Ok(Self {
            _entry: entry,
            instance,
            surface_loader,
            surface,
            physical_device,
            mem_props,
            device,
            graphics_queue,
            queue_family,
            swapchain_loader,
            swapchain,
            swapchain_format,
            extent,
            swapchain_images,
            swapchain_views,
            depth_format,
            depth_image,
            depth_mem,
            depth_view,
            render_pass,
            framebuffers,
            desc_set_layout,
            desc_pool,
            pipeline_layout_3d,
            pipeline_3d,
            pipeline_layout_hud,
            pipeline_hud,
            cmd_pool,
            frames,
            meshes,
            current_frame: 0,
            pending_width: extent.width,
            pending_height: extent.height,
            swapchain_dirty: false,
            device_name,
            api_version_label,
            is_srgb_swapchain,
        })
    }

    pub fn viewport_size(&self) -> (u32, u32) {
        (self.extent.width, self.extent.height)
    }

    pub fn mark_resize(&mut self, width: u32, height: u32) {
        self.pending_width = width.max(1);
        self.pending_height = height.max(1);
        self.swapchain_dirty = true;
    }

    fn recreate_swapchain(&mut self) -> Result<(), String> {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
        let old_swapchain = self.swapchain;
        let (new_sc, new_fmt, new_ext, new_imgs, new_views) = create_swapchain_bundle(
            &self.surface_loader,
            &self.swapchain_loader,
            self.physical_device,
            self.surface,
            &self.device,
            self.pending_width,
            self.pending_height,
            old_swapchain,
        )?;

        unsafe {
            for fb in self.framebuffers.drain(..) {
                self.device.destroy_framebuffer(fb, None);
            }
            self.device.destroy_image_view(self.depth_view, None);
            self.device.destroy_image(self.depth_image, None);
            self.device.free_memory(self.depth_mem, None);
            for iv in self.swapchain_views.drain(..) {
                self.device.destroy_image_view(iv, None);
            }
            self.swapchain_loader.destroy_swapchain(old_swapchain, None);
        }

        let (depth_image, depth_mem, depth_view) =
            create_depth_resources(&self.device, &self.mem_props, new_ext, self.depth_format)?;
        let framebuffers = create_framebuffers(
            &self.device,
            self.render_pass,
            &new_views,
            depth_view,
            new_ext,
        )?;

        self.swapchain = new_sc;
        self.swapchain_format = new_fmt;
        self.is_srgb_swapchain = matches!(
            new_fmt,
            vk::Format::B8G8R8A8_SRGB | vk::Format::R8G8B8A8_SRGB
        );
        self.extent = new_ext;
        self.swapchain_images = new_imgs;
        self.swapchain_views = new_views;
        self.depth_image = depth_image;
        self.depth_mem = depth_mem;
        self.depth_view = depth_view;
        self.framebuffers = framebuffers;
        self.swapchain_dirty = false;
        Ok(())
    }

    /// Dibuja un frame completo 3D + viewmodel + HUD táctil en Vulkan 1.1.
    pub fn render_frame(
        &mut self,
        ubo: &SceneUbo,
        world_draws: &[SceneDrawCmd],
        viewmodel_draws: &[SceneDrawCmd],
        hud_verts: &[Vertex2D],
    ) -> Result<(), String> {
        if self.swapchain_dirty {
            self.recreate_swapchain()?;
        }

        let frame_idx = self.current_frame;
        let frame = &self.frames[frame_idx];

        unsafe {
            self.device
                .wait_for_fences(&[frame.in_flight], true, u64::MAX)
                .map_err(|e| format!("Error esperando fence Vulkan: {e}"))?;
        }

        let acquire = unsafe {
            self.swapchain_loader
                .acquire_next_image(self.swapchain, u64::MAX, frame.image_available, vk::Fence::null())
        };
        let image_index = match acquire {
            Ok((idx, _suboptimal)) => idx,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.swapchain_dirty = true;
                return Ok(());
            }
            Err(e) => return Err(format!("Error acquire_next_image: {e}")),
        };

        unsafe {
            self.device
                .reset_fences(&[frame.in_flight])
                .map_err(|e| format!("Error reseteando fence: {e}"))?;
        }

        // Copia UBO global.
        let mut adjusted_ubo = *ubo;
        adjusted_ubo.fog_color_gamma[3] = if self.is_srgb_swapchain { 0.0 } else { 1.0 };
        unsafe {
            std::ptr::copy_nonoverlapping(
                bytemuck::bytes_of(&adjusted_ubo).as_ptr(),
                frame.ubo_ptr,
                std::mem::size_of::<SceneUbo>(),
            );
        }

        // Copia vértices HUD 2D.
        let hud_count = hud_verts.len().min(MAX_HUD_VERTICES);
        if hud_count > 0 {
            let byte_len = hud_count * std::mem::size_of::<Vertex2D>();
            unsafe {
                std::ptr::copy_nonoverlapping(
                    bytemuck::cast_slice(&hud_verts[..hud_count]).as_ptr(),
                    frame.hud_ptr,
                    byte_len,
                );
            }
        }

        let cmd = frame.cmd;
        unsafe {
            self.device
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())
                .map_err(|e| format!("Error reseteando command buffer: {e}"))?;
            self.device
                .begin_command_buffer(
                    cmd,
                    &vk::CommandBufferBeginInfo::default()
                        .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                )
                .map_err(|e| format!("Error iniciando command buffer: {e}"))?;

            // Cielo neblinoso luminoso de bosque (lineal).
            let sky = adjusted_ubo.fog_color_gamma;
            let clears = [
                vk::ClearValue {
                    color: vk::ClearColorValue {
                        float32: [sky[0], sky[1], sky[2], 1.0],
                    },
                },
                vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                },
            ];
            let rp_info = vk::RenderPassBeginInfo::default()
                .render_pass(self.render_pass)
                .framebuffer(self.framebuffers[image_index as usize])
                .render_area(vk::Rect2D::default().extent(self.extent))
                .clear_values(&clears);
            self.device
                .cmd_begin_render_pass(cmd, &rp_info, vk::SubpassContents::INLINE);

            let vp = vk::Viewport::default()
                .x(0.0)
                .y(0.0)
                .width(self.extent.width as f32)
                .height(self.extent.height as f32)
                .min_depth(0.0)
                .max_depth(1.0);
            let scissor = vk::Rect2D::default().extent(self.extent);
            self.device.cmd_set_viewport(cmd, 0, &[vp]);
            self.device.cmd_set_scissor(cmd, 0, &[scissor]);

            // Pasada 1: Geometría 3D del bosque, cabaña, pinos, soldados, escombros y trazadoras.
            self.device
                .cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline_3d);
            self.device.cmd_bind_descriptor_sets(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                self.pipeline_layout_3d,
                0,
                &[frame.desc_set],
                &[],
            );
            for dc in world_draws {
                self.record_draw_3d(cmd, dc);
            }

            // Pasada 2: Limpia solo depth para dibujar el fusil 7.62 en primera persona sin clipping.
            if !viewmodel_draws.is_empty() {
                let clear_att = [vk::ClearAttachment::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .clear_value(vk::ClearValue {
                        depth_stencil: vk::ClearDepthStencilValue {
                            depth: 1.0,
                            stencil: 0,
                        },
                    })];
                let clear_rect = [vk::ClearRect::default()
                    .rect(vk::Rect2D::default().extent(self.extent))
                    .base_array_layer(0)
                    .layer_count(1)];
                self.device.cmd_clear_attachments(cmd, &clear_att, &clear_rect);
                for dc in viewmodel_draws {
                    self.record_draw_3d(cmd, dc);
                }
            }

            // Pasada 3: HUD táctil 2D leído desde lua/ui/hud_combate.lua.
            if hud_count > 0 {
                self.device
                    .cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline_hud);
                self.device
                    .cmd_bind_vertex_buffers(cmd, 0, &[frame.hud_vbuf], &[0]);
                self.device.cmd_draw(cmd, hud_count as u32, 1, 0, 0);
            }

            self.device.cmd_end_render_pass(cmd);
            self.device
                .end_command_buffer(cmd)
                .map_err(|e| format!("Error cerrando command buffer: {e}"))?;
        }

        let wait_sems = [frame.image_available];
        let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let cmd_bufs = [cmd];
        let sig_sems = [frame.render_finished];
        let submit_info = [vk::SubmitInfo::default()
            .wait_semaphores(&wait_sems)
            .wait_dst_stage_mask(&wait_stages)
            .command_buffers(&cmd_bufs)
            .signal_semaphores(&sig_sems)];

        unsafe {
            self.device
                .queue_submit(self.graphics_queue, &submit_info, frame.in_flight)
                .map_err(|e| format!("Error queue_submit Vulkan: {e}"))?;
        }

        let swapchains = [self.swapchain];
        let indices = [image_index];
        let present_info = vk::PresentInfoKHR::default()
            .wait_semaphores(&sig_sems)
            .swapchains(&swapchains)
            .image_indices(&indices);

        let present_res = unsafe {
            self.swapchain_loader
                .queue_present(self.graphics_queue, &present_info)
        };
        match present_res {
            Ok(false) => {}
            Ok(true) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.swapchain_dirty = true;
            }
            Err(e) => return Err(format!("Error queue_present Vulkan: {e}")),
        }

        self.current_frame = (self.current_frame + 1) % MAX_FRAMES_IN_FLIGHT;
        Ok(())
    }

    unsafe fn record_draw_3d(&self, cmd: vk::CommandBuffer, dc: &SceneDrawCmd) {
        let Some(gpu) = self.meshes[dc.mesh.index()].as_ref() else {
            return;
        };
        let push = DrawPush {
            model: dc.model.to_cols_array_2d(),
            tint: dc.tint,
            params: [
                dc.emissive_boost,
                dc.damage_flash,
                dc.alpha_override,
                if dc.is_viewmodel { 1.0 } else { 0.0 },
            ],
        };
        unsafe {
            self.device.cmd_push_constants(
                cmd,
                self.pipeline_layout_3d,
                vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                0,
                bytemuck::bytes_of(&push),
            );
            self.device.cmd_bind_vertex_buffers(cmd, 0, &[gpu.vbuf], &[0]);
            self.device
                .cmd_bind_index_buffer(cmd, gpu.ibuf, 0, vk::IndexType::UINT32);
            self.device.cmd_draw_indexed(cmd, gpu.index_count, 1, 0, 0, 0);
        }
    }

    pub fn idle_wait(&self) {
        unsafe {
            let _ = self.device.device_wait_idle();
        }
    }

    pub fn queue_family_index(&self) -> u32 {
        self.queue_family
    }

    pub fn swapchain_image_count(&self) -> usize {
        self.swapchain_images.len()
    }
}

impl Drop for VulkanBackend {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            for m in self.meshes.iter_mut() {
                if let Some(g) = m.take() {
                    self.device.destroy_buffer(g.vbuf, None);
                    self.device.free_memory(g.vmem, None);
                    self.device.destroy_buffer(g.ibuf, None);
                    self.device.free_memory(g.imem, None);
                }
            }
            for f in self.frames.drain(..) {
                self.device.unmap_memory(f.ubo_mem);
                self.device.destroy_buffer(f.ubo_buf, None);
                self.device.free_memory(f.ubo_mem, None);
                self.device.unmap_memory(f.hud_vmem);
                self.device.destroy_buffer(f.hud_vbuf, None);
                self.device.free_memory(f.hud_vmem, None);
                self.device.destroy_semaphore(f.image_available, None);
                self.device.destroy_semaphore(f.render_finished, None);
                self.device.destroy_fence(f.in_flight, None);
            }
            self.device.destroy_command_pool(self.cmd_pool, None);
            self.device.destroy_pipeline(self.pipeline_3d, None);
            self.device.destroy_pipeline_layout(self.pipeline_layout_3d, None);
            self.device.destroy_pipeline(self.pipeline_hud, None);
            self.device.destroy_pipeline_layout(self.pipeline_layout_hud, None);
            self.device.destroy_descriptor_pool(self.desc_pool, None);
            self.device.destroy_descriptor_set_layout(self.desc_set_layout, None);
            for fb in self.framebuffers.drain(..) {
                self.device.destroy_framebuffer(fb, None);
            }
            self.device.destroy_render_pass(self.render_pass, None);
            self.device.destroy_image_view(self.depth_view, None);
            self.device.destroy_image(self.depth_image, None);
            self.device.free_memory(self.depth_mem, None);
            for iv in self.swapchain_views.drain(..) {
                self.device.destroy_image_view(iv, None);
            }
            self.swapchain_loader.destroy_swapchain(self.swapchain, None);
            self.device.destroy_device(None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

fn find_memory_type(
    props: &vk::PhysicalDeviceMemoryProperties,
    type_filter: u32,
    required: vk::MemoryPropertyFlags,
) -> Result<u32, String> {
    for i in 0..props.memory_type_count {
        let supported = (type_filter & (1 << i)) != 0;
        let has_flags = props.memory_types[i as usize]
            .property_flags
            .contains(required);
        if supported && has_flags {
            return Ok(i);
        }
    }
    Err("No se encontró un tipo de memoria Vulkan compatible.".to_string())
}

fn create_buffer(
    device: &ash::Device,
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    size: vk::DeviceSize,
    usage: vk::BufferUsageFlags,
    flags: vk::MemoryPropertyFlags,
) -> Result<(vk::Buffer, vk::DeviceMemory), String> {
    let info = vk::BufferCreateInfo::default()
        .size(size.max(16))
        .usage(usage)
        .sharing_mode(vk::SharingMode::EXCLUSIVE);
    let buffer = unsafe { device.create_buffer(&info, None) }
        .map_err(|e| format!("Error creando VkBuffer: {e}"))?;
    let reqs = unsafe { device.get_buffer_memory_requirements(buffer) };
    let mem_type = find_memory_type(mem_props, reqs.memory_type_bits, flags)?;
    let alloc = vk::MemoryAllocateInfo::default()
        .allocation_size(reqs.size)
        .memory_type_index(mem_type);
    let memory = unsafe { device.allocate_memory(&alloc, None) }
        .map_err(|e| format!("Error asignando memoria Vulkan: {e}"))?;
    unsafe { device.bind_buffer_memory(buffer, memory, 0) }
        .map_err(|e| format!("Error bind_buffer_memory: {e}"))?;
    Ok((buffer, memory))
}

fn upload_mesh(
    device: &ash::Device,
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    cpu: &CpuMesh,
) -> Result<GpuMesh, String> {
    let v_bytes: &[u8] = bytemuck::cast_slice(&cpu.vertices);
    let i_bytes: &[u8] = bytemuck::cast_slice(&cpu.indices);

    let (vbuf, vmem) = create_buffer(
        device,
        mem_props,
        v_bytes.len() as vk::DeviceSize,
        vk::BufferUsageFlags::VERTEX_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    unsafe {
        let ptr = device
            .map_memory(vmem, 0, v_bytes.len() as vk::DeviceSize, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Error mapeando vertex buffer: {e}"))? as *mut u8;
        std::ptr::copy_nonoverlapping(v_bytes.as_ptr(), ptr, v_bytes.len());
        device.unmap_memory(vmem);
    }

    let (ibuf, imem) = create_buffer(
        device,
        mem_props,
        i_bytes.len() as vk::DeviceSize,
        vk::BufferUsageFlags::INDEX_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    unsafe {
        let ptr = device
            .map_memory(imem, 0, i_bytes.len() as vk::DeviceSize, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("Error mapeando index buffer: {e}"))? as *mut u8;
        std::ptr::copy_nonoverlapping(i_bytes.as_ptr(), ptr, i_bytes.len());
        device.unmap_memory(imem);
    }

    Ok(GpuMesh {
        vbuf,
        vmem,
        ibuf,
        imem,
        index_count: cpu.indices.len() as u32,
    })
}

fn pick_depth_format(
    instance: &ash::Instance,
    pdev: vk::PhysicalDevice,
) -> Result<vk::Format, String> {
    let candidates = [
        vk::Format::D32_SFLOAT,
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D16_UNORM,
    ];
    for fmt in candidates {
        let props = unsafe { instance.get_physical_device_format_properties(pdev, fmt) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return Ok(fmt);
        }
    }
    Err("No hay formato de depth buffer compatible.".to_string())
}

fn create_swapchain_bundle(
    surface_loader: &ash::khr::surface::Instance,
    swapchain_loader: &ash::khr::swapchain::Device,
    pdev: vk::PhysicalDevice,
    surface: vk::SurfaceKHR,
    device: &ash::Device,
    req_w: u32,
    req_h: u32,
    old_swapchain: vk::SwapchainKHR,
) -> Result<(vk::SwapchainKHR, vk::Format, vk::Extent2D, Vec<vk::Image>, Vec<vk::ImageView>), String> {
    let caps = unsafe { surface_loader.get_physical_device_surface_capabilities(pdev, surface) }
        .map_err(|e| format!("Error leyendo surface capabilities: {e}"))?;
    let formats = unsafe { surface_loader.get_physical_device_surface_formats(pdev, surface) }
        .map_err(|e| format!("Error leyendo surface formats: {e}"))?;
    if formats.is_empty() {
        return Err("La superficie Android no expone formatos Vulkan.".to_string());
    }

    let chosen_fmt = formats
        .iter()
        .copied()
        .find(|f| f.format == vk::Format::R8G8B8A8_UNORM || f.format == vk::Format::B8G8R8A8_UNORM)
        .unwrap_or(formats[0]);

    let extent = if caps.current_extent.width != u32::MAX && caps.current_extent.width > 0 {
        caps.current_extent
    } else {
        vk::Extent2D {
            width: req_w.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: req_h.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    };

    let mut image_count = caps.min_image_count + 1;
    if caps.max_image_count > 0 && image_count > caps.max_image_count {
        image_count = caps.max_image_count;
    }

    let composite_alpha = if caps
        .supported_composite_alpha
        .contains(vk::CompositeAlphaFlagsKHR::OPAQUE)
    {
        vk::CompositeAlphaFlagsKHR::OPAQUE
    } else if caps
        .supported_composite_alpha
        .contains(vk::CompositeAlphaFlagsKHR::INHERIT)
    {
        vk::CompositeAlphaFlagsKHR::INHERIT
    } else {
        vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED
    };

    let pre_transform = if caps
        .supported_transforms
        .contains(vk::SurfaceTransformFlagsKHR::IDENTITY)
    {
        vk::SurfaceTransformFlagsKHR::IDENTITY
    } else {
        caps.current_transform
    };

    let sc_info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(image_count)
        .image_format(chosen_fmt.format)
        .image_color_space(chosen_fmt.color_space)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(pre_transform)
        .composite_alpha(composite_alpha)
        .present_mode(vk::PresentModeKHR::FIFO)
        .clipped(true)
        .old_swapchain(old_swapchain);

    let swapchain = unsafe { swapchain_loader.create_swapchain(&sc_info, None) }
        .map_err(|e| format!("Error creando Swapchain Vulkan: {e}"))?;
    let images = unsafe { swapchain_loader.get_swapchain_images(swapchain) }
        .map_err(|e| format!("Error leyendo imágenes de Swapchain: {e}"))?;

    let mut views = Vec::with_capacity(images.len());
    for img in &images {
        let iv_info = vk::ImageViewCreateInfo::default()
            .image(*img)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(chosen_fmt.format)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            );
        let iv = unsafe { device.create_image_view(&iv_info, None) }
            .map_err(|e| format!("Error creando ImageView: {e}"))?;
        views.push(iv);
    }

    Ok((swapchain, chosen_fmt.format, extent, images, views))
}

fn create_depth_resources(
    device: &ash::Device,
    mem_props: &vk::PhysicalDeviceMemoryProperties,
    extent: vk::Extent2D,
    format: vk::Format,
) -> Result<(vk::Image, vk::DeviceMemory, vk::ImageView), String> {
    let img_info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .extent(vk::Extent3D {
            width: extent.width,
            height: extent.height,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .format(format)
        .tiling(vk::ImageTiling::OPTIMAL)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
        .samples(vk::SampleCountFlags::TYPE_1)
        .sharing_mode(vk::SharingMode::EXCLUSIVE);
    let image = unsafe { device.create_image(&img_info, None) }
        .map_err(|e| format!("Error creando imagen depth: {e}"))?;
    let reqs = unsafe { device.get_image_memory_requirements(image) };
    let mem_type = find_memory_type(
        mem_props,
        reqs.memory_type_bits,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;
    let alloc = vk::MemoryAllocateInfo::default()
        .allocation_size(reqs.size)
        .memory_type_index(mem_type);
    let mem = unsafe { device.allocate_memory(&alloc, None) }
        .map_err(|e| format!("Error memoria depth: {e}"))?;
    unsafe { device.bind_image_memory(image, mem, 0) }
        .map_err(|e| format!("Error bind depth: {e}"))?;

    let iv_info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(format)
        .subresource_range(
            vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::DEPTH)
                .base_mip_level(0)
                .level_count(1)
                .base_array_layer(0)
                .layer_count(1),
        );
    let view = unsafe { device.create_image_view(&iv_info, None) }
        .map_err(|e| format!("Error ImageView depth: {e}"))?;

    Ok((image, mem, view))
}

fn create_render_pass(
    device: &ash::Device,
    color_fmt: vk::Format,
    depth_fmt: vk::Format,
) -> Result<vk::RenderPass, String> {
    let attachments = [
        vk::AttachmentDescription::default()
            .format(color_fmt)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR),
        vk::AttachmentDescription::default()
            .format(depth_fmt)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
    ];

    let color_ref = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let depth_ref = vk::AttachmentReference::default()
        .attachment(1)
        .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

    let subpass = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_ref)
        .depth_stencil_attachment(&depth_ref)];

    let deps = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .dst_subpass(0)
        .src_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_stage_mask(
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
        )
        .dst_access_mask(
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        )];

    let rp_info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpass)
        .dependencies(&deps);
    unsafe { device.create_render_pass(&rp_info, None) }
        .map_err(|e| format!("Error creando RenderPass: {e}"))
}

fn create_framebuffers(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    color_views: &[vk::ImageView],
    depth_view: vk::ImageView,
    extent: vk::Extent2D,
) -> Result<Vec<vk::Framebuffer>, String> {
    let mut fbs = Vec::with_capacity(color_views.len());
    for cv in color_views {
        let atts = [*cv, depth_view];
        let info = vk::FramebufferCreateInfo::default()
            .render_pass(render_pass)
            .attachments(&atts)
            .width(extent.width)
            .height(extent.height)
            .layers(1);
        let fb = unsafe { device.create_framebuffer(&info, None) }
            .map_err(|e| format!("Error creando Framebuffer: {e}"))?;
        fbs.push(fb);
    }
    Ok(fbs)
}

fn create_shader_module(device: &ash::Device, spv_bytes: &[u8]) -> Result<vk::ShaderModule, String> {
    if spv_bytes.is_empty() || spv_bytes.len() % 4 != 0 {
        return Err(format!("SPIR-V inválido ({} bytes).", spv_bytes.len()));
    }
    let words: Vec<u32> = spv_bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    let info = vk::ShaderModuleCreateInfo::default().code(&words);
    unsafe { device.create_shader_module(&info, None) }
        .map_err(|e| format!("Error creando ShaderModule: {e}"))
}

fn create_scene_pipeline(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    desc_set_layout: vk::DescriptorSetLayout,
    vert_spv: &[u8],
    frag_spv: &[u8],
) -> Result<(vk::PipelineLayout, vk::Pipeline), String> {
    let vert_mod = create_shader_module(device, vert_spv)?;
    let frag_mod = create_shader_module(device, frag_spv)?;

    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert_mod)
            .name(c"main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag_mod)
            .name(c"main"),
    ];

    let binding = [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(std::mem::size_of::<Vertex3D>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX)];
    let attrs = [
        vk::VertexInputAttributeDescription::default()
            .location(0)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(0),
        vk::VertexInputAttributeDescription::default()
            .location(1)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(12),
        vk::VertexInputAttributeDescription::default()
            .location(2)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(24),
        vk::VertexInputAttributeDescription::default()
            .location(3)
            .binding(0)
            .format(vk::Format::R32_SFLOAT)
            .offset(40),
    ];
    let vi = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attrs);

    let ia = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let vp = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rast = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let ms = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);

    let blend_att = [vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_att);

    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let ds = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let push_ranges = [vk::PushConstantRange::default()
        .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
        .offset(0)
        .size(std::mem::size_of::<DrawPush>() as u32)];
    let set_layouts = [desc_set_layout];
    let layout_info = vk::PipelineLayoutCreateInfo::default()
        .set_layouts(&set_layouts)
        .push_constant_ranges(&push_ranges);
    let layout = unsafe { device.create_pipeline_layout(&layout_info, None) }
        .map_err(|e| format!("Error PipelineLayout 3D: {e}"))?;

    let gp_info = [vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vi)
        .input_assembly_state(&ia)
        .viewport_state(&vp)
        .rasterization_state(&rast)
        .multisample_state(&ms)
        .depth_stencil_state(&depth)
        .color_blend_state(&cb)
        .dynamic_state(&ds)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0)];
    let res = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &gp_info, None) };

    unsafe {
        device.destroy_shader_module(vert_mod, None);
        device.destroy_shader_module(frag_mod, None);
    }

    let pipes = res.map_err(|(_, e)| format!("Error creando Pipeline 3D Vulkan: {e}"))?;
    Ok((layout, pipes[0]))
}

fn create_hud_pipeline(
    device: &ash::Device,
    render_pass: vk::RenderPass,
    vert_spv: &[u8],
    frag_spv: &[u8],
) -> Result<(vk::PipelineLayout, vk::Pipeline), String> {
    let vert_mod = create_shader_module(device, vert_spv)?;
    let frag_mod = create_shader_module(device, frag_spv)?;

    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert_mod)
            .name(c"main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag_mod)
            .name(c"main"),
    ];

    let binding = [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(std::mem::size_of::<Vertex2D>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX)];
    let attrs = [
        vk::VertexInputAttributeDescription::default()
            .location(0)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(0),
        vk::VertexInputAttributeDescription::default()
            .location(1)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(8),
    ];
    let vi = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attrs);

    let ia = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let vp = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let rast = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .line_width(1.0);
    let ms = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(false)
        .depth_write_enable(false);

    let blend_att = [vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_att);

    let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let ds = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

    let layout_info = vk::PipelineLayoutCreateInfo::default();
    let layout = unsafe { device.create_pipeline_layout(&layout_info, None) }
        .map_err(|e| format!("Error PipelineLayout HUD: {e}"))?;

    let gp_info = [vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vi)
        .input_assembly_state(&ia)
        .viewport_state(&vp)
        .rasterization_state(&rast)
        .multisample_state(&ms)
        .depth_stencil_state(&depth)
        .color_blend_state(&cb)
        .dynamic_state(&ds)
        .layout(layout)
        .render_pass(render_pass)
        .subpass(0)];
    let res = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &gp_info, None) };

    unsafe {
        device.destroy_shader_module(vert_mod, None);
        device.destroy_shader_module(frag_mod, None);
    }

    let pipes = res.map_err(|(_, e)| format!("Error creando Pipeline HUD Vulkan: {e}"))?;
    Ok((layout, pipes[0]))
}
