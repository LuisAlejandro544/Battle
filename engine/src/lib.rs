//! Punto de entrada principal del motor 3D "Bosque Táctico 5vs5".
//! Une los módulos de render Vulkan 1.1, simulación 5vs5, animaciones de combate/fogonazo,
//! destrucción progresiva de árboles y casas, scripting en Lua 5.5.1 y puente JNI Kotlin 2.5.

pub mod animation;
pub mod assets;
pub mod destruction;
pub mod ecs;
pub mod renderer;
pub mod scripting;

use crate::animation::{MuzzleFlashAnim, SoldierAnimator, WeaponAnimator};
use crate::destruction::DestructibleWorld;
use crate::ecs::{MatchState, Team};
use crate::renderer::vulkan_core::{VulkanConfig, VulkanContext};
use crate::scripting::lua_vm::{BotDecision, LuaGameVm};
use glam::Vec3;

/// Estado integral del motor en tiempo de ejecución.
/// Vive en Rust para mantener latencia táctil mínima y estabilidad de memoria en 64 bits.
pub struct EngineRuntime {
    pub match_state: MatchState,
    pub destructibles: DestructibleWorld,
    pub lua_vm: LuaGameVm,
    pub vulkan: Option<VulkanContext>,
    pub muzzle_flash: MuzzleFlashAnim,
    pub weapon_anim: WeaponAnimator,
    pub soldier_anim: SoldierAnimator,
    pub shot_counter: u32,
    pub paused: bool,
}

impl EngineRuntime {
    /// Inicializa la simulación 5vs5, carga los scripts Lua 5.5 y prepara la configuración Vulkan 1.1.
    pub fn new(scripts_root: &str) -> Result<Self, String> {
        let mut match_state = MatchState::new_forest_5v5();
        let destructibles = DestructibleWorld::spawn_forest_clearing();
        let lua_vm = LuaGameVm::new(scripts_root)?;

        // Sincroniza parámetros iniciales de partida y del fusil desde Lua 5.5
        if let Ok(rifle) = lua_vm.load_primary_rifle_stats() {
            match_state.primary_rifle = rifle;
        }

        Ok(Self {
            match_state,
            destructibles,
            lua_vm,
            vulkan: None,
            muzzle_flash: MuzzleFlashAnim::default(),
            weapon_anim: WeaponAnimator::default(),
            soldier_anim: SoldierAnimator::default(),
            shot_counter: 0,
            paused: false,
        })
    }

    /// Arranca el contexto gráfico exigiendo Vulkan 1.1 (API 0x401000).
    pub fn init_vulkan_1_1(&mut self, width: u32, height: u32) -> Result<(), String> {
        let cfg = VulkanConfig::mobile_strict_1_1(width, height);
        self.vulkan = Some(VulkanContext::create_plan(cfg)?);
        Ok(())
    }

    /// Activa un disparo del fusil 7.62: fogonazo 3D, retroceso del arma y golpe en hombro.
    pub fn trigger_shot(&mut self) {
        self.shot_counter = self.shot_counter.wrapping_add(1);
        self.muzzle_flash.trigger(self.shot_counter);
        self.weapon_anim.trigger_shot();
        self.soldier_anim.trigger_recoil();
    }

    /// Paso fijo de simulación: bots Lua 5.5, animaciones de combate y física de tala/escombros.
    pub fn tick(&mut self, dt_secs: f32) -> Result<(), String> {
        if self.paused || !self.match_state.is_running {
            return Ok(());
        }

        self.match_state.tick_timers(dt_secs);
        self.muzzle_flash.tick(dt_secs);
        self.weapon_anim.tick(dt_secs);
        self.soldier_anim.tick(dt_secs);

        // Consulta decisiones tácticas de los bots desde Lua 5.5.1
        for idx in 0..self.match_state.units.len() {
            if self.match_state.units[idx].is_player || !self.match_state.units[idx].alive {
                continue;
            }
            let unit = self.match_state.units[idx].clone();
            let decision: BotDecision = self.lua_vm.evaluate_bot(&unit, &self.match_state.units);
            self.match_state.apply_bot_decision(idx, decision, dt_secs);
        }

        self.destructibles.update_debris(dt_secs);
        Ok(())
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

    /// Cambia de equipo local antes de iniciar la partida desde Kotlin Compose.
    pub fn set_player_team(&mut self, team: Team) {
        self.match_state.set_player_team(team);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::destruction::TreeDamageStage;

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
        let st1 = world.props.iter().find(|p| p.id == pine_id).unwrap().tree_state.as_ref().unwrap();
        assert_eq!(st1.stage, TreeDamageStage::Astillado);

        // 70 -> 30 HP (27%): Debilitado con malla dañada e inclinación permanente
        assert!(!world.damage_prop_directional(pine_id, 40.0, dir));
        let st2 = world.props.iter().find(|p| p.id == pine_id).unwrap().tree_state.as_ref().unwrap();
        assert_eq!(st2.stage, TreeDamageStage::Debilitado);
        assert!(st2.use_damaged_mesh);
        assert!(st2.tilt_rad > 0.14);

        // 30 -> 0 HP: Cayendo
        assert!(world.damage_prop_directional(pine_id, 35.0, dir));
        let st3 = world.props.iter().find(|p| p.id == pine_id).unwrap().tree_state.as_ref().unwrap();
        assert_eq!(st3.stage, TreeDamageStage::Cayendo);

        // Simula caída completa hasta reposar horizontalmente como cobertura.
        for _ in 0..240 {
            world.update_debris(0.016);
        }
        let st4 = world.props.iter().find(|p| p.id == pine_id).unwrap().tree_state.as_ref().unwrap();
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
