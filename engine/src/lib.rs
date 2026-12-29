//! Punto de entrada principal del motor 3D "Bosque Táctico 5vs5".
//! Une los módulos de render Vulkan 1.1, simulación 5vs5, destrucción de árboles/casas,
//! scripting en Lua 5.5.1, layout HUD (`clay-layout`) y el puente JNI hacia Kotlin 2.5.

pub mod assets;
pub mod destruction;
pub mod ecs;
pub mod renderer;
pub mod scripting;

use crate::destruction::DestructibleWorld;
use crate::ecs::{MatchState, Team};
use crate::renderer::vulkan_core::{VulkanConfig, VulkanContext};
use crate::scripting::lua_vm::{BotDecision, LuaGameVm};

/// Estado integral del motor en tiempo de ejecución.
/// Vive en Rust para mantener latencia táctil mínima y estabilidad de memoria en 64 bits.
pub struct EngineRuntime {
    pub match_state: MatchState,
    pub destructibles: DestructibleWorld,
    pub lua_vm: LuaGameVm,
    pub vulkan: Option<VulkanContext>,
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
            paused: false,
        })
    }

    /// Arranca el contexto gráfico exigiendo Vulkan 1.1 (API 0x401000).
    pub fn init_vulkan_1_1(&mut self, width: u32, height: u32) -> Result<(), String> {
        let cfg = VulkanConfig::mobile_strict_1_1(width, height);
        self.vulkan = Some(VulkanContext::create_plan(cfg)?);
        Ok(())
    }

    /// Paso fijo de simulación: mueve bots controlados por Lua 5.5 y aplica daño/física.
    pub fn tick(&mut self, dt_secs: f32) -> Result<(), String> {
        if self.paused || !self.match_state.is_running {
            return Ok(());
        }

        self.match_state.tick_timers(dt_secs);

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

    /// Cambia de equipo local antes de iniciar la partida desde Kotlin Compose.
    pub fn set_player_team(&mut self, team: Team) {
        self.match_state.set_player_team(team);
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
    fn vulkan_exige_version_1_1_estricta() {
        let cfg = VulkanConfig::mobile_strict_1_1(1280, 720);
        assert_eq!(cfg.required_api_version, ash::vk::API_VERSION_1_1);
    }
}
