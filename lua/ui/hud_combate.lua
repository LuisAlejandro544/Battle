-- Layout declarativo del HUD tactil de combate en Lua 5.5.1.
-- El motor Rust lee estas cajas con clay-layout (licencia Zlib) y las dibuja en Vulkan 1.1
-- para lograr latencia tactil minima sin cruzar el puente JNI en cada frame.

local hud = {
  opacidad_general = 0.86,
  escala_controles = 1.0,
  elementos = {
    { id = "joystick_mov",   ancla = "bottom_left",  x = 112, y = -94,  radio = 56, etiqueta = "Mover" },
    { id = "btn_disparar",   ancla = "bottom_right", x = -112,y = -102, radio = 44, etiqueta = "Disparar" },
    { id = "btn_apuntar",    ancla = "bottom_right", x = -194,y = -76,  radio = 30, etiqueta = "Mira" },
    { id = "btn_recargar",   ancla = "bottom_right", x = -182,y = -148, radio = 28, etiqueta = "Recargar" },
    { id = "btn_agacharse",  ancla = "bottom_right", x = -80, y = -186, radio = 27, etiqueta = "Agachar" },
    { id = "btn_saltar",     ancla = "bottom_right", x = -140,y = -212, radio = 27, etiqueta = "Saltar" },
    { id = "marcador_5v5",   ancla = "top_center",   x = 0,   y = 22,   ancho = 260, alto = 40 },
    { id = "minimapa_radar", ancla = "top_left",     x = 44,  y = 18,   ancho = 112, alto = 112 },
  },
}

return hud
