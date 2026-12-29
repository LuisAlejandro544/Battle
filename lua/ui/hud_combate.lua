-- Layout declarativo del HUD tactil de combate en Lua 5.5.1.
-- El motor Rust lee estas cajas con clay-layout (licencia Zlib) y las dibuja en Vulkan 1.1
-- para lograr latencia tactil minima sin cruzar el puente JNI en cada frame.

local hud = {
  opacidad_general = 0.88,
  escala_controles = 1.0,
  elementos = {
    { id = "joystick_mov",   ancla = "bottom_left",  x = 96,  y = -96,  radio = 64, etiqueta = "Mover" },
    { id = "btn_disparar",   ancla = "bottom_right", x = -98, y = -112, radio = 46, etiqueta = "Disparar" },
    { id = "btn_apuntar",    ancla = "bottom_right", x = -182,y = -76,  radio = 34, etiqueta = "Mira" },
    { id = "btn_recargar",   ancla = "bottom_right", x = -170,y = -156, radio = 30, etiqueta = "Recargar" },
    { id = "btn_agacharse",  ancla = "bottom_right", x = -72, y = -210, radio = 30, etiqueta = "Agachar" },
    { id = "btn_saltar",     ancla = "bottom_right", x = -148,y = -226, radio = 30, etiqueta = "Saltar" },
    { id = "marcador_5v5",   ancla = "top_center",   x = 0,   y = 28,   ancho = 260, alto = 44 },
    { id = "minimapa_radar", ancla = "top_left",     x = 20,  y = 20,   ancho = 120, alto = 120 },
  },
}

return hud
