package com.bosquetactico.app.ui.componentes

import androidx.compose.foundation.BorderStroke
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bosquetactico.app.ui.theme.ColoresTacticos

/**
 * Componentes tácticos reutilizables con esquinas biseladas militares,
 * tipografía limpia y contraste alto para usar cómodamente desde el teléfono.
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
    onClick: () -> Unit
) {
    val forma = formaBisel(9.dp)
    Surface(
        modifier = modifier
            .height(48.dp)
            .clip(forma)
            .clickable(onClick = onClick),
        color = colorFondo,
        shape = forma,
        border = BorderStroke(1.dp, colorFondo.copy(alpha = 0.85f))
    ) {
        Box(
            modifier = Modifier.padding(horizontal = 24.dp),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = texto.uppercase(),
                color = colorTexto,
                fontSize = 14.sp,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = 1.4.sp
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
    onClick: () -> Unit
) {
    val forma = formaBisel(7.dp)
    val fondo = if (activo) colorAcento.copy(alpha = 0.18f) else ColoresTacticos.FondoPanel
    val borde = if (activo) colorAcento else ColoresTacticos.BordeSutil
    val txt = if (activo) colorAcento else ColoresTacticos.TextoPrincipal

    Surface(
        modifier = modifier
            .height(44.dp)
            .clip(forma)
            .clickable(onClick = onClick),
        color = fondo,
        shape = forma,
        border = BorderStroke(1.dp, borde)
    ) {
        Box(
            modifier = Modifier.padding(horizontal = 18.dp),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = texto.uppercase(),
                color = txt,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 1.1.sp
            )
        }
    }
}

@Composable
fun PanelTactico(
    modifier: Modifier = Modifier,
    colorFondo: Color = ColoresTacticos.FondoElevado.copy(alpha = 0.94f),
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
            .padding(bottom = 14.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column {
            Text(
                text = titulo.uppercase(),
                color = ColoresTacticos.TextoPrincipal,
                fontSize = 22.sp,
                fontWeight = FontWeight.ExtraBold,
                letterSpacing = 1.6.sp
            )
            Text(
                text = subtitulo,
                color = ColoresTacticos.TextoSecundario,
                fontSize = 12.sp,
                letterSpacing = 0.4.sp
            )
        }
        BotonTacticoSecundario(texto = "Volver", onClick = onVolver)
    }
}

@Composable
fun BarraEstadistica(
    etiqueta: String,
    valorTexto: String,
    progreso: Float,
    colorBarra: Color = ColoresTacticos.AmbarPrincipal
) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = etiqueta.uppercase(),
                color = ColoresTacticos.TextoSecundario,
                fontSize = 11.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.8.sp
            )
            Text(
                text = valorTexto,
                color = ColoresTacticos.TextoPrincipal,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold
            )
        }
        LinearProgressIndicator(
            progress = { progreso.coerceIn(0f, 1f) },
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp),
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
            fontSize = 12.sp
        )
        Text(
            text = valor,
            color = colorValor,
            fontSize = 12.sp,
            fontWeight = FontWeight.Bold
        )
    }
}
