//! Puente JNI real entre Kotlin (`com.bosquetactico.app.bridge.MotorNativo`)
//! y el motor Rust 1.101.0 + Vulkan 1.1 + Lua 5.5.1.
//! Lee shaders SPIR-V, modelos .glb y scripts Lua directamente desde `AAssetManager` del APK.

use std::ffi::CString;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use glam::Vec3;
use jni::objects::{GlobalRef, JObject};
use jni::sys::{jboolean, jfloat, jint, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;

use crate::assets::{build_box_mesh, load_glb_from_bytes, load_glb_from_bytes_filtered};
use crate::ecs::Team;
use crate::renderer::vulkan_backend::{MeshId, VulkanBackend, VulkanShadersSpv};
use crate::renderer::VulkanConfig;
use crate::EngineRuntime;

struct SharedState {
    runtime: Option<EngineRuntime>,
    asset_mgr_ptr: usize,
    _asset_mgr_ref: Option<GlobalRef>,
    native_window_ptr: usize,
    last_frame_at: Option<Instant>,
    last_error: String,
    vulkan_device_name: String,
    vulkan_api_label: String,
}

unsafe impl Send for SharedState {}
unsafe impl Sync for SharedState {}

fn shared() -> &'static Mutex<SharedState> {
    static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(SharedState {
            runtime: None,
            asset_mgr_ptr: 0,
            _asset_mgr_ref: None,
            native_window_ptr: 0,
            last_frame_at: None,
            last_error: String::new(),
            vulkan_device_name: "Pendiente".to_string(),
            vulkan_api_label: "Vulkan 1.1".to_string(),
        })
    })
}

/// Lee un archivo completo desde los assets internos del APK mediante `AAssetManager`.
fn read_apk_asset(mgr_ptr: usize, rel_path: &str) -> Result<Vec<u8>, String> {
    if mgr_ptr == 0 {
        return Err("AAssetManager no inicializado.".to_string());
    }
    let c_path = CString::new(rel_path).map_err(|_| format!("Ruta asset inválida: {rel_path}"))?;
    unsafe {
        let mgr = mgr_ptr as *mut ndk_sys::AAssetManager;
        let asset = ndk_sys::AAssetManager_open(
            mgr,
            c_path.as_ptr(),
            ndk_sys::AASSET_MODE_BUFFER as i32,
        );
        if asset.is_null() {
            return Err(format!("Asset no encontrado en APK: {rel_path}"));
        }
        let len = ndk_sys::AAsset_getLength64(asset);
        if len < 0 {
            ndk_sys::AAsset_close(asset);
            return Err(format!("Longitud inválida en asset: {rel_path}"));
        }
        let mut buf = vec![0u8; len as usize];
        if !buf.is_empty() {
            let read = ndk_sys::AAsset_read(asset, buf.as_mut_ptr() as *mut _, buf.len());
            if read < 0 {
                ndk_sys::AAsset_close(asset);
                return Err(format!("Error leyendo asset: {rel_path}"));
            }
            buf.truncate(read as usize);
        }
        ndk_sys::AAsset_close(asset);
        Ok(buf)
    }
}

fn read_apk_text(mgr_ptr: usize, rel_path: &str) -> Result<String, String> {
    let bytes = read_apk_asset(mgr_ptr, rel_path)?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 inválido en {rel_path}: {e}"))
}

fn make_jstring<'local>(env: &mut JNIEnv<'local>, s: &str) -> jstring {
    match env.new_string(s) {
        Ok(js) => js.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_inicializarMotor<'local>(
    env: JNIEnv<'local>,
    _obj: JObject<'local>,
    asset_manager: JObject<'local>,
) -> jboolean {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("BosqueTactico"),
    );

    let global_ref = match env.new_global_ref(&asset_manager) {
        Ok(r) => r,
        Err(e) => {
            if let Ok(mut st) = shared().lock() {
                st.last_error = format!("No se pudo retener AssetManager: {e}");
            }
            return JNI_FALSE;
        }
    };

    let mgr_ptr = unsafe {
        ndk_sys::AAssetManager_fromJava(
            env.get_raw() as *mut _,
            global_ref.as_obj().as_raw() as *mut _,
        )
    } as usize;

    if mgr_ptr == 0 {
        if let Ok(mut st) = shared().lock() {
            st.last_error = "AAssetManager_fromJava devolvió nulo.".to_string();
        }
        return JNI_FALSE;
    }

    let rt_res = EngineRuntime::new_with_asset_reader(|path| read_apk_text(mgr_ptr, path));
    match rt_res {
        Ok(rt) => {
            log::info!(
                "Motor Rust + {} ({} scripts cargados) iniciado.",
                rt.lua_vm.lua_version_label(),
                rt.lua_bundle.scripts_loaded
            );
            if let Ok(mut st) = shared().lock() {
                st.asset_mgr_ptr = mgr_ptr;
                st._asset_mgr_ref = Some(global_ref);
                st.runtime = Some(rt);
                st.last_error.clear();
            }
            JNI_TRUE
        }
        Err(e) => {
            log::error!("Error iniciando motor Rust/Lua: {e}");
            if let Ok(mut st) = shared().lock() {
                st.asset_mgr_ptr = mgr_ptr;
                st._asset_mgr_ref = Some(global_ref);
                st.last_error = e;
            }
            JNI_FALSE
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_adjuntarSuperficie<'local>(
    env: JNIEnv<'local>,
    _obj: JObject<'local>,
    surface: JObject<'local>,
    width: jint,
    height: jint,
) -> jboolean {
    let win_ptr = unsafe {
        ndk_sys::ANativeWindow_fromSurface(
            env.get_raw() as *mut _,
            surface.as_raw() as *mut _,
        )
    };
    if win_ptr.is_null() {
        if let Ok(mut st) = shared().lock() {
            st.last_error = "ANativeWindow_fromSurface devolvió nulo.".to_string();
        }
        return JNI_FALSE;
    }

    let Ok(mut st) = shared().lock() else {
        unsafe { ndk_sys::ANativeWindow_release(win_ptr) };
        return JNI_FALSE;
    };

    let mgr_ptr = st.asset_mgr_ptr;
    if mgr_ptr == 0 || st.runtime.is_none() {
        st.last_error = "Motor Rust no inicializado antes de adjuntar Surface.".to_string();
        unsafe { ndk_sys::ANativeWindow_release(win_ptr) };
        return JNI_FALSE;
    }

    // Libera superficie previa si existía.
    if let Some(rt) = st.runtime.as_mut() {
        rt.vk_backend = None;
    }
    if st.native_window_ptr != 0 {
        unsafe { ndk_sys::ANativeWindow_release(st.native_window_ptr as *mut ndk_sys::ANativeWindow) };
        st.native_window_ptr = 0;
    }

    let init_res = (|| -> Result<VulkanBackend, String> {
        let sv = read_apk_asset(mgr_ptr, "shaders/escena.vert.spv")?;
        let sf = read_apk_asset(mgr_ptr, "shaders/escena.frag.spv")?;
        let hv = read_apk_asset(mgr_ptr, "shaders/hud.vert.spv")?;
        let hf = read_apk_asset(mgr_ptr, "shaders/hud.frag.spv")?;

        // Extraemos solo terreno/rocas/caminos/trincheras del mapa estático para evitar duplicar pinos/cabaña/soldados.
        let terrain = load_glb_from_bytes_filtered(
            &read_apk_asset(mgr_ptr, "models/bosque_tactico_5v5.glb")?,
            &["cabana", "techo_", "bosque", "copas_", "troncos_", "equipo_"],
        )?;
        let cabin = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/casa_bosque_modulos.glb")?)?;
        let pine_ok = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/arbol_pino_destructible.glb")?)?;
        let pine_dmg = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/arbol_pino_danado.glb")?)?;
        let soldier = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/soldado_bloque_alpha.glb")?)?;
        let rifle = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/fusil_asalto_762.glb")?)?;
        let fps_hands = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/manos_fps.glb")?)?;
        let flash = load_glb_from_bytes(&read_apk_asset(mgr_ptr, "models/fogonazo_762.glb")?)?;
        let box_unit = build_box_mesh(Vec3::splat(0.5), [0.85, 0.72, 0.50, 1.0], 0.0);
        let tracer_unit = build_box_mesh(Vec3::splat(0.5), [1.0, 0.86, 0.35, 0.92], 3.5);

        let sources = [
            (&MeshId::Terrain, &terrain),
            (&MeshId::Cabin, &cabin),
            (&MeshId::PineIntact, &pine_ok),
            (&MeshId::PineDamaged, &pine_dmg),
            (&MeshId::Soldier, &soldier),
            (&MeshId::Rifle762, &rifle),
            (&MeshId::FpsHands, &fps_hands),
            (&MeshId::MuzzleFlash762, &flash),
            (&MeshId::BoxUnit, &box_unit),
            (&MeshId::TracerUnit, &tracer_unit),
        ];

        let cfg = VulkanConfig::mobile_strict_1_1(width.max(1) as u32, height.max(1) as u32);
        VulkanBackend::new_android(
            win_ptr as *mut std::ffi::c_void,
            &cfg,
            VulkanShadersSpv {
                scene_vert: &sv,
                scene_frag: &sf,
                hud_vert: &hv,
                hud_frag: &hf,
            },
            &sources,
        )
    })();

    match init_res {
        Ok(vk) => {
            st.vulkan_device_name = vk.device_name.clone();
            st.vulkan_api_label = vk.api_version_label.clone();
            st.native_window_ptr = win_ptr as usize;
            st.last_frame_at = Some(Instant::now());
            st.last_error.clear();
            if let Some(rt) = st.runtime.as_mut() {
                rt.vk_backend = Some(vk);
            }
            log::info!("Vulkan 1.1 listo en {} ({}).", st.vulkan_device_name, st.vulkan_api_label);
            JNI_TRUE
        }
        Err(e) => {
            log::error!("Error iniciando Vulkan 1.1: {e}");
            st.last_error = e;
            unsafe { ndk_sys::ANativeWindow_release(win_ptr) };
            JNI_FALSE
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_redimensionarSuperficie<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    width: jint,
    height: jint,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            if let Some(vk) = rt.vk_backend.as_mut() {
                vk.mark_resize(width.max(1) as u32, height.max(1) as u32);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_destruirSuperficie<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            if let Some(vk) = rt.vk_backend.as_ref() {
                vk.idle_wait();
            }
            rt.vk_backend = None;
        }
        if st.native_window_ptr != 0 {
            unsafe {
                ndk_sys::ANativeWindow_release(st.native_window_ptr as *mut ndk_sys::ANativeWindow)
            };
            st.native_window_ptr = 0;
        }
        st.last_frame_at = None;
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_renderizarFrame<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jboolean {
    let Ok(mut st) = shared().lock() else {
        return JNI_FALSE;
    };
    let now = Instant::now();
    let dt = st
        .last_frame_at
        .map(|prev| now.duration_since(prev).as_secs_f32())
        .unwrap_or(1.0 / 60.0)
        .clamp(0.001, 0.05);
    st.last_frame_at = Some(now);

    let Some(rt) = st.runtime.as_mut() else {
        st.last_error = "Motor no inicializado.".to_string();
        return JNI_FALSE;
    };
    if rt.vk_backend.is_none() {
        return JNI_FALSE;
    }

    if let Err(e) = rt.tick(dt) {
        st.last_error = e;
        return JNI_FALSE;
    }
    match rt.render_current_frame() {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log::error!("Error en render Vulkan: {e}");
            st.last_error = e;
            JNI_FALSE
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_enviarTacto<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    pointer_id: jint,
    action: jint,
    x: jfloat,
    y: jfloat,
    width: jfloat,
    height: jfloat,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.handle_touch(pointer_id, action, x, y, width.max(1.0), height.max(1.0));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_establecerEquipo<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    equipo_id: jint,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.set_player_team(if equipo_id == 1 {
                Team::Bravo
            } else {
                Team::Alpha
            });
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_reiniciarPartida<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.restart_match();
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_configurarGraficosVulkan<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    nivel_calidad: jint,
    limite_fps: jint,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.quality_level = nivel_calidad.clamp(0, 2) as u32;
            rt.target_fps = limite_fps.clamp(30, 120) as u32;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_configurarControles<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    sensibilidad: jfloat,
    opacidad_hud: jfloat,
    escala_hud: jfloat,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.look_sensitivity = sensibilidad.clamp(0.3, 2.5);
            rt.touch.opacity = opacidad_hud.clamp(0.25, 1.0);
            rt.touch.scale = escala_hud.clamp(0.75, 1.35);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_pausarPartida<'local>(
    _env: JNIEnv<'local>,
    _obj: JObject<'local>,
    pausada: jboolean,
) {
    if let Ok(mut st) = shared().lock() {
        if let Some(rt) = st.runtime.as_mut() {
            rt.paused = pausada == JNI_TRUE;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_obtenerEstadoHud<'local>(
    mut env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jstring {
    let payload = if let Ok(st) = shared().lock() {
        if let Some(rt) = st.runtime.as_ref() {
            let ms = &rt.match_state;
            let (hp, ammo, res, alive, reload, respawn, kills, deaths) =
                if let Some(p) = ms.player_unit() {
                    (
                        p.hp.round() as i32,
                        p.ammo,
                        p.reserve_ammo,
                        if p.alive { 1 } else { 0 },
                        if p.reload_timer_secs > 0.0 { 1 } else { 0 },
                        p.respawn_timer_secs.ceil().max(0.0) as i32,
                        p.kills,
                        p.deaths,
                    )
                } else {
                    (0, 0, 0, 0, 0, 0, 0, 0)
                };
            let winner = match ms.match_over_winner {
                Some(Team::Alpha) => "Alpha",
                Some(Team::Bravo) => "Bravo",
                None => "",
            };
            format!(
                "{hp}|{ammo}|{res}|{}|{}|{}|{alive}|{reload}|{}|{}|{winner}|{respawn}|{kills}|{deaths}|{}|{}",
                ms.score_alpha,
                ms.score_bravo,
                ms.time_remaining_secs.ceil() as i32,
                if ms.player_ads { 1 } else { 0 },
                if ms.player_crouching { 1 } else { 0 },
                rt.smooth_fps.round() as i32,
                rt.bot_tactic_label,
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    make_jstring(&mut env, &payload)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_obtenerInfoArmaLua<'local>(
    mut env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jstring {
    let payload = if let Ok(st) = shared().lock() {
        if let Some(rt) = st.runtime.as_ref() {
            let r = &rt.match_state.primary_rifle;
            format!(
                "{}|{}|{:.0}|{:.0}|{}|{}|{:.2}|{:.2}|{:.0}|{:.3}",
                r.display_name,
                r.caliber,
                r.damage,
                r.rpm,
                r.magazine_size,
                r.reserve_ammo,
                r.reload_secs,
                r.vertical_recoil,
                r.optimal_range_m,
                r.ads_spread
            )
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    make_jstring(&mut env, &payload)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_obtenerDiagnostico<'local>(
    mut env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jstring {
    let payload = if let Ok(st) = shared().lock() {
        let scripts = st
            .runtime
            .as_ref()
            .map(|r| r.lua_bundle.scripts_loaded)
            .unwrap_or(0);
        let lua_ver = st
            .runtime
            .as_ref()
            .map(|r| r.lua_vm.lua_version_label())
            .unwrap_or_else(|| "Lua 5.5".to_string());
        format!(
            "{}|{}|{}|{}|{}",
            st.vulkan_device_name, st.vulkan_api_label, lua_ver, scripts, st.last_error
        )
    } else {
        String::new()
    };
    make_jstring(&mut env, &payload)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_obtenerUltimoError<'local>(
    mut env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jstring {
    let msg = shared()
        .lock()
        .map(|s| s.last_error.clone())
        .unwrap_or_default();
    make_jstring(&mut env, &msg)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_bosquetactico_app_bridge_MotorNativo_obtenerVersionMotor<'local>(
    mut env: JNIEnv<'local>,
    _obj: JObject<'local>,
) -> jstring {
    let label = if let Ok(st) = shared().lock() {
        if let Some(rt) = st.runtime.as_ref() {
            format!(
                "Rust 1.101 · {} · {} ({} Lua)",
                st.vulkan_api_label,
                rt.lua_vm.lua_version_label(),
                rt.lua_bundle.scripts_loaded
            )
        } else {
            "Rust 1.101 · Vulkan 1.1".to_string()
        }
    } else {
        "Rust 1.101".to_string()
    };
    make_jstring(&mut env, &label)
}
