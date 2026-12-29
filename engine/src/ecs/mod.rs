//! Estado de partida 5vs5 (Alpha vs Bravo) y estadísticas del arma principal.
//! Diseñado para funcionar offline con bots en Lua 5.5 (Fase 1) y escalar a red en Fase 3.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Team {
    Alpha,
    Bravo,
}

#[derive(Debug, Clone)]
pub struct RifleStats {
    pub id: String,
    pub display_name: String,
    pub damage: f32,
    pub rpm: f32,
    pub magazine_size: u32,
    pub reload_secs: f32,
    pub vertical_recoil: f32,
}

impl Default for RifleStats {
    fn default() -> Self {
        Self {
            id: "fusil_asalto_762".to_string(),
            display_name: "Fusil Asalto 7.62".to_string(),
            damage: 34.0,
            rpm: 600.0,
            magazine_size: 30,
            reload_secs: 2.25,
            vertical_recoil: 1.45,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CombatUnit {
    pub id: u32,
    pub team: Team,
    pub is_player: bool,
    pub position: Vec3,
    pub yaw_rad: f32,
    pub hp: f32,
    pub alive: bool,
    pub ammo: u32,
}

#[derive(Debug, Clone)]
pub struct MatchState {
    pub is_running: bool,
    pub time_remaining_secs: f32,
    pub score_alpha: u32,
    pub score_bravo: u32,
    pub primary_rifle: RifleStats,
    pub units: Vec<CombatUnit>,
}

impl MatchState {
    /// Crea una escaramuza 5vs5 en el claro del bosque:
    /// equipo Alpha en el sur (-Z) y equipo Bravo en el norte (+Z).
    pub fn new_forest_5v5() -> Self {
        let mut units = Vec::with_capacity(10);
        for i in 0..5 {
            units.push(CombatUnit {
                id: i as u32 + 1,
                team: Team::Alpha,
                is_player: i == 0,
                position: Vec3::new(-6.0 + i as f32 * 3.0, 0.0, -18.0),
                yaw_rad: 0.0,
                hp: 100.0,
                alive: true,
                ammo: 30,
            });
            units.push(CombatUnit {
                id: 10 + i as u32 + 1,
                team: Team::Bravo,
                is_player: false,
                position: Vec3::new(-6.0 + i as f32 * 3.0, 0.0, 18.0),
                yaw_rad: std::f32::consts::PI,
                hp: 100.0,
                alive: true,
                ammo: 30,
            });
        }

        Self {
            is_running: true,
            time_remaining_secs: 300.0,
            score_alpha: 0,
            score_bravo: 0,
            primary_rifle: RifleStats::default(),
            units,
        }
    }

    pub fn tick_timers(&mut self, dt_secs: f32) {
        self.time_remaining_secs = (self.time_remaining_secs - dt_secs).max(0.0);
        if self.time_remaining_secs <= 0.0 {
            self.is_running = false;
        }
    }

    pub fn set_player_team(&mut self, team: Team) {
        for u in &mut self.units {
            if u.is_player {
                u.team = team;
            }
        }
    }

    pub fn apply_bot_decision(
        &mut self,
        idx: usize,
        decision: crate::scripting::lua_vm::BotDecision,
        dt_secs: f32,
    ) {
        if let Some(unit) = self.units.get_mut(idx) {
            let speed = 4.2;
            unit.position.x = (unit.position.x + decision.move_x * speed * dt_secs).clamp(-22.0, 22.0);
            unit.position.z = (unit.position.z + decision.move_z * speed * dt_secs).clamp(-22.0, 22.0);
            unit.yaw_rad = decision.yaw_rad;
        }
    }
}
