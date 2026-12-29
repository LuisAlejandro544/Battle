package com.bosquetactico.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/**
 * Paleta militar táctica para Bosque Táctico 5vs5.
 * Evita los morados por defecto de Material y refuerza la lectura en pantallas móviles horizontales.
 */
object ColoresTacticos {
    val FondoOscuro = Color(0xFF0C110D)
    val FondoElevado = Color(0xFF141C16)
    val FondoPanel = Color(0xFF1B251D)
    val BordeSutil = Color(0xFF304032)
    val BordeActivo = Color(0xFF6B856E)

    val TextoPrincipal = Color(0xFFF0F2EC)
    val TextoSecundario = Color(0xFFA6B2A1)
    val TextoApagado = Color(0xFF728070)

    val AmbarPrincipal = Color(0xFFE0A53B)
    val AmbarOscuro = Color(0xFF3B2C10)
    val VerdeOperativo = Color(0xFF4CB06E)

    val AlphaAzul = Color(0xFF3B9EE0)
    val AlphaFondo = Color(0xFF122738)

    val BravoRojo = Color(0xFFDC4A3E)
    val BravoFondo = Color(0xFF361614)
}

private val EsquemaTactico = darkColorScheme(
    primary = ColoresTacticos.AmbarPrincipal,
    onPrimary = ColoresTacticos.FondoOscuro,
    secondary = ColoresTacticos.AlphaAzul,
    onSecondary = ColoresTacticos.TextoPrincipal,
    tertiary = ColoresTacticos.BravoRojo,
    background = ColoresTacticos.FondoOscuro,
    onBackground = ColoresTacticos.TextoPrincipal,
    surface = ColoresTacticos.FondoElevado,
    onSurface = ColoresTacticos.TextoPrincipal,
    surfaceVariant = ColoresTacticos.FondoPanel,
    onSurfaceVariant = ColoresTacticos.TextoSecundario,
    outline = ColoresTacticos.BordeSutil
)

@Composable
fun TemaBosqueTactico(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = EsquemaTactico,
        content = content
    )
}
