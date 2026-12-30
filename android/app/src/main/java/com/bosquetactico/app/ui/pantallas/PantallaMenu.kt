package com.bosquetactico.app.ui.pantallas

import androidx.compose.foundation.Canvas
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
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.R
import com.bosquetactico.app.ui.componentes.BotonTacticoPrimario
import com.bosquetactico.app.ui.componentes.IconoAjustesTactico
import com.bosquetactico.app.ui.componentes.IconoMiraTactica
import com.bosquetactico.app.ui.componentes.formaBisel
import com.bosquetactico.app.ui.theme.ColoresTacticos

/**
 * Menú principal limpio de pantalla completa (incluyendo detrás de la cámara/isla).
 * La selección de mapa y escuadra se realiza después de pulsar JUGAR.
 */
@Composable
fun PantallaMenu(
    nombreArmaLua: String,
    errorMotor: String,
    onJugar: () -> Unit,
    onIrArsenal: () -> Unit,
    onIrAjustes: () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
    ) {
        // Fondo atmosférico de borde a borde con el mapa real del bosque.
        Image(
            painter = painterResource(R.drawable.render_bosque),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier
                .fillMaxSize()
                .alpha(0.18f)
        )
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    Brush.horizontalGradient(
                        0.0f to Color(0xF0090E0A),
                        0.48f to Color(0xC80D150F),
                        1.0f to Color(0xEA090E0A)
                    )
                )
        )
        // Luz ambiental sutil cálida en la esquina derecha detrás del fusil.
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(
                    Brush.radialGradient(
                        colors = listOf(
                            Color(0x28E0A53B),
                            Color(0x14387A4C),
                            Color.Transparent
                        ),
                        center = Offset(1400f, 420f),
                        radius = 780f
                    )
                )
        )

        // Contenido protegido contra recorte de cámara / isla dinámica sin cortar el fondo.
        Row(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.displayCutout)
                .padding(horizontal = 32.dp, vertical = 24.dp),
            horizontalArrangement = Arrangement.spacedBy(24.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            // Columna izquierda: título protagonista, botón JUGAR y accesos secundarios limpios.
            Column(
                modifier = Modifier.weight(1.0f),
                verticalArrangement = Arrangement.spacedBy(18.dp)
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .width(28.dp)
                                .height(3.dp)
                                .background(ColoresTacticos.AmbarPrincipal)
                        )
                        Text(
                            text = "ESCARAMUZA 5VS5",
                            color = ColoresTacticos.AmbarPrincipal,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.ExtraBold,
                            letterSpacing = 2.0.sp
                        )
                    }
                    Text(
                        text = "BOSQUE\nTÁCTICO",
                        color = ColoresTacticos.TextoPrincipal,
                        fontSize = 42.sp,
                        lineHeight = 40.sp,
                        fontWeight = FontWeight.Black,
                        letterSpacing = 2.2.sp
                    )
                    Text(
                        text = "Bosque y cabaña destructibles en combate táctico",
                        color = ColoresTacticos.TextoSecundario,
                        fontSize = 12.sp
                    )
                }

                BotonTacticoPrimario(
                    texto = "Jugar",
                    mostrarIconoPlay = true,
                    altura = 54.dp,
                    modifier = Modifier.fillMaxWidth(0.76f),
                    onClick = onJugar
                )

                Row(
                    modifier = Modifier.fillMaxWidth(0.76f),
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    BotonMenuIcono(
                        texto = "Arsenal",
                        modifier = Modifier.weight(1f),
                        icono = { IconoMiraTactica(color = ColoresTacticos.AmbarPrincipal) },
                        onClick = onIrArsenal
                    )
                    BotonMenuIcono(
                        texto = "Ajustes",
                        modifier = Modifier.weight(1f),
                        icono = { IconoAjustesTactico(color = ColoresTacticos.TextoSecundario) },
                        onClick = onIrAjustes
                    )
                }

                if (errorMotor.isNotEmpty()) {
                    Text(
                        text = errorMotor,
                        color = ColoresTacticos.BravoRojo,
                        fontSize = 11.sp,
                        maxLines = 2
                    )
                }
            }

            // Columna derecha: vitrina limpia del fusil flotando transparente sobre resplandor sutil.
            Box(
                modifier = Modifier
                    .weight(1.1f)
                    .fillMaxHeight(),
                contentAlignment = Alignment.Center
            ) {
                Canvas(modifier = Modifier.fillMaxSize(0.88f)) {
                    val cx = size.width / 2f
                    val cy = size.height / 2f
                    val r = size.minDimension * 0.44f
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(Color(0x2A4B7C57), Color.Transparent),
                            center = Offset(cx, cy),
                            radius = r * 1.2f
                        ),
                        radius = r * 1.2f,
                        center = Offset(cx, cy)
                    )
                    drawCircle(
                        color = Color(0x28E0A53B),
                        radius = r,
                        center = Offset(cx, cy),
                        style = androidx.compose.ui.graphics.drawscope.Stroke(width = 1.5f)
                    )
                    drawLine(Color(0x22FFFFFF), Offset(cx - r * 1.15f, cy), Offset(cx + r * 1.15f, cy), strokeWidth = 1f)
                    drawLine(Color(0x22FFFFFF), Offset(cx, cy - r * 1.15f), Offset(cx, cy + r * 1.15f), strokeWidth = 1f)
                }

                Image(
                    painter = painterResource(R.drawable.render_fusil_762),
                    contentDescription = nombreArmaLua,
                    contentScale = ContentScale.Fit,
                    modifier = Modifier
                        .fillMaxWidth(0.95f)
                        .fillMaxHeight(0.76f)
                )

                Row(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(bottom = 12.dp)
                        .clip(formaBisel(5.dp))
                        .background(ColoresTacticos.FondoElevado.copy(alpha = 0.85f))
                        .border(1.dp, ColoresTacticos.BordeSutil, formaBisel(5.dp))
                        .padding(horizontal = 12.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(6.dp)
                            .background(ColoresTacticos.AmbarPrincipal)
                    )
                    Text(
                        text = nombreArmaLua.uppercase(),
                        color = ColoresTacticos.TextoPrincipal,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = 1.2.sp
                    )
                }
            }
        }
    }
}

@Composable
private fun BotonMenuIcono(
    texto: String,
    modifier: Modifier = Modifier,
    icono: @Composable () -> Unit,
    onClick: () -> Unit
) {
    val forma = formaBisel(7.dp)
    Row(
        modifier = modifier
            .height(42.dp)
            .clip(forma)
            .background(ColoresTacticos.FondoPanel.copy(alpha = 0.88f))
            .border(1.dp, ColoresTacticos.BordeSutil, forma)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically
    ) {
        icono()
        Spacer(Modifier.width(8.dp))
        Text(
            text = texto.uppercase(),
            color = ColoresTacticos.TextoPrincipal,
            fontSize = 11.sp,
            fontWeight = FontWeight.ExtraBold,
            letterSpacing = 1.0.sp,
            maxLines = 1,
            softWrap = false
        )
    }
}
