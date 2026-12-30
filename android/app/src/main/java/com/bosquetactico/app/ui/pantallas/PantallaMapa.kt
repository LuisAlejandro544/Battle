package com.bosquetactico.app.ui.pantallas

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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

/**
 * Pantalla de preparación de partida (abierta al pulsar JUGAR):
 * selección de mapa y escuadra (Alpha vs Bravo) antes de desplegar.
 */
@Composable
fun PantallaMapa(
    equipo: String,
    onCambiarEquipo: (String) -> Unit,
    onJugar: () -> Unit,
    onVolver: () -> Unit
) {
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
                titulo = "Selección de Partida",
                subtitulo = "Elige el mapa y tu escuadra para desplegar en 5vs5",
                onVolver = onVolver
            )

            Row(
                modifier = Modifier.fillMaxSize(),
                horizontalArrangement = Arrangement.spacedBy(16.dp)
            ) {
                PanelTactico(
                    modifier = Modifier
                        .weight(1.18f)
                        .fillMaxHeight()
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .clip(formaBisel(6.dp))
                            .background(
                                Brush.radialGradient(
                                    listOf(Color(0xFF203125), Color(0xFF101813))
                                )
                            )
                            .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(6.dp)),
                        contentAlignment = Alignment.Center
                    ) {
                        Image(
                            painter = painterResource(R.drawable.render_bosque),
                            contentDescription = "Mapa Bosque Táctico 5vs5",
                            contentScale = ContentScale.Fit,
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(10.dp)
                        )
                        Text(
                            text = "BOSQUE TÁCTICO",
                            color = ColoresTacticos.AmbarPrincipal,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.Black,
                            letterSpacing = 1.2.sp,
                            modifier = Modifier
                                .align(Alignment.TopStart)
                                .padding(10.dp)
                                .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.8f))
                                .padding(horizontal = 8.dp, vertical = 3.dp)
                        )
                    }
                    Spacer(Modifier.height(10.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        Column(Modifier.weight(1f)) {
                            EtiquetaDato("Modo", "Escaramuza 5vs5")
                            EtiquetaDato("Objetivo", "40 bajas / 5:00")
                        }
                        Column(Modifier.weight(1f)) {
                            EtiquetaDato("Terreno", "48 × 48 m")
                            EtiquetaDato("Entorno", "Destructible", ColoresTacticos.AmbarPrincipal)
                        }
                    }
                }

                Column(
                    modifier = Modifier
                        .weight(0.92f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Text(
                        text = "ESCUADRA",
                        color = ColoresTacticos.TextoSecundario,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = 1.4.sp
                    )

                    TarjetaEquipo(
                        nombre = "Equipo Alpha",
                        detalle = "Despliegue Sur · 4 bots aliados",
                        color = ColoresTacticos.AlphaAzul,
                        fondo = ColoresTacticos.AlphaFondo,
                        activo = equipo == "Alpha",
                        onClick = { onCambiarEquipo("Alpha") }
                    )

                    TarjetaEquipo(
                        nombre = "Equipo Bravo",
                        detalle = "Despliegue Norte · 4 bots aliados",
                        color = ColoresTacticos.BravoRojo,
                        fondo = ColoresTacticos.BravoFondo,
                        activo = equipo == "Bravo",
                        onClick = { onCambiarEquipo("Bravo") }
                    )

                    Spacer(Modifier.weight(1f))

                    BotonTacticoPrimario(
                        texto = "Iniciar Partida",
                        mostrarIconoPlay = true,
                        altura = 52.dp,
                        modifier = Modifier.fillMaxWidth(),
                        onClick = onJugar
                    )
                }
            }
        }
    }
}

@Composable
private fun TarjetaEquipo(
    nombre: String,
    detalle: String,
    color: Color,
    fondo: Color,
    activo: Boolean,
    onClick: () -> Unit
) {
    val forma = formaBisel(7.dp)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(forma)
            .background(if (activo) fondo else ColoresTacticos.FondoElevado)
            .border(if (activo) 2.dp else 1.dp, if (activo) color else ColoresTacticos.BordeSutil, forma)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Box(
                modifier = Modifier
                    .width(4.dp)
                    .height(28.dp)
                    .background(if (activo) color else ColoresTacticos.BordeSutil)
            )
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = nombre.uppercase(),
                    color = if (activo) color else ColoresTacticos.TextoPrincipal,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Black,
                    letterSpacing = 1.0.sp
                )
                Text(
                    text = detalle,
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp
                )
            }
        }
        Text(
            text = if (activo) "LISTO" else "ELEGIR",
            color = if (activo) color else ColoresTacticos.TextoApagado,
            fontSize = 10.sp,
            fontWeight = FontWeight.ExtraBold,
            letterSpacing = 0.8.sp
        )
    }
}
