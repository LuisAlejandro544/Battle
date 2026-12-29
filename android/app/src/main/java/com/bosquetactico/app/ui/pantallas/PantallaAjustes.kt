package com.bosquetactico.app.ui.pantallas

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.ui.componentes.*
import com.bosquetactico.app.ui.theme.ColoresTacticos

data class DiagnosticoMotor(
    val gpu: String = "Pendiente de abrir partida",
    val apiVulkan: String = "Vulkan 1.1",
    val versionLua: String = "Lua 5.5",
    val scriptsCargados: Int = 0,
    val ultimoError: String = ""
) {
    companion object {
        fun desdeTexto(raw: String): DiagnosticoMotor {
            val p = raw.split("|")
            if (p.size < 5) return DiagnosticoMotor()
            return DiagnosticoMotor(
                gpu = p[0].ifBlank { "Pendiente de abrir partida" },
                apiVulkan = p[1].ifBlank { "Vulkan 1.1" },
                versionLua = p[2].ifBlank { "Lua 5.5" },
                scriptsCargados = p[3].toIntOrNull() ?: 0,
                ultimoError = p[4]
            )
        }
    }
}

/**
 * Pantalla de configuración gráfica Vulkan 1.1, controles táctiles y diagnóstico real del motor Rust.
 */
@Composable
fun PantallaAjustes(
    limiteFps: Int,
    calidadVulkan: Int,
    sensibilidad: Float,
    opacidadHud: Float,
    escalaHud: Float,
    diagnostico: DiagnosticoMotor,
    onCambiarFps: (Int) -> Unit,
    onCambiarCalidad: (Int) -> Unit,
    onCambiarControles: (Float, Float, Float) -> Unit,
    onVolver: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
            .padding(horizontal = 26.dp, vertical = 18.dp)
    ) {
        EncabezadoPantalla(
            titulo = "Ajustes · Vulkan 1.1",
            subtitulo = "Rendimiento arm64-v8a y sensibilidad táctil enviada directo a Rust",
            onVolver = onVolver
        )

        Row(
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(18.dp)
        ) {
            PanelTactico(
                modifier = Modifier
                    .weight(1.1f)
                    .fillMaxHeight()
            ) {
                Text(
                    text = "LÍMITE DE FOTOGRAMAS",
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.0.sp
                )
                Spacer(Modifier.height(6.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf(30, 60, 90).forEach { fps ->
                        BotonTacticoSecundario(
                            texto = "$fps FPS",
                            activo = limiteFps == fps,
                            modifier = Modifier.weight(1f),
                            onClick = { onCambiarFps(fps) }
                        )
                    }
                }

                Spacer(Modifier.height(14.dp))
                Text(
                    text = "CALIDAD DE ESCENA",
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.0.sp
                )
                Spacer(Modifier.height(6.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("Baja", "Media", "Alta").forEachIndexed { idx, label ->
                        BotonTacticoSecundario(
                            texto = label,
                            activo = calidadVulkan == idx,
                            modifier = Modifier.weight(1f),
                            onClick = { onCambiarCalidad(idx) }
                        )
                    }
                }

                Spacer(Modifier.height(14.dp))
                SliderTactico(
                    etiqueta = "Sensibilidad de mira",
                    valorTexto = String.format("%.2f×", sensibilidad),
                    valor = sensibilidad,
                    rango = 0.4f..2.2f,
                    onChange = { onCambiarControles(it, opacidadHud, escalaHud) }
                )
                SliderTactico(
                    etiqueta = "Opacidad del HUD",
                    valorTexto = "${(opacidadHud * 100).toInt()}%",
                    valor = opacidadHud,
                    rango = 0.35f..1.0f,
                    onChange = { onCambiarControles(sensibilidad, it, escalaHud) }
                )
                SliderTactico(
                    etiqueta = "Tamaño de botones",
                    valorTexto = "${(escalaHud * 100).toInt()}%",
                    valor = escalaHud,
                    rango = 0.8f..1.3f,
                    onChange = { onCambiarControles(sensibilidad, opacidadHud, it) }
                )
            }

            PanelTactico(
                modifier = Modifier
                    .weight(0.9f)
                    .fillMaxHeight()
            ) {
                Text(
                    text = "MOTOR NATIVO Y GPU",
                    color = ColoresTacticos.AmbarPrincipal,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.ExtraBold,
                    letterSpacing = 1.1.sp
                )
                Spacer(Modifier.height(10.dp))
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    EtiquetaDato("Arquitectura", "arm64-v8a (64 bits)")
                    EtiquetaDato("GPU detectada", diagnostico.gpu, ColoresTacticos.VerdeOperativo)
                    EtiquetaDato("API gráfica", diagnostico.apiVulkan, ColoresTacticos.AmbarPrincipal)
                    EtiquetaDato("Scripting", "${diagnostico.versionLua} (${diagnostico.scriptsCargados} scripts)")
                    EtiquetaDato("Sin fallbacks", "Solo Rust + Vulkan 1.1", ColoresTacticos.AlphaAzul)
                }

                if (diagnostico.ultimoError.isNotEmpty()) {
                    Spacer(Modifier.height(14.dp))
                    Text(
                        text = "Último aviso: ${diagnostico.ultimoError}",
                        color = ColoresTacticos.BravoRojo,
                        fontSize = 11.sp
                    )
                }
            }
        }
    }
}

@Composable
private fun SliderTactico(
    etiqueta: String,
    valorTexto: String,
    valor: Float,
    rango: ClosedFloatingPointRange<Float>,
    onChange: (Float) -> Unit
) {
    Column {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(etiqueta, color = ColoresTacticos.TextoSecundario, fontSize = 11.sp)
            Text(valorTexto, color = ColoresTacticos.TextoPrincipal, fontSize = 11.sp, fontWeight = FontWeight.Bold)
        }
        Slider(
            value = valor,
            onValueChange = onChange,
            valueRange = rango,
            colors = SliderDefaults.colors(
                thumbColor = ColoresTacticos.AmbarPrincipal,
                activeTrackColor = ColoresTacticos.AmbarPrincipal,
                inactiveTrackColor = ColoresTacticos.BordeSutil
            ),
            modifier = Modifier.height(28.dp)
        )
    }
}
