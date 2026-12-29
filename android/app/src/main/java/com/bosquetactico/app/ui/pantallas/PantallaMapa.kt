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
 * Pantalla de briefing del mapa Bosque Táctico 5vs5 y selección de escuadra (Alpha vs Bravo).
 */
@Composable
fun PantallaMapa(
    equipo: String,
    onCambiarEquipo: (String) -> Unit,
    onJugar: () -> Unit,
    onVolver: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
            .padding(horizontal = 26.dp, vertical = 18.dp)
    ) {
        EncabezadoPantalla(
            titulo = "Mapa · Bosque Táctico 5vs5",
            subtitulo = "Claro central con cabaña modular y pinos talables en 5 etapas",
            onVolver = onVolver
        )

        Row(
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(18.dp)
        ) {
            PanelTactico(
                modifier = Modifier
                    .weight(1.15f)
                    .fillMaxHeight()
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .clip(formaBisel(6.dp))
                        .background(Color(0xFF1D2820))
                        .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(6.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    Image(
                        painter = painterResource(R.drawable.render_bosque),
                        contentDescription = "Vista previa del mapa Bosque Táctico 5vs5",
                        contentScale = ContentScale.Fit,
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(8.dp)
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
                        EtiquetaDato("Destrucción", "Pinos y cabaña", ColoresTacticos.AmbarPrincipal)
                    }
                }
            }

            Column(
                modifier = Modifier
                    .weight(0.95f)
                    .fillMaxHeight(),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text(
                    text = "SELECCIONAR ESCUADRA",
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.1.sp
                )

                TarjetaEquipo(
                    nombre = "Equipo Alpha",
                    detalle = "Despliegue Sur · 4 bots aliados en Lua 5.5",
                    color = ColoresTacticos.AlphaAzul,
                    fondo = ColoresTacticos.AlphaFondo,
                    activo = equipo == "Alpha",
                    onClick = { onCambiarEquipo("Alpha") }
                )

                TarjetaEquipo(
                    nombre = "Equipo Bravo",
                    detalle = "Despliegue Norte · 4 bots aliados en Lua 5.5",
                    color = ColoresTacticos.BravoRojo,
                    fondo = ColoresTacticos.BravoFondo,
                    activo = equipo == "Bravo",
                    onClick = { onCambiarEquipo("Bravo") }
                )

                Spacer(Modifier.weight(1f))

                BotonTacticoPrimario(
                    texto = "Desplegar en Bosque",
                    modifier = Modifier.fillMaxWidth(),
                    onClick = onJugar
                )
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
            .padding(14.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text(
                text = nombre.uppercase(),
                color = if (activo) color else ColoresTacticos.TextoPrincipal,
                fontSize = 15.sp,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = 1.0.sp
            )
            Text(
                text = detalle,
                color = ColoresTacticos.TextoSecundario,
                fontSize = 11.sp
            )
        }
        Text(
            text = if (activo) "ACTIVO" else "ELEGIR",
            color = if (activo) color else ColoresTacticos.TextoApagado,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold
        )
    }
}
