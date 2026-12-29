package com.bosquetactico.app.ui.pantallas

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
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
    FUSIL("Fusil 7.62", R.drawable.render_fusil_762, "Vista primera y tercera persona"),
    FOGONAZO("Fogonazo", R.drawable.render_fogonazo, "Malla emisiva anclada al cañón (+X)"),
    SOLDADO("Soldado", R.drawable.render_soldado, "Unidad bloque Alpha / Bravo"),
    PINO("Pino CSG", R.drawable.render_pino_danado, "Muesca de tala progresiva"),
    CABANA("Cabaña", R.drawable.render_cabana, "Estructura central destructible")
}

/**
 * Pantalla de arsenal que muestra los modelos 3D reales y las estadísticas cargadas
 * directamente desde `lua/config/armas.lua` a través de Rust.
 */
@Composable
fun PantallaArsenal(
    arma: InfoArmaLua,
    onVolver: () -> Unit
) {
    var vistaActual by remember { mutableStateOf(VistaModelo.FUSIL) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
            .padding(horizontal = 26.dp, vertical = 18.dp)
    ) {
        EncabezadoPantalla(
            titulo = "Arsenal y Recursos",
            subtitulo = "Datos leídos en vivo desde lua/config/armas.lua",
            onVolver = onVolver
        )

        Row(
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(18.dp)
        ) {
            PanelTactico(
                modifier = Modifier
                    .weight(1.25f)
                    .fillMaxHeight()
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .clip(formaBisel(6.dp))
                        .background(Color(0xFF1D271F))
                        .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(6.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    Image(
                        painter = painterResource(vistaActual.drawableRes),
                        contentDescription = vistaActual.etiqueta,
                        contentScale = ContentScale.Fit,
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(14.dp)
                    )
                    Text(
                        text = vistaActual.nota,
                        color = ColoresTacticos.TextoSecundario,
                        fontSize = 11.sp,
                        modifier = Modifier
                            .align(Alignment.BottomStart)
                            .padding(8.dp)
                            .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.82f))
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
                            modifier = Modifier.weight(1f),
                            onClick = { vistaActual = vista }
                        )
                    }
                }
            }

            PanelTactico(
                modifier = Modifier
                    .weight(0.95f)
                    .fillMaxHeight()
            ) {
                Text(
                    text = arma.nombre.uppercase(),
                    color = ColoresTacticos.AmbarPrincipal,
                    fontSize = 17.sp,
                    fontWeight = FontWeight.Black,
                    letterSpacing = 1.0.sp
                )
                Text(
                    text = "Calibre ${arma.calibre} · Cargador ${arma.cargador} / ${arma.reserva}",
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp
                )
                Spacer(Modifier.height(12.dp))

                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    BarraEstadistica("Daño base", "${arma.dano} HP", arma.dano / 50f, ColoresTacticos.BravoRojo)
                    BarraEstadistica("Cadencia", "${arma.rpm} RPM", arma.rpm / 900f, ColoresTacticos.AmbarPrincipal)
                    BarraEstadistica("Alcance efectivo", "${arma.alcanceM} m", arma.alcanceM / 70f, ColoresTacticos.AlphaAzul)
                    BarraEstadistica("Cargador", "${arma.cargador} balas", arma.cargador / 45f, ColoresTacticos.VerdeOperativo)
                }

                Spacer(Modifier.weight(1f))

                Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    EtiquetaDato("Tiempo recarga", "${arma.recargaSeg} s")
                    EtiquetaDato("Retroceso vertical", arma.retroceso)
                    EtiquetaDato("Dispersión mira", arma.precisionMira)
                }
            }
        }
    }
}
