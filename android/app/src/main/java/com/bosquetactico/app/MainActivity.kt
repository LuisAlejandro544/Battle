package com.bosquetactico.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Pantallas separadas de la interfaz móvil en Kotlin 2.5.0 + Jetpack Compose.
 * Cada apartado tiene su propia vista y botones dedicados en lugar de amontonar todo.
 */
enum class PantallaApp {
    MENU_PRINCIPAL,
    MAPA_BOSQUE_5V5,
    ARSENAL_762,
    AJUSTES_VULKAN,
    EN_PARTIDA
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            AplicacionBosqueTactico()
        }
    }
}

@Composable
fun AplicacionBosqueTactico() {
    var pantalla by remember { mutableStateOf(PantallaApp.MENU_PRINCIPAL) }
    var equipoSeleccionado by remember { mutableStateOf("Alpha") }
    var limiteFps by remember { mutableIntStateOf(60) }

    // Inicialización fuera del hilo principal usando corrutinas
    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            // Carga futura de configuración local Lua 5.5 desde assets
        }
    }

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = Color(0xFF141813),
        contentColor = Color(0xFFEDEFE8)
    ) {
        when (pantalla) {
            PantallaApp.MENU_PRINCIPAL -> PantallaMenu(
                onIrMapa = { pantalla = PantallaApp.MAPA_BOSQUE_5V5 },
                onIrArsenal = { pantalla = PantallaApp.ARSENAL_762 },
                onIrAjustes = { pantalla = PantallaApp.AJUSTES_VULKAN }
            )
            PantallaApp.MAPA_BOSQUE_5V5 -> PantallaMapa(
                equipo = equipoSeleccionado,
                onCambiarEquipo = { equipoSeleccionado = it },
                onJugar = { pantalla = PantallaApp.EN_PARTIDA },
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.ARSENAL_762 -> PantallaArsenal(
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.AJUSTES_VULKAN -> PantallaAjustes(
                limiteFps = limiteFps,
                onCambiarFps = { limiteFps = it },
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.EN_PARTIDA -> PantallaPartidaVulkan(
                equipo = equipoSeleccionado,
                onSalir = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
        }
    }
}

@Composable
private fun PantallaMenu(onIrMapa: () -> Unit, onIrArsenal: () -> Unit, onIrAjustes: () -> Unit) {
    Column(
        modifier = Modifier.fillMaxSize().padding(32.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.Start
    ) {
        Text("Bosque Táctico", fontSize = 36.sp, fontWeight = FontWeight.Bold)
        Spacer(Modifier.height(8.dp))
        Text("Escaramuza 5vs5 · Rust · Vulkan 1.1 · Lua 5.5", fontSize = 14.sp, color = Color(0xFFA7B09E))
        Spacer(Modifier.height(28.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Button(onClick = onIrMapa) { Text("Jugar 5vs5") }
            OutlinedButton(onClick = onIrArsenal) { Text("Arsenal") }
            OutlinedButton(onClick = onIrAjustes) { Text("Ajustes") }
        }
    }
}

@Composable
private fun PantallaMapa(equipo: String, onCambiarEquipo: (String) -> Unit, onJugar: () -> Unit, onVolver: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize().padding(32.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Text("Mapa: Bosque Táctico 5vs5", fontSize = 26.sp, fontWeight = FontWeight.SemiBold)
        Text("Máximo 10 combatientes (5 Alpha vs 5 Bravo). Cabaña y pinos destructibles.")
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Button(onClick = { onCambiarEquipo("Alpha") }) { Text(if (equipo == "Alpha") "Alpha (Elegido)" else "Equipo Alpha") }
            Button(onClick = { onCambiarEquipo("Bravo") }) { Text(if (equipo == "Bravo") "Bravo (Elegido)" else "Equipo Bravo") }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Button(onClick = onJugar) { Text("Desplegar en Bosque") }
            OutlinedButton(onClick = onVolver) { Text("Volver") }
        }
    }
}

@Composable
private fun PantallaArsenal(onVolver: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize().padding(32.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Arsenal", fontSize = 26.sp, fontWeight = FontWeight.SemiBold)
        Text("Fusil Asalto 7.62 · Calibre 7.62x39 · Daño 34 · Cargador 30 · 600 RPM")
        OutlinedButton(onClick = onVolver) { Text("Volver") }
    }
}

@Composable
private fun PantallaAjustes(limiteFps: Int, onCambiarFps: (Int) -> Unit, onVolver: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize().padding(32.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Ajustes Gráficos (Vulkan 1.1)", fontSize = 26.sp, fontWeight = FontWeight.SemiBold)
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            listOf(30, 60, 90).forEach { fps ->
                OutlinedButton(onClick = { onCambiarFps(fps) }) {
                    Text(if (limiteFps == fps) "$fps FPS (Activo)" else "$fps FPS")
                }
            }
        }
        OutlinedButton(onClick = onVolver) { Text("Volver") }
    }
}

@Composable
private fun PantallaPartidaVulkan(equipo: String, onSalir: () -> Unit) {
    Box(modifier = Modifier.fillMaxSize().padding(20.dp)) {
        Text("Superficie Vulkan 1.1 activa · Equipo $equipo", modifier = Modifier.align(Alignment.TopStart))
        OutlinedButton(onClick = onSalir, modifier = Modifier.align(Alignment.TopEnd)) {
            Text("Pausa")
        }
    }
}
