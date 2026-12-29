-- Configuracion de armas en Lua 5.5.1 para Bosque Tactico 5vs5.
-- El motor Rust lee este archivo al iniciar para permitir ajustar balance
-- sin necesidad de recompilar la libreria nativa arm64-v8a.

local armas = {
  fusil_asalto_762 = {
    id = "fusil_asalto_762",
    nombre = "Fusil Asalto 7.62",
    modelo_glb = "models/fusil_asalto_762.glb",
    calibre = "7.62x39",
    dano = 34.0,
    dano_estructura = 22.0,
    cadencia_rpm = 600.0,
    cargador = 30,
    reserva_municion = 120,
    recarga_seg = 2.25,
    retroceso_vertical = 1.45,
    retroceso_horizontal = 0.52,
    dispersion_cadera = 0.032,
    dispersion_mira = 0.006,
    alcance_optimo_m = 45.0,
  },
}

return armas
