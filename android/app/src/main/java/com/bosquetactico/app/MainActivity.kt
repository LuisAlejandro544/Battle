package com.bosquetactico.app

import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.bosquetactico.app.bridge.MotorNativo
import com.bosquetactico.app.ui.pantallas.*
import com.bosquetactico.app.ui.theme.ColoresTacticos
import com.bosquetactico.app.ui.theme.TemaBosqueTactico
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Actividad principal de Bosque Táctico 5vs5 en Kotlin 2.5.0 + Jetpack Compose.
 * Configura pantalla completa inmersiva (incluyendo el área de cámara/isla),
 * inicializa Rust + Lua 5.5.1 en `Dispatchers.IO` y coordina las pantallas separadas.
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
        activarModoInmersivo()
        setContent {
            TemaBosqueTactico {
                AplicacionBosqueTactico()
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) activarModoInmersivo()
    }

    private fun activarModoInmersivo() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        // Elimina la franja negra del recorte de cámara o isla dinámica en modo horizontal.
        window.attributes = window.attributes.apply {
            layoutInDisplayCutoutMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            } else {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        val controller = WindowInsetsControllerCompat(window, window.decorView)
        controller.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        controller.hide(WindowInsetsCompat.Type.systemBars())
    }
}

@Composable
fun AplicacionBosqueTactico() {
    val context = LocalContext.current
    var pantalla by remember { mutableStateOf(PantallaApp.MENU_PRINCIPAL) }
    var equipoSeleccionado by remember { mutableStateOf("Alpha") }
    var limiteFps by remember { mutableIntStateOf(60) }
    var calidadVulkan by remember { mutableIntStateOf(1) }
    var sensibilidad by remember { mutableFloatStateOf(1.0f) }
    var opacidadHud by remember { mutableFloatStateOf(0.88f) }
    var escalaHud by remember { mutableFloatStateOf(1.0f) }

    var versionMotor by remember { mutableStateOf("Iniciando Rust...") }
    var errorMotor by remember { mutableStateOf("") }
    var armaLua by remember { mutableStateOf(InfoArmaLua()) }
    var diagnostico by remember { mutableStateOf(DiagnosticoMotor()) }

    // Inicialización real de Rust + Lua 5.5.1 leyendo assets internos fuera del hilo principal.
    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            val ok = runCatching { MotorNativo.inicializarMotor(context.assets) }
                .getOrElse {
                    errorMotor = it.message ?: "No se pudo cargar libmotor_bosque.so"
                    false
                }
            if (ok) {
                versionMotor = MotorNativo.obtenerVersionMotor()
                armaLua = InfoArmaLua.desdeTexto(MotorNativo.obtenerInfoArmaLua())
                diagnostico = DiagnosticoMotor.desdeTexto(MotorNativo.obtenerDiagnostico())
                MotorNativo.establecerEquipo(if (equipoSeleccionado == "Bravo") 1 else 0)
                MotorNativo.configurarGraficosVulkan(calidadVulkan, limiteFps)
                MotorNativo.configurarControles(sensibilidad, opacidadHud, escalaHud)
                errorMotor = ""
            } else if (errorMotor.isEmpty()) {
                errorMotor = runCatching { MotorNativo.obtenerUltimoError() }
                    .getOrDefault("Error inicializando Lua 5.5.1 en Rust.")
            }
        }
    }

    LaunchedEffect(pantalla) {
        if (pantalla == PantallaApp.AJUSTES_VULKAN) {
            diagnostico = withContext(Dispatchers.IO) {
                runCatching { DiagnosticoMotor.desdeTexto(MotorNativo.obtenerDiagnostico()) }
                    .getOrDefault(diagnostico)
            }
        }
    }

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = ColoresTacticos.FondoOscuro,
        contentColor = ColoresTacticos.TextoPrincipal
    ) {
        when (pantalla) {
            PantallaApp.MENU_PRINCIPAL -> PantallaMenu(
                nombreArmaLua = armaLua.nombre,
                errorMotor = errorMotor,
                onJugar = { pantalla = PantallaApp.MAPA_BOSQUE_5V5 },
                onIrArsenal = { pantalla = PantallaApp.ARSENAL_762 },
                onIrAjustes = { pantalla = PantallaApp.AJUSTES_VULKAN }
            )
            PantallaApp.MAPA_BOSQUE_5V5 -> PantallaMapa(
                equipo = equipoSeleccionado,
                onCambiarEquipo = {
                    equipoSeleccionado = it
                    MotorNativo.establecerEquipo(if (it == "Bravo") 1 else 0)
                },
                onJugar = {
                    MotorNativo.establecerEquipo(if (equipoSeleccionado == "Bravo") 1 else 0)
                    pantalla = PantallaApp.EN_PARTIDA
                },
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.ARSENAL_762 -> PantallaArsenal(
                arma = armaLua,
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.AJUSTES_VULKAN -> PantallaAjustes(
                limiteFps = limiteFps,
                calidadVulkan = calidadVulkan,
                sensibilidad = sensibilidad,
                opacidadHud = opacidadHud,
                escalaHud = escalaHud,
                diagnostico = diagnostico,
                onCambiarFps = {
                    limiteFps = it
                    MotorNativo.configurarGraficosVulkan(calidadVulkan, it)
                },
                onCambiarCalidad = {
                    calidadVulkan = it
                    MotorNativo.configurarGraficosVulkan(it, limiteFps)
                },
                onCambiarControles = { s, op, es ->
                    sensibilidad = s
                    opacidadHud = op
                    escalaHud = es
                    MotorNativo.configurarControles(s, op, es)
                },
                onVolver = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
            PantallaApp.EN_PARTIDA -> PantallaPartidaVulkan(
                equipo = equipoSeleccionado,
                limiteFps = limiteFps,
                onSalir = { pantalla = PantallaApp.MENU_PRINCIPAL }
            )
        }
    }
}
