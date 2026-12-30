//! Generador de geometría 2D para el HUD táctil renderizado dentro de Vulkan 1.1.
//! Lee sus anclas, posiciones y radios DIRECTAMENTE desde `lua/ui/hud_combate.lua`
//! y comparte las mismas áreas de toque con el gestor multitáctil de Android.

use bytemuck::{Pod, Zeroable};
use std::f32::consts::TAU;

use crate::destruction::{DestructibleWorld, TreeDamageStage};
use crate::ecs::{MatchState, Team};
use crate::scripting::lua_vm::{HudElementDef, HudLayoutConfig};

/// Vértice 2D en NDC (-1..1) consumido por `engine/shaders/hud.vert`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable)]
pub struct Vertex2D {
    pub pos: [f32; 2],
    pub color: [f32; 4],
}

/// Estado instantáneo del control táctil enviado desde Kotlin (`SurfaceView.onTouchEvent`).
#[derive(Debug, Clone, Default)]
pub struct TouchHudState {
    pub joy_active: bool,
    pub joy_pointer: Option<i32>,
    pub joy_origin_px: [f32; 2],
    pub joy_dx: f32, // -1..1 derecha
    pub joy_dy: f32, // -1..1 arriba
    pub look_pointer: Option<i32>,
    pub look_last_px: [f32; 2],
    pub fire_pointer: Option<i32>,
    pub fire_last_px: [f32; 2],
    pub fire_pressed: bool,
    pub opacity: f32,
    pub scale: f32,
}

impl TouchHudState {
    pub fn with_defaults() -> Self {
        Self {
            opacity: 0.88,
            scale: 1.0,
            ..Default::default()
        }
    }
}

/// Calcula el centro en píxeles de un elemento declarado en `lua/ui/hud_combate.lua`.
/// Escala automáticamente con la altura del teléfono usando referencia horizontal de 720p.
pub fn resolve_element_px(el: &HudElementDef, width: f32, height: f32, scale_mul: f32) -> (f32, f32, f32) {
    let ref_scale = (height / 420.0).clamp(0.85, 2.8) * scale_mul.clamp(0.75, 1.35);
    let (ax, ay) = match el.anchor.as_str() {
        "bottom_left" => (0.0, height),
        "bottom_right" => (width, height),
        "top_center" => (width * 0.5, 0.0),
        "top_right" => (width, 0.0),
        _ => (0.0, 0.0),
    };
    let cx = ax + el.x * ref_scale;
    let cy = ay + el.y * ref_scale;
    let rad = el.radius * ref_scale;
    (cx, cy, rad)
}

/// Verifica si un toque en píxeles cae sobre un control circular definido por Lua.
pub fn hit_test_circle(
    layout: &HudLayoutConfig,
    id: &str,
    px: f32,
    py: f32,
    width: f32,
    height: f32,
    scale_mul: f32,
) -> Option<(f32, f32, f32)> {
    let el = layout.elements.iter().find(|e| e.id == id)?;
    let (cx, cy, rad) = resolve_element_px(el, width, height, scale_mul);
    let hit_r = rad * 1.18;
    let dx = px - cx;
    let dy = py - cy;
    if dx * dx + dy * dy <= hit_r * hit_r {
        Some((cx, cy, rad))
    } else {
        None
    }
}

/// Construye los vértices 2D del HUD táctico en Vulkan 1.1 para el frame actual.
pub fn build_hud_vertices(
    width: f32,
    height: f32,
    layout: &HudLayoutConfig,
    touch: &TouchHudState,
    match_state: &MatchState,
    world: &DestructibleWorld,
    out: &mut Vec<Vertex2D>,
) {
    out.clear();
    if width < 1.0 || height < 1.0 {
        return;
    }

    let op = touch.opacity.clamp(0.25, 1.0);
    let scale_mul = touch.scale.clamp(0.75, 1.35);

    let px_to_ndc = |x: f32, y: f32| -> [f32; 2] {
        [(x / width) * 2.0 - 1.0, (y / height) * 2.0 - 1.0]
    };

    // 1. Viñeta roja suave en bordes al recibir daño.
    if match_state.damage_vignette > 0.01 {
        let a = (match_state.damage_vignette * 0.42).min(0.45);
        let red = [0.85, 0.12, 0.08, a];
        let clear = [0.85, 0.12, 0.08, 0.0];
        let t = height * 0.22;
        push_grad_rect(out, px_to_ndc, 0.0, 0.0, width, t, red, clear, true);
        push_grad_rect(out, px_to_ndc, 0.0, height - t, width, height, clear, red, true);
        push_grad_rect(out, px_to_ndc, 0.0, 0.0, t, height, red, clear, false);
        push_grad_rect(out, px_to_ndc, width - t, 0.0, width, height, clear, red, false);
    }

    // 2. Retícula central dinámica + hitmarker.
    let cx = width * 0.5;
    let cy = height * 0.5;
    let gap = if match_state.player_ads {
        3.5
    } else {
        8.0 + match_state.weapon_spread_bloom * 120.0
    };
    let len = if match_state.player_ads { 8.0 } else { 11.0 };
    let th = 1.6;
    let cross_col = if match_state.player_ads {
        [0.98, 0.78, 0.28, 0.92]
    } else {
        [0.95, 0.97, 0.92, 0.85]
    };
    push_rect_px(out, px_to_ndc, cx - gap - len, cy - th * 0.5, cx - gap, cy + th * 0.5, cross_col);
    push_rect_px(out, px_to_ndc, cx + gap, cy - th * 0.5, cx + gap + len, cy + th * 0.5, cross_col);
    push_rect_px(out, px_to_ndc, cx - th * 0.5, cy - gap - len, cx + th * 0.5, cy - gap, cross_col);
    push_rect_px(out, px_to_ndc, cx - th * 0.5, cy + gap, cx + th * 0.5, cy + gap + len, cross_col);
    push_rect_px(out, px_to_ndc, cx - 1.5, cy - 1.5, cx + 1.5, cy + 1.5, [0.95, 0.72, 0.22, 0.9]);

    if match_state.hitmarker_secs > 0.01 {
        let hm_col = if match_state.hitmarker_kill {
            [0.95, 0.22, 0.16, 0.96]
        } else {
            [1.0, 0.96, 0.82, 0.95]
        };
        let d0 = 7.0;
        let d1 = 17.0;
        push_line_px(out, px_to_ndc, cx - d1, cy - d1, cx - d0, cy - d0, 2.6, hm_col);
        push_line_px(out, px_to_ndc, cx + d1, cy - d1, cx + d0, cy - d0, 2.6, hm_col);
        push_line_px(out, px_to_ndc, cx - d1, cy + d1, cx - d0, cy + d0, 2.6, hm_col);
        push_line_px(out, px_to_ndc, cx + d1, cy + d1, cx + d0, cy + d0, 2.6, hm_col);
    }

    // 3. Minimapa radar real (top_left desde Lua).
    if let Some(el) = layout.elements.iter().find(|e| e.id == "minimapa_radar") {
        let (mx, my, _) = resolve_element_px(el, width, height, scale_mul);
        let rs = (height / 420.0).clamp(0.85, 2.2) * scale_mul;
        let size = el.width.max(96.0) * rs * 0.78;
        let x0 = mx.max(12.0);
        let y0 = my.max(12.0);
        let x1 = x0 + size;
        let y1 = y0 + size;

        push_rect_px(out, px_to_ndc, x0, y0, x1, y1, [0.06, 0.09, 0.07, 0.72 * op]);
        push_rect_outline(out, px_to_ndc, x0, y0, x1, y1, 1.8, [0.35, 0.48, 0.36, 0.85 * op]);

        let world_to_map = |wx: f32, wz: f32| -> (f32, f32) {
            let u = (wx / 48.0 + 0.5).clamp(0.04, 0.96);
            let v = (0.5 - wz / 48.0).clamp(0.04, 0.96);
            (x0 + u * size, y0 + v * size)
        };

        // Cabaña central.
        let (cbx0, cby0) = world_to_map(-3.5, 3.0);
        let (cbx1, cby1) = world_to_map(3.5, -3.0);
        push_rect_px(out, px_to_ndc, cbx0, cby0, cbx1, cby1, [0.58, 0.40, 0.24, 0.88 * op]);

        // Pinos vivos / debilitados.
        for prop in &world.props {
            if let Some(ts) = &prop.tree_state {
                if ts.stage == TreeDamageStage::Caido {
                    continue;
                }
                let (tx, ty) = world_to_map(prop.position.x, prop.position.z);
                let col = match ts.stage {
                    TreeDamageStage::Debilitado | TreeDamageStage::Cayendo => [0.85, 0.65, 0.20, 0.85 * op],
                    _ => [0.22, 0.56, 0.26, 0.85 * op],
                };
                push_circle_px(out, px_to_ndc, tx, ty, 3.2 * rs.sqrt(), 10, col);
            }
        }

        // Combatientes Alpha y Bravo.
        for u in &match_state.units {
            if !u.alive {
                continue;
            }
            let (ux, uy) = world_to_map(u.position.x, u.position.z);
            if u.is_player {
                let fx = u.yaw_rad.sin();
                let fz = -u.yaw_rad.cos();
                let rx = -fz;
                let ry = fx;
                let s = 6.5 * rs.sqrt();
                let p0 = px_to_ndc(ux + fx * s, uy + fz * s);
                let p1 = px_to_ndc(ux - fx * s * 0.6 + rx * s * 0.55, uy - fz * s * 0.6 + ry * s * 0.55);
                let p2 = px_to_ndc(ux - fx * s * 0.6 - rx * s * 0.55, uy - fz * s * 0.6 - ry * s * 0.55);
                let col = [0.98, 0.82, 0.30, 0.98];
                out.push(Vertex2D { pos: p0, color: col });
                out.push(Vertex2D { pos: p1, color: col });
                out.push(Vertex2D { pos: p2, color: col });
            } else {
                let col = if u.team == Team::Alpha {
                    [0.24, 0.64, 0.92, 0.92 * op]
                } else {
                    [0.92, 0.30, 0.24, 0.92 * op]
                };
                push_circle_px(out, px_to_ndc, ux, uy, 3.8 * rs.sqrt(), 10, col);
            }
        }
    }

    // 4 y 5. El marcador 5vs5 y el panel inferior de HP/cargador 7.62 se dibujan ahora
    // directamente en Jetpack Compose (PantallaPartida.kt) para garantizar alineación
    // exacta con las cifras en cualquier densidad DPI y recorte de cámara.

    // 6. Controles táctiles rediseñados (leídos desde `lua/ui/hud_combate.lua`).
    for el in &layout.elements {
        if el.radius <= 0.0 {
            continue;
        }
        let (ex, ey, rad) = resolve_element_px(el, width, height, scale_mul);
        match el.id.as_str() {
            "joystick_mov" => {
                let base_x = if touch.joy_active { touch.joy_origin_px[0] } else { ex };
                let base_y = if touch.joy_active { touch.joy_origin_px[1] } else { ey };
                let ring_col = if touch.joy_active {
                    [0.94, 0.74, 0.30, 0.78 * op]
                } else {
                    [0.82, 0.88, 0.82, 0.46 * op]
                };
                // Base radial limpia + anillo interior sutil + marcas cardinales.
                push_circle_px(out, px_to_ndc, base_x, base_y, rad, 32, [0.06, 0.10, 0.07, 0.34 * op]);
                push_ring_px(out, px_to_ndc, base_x, base_y, rad, 2.0, 32, ring_col);
                push_ring_px(out, px_to_ndc, base_x, base_y, rad * 0.56, 1.2, 24, [0.85, 0.90, 0.85, 0.22 * op]);
                let tick = rad * 0.14;
                let tick_col = [0.90, 0.94, 0.88, 0.50 * op];
                push_line_px(out, px_to_ndc, base_x, base_y - rad + 2.0, base_x, base_y - rad + 2.0 + tick, 2.0, tick_col);
                push_line_px(out, px_to_ndc, base_x, base_y + rad - 2.0, base_x, base_y + rad - 2.0 - tick, 2.0, tick_col);
                push_line_px(out, px_to_ndc, base_x - rad + 2.0, base_y, base_x - rad + 2.0 + tick, base_y, 2.0, tick_col);
                push_line_px(out, px_to_ndc, base_x + rad - 2.0, base_y, base_x + rad - 2.0 - tick, base_y, 2.0, tick_col);

                let thumb_x = base_x + touch.joy_dx * rad * 0.66;
                let thumb_y = base_y - touch.joy_dy * rad * 0.66;
                if touch.joy_active && (touch.joy_dx.abs() > 0.05 || touch.joy_dy.abs() > 0.05) {
                    push_line_px(out, px_to_ndc, base_x, base_y, thumb_x, thumb_y, 3.0, [0.94, 0.72, 0.26, 0.50 * op]);
                }
                let thumb_col = if touch.joy_active {
                    [0.95, 0.72, 0.26, 0.90 * op]
                } else {
                    [0.82, 0.86, 0.80, 0.62 * op]
                };
                push_circle_px(out, px_to_ndc, thumb_x, thumb_y, rad * 0.34, 24, thumb_col);
                push_ring_px(out, px_to_ndc, thumb_x, thumb_y, rad * 0.34, 1.8, 24, [1.0, 0.98, 0.92, 0.72 * op]);
            }
            "btn_disparar" => {
                let active = touch.fire_pressed;
                let bg = if active {
                    [0.94, 0.48, 0.14, 0.88 * op]
                } else {
                    [0.88, 0.58, 0.16, 0.56 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 32, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.8, 32, [1.0, 0.86, 0.44, 0.95 * op]);
                if active {
                    push_ring_px(out, px_to_ndc, ex, ey, rad * 1.12, 2.2, 32, [1.0, 0.74, 0.28, 0.55 * op]);
                }
                // Icono nítido de cartucho/bala inclinada 45° hacia arriba-derecha.
                let col = [1.0, 0.97, 0.90, 0.98 * op];
                let d = 0.707_106_77_f32; // cos/sin 45°
                let px_rot = |u: f32, v: f32| -> (f32, f32) {
                    (ex + (u * d - v * d) * rad, ey - (u * d + v * d) * rad)
                };
                // Casquillo rectangular.
                let c0 = px_rot(-0.40, -0.14);
                let c1 = px_rot(0.06, -0.14);
                let c2 = px_rot(0.06, 0.14);
                let c3 = px_rot(-0.40, 0.14);
                push_tri_px(out, &px_to_ndc, c0, c1, c2, col);
                push_tri_px(out, &px_to_ndc, c0, c2, c3, col);
                // Ranura de culote en la base del casquillo.
                let r0 = px_rot(-0.48, -0.16);
                let r1 = px_rot(-0.42, -0.16);
                let r2 = px_rot(-0.42, 0.16);
                let r3 = px_rot(-0.48, 0.16);
                push_tri_px(out, &px_to_ndc, r0, r1, r2, col);
                push_tri_px(out, &px_to_ndc, r0, r2, r3, col);
                // Ojiva puntiaguda.
                let t0 = px_rot(0.10, -0.13);
                let t1 = px_rot(0.48, 0.0);
                let t2 = px_rot(0.10, 0.13);
                push_tri_px(out, &px_to_ndc, t0, t1, t2, col);
            }
            "btn_apuntar" => {
                let active = match_state.player_ads;
                let bg = if active {
                    [0.20, 0.58, 0.84, 0.80 * op]
                } else {
                    [0.06, 0.10, 0.08, 0.56 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 28, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 28, [0.80, 0.90, 0.94, 0.82 * op]);
                // Icono táctico de mira óptica con muescas externas y centro abierto.
                let col = [0.96, 0.98, 0.96, 0.95 * op];
                let r_scope = rad * 0.44;
                push_ring_px(out, px_to_ndc, ex, ey, r_scope, 2.4, 24, col);
                push_line_px(out, px_to_ndc, ex - rad * 0.66, ey, ex - rad * 0.24, ey, 2.2, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.24, ey, ex + rad * 0.66, ey, 2.2, col);
                push_line_px(out, px_to_ndc, ex, ey - rad * 0.66, ex, ey - rad * 0.24, 2.2, col);
                push_line_px(out, px_to_ndc, ex, ey + rad * 0.24, ex, ey + rad * 0.66, 2.2, col);
            }
            "btn_recargar" => {
                let reloading = match_state.player_unit().is_some_and(|u| u.reload_timer_secs > 0.0);
                let bg = if reloading {
                    [0.86, 0.62, 0.16, 0.78 * op]
                } else {
                    [0.06, 0.10, 0.08, 0.56 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 28, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 28, [0.86, 0.90, 0.82, 0.82 * op]);
                // Icono universal de RECARGA: dos flechas circulares enfrentadas + punta triangular.
                let col = [0.98, 0.98, 0.94, 0.96 * op];
                let r_arc = rad * 0.46;
                let thickness = (rad * 0.11).max(2.4);
                let spin = if reloading {
                    match_state.player_unit().map(|u| u.reload_timer_secs * 6.0).unwrap_or(0.0)
                } else {
                    0.0
                };
                // Arco superior (de 200° a 345° en pantalla).
                let a1s = 3.45 + spin;
                let a1e = 5.95 + spin;
                push_arc_px(out, &px_to_ndc, ex, ey, r_arc, thickness, a1s, a1e, 10, col);
                let tip1 = (ex + a1e.cos() * r_arc, ey + a1e.sin() * r_arc);
                let t1_back = (ex + (a1e - 0.52).cos() * (r_arc + rad * 0.19), ey + (a1e - 0.52).sin() * (r_arc + rad * 0.19));
                let t1_in = (ex + (a1e - 0.52).cos() * (r_arc - rad * 0.17), ey + (a1e - 0.52).sin() * (r_arc - rad * 0.17));
                push_tri_px(out, &px_to_ndc, tip1, t1_back, t1_in, col);

                // Arco inferior (de 20° a 165° en pantalla).
                let a2s = 0.30 + spin;
                let a2e = 2.80 + spin;
                push_arc_px(out, &px_to_ndc, ex, ey, r_arc, thickness, a2s, a2e, 10, col);
                let tip2 = (ex + a2e.cos() * r_arc, ey + a2e.sin() * r_arc);
                let t2_back = (ex + (a2e - 0.52).cos() * (r_arc + rad * 0.19), ey + (a2e - 0.52).sin() * (r_arc + rad * 0.19));
                let t2_in = (ex + (a2e - 0.52).cos() * (r_arc - rad * 0.17), ey + (a2e - 0.52).sin() * (r_arc - rad * 0.17));
                push_tri_px(out, &px_to_ndc, tip2, t2_back, t2_in, col);
            }
            "btn_agacharse" => {
                let active = match_state.player_crouching;
                let bg = if active {
                    [0.26, 0.68, 0.42, 0.78 * op]
                } else {
                    [0.06, 0.10, 0.08, 0.56 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 26, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 26, [0.86, 0.90, 0.82, 0.80 * op]);
                // Icono claro de AGACHARSE: silueta táctica agachada + línea de suelo.
                let col = [0.96, 0.97, 0.93, 0.95 * op];
                // Cabeza.
                push_circle_px(out, px_to_ndc, ex - rad * 0.06, ey - rad * 0.28, rad * 0.13, 12, col);
                // Torso inclinado.
                push_line_px(out, px_to_ndc, ex - rad * 0.08, ey - rad * 0.12, ex + rad * 0.10, ey + rad * 0.12, rad * 0.14, col);
                // Pierna flexionada / rodilla al frente.
                push_line_px(out, px_to_ndc, ex - rad * 0.18, ey + rad * 0.12, ex + rad * 0.16, ey + rad * 0.12, rad * 0.12, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.14, ey + rad * 0.12, ex + rad * 0.18, ey + rad * 0.34, rad * 0.11, col);
                // Pie trasero / base de suelo.
                push_line_px(out, px_to_ndc, ex - rad * 0.24, ey + rad * 0.16, ex - rad * 0.26, ey + rad * 0.34, rad * 0.10, col);
                push_line_px(out, px_to_ndc, ex - rad * 0.42, ey + rad * 0.44, ex + rad * 0.42, ey + rad * 0.44, 2.0, [0.85, 0.88, 0.80, 0.68 * op]);
            }
            "btn_saltar" => {
                let bg = [0.06, 0.10, 0.08, 0.56 * op];
                push_circle_px(out, px_to_ndc, ex, ey, rad, 26, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 26, [0.86, 0.90, 0.82, 0.80 * op]);
                // Icono claro de SALTAR: doble flecha ascendente sobre barra de impulso.
                let col = [0.96, 0.97, 0.93, 0.95 * op];
                let th = (rad * 0.11).max(2.6);
                push_line_px(out, px_to_ndc, ex - rad * 0.34, ey - rad * 0.04, ex, ey - rad * 0.34, th, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.34, ey - rad * 0.04, ex, ey - rad * 0.34, th, col);
                push_line_px(out, px_to_ndc, ex - rad * 0.28, ey + rad * 0.22, ex, ey - rad * 0.06, th * 0.88, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.28, ey + rad * 0.22, ex, ey - rad * 0.06, th * 0.88, col);
                push_line_px(out, px_to_ndc, ex - rad * 0.36, ey + rad * 0.42, ex + rad * 0.36, ey + rad * 0.42, 2.0, [0.85, 0.88, 0.80, 0.68 * op]);
            }
            _ => {}
        }
    }
}

fn push_rect_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: [f32; 4],
) {
    let a = to_ndc(x0, y0);
    let b = to_ndc(x1, y0);
    let c = to_ndc(x1, y1);
    let d = to_ndc(x0, y1);
    out.extend_from_slice(&[
        Vertex2D { pos: a, color },
        Vertex2D { pos: b, color },
        Vertex2D { pos: c, color },
        Vertex2D { pos: a, color },
        Vertex2D { pos: c, color },
        Vertex2D { pos: d, color },
    ]);
}

fn push_grad_rect(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    c0: [f32; 4],
    c1: [f32; 4],
    vertical: bool,
) {
    let a = to_ndc(x0, y0);
    let b = to_ndc(x1, y0);
    let c = to_ndc(x1, y1);
    let d = to_ndc(x0, y1);
    let (ca, cb, cc, cd) = if vertical {
        (c0, c0, c1, c1)
    } else {
        (c0, c1, c1, c0)
    };
    out.extend_from_slice(&[
        Vertex2D { pos: a, color: ca },
        Vertex2D { pos: b, color: cb },
        Vertex2D { pos: c, color: cc },
        Vertex2D { pos: a, color: ca },
        Vertex2D { pos: c, color: cc },
        Vertex2D { pos: d, color: cd },
    ]);
}

fn push_rect_outline(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    t: f32,
    color: [f32; 4],
) {
    push_rect_px(out, &to_ndc, x0, y0, x1, y0 + t, color);
    push_rect_px(out, &to_ndc, x0, y1 - t, x1, y1, color);
    push_rect_px(out, &to_ndc, x0, y0, x0 + t, y1, color);
    push_rect_px(out, &to_ndc, x1 - t, y0, x1, y1, color);
}

fn push_line_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: f32,
    color: [f32; 4],
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let nx = -dy / len * thickness * 0.5;
    let ny = dx / len * thickness * 0.5;
    let a = to_ndc(x0 + nx, y0 + ny);
    let b = to_ndc(x1 + nx, y1 + ny);
    let c = to_ndc(x1 - nx, y1 - ny);
    let d = to_ndc(x0 - nx, y0 - ny);
    out.extend_from_slice(&[
        Vertex2D { pos: a, color },
        Vertex2D { pos: b, color },
        Vertex2D { pos: c, color },
        Vertex2D { pos: a, color },
        Vertex2D { pos: c, color },
        Vertex2D { pos: d, color },
    ]);
}

fn push_circle_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    cx: f32,
    cy: f32,
    r: f32,
    segs: usize,
    color: [f32; 4],
) {
    let center = to_ndc(cx, cy);
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * TAU;
        let p0 = to_ndc(cx + a0.cos() * r, cy + a0.sin() * r);
        let p1 = to_ndc(cx + a1.cos() * r, cy + a1.sin() * r);
        out.extend_from_slice(&[
            Vertex2D { pos: center, color },
            Vertex2D { pos: p0, color },
            Vertex2D { pos: p1, color },
        ]);
    }
}

fn push_ring_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    cx: f32,
    cy: f32,
    r: f32,
    t: f32,
    segs: usize,
    color: [f32; 4],
) {
    let ri = (r - t * 0.5).max(0.5);
    let ro = r + t * 0.5;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * TAU;
        let c0 = a0.cos();
        let s0 = a0.sin();
        let c1 = a1.cos();
        let s1 = a1.sin();
        let pi0 = to_ndc(cx + c0 * ri, cy + s0 * ri);
        let po0 = to_ndc(cx + c0 * ro, cy + s0 * ro);
        let po1 = to_ndc(cx + c1 * ro, cy + s1 * ro);
        let pi1 = to_ndc(cx + c1 * ri, cy + s1 * ri);
        out.extend_from_slice(&[
            Vertex2D { pos: pi0, color },
            Vertex2D { pos: po0, color },
            Vertex2D { pos: po1, color },
            Vertex2D { pos: pi0, color },
            Vertex2D { pos: po1, color },
            Vertex2D { pos: pi1, color },
        ]);
    }
}

fn push_tri_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    color: [f32; 4],
) {
    out.extend_from_slice(&[
        Vertex2D { pos: to_ndc(p0.0, p0.1), color },
        Vertex2D { pos: to_ndc(p1.0, p1.1), color },
        Vertex2D { pos: to_ndc(p2.0, p2.1), color },
    ]);
}

#[allow(clippy::too_many_arguments)]
fn push_arc_px(
    out: &mut Vec<Vertex2D>,
    to_ndc: impl Fn(f32, f32) -> [f32; 2],
    cx: f32,
    cy: f32,
    r: f32,
    t: f32,
    a_start: f32,
    a_end: f32,
    segs: usize,
    color: [f32; 4],
) {
    if segs == 0 {
        return;
    }
    let ri = (r - t * 0.5).max(0.5);
    let ro = r + t * 0.5;
    let span = a_end - a_start;
    for i in 0..segs {
        let a0 = a_start + (i as f32 / segs as f32) * span;
        let a1 = a_start + ((i + 1) as f32 / segs as f32) * span;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        let pi0 = to_ndc(cx + c0 * ri, cy + s0 * ri);
        let po0 = to_ndc(cx + c0 * ro, cy + s0 * ro);
        let po1 = to_ndc(cx + c1 * ro, cy + s1 * ro);
        let pi1 = to_ndc(cx + c1 * ri, cy + s1 * ri);
        out.extend_from_slice(&[
            Vertex2D { pos: pi0, color },
            Vertex2D { pos: po0, color },
            Vertex2D { pos: po1, color },
            Vertex2D { pos: pi0, color },
            Vertex2D { pos: po1, color },
            Vertex2D { pos: pi1, color },
        ]);
    }
}

