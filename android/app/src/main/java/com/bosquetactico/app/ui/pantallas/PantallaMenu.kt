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
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.R
import com.bosquetactico.app.ui.componentes.BotonTacticoPrimario
import com.bosquetactico.app.ui.componentes.EtiquetaDato
import com.bosquetactico.app.ui.componentes.PanelTactico
import com.bosquetactico.app.ui.componentes.formaBisel
import com.bosquetactico.app.ui.theme.ColoresTacticos

/**
 * Pantalla principal horizontal con estética militar táctica y vista real del mapa 3D.
 * Presenta navegación directa hacia Despliegue 5vs5, Mapa, Arsenal y Ajustes Vulkan 1.1.
 */
@Composable
fun PantallaMenu(
    equipoSeleccionado: String,
    limiteFps: Int,
    nombreArmaLua: String,
    versionMotor: String,
    errorMotor: String,
    onDesplegar: () -> Unit,
    onIrMapa: () -> Unit,
    onIrArsenal: () -> Unit,
    onIrAjustes: () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
    ) {
        // Fondo con render real del mapa Bosque Táctico 5vs5 difuminado con gradiente táctico.
        Image(
            painter = painterResource(R.drawable.render_bosque),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier
                .fillMaxSize()
                .alpha(0.24f)
        )
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    Brush.horizontalGradient(
                        0.0f to ColoresTacticos.FondoOscuro.copy(alpha = 0.96f),
                        0.55f to ColoresTacticos.FondoOscuro.copy(alpha = 0.78f),
                        1.0f to ColoresTacticos.FondoOscuro.copy(alpha = 0.92f)
                    )
                )
        )

        Row(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 28.dp, vertical = 22.dp),
            horizontalArrangement = Arrangement.spacedBy(24.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            // Columna izquierda: título, acción principal y navegación modular.
            Column(
                modifier = Modifier.weight(1.2f),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .width(24.dp)
                            .height(3.dp)
                            .background(ColoresTacticos.AmbarPrincipal)
                    )
                    Text(
                        text = "OPERACIÓN · CLARO NORTE",
                        color = ColoresTacticos.AmbarPrincipal,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.6.sp
                    )
                }

                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        text = "BOSQUE TÁCTICO",
                        color = ColoresTacticos.TextoPrincipal,
                        fontSize = 36.sp,
                        fontWeight = FontWeight.Black,
                        letterSpacing = 2.0.sp
                    )
                    Text(
                        text = "Escaramuza 5vs5 · Cabaña y árboles destructibles",
                        color = ColoresTacticos.TextoSecundario,
                        fontSize = 13.sp
                    )
                }

                BotonTacticoPrimario(
                    texto = "Desplegar 5vs5",
                    modifier = Modifier.fillMaxWidth(0.78f),
                    onClick = onDesplegar
                )

                Row(
                    modifier = Modifier.fillMaxWidth(0.95f),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    TarjetaAcceso(
                        titulo = "Mapa 5vs5",
                        detalle = "Equipo $equipoSeleccionado",
                        modifier = Modifier.weight(1f),
                        onClick = onIrMapa
                    )
                    TarjetaAcceso(
                        titulo = "Arsenal",
                        detalle = "Fusil 7.62",
                        modifier = Modifier.weight(1f),
                        onClick = onIrArsenal
                    )
                    TarjetaAcceso(
                        titulo = "Ajustes",
                        detalle = "$limiteFps FPS",
                        modifier = Modifier.weight(1f),
                        onClick = onIrAjustes
                    )
                }
            }

            // Columna derecha: tarjeta de despliegue con vista previa real y datos del motor.
            PanelTactico(
                modifier = Modifier
                    .weight(0.95f)
                    .fillMaxHeight(0.88f),
                colorBorde = if (errorMotor.isNotEmpty()) ColoresTacticos.BravoRojo else ColoresTacticos.BordeSutil
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .clip(formaBisel(6.dp))
                        .background(Color(0xFF1F2A22))
                        .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(6.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    Image(
                        painter = painterResource(R.drawable.render_fusil_762),
                        contentDescription = "Fusil Asalto 7.62",
                        contentScale = ContentScale.Fit,
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(12.dp)
                    )
                    Text(
                        text = nombreArmaLua.uppercase(),
                        color = ColoresTacticos.AmbarPrincipal,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.2.sp,
                        modifier = Modifier
                            .align(Alignment.BottomStart)
                            .padding(8.dp)
                            .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.8f))
                            .padding(horizontal = 6.dp, vertical = 2.dp)
                    )
                }

                Spacer(Modifier.height(10.dp))

                val colorEquipo = if (equipoSeleccionado == "Alpha") {
                    ColoresTacticos.AlphaAzul
                } else {
                    ColoresTacticos.BravoRojo
                }
                Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    EtiquetaDato("Escuadra asignada", "Equipo $equipoSeleccionado", colorEquipo)
                    EtiquetaDato("Motor nativo", versionMotor, ColoresTacticos.VerdeOperativo)
                    EtiquetaDato("Objetivo FPS", "$limiteFps FPS (Vulkan 1.1)")
                    if (errorMotor.isNotEmpty()) {
                        Spacer(Modifier.height(4.dp))
                        Text(
                            text = errorMotor,
                            color = ColoresTacticos.BravoRojo,
                            fontSize = 11.sp,
                            maxLines = 2
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun TarjetaAcceso(
    titulo: String,
    detalle: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val forma = formaBisel(6.dp)
    Column(
        modifier = modifier
            .clip(forma)
            .background(ColoresTacticos.FondoPanel.copy(alpha = 0.95f))
            .border(1.dp, ColoresTacticos.BordeSutil, forma)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(2.dp)
    ) {
        Text(
            text = titulo.uppercase(),
            color = ColoresTacticos.TextoPrincipal,
            fontSize = 11.sp,
            fontWeight = FontWeight.ExtraBold,
            letterSpacing = 0.8.sp
        )
        Text(
            text = detalle,
            color = ColoresTacticos.TextoSecundario,
            fontSize = 11.sp,
            maxLines = 1
        )
    }
}
