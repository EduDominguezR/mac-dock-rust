# Escenarios de la ronda v25

Base: `e8b53c0`. La entrega publicada sigue siendo v23. Las pruebas
interactivas usan una instancia con `--datos` en `%TEMP%\opencode\v25`
y verifican el propietario de la ventana antes de enviar entrada.
La entrada sintética no verifica las teclas físicas.

| Lote | Escenarios | Criterio | Estado |
|---|---|---|---|
| A | Foco, hit-test, hover, Win y Espacio, capturas, humo con Bloc de notas aislado | La entrada llega a la ventana propia y se observa el efecto | Parcial: Espacio se detuvo al detectar ventanas de Explorer ya abiertas. El Bloc de notas registrado puede restaurar pestañas del usuario. |
| B1 | Arranque, instancia única y cierre | Segunda invocación y salida sin procesos propios sobrantes | Pendiente en v25 |
| B2 | Configuración, datos propios truncados y errores de E/S | Estado coherente, sin pérdida de datos ajenos ni cierre inesperado | Parcial: regresión de `Magnification=NaN` reproducida y corregida. |
| B3 | Mensajes y reentrada de superficies propias | Apertura, reversión y cierre sin pánico | Pendiente en v25 |
| B4 | Recursos y carga limitada | Sin crecimiento lineal tras 60 ciclos ni nuevos handles propios | Pendiente en v25 |
| B5 | Dock, favoritos, autoocultación, barra y Modo juego | Cambios de estado observados con una ventana elegible | Parcial: foco de ventana sin bordes; falta acreditar el modo exclusivo y la autoocultación. |
| B6 | Lanzador, Spotlight, Finder y Quick Look | Resultado visible; operaciones solo sobre fixtures y cierre confirmado | Parcial: búsqueda en Lanzador y `2+2` en Spotlight |
| B7 | Isla, widgets, Ajustes, Centro y cristal | Interacción visible, persistencia y restauración cuando aplique | Parcial: expansión de Isla, arrastre de reloj por encima de ventanas, ajuste de tamaño de iconos y cambio de fondo en Cristal Vivo. |

Pulsaciones físicas, Windows 10, segundo monitor, cambios reales de DPI,
radios, juegos, OneDrive a demanda, UNC/USB e instalación y desinstalación
reales quedan fuera de esta campaña. El cambio de versión requiere además
las puertas de compilación, estabilidad, escaneo, recursos y reposo.

## Continuación v26

La Parte B requiere que v25 esté publicada. No se reabre ni se
reinicia el barrido anterior: sus resultados parciales se conservan.

| Lote | Casos nuevos | Estado |
|---|---|---|
| B0 | Entradas numéricas externas y límites por clave de configuración | PENDIENTE |
| B1 | Pánicos y reentrada en procedimientos de ventana propios | PENDIENTE |
| B2 | Nombres, árboles, formatos dañados y bloqueos de archivos de prueba | PENDIENTE |
| B3 | Corrupción de configuración y caché con datos aislados | PENDIENTE |
| B4 | Ciclo de vida, foco y temporización | PENDIENTE |
| B5 | Carga propia limitada y recursos en uso mixto | PENDIENTE |
| B6 | Ausencias y fallos de dependencias con dobles o lectura | PENDIENTE |
| B7 | Espacio en una nueva ventana de Explorer identificada por HWND y carpeta propia | PENDIENTE |
| B8 | Regresión de Win y latencia del hook | PENDIENTE |
| B9 | Filas aptas del barrido de escritorio | PENDIENTE |

Observación de la Parte A para B3/B4: al redirigir stdout del arnés
Isla solo se conservó la primera línea, aunque el proceso terminó
con código 0. `console_println` cierra el resultado de `GetStdHandle`
cuando falla `CONOUT$`. Queda pendiente la regresión de salida
redirigida y la corrección en la Parte B.
