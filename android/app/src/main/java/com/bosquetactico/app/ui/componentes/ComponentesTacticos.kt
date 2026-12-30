package com.bosquetactico.app.ui.componentes

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CutCornerShape
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.ui.theme.ColoresTacticos

/**
 * Componentes tácticos reutilizables con esquinas biseladas militares,
 * tipografía limpia de una sola línea y contraste alto para pantallas horizontales móviles.
 */
fun formaBisel(tamano: Dp = 8.dp): Shape = CutCornerShape(
    topStart = tamano,
    bottomEnd = tamano,
    topEnd = 2.dp,
    bottomStart = 2.dp
)

@Composable
fun BotonTacticoPrimario(
    texto: String,
    modifier: Modifier = Modifier,
    colorFondo: Color = ColoresTacticos.AmbarPrincipal,
    colorTexto: Color = ColoresTacticos.FondoOscuro,
    altura: Dp = 50.dp,
    mostrarIconoPlay: Boolean = false,
    onClick: () -> Unit
) {
    val forma = formaBisel(10.dp)
    val degradado = Brush.verticalGradient(
        listOf(
            colorFondo.copy(alpha = 1f),
            Color(
                red = (colorFondo.red * 0.84f).coerceIn(0f, 1f),
                green = (colorFondo.green * 0.78f).coerceIn(0f, 1f),
                blue = (colorFondo.blue * 0.68f).coerceIn(0f, 1f),
                alpha = 1f
            )
        )
    )
    Box(
        modifier = modifier
            .height(altura)
            .clip(forma)
            .background(degradado)
            .border(1.dp, Color.White.copy(alpha = 0.28f), forma)
            .clickable(onClick = onClick)
            .padding(horizontal = 24.dp),
        contentAlignment = Alignment.Center
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            if (mostrarIconoPlay) {
                Canvas(modifier = Modifier.size(14.dp)) {
                    val path = Path().apply {
                        moveTo(size.width * 0.16f, size.height * 0.10f)
                        lineTo(size.width * 0.92f, size.height * 0.50f)
                        lineTo(size.width * 0.16f, size.height * 0.90f)
                        close()
                    }
                    drawPath(path, color = colorTexto)
                }
            }
            Text(
                text = texto.uppercase(),
                color = colorTexto,
                fontSize = 15.sp,
                fontWeight = FontWeight.Black,
                letterSpacing = 1.6.sp,
                maxLines = 1,
                softWrap = false,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
fun BotonTacticoSecundario(
    texto: String,
    modifier: Modifier = Modifier,
    activo: Boolean = false,
    colorAcento: Color = ColoresTacticos.AmbarPrincipal,
    altura: Dp = 42.dp,
    paddingHorizontal: Dp = 14.dp,
    onClick: () -> Unit
) {
    val forma = formaBisel(7.dp)
    val fondo = if (activo) colorAcento.copy(alpha = 0.18f) else ColoresTacticos.FondoPanel.copy(alpha = 0.92f)
    val borde = if (activo) colorAcento else ColoresTacticos.BordeSutil
    val txt = if (activo) colorAcento else ColoresTacticos.TextoPrincipal

    Surface(
        modifier = modifier
            .height(altura)
            .clip(forma)
            .clickable(onClick = onClick),
        color = fondo,
        shape = forma,
        border = BorderStroke(if (activo) 1.5.dp else 1.dp, borde)
    ) {
        Box(
            modifier = Modifier.padding(horizontal = paddingHorizontal),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = texto.uppercase(),
                color = txt,
                fontSize = 11.sp,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = 0.9.sp,
                maxLines = 1,
                softWrap = false,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
fun IconoPausaTactico(
    color: Color = ColoresTacticos.TextoPrincipal,
    modifier: Modifier = Modifier.size(16.dp)
) {
    Canvas(modifier = modifier) {
        val w = size.width * 0.26f
        val h = size.height * 0.72f
        val top = size.height * 0.14f
        drawRect(color = color, topLeft = Offset(size.width * 0.18f, top), size = androidx.compose.ui.geometry.Size(w, h))
        drawRect(color = color, topLeft = Offset(size.width * 0.56f, top), size = androidx.compose.ui.geometry.Size(w, h))
    }
}

@Composable
fun IconoMiraTactica(
    color: Color = ColoresTacticos.TextoSecundario,
    modifier: Modifier = Modifier.size(15.dp)
) {
    Canvas(modifier = modifier) {
        val c = Offset(size.width / 2f, size.height / 2f)
        val r = size.minDimension * 0.34f
        drawCircle(color = color, radius = r, center = c, style = Stroke(width = 2.0f))
        drawLine(color, Offset(c.x - size.width * 0.48f, c.y), Offset(c.x - r * 0.45f, c.y), strokeWidth = 2.0f, cap = StrokeCap.Round)
        drawLine(color, Offset(c.x + r * 0.45f, c.y), Offset(c.x + size.width * 0.48f, c.y), strokeWidth = 2.0f, cap = StrokeCap.Round)
        drawLine(color, Offset(c.x, c.y - size.height * 0.48f), Offset(c.x, c.y - r * 0.45f), strokeWidth = 2.0f, cap = StrokeCap.Round)
        drawLine(color, Offset(c.x, c.y + r * 0.45f), Offset(c.x, c.y + size.height * 0.48f), strokeWidth = 2.0f, cap = StrokeCap.Round)
    }
}

@Composable
fun IconoAjustesTactico(
    color: Color = ColoresTacticos.TextoSecundario,
    modifier: Modifier = Modifier.size(15.dp)
) {
    Canvas(modifier = modifier) {
        val c = Offset(size.width / 2f, size.height / 2f)
        val rOuter = size.minDimension * 0.36f
        val rInner = size.minDimension * 0.16f
        drawCircle(color = color, radius = rOuter, center = c, style = Stroke(width = 2.6f))
        drawCircle(color = color, radius = rInner, center = c, style = Stroke(width = 1.6f))
        for (i in 0 until 6) {
            val a = i * (Math.PI / 3.0)
            val dx = kotlin.math.cos(a).toFloat()
            val dy = kotlin.math.sin(a).toFloat()
            drawLine(
                color = color,
                start = Offset(c.x + dx * rOuter * 0.85f, c.y + dy * rOuter * 0.85f),
                end = Offset(c.x + dx * size.minDimension * 0.49f, c.y + dy * size.minDimension * 0.49f),
                strokeWidth = 2.4f,
                cap = StrokeCap.Square
            )
        }
    }
}

@Composable
fun PanelTactico(
    modifier: Modifier = Modifier,
    colorFondo: Color = ColoresTacticos.FondoElevado.copy(alpha = 0.90f),
    colorBorde: Color = ColoresTacticos.BordeSutil,
    content: @Composable ColumnScope.() -> Unit
) {
    val forma = formaBisel(8.dp)
    Column(
        modifier = modifier
            .clip(forma)
            .background(colorFondo)
            .border(1.dp, colorBorde, forma)
            .padding(14.dp),
        content = content
    )
}

@Composable
fun EncabezadoPantalla(
    titulo: String,
    subtitulo: String,
    onVolver: () -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(bottom = 12.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            modifier = Modifier.weight(1f)
        ) {
            Box(
                modifier = Modifier
                    .width(4.dp)
                    .height(28.dp)
                    .background(ColoresTacticos.AmbarPrincipal)
            )
            Column {
                Text(
                    text = titulo.uppercase(),
                    color = ColoresTacticos.TextoPrincipal,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Black,
                    letterSpacing = 1.4.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = subtitulo,
                    color = ColoresTacticos.TextoSecundario,
                    fontSize = 11.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
        Spacer(Modifier.width(12.dp))
        BotonTacticoSecundario(texto = "Volver", altura = 38.dp, paddingHorizontal = 16.dp, onClick = onVolver)
    }
}

@Composable
fun BarraEstadistica(
    etiqueta: String,
    valorTexto: String,
    progreso: Float,
    colorBarra: Color = ColoresTacticos.AmbarPrincipal
) {
    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = etiqueta.uppercase(),
                color = ColoresTacticos.TextoSecundario,
                fontSize = 10.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 0.8.sp
            )
            Text(
                text = valorTexto,
                color = ColoresTacticos.TextoPrincipal,
                fontSize = 11.sp,
                fontWeight = FontWeight.ExtraBold
            )
        }
        LinearProgressIndicator(
            progress = { progreso.coerceIn(0f, 1f) },
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp)
                .clip(formaBisel(3.dp)),
            color = colorBarra,
            trackColor = ColoresTacticos.BordeSutil.copy(alpha = 0.55f)
        )
    }
}

@Composable
fun EtiquetaDato(etiqueta: String, valor: String, colorValor: Color = ColoresTacticos.TextoPrincipal) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = etiqueta,
            color = ColoresTacticos.TextoSecundario,
            fontSize = 11.sp
        )
        Text(
            text = valor,
            color = colorValor,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}
