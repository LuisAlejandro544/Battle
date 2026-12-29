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

    // 4. Barra superior de marcador 5vs5 (Alpha vs Bravo).
    let sb_w = (width * 0.34).clamp(220.0, 390.0);
    let sb_h = 26.0 * (height / 540.0).clamp(0.85, 1.5);
    let sb_x0 = (width - sb_w) * 0.5;
    let sb_y0 = 14.0;
    push_rect_px(out, px_to_ndc, sb_x0, sb_y0, sb_x0 + sb_w, sb_y0 + sb_h, [0.07, 0.10, 0.08, 0.78 * op]);
    let target = match_state.kills_to_win.max(1) as f32;
    let mid = sb_x0 + sb_w * 0.5;
    let a_fill = (match_state.score_alpha as f32 / target).clamp(0.0, 1.0) * (sb_w * 0.44);
    let b_fill = (match_state.score_bravo as f32 / target).clamp(0.0, 1.0) * (sb_w * 0.44);
    push_rect_px(out, px_to_ndc, mid - a_fill - 4.0, sb_y0 + 4.0, mid - 4.0, sb_y0 + sb_h - 4.0, [0.22, 0.62, 0.88, 0.92]);
    push_rect_px(out, px_to_ndc, mid + 4.0, sb_y0 + 4.0, mid + 4.0 + b_fill, sb_y0 + sb_h - 4.0, [0.88, 0.28, 0.22, 0.92]);
    push_rect_outline(out, px_to_ndc, sb_x0, sb_y0, sb_x0 + sb_w, sb_y0 + sb_h, 1.5, [0.34, 0.44, 0.35, 0.8]);

    // 5. Barra de salud del jugador (junto al centro inferior) y cargador 7.62.
    if let Some(player) = match_state.player_unit() {
        let hp_ratio = (player.hp / 100.0).clamp(0.0, 1.0);
        let bw = (width * 0.22).clamp(150.0, 260.0);
        let bh = 10.0 * (height / 540.0).clamp(0.85, 1.4);
        let bx0 = (width - bw) * 0.5;
        let by0 = height - bh - 28.0;
        push_rect_px(out, px_to_ndc, bx0 - 2.0, by0 - 2.0, bx0 + bw + 2.0, by0 + bh + 2.0, [0.06, 0.08, 0.06, 0.78 * op]);
        let hp_col = if hp_ratio > 0.5 {
            [0.32, 0.78, 0.44, 0.95]
        } else if hp_ratio > 0.25 {
            [0.92, 0.68, 0.22, 0.95]
        } else {
            [0.90, 0.24, 0.20, 0.95]
        };
        push_rect_px(out, px_to_ndc, bx0, by0, bx0 + bw * hp_ratio, by0 + bh, hp_col);

        // Segmentos de cargador 7.62 (30 balas).
        let mag_max = match_state.primary_rifle.magazine_size.max(1);
        let seg_w = bw / mag_max as f32;
        let ay0 = by0 + bh + 6.0;
        for i in 0..mag_max {
            let filled = i < player.ammo;
            let sx0 = bx0 + i as f32 * seg_w + 0.8;
            let sx1 = bx0 + (i + 1) as f32 * seg_w - 0.8;
            let col = if filled {
                [0.92, 0.68, 0.24, 0.90]
            } else {
                [0.24, 0.28, 0.24, 0.45]
            };
            push_rect_px(out, px_to_ndc, sx0, ay0, sx1, ay0 + 6.0, col);
        }
    }

    // 6. Controles táctiles leídos desde `lua/ui/hud_combate.lua`.
    for el in &layout.elements {
        if el.radius <= 0.0 {
            continue;
        }
        let (ex, ey, rad) = resolve_element_px(el, width, height, scale_mul);
        match el.id.as_str() {
            "joystick_mov" => {
                let base_x = if touch.joy_active { touch.joy_origin_px[0] } else { ex };
                let base_y = if touch.joy_active { touch.joy_origin_px[1] } else { ey };
                push_circle_px(out, px_to_ndc, base_x, base_y, rad, 28, [0.08, 0.12, 0.09, 0.36 * op]);
                push_ring_px(out, px_to_ndc, base_x, base_y, rad, 2.2, 32, [0.85, 0.88, 0.80, 0.60 * op]);
                let thumb_x = base_x + touch.joy_dx * rad * 0.58;
                let thumb_y = base_y - touch.joy_dy * rad * 0.58;
                let thumb_col = if touch.joy_active {
                    [0.92, 0.70, 0.26, 0.86 * op]
                } else {
                    [0.78, 0.84, 0.76, 0.58 * op]
                };
                push_circle_px(out, px_to_ndc, thumb_x, thumb_y, rad * 0.38, 22, thumb_col);
            }
            "btn_disparar" => {
                let active = touch.fire_pressed;
                let bg = if active {
                    [0.92, 0.52, 0.14, 0.82 * op]
                } else {
                    [0.86, 0.58, 0.16, 0.48 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 28, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.6, 32, [1.0, 0.82, 0.36, 0.90 * op]);
                // Icono de bala / retícula de disparo.
                let icon_col = [1.0, 0.97, 0.90, 0.95 * op];
                push_ring_px(out, px_to_ndc, ex, ey, rad * 0.42, 2.2, 20, icon_col);
                push_rect_px(out, px_to_ndc, ex - rad * 0.62, ey - 1.5, ex + rad * 0.62, ey + 1.5, icon_col);
                push_rect_px(out, px_to_ndc, ex - 1.5, ey - rad * 0.62, ex + 1.5, ey + rad * 0.62, icon_col);
            }
            "btn_apuntar" => {
                let active = match_state.player_ads;
                let bg = if active {
                    [0.24, 0.64, 0.88, 0.76 * op]
                } else {
                    [0.10, 0.14, 0.11, 0.48 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 24, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 26, [0.82, 0.90, 0.92, 0.82 * op]);
                push_ring_px(out, px_to_ndc, ex, ey, rad * 0.45, 2.0, 18, [0.96, 0.98, 0.96, 0.92 * op]);
                push_circle_px(out, px_to_ndc, ex, ey, rad * 0.14, 10, [0.96, 0.72, 0.24, 0.95 * op]);
            }
            "btn_recargar" => {
                let reloading = match_state.player_unit().is_some_and(|u| u.reload_timer_secs > 0.0);
                let bg = if reloading {
                    [0.88, 0.68, 0.18, 0.72 * op]
                } else {
                    [0.10, 0.14, 0.11, 0.48 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 22, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 24, [0.84, 0.88, 0.80, 0.78 * op]);
                // Icono de cargador rectangular inclinado.
                push_line_px(out, px_to_ndc, ex - rad * 0.22, ey - rad * 0.34, ex + rad * 0.22, ey + rad * 0.34, rad * 0.26, [0.95, 0.96, 0.92, 0.90 * op]);
            }
            "btn_agacharse" => {
                let active = match_state.player_crouching;
                let bg = if active {
                    [0.32, 0.72, 0.46, 0.74 * op]
                } else {
                    [0.10, 0.14, 0.11, 0.48 * op]
                };
                push_circle_px(out, px_to_ndc, ex, ey, rad, 22, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 24, [0.84, 0.88, 0.80, 0.78 * op]);
                // Chevron hacia abajo.
                let col = [0.95, 0.96, 0.92, 0.92 * op];
                push_line_px(out, px_to_ndc, ex - rad * 0.36, ey - rad * 0.12, ex, ey + rad * 0.28, 3.0, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.36, ey - rad * 0.12, ex, ey + rad * 0.28, 3.0, col);
            }
            "btn_saltar" => {
                let bg = [0.10, 0.14, 0.11, 0.48 * op];
                push_circle_px(out, px_to_ndc, ex, ey, rad, 22, bg);
                push_ring_px(out, px_to_ndc, ex, ey, rad, 2.0, 24, [0.84, 0.88, 0.80, 0.78 * op]);
                // Chevron hacia arriba.
                let col = [0.95, 0.96, 0.92, 0.92 * op];
                push_line_px(out, px_to_ndc, ex - rad * 0.36, ey + rad * 0.16, ex, ey - rad * 0.26, 3.0, col);
                push_line_px(out, px_to_ndc, ex + rad * 0.36, ey + rad * 0.16, ex, ey - rad * 0.26, 3.0, col);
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
