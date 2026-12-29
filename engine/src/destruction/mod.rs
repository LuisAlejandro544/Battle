//! Sistema de destrucción modular para árboles con física de tala realista y paneles de cabaña.
//! Los pinos progresan por etapas visibles (Intacto -> Astillado -> Debilitado -> Cayendo -> Caido)
//! usando torque gravitatorio en bisagra, rebote contra el suelo y cobertura táctica final.

use std::f32::consts::FRAC_PI_2;
use glam::Vec3;

const GRAVITY: f32 = 9.81;
const PINE_LENGTH_M: f32 = 6.4;
const DEFAULT_RESTITUTION: f32 = 0.24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    PineTree,
    CabinWall,
    CabinRoof,
    SandbagCover,
}

/// Etapas progresivas de deterioro estructural de un árbol impactado por munición 7.62.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeDamageStage {
    Intacto,
    Astillado,
    Debilitado,
    Cayendo,
    Caido,
}

/// Estado físico y visual del tronco cuando recibe impactos direccionales.
#[derive(Debug, Clone)]
pub struct TreePhysicsState {
    pub stage: TreeDamageStage,
    /// Dirección horizontal unitaria (XZ) hacia la que cede e inclina el árbol.
    pub fall_dir_xz: Vec3,
    /// Ángulo actual de inclinación desde la vertical (0 = recto, PI/2 = horizontal en suelo).
    pub tilt_rad: f32,
    pub angular_vel: f32,
    pub bounce_count: u8,
    pub sway_amp: f32,
    pub sway_phase: f32,
    pub branches_broken: u32,
    pub creak_triggered: bool,
    pub cover_ready: bool,
    /// Permite alternar al modelo con muesca CSG (`arbol_pino_danado.glb`).
    pub use_damaged_mesh: bool,
}

impl Default for TreePhysicsState {
    fn default() -> Self {
        Self {
            stage: TreeDamageStage::Intacto,
            fall_dir_xz: Vec3::new(1.0, 0.0, 0.0),
            tilt_rad: 0.0,
            angular_vel: 0.0,
            bounce_count: 0,
            sway_amp: 0.0,
            sway_phase: 0.0,
            branches_broken: 0,
            creak_triggered: false,
            cover_ready: false,
            use_damaged_mesh: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DestructibleProp {
    pub id: u32,
    pub kind: PropKind,
    pub name: String,
    pub position: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub destroyed: bool,
    pub tree_state: Option<TreePhysicsState>,
}

#[derive(Debug, Clone)]
pub struct DebrisChunk {
    pub position: Vec3,
    pub velocity: Vec3,
    pub life_secs: f32,
    pub is_splinter: bool,
}

#[derive(Debug, Default)]
pub struct DestructibleWorld {
    pub props: Vec<DestructibleProp>,
    pub debris: Vec<DebrisChunk>,
}

impl DestructibleWorld {
    /// Pobla el claro central con la cabaña modular y los pinos del perímetro.
    pub fn spawn_forest_clearing() -> Self {
        let mut world = Self::default();
        let cabin_parts = [
            (1, PropKind::CabinWall, "muro_front_izq", Vec3::new(-1.85, 1.8, -2.5), 140.0),
            (2, PropKind::CabinWall, "muro_front_der", Vec3::new(1.85, 1.8, -2.5), 140.0),
            (3, PropKind::CabinWall, "muro_tras_izq", Vec3::new(-1.42, 1.8, 2.5), 140.0),
            (4, PropKind::CabinWall, "muro_tras_der", Vec3::new(1.42, 1.8, 2.5), 140.0),
            (5, PropKind::CabinWall, "muro_oeste", Vec3::new(-3.0, 1.8, 0.0), 160.0),
            (6, PropKind::CabinWall, "muro_este", Vec3::new(3.0, 1.8, 0.0), 160.0),
            (7, PropKind::CabinRoof, "aguada_sur", Vec3::new(0.0, 3.9, -1.4), 190.0),
            (8, PropKind::CabinRoof, "aguada_norte", Vec3::new(0.0, 3.9, 1.4), 190.0),
        ];

        for (id, kind, name, pos, hp) in cabin_parts {
            world.props.push(DestructibleProp {
                id,
                kind,
                name: name.to_string(),
                position: pos,
                hp,
                max_hp: hp,
                destroyed: false,
                tree_state: None,
            });
        }

        let pines = [
            (-12.0, -10.0), (-15.0, -2.0), (-11.0, 8.0), (-16.0, 14.0),
            (11.0, -12.0), (15.0, -4.0), (12.0, 9.0), (17.0, 13.0),
        ];
        for (i, (x, z)) in pines.iter().enumerate() {
            world.props.push(DestructibleProp {
                id: 100 + i as u32,
                kind: PropKind::PineTree,
                name: format!("pino_{i}"),
                position: Vec3::new(*x, 0.0, *z),
                hp: 110.0,
                max_hp: 110.0,
                destroyed: false,
                tree_state: Some(TreePhysicsState::default()),
            });
        }

        world
    }

    /// Aplica daño sin vector direccional explícito (usa +X por compatibilidad).
    pub fn damage_prop(&mut self, prop_id: u32, amount: f32) -> bool {
        self.damage_prop_directional(prop_id, amount, Vec3::new(1.0, 0.0, 0.0))
    }

    /// Aplica daño direccional: los pinos se astillan, crujen, se inclinan lejos del tiro y caen.
    /// Devuelve `true` cuando el objeto alcanza 0 HP en este impacto.
    pub fn damage_prop_directional(&mut self, prop_id: u32, amount: f32, shot_dir_xz: Vec3) -> bool {
        if amount <= 0.0 {
            return false;
        }
        let dir_flat = Vec3::new(shot_dir_xz.x, 0.0, shot_dir_xz.z);
        let dir_norm = if dir_flat.length_squared() > 1e-6 {
            dir_flat.normalize()
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };

        let mut spawn_splinters: Option<(Vec3, usize, Vec3)> = None;
        let mut spawn_collapse: Option<Vec3> = None;
        let mut destroyed_now = false;

        if let Some(prop) = self.props.iter_mut().find(|p| p.id == prop_id && !p.destroyed) {
            prop.hp = (prop.hp - amount).max(0.0);
            let ratio = if prop.max_hp > 0.0 { prop.hp / prop.max_hp } else { 0.0 };

            if prop.kind == PropKind::PineTree {
                let ts = prop.tree_state.get_or_insert_with(TreePhysicsState::default);
                ts.fall_dir_xz = dir_norm;
                ts.sway_amp = (ts.sway_amp + 0.035).min(0.11);

                if ratio <= 0.0 {
                    prop.destroyed = true;
                    ts.stage = TreeDamageStage::Cayendo;
                    ts.use_damaged_mesh = true;
                    ts.creak_triggered = true;
                    ts.branches_broken = ts.branches_broken.saturating_add(2);
                    ts.angular_vel = ts.angular_vel.max(0.45);
                    if ts.tilt_rad < 0.14 {
                        ts.tilt_rad = 0.14;
                    }
                    spawn_splinters = Some((prop.position, 8, dir_norm));
                    destroyed_now = true;
                } else if ratio < 0.40 {
                    if ts.stage != TreeDamageStage::Debilitado {
                        ts.creak_triggered = true;
                        ts.branches_broken = ts.branches_broken.saturating_add(1);
                    }
                    ts.stage = TreeDamageStage::Debilitado;
                    ts.use_damaged_mesh = true;
                    // Inclinación permanente progresiva entre ~8° y ~19° antes de ceder.
                    let lean = 0.14 + (0.40 - ratio) * 0.48;
                    ts.tilt_rad = ts.tilt_rad.max(lean);
                    spawn_splinters = Some((prop.position, 4, dir_norm));
                } else if ratio < 0.70 {
                    if ts.stage == TreeDamageStage::Intacto {
                        ts.branches_broken = ts.branches_broken.saturating_add(1);
                    }
                    ts.stage = TreeDamageStage::Astillado;
                    spawn_splinters = Some((prop.position, 3, dir_norm));
                } else {
                    spawn_splinters = Some((prop.position, 2, dir_norm));
                }
            } else if prop.hp <= 0.0 {
                prop.destroyed = true;
                spawn_collapse = Some(prop.position);
                destroyed_now = true;
            }
        }

        if let Some((origin, count, dir)) = spawn_splinters {
            self.emit_splinters(origin, count, dir);
        }
        if let Some(origin) = spawn_collapse {
            for i in 0..6 {
                let angle = i as f32 * 1.047;
                self.debris.push(DebrisChunk {
                    position: origin + Vec3::new(0.0, 1.2, 0.0),
                    velocity: Vec3::new(angle.cos() * 3.5, 4.2, angle.sin() * 3.5),
                    life_secs: 2.5,
                    is_splinter: false,
                });
            }
        }

        destroyed_now
    }

    fn emit_splinters(&mut self, origin: Vec3, count: usize, fall_dir: Vec3) {
        let side = Vec3::new(-fall_dir.z, 0.0, fall_dir.x);
        for i in 0..count {
            let spread = (i as f32 - (count as f32 - 1.0) * 0.5) * 0.9;
            let vel = (-fall_dir * 2.2) + side * spread + Vec3::new(0.0, 2.8 + (i % 3) as f32 * 0.65, 0.0);
            self.debris.push(DebrisChunk {
                position: origin + Vec3::new(0.0, 1.15, 0.0),
                velocity: vel,
                life_secs: 1.8,
                is_splinter: true,
            });
        }
    }

    /// Actualiza física balística de astillas y torque gravitatorio de árboles cayendo.
    pub fn update_debris(&mut self, dt_secs: f32) {
        if dt_secs <= 0.0 {
            return;
        }

        let mut impact_dust: Vec<Vec3> = Vec::new();
        for prop in &mut self.props {
            let Some(ts) = prop.tree_state.as_mut() else {
                continue;
            };

            match ts.stage {
                TreeDamageStage::Astillado | TreeDamageStage::Debilitado => {
                    if ts.sway_amp > 0.001 {
                        ts.sway_phase += dt_secs * 14.0;
                        ts.sway_amp *= (1.0 - dt_secs * 2.8).max(0.0);
                    }
                }
                TreeDamageStage::Cayendo => {
                    // Torque gravitatorio de varilla rígida con bisagra en el tocón:
                    // alpha = (3/2) * (g / L) * sin(theta)
                    let alpha = 1.5 * (GRAVITY / PINE_LENGTH_M) * ts.tilt_rad.max(0.08).sin();
                    ts.angular_vel += alpha * dt_secs;
                    ts.tilt_rad += ts.angular_vel * dt_secs;

                    if ts.tilt_rad >= FRAC_PI_2 {
                        ts.tilt_rad = FRAC_PI_2;
                        if ts.bounce_count == 0 {
                            impact_dust.push(prop.position + ts.fall_dir_xz * (PINE_LENGTH_M * 0.62));
                        }
                        if ts.bounce_count < 2 && ts.angular_vel.abs() > 0.35 {
                            ts.angular_vel = -ts.angular_vel * DEFAULT_RESTITUTION;
                            ts.bounce_count += 1;
                        } else {
                            ts.angular_vel = 0.0;
                            ts.stage = TreeDamageStage::Caido;
                            ts.cover_ready = true;
                        }
                    }
                }
                TreeDamageStage::Intacto | TreeDamageStage::Caido => {}
            }
        }

        // Levanta partículas de tierra y hojas cuando la copa golpea el suelo.
        for pos in impact_dust {
            for i in 0..8 {
                let angle = i as f32 * 0.785;
                self.debris.push(DebrisChunk {
                    position: Vec3::new(pos.x, 0.35, pos.z),
                    velocity: Vec3::new(angle.cos() * 2.8, 2.4 + (i % 2) as f32 * 0.9, angle.sin() * 2.8),
                    life_secs: 1.6,
                    is_splinter: true,
                });
            }
        }

        for chunk in &mut self.debris {
            chunk.velocity.y -= GRAVITY * dt_secs;
            chunk.position += chunk.velocity * dt_secs;
            if chunk.position.y < 0.1 {
                chunk.position.y = 0.1;
                chunk.velocity.y *= -0.35;
                chunk.velocity.x *= 0.7;
                chunk.velocity.z *= 0.7;
            }
            chunk.life_secs -= dt_secs;
        }
        self.debris.retain(|c| c.life_secs > 0.0);
    }
}
