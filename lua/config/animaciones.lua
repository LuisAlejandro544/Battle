-- Tiempos y curvas base de animacion para el fogonazo 7.62, fusil y soldado bloque.
-- Solo identificadores ASCII. Compatible con Lua 5.5.1 y glTF 2.0 en Vulkan 1.1.

local Animaciones = {
    fps_referencia = 60,

    fogonazo_762 = {
        archivo_glb = "models/fogonazo_762.glb",
        accion = "fogonazo_disparo",
        duracion_seg = 0.072,
        pico_ratio = 0.22,
        escala_max_largo = 1.28,
        escala_max_radio = 1.15,
        intensidad_emisiva_pico = 8.5,
        rotacion_axial_por_tiro = true,
    },

    fusil_762 = {
        disparo_seg = 0.045,
        ciclo_cerrojo_seg = 0.065,
        recuperacion_retroceso_seg = 0.110,
        recarga_seg = 1.90,
        retroceso_max_m = 0.055,
        elevacion_boca_grados = 6.5,
    },

    soldado_bloque = {
        blend_seg = 0.12,
        retroceso_hombro_seg = 0.18,
        estados = {
            "soldado_idle",
            "soldado_caminar",
            "soldado_apuntar",
            "soldado_agacharse",
            "soldado_retroceso_hombro",
            "soldado_caido",
        },
    },
}

return Animaciones
