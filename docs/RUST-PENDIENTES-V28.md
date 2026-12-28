# Registro de pendientes v28

Punto de partida: `b2593c4`. Sigue publicada v26. El candidato v27
se conserva. El historial de evidencias está en el
[registro v27](RUST-PENDIENTES-V27.md).

| Bloque | Comprobación | Estado |
|---|---|---|
| 0 | Identidad de v26 y v27, 39 archivos C#, Defender y disco | CERRADO: `%TEMP%\opencode\v28\entrada.json`. |
| A1 | Contradicción de v26 y reproducción con fondo fijo/cambiante | CERRADO: [control con el mismo EXE e INI](RUST-PRUEBAS-FINAL.md#fondo-fijo-y-cambiante-con-v26). El contenido histórico no se registró. |
| A2 | Atribución por contadores | CERRADO con [traza del fondo fijo y cambiante](RUST-PRUEBAS-FINAL.md#motivo-de-las-recapturas-de-vivo): sondeos con píxeles distintos, cero avisos de foco/pantalla/fondo. |
| A3/A5 | Límite de recapturas y regresión | CERRADO: [cadencia, traza y suite](RUST-PRUEBAS-FINAL.md#cadencia-de-cristal-vivo-ante-cambios-sostenidos). |
| A4 | Comparativo de release en reposo fijo y diagnóstico cambiante | CERRADO con [medidas de ambos regímenes](RUST-PRUEBAS-FINAL.md#reposo-del-release-con-fondo-propio): fijo aprueba; cambiante **NO APROBADO**, 0,447464 %. |
| B1 | Finder: volver al padre conservando la rama | CERRADO en arnés: [estado de tres columnas y dos renders](RUST-ESCENARIOS-V25.md#v28-rama-de-columnas). |
| B1 | Cancelación de shell, portapapeles, Abrir con, Propiedades y arrastre de salida | BLOQUEADO en escritorio: faltan un portapapeles aislado, atribución de los diálogos sin HWND padre y un destino OLE propio. La clasificación de cancelación en código no acredita el recorrido de Windows. |
| B2 | Alias, trazas numéricas y conversiones FFI | PARCIAL: 82 pruebas de `core` y `native` pasaron con desenrollado; precedencia de alias, relectura del INI, escala de audio finita y límites de posición SMTC. Evidencia: `%TEMP%\opencode\v28\cristal-tests-native-170210445`. Quedan sin verificar la traza por clave en las ventanas y los valores anómalos de DPI, batería y brillo de proveedores reales. |
| B3 | Mensajes, destrucción, reentrada y perfil con desenrollado | PARCIAL: 52 pruebas nativas, destrucción dentro del manejador sin entregar la notificación diferida, y 300 reentradas por cada una de 15 clases, sin fallos. Evidencia: `%TEMP%\opencode\v28\cristal-tests-native-170334746` y `arnes-Ciclos-170425-870`. Queda sin verificar la matriz exhaustiva de mensajes de DPI, energía y sesión. |
| B4 | Accesos rotos, favoritos, unión de directorios, medios grandes y PDF | PARCIAL: acceso `.lnk` con destino ausente leído sin abrirlo; unión NTFS listada y navegable, con miniatura bloqueada; MP4 truncado de 64 MiB listado sin decodificar; el proveedor no devolvió miniatura para el PDF truncado. Se conservaron los primeros 30 de 220 favoritos ausentes, en orden. Evidencia: `%TEMP%\opencode\v28\finder-archivos-170628844\archivos-estado.txt`. Quedan sin verificar la decodificación de medios grandes válidos y la miniatura de PDF válido. |
| B5 | Corrupción de datos, bloqueos y rutas largas o Unicode | PARCIAL: tres pruebas aisladas pasaron. El catálogo truncado o bloqueado se descarta sin reescribirlo; favoritos, etiquetas e historial con UTF-8 inválido se conservan byte a byte; las filas válidas con rutas Unicode sobreviven a filas malformadas. Evidencia: `%TEMP%\opencode\v28\datos-tests-app-170822851`. Quedan sin verificar los permisos denegados en el directorio de datos y las rutas largas en el escritorio de esta ronda. |
| B6 | Ciclos por ventana, ráfagas y pérdida de foco | PARCIAL: 200 ciclos por cada uno de 12 escenarios, 2400 verificaciones de superficie, sin fallos ni eventos de aplicación en 592,87 s. Evidencia: `%TEMP%\opencode\v28\arnes-200-Ciclos-170924-823\stability.txt`. Pendientes las ráfagas con pérdida deliberada de foco y el cierre durante operaciones de shell. |
| B7 | Dispositivos ausentes, errores y disposiciones del teclado con dobles | PARCIAL: 29 pruebas de teclado, batería, trabajador con proveedor lento, Ajustes y reproductor. Evidencia: `%TEMP%\opencode\v28\proveedores-tests-app-172003265`. Queda sin verificar la desconexión de los proveedores de audio, brillo y radios en el recorrido completo. |
| B8 | Espacio en un Explorer de prueba en la fuente actual | BLOQUEADO: en dos intentos no se confirmó el foco. El segundo acreditó HWND nuevo, carpeta propia y selección exacta, pero Explorer nunca fue la ventana activa en la comprobación. Se cerró solo la ventana verificada y no se envió Espacio. Evidencia: `%TEMP%\opencode\v28\toques-arnes-final-172148-731\espacio-guardia.json`. |
| B9 | Barrido de escritorio con datos propios | PARCIAL: el arrastre reordenó dos accesos propios y añadió un tercero; se confirmó búsqueda y cierre de Lanzador y apertura y cierre de Ajustes. La ventana maximizada no cambió el rectángulo del Dock y la ventana sin bordes dejó el Dock visible y operativo; esos casos no acreditan autoocultación ni ocultación por juego. Evidencia: `%TEMP%\opencode\v28\b9-172219574.csv` y las rutas que enumera. |
| B10 | Validación restante de superficies, medios, búsqueda y Lanzador | PARCIAL: siete casos de arnés superados (reordenación del Dock, vista previa, animación, modo juego, rueda de Finder, reversión de paneles y utilidades). Evidencia: `%TEMP%\opencode\v28\modulos-172519035\resultado.csv`. No se cubrieron medios reales, todos los formatos de búsqueda ni la invalidación integral del Lanzador. |
| B11 | Revisión defensiva de FFI, COM, UIA y GDI+ | PENDIENTE. |
| B12 | CoreMessaging `0xE0464645` | ABIERTO: sin reproducción con pila en v27. |
| B13 | Regresión de Win y latencia del hook | PENDIENTE. |
| C | Guías bilingües y cotejo del LEEME | PENDIENTE. |
| D | Puertas del candidato v28 y publicación condicional | PENDIENTE. La prueba de uso mixto dura exactamente 900 s. |
| Manual | Win y Espacio físicos, Windows 10, segundo monitor, DPI real, hardware/radios, Explorer reiniciado, juegos, UNC/USB, OneDrive e instalación/desinstalación real | NO VERIFICADO por alcance. |
