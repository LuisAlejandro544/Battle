package com.bosquetactico.app.ui.pantallas

import android.annotation.SuppressLint
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.bosquetactico.app.bridge.MotorNativo
import com.bosquetactico.app.ui.componentes.BotonTacticoPrimario
import com.bosquetactico.app.ui.componentes.BotonTacticoSecundario
import com.bosquetactico.app.ui.componentes.IconoPausaTactico
import com.bosquetactico.app.ui.componentes.PanelTactico
import com.bosquetactico.app.ui.componentes.formaBisel
import com.bosquetactico.app.ui.theme.ColoresTacticos
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import java.util.concurrent.atomic.AtomicBoolean

private data class EstadoHudSnapshot(
    val hp: Int = 100,
    val ammo: Int = 30,
    val reserve: Int = 120,
    val scoreAlpha: Int = 0,
    val scoreBravo: Int = 0,
    val timeSec: Int = 300,
    val alive: Boolean = true,
    val reloading: Boolean = false,
    val ads: Boolean = false,
    val crouching: Boolean = false,
    val winner: String = "",
    val respawnSec: Int = 0,
    val kills: Int = 0,
    val deaths: Int = 0,
    val fps: Int = 60,
    val tacticaLua: String = "control_cabana"
) {
    companion object {
        fun parse(raw: String): EstadoHudSnapshot {
            val p = raw.split("|")
            if (p.size < 16) return EstadoHudSnapshot()
            return EstadoHudSnapshot(
                hp = p[0].toIntOrNull() ?: 100,
                ammo = p[1].toIntOrNull() ?: 30,
                reserve = p[2].toIntOrNull() ?: 120,
                scoreAlpha = p[3].toIntOrNull() ?: 0,
                scoreBravo = p[4].toIntOrNull() ?: 0,
                timeSec = p[5].toIntOrNull() ?: 300,
                alive = p[6] == "1",
                reloading = p[7] == "1",
                ads = p[8] == "1",
                crouching = p[9] == "1",
                winner = p[10],
                respawnSec = p[11].toIntOrNull() ?: 0,
                kills = p[12].toIntOrNull() ?: 0,
                deaths = p[13].toIntOrNull() ?: 0,
                fps = p[14].toIntOrNull() ?: 60,
                tacticaLua = p[15]
            )
        }
    }
}

/**
 * Pantalla de combate real: monta una `SurfaceView` conectada directo a Vulkan 1.1 en Rust.
 * El bucle gráfico corre en un hilo dedicado fuera del hilo principal de Android.
 * La superposición de Compose solo muestra cifras nítidas (marcador, reloj, munición, HP, pausa).
 */
@SuppressLint("ClickableViewAccessibility")
@Composable
fun PantallaPartidaVulkan(
    equipo: String,
    limiteFps: Int,
    onSalir: () -> Unit
) {
    var pausada by remember { mutableStateOf(false) }
    var errorVulkan by remember { mutableStateOf("") }
    var hud by remember { mutableStateOf(EstadoHudSnapshot()) }
    val renderActivo = remember { AtomicBoolean(false) }
    val hiloRef = remember { mutableStateOf<Thread?>(null) }

    // Actualización ligera de cifras del HUD (~12 Hz) fuera del hilo de render.
    LaunchedEffect(Unit) {
        while (true) {
            val raw = withContext(Dispatchers.IO) {
                runCatching { MotorNativo.obtenerEstadoHud() }.getOrDefault("")
            }
            if (raw.isNotEmpty()) {
                hud = EstadoHudSnapshot.parse(raw)
            }
            delay(85)
        }
    }

    LaunchedEffect(pausada) {
        withContext(Dispatchers.IO) {
            runCatching { MotorNativo.pausarPartida(pausada) }
        }
    }

    DisposableEffect(Unit) {
        onDispose {
            renderActivo.set(false)
            hiloRef.value?.join(1500)
            hiloRef.value = null
            runCatching {
                MotorNativo.pausarPartida(true)
                MotorNativo.destruirSuperficie()
            }
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(ColoresTacticos.FondoOscuro)
    ) {
        // Superficie nativa REAL Vulkan 1.1 con multitáctil enviado directo a Rust.
        AndroidView(
            modifier = Modifier.fillMaxSize(),
            factory = { ctx ->
                SurfaceView(ctx).apply {
                    holder.addCallback(object : SurfaceHolder.Callback {
                        override fun surfaceCreated(holder: SurfaceHolder) {
                            val w = width.coerceAtLeast(1)
                            val h = height.coerceAtLeast(1)
                            renderActivo.set(true)
                            val t = Thread({
                                val ok = MotorNativo.adjuntarSuperficie(holder.surface, w, h)
                                if (!ok) {
                                    errorVulkan = MotorNativo.obtenerUltimoError()
                                        .ifBlank { "No se pudo iniciar Vulkan 1.1 en este dispositivo." }
                                    renderActivo.set(false)
                                    return@Thread
                                }
                                MotorNativo.pausarPartida(false)
                                val minFrameNanos = 1_000_000_000L / limiteFps.coerceIn(30, 120)
                                while (renderActivo.get()) {
                                    val inicio = System.nanoTime()
                                    val frameOk = MotorNativo.renderizarFrame()
                                    if (!frameOk) {
                                        val err = MotorNativo.obtenerUltimoError()
                                        if (err.isNotBlank()) {
                                            errorVulkan = err
                                            renderActivo.set(false)
                                            break
                                        }
                                    }
                                    val transcurrido = System.nanoTime() - inicio
                                    val restanteNs = minFrameNanos - transcurrido
                                    if (restanteNs > 1_000_000L) {
                                        try {
                                            Thread.sleep(restanteNs / 1_000_000L)
                                        } catch (_: InterruptedException) {
                                            break
                                        }
                                    }
                                }
                                MotorNativo.destruirSuperficie()
                            }, "VulkanRenderThread")
                            hiloRef.value = t
                            t.start()
                        }

                        override fun surfaceChanged(
                            holder: SurfaceHolder,
                            format: Int,
                            width: Int,
                            height: Int
                        ) {
                            if (width > 0 && height > 0) {
                                MotorNativo.redimensionarSuperficie(width, height)
                            }
                        }

                        override fun surfaceDestroyed(holder: SurfaceHolder) {
                            renderActivo.set(false)
                            try {
                                hiloRef.value?.join(2000)
                            } catch (_: InterruptedException) {
                            }
                            hiloRef.value = null
                        }
                    })

                    setOnTouchListener { view, event ->
                        val vw = view.width.toFloat().coerceAtLeast(1f)
                        val vh = view.height.toFloat().coerceAtLeast(1f)
                        when (event.actionMasked) {
                            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                                val idx = event.actionIndex
                                MotorNativo.enviarTacto(
                                    event.getPointerId(idx),
                                    0,
                                    event.getX(idx),
                                    event.getY(idx),
                                    vw,
                                    vh
                                )
                            }
                            MotionEvent.ACTION_MOVE -> {
                                for (i in 0 until event.pointerCount) {
                                    MotorNativo.enviarTacto(
                                        event.getPointerId(i),
                                        1,
                                        event.getX(i),
                                        event.getY(i),
                                        vw,
                                        vh
                                    )
                                }
                            }
                            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                                val idx = event.actionIndex
                                MotorNativo.enviarTacto(
                                    event.getPointerId(idx),
                                    2,
                                    event.getX(idx),
                                    event.getY(idx),
                                    vw,
                                    vh
                                )
                            }
                            MotionEvent.ACTION_CANCEL -> {
                                for (i in 0 until event.pointerCount) {
                                    MotorNativo.enviarTacto(
                                        event.getPointerId(i),
                                        3,
                                        event.getX(i),
                                        event.getY(i),
                                        vw,
                                        vh
                                    )
                                }
                            }
                        }
                        true
                    }
                }
            }
        )

        // Capa de superposición segura frente al recorte de cámara / isla dinámica.
        // El SurfaceView de Vulkan se mantiene a pantalla completa por detrás.
        Box(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.displayCutout)
        ) {
            // Marcador superior 5vs5 (cápsula nítida con barras de progreso Alpha vs Bravo).
            val formaMarcador = formaBisel(6.dp)
            Column(
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .padding(top = 10.dp)
                    .width(232.dp)
                    .clip(formaMarcador)
                    .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.80f))
                    .border(1.dp, ColoresTacticos.BordeSutil.copy(alpha = 0.85f), formaMarcador)
                    .padding(horizontal = 14.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .background(ColoresTacticos.AlphaAzul)
                        )
                        Text(
                            text = "A ${hud.scoreAlpha}",
                            color = ColoresTacticos.AlphaAzul,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Black,
                            maxLines = 1
                        )
                    }
                    val mins = (hud.timeSec / 60).coerceAtLeast(0)
                    val secs = (hud.timeSec % 60).coerceAtLeast(0)
                    Text(
                        text = String.format("%d:%02d", mins, secs),
                        color = ColoresTacticos.TextoPrincipal,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.ExtraBold,
                        letterSpacing = 0.8.sp,
                        maxLines = 1
                    )
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "${hud.scoreBravo} B",
                            color = ColoresTacticos.BravoRojo,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Black,
                            maxLines = 1
                        )
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .background(ColoresTacticos.BravoRojo)
                        )
                    }
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(3.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    val alphaRatio = (hud.scoreAlpha / 40f).coerceIn(0f, 1f)
                    val bravoRatio = (hud.scoreBravo / 40f).coerceIn(0f, 1f)
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .background(ColoresTacticos.BordeSutil.copy(alpha = 0.55f)),
                        contentAlignment = Alignment.CenterEnd
                    ) {
                        Box(
                            modifier = Modifier
                                .fillMaxHeight()
                                .fillMaxWidth(alphaRatio)
                                .background(ColoresTacticos.AlphaAzul)
                        )
                    }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .background(ColoresTacticos.BordeSutil.copy(alpha = 0.55f)),
                        contentAlignment = Alignment.CenterStart
                    ) {
                        Box(
                            modifier = Modifier
                                .fillMaxHeight()
                                .fillMaxWidth(bravoRatio)
                                .background(ColoresTacticos.BravoRojo)
                        )
                    }
                }
            }

            // Esquina superior derecha: K/D + FPS discreto y botón compacto con icono de pausa.
            Row(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 10.dp, end = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = "${hud.kills}/${hud.deaths} · ${hud.fps} FPS",
                    color = ColoresTacticos.TextoPrincipal.copy(alpha = 0.88f),
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    modifier = Modifier
                        .clip(formaBisel(5.dp))
                        .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.68f))
                        .border(1.dp, ColoresTacticos.BordeSutil.copy(alpha = 0.65f), formaBisel(5.dp))
                        .padding(horizontal = 8.dp, vertical = 6.dp)
                )
                val formaPausa = formaBisel(7.dp)
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(formaPausa)
                        .background(ColoresTacticos.FondoPanel.copy(alpha = 0.88f))
                        .border(1.dp, ColoresTacticos.BordeSutil.copy(alpha = 0.9f), formaPausa)
                        .clickable { pausada = true },
                    contentAlignment = Alignment.Center
                ) {
                    IconoPausaTactico(
                        color = ColoresTacticos.TextoPrincipal,
                        modifier = Modifier.size(16.dp)
                    )
                }
            }

            // Panel compacto inferior de salud y cargador 7.62 (alineado con barras integradas).
            val formaEstado = formaBisel(6.dp)
            val hpRatio = (hud.hp / 100f).coerceIn(0f, 1f)
            val colorHp = when {
                hpRatio > 0.5f -> ColoresTacticos.VerdeOperativo
                hpRatio > 0.25f -> ColoresTacticos.AmbarPrincipal
                else -> ColoresTacticos.BravoRojo
            }
            Column(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 12.dp)
                    .width(208.dp)
                    .clip(formaEstado)
                    .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.78f))
                    .border(1.dp, ColoresTacticos.BordeSutil.copy(alpha = 0.80f), formaEstado)
                    .padding(horizontal = 10.dp, vertical = 7.dp),
                verticalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = "${hud.hp} HP",
                        color = colorHp,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Black,
                        maxLines = 1
                    )
                    Text(
                        text = if (hud.reloading) "RECARGANDO..." else "${hud.ammo} / ${hud.reserve}",
                        color = if (hud.reloading) ColoresTacticos.AmbarPrincipal else ColoresTacticos.TextoPrincipal,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.ExtraBold,
                        maxLines = 1
                    )
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(6.dp)
                        .background(ColoresTacticos.BordeSutil.copy(alpha = 0.5f))
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxHeight()
                            .fillMaxWidth(hpRatio)
                            .background(colorHp)
                    )
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(4.dp),
                    horizontalArrangement = Arrangement.spacedBy(1.5.dp)
                ) {
                    for (i in 0 until 30) {
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .fillMaxHeight()
                                .background(
                                    if (i < hud.ammo) ColoresTacticos.AmbarPrincipal
                                    else ColoresTacticos.BordeSutil.copy(alpha = 0.35f)
                                )
                        )
                    }
                }
            }
        }

        // Aviso de reaparición si el jugador cayó.
        if (!hud.alive && hud.winner.isEmpty() && errorVulkan.isEmpty()) {
            PanelTactico(
                modifier = Modifier.align(Alignment.Center),
                colorBorde = ColoresTacticos.BravoRojo
            ) {
                Text(
                    text = "ABATIDO · REAPARECIENDO EN ${hud.respawnSec}s",
                    color = ColoresTacticos.BravoRojo,
                    fontSize = 15.sp,
                    fontWeight = FontWeight.Black
                )
            }
        }

        // Fin de partida 5vs5.
        if (hud.winner.isNotEmpty() && errorVulkan.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = 0.65f)),
                contentAlignment = Alignment.Center
            ) {
                PanelTactico(
                    modifier = Modifier.width(340.dp),
                    colorBorde = ColoresTacticos.AmbarPrincipal
                ) {
                    val gano = hud.winner == equipo
                    Text(
                        text = if (gano) "VICTORIA" else "DERROTA",
                        color = if (gano) ColoresTacticos.AmbarPrincipal else ColoresTacticos.BravoRojo,
                        fontSize = 24.sp,
                        fontWeight = FontWeight.Black
                    )
                    Text(
                        text = "Alpha ${hud.scoreAlpha} - ${hud.scoreBravo} Bravo · Tus bajas: ${hud.kills}",
                        color = ColoresTacticos.TextoSecundario,
                        fontSize = 12.sp
                    )
                    Spacer(Modifier.height(14.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        BotonTacticoPrimario(
                            texto = "Revancha",
                            modifier = Modifier.weight(1f),
                            onClick = { MotorNativo.reiniciarPartida() }
                        )
                        BotonTacticoSecundario(
                            texto = "Menú",
                            modifier = Modifier.weight(1f),
                            onClick = onSalir
                        )
                    }
                }
            }
        }

        // Diálogo de pausa limpio.
        if (pausada && errorVulkan.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = 0.62f)),
                contentAlignment = Alignment.Center
            ) {
                PanelTactico(modifier = Modifier.width(320.dp)) {
                    Text(
                        text = "PAUSA · EQUIPO ${equipo.uppercase()}",
                        color = ColoresTacticos.AmbarPrincipal,
                        fontSize = 18.sp,
                        fontWeight = FontWeight.Black,
                        letterSpacing = 1.2.sp
                    )
                    Spacer(Modifier.height(12.dp))
                    BotonTacticoPrimario(
                        texto = "Reanudar",
                        modifier = Modifier.fillMaxWidth(),
                        onClick = { pausada = false }
                    )
                    Spacer(Modifier.height(8.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        BotonTacticoSecundario(
                            texto = "Reiniciar",
                            modifier = Modifier.weight(1f),
                            onClick = {
                                MotorNativo.reiniciarPartida()
                                pausada = false
                            }
                        )
                        BotonTacticoSecundario(
                            texto = "Salir",
                            modifier = Modifier.weight(1f),
                            onClick = onSalir
                        )
                    }
                }
            }
        }

        // Error explícito de Vulkan 1.1 (sin fallback a OpenGL ES ni simulaciones).
        if (errorVulkan.isNotEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(ColoresTacticos.FondoOscuro.copy(alpha = 0.94f)),
                contentAlignment = Alignment.Center
            ) {
                PanelTactico(
                    modifier = Modifier
                        .width(420.dp)
                        .border(2.dp, ColoresTacticos.BravoRojo, formaBisel(8.dp)),
                    colorBorde = ColoresTacticos.BravoRojo
                ) {
                    Text(
                        text = "ERROR NATIVO VULKAN 1.1",
                        color = ColoresTacticos.BravoRojo,
                        fontSize = 16.sp,
                        fontWeight = FontWeight.Black
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = errorVulkan,
                        color = ColoresTacticos.TextoPrincipal,
                        fontSize = 12.sp
                    )
                    Spacer(Modifier.height(14.dp))
                    BotonTacticoPrimario(
                        texto = "Volver al menú",
                        modifier = Modifier.fillMaxWidth(),
                        onClick = onSalir
                    )
                }
            }
        }
    }
}
