//! Punto de entrada principal del motor 3D "Bosque Táctico 5vs5".
//! Une render real Vulkan 1.1, simulación jugable 5vs5, animaciones de combate/fogonazo,
//! destrucción progresiva de árboles y cabaña, scripting real en Lua 5.5.1 y puente JNI Android.

pub mod animation;
#[cfg(feature = "android-apk")]
pub mod android_jni;
pub mod assets;
pub mod destruction;
pub mod ecs;
pub mod renderer;
pub mod scripting;

use crate::animation::{MuzzleFlashAnim, SoldierAnimator, WeaponAnimator};
use crate::destruction::{DestructibleWorld, PropKind, TreeDamageStage};
use crate::ecs::{BulletTracer, MatchState, Team};
use crate::renderer::hud_builder::{
    build_hud_vertices, hit_test_circle, TouchHudState, Vertex2D,
};
use crate::renderer::vulkan_backend::{MeshId, SceneDrawCmd, SceneUbo, VulkanBackend};
use crate::renderer::vulkan_core::{VulkanConfig, VulkanContext};
use crate::scripting::lua_vm::{BotDecision, HudLayoutConfig, LuaBundle, LuaGameVm};
use glam::{Mat4, Quat, Vec3};

const TOUCH_DOWN: i32 = 0;
const TOUCH_MOVE: i32 = 1;
const TOUCH_UP: i32 = 2;
const TOUCH_CANCEL: i32 = 3;

/// Estado integral del motor en tiempo de ejecución.
/// Vive en Rust para mantener latencia táctil mínima y estabilidad de memoria en 64 bits.
pub struct EngineRuntime {
    pub match_state: MatchState,
    pub destructibles: DestructibleWorld,
    pub lua_vm: LuaGameVm,
    pub lua_bundle: LuaBundle,
    pub vulkan: Option<VulkanContext>,
    pub vk_backend: Option<VulkanBackend>,
    pub muzzle_flash: MuzzleFlashAnim,
    pub weapon_anim: WeaponAnimator,
    pub soldier_anim: SoldierAnimator,
    pub touch: TouchHudState,
    pub look_sensitivity: f32,
    pub target_fps: u32,
    pub quality_level: u32,
    pub shot_counter: u32,
    pub elapsed_secs: f32,
    pub smooth_fps: f32,
    pub paused: bool,
    pub last_error: String,
    pub bot_tactic_label: String,
    world_draws: Vec<SceneDrawCmd>,
    viewmodel_draws: Vec<SceneDrawCmd>,
    hud_verts: Vec<Vertex2D>,
    rng_state: u32,
}

impl EngineRuntime {
    /// Inicializa la simulación 5vs5 desde carpeta en disco (usado en pruebas unitarias).
    pub fn new(scripts_root: &str) -> Result<Self, String> {
        let mut match_state = MatchState::new_forest_5v5();
        let destructibles = DestructibleWorld::spawn_forest_clearing();
        let mut lua_vm = LuaGameVm::new(scripts_root)?;

        if let Ok(rifle) = lua_vm.load_primary_rifle_stats() {
            match_state.primary_rifle = rifle;
        }

        let lua_bundle = LuaBundle {
            rifle: match_state.primary_rifle.clone(),
            match_rules: Default::default(),
            tree_cfg: Default::default(),
            anim_cfg: Default::default(),
            hud: HudLayoutConfig::default(),
            scripts_loaded: lua_vm.loaded_scripts_count(),
        };

        Ok(Self::from_parts(match_state, destructibles, lua_vm, lua_bundle))
    }

    /// Inicializa el motor cargando REALMENTE los 6 scripts Lua 5.5.1 mediante un lector
    /// (en Android usa `AAssetManager` para leer los archivos empacados en el APK).
    pub fn new_with_asset_reader<F>(read_text: F) -> Result<Self, String>
    where
        F: FnMut(&str) -> Result<String, String>,
    {
        let (lua_vm, lua_bundle) = LuaGameVm::load_all_with_reader(read_text)?;
        let mut match_state = MatchState::new_forest_5v5();
        match_state.primary_rifle = lua_bundle.rifle.clone();
        match_state.match_duration_secs = lua_bundle.match_rules.duration_secs;
        match_state.time_remaining_secs = lua_bundle.match_rules.duration_secs;
        match_state.kills_to_win = lua_bundle.match_rules.kills_to_win;
        match_state.respawn_secs = lua_bundle.match_rules.respawn_secs;
        match_state.spawns_alpha = lua_bundle.match_rules.spawns_alpha.clone();
        match_state.spawns_bravo = lua_bundle.match_rules.spawns_bravo.clone();
        match_state.rebuild_units();

        let mut destructibles = DestructibleWorld::spawn_forest_clearing();
        for p in &mut destructibles.props {
            if p.kind == PropKind::PineTree {
                p.hp = lua_bundle.tree_cfg.pine_max_hp;
                p.max_hp = lua_bundle.tree_cfg.pine_max_hp;
            }
        }

        let mut rt = Self::from_parts(match_state, destructibles, lua_vm, lua_bundle);
        rt.muzzle_flash.duration_secs = rt.lua_bundle.anim_cfg.flash_duration_secs;
        rt.muzzle_flash.peak_emissive = rt.lua_bundle.anim_cfg.flash_peak_emissive;
        rt.weapon_anim.reload_duration_secs = rt.lua_bundle.anim_cfg.rifle_reload_secs;
        rt.touch.opacity = rt.lua_bundle.hud.opacity;
        rt.touch.scale = rt.lua_bundle.hud.control_scale;
        Ok(rt)
    }

    fn from_parts(
        match_state: MatchState,
        destructibles: DestructibleWorld,
        lua_vm: LuaGameVm,
        lua_bundle: LuaBundle,
    ) -> Self {
        Self {
            match_state,
            destructibles,
            lua_vm,
            lua_bundle,
            vulkan: None,
            vk_backend: None,
            muzzle_flash: MuzzleFlashAnim::default(),
            weapon_anim: WeaponAnimator::default(),
            soldier_anim: SoldierAnimator::default(),
            touch: TouchHudState::with_defaults(),
            look_sensitivity: 1.0,
            target_fps: 60,
            quality_level: 1,
            shot_counter: 0,
            elapsed_secs: 0.0,
            smooth_fps: 60.0,
            paused: false,
            last_error: String::new(),
            bot_tactic_label: "control_cabana".to_string(),
            world_draws: Vec::with_capacity(128),
            viewmodel_draws: Vec::with_capacity(8),
            hud_verts: Vec::with_capacity(4096),
            rng_state: 0x9E37_79B9,
        }
    }

    /// Arranca el plan lógico exigiendo Vulkan 1.1 (API 0x401000).
    pub fn init_vulkan_1_1(&mut self, width: u32, height: u32) -> Result<(), String> {
        let cfg = VulkanConfig::mobile_strict_1_1(width, height);
        self.vulkan = Some(VulkanContext::create_plan(cfg)?);
        Ok(())
    }

    /// Reinicia la partida 5vs5 (puntajes, reloj, cabaña y pinos destructibles).
    pub fn restart_match(&mut self) {
        let team = self.match_state.player_team;
        self.match_state.set_player_team(team);
        self.destructibles = DestructibleWorld::spawn_forest_clearing();
        for p in &mut self.destructibles.props {
            if p.kind == PropKind::PineTree {
                p.hp = self.lua_bundle.tree_cfg.pine_max_hp;
                p.max_hp = self.lua_bundle.tree_cfg.pine_max_hp;
            }
        }
        self.touch.fire_pressed = false;
        self.touch.fire_pointer = None;
        self.match_state.player_ads = false;
        self.match_state.player_crouching = false;
        self.paused = false;
    }

    /// Cambia de equipo local antes o al reiniciar partida.
    pub fn set_player_team(&mut self, team: Team) {
        self.match_state.set_player_team(team);
    }

    /// Activa un disparo del fusil 7.62: fogonazo 3D, retroceso del arma y golpe en hombro.
    pub fn trigger_shot(&mut self) {
        self.shot_counter = self.shot_counter.wrapping_add(1);
        self.muzzle_flash.trigger(self.shot_counter);
        self.weapon_anim.trigger_shot();
        self.soldier_anim.trigger_recoil();
    }

    fn next_rand_signed(&mut self) -> f32 {
        // Xorshift32 rápido y determinista para dispersión de balas.
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Procesa eventos multitáctiles reales desde Kotlin usando el layout de `ui/hud_combate.lua`.
    pub fn handle_touch(
        &mut self,
        pointer_id: i32,
        action: i32,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let layout = &self.lua_bundle.hud;
        let scale = self.touch.scale;

        match action {
            TOUCH_DOWN => {
                if hit_test_circle(layout, "btn_disparar", x, y, width, height, scale).is_some() {
                    self.touch.fire_pointer = Some(pointer_id);
                    self.touch.fire_last_px = [x, y];
                    self.touch.fire_pressed = true;
                    return;
                }
                if hit_test_circle(layout, "btn_apuntar", x, y, width, height, scale).is_some() {
                    self.match_state.player_ads = !self.match_state.player_ads;
                    return;
                }
                if hit_test_circle(layout, "btn_recargar", x, y, width, height, scale).is_some() {
                    self.start_player_reload();
                    return;
                }
                if hit_test_circle(layout, "btn_agacharse", x, y, width, height, scale).is_some() {
                    self.match_state.player_crouching = !self.match_state.player_crouching;
                    return;
                }
                if hit_test_circle(layout, "btn_saltar", x, y, width, height, scale).is_some() {
                    if self.match_state.player_grounded {
                        self.match_state.player_vel_y = 5.4;
                        self.match_state.player_grounded = false;
                        self.match_state.player_crouching = false;
                    }
                    return;
                }

                // Mitad izquierda: joystick flotante con margen seguro frente a bordes/cámara.
                if x < width * 0.45 && self.touch.joy_pointer.is_none() {
                    let joy_r = (height / 420.0).clamp(0.85, 2.4) * 52.0 * scale;
                    let ox = x.clamp(joy_r * 0.65, width * 0.45);
                    let oy = y.clamp(joy_r * 0.65, (height - joy_r * 0.65).max(joy_r * 0.65));
                    self.touch.joy_pointer = Some(pointer_id);
                    self.touch.joy_active = true;
                    self.touch.joy_origin_px = [ox, oy];
                    self.touch.joy_dx = 0.0;
                    self.touch.joy_dy = 0.0;
                    return;
                }

                // Resto de la pantalla (derecha): rotación suave de cámara/mira.
                if self.touch.look_pointer.is_none() {
                    self.touch.look_pointer = Some(pointer_id);
                    self.touch.look_last_px = [x, y];
                }
            }
            TOUCH_MOVE => {
                if self.touch.joy_pointer == Some(pointer_id) {
                    let max_r = (height / 420.0).clamp(0.85, 2.4) * 52.0 * scale;
                    let mut dx = x - self.touch.joy_origin_px[0];
                    let mut dy_screen = y - self.touch.joy_origin_px[1];
                    let len = (dx * dx + dy_screen * dy_screen).sqrt();
                    // Re-centrado dinámico: al superar el radio máximo la base sigue suavemente al pulgar
                    // para que cambiar de izquierda a derecha sea instantáneo.
                    if len > max_r {
                        let excess = len - max_r;
                        let nx = dx / len;
                        let ny = dy_screen / len;
                        self.touch.joy_origin_px[0] += nx * excess;
                        self.touch.joy_origin_px[1] += ny * excess;
                        self.touch.joy_origin_px[0] = self.touch.joy_origin_px[0].clamp(max_r * 0.5, width * 0.45);
                        self.touch.joy_origin_px[1] = self.touch.joy_origin_px[1].clamp(max_r * 0.5, (height - max_r * 0.5).max(max_r * 0.5));
                        dx = x - self.touch.joy_origin_px[0];
                        dy_screen = y - self.touch.joy_origin_px[1];
                    }
                    let clamped_len = (dx * dx + dy_screen * dy_screen).sqrt();
                    let norm = (clamped_len / max_r.max(1.0)).clamp(0.0, 1.0);
                    let deadzone = 0.08;
                    if norm <= deadzone {
                        self.touch.joy_dx = 0.0;
                        self.touch.joy_dy = 0.0;
                    } else {
                        let scaled = ((norm - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0);
                        let inv = if clamped_len > 0.001 { 1.0 / clamped_len } else { 0.0 };
                        // Respuesta rápida al inicio para esquivar y strafear cómodo.
                        let resp = scaled.powf(0.92);
                        self.touch.joy_dx = dx * inv * resp;
                        self.touch.joy_dy = (-dy_screen) * inv * resp;
                    }
                } else if self.touch.look_pointer == Some(pointer_id) {
                    let dx = x - self.touch.look_last_px[0];
                    let dy = y - self.touch.look_last_px[1];
                    self.touch.look_last_px = [x, y];

                    let ads_mul = if self.match_state.player_ads { 0.58 } else { 1.0 };
                    let sens = 0.0046 * self.look_sensitivity.clamp(0.3, 2.5) * ads_mul;
                    if let Some(pidx) = self.match_state.player_index() {
                        let u = &mut self.match_state.units[pidx];
                        u.yaw_rad -= dx * sens;
                        u.pitch_rad = (u.pitch_rad - dy * sens).clamp(-1.05, 1.05);
                    }
                } else if self.touch.fire_pointer == Some(pointer_id) {
                    // Permite apuntar hacia los lados y arriba/abajo MIENTRAS se mantiene pulsado Disparar.
                    let dx = x - self.touch.fire_last_px[0];
                    let dy = y - self.touch.fire_last_px[1];
                    self.touch.fire_last_px = [x, y];

                    if self.touch.look_pointer.is_none() && (dx.abs() > 0.1 || dy.abs() > 0.1) {
                        let ads_mul = if self.match_state.player_ads { 0.58 } else { 1.0 };
                        let sens = 0.0046 * self.look_sensitivity.clamp(0.3, 2.5) * ads_mul;
                        if let Some(pidx) = self.match_state.player_index() {
                            let u = &mut self.match_state.units[pidx];
                            u.yaw_rad -= dx * sens;
                            u.pitch_rad = (u.pitch_rad - dy * sens).clamp(-1.05, 1.05);
                        }
                    }
                }
            }
            TOUCH_UP | TOUCH_CANCEL => {
                if self.touch.joy_pointer == Some(pointer_id) {
                    self.touch.joy_pointer = None;
                    self.touch.joy_active = false;
                    self.touch.joy_dx = 0.0;
                    self.touch.joy_dy = 0.0;
                }
                if self.touch.look_pointer == Some(pointer_id) {
                    self.touch.look_pointer = None;
                }
                if self.touch.fire_pointer == Some(pointer_id) {
                    self.touch.fire_pointer = None;
                    self.touch.fire_pressed = false;
                }
            }
            _ => {}
        }
    }

    pub fn start_player_reload(&mut self) {
        let mag = self.match_state.primary_rifle.magazine_size;
        let reload_secs = self.match_state.primary_rifle.reload_secs;
        let Some(pidx) = self.match_state.player_index() else {
            return;
        };
        let u = &mut self.match_state.units[pidx];
        if !u.alive || u.reload_timer_secs > 0.0 || u.ammo >= mag || u.reserve_ammo == 0 {
            return;
        }
        u.reload_timer_secs = reload_secs;
        self.weapon_anim.trigger_reload();
    }

    fn update_player(&mut self, dt: f32) {
        let Some(pidx) = self.match_state.player_index() else {
            return;
        };
        if !self.match_state.units[pidx].alive {
            self.touch.fire_pressed = false;
            return;
        }

        // Movimiento relativo a la mirada actual.
        let yaw = self.match_state.units[pidx].yaw_rad;
        let forward = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let right = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
        let move_speed = if self.match_state.player_crouching {
            3.1
        } else if self.match_state.player_ads {
            3.8
        } else {
            5.6
        };
        let wish = forward * self.touch.joy_dy + right * self.touch.joy_dx;
        let wish_len = wish.length();
        if wish_len > 0.04 {
            let step = wish.normalize() * wish_len.min(1.0) * move_speed * dt;
            let u = &mut self.match_state.units[pidx];
            u.position.x = (u.position.x + step.x).clamp(-21.5, 21.5);
            u.position.z = (u.position.z + step.z).clamp(-21.5, 21.5);
            self.match_state.player_bob_phase += dt * 9.5 * wish_len.min(1.0);
        }

        // Física vertical de salto con gravedad real.
        if !self.match_state.player_grounded || self.match_state.player_vel_y > 0.0 {
            let u = &mut self.match_state.units[pidx];
            self.match_state.player_vel_y -= 15.0 * dt;
            u.position.y += self.match_state.player_vel_y * dt;
            if u.position.y <= 0.0 {
                u.position.y = 0.0;
                self.match_state.player_vel_y = 0.0;
                self.match_state.player_grounded = true;
            }
        }

        // Disparo continuo a cadencia leída desde lua/config/armas.lua.
        if self.touch.fire_pressed {
            self.try_fire_player();
        }
    }

    fn try_fire_player(&mut self) {
        let Some(pidx) = self.match_state.player_index() else {
            return;
        };
        let rifle = self.match_state.primary_rifle.clone();
        let cooldown = 60.0 / rifle.rpm.max(60.0);

        let eye_height = self.match_state.player_eye_height();
        let shot_data = {
            let u = &mut self.match_state.units[pidx];
            if !u.alive || u.reload_timer_secs > 0.0 || u.fire_cooldown_secs > 0.0 {
                return;
            }
            if u.ammo == 0 {
                None
            } else {
                u.ammo -= 1;
                u.fire_cooldown_secs = cooldown;
                u.muzzle_flash_secs = self.lua_bundle.anim_cfg.flash_duration_secs;
                let eye = Vec3::new(u.position.x, u.position.y + eye_height, u.position.z);
                Some((eye, u.yaw_rad, u.pitch_rad + self.match_state.camera_recoil_pitch, u.team))
            }
        };

        let Some((origin, yaw, pitch, team)) = shot_data else {
            self.start_player_reload();
            return;
        };

        self.trigger_shot();

        let base_spread = if self.match_state.player_ads {
            rifle.ads_spread
        } else {
            rifle.hip_spread
        };
        let spread = base_spread + self.match_state.weapon_spread_bloom * 0.35;
        let sx = self.next_rand_signed() * spread;
        let sy = self.next_rand_signed() * spread;
        let dir = MatchState::view_forward(yaw + sx, pitch + sy);

        // Retroceso vertical leve desde config Lua.
        self.match_state.camera_recoil_pitch =
            (self.match_state.camera_recoil_pitch + rifle.vertical_recoil * 0.011).min(0.11);
        self.match_state.weapon_spread_bloom =
            (self.match_state.weapon_spread_bloom + 0.032).min(0.18);

        self.resolve_ray_shot(Some(pidx), team, origin, dir, rifle.damage, rifle.structure_damage, true);
    }

    fn resolve_ray_shot(
        &mut self,
        attacker_idx: Option<usize>,
        attacker_team: Team,
        origin: Vec3,
        dir: Vec3,
        unit_damage: f32,
        struct_damage: f32,
        is_player_shot: bool,
    ) {
        let max_dist = self.match_state.primary_rifle.optimal_range_m.max(30.0);
        let mut best_t = max_dist;
        let mut hit_unit: Option<usize> = None;
        let mut hit_prop: Option<u32> = None;

        // 1. Raycast contra cilindros/cápsulas de soldados enemigos.
        for (idx, u) in self.match_state.units.iter().enumerate() {
            if !u.alive || u.team == attacker_team {
                continue;
            }
            if attacker_idx == Some(idx) {
                continue;
            }
            let center = u.position + Vec3::new(0.0, 0.95, 0.0);
            if let Some(t) = ray_sphere_intersect(origin, dir, center, 0.62) {
                if t > 0.4 && t < best_t {
                    best_t = t;
                    hit_unit = Some(idx);
                    hit_prop = None;
                }
            }
        }

        // 2. Raycast contra pinos destructibles y módulos de la cabaña.
        for p in &self.destructibles.props {
            if p.destroyed {
                continue;
            }
            let (center, radius) = match p.kind {
                PropKind::PineTree => (p.position + Vec3::new(0.0, 2.0, 0.0), 0.72),
                PropKind::CabinWall => (p.position, 1.35),
                PropKind::CabinRoof => (p.position, 1.75),
                PropKind::SandbagCover => (p.position, 0.95),
            };
            if let Some(t) = ray_sphere_intersect(origin, dir, center, radius) {
                if t > 0.4 && t < best_t {
                    best_t = t;
                    hit_prop = Some(p.id);
                    hit_unit = None;
                }
            }
        }

        let end_point = origin + dir * best_t;
        // Trazadora visible desde cerca del cañón.
        let tracer_start = if is_player_shot {
            origin + dir * 0.9 + Vec3::new(0.0, -0.08, 0.0)
        } else {
            origin + dir * 0.6
        };
        self.match_state.tracers.push(BulletTracer {
            start: tracer_start,
            end: end_point,
            life_secs: 0.095,
            max_life_secs: 0.095,
            is_player_shot,
        });

        if let Some(uidx) = hit_unit {
            let mut killed = false;
            {
                let victim = &mut self.match_state.units[uidx];
                victim.hp = (victim.hp - unit_damage).max(0.0);
                victim.hit_flash_secs = 0.16;
                if victim.is_player {
                    self.match_state.damage_vignette =
                        (self.match_state.damage_vignette + 0.65).min(1.0);
                }
                if victim.hp <= 0.0 {
                    killed = true;
                }
            }
            if is_player_shot {
                self.match_state.hitmarker_secs = if killed { 0.24 } else { 0.14 };
                self.match_state.hitmarker_kill = killed;
            }
            if killed {
                self.match_state.add_kill(attacker_idx, uidx);
            }
        } else if let Some(pid) = hit_prop {
            self.destructibles
                .damage_prop_directional(pid, struct_damage, Vec3::new(dir.x, 0.0, dir.z));
            if is_player_shot {
                self.match_state.hitmarker_secs = 0.09;
                self.match_state.hitmarker_kill = false;
            }
        }
    }

    /// Paso fijo de simulación: jugador, bots Lua 5.5.1, animaciones y física de tala/escombros.
    pub fn tick(&mut self, dt_secs: f32) -> Result<(), String> {
        let dt = dt_secs.clamp(0.0, 0.05);
        if self.paused || !self.match_state.is_running {
            return Ok(());
        }
        self.elapsed_secs += dt;
        if dt > 0.0005 {
            let inst_fps = 1.0 / dt;
            self.smooth_fps = self.smooth_fps * 0.90 + inst_fps * 0.10;
        }

        self.match_state.tick_timers(dt);
        self.muzzle_flash.tick(dt);
        self.weapon_anim.tick(dt);
        self.soldier_anim.tick(dt);

        self.update_player(dt);

        let cabin_walls_alive = self
            .destructibles
            .props
            .iter()
            .filter(|p| p.kind == PropKind::CabinWall && !p.destroyed)
            .count();
        let cabin_destroyed = cabin_walls_alive < 3;

        // Consulta decisiones tácticas de los bots llamando a `lua/ai/bots_tacticos.lua`.
        let mut pending_bot_shots: Vec<(usize, Team, Vec3, Vec3)> = Vec::new();
        for idx in 0..self.match_state.units.len() {
            if self.match_state.units[idx].is_player || !self.match_state.units[idx].alive {
                continue;
            }
            let unit = self.match_state.units[idx].clone();
            let decision: BotDecision =
                self.lua_vm
                    .evaluate_bot(&unit, &self.match_state.units, cabin_destroyed);
            if !decision.tactic_mode.is_empty() {
                self.bot_tactic_label = decision.tactic_mode.clone();
            }
            let should_fire = decision.should_fire;
            let target_id = decision.target_id;
            self.match_state.apply_bot_decision(idx, decision, dt);

            if should_fire
                && self.match_state.units[idx].fire_cooldown_secs <= 0.0
                && self.match_state.units[idx].reload_timer_secs <= 0.0
            {
                if self.match_state.units[idx].ammo == 0 {
                    self.match_state.units[idx].reload_timer_secs =
                        self.match_state.primary_rifle.reload_secs;
                } else if let Some(tid) = target_id {
                    if let Some(target) = self.match_state.units.iter().find(|u| u.id == tid && u.alive) {
                        let origin = self.match_state.units[idx].position + Vec3::new(0.0, 1.38, 0.0);
                        let tpos = target.position + Vec3::new(0.0, 1.05, 0.0);
                        let jitter = Vec3::new(
                            self.next_rand_signed() * 0.9,
                            self.next_rand_signed() * 0.45,
                            self.next_rand_signed() * 0.9,
                        );
                        let dir = (tpos + jitter - origin).normalize_or_zero();
                        let u = &mut self.match_state.units[idx];
                        u.ammo = u.ammo.saturating_sub(1);
                        u.fire_cooldown_secs = 0.58 + (u.id % 3) as f32 * 0.14;
                        u.muzzle_flash_secs = 0.075;
                        pending_bot_shots.push((idx, u.team, origin, dir));
                    }
                }
            }
        }

        for (bidx, bteam, origin, dir) in pending_bot_shots {
            self.resolve_ray_shot(Some(bidx), bteam, origin, dir, 14.0, 10.0, false);
        }

        self.match_state
            .resolve_movement_collisions(cabin_walls_alive >= 3);
        self.destructibles.update_debris(dt);
        Ok(())
    }

    /// Construye la escena 3D completa + viewmodel + HUD Lua y llama a Vulkan 1.1.
    pub fn render_current_frame(&mut self) -> Result<(), String> {
        let (width, height) = match self.vk_backend.as_ref() {
            Some(vk) => vk.viewport_size(),
            None => return Err("VulkanBackend no inicializado.".to_string()),
        };
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let aspect = w / h;

        let (cam_pos, cam_forward, cam_up, cam_right, fov_deg) = self.compute_camera();
        let view = Mat4::look_at_rh(cam_pos, cam_pos + cam_forward, Vec3::Y);
        let mut proj = Mat4::perspective_rh(fov_deg.to_radians(), aspect, 0.06, 130.0);
        // Vulkan NDC tiene eje Y hacia abajo.
        proj.y_axis.y *= -1.0;
        let view_proj = proj * view;

        let ubo = SceneUbo {
            view_proj: view_proj.to_cols_array_2d(),
            sun_dir_intensity: [0.46, 0.78, 0.42, 1.38],
            camera_pos_time: [cam_pos.x, cam_pos.y, cam_pos.z, self.elapsed_secs],
            // Cielo matutino neblinoso luminoso de bosque (lineal).
            fog_color_gamma: [0.34, 0.46, 0.48, 1.0],
            fog_params: [24.0, 74.0, 0.0, 0.0],
        };

        self.build_scene_draw_lists(cam_pos, cam_forward, cam_up, cam_right);

        build_hud_vertices(
            w,
            h,
            &self.lua_bundle.hud,
            &self.touch,
            &self.match_state,
            &self.destructibles,
            &mut self.hud_verts,
        );

        let vk = self
            .vk_backend
            .as_mut()
            .ok_or_else(|| "VulkanBackend perdido durante render.".to_string())?;
        vk.render_frame(&ubo, &self.world_draws, &self.viewmodel_draws, &self.hud_verts)
    }

    fn compute_camera(&self) -> (Vec3, Vec3, Vec3, Vec3, f32) {
        let Some(p) = self.match_state.player_unit() else {
            let pos = Vec3::new(0.0, 8.0, -24.0);
            let fwd = Vec3::new(0.0, -0.25, 0.96).normalize();
            let right = fwd.cross(Vec3::Y).normalize();
            let up = right.cross(fwd).normalize();
            return (pos, fwd, up, right, 65.0);
        };

        let bob_y = (self.match_state.player_bob_phase * 2.0).sin().abs() * 0.032;
        let eye_y = if p.alive {
            p.position.y + self.match_state.player_eye_height() + bob_y
        } else {
            // Cámara táctica elevada durante respawn.
            6.5
        };
        let pos = if p.alive {
            Vec3::new(p.position.x, eye_y, p.position.z)
        } else {
            Vec3::new(p.position.x - 4.0, eye_y, p.position.z - 6.0)
        };
        let pitch = if p.alive {
            p.pitch_rad + self.match_state.camera_recoil_pitch
        } else {
            -0.55
        };
        let fwd = MatchState::view_forward(p.yaw_rad, pitch);
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd).normalize_or_zero();
        let fov = if self.match_state.player_ads { 44.0 } else { 68.0 };
        (pos, fwd, up, right, fov)
    }

    fn build_scene_draw_lists(
        &mut self,
        cam_pos: Vec3,
        cam_forward: Vec3,
        cam_up: Vec3,
        cam_right: Vec3,
    ) {
        self.world_draws.clear();
        self.viewmodel_draws.clear();

        // 1. Terreno, caminos, rocas y trincheras desde `bosque_tactico_5v5.glb`.
        self.world_draws.push(SceneDrawCmd {
            mesh: MeshId::Terrain,
            model: Mat4::IDENTITY,
            tint: [1.0, 1.0, 1.0, 0.0],
            emissive_boost: 0.0,
            damage_flash: 0.0,
            alpha_override: 0.0,
            is_viewmodel: false,
        });

        // 2. Cabaña central modular (`casa_bosque_modulos.glb`).
        let cabin_alive = self
            .destructibles
            .props
            .iter()
            .filter(|p| p.kind == PropKind::CabinWall && !p.destroyed)
            .count();
        if cabin_alive >= 2 {
            let damage_ratio = 1.0 - (cabin_alive as f32 / 6.0);
            self.world_draws.push(SceneDrawCmd {
                mesh: MeshId::Cabin,
                model: Mat4::from_translation(Vec3::new(0.0, 0.0, 0.0)),
                tint: [1.0 - damage_ratio * 0.25, 1.0 - damage_ratio * 0.28, 1.0 - damage_ratio * 0.30, damage_ratio * 0.6],
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: false,
            });
        }

        // 3. Pinos destructibles con tala progresiva, inclinación física, rebote y cobertura.
        for prop in &self.destructibles.props {
            if prop.kind != PropKind::PineTree {
                continue;
            }
            let (mesh, model) = if let Some(ts) = &prop.tree_state {
                let mesh = if ts.use_damaged_mesh {
                    MeshId::PineDamaged
                } else {
                    MeshId::PineIntact
                };
                let sway = if matches!(ts.stage, TreeDamageStage::Astillado | TreeDamageStage::Debilitado) {
                    ts.sway_phase.sin() * ts.sway_amp
                } else {
                    0.0
                };
                let fall_dir = Vec3::new(ts.fall_dir_xz.x, 0.0, ts.fall_dir_xz.z).normalize_or_zero();
                let axis = Vec3::Y.cross(fall_dir).normalize_or_zero();
                let safe_axis = if axis.length_squared() > 0.001 { axis } else { Vec3::X };
                let rot = Quat::from_axis_angle(safe_axis, ts.tilt_rad + sway);
                (
                    mesh,
                    Mat4::from_translation(prop.position) * Mat4::from_quat(rot),
                )
            } else {
                (MeshId::PineIntact, Mat4::from_translation(prop.position))
            };

            self.world_draws.push(SceneDrawCmd {
                mesh,
                model,
                tint: [1.0, 1.0, 1.0, 0.0],
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: false,
            });
        }

        // 4. Soldados Alpha (azul acero) y Bravo (carmesí) + fusiles 7.62 + fogonazo enemigo.
        for u in &self.match_state.units {
            if u.is_player || !u.alive {
                continue;
            }
            let tint = if u.team == Team::Alpha {
                [0.62, 0.92, 1.25, 0.42]
            } else {
                [1.48, 0.52, 0.42, 0.58]
            };
            let bob = (u.walk_phase).sin().abs() * 0.04;
            let body_xf = Mat4::from_translation(Vec3::new(u.position.x, u.position.y + bob, u.position.z))
                * Mat4::from_rotation_y(u.yaw_rad);
            self.world_draws.push(SceneDrawCmd {
                mesh: MeshId::Soldier,
                model: body_xf,
                tint,
                emissive_boost: 0.0,
                damage_flash: (u.hit_flash_secs / 0.16).clamp(0.0, 1.0),
                alpha_override: 0.0,
                is_viewmodel: false,
            });

            // Fusil 7.62 alineado exactamente entre ambas manos enguantadas del soldado
            // (derecha -X en la empunadura, izquierda +X acunando el guardamanos).
            let fwd = Vec3::new(u.yaw_rad.sin(), 0.0, u.yaw_rad.cos());
            let rgt = fwd.cross(Vec3::Y).normalize_or_zero();
            let gun_pos = u.position + Vec3::new(0.0, 1.22 + bob, 0.0) + fwd * 0.46 + rgt * 0.23;
            let gun_xf = Mat4::from_cols(
                fwd.extend(0.0),
                Vec3::Y.extend(0.0),
                rgt.extend(0.0),
                gun_pos.extend(1.0),
            );
            self.world_draws.push(SceneDrawCmd {
                mesh: MeshId::Rifle762,
                model: gun_xf,
                tint: [1.0, 1.0, 1.0, 0.0],
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: false,
            });

            if u.muzzle_flash_secs > 0.0 {
                let muzzle_pos = gun_xf.transform_point3(Vec3::new(0.59, 0.008, 0.0));
                let flash_xf = Mat4::from_cols(
                    fwd.extend(0.0),
                    Vec3::Y.extend(0.0),
                    rgt.extend(0.0),
                    muzzle_pos.extend(1.0),
                ) * Mat4::from_scale(Vec3::splat(0.9));
                self.world_draws.push(SceneDrawCmd {
                    mesh: MeshId::MuzzleFlash762,
                    model: flash_xf,
                    tint: [1.0, 0.85, 0.35, 0.3],
                    emissive_boost: 3.5,
                    damage_flash: 0.0,
                    alpha_override: 0.85,
                    is_viewmodel: false,
                });
            }
        }

        // 5. Astillas y escombros volando con gravedad.
        for chunk in &self.destructibles.debris {
            let s = if chunk.is_splinter {
                Vec3::new(0.18, 0.06, 0.07)
            } else {
                Vec3::new(0.26, 0.20, 0.22)
            };
            let spin = self.elapsed_secs * 7.0 + chunk.life_secs * 4.0;
            let xf = Mat4::from_translation(chunk.position)
                * Mat4::from_rotation_x(spin)
                * Mat4::from_rotation_y(spin * 0.7)
                * Mat4::from_scale(s);
            let tint = if chunk.is_splinter {
                [1.15, 0.86, 0.48, 0.65]
            } else {
                [0.62, 0.46, 0.34, 0.75]
            };
            self.world_draws.push(SceneDrawCmd {
                mesh: MeshId::BoxUnit,
                model: xf,
                tint,
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: false,
            });
        }

        // 6. Trazadoras 7.62 luminosas.
        for tr in &self.match_state.tracers {
            let seg = tr.end - tr.start;
            let len = seg.length().max(0.05);
            let dir = seg / len;
            let mid = (tr.start + tr.end) * 0.5;
            let rot = Quat::from_rotation_arc(Vec3::Z, dir);
            let thick = if tr.is_player_shot { 0.028 } else { 0.022 };
            let xf = Mat4::from_translation(mid)
                * Mat4::from_quat(rot)
                * Mat4::from_scale(Vec3::new(thick, thick, len));
            let alpha = (tr.life_secs / tr.max_life_secs).clamp(0.0, 1.0);
            self.world_draws.push(SceneDrawCmd {
                mesh: MeshId::TracerUnit,
                model: xf,
                tint: if tr.is_player_shot {
                    [1.2, 0.92, 0.35, 0.7]
                } else {
                    [1.4, 0.48, 0.20, 0.75]
                },
                emissive_boost: 4.5,
                damage_flash: 0.0,
                alpha_override: alpha * 0.9,
                is_viewmodel: false,
            });
        }

        // 7. Viewmodel del jugador: fusil_asalto_762.glb + fogonazo_762.glb en primera persona.
        if self.match_state.player_unit().is_some_and(|p| p.alive) {
            let pose = self.weapon_anim.sample();
            let bob_x = self.match_state.player_bob_phase.cos() * 0.012;
            let bob_y = (self.match_state.player_bob_phase * 2.0).sin().abs() * 0.012;

            let (side, drop, depth) = if self.match_state.player_ads {
                (0.0, 0.145, 0.47)
            } else {
                (0.21 + bob_x, 0.20 + bob_y, 0.50)
            };
            let gun_pos = cam_pos
                + cam_forward * (depth + pose.kickback_m)
                + cam_right * side
                - cam_up * drop;

            // Basis RH donde +X local del fusil apunta directo hacia cam_forward (+Z del mundo).
            let basis = Mat4::from_cols(
                cam_forward.extend(0.0),
                cam_up.extend(0.0),
                cam_right.extend(0.0),
                gun_pos.extend(1.0),
            );
            let gun_xf = basis * Mat4::from_rotation_z(pose.pitch_deg.to_radians());

            self.viewmodel_draws.push(SceneDrawCmd {
                mesh: MeshId::Rifle762,
                model: gun_xf,
                tint: [1.0, 1.0, 1.0, 0.0],
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: true,
            });
            // Manos y antebrazos cubicos bloqueados en las mismas coordenadas locales del fusil.
            self.viewmodel_draws.push(SceneDrawCmd {
                mesh: MeshId::FpsHands,
                model: gun_xf,
                tint: [1.0, 1.0, 1.0, 0.0],
                emissive_boost: 0.0,
                damage_flash: 0.0,
                alpha_override: 0.0,
                is_viewmodel: true,
            });

            let flash = self.muzzle_flash.sample();
            if flash.visible {
                let muzzle_world = gun_xf.transform_point3(Vec3::new(0.59, 0.008, 0.0));
                let flash_basis = Mat4::from_cols(
                    cam_forward.extend(0.0),
                    cam_up.extend(0.0),
                    cam_right.extend(0.0),
                    muzzle_world.extend(1.0),
                );
                let flash_xf = flash_basis
                    * Mat4::from_rotation_x(flash.roll_rad)
                    * Mat4::from_scale(Vec3::new(
                        flash.scale_length,
                        flash.scale_radius,
                        flash.scale_radius,
                    ));
                self.viewmodel_draws.push(SceneDrawCmd {
                    mesh: MeshId::MuzzleFlash762,
                    model: flash_xf,
                    tint: [1.0, 0.88, 0.42, 0.4],
                    emissive_boost: flash.emissive_intensity * 0.6,
                    damage_flash: 0.0,
                    alpha_override: 0.88,
                    is_viewmodel: true,
                });
            }
        }
    }

    /// Procesa un impacto de bala del fusil 7.62 sobre un árbol o módulo de la casa.
    pub fn apply_bullet_hit_prop(&mut self, prop_id: u32) -> bool {
        let damage = self.match_state.primary_rifle.damage;
        self.destructibles.damage_prop(prop_id, damage)
    }

    /// Impacto direccional (XZ) usado para astillar e inclinar un pino hacia el lado opuesto al tiro.
    pub fn hit_tree_directional(&mut self, prop_id: u32, shot_dir_xz: [f32; 2]) -> bool {
        let damage = self.match_state.primary_rifle.damage;
        let dir = Vec3::new(shot_dir_xz[0], 0.0, shot_dir_xz[1]);
        self.destructibles.damage_prop_directional(prop_id, damage, dir)
    }
}

/// Intersección rayo-esfera analítica para disparos rápidos sin dependencias pesadas.
fn ray_sphere_intersect(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let sqrt_d = disc.sqrt();
    let t0 = -b - sqrt_d;
    if t0 > 0.0 {
        Some(t0)
    } else {
        let t1 = -b + sqrt_d;
        if t1 > 0.0 { Some(t1) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partida_5v5_crea_exactamente_diez_unidades() {
        let state = MatchState::new_forest_5v5();
        let alpha = state.units.iter().filter(|u| u.team == Team::Alpha).count();
        let bravo = state.units.iter().filter(|u| u.team == Team::Bravo).count();
        assert_eq!(alpha, 5);
        assert_eq!(bravo, 5);
    }

    #[test]
    fn destruir_modulo_de_casa_y_pino_genera_escombros() {
        let mut world = DestructibleWorld::spawn_forest_clearing();
        let before = world.props.len();
        assert!(before >= 10);
        let first_id = world.props[0].id;
        let hp = world.props[0].hp;
        let destroyed = world.damage_prop(first_id, hp + 5.0);
        assert!(destroyed);
        assert!(!world.debris.is_empty());
    }

    #[test]
    fn arbol_progresa_por_etapas_y_cae_con_rebote_a_cobertura() {
        let mut world = DestructibleWorld::spawn_forest_clearing();
        let pine_id = 100;
        let dir = Vec3::new(0.0, 0.0, 1.0);

        // 110 -> 70 HP (63%): Astillado
        assert!(!world.damage_prop_directional(pine_id, 40.0, dir));
        let st1 = world
            .props
            .iter()
            .find(|p| p.id == pine_id)
            .unwrap()
            .tree_state
            .as_ref()
            .unwrap();
        assert_eq!(st1.stage, TreeDamageStage::Astillado);

        // 70 -> 30 HP (27%): Debilitado con malla dañada e inclinación permanente
        assert!(!world.damage_prop_directional(pine_id, 40.0, dir));
        let st2 = world
            .props
            .iter()
            .find(|p| p.id == pine_id)
            .unwrap()
            .tree_state
            .as_ref()
            .unwrap();
        assert_eq!(st2.stage, TreeDamageStage::Debilitado);
        assert!(st2.use_damaged_mesh);
        assert!(st2.tilt_rad > 0.14);

        // 30 -> 0 HP: Cayendo
        assert!(world.damage_prop_directional(pine_id, 35.0, dir));
        let st3 = world
            .props
            .iter()
            .find(|p| p.id == pine_id)
            .unwrap()
            .tree_state
            .as_ref()
            .unwrap();
        assert_eq!(st3.stage, TreeDamageStage::Cayendo);

        // Simula caída completa hasta reposar horizontalmente como cobertura.
        for _ in 0..240 {
            world.update_debris(0.016);
        }
        let st4 = world
            .props
            .iter()
            .find(|p| p.id == pine_id)
            .unwrap()
            .tree_state
            .as_ref()
            .unwrap();
        assert_eq!(st4.stage, TreeDamageStage::Caido);
        assert!(st4.cover_ready);
        assert!((st4.tilt_rad - std::f32::consts::FRAC_PI_2).abs() < 0.001);
    }

    #[test]
    fn fogonazo_762_se_enciende_al_disparar_y_se_extingue() {
        let mut flash = MuzzleFlashAnim::default();
        assert!(!flash.sample().visible);
        flash.trigger(1);
        flash.tick(0.016);
        let peak = flash.sample();
        assert!(peak.visible);
        assert!(peak.emissive_intensity > 2.0);
        flash.tick(0.080);
        assert!(!flash.sample().visible);
    }

    #[test]
    fn vulkan_exige_version_1_1_estricta() {
        let cfg = VulkanConfig::mobile_strict_1_1(1280, 720);
        assert_eq!(cfg.required_api_version, ash::vk::API_VERSION_1_1);
    }
}
