-- IA tactica basica para los bots 5vs5 (Lua 5.5.1).
-- Los bots buscan cobertura tras pinos o muros de la cabana y flanquean hacia el claro central.

local bots = {}

function bots.elegir_objetivo(bot_pos, enemigos, cabana_destruida)
  local mejor_dist = math.huge
  local elegido = nil

  for i = 1, #enemigos do
    local e = enemigos[i]
    if e.vivo then
      local dx = e.x - bot_pos.x
      local dz = e.z - bot_pos.z
      local d = math.sqrt(dx * dx + dz * dz)
      if d < mejor_dist then
        mejor_dist = d
        elegido = e
      end
    end
  end

  return elegido, mejor_dist, (cabana_destruida and "flanco_exterior" or "control_cabana")
end

return bots
