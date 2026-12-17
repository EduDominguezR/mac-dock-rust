# Validación visual y de memoria de MacDock 2.0 (Rust)

`tools\validar-rust.ps1` agrupa en una ejecución las puertas que
requieren un escritorio desbloqueado y no se repite el mismo binario
para cada comprobación. El script **no instala, no publica y no recrea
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

```powershell
# Compila el arnés (debug) y un release de medición en %TEMP%.
# Mide BASE y COMPLETO; cada uno tarda unos 3 min 40 s por la espera
# inicial y la ventana de 180 s. La compilación suma unos 4-8 min.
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
| `MACDOCK_TEST_STABILITY_CYCLES=60` | 25–60 s | Solo cubre Lanzador y Centro. |
| `MACDOCK_TEST_STABILITY_SWITCH=1` | 5–15 s | Cierra Finder, Spotlight y Periféricos por título; no comprueba hover, reloj ni cesión desde cada ventana. |
| Puerta visual del Dock | 1–3 min | Reutiliza `tools\visual-diff.ps1`. Requiere un juez original autorizado. Sin él queda NO VERIFICADA y no usa el ejecutable marcado. |
| BASE: 3 × 60 s, 36 muestras y CPU 180 s | 3 min 40 s | NO VERIFICADA hasta ejecutar el script. |
| COMPLETO: igual, con `-ConfigCompleto` | +3 min 40 s | El script exige el archivo de configuración; no se inventa un tope. |
| Cada `-ConfigIncrementos` | +3 min 40 s | Un archivo por incremento (por ejemplo, mezclador o vidrio). |
| Total mínimo sin compilar, BASE+COMPLETO | ~9 min | Sin puerta del Dock ni incrementos. |

**NO VERIFICADO**: hover y animación del Dock con Finder/Spotlight/Ajustes/
Lanzador/Centro/popup abiertos, 60 ciclos por ventana y reloj de la barra.
Esos arneses todavía no existen; no se declara Q2 superada. Tampoco se
incluyen aquí pruebas de hardware ni reproductores reales.
