//! Sistema de destrucción modular para árboles con buena forma y paneles de la cabaña.
//! Permite dañar el tronco/copa de un pino o derribar paredes, ventanas y techo por separado.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    PineTree,
    CabinWall,
    CabinRoof,
    SandbagCover,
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
}

#[derive(Debug, Clone)]
pub struct DebrisChunk {
    pub position: Vec3,
    pub velocity: Vec3,
    pub life_secs: f32,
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
            });
        }

        world
    }

    /// Aplica daño al objeto. Devuelve `true` si se destruyó en este impacto y genera fragmentos.
    pub fn damage_prop(&mut self, prop_id: u32, amount: f32) -> bool {
        let Some(prop) = self.props.iter_mut().find(|p| p.id == prop_id && !p.destroyed) else {
            return false;
        };
        prop.hp = (prop.hp - amount).max(0.0);
        if prop.hp <= 0.0 {
            prop.destroyed = true;
            let origin = prop.position;
            for i in 0..6 {
                let angle = i as f32 * 1.047;
                self.debris.push(DebrisChunk {
                    position: origin + Vec3::new(0.0, 1.2, 0.0),
                    velocity: Vec3::new(angle.cos() * 3.5, 4.2, angle.sin() * 3.5),
                    life_secs: 2.5,
                });
            }
            return true;
        }
        false
    }

    /// Actualiza física balística simple de astillas y escombros en el cliente.
    pub fn update_debris(&mut self, dt_secs: f32) {
        for chunk in &mut self.debris {
            chunk.velocity.y -= 9.81 * dt_secs;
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
