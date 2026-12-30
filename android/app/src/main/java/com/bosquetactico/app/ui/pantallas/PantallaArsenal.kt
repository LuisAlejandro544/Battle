package com.bosquetactico.app.ui.pantallas

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.R
import com.bosquetactico.app.ui.componentes.*
import com.bosquetactico.app.ui.theme.ColoresTacticos

data class InfoArmaLua(
    val nombre: String = "Fusil Asalto 7.62",
    val calibre: String = "7.62x39",
    val dano: Int = 34,
    val rpm: Int = 600,
    val cargador: Int = 30,
    val reserva: Int = 120,
    val recargaSeg: String = "2.25",
    val retroceso: String = "1.45",
    val alcanceM: Int = 45,
    val precisionMira: String = "0.006"
) {
    companion object {
        fun desdeTexto(raw: String): InfoArmaLua {
            val p = raw.split("|")
            if (p.size < 10) return InfoArmaLua()
            return InfoArmaLua(
                nombre = p[0].ifBlank { "Fusil Asalto 7.62" },
                calibre = p[1].ifBlank { "7.62x39" },
                dano = p[2].toIntOrNull() ?: 34,
                rpm = p[3].toIntOrNull() ?: 600,
                cargador = p[4].toIntOrNull() ?: 30,
                reserva = p[5].toIntOrNull() ?: 120,
                recargaSeg = p[6].ifBlank { "2.25" },
                retroceso = p[7].ifBlank { "1.45" },
                alcanceM = p[8].toIntOrNull() ?: 45,
                precisionMira = p[9].ifBlank { "0.006" }
            )
        }
    }
}

private enum class VistaModelo(val etiqueta: String, val drawableRes: Int, val nota: String) {
    FUSIL("Fusil", R.drawable.render_fusil_762, "Fusil principal · Vista 1.ª y 3.ª persona"),
    FOGONAZO("Fogonazo", R.drawable.render_fogonazo, "Destello emisivo anclado al cañón"),
    SOLDADO("Soldado", R.drawable.render_soldado, "Operador bloque Alpha / Bravo"),
    PINO("Pino", R.drawable.render_pino_danado, "Tala progresiva con muesca y caída"),
    CABANA("Cabaña", R.drawable.render_cabana, "Estructura central destructible")
}

/**
 * Pantalla de arsenal con renders transparentes sobre fondo táctico oscuro,
 * pestañas limpias en una sola línea y todas las estadísticas visibles sin recortes.
 */
@Composable
fun PantallaArsenal(
    arma: InfoArmaLua,
    onVolver: () -> Unit
) {
    var vistaActual by remember { mutableStateOf(VistaModelo.FUSIL) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.displayCutout)
                .padding(horizontal = 24.dp, vertical = 16.dp)
        ) {
            EncabezadoPantalla(
                titulo = "Arsenal",
                subtitulo = "Inspección de equipo y estadísticas de combate",
                onVolver = onVolver
            )

            Row(
                modifier = Modifier.fillMaxSize(),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                PanelTactico(
                    modifier = Modifier
                        .weight(1.28f)
                        .fillMaxHeight()
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .clip(formaBisel(6.dp))
                            .background(
                                Brush.radialGradient(
                                    listOf(Color(0xFF203025), Color(0xFF101712))
                                )
                            )
                            .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(6.dp)),
                        contentAlignment = Alignment.Center
                    ) {
                        Image(
                            painter = painterResource(vistaActual.drawableRes),
                            contentDescription = vistaActual.etiqueta,
                            contentScale = ContentScale.Fit,
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(16.dp)
                        )
                        Text(
                            text = vistaActual.nota,
                            color = ColoresTacticos.TextoSecundario,
                            fontSize = 10.sp,
                            modifier = Modifier
                                .align(Alignment.BottomStart)
                                .padding(8.dp)
                                .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.80f))
                                .padding(horizontal = 8.dp, vertical = 3.dp)
                        )
                    }

                    Spacer(Modifier.height(10.dp))

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        VistaModelo.entries.forEach { vista ->
                            BotonTacticoSecundario(
                                texto = vista.etiqueta,
                                activo = vistaActual == vista,
                                altura = 36.dp,
                                paddingHorizontal = 6.dp,
                                modifier = Modifier.weight(1f),
                                onClick = { vistaActual = vista }
                            )
                        }
                    }
                }

                PanelTactico(
                    modifier = Modifier
                        .weight(0.92f)
                        .fillMaxHeight()
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = arma.nombre.uppercase(),
                                color = ColoresTacticos.AmbarPrincipal,
                                fontSize = 16.sp,
                                fontWeight = FontWeight.Black,
                                letterSpacing = 1.0.sp,
                                maxLines = 1
                            )
                            Text(
                                text = "Calibre ${arma.calibre} · ${arma.cargador} / ${arma.reserva}",
                                color = ColoresTacticos.TextoSecundario,
                                fontSize = 11.sp
                            )
                        }

                        BarraEstadistica("Daño base", "${arma.dano} HP", arma.dano / 50f, ColoresTacticos.BravoRojo)
                        BarraEstadistica("Cadencia", "${arma.rpm} RPM", arma.rpm / 900f, ColoresTacticos.AmbarPrincipal)
                        BarraEstadistica("Alcance", "${arma.alcanceM} m", arma.alcanceM / 70f, ColoresTacticos.AlphaAzul)
                        BarraEstadistica("Cargador", "${arma.cargador} balas", arma.cargador / 45f, ColoresTacticos.VerdeOperativo)

                        Spacer(Modifier.height(2.dp))

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            MiniStatCaja("Recarga", "${arma.recargaSeg}s", Modifier.weight(1f))
                            MiniStatCaja("Retroceso", arma.retroceso, Modifier.weight(1f))
                            MiniStatCaja("Dispersión", arma.precisionMira, Modifier.weight(1f))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MiniStatCaja(titulo: String, valor: String, modifier: Modifier = Modifier) {
    val forma = formaBisel(5.dp)
    Column(
        modifier = modifier
            .clip(forma)
            .background(ColoresTacticos.FondoPanel.copy(alpha = 0.85f))
            .border(1.dp, ColoresTacticos.BordeSutil, forma)
            .padding(horizontal = 6.dp, vertical = 7.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        Text(
            text = titulo.uppercase(),
            color = ColoresTacticos.TextoApagado,
            fontSize = 9.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1
        )
        Text(
            text = valor,
            color = ColoresTacticos.TextoPrincipal,
            fontSize = 12.sp,
            fontWeight = FontWeight.Black,
            maxLines = 1
        )
    }
}
