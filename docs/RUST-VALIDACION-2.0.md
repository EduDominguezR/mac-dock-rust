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
| Lanzador: escritura y píxeles en pantalla | APROBADO | Una configuración del escritorio: la tecla produjo `a` y cambiaron 953 píxeles de la caja. DPI, temas y recuperación de foco: PENDIENTE. |
| Lote de escritorio | PENDIENTE | No ejecutado en esta continuación. |
| Finder con carpeta grande y Centro con Aplicaciones en Cápsulas | PENDIENTE | Tarjeta en acordeón dentro del Centro, iconos reales y pruebas unitarias fuera de pantalla; el arnés prepara 2048 archivos aislados y selecciona Cápsulas. Sin ejecución de escritorio. |
| Aplicaciones en Clásico | PENDIENTE | Popup con la tarjeta compartida y 60 ciclos añadidos a `MACDOCK_TEST_STABILITY_CYCLES`; sin ejecución de escritorio. |
| Puerta unitaria aislada | APROBADO para `macdock-app` con arnés | 167 pruebas; se excluyó la consulta de hardware del Centro. Se usó únicamente el artefacto de prueba de Cargo, escaneado por ruta exacta. |
| B1: cristal Vivo | PARCIAL | El trabajador descarta solicitudes abandonadas antes de capturar y omite su procesamiento si se cancelan durante la captura. Quedan pendientes la detección de cambios del fondo compuesto y las mediciones por superficie. |
| B3: iconos de Finder | PARCIAL | Los marcadores y puntos de reanálisis usan iconos de asociación por extensión o carpeta, sin pasar al Shell la ruta. Los iconos y la galería comparten hasta 32 tareas en vuelo. Pruebas de selección de proveedor y del límite superadas; OneDrive real y cota de enumeraciones pendientes. |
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

**NO VERIFICADO**: matriz visual del escritorio, hardware real y perfil
COMPLETO con sesión SMTC propia. El arnés no cierra el historial del
fallo de CoreMessaging.
