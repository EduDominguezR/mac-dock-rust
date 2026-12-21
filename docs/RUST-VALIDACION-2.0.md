# Validación visual y de memoria de MacDock 2.0 (Rust)

`tools\validar-rust.ps1` ejecuta toda la puerta o un caso de escritorio
por separado. El script **no instala, no publica y no recrea
los ejecutables marcados por Defender**.

## Requisitos antes de ejecutarlo

- Ejecutarlo desde una sesión desbloqueada. Cada paso vuelve a consultar
  la guarda de `visual-diff.ps1` (`OpenInputDesktop`, primer plano y
  bloqueo por `LockApp`/`LogonUI`).
- No debe haber ningún proceso MacDock abierto. El script se niega a
  continuar en ese caso.
- Si se indica `-OriginalExe`, la copia debe estar bajo
  `%TEMP%\opencode`, con su `-OriginalSha256` de 64 caracteres
  hexadecimales. Para la puerta del Dock puede usarse una copia del
  juez C# autorizada; verificar su procedencia antes de pasarla. El
  script no extrae ni reconstruye el paquete marcado del proyecto.
- No toca el volumen maestro ni lanza aplicaciones del usuario.

## Ejecución

Lote de escritorio, sin release ni mediciones de memoria:

```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -SoloArnes
```

### Matriz de la continuación

| Comprobación | Estado | Evidencia o condición |
|---|---|---|
| Análisis sintáctico del guion | APROBADO | El analizador de PowerShell no encontró errores. |
| Formato y Clippy de todo el workspace | APROBADO | `fmt --check` y `clippy --all-targets --all-features -- -D warnings`, GNU x64. |
| B6: Lanzador, escritura y foco | APROBADO | Seis casos en escritorio, con escalas de dibujo 100/125/150 % y ambos temas. Cesión al Dock y regreso al buscador verificados por HWND; `WM_KEYDOWN` produjo `a`. Repetido el 20/12/2026 con el arnés de la entrega. |
| Lote de escritorio | APROBADO con el arnés | `-SoloArnes` superado en `0bcefd5` (`validar-rust-20261220-195649-666`): 60 ciclos con `fallos=0` y centro 120, Finder 60 y resto 60 verificaciones; cesión/cierre, ticks, tecla Win del Lanzador, texto de Ajustes y descargas. `cierres-0xE0464645=0` en las tres corridas. Escritorio real del usuario pendiente. |
| Finder con carpeta grande y Centro con Aplicaciones en Cápsulas | APROBADO con el arnés | Tarjeta en acordeón dentro del Centro, iconos reales y pruebas unitarias fuera de pantalla; el arnés prepara 2048 archivos aislados, selecciona Cápsulas y cierra/abre en los 60 ciclos (`Centro de Control: 120`, `Finder: 60`, `fallos=0`, `peor-mezclador=268 ms`). Escritorio real del usuario pendiente. |
| Aplicaciones en Clásico | APROBADO con el arnés | Popup con la tarjeta compartida y 60 ciclos en `MACDOCK_TEST_STABILITY_CYCLES` (`peor-clasico-aplicaciones=1016 ms`, `fallos=0`, `validar-rust-20261220-195649-666`). Escritorio real del usuario pendiente. |
| Puerta unitaria aislada (B11) | APROBADO con y sin arnés en todo el workspace | Sobre `0bcefd5`: Clippy `-D warnings` y formato sin avisos; 17 corridas aisladas en 0 (15 paquetes sin arnés y `macdock-native`/`macdock-app` con arnés) en `%TEMP%\opencode\puerta-calidad-20261220-2008.log`. Se excluyó la consulta de hardware del Centro. La puerta espera al PID de cada artefacto de Cargo, escaneado por ruta exacta. |
| B1: cristal Vivo | PARCIAL | Las siete categorías tienen medición antes y después. Capturas compartidas a ≤4 Hz y reutilización del procesamiento para imágenes reducidas iguales. Pendiente sustituir el sondeo GDI; cinco categorías superaron 0,1 % después del cambio. Datos en `RUST-MEMORIA.md`. |
| B9: perfil COMPLETO en reposo | MEDIDO | Centro Clásico y Cápsulas con y sin Aplicaciones, Lanzador y superficies persistentes, sin reproducción. GPU por PID sin muestras. Configuración, incrementos medidos y presupuesto provisional en `RUST-MEMORIA.md`. |
| B3: iconos y trabajo pendiente de Finder | APROBADO en código y pruebas | Marcadores y puntos de reanálisis usan iconos de asociación por extensión o carpeta, sin entregar al Shell la ruta. Hasta 32 trabajos de imagen y ocho de enumeración o búsqueda en todo el proceso; canales de filas de ocho lotes. Verificados el icono real de asociación sin archivo y ambas cotas. La lectura de atributos de OneDrive encontró 50 entradas, sin marcadores ni reanálisis; un marcador real permanece NO VERIFICADO. |
| A6: Finder en ventana estrecha | APROBADO fuera de pantalla | 72 renders en 650 × 500 unidades lógicas: cuatro vistas, dos temas, 100/125/150 %, carpeta con 2053 entradas, perfil real y raíz de OneDrive. Las dos raíces reales se enumeraron en solo lectura. |
| Windows 10, varios monitores, 144 Hz y Bluetooth | PENDIENTE | Sin comprobación en esos equipos. |
| Instalación real | NO APLICA | Este lote no instala. |

```powershell
# Ejecuta un solo caso con el arnés existente.
powershell -NoProfile -ExecutionPolicy RemoteSigned -File tools\validar-rust.ps1 `
  -RustExe "$env:TEMP\opencode\macdock-rust-target\debug\MacDock.exe" -CasoArnes Ciclos

# Puerta completa: el segundo perfil se registra como PARCIAL porque
# configurar funciones no acredita una sesión SMTC propia ni su uso.
powershell -NoProfile -ExecutionPolicy RemoteSigned -File tools\validar-rust.ps1 `
  -ConfigCompleto "$env:TEMP\opencode\config-completo.ini"

# Con puerta del Dock y estudios de incremento:
powershell -NoProfile -ExecutionPolicy RemoteSigned -File tools\validar-rust.ps1 `
  -OriginalExe "$env:TEMP\opencode\autorizado\MacDock.exe" `
  -OriginalSha256 "<SHA-256 completo>" `
  -ConfigCompleto "$env:TEMP\opencode\config-completo.ini" `
  -ConfigIncrementos "$env:TEMP\opencode\config-incremento-audio.ini", `
                      "$env:TEMP\opencode\config-incremento-vidrio.ini"
```

Si el primer intento de Defender falla con `0x80070002`, se usa
`MpCmdRun.exe` sobre el mismo archivo. Cualquier detección nueva o sobre
una ruta escaneada detiene el script con `ThreatName`, `ProcessName`,
fecha y recursos. No modifica Defender.

## Qué comprueba y qué falta

| Comprobación | Tiempo aproximado | Estado |
|---|---:|---|
| Escaneo estático del arnés y del release, una vez por binario | 40 s | Se repite el control del historial después de cada corrida. |
| `MACDOCK_TEST_STABILITY_CYCLES=60` | Hasta 300 s por intento | Lanzador, Centro, mezclador, Finder, Spotlight, Ajustes, Quick Look, Periféricos, widgets y reproductor. |
| `MACDOCK_TEST_STABILITY_SWITCH=1` | Hasta 90 s | Comprueba cesión y cierre de ventanas propias. |
| `Ticks`, `WinTap`, `Ajustes`, `Descargas` | Hasta 30 s por caso | Casos individuales; resultados del cierre en `RUST-PROGRESO.md`. |
| Puerta visual del Dock | 1–3 min | Reutiliza `tools\visual-diff.ps1`. Requiere un juez original autorizado. Sin él queda NO VERIFICADA y no usa el ejecutable marcado. |
| BASE: 3 × 60 s, 36 muestras y CPU 180 s | ~3 min 10 s | Mediciones del cierre en `RUST-MEMORIA.md`. |
| PARCIAL: igual, con `-ConfigCompleto` opcional | +3 min 10 s | El script genera un perfil parcial si no se suministra el archivo. |
| Cada `-ConfigIncrementos` | +3 min 40 s | Un archivo por incremento (por ejemplo, mezclador o vidrio). |
| BASE y PARCIAL | ~6 min 20 s de medición | Más compilación, escaneo y casos del arnés. |

**NO VERIFICADO**: hardware real y perfil con reproducción activa.

El fallo `0xE0464645` de `CoreMessaging.dll` en los ciclos rápidos se
reproducía cuando el proceso se quedaba sin ventanas entre cierres; el
producto conserva el Dock y el arnés mantiene una ventana oculta
(`0bcefd5`). Desde entonces `-SoloArnes` y `-CasoArnes Ciclos` cierran
con `cierres-0xE0464645=0` (`validar-rust-20261220-195649-666`, arnés
`C5888F61348583BB4E9AF1E4A82E363CF7A6EDC55B1534BAC5451F26393CFC5C`);
el binario release sigue sin ejecutarse y el fallo fuera del arnés no
se ha reproducido.

### B6 · Escritura y recuperación del foco

Al volver del Dock con un clic en el buscador, la primera prueba terminó
con `0xC0000409`: se activaba el Lanzador dentro del préstamo mutable del
estado, aunque la activación puede volver al manejador de mensajes.
El clic ahora activa antes de tomar ese préstamo.

`-CasoArnes Lanzador` aprobó los seis casos con el artefacto escaneado
`C561BDB5AEB994C4C118607B9D5ED709E86BCC5F3357C7B0A9931ADAEC5DA670`
(20/12/2026; la corrida previa con `47F3F3E3…` dio la misma matriz).
Tiempos acumulados desde la entrada, en ms; no se cambió el DPI del monitor.

| Escala y tema | Ventana | Esqueleto | Catálogo | Resultados | Iconos | Píxeles de búsqueda distintos |
|---|---:|---:|---:|---:|---:|---:|
| 100 % claro | 0 | 14 | 320 | 328 | 622 | 719 |
| 100 % oscuro | 0 | 17 | 313 | 323 | 623 | 719 |
| 125 % claro | 1 | 18 | 321 | 333 | 613 | 953 |
| 125 % oscuro | 0 | 19 | 321 | 334 | 623 | 953 |
| 150 % claro | 0 | 19 | 321 | 338 | 631 | 1395 |
| 150 % oscuro | 0 | 18 | 328 | 341 | 656 | 1395 |

En los seis casos: cesión al Dock 2–3 ms, recuperación del foco en la
búsqueda 8–11 ms, escritura 7–24 ms, 142 entradas y 18 iconos; la
consulta `a` dejó fila 1 y el clic se atendió con la ventana cerrada
(`MACDOCK_TEST_LAUNCHER_STEPS=1`, el arnés intercepta el lanzamiento).
Trazas en `%TEMP%\opencode\validar-rust-20261220-184310-131` y
`validar-rust-20261219-222252-570`.

### A6 · Finder estrecho

La vista Iconos dibujaba el nombre de la última fila sobre el pie porque
solo comprobaba el inicio de la celda. Se recorta la cuadrícula al área de
contenido. Lista y Galería usaban anchos fijos aunque no cupieran: ahora
priorizan el nombre y conservan la fecha cuando cabe completa. La cabecera
ordenable usa esos mismos anchos. El buscador muestra el texto corto
«Buscar» cuando la ayuda completa se cortaría.

Comparación visual de muestra antes y después en
`%TEMP%\opencode\validar-rust-20261219-222753-914` y
`%TEMP%\opencode\validar-rust-20261219-223537-987`.

`-CasoArnes FinderVisual` volvió a pasar el 20/12/2026 con el arnés
`C561BDB5…`: 72 renders en 650 × 500, 812 × 625 y 975 × 750 (100, 125 y
150 %) × dos temas × cuatro vistas (Iconos, Lista, Columnas, Galería)
sobre la carpeta de 2053 archivos, el perfil real (15 filas) y la raíz de
OneDrive (7 filas). Trazas en
`%TEMP%\opencode\validar-rust-20261220-184357-643\…\finder-matriz\matriz.txt`.
La matriz acredita geometría, texto y selección; no solicita miniaturas
ni iconos de las rutas reales y no modifica archivos del perfil ni de
OneDrive.
