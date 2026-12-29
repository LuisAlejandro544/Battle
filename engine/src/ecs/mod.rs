//! Estado de partida 5vs5 (Alpha vs Bravo), estadísticas del fusil desde Lua 5.5.1,
//! jugador en primera persona, trazadoras balísticas y bucle de combate con bots.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Team {
    Alpha,
    Bravo,
}

impl Team {
    pub fn opposite(self) -> Self {
        match self {
            Team::Alpha => Team::Bravo,
            Team::Bravo => Team::Alpha,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Team::Alpha => "Alpha",
            Team::Bravo => "Bravo",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RifleStats {
    pub id: String,
    pub display_name: String,
    pub caliber: String,
    pub damage: f32,
    pub structure_damage: f32,
    pub rpm: f32,
    pub magazine_size: u32,
    pub reserve_ammo: u32,
    pub reload_secs: f32,
    pub vertical_recoil: f32,
    pub horizontal_recoil: f32,
    pub hip_spread: f32,
    pub ads_spread: f32,
    pub optimal_range_m: f32,
}

impl Default for RifleStats {
    fn default() -> Self {
        Self {
            id: "fusil_asalto_762".to_string(),
            display_name: "Fusil Asalto 7.62".to_string(),
            caliber: "7.62x39".to_string(),
            damage: 34.0,
            structure_damage: 22.0,
            rpm: 600.0,
            magazine_size: 30,
            reserve_ammo: 120,
            reload_secs: 2.25,
            vertical_recoil: 1.45,
            horizontal_recoil: 0.52,
            hip_spread: 0.032,
            ads_spread: 0.006,
            optimal_range_m: 45.0,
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
    pub pitch_rad: f32,
    pub hp: f32,
    pub alive: bool,
    pub respawn_timer_secs: f32,
    pub ammo: u32,
    pub reserve_ammo: u32,
    pub fire_cooldown_secs: f32,
    pub reload_timer_secs: f32,
    pub hit_flash_secs: f32,
    pub walk_phase: f32,
    pub muzzle_flash_secs: f32,
    pub kills: u32,
    pub deaths: u32,
}

/// Trazadora visual luminosa para disparos 7.62 (jugador y bots).
#[derive(Debug, Clone)]
pub struct BulletTracer {
    pub start: Vec3,
    pub end: Vec3,
    pub life_secs: f32,
    pub max_life_secs: f32,
    pub is_player_shot: bool,
}

#[derive(Debug, Clone)]
pub struct MatchState {
    pub is_running: bool,
    pub time_remaining_secs: f32,
    pub match_duration_secs: f32,
    pub kills_to_win: u32,
    pub respawn_secs: f32,
    pub score_alpha: u32,
    pub score_bravo: u32,
    pub primary_rifle: RifleStats,
    pub units: Vec<CombatUnit>,
    pub tracers: Vec<BulletTracer>,
    pub player_team: Team,
    pub player_ads: bool,
    pub player_crouching: bool,
    pub player_vel_y: f32,
    pub player_grounded: bool,
    pub player_bob_phase: f32,
    pub hitmarker_secs: f32,
    pub hitmarker_kill: bool,
    pub damage_vignette: f32,
    pub weapon_spread_bloom: f32,
    pub camera_recoil_pitch: f32,
    pub spawns_alpha: Vec<[f32; 2]>,
    pub spawns_bravo: Vec<[f32; 2]>,
    pub match_over_winner: Option<Team>,
}

impl MatchState {
    /// Crea una escaramuza 5vs5 en el claro del bosque:
    /// equipo Alpha en el sur (-Z) y equipo Bravo en el norte (+Z).
    pub fn new_forest_5v5() -> Self {
        let spawns_alpha = vec![
            [-6.0, -18.0],
            [-3.0, -17.0],
            [0.0, -18.5],
            [3.0, -17.0],
            [6.0, -18.0],
        ];
        let spawns_bravo = vec![
            [-6.0, 18.0],
            [-3.0, 17.0],
            [0.0, 18.5],
            [3.0, 17.0],
            [6.0, 18.0],
        ];
        let rifle = RifleStats::default();
        let mut state = Self {
            is_running: true,
            time_remaining_secs: 300.0,
            match_duration_secs: 300.0,
            kills_to_win: 40,
            respawn_secs: 4.0,
            score_alpha: 0,
            score_bravo: 0,
            primary_rifle: rifle,
            units: Vec::with_capacity(10),
            tracers: Vec::new(),
            player_team: Team::Alpha,
            player_ads: false,
            player_crouching: false,
            player_vel_y: 0.0,
            player_grounded: true,
            player_bob_phase: 0.0,
            hitmarker_secs: 0.0,
            hitmarker_kill: false,
            damage_vignette: 0.0,
            weapon_spread_bloom: 0.0,
            camera_recoil_pitch: 0.0,
            spawns_alpha,
            spawns_bravo,
            match_over_winner: None,
        };
        state.rebuild_units();
        state
    }

    pub fn rebuild_units(&mut self) {
        self.units.clear();
        let mag = self.primary_rifle.magazine_size;
        let res = self.primary_rifle.reserve_ammo;

        for i in 0..5 {
            let sa = self.spawns_alpha.get(i).copied().unwrap_or([-6.0 + i as f32 * 3.0, -18.0]);
            let sb = self.spawns_bravo.get(i).copied().unwrap_or([-6.0 + i as f32 * 3.0, 18.0]);

            let alpha_is_player = self.player_team == Team::Alpha && i == 2;
            let bravo_is_player = self.player_team == Team::Bravo && i == 2;

            self.units.push(CombatUnit {
                id: i as u32 + 1,
                team: Team::Alpha,
                is_player: alpha_is_player,
                position: Vec3::new(sa[0], 0.0, sa[1]),
                yaw_rad: 0.0, // Mira hacia +Z (el claro central y Bravo)
                pitch_rad: 0.0,
                hp: 100.0,
                alive: true,
                respawn_timer_secs: 0.0,
                ammo: mag,
                reserve_ammo: res,
                fire_cooldown_secs: 0.0,
                reload_timer_secs: 0.0,
                hit_flash_secs: 0.0,
                walk_phase: i as f32 * 1.1,
                muzzle_flash_secs: 0.0,
                kills: 0,
                deaths: 0,
            });
            self.units.push(CombatUnit {
                id: 10 + i as u32 + 1,
                team: Team::Bravo,
                is_player: bravo_is_player,
                position: Vec3::new(sb[0], 0.0, sb[1]),
                yaw_rad: std::f32::consts::PI, // Mira hacia -Z (el claro central y Alpha)
                pitch_rad: 0.0,
                hp: 100.0,
                alive: true,
                respawn_timer_secs: 0.0,
                ammo: mag,
                reserve_ammo: res,
                fire_cooldown_secs: 0.0,
                reload_timer_secs: 0.0,
                hit_flash_secs: 0.0,
                walk_phase: i as f32 * 0.9,
                muzzle_flash_secs: 0.0,
                kills: 0,
                deaths: 0,
            });
        }
    }

    pub fn spawn_position_for(&self, team: Team, unit_id: u32) -> Vec3 {
        let slot = ((unit_id.saturating_sub(1)) % 5) as usize;
        let list = match team {
            Team::Alpha => &self.spawns_alpha,
            Team::Bravo => &self.spawns_bravo,
        };
        let p = list.get(slot).copied().unwrap_or([0.0, if team == Team::Alpha { -18.0 } else { 18.0 }]);
        Vec3::new(p[0], 0.0, p[1])
    }

    pub fn player_index(&self) -> Option<usize> {
        self.units.iter().position(|u| u.is_player)
    }

    pub fn player_unit(&self) -> Option<&CombatUnit> {
        self.units.iter().find(|u| u.is_player)
    }

    pub fn player_eye_height(&self) -> f32 {
        if self.player_crouching { 1.08 } else { 1.60 }
    }

    /// Vector frontal unitario según yaw/pitch (convención yaw=0 -> +Z).
    pub fn view_forward(yaw_rad: f32, pitch_rad: f32) -> Vec3 {
        let cp = pitch_rad.cos();
        Vec3::new(yaw_rad.sin() * cp, pitch_rad.sin(), yaw_rad.cos() * cp).normalize_or_zero()
    }

    pub fn tick_timers(&mut self, dt_secs: f32) {
        if self.is_running {
            self.time_remaining_secs = (self.time_remaining_secs - dt_secs).max(0.0);
            if self.time_remaining_secs <= 0.0 {
                self.is_running = false;
                self.match_over_winner = if self.score_alpha > self.score_bravo {
                    Some(Team::Alpha)
                } else if self.score_bravo > self.score_alpha {
                    Some(Team::Bravo)
                } else {
                    None
                };
            }
        }

        self.hitmarker_secs = (self.hitmarker_secs - dt_secs).max(0.0);
        self.damage_vignette = (self.damage_vignette - dt_secs * 1.9).max(0.0);
        self.weapon_spread_bloom = (self.weapon_spread_bloom - dt_secs * 0.14).max(0.0);
        self.camera_recoil_pitch = (self.camera_recoil_pitch - dt_secs * 0.18).max(0.0);

        for u in &mut self.units {
            u.fire_cooldown_secs = (u.fire_cooldown_secs - dt_secs).max(0.0);
            u.hit_flash_secs = (u.hit_flash_secs - dt_secs).max(0.0);
            u.muzzle_flash_secs = (u.muzzle_flash_secs - dt_secs).max(0.0);

            if u.reload_timer_secs > 0.0 {
                u.reload_timer_secs = (u.reload_timer_secs - dt_secs).max(0.0);
                if u.reload_timer_secs <= 0.0 {
                    let needed = self.primary_rifle.magazine_size.saturating_sub(u.ammo);
                    let take = needed.min(u.reserve_ammo);
                    u.ammo += take;
                    u.reserve_ammo = u.reserve_ammo.saturating_sub(take);
                    // Si es bot, siempre mantiene munición operativa.
                    if !u.is_player && u.reserve_ammo < self.primary_rifle.magazine_size {
                        u.reserve_ammo = self.primary_rifle.reserve_ammo;
                    }
                }
            }
        }

        // Respawn de unidades caídas.
        let mag = self.primary_rifle.magazine_size;
        let res = self.primary_rifle.reserve_ammo;
        for idx in 0..self.units.len() {
            if !self.units[idx].alive {
                self.units[idx].respawn_timer_secs -= dt_secs;
                if self.units[idx].respawn_timer_secs <= 0.0 {
                    let team = self.units[idx].team;
                    let uid = self.units[idx].id;
                    let spawn = self.spawn_position_for(team, uid);
                    let u = &mut self.units[idx];
                    u.alive = true;
                    u.hp = 100.0;
                    u.position = spawn;
                    u.yaw_rad = if team == Team::Alpha { 0.0 } else { std::f32::consts::PI };
                    u.pitch_rad = 0.0;
                    u.ammo = mag;
                    u.reserve_ammo = res;
                    u.reload_timer_secs = 0.0;
                    u.hit_flash_secs = 0.0;
                }
            }
        }

        // Avanza trazadoras visuales.
        for tr in &mut self.tracers {
            tr.life_secs -= dt_secs;
        }
        self.tracers.retain(|t| t.life_secs > 0.0);
    }

    pub fn set_player_team(&mut self, team: Team) {
        self.player_team = team;
        self.score_alpha = 0;
        self.score_bravo = 0;
        self.time_remaining_secs = self.match_duration_secs;
        self.match_over_winner = None;
        self.is_running = true;
        self.tracers.clear();
        self.rebuild_units();
    }

    pub fn add_kill(&mut self, attacker_idx: Option<usize>, victim_idx: usize) {
        let victim_team = self.units[victim_idx].team;
        self.units[victim_idx].alive = false;
        self.units[victim_idx].hp = 0.0;
        self.units[victim_idx].deaths += 1;
        self.units[victim_idx].respawn_timer_secs = self.respawn_secs;

        if let Some(aidx) = attacker_idx {
            self.units[aidx].kills += 1;
        }

        match victim_team.opposite() {
            Team::Alpha => {
                self.score_alpha += 1;
                if self.score_alpha >= self.kills_to_win {
                    self.is_running = false;
                    self.match_over_winner = Some(Team::Alpha);
                }
            }
            Team::Bravo => {
                self.score_bravo += 1;
                if self.score_bravo >= self.kills_to_win {
                    self.is_running = false;
                    self.match_over_winner = Some(Team::Bravo);
                }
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
            let speed = if decision.tactic_mode == "flanco_exterior" { 4.4 } else { 3.7 };
            let nx = unit.position.x + decision.move_x * speed * dt_secs;
            let nz = unit.position.z + decision.move_z * speed * dt_secs;
            unit.position.x = nx.clamp(-21.5, 21.5);
            unit.position.z = nz.clamp(-21.5, 21.5);
            unit.yaw_rad = decision.yaw_rad;

            let move_mag = (decision.move_x * decision.move_x + decision.move_z * decision.move_z).sqrt();
            if move_mag > 0.05 {
                unit.walk_phase += dt_secs * 8.5 * move_mag;
            }
        }
    }

    /// Resuelve separación simple entre unidades y paredes intactas de la cabaña central.
    pub fn resolve_movement_collisions(&mut self, cabin_center_blocked: bool) {
        if cabin_center_blocked {
            for u in &mut self.units {
                if !u.alive {
                    continue;
                }
                let hx = 3.55;
                let hz = 3.0;
                if u.position.x.abs() < hx && u.position.z.abs() < hz {
                    let dx = hx - u.position.x.abs();
                    let dz = hz - u.position.z.abs();
                    if dx < dz {
                        u.position.x = if u.position.x >= 0.0 { hx } else { -hx };
                    } else {
                        u.position.z = if u.position.z >= 0.0 { hz } else { -hz };
                    }
                }
            }
        }
    }
}
