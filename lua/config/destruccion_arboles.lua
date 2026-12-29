-- Configuracion de destruccion progresiva realista para arboles de bosque (Lua 5.5.1).
-- Solo identificadores ASCII. El motor Rust lee estos umbrales al iniciar el mapa 5vs5.

local DestruccionArboles = {
    vida_max_pino = 110.0,
    longitud_tronco_m = 6.4,
    gravedad_m_s2 = 9.81,

    umbrales_etapa = {
        astillado_ratio = 0.70,   -- Entre 70% y 40%: astillas, vibracion y primera rama rota
        debilitado_ratio = 0.40,  -- Menos de 40%: muesca profunda, inclinacion fija y crujido
    },

    fisica_caida = {
        velocidad_angular_inicial = 0.45,
        inclinacion_min_caida_rad = 0.14,
        restitucion_rebote = 0.24,
        max_rebotes = 2,
        cobertura_al_caer = true,
    },

    fragmentos = {
        astillas_impacto_leve = 2,
        astillas_astillado = 3,
        astillas_debilitado = 4,
        astillas_tala = 8,
        polvo_impacto_copa = 8,
        probabilidad_rama_rota = 0.35,
    },
}

return DestruccionArboles
