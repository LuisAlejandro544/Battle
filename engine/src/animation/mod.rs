//! Sistema de animaciones de combate del motor Bosque Táctico 5vs5.
//! Controla el ciclo de vida del fogonazo 3D (`fogonazo_762.glb`), el retroceso
//! y recarga del fusil 7.62, y los estados posturales del soldado bloque.

/// Fotograma evaluado del fogonazo 3D que envuelve la bala al salir del cañón.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MuzzleFlashFrame {
    pub visible: bool,
    pub scale_length: f32,
    pub scale_radius: f32,
    pub roll_rad: f32,
    pub emissive_intensity: f32,
}

/// Controlador procedural del fogonazo sincronizado con los cuadros de `fogonazo_762.glb`.
#[derive(Debug, Clone)]
pub struct MuzzleFlashAnim {
    pub active: bool,
    pub elapsed_secs: f32,
    pub duration_secs: f32,
    pub base_roll_rad: f32,
    pub peak_emissive: f32,
}

impl Default for MuzzleFlashAnim {
    fn default() -> Self {
        Self {
            active: false,
            elapsed_secs: 0.0,
            duration_secs: 0.072, // ~4.3 fotogramas a 60 FPS
            base_roll_rad: 0.0,
            peak_emissive: 8.5,
        }
    }
}

impl MuzzleFlashAnim {
    /// Dispara un nuevo destello girando axialmente el fogonazo para variar cada tiro.
    pub fn trigger(&mut self, shot_index: u32) {
        self.active = true;
        self.elapsed_secs = 0.0;
        // Rotación pseudo-aleatoria determinista basada en el índice de disparo.
        let golden_angle = 2.399_963_2_f32;
        self.base_roll_rad = (shot_index as f32 * golden_angle) % std::f32::consts::TAU;
    }

    /// Avanza el temporizador y desactiva el fogonazo al concluir la ventana de combustión.
    pub fn tick(&mut self, dt_secs: f32) {
        if !self.active || dt_secs <= 0.0 {
            return;
        }
        self.elapsed_secs += dt_secs;
        if self.elapsed_secs >= self.duration_secs {
            self.active = false;
            self.elapsed_secs = self.duration_secs;
        }
    }

    /// Evalúa la curva explosiva: pico rápido (~22% del ciclo) y extinción veloz.
    pub fn sample(&self) -> MuzzleFlashFrame {
        if !self.active || self.duration_secs <= 0.0 {
            return MuzzleFlashFrame {
                visible: false,
                scale_length: 0.0,
                scale_radius: 0.0,
                roll_rad: self.base_roll_rad,
                emissive_intensity: 0.0,
            };
        }

        let t = (self.elapsed_secs / self.duration_secs).clamp(0.0, 1.0);
        let peak_t = 0.22_f32;
        let envelope = if t <= peak_t {
            t / peak_t
        } else {
            ((1.0 - t) / (1.0 - peak_t)).max(0.0).powf(1.35)
        };

        // Parpadeo sutil en los pétalos para dar sensación de ráfaga incandescente.
        let flicker = 0.90 + 0.14 * (t * std::f32::consts::PI * 5.0).sin().abs();

        MuzzleFlashFrame {
            visible: envelope > 0.02,
            scale_length: 1.28 * envelope * flicker,
            scale_radius: 1.15 * envelope,
            roll_rad: self.base_roll_rad + t * 1.08,
            emissive_intensity: self.peak_emissive * envelope * flicker,
        }
    }
}

/// Estados discretos de animación del fusil de asalto 7.62.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponAnimState {
    Reposo,
    Disparo,
    Retroceso,
    CicloCerrojo,
    Recarga,
}

/// Pose calculada del arma para el vértice / nodo raíz en Vulkan 1.1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponPose {
    pub kickback_m: f32,
    pub pitch_deg: f32,
    pub bolt_travel_m: f32,
    pub reload_progress: f32,
}

#[derive(Debug, Clone)]
pub struct WeaponAnimator {
    pub state: WeaponAnimState,
    pub elapsed_secs: f32,
    pub reload_duration_secs: f32,
}

impl Default for WeaponAnimator {
    fn default() -> Self {
        Self {
            state: WeaponAnimState::Reposo,
            elapsed_secs: 0.0,
            reload_duration_secs: 1.90,
        }
    }
}

impl WeaponAnimator {
    pub fn trigger_shot(&mut self) {
        self.state = WeaponAnimState::Disparo;
        self.elapsed_secs = 0.0;
    }

    pub fn trigger_reload(&mut self) {
        self.state = WeaponAnimState::Recarga;
        self.elapsed_secs = 0.0;
    }

    pub fn tick(&mut self, dt_secs: f32) {
        if dt_secs <= 0.0 {
            return;
        }
        self.elapsed_secs += dt_secs;
        match self.state {
            WeaponAnimState::Reposo => {}
            WeaponAnimState::Disparo if self.elapsed_secs >= 0.045 => {
                self.state = WeaponAnimState::CicloCerrojo;
                self.elapsed_secs = 0.0;
            }
            WeaponAnimState::CicloCerrojo if self.elapsed_secs >= 0.065 => {
                self.state = WeaponAnimState::Retroceso;
                self.elapsed_secs = 0.0;
            }
            WeaponAnimState::Retroceso if self.elapsed_secs >= 0.110 => {
                self.state = WeaponAnimState::Reposo;
                self.elapsed_secs = 0.0;
            }
            WeaponAnimState::Recarga if self.elapsed_secs >= self.reload_duration_secs => {
                self.state = WeaponAnimState::Reposo;
                self.elapsed_secs = 0.0;
            }
            _ => {}
        }
    }

    pub fn sample(&self) -> WeaponPose {
        match self.state {
            WeaponAnimState::Reposo => WeaponPose {
                kickback_m: 0.0,
                pitch_deg: 0.0,
                bolt_travel_m: 0.0,
                reload_progress: 0.0,
            },
            WeaponAnimState::Disparo => {
                let t = (self.elapsed_secs / 0.045).clamp(0.0, 1.0);
                WeaponPose {
                    kickback_m: -0.055 * t,
                    pitch_deg: 6.5 * t,
                    bolt_travel_m: -0.042 * t,
                    reload_progress: 0.0,
                }
            }
            WeaponAnimState::CicloCerrojo => {
                let t = (self.elapsed_secs / 0.065).clamp(0.0, 1.0);
                WeaponPose {
                    kickback_m: -0.055 + 0.025 * t,
                    pitch_deg: 6.5 - 3.0 * t,
                    bolt_travel_m: -0.042 * (1.0 - t),
                    reload_progress: 0.0,
                }
            }
            WeaponAnimState::Retroceso => {
                let t = (self.elapsed_secs / 0.110).clamp(0.0, 1.0);
                WeaponPose {
                    kickback_m: -0.030 * (1.0 - t),
                    pitch_deg: 3.5 * (1.0 - t),
                    bolt_travel_m: 0.0,
                    reload_progress: 0.0,
                }
            }
            WeaponAnimState::Recarga => {
                let p = (self.elapsed_secs / self.reload_duration_secs).clamp(0.0, 1.0);
                let tilt = (p * std::f32::consts::PI).sin();
                WeaponPose {
                    kickback_m: -0.015 * tilt,
                    pitch_deg: -14.0 * tilt,
                    bolt_travel_m: if p > 0.72 && p < 0.88 { -0.042 } else { 0.0 },
                    reload_progress: p,
                }
            }
        }
    }
}

/// Estados de locomoción y combate del soldado bloque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoldierAnimState {
    Idle,
    Caminar,
    Apuntar,
    Agacharse,
    RetrocesoHombro,
    Caido,
}

#[derive(Debug, Clone)]
pub struct SoldierAnimator {
    pub state: SoldierAnimState,
    pub previous_state: SoldierAnimState,
    pub elapsed_secs: f32,
    pub blend_weight: f32,
    pub blend_duration_secs: f32,
}

impl Default for SoldierAnimator {
    fn default() -> Self {
        Self {
            state: SoldierAnimState::Idle,
            previous_state: SoldierAnimState::Idle,
            elapsed_secs: 0.0,
            blend_weight: 1.0,
            blend_duration_secs: 0.12,
        }
    }
}

impl SoldierAnimator {
    pub fn set_state(&mut self, next: SoldierAnimState) {
        if self.state == next {
            return;
        }
        self.previous_state = self.state;
        self.state = next;
        self.elapsed_secs = 0.0;
        self.blend_weight = 0.0;
    }

    pub fn trigger_recoil(&mut self) {
        if self.state == SoldierAnimState::Caido {
            return;
        }
        self.set_state(SoldierAnimState::RetrocesoHombro);
    }

    pub fn tick(&mut self, dt_secs: f32) {
        if dt_secs <= 0.0 {
            return;
        }
        self.elapsed_secs += dt_secs;
        if self.blend_duration_secs > 0.0 {
            self.blend_weight = (self.blend_weight + dt_secs / self.blend_duration_secs).min(1.0);
        } else {
            self.blend_weight = 1.0;
        }

        // Tras absorber el golpe en el hombro regresa suavemente al estado previo.
        if self.state == SoldierAnimState::RetrocesoHombro && self.elapsed_secs >= 0.18 {
            let return_to = if self.previous_state == SoldierAnimState::RetrocesoHombro {
                SoldierAnimState::Idle
            } else {
                self.previous_state
            };
            self.set_state(return_to);
        }
    }
}
