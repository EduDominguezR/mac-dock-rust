# Registro de pendientes v27

La entrada es `88d3bde`. Los resultados parciales y el alcance de cada
fila se conservan en [Progreso](RUST-PROGRESO.md),
[Barrido](RUST-BARRIDO-V22.md) y [Escenarios](RUST-ESCENARIOS-V25.md).
Una prueba parcial no cierra su fila.

| Bloque | Pendiente | Estado al entrar |
|---|---|---|
| 0 | Verificación del candidato, respaldo y publicación v26 | CERRADO: [publicación y manifiesto de respaldo](RUST-RELEASE.md#ronda-v27-v26-publicada). |
| 1 | Puerta de CPU COMPLETO | CERRADO: [12 ventanas válidas](RUST-PRUEBAS-FINAL.md#confirmación-intercalada-de-reposo); v26 0,037895 % de CPU y 11,24 MiB. |
| 1.1 | Comparar los INI históricos con los de la ronda v26 | CERRADO: [mismos SHA-256 por perfil](RUST-PRUEBAS-FINAL.md#comparación-histórica-ampliada-del-reposo). |
| 1.2–1.4 | Atribuir el pico de CPU y medir por función | BLOQUEADO para el pico histórico: no se reprodujo, no hay contadores por función de esas ventanas. [Diagnóstico actual de cristal](RUST-PRUEBAS-FINAL.md#primera-comparación-diagnóstica-en-v27); el desglose restante no está verificado. |
| 2.1 | Selección y conciliación de bandeja por monitor | CERRADO con dobles: 300 rondas de selección y 300 de respuesta de otro monitor. Monitor secundario real no verificado. |
| 2.2 | Plazo, proveedor ausente/no responsivo, recuperación y acceso nativo | CERRADO con dobles: 300 rondas de caducidad y recuperación. Bloqueo real del proveedor no provocado; un proveedor que no retorna puede retener el trabajador. |
| 2.3 | Apertura y cierre por ambos controles y por clic exterior | CERRADO: [10 rondas por origen en Windows 11](RUST-PRUEBAS-FINAL.md#bandeja-en-windows-11). Tooltip y menú de icono propios no comprobados. |
| 3.1 | Finder: mínimos, recorte, orden y desplazamiento de Lista | CERRADO: [geometría y ventana de prueba](RUST-PRUEBAS-FINAL.md#finder), 75→0 px en horizontal. |
| 3.1 | Finder: estado independiente y recuperación de la rama activa en Columnas | PENDIENTE de comprobación visual directa al volver al padre. |
| 3.2 | Finder: identidad de selección y descarte en Galería | CERRADO con prueba antes/después de rutas y matriz visual. Fallo de proveedor y cambio rápido reales no verificados. |
| 3.3 | Finder: búsqueda de 20 000 entradas y entrega progresiva | CERRADO con el trabajador de búsqueda local; cancelación y ubicación prueban casos parciales en unitarias. |
| 3.4 | Finder: copia, movimiento, renombrado, Papelera, carpeta nueva, apertura por arrastre | CERRADO: arnés sobre archivos propios y cuatro renombrados de escritorio con SHA-256. |
| 3.4 | Finder: cancelar operación de shell, conservar portapapeles al fallar, Abrir con, Propiedades y arrastre de salida | PENDIENTE de verificación con fixtures. |
| 3.5 | OneDrive a demanda, UNC, USB, archivos remotos y rutas reparse en entornos reales | BLOQUEADO: sin medios aislados para la prueba y con hidratación prohibida. La simulación no certifica los proveedores. |
| B0 | Entradas numéricas: claves serializadas, gramática JSON y reloj SMTC | CERRADO con [pruebas de parser y dobles](RUST-ESCENARIOS-V25.md#b0-entradas-numéricas): 2256 lecturas de INI y dos regresiones antes/después. |
| B0 | Geometría de Dock e Isla al arrancar con límites numéricos | CERRADO: [16 arranques del portable v26](RUST-ESCENARIOS-V25.md#b0-entradas-numéricas), cuatro claves de geometría y HUD por perfil. |
| B0 | Aliases, trazas por clave y otros valores de FFI | PENDIENTE: la cobertura del parser y el humo no cubren todos los valores que entrega Windows. |
| B1 | Pánicos de Finder y reentrada en ventanas propias | CERRADO: [238 unitarias de aplicación, 49 de native y 2048 rondas en 15 clases](RUST-ESCENARIOS-V25.md#b1-pánicos-y-reentrada). La primera tanda falló en el selector del arnés; la siguiente pasó. |
| B1 | Matriz exhaustiva de mensajes, destrucción reentrante, DPI, energía y sesión | PENDIENTE: la tanda solo cubrió notificaciones síncronas seguras y las superficies enumeradas. No se cambiaron ajustes reales. |
| B2 | Unicode, 40 niveles, ruta larga, bloqueo y vistas previas truncadas | CERRADO: [pruebas de archivos propios](RUST-ESCENARIOS-V25.md#b2-límites-de-archivos). El contenido del proveedor PDF no se certifica. |
| B2 | Accesos `.lnk` rotos, 200+ favoritos, junction real, medios de gran tamaño y proveedores | PENDIENTE: faltan fixtures representativas y la comprobación de los respectivos proveedores. |
| B3 | INI inválido o bloqueado, BOM y paquete de iconos truncado | CERRADO con [pruebas de archivos propios](RUST-ESCENARIOS-V25.md#b3-configuración-ilegible). |
| B3 | Catálogo dañado, favoritos, etiquetas, historial y permisos del directorio de datos | PENDIENTE: la suite de INI no acredita esas rutas. |
| B3/B4 | Salida redirigida truncada | CERRADO: [73 líneas y resumen final en la ruta compartida](RUST-ESCENARIOS-V25.md#b3-configuración-ilegible). |
| B4 | Arranque, instancia única y cierre del Dock | CERRADO: [50 arranques y cierres](RUST-ESCENARIOS-V25.md#b4-arranque-y-cierre) y segunda invocación con el Dock de prueba vivo. |
| B4 | 200 ciclos por ventana, cerrar durante operaciones, ráfagas y pérdida de foco | PENDIENTE: no los cubre el pase de arranque y cierre. |
| B5 | Presión limitada de CPU y memoria | CERRADO: [proceso de carga propio y ciclos](RUST-ESCENARIOS-V25.md#b5-presión-de-cpu-y-memoria). |
| B5 | Uso mixto prolongado y evolución de recursos | CERRADO para v26: [1831,57 s y 424 aperturas](RUST-ESCENARIOS-V25.md#b5-presión-de-cpu-y-memoria). Pendiente en el candidato v27. |
| B6 | Lecturas de plan de energía, batería y brillo | CERRADO: [contraste de solo lectura con Windows](RUST-ESCENARIOS-V25.md#b6-lecturas-de-windows). |
| B6 | Dependencias ausentes, errores de proveedores y mensajes simulados de Windows | PENDIENTE |
| B7 | Espacio en una ventana de Explorer propia | PASÓ en el [arnés B7](RUST-ESCENARIOS-V25.md#b7-espacio-en-explorer). En el arnés final no se confirmó la selección y el foco en dos intentos; no se envió Espacio. |
| B8 | Matriz Win y latencia en el arnés | CERRADO: [300 toques marcados y sus latencias](RUST-ESCENARIOS-V25.md#b8-tecla-windows). |
| B9 | Favoritos del Dock, búsqueda del Lanzador y acceso a Ajustes | CERRADO para [arrastre, búsqueda y cierre](RUST-ESCENARIOS-V25.md#b9-barrido-del-dock-y-paneles). |
| B9 | Vistas previas del Dock, animaciones y modo juego simulado | CERRADO en arnés: `VistaPreviaDock`, `AnimVentanas` y `ModoJuego`. |
| B9 | Autoocultación, esquinas, pilas, indicador de actividad y juego real | PENDIENTE: WindowsForms no acredita cobertura ni pantalla completa exclusiva. |
| B9 | Lanzador por categorías y apertura de una app permitida; búsqueda, etiquetas, favoritos, portapapeles, Papelera y arrastre de Finder | PENDIENTE |
| B9 | Menús de barra, Centro con sesión propia y volumen reversible, periféricos, Ajustes y persistencia de widgets tras recarga | PENDIENTE |
| 5 | Lanzador: catálogo, invalidación, cachés, iconos, primer fotograma y tiempos frío/caliente | PARCIAL: [seis pares, máximo 54 ms en caliente](RUST-PRUEBAS-FINAL.md#puerta-del-candidato-retenido). Queda pendiente el recorrido integral de invalidación y corrupción. |
| 5 | Dock, barra, Isla y Centro: foco, DPI simulado, transiciones y servicios compartidos | PENDIENTE |
| 5 | Reloj, calendario, batería y reproductor; posición, orden de ventanas, Win+D y Peek | PENDIENTE |
| 5 | Música, PCM, letras y volumen por aplicación con sesión propia | PENDIENTE |
| 5 | Cristal Estático/Esmerilado/Vivo: fondo, captura, suspensión, DPI y recursos | PARCIAL: [perfil de CPU y matriz de Lupa](RUST-PRUEBAS-FINAL.md#puerta-del-candidato-retenido). El selector Vivo no acreditó capturas y falta identificar qué invalida el fondo. |
| 5 | Quick Look y Spotlight: formatos, proveedores, cancelación, resultados y orden | PENDIENTE |
| 5 | Auditoría defensiva de FFI, COM, UIA, GDI+, hilos y vida útil de recursos | PENDIENTE |
| 5 | Bitmap decodificado desde bytes y sesión WASAPI/SMTC propia | CERRADO con [pruebas nativas y de aplicación](RUST-PRUEBAS-FINAL.md#vida-útil-de-imágenes-gdi). |
| 5 | `CoreMessaging 0xE0464645`, origen y reproducción | BLOQUEADO: [sin recurrencia en los registros ni en B4](RUST-PRUEBAS-FINAL.md#seguimiento-de-coremessaging); falta una reproducción con pila. |
| 6 | Equivalencia de README y LEEME, enlaces y comandos | CERRADO para v26: README bilingüe actualizado al paquete publicado; LEEME fuente y copias publicadas idénticos. |
| 7 | Verificación, compatibilidad y publicación de v27 | RETENIDO: [COMPLETO 0,874910 % sobre 0,1 %](RUST-PRUEBAS-FINAL.md#puerta-del-candidato-retenido). v26 sigue publicada. |
| Manual | Win y Espacio físicos | BLOQUEADO: las pruebas automatizadas solo envían entrada sintética |
| Compatibilidad | Windows 10, monitor secundario, escala física, 144 Hz, dispositivos/radios, juegos reales, Explorer reiniciado, UNC/USB/OneDrive y mantenimiento real | BLOQUEADO: fuera del entorno o de las acciones autorizadas |
