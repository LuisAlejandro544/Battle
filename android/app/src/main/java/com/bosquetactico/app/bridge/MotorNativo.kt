package com.bosquetactico.app.bridge

import android.content.res.AssetManager
import android.view.Surface

/**
 * Puente JNI directo hacia la librería nativa `libmotor_bosque.so` compilada en Rust 1.101.0.
 * Sin fallbacks en Kotlin: todo el renderizado Vulkan 1.1, la simulación 5vs5, la destrucción
 * y la máquina virtual Lua 5.5.1 viven y se ejecutan dentro de Rust.
 */
object MotorNativo {
    init {
        System.loadLibrary("motor_bosque")
    }

    external fun inicializarMotor(assetManager: AssetManager): Boolean
    external fun adjuntarSuperficie(surface: Surface, width: Int, height: Int): Boolean
    external fun redimensionarSuperficie(width: Int, height: Int)
    external fun destruirSuperficie()
    external fun renderizarFrame(): Boolean
    external fun enviarTacto(
        pointerId: Int,
        action: Int,
        x: Float,
        y: Float,
        width: Float,
        height: Float
    )
    external fun establecerEquipo(equipoId: Int)
    external fun reiniciarPartida()
    external fun configurarGraficosVulkan(nivelCalidad: Int, limiteFps: Int)
    external fun configurarControles(sensibilidad: Float, opacidadHud: Float, escalaHud: Float)
    external fun pausarPartida(pausada: Boolean)
    external fun obtenerEstadoHud(): String
    external fun obtenerInfoArmaLua(): String
    external fun obtenerDiagnostico(): String
    external fun obtenerUltimoError(): String
    external fun obtenerVersionMotor(): String
}
