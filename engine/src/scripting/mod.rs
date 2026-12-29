//! Máquina virtual embebida de Lua 5.5.1 mediante `mlua` (licencia MIT).
//! Permite ajustar armas, reglas de 5vs5, IA de bots y layout de HUD sin recompilar Rust.

use std::path::PathBuf;
use mlua::{Lua, Table};

use crate::ecs::{CombatUnit, RifleStats};

#[derive(Debug, Clone, Default)]
pub struct BotDecision {
    pub move_x: f32,
    pub move_z: f32,
    pub yaw_rad: f32,
    pub should_fire: bool,
}

pub struct LuaGameVm {
    lua: Lua,
    scripts_root: PathBuf,
}

impl LuaGameVm {
    pub fn new(scripts_root: &str) -> Result<Self, String> {
        let lua = Lua::new();
        Ok(Self {
            lua,
            scripts_root: PathBuf::from(scripts_root),
        })
    }

    /// Lee las estadísticas del fusil principal desde `lua/config/armas.lua`.
    pub fn load_primary_rifle_stats(&self) -> Result<RifleStats, String> {
        let file = self.scripts_root.join("config").join("armas.lua");
        let source = std::fs::read_to_string(&file)
            .map_err(|e| format!("No se pudo leer {}: {e}", file.display()))?;
        let table: Table = self
            .lua
            .load(&source)
            .eval()
            .map_err(|e| format!("Error ejecutando armas.lua: {e}"))?;
        let rifle: Table = table
            .get("fusil_asalto_762")
            .map_err(|e| format!("Falta fusil_asalto_762 en armas.lua: {e}"))?;

        Ok(RifleStats {
            id: rifle.get("id").map_err(|e| e.to_string())?,
            display_name: rifle.get("nombre").map_err(|e| e.to_string())?,
            damage: rifle.get("dano").map_err(|e| e.to_string())?,
            rpm: rifle.get("cadencia_rpm").map_err(|e| e.to_string())?,
            magazine_size: rifle.get("cargador").map_err(|e| e.to_string())?,
            reload_secs: rifle.get("recarga_seg").map_err(|e| e.to_string())?,
            vertical_recoil: rifle.get("retroceso_vertical").map_err(|e| e.to_string())?,
        })
    }

    /// Evalúa una decisión básica de avance táctico hacia el enemigo más cercano.
    pub fn evaluate_bot(&self, bot: &CombatUnit, all_units: &[CombatUnit]) -> BotDecision {
        let mut best_target: Option<&CombatUnit> = None;
        let mut best_dist_sq = f32::MAX;

        for other in all_units {
            if other.team == bot.team || !other.alive {
                continue;
            }
            let d = bot.position.distance_squared(other.position);
            if d < best_dist_sq {
                best_dist_sq = d;
                best_target = Some(other);
            }
        }

        if let Some(target) = best_target {
            let delta = target.position - bot.position;
            let dist = delta.length().max(0.001);
            let dir = delta / dist;
            let move_factor = if dist > 11.0 { 1.0 } else { 0.0 };
            BotDecision {
                move_x: dir.x * move_factor,
                move_z: dir.z * move_factor,
                yaw_rad: dir.x.atan2(dir.z),
                should_fire: dist < 24.0,
            }
        } else {
            BotDecision::default()
        }
    }
}

pub mod lua_vm {
    pub use super::{BotDecision, LuaGameVm};
}
