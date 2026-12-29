-- Reglas de la escaramuza 5vs5 en el mapa Bosque Tactico (Lua 5.5.1).

local partida = {
  mapa_id = "bosque_tactico_5v5",
  mapa_glb = "models/mapa_bosque_5v5.glb",
  max_por_equipo = 5,
  duracion_seg = 300,
  bajas_para_ganar = 40,
  tiempo_reaparicion_seg = 4.0,
  fuego_amigo = false,
  destruccion_activa = true,
  spawns_alpha = {
    { x = -6.0, z = -18.0 },
    { x = -3.0, z = -17.0 },
    { x =  0.0, z = -18.5 },
    { x =  3.0, z = -17.0 },
    { x =  6.0, z = -18.0 },
  },
  spawns_bravo = {
    { x = -6.0, z = 18.0 },
    { x = -3.0, z = 17.0 },
    { x =  0.0, z = 18.5 },
    { x =  3.0, z = 17.0 },
    { x =  6.0, z = 18.0 },
  },
}

return partida
