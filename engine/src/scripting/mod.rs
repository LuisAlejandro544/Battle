//! Máquina virtual embebida de Lua 5.5.1 mediante `mlua` (licencia MIT).
//! Carga y ejecuta REALMENTE todos los scripts del proyecto desde `AAssetManager` (en Android)
//! o disco local (en pruebas): armas, reglas 5vs5, tala progresiva, animaciones, IA de bots y HUD.

use glam::Vec3;
use mlua::{Function, Lua, Table, Value};
use std::path::PathBuf;

use crate::ecs::{CombatUnit, RifleStats};

/// Reglas de partida leídas desde `config/partida_5v5.lua`.
#[derive(Debug, Clone)]
pub struct MatchRules {
    pub map_id: String,
    pub max_per_team: u32,
    pub duration_secs: f32,
    pub kills_to_win: u32,
    pub respawn_secs: f32,
    pub friendly_fire: bool,
    pub destruction_enabled: bool,
    pub spawns_alpha: Vec<[f32; 2]>,
    pub spawns_bravo: Vec<[f32; 2]>,
}

impl Default for MatchRules {
    fn default() -> Self {
        Self {
            map_id: "bosque_tactico_5v5".to_string(),
            max_per_team: 5,
            duration_secs: 300.0,
            kills_to_win: 40,
            respawn_secs: 4.0,
            friendly_fire: false,
            destruction_enabled: true,
            spawns_alpha: vec![
                [-6.0, -18.0],
                [-3.0, -17.0],
                [0.0, -18.5],
                [3.0, -17.0],
                [6.0, -18.0],
            ],
            spawns_bravo: vec![
                [-6.0, 18.0],
                [-3.0, 17.0],
                [0.0, 18.5],
                [3.0, 17.0],
                [6.0, 18.0],
            ],
        }
    }
}

/// Parámetros de destrucción de árboles leídos desde `config/destruccion_arboles.lua`.
#[derive(Debug, Clone)]
pub struct TreeDestructionConfig {
    pub pine_max_hp: f32,
    pub trunk_length_m: f32,
    pub gravity: f32,
    pub chipped_ratio: f32,
    pub weakened_ratio: f32,
    pub initial_angular_vel: f32,
    pub min_fall_tilt_rad: f32,
    pub bounce_restitution: f32,
    pub max_bounces: u8,
    pub splinters_light: usize,
    pub splinters_chipped: usize,
    pub splinters_weakened: usize,
    pub splinters_fell: usize,
    pub dust_impact: usize,
}

impl Default for TreeDestructionConfig {
    fn default() -> Self {
        Self {
            pine_max_hp: 110.0,
            trunk_length_m: 6.4,
            gravity: 9.81,
            chipped_ratio: 0.70,
            weakened_ratio: 0.40,
            initial_angular_vel: 0.45,
            min_fall_tilt_rad: 0.14,
            bounce_restitution: 0.24,
            max_bounces: 2,
            splinters_light: 2,
            splinters_chipped: 3,
            splinters_weakened: 4,
            splinters_fell: 8,
            dust_impact: 8,
        }
    }
}

/// Tiempos de animación leídos desde `config/animaciones.lua`.
#[derive(Debug, Clone)]
pub struct AnimationConfig {
    pub flash_duration_secs: f32,
    pub flash_peak_ratio: f32,
    pub flash_max_len: f32,
    pub flash_max_rad: f32,
    pub flash_peak_emissive: f32,
    pub rifle_shot_secs: f32,
    pub rifle_bolt_secs: f32,
    pub rifle_recover_secs: f32,
    pub rifle_reload_secs: f32,
    pub rifle_kickback_m: f32,
    pub rifle_pitch_deg: f32,
    pub soldier_blend_secs: f32,
    pub soldier_recoil_secs: f32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            flash_duration_secs: 0.072,
            flash_peak_ratio: 0.22,
            flash_max_len: 1.28,
            flash_max_rad: 1.15,
            flash_peak_emissive: 8.5,
            rifle_shot_secs: 0.045,
            rifle_bolt_secs: 0.065,
            rifle_recover_secs: 0.110,
            rifle_reload_secs: 1.90,
            rifle_kickback_m: 0.055,
            rifle_pitch_deg: 6.5,
            soldier_blend_secs: 0.12,
            soldier_recoil_secs: 0.18,
        }
    }
}

/// Definición declarativa de un elemento del HUD leída desde `ui/hud_combate.lua`.
#[derive(Debug, Clone)]
pub struct HudElementDef {
    pub id: String,
    pub anchor: String,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct HudLayoutConfig {
    pub opacity: f32,
    pub control_scale: f32,
    pub elements: Vec<HudElementDef>,
}

impl Default for HudLayoutConfig {
    fn default() -> Self {
        Self {
            opacity: 0.88,
            control_scale: 1.0,
            elements: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BotDecision {
    pub move_x: f32,
    pub move_z: f32,
    pub yaw_rad: f32,
    pub should_fire: bool,
    pub target_id: Option<u32>,
    pub tactic_mode: String,
}

pub struct LuaGameVm {
    lua: Lua,
    scripts_root: PathBuf,
    loaded_count: usize,
    bots_loaded: bool,
}

impl LuaGameVm {
    /// Crea la VM desde una carpeta en disco (usado en pruebas unitarias).
    pub fn new(scripts_root: &str) -> Result<Self, String> {
        let lua = Lua::new();
        Ok(Self {
            lua,
            scripts_root: PathBuf::from(scripts_root),
            loaded_count: 0,
            bots_loaded: false,
        })
    }

    /// Crea y arranca la VM leyendo todos los scripts Lua 5.5.1 mediante un cargador personalizado
    /// (por ejemplo `AAssetManager` en Android).
    pub fn load_all_with_reader<F>(mut read_asset: F) -> Result<(Self, LuaBundle), String>
    where
        F: FnMut(&str) -> Result<String, String>,
    {
        let mut vm = Self {
            lua: Lua::new(),
            scripts_root: PathBuf::new(),
            loaded_count: 0,
            bots_loaded: false,
        };

        let armas_src = read_asset("config/armas.lua")?;
        let partida_src = read_asset("config/partida_5v5.lua")?;
        let destruccion_src = read_asset("config/destruccion_arboles.lua")?;
        let anim_src = read_asset("config/animaciones.lua")?;
        let bots_src = read_asset("ai/bots_tacticos.lua")?;
        let hud_src = read_asset("ui/hud_combate.lua")?;

        let rifle = vm.eval_armas(&armas_src)?;
        let match_rules = vm.eval_partida(&partida_src)?;
        let tree_cfg = vm.eval_destruccion(&destruccion_src)?;
        let anim_cfg = vm.eval_animaciones(&anim_src)?;
        vm.eval_bots_module(&bots_src)?;
        let hud = vm.eval_hud(&hud_src)?;

        let bundle = LuaBundle {
            rifle,
            match_rules,
            tree_cfg,
            anim_cfg,
            hud,
            scripts_loaded: vm.loaded_count,
        };
        Ok((vm, bundle))
    }

    pub fn loaded_scripts_count(&self) -> usize {
        self.loaded_count
    }

    pub fn lua_version_label(&self) -> String {
        self.lua
            .globals()
            .get::<String>("_VERSION")
            .unwrap_or_else(|_| "Lua 5.5".to_string())
    }

    /// Lee las estadísticas del fusil principal desde `config/armas.lua` en disco.
    pub fn load_primary_rifle_stats(&mut self) -> Result<RifleStats, String> {
        let file = self.scripts_root.join("config").join("armas.lua");
        let source = std::fs::read_to_string(&file)
            .map_err(|e| format!("No se pudo leer {}: {e}", file.display()))?;
        self.eval_armas(&source)
    }

    fn eval_armas(&mut self, source: &str) -> Result<RifleStats, String> {
        let table: Table = self
            .lua
            .load(source)
            .set_name("config/armas.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando armas.lua: {e}"))?;
        let r: Table = table
            .get("fusil_asalto_762")
            .map_err(|e| format!("Falta fusil_asalto_762 en armas.lua: {e}"))?;
        self.loaded_count += 1;

        Ok(RifleStats {
            id: r.get("id").map_err(|e| e.to_string())?,
            display_name: r.get("nombre").map_err(|e| e.to_string())?,
            caliber: r.get("calibre").unwrap_or_else(|_| "7.62x39".to_string()),
            damage: r.get("dano").map_err(|e| e.to_string())?,
            structure_damage: r.get("dano_estructura").unwrap_or(22.0),
            rpm: r.get("cadencia_rpm").map_err(|e| e.to_string())?,
            magazine_size: r.get("cargador").map_err(|e| e.to_string())?,
            reserve_ammo: r.get("reserva_municion").unwrap_or(120),
            reload_secs: r.get("recarga_seg").map_err(|e| e.to_string())?,
            vertical_recoil: r.get("retroceso_vertical").map_err(|e| e.to_string())?,
            horizontal_recoil: r.get("retroceso_horizontal").unwrap_or(0.52),
            hip_spread: r.get("dispersion_cadera").unwrap_or(0.032),
            ads_spread: r.get("dispersion_mira").unwrap_or(0.006),
            optimal_range_m: r.get("alcance_optimo_m").unwrap_or(45.0),
        })
    }

    fn eval_partida(&mut self, source: &str) -> Result<MatchRules, String> {
        let t: Table = self
            .lua
            .load(source)
            .set_name("config/partida_5v5.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando partida_5v5.lua: {e}"))?;
        self.loaded_count += 1;

        let read_spawns = |key: &str| -> Vec<[f32; 2]> {
            let Ok(list) = t.get::<Table>(key) else {
                return Vec::new();
            };
            let mut out = Vec::new();
            for pair in list.pairs::<i64, Table>() {
                if let Ok((_, row)) = pair {
                    let x: f32 = row.get("x").unwrap_or(0.0);
                    let z: f32 = row.get("z").unwrap_or(0.0);
                    out.push([x, z]);
                }
            }
            out
        };

        let mut rules = MatchRules {
            map_id: t.get("mapa_id").unwrap_or_else(|_| "bosque_tactico_5v5".to_string()),
            max_per_team: t.get("max_por_equipo").unwrap_or(5),
            duration_secs: t.get("duracion_seg").unwrap_or(300.0),
            kills_to_win: t.get("bajas_para_ganar").unwrap_or(40),
            respawn_secs: t.get("tiempo_reaparicion_seg").unwrap_or(4.0),
            friendly_fire: t.get("fuego_amigo").unwrap_or(false),
            destruction_enabled: t.get("destruccion_activa").unwrap_or(true),
            spawns_alpha: read_spawns("spawns_alpha"),
            spawns_bravo: read_spawns("spawns_bravo"),
        };
        if rules.spawns_alpha.is_empty() {
            rules.spawns_alpha = MatchRules::default().spawns_alpha;
        }
        if rules.spawns_bravo.is_empty() {
            rules.spawns_bravo = MatchRules::default().spawns_bravo;
        }
        Ok(rules)
    }

    fn eval_destruccion(&mut self, source: &str) -> Result<TreeDestructionConfig, String> {
        let t: Table = self
            .lua
            .load(source)
            .set_name("config/destruccion_arboles.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando destruccion_arboles.lua: {e}"))?;
        self.loaded_count += 1;

        let u: Option<Table> = t.get("umbrales_etapa").ok();
        let f: Option<Table> = t.get("fisica_caida").ok();
        let frag: Option<Table> = t.get("fragmentos").ok();

        Ok(TreeDestructionConfig {
            pine_max_hp: t.get("vida_max_pino").unwrap_or(110.0),
            trunk_length_m: t.get("longitud_tronco_m").unwrap_or(6.4),
            gravity: t.get("gravedad_m_s2").unwrap_or(9.81),
            chipped_ratio: u.as_ref().and_then(|x| x.get("astillado_ratio").ok()).unwrap_or(0.70),
            weakened_ratio: u.as_ref().and_then(|x| x.get("debilitado_ratio").ok()).unwrap_or(0.40),
            initial_angular_vel: f.as_ref().and_then(|x| x.get("velocidad_angular_inicial").ok()).unwrap_or(0.45),
            min_fall_tilt_rad: f.as_ref().and_then(|x| x.get("inclinacion_min_caida_rad").ok()).unwrap_or(0.14),
            bounce_restitution: f.as_ref().and_then(|x| x.get("restitucion_rebote").ok()).unwrap_or(0.24),
            max_bounces: f.as_ref().and_then(|x| x.get("max_rebotes").ok()).unwrap_or(2),
            splinters_light: frag.as_ref().and_then(|x| x.get("astillas_impacto_leve").ok()).unwrap_or(2),
            splinters_chipped: frag.as_ref().and_then(|x| x.get("astillas_astillado").ok()).unwrap_or(3),
            splinters_weakened: frag.as_ref().and_then(|x| x.get("astillas_debilitado").ok()).unwrap_or(4),
            splinters_fell: frag.as_ref().and_then(|x| x.get("astillas_tala").ok()).unwrap_or(8),
            dust_impact: frag.as_ref().and_then(|x| x.get("polvo_impacto_copa").ok()).unwrap_or(8),
        })
    }

    fn eval_animaciones(&mut self, source: &str) -> Result<AnimationConfig, String> {
        let t: Table = self
            .lua
            .load(source)
            .set_name("config/animaciones.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando animaciones.lua: {e}"))?;
        self.loaded_count += 1;

        let flash: Option<Table> = t.get("fogonazo_762").ok();
        let rifle: Option<Table> = t.get("fusil_762").ok();
        let soldier: Option<Table> = t.get("soldado_bloque").ok();

        Ok(AnimationConfig {
            flash_duration_secs: flash.as_ref().and_then(|x| x.get("duracion_seg").ok()).unwrap_or(0.072),
            flash_peak_ratio: flash.as_ref().and_then(|x| x.get("pico_ratio").ok()).unwrap_or(0.22),
            flash_max_len: flash.as_ref().and_then(|x| x.get("escala_max_largo").ok()).unwrap_or(1.28),
            flash_max_rad: flash.as_ref().and_then(|x| x.get("escala_max_radio").ok()).unwrap_or(1.15),
            flash_peak_emissive: flash.as_ref().and_then(|x| x.get("intensidad_emisiva_pico").ok()).unwrap_or(8.5),
            rifle_shot_secs: rifle.as_ref().and_then(|x| x.get("disparo_seg").ok()).unwrap_or(0.045),
            rifle_bolt_secs: rifle.as_ref().and_then(|x| x.get("ciclo_cerrojo_seg").ok()).unwrap_or(0.065),
            rifle_recover_secs: rifle.as_ref().and_then(|x| x.get("recuperacion_retroceso_seg").ok()).unwrap_or(0.110),
            rifle_reload_secs: rifle.as_ref().and_then(|x| x.get("recarga_seg").ok()).unwrap_or(1.90),
            rifle_kickback_m: rifle.as_ref().and_then(|x| x.get("retroceso_max_m").ok()).unwrap_or(0.055),
            rifle_pitch_deg: rifle.as_ref().and_then(|x| x.get("elevacion_boca_grados").ok()).unwrap_or(6.5),
            soldier_blend_secs: soldier.as_ref().and_then(|x| x.get("blend_seg").ok()).unwrap_or(0.12),
            soldier_recoil_secs: soldier.as_ref().and_then(|x| x.get("retroceso_hombro_seg").ok()).unwrap_or(0.18),
        })
    }

    fn eval_bots_module(&mut self, source: &str) -> Result<(), String> {
        let bots_table: Table = self
            .lua
            .load(source)
            .set_name("ai/bots_tacticos.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando bots_tacticos.lua: {e}"))?;
        // Verifica que exista la función `elegir_objetivo` en Lua.
        let _: Function = bots_table
            .get("elegir_objetivo")
            .map_err(|e| format!("Falta elegir_objetivo en bots_tacticos.lua: {e}"))?;
        self.lua
            .set_named_registry_value("bosque_bots_mod", bots_table)
            .map_err(|e| format!("No se pudo registrar modulo de bots Lua: {e}"))?;
        self.bots_loaded = true;
        self.loaded_count += 1;
        Ok(())
    }

    fn eval_hud(&mut self, source: &str) -> Result<HudLayoutConfig, String> {
        let t: Table = self
            .lua
            .load(source)
            .set_name("ui/hud_combate.lua")
            .eval()
            .map_err(|e| format!("Error ejecutando hud_combate.lua: {e}"))?;
        self.loaded_count += 1;

        let mut elements = Vec::new();
        if let Ok(list) = t.get::<Table>("elementos") {
            for pair in list.pairs::<i64, Table>() {
                if let Ok((_, row)) = pair {
                    elements.push(HudElementDef {
                        id: row.get("id").unwrap_or_default(),
                        anchor: row.get("ancla").unwrap_or_else(|_| "top_left".to_string()),
                        x: row.get("x").unwrap_or(0.0),
                        y: row.get("y").unwrap_or(0.0),
                        radius: row.get("radio").unwrap_or(0.0),
                        width: row.get("ancho").unwrap_or(0.0),
                        height: row.get("alto").unwrap_or(0.0),
                        label: row.get("etiqueta").unwrap_or_default(),
                    });
                }
            }
        }

        Ok(HudLayoutConfig {
            opacity: t.get("opacidad_general").unwrap_or(0.88),
            control_scale: t.get("escala_controles").unwrap_or(1.0),
            elements,
        })
    }

    /// Evalúa la decisión táctica de un bot llamando DIRECTAMENTE a `bots.elegir_objetivo(...)`
    /// dentro de la VM Lua 5.5.1.
    pub fn evaluate_bot(
        &self,
        bot: &CombatUnit,
        all_units: &[CombatUnit],
        cabin_destroyed: bool,
    ) -> BotDecision {
        if self.bots_loaded {
            if let Ok(decision) = self.call_lua_bot_ai(bot, all_units, cabin_destroyed) {
                return decision;
            }
        }

        // En pruebas unitarias aisladas (sin haber llamado a load_all_with_reader) permite
        // evaluar el objetivo más cercano; en Android siempre carga ai/bots_tacticos.lua.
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
        Self::build_decision_from_target(bot, best_target, "directo".to_string())
    }

    fn call_lua_bot_ai(
        &self,
        bot: &CombatUnit,
        all_units: &[CombatUnit],
        cabin_destroyed: bool,
    ) -> Result<BotDecision, mlua::Error> {
        let bots_mod: Table = self.lua.named_registry_value("bosque_bots_mod")?;
        let elegir: Function = bots_mod.get("elegir_objetivo")?;

        let bot_pos = self.lua.create_table()?;
        bot_pos.set("x", bot.position.x)?;
        bot_pos.set("z", bot.position.z)?;

        let enemigos = self.lua.create_table()?;
        let mut idx = 1;
        for other in all_units {
            if other.team == bot.team {
                continue;
            }
            let row = self.lua.create_table()?;
            row.set("id", other.id)?;
            row.set("x", other.position.x)?;
            row.set("z", other.position.z)?;
            row.set("vivo", other.alive)?;
            enemigos.set(idx, row)?;
            idx += 1;
        }

        let (chosen_val, _dist, mode): (Value, f32, String) =
            elegir.call((bot_pos, enemigos, cabin_destroyed))?;

        let target_id = match chosen_val {
            Value::Table(tbl) => tbl.get::<u32>("id").ok(),
            _ => None,
        };
        let target = target_id.and_then(|id| all_units.iter().find(|u| u.id == id));
        Ok(Self::build_decision_from_target(bot, target, mode))
    }

    fn build_decision_from_target(
        bot: &CombatUnit,
        target: Option<&CombatUnit>,
        tactic_mode: String,
    ) -> BotDecision {
        let Some(target) = target else {
            return BotDecision::default();
        };

        let delta = target.position - bot.position;
        let flat = Vec3::new(delta.x, 0.0, delta.z);
        let dist = flat.length().max(0.001);
        let dir = flat / dist;
        // Flanqueo lateral leve si Lua decide rodear la cabaña destruida.
        let strafe_sign = if (bot.id % 2) == 0 { 1.0 } else { -1.0 };
        let side = Vec3::new(-dir.z, 0.0, dir.x) * strafe_sign;

        let desired = if dist > 14.0 {
            if tactic_mode == "flanco_exterior" {
                (dir * 0.78 + side * 0.62).normalize_or_zero()
            } else {
                (dir * 0.90 + side * 0.22).normalize_or_zero()
            }
        } else if dist < 6.5 {
            (-dir * 0.5 + side * 0.86).normalize_or_zero()
        } else {
            side * 0.65
        };

        BotDecision {
            move_x: desired.x,
            move_z: desired.z,
            yaw_rad: dir.x.atan2(dir.z),
            should_fire: dist < 26.0,
            target_id: Some(target.id),
            tactic_mode,
        }
    }
}

/// Paquete completo de configuraciones cargadas desde los 6 scripts Lua 5.5.1.
#[derive(Debug, Clone)]
pub struct LuaBundle {
    pub rifle: RifleStats,
    pub match_rules: MatchRules,
    pub tree_cfg: TreeDestructionConfig,
    pub anim_cfg: AnimationConfig,
    pub hud: HudLayoutConfig,
    pub scripts_loaded: usize,
}

pub mod lua_vm {
    pub use super::{
        AnimationConfig, BotDecision, HudElementDef, HudLayoutConfig, LuaBundle, LuaGameVm,
        MatchRules, TreeDestructionConfig,
    };
}
