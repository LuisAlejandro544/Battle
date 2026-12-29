package com.bosquetactico.app.bridge

/**
 * Puente JNI hacia la librería nativa `libmotor_bosque.so` compilada en Rust 1.101.0.
 * Permite que las pantallas de Kotlin + Jetpack Compose controlen el estado del motor Vulkan 1.1
 * sin bloquear el hilo principal ni mezclar UI pesada dentro del bucle gráfico.
 */
object MotorNativo {
    init {
        System.loadLibrary("motor_bosque")
    }

    external fun inicializarMotor(rutaScriptsLua: String): Boolean
    external fun establecerEquipo(equipoId: Int)
    external fun configurarGraficosVulkan(nivelCalidad: Int, limiteFps: Int)
    external fun pausarPartida(pausada: Boolean)
    external fun obtenerVersionMotor(): String
}
