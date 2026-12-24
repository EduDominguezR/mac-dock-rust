# MacDock Rust v14: incidente del 23 de diciembre de 2026

**Parada obligatoria.** El historial de `05387d2` contiene 12
identificadores. La consulta del 23/12/2026 a las 22:28:21 (Tijuana,
UTC−08:00) devolvió 14 registros: 11 del historial y tres con
identificadores distintos. Solo uno corresponde al archivo de E13
autorizado. Los dos registros adicionales incumplen la guarda.

## Detecciones

Los tres registros tienen `ThreatName=Trojan:Win32/Bearfoos.A!ml`,
`ThreatID=2147731250`, `ActionSuccess=True` y `CleaningActionID=2`
(cuarentena). Las horas de la tabla son del 23/12/2026 en Tijuana.
Las rutas relativas corresponden a la raíz del proyecto
`C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust`.

| Registro | `DetectionID` | Primera detección | Remediación | `ProcessName` | Recurso |
|---|---|---|---|---|---|
| Fuera de la línea base | `{EA30628D-E5B5-4314-BCDD-85803F30696F}` | 22:18:09.859 | 22:18:33.415 | `C:\Windows\System32\svchost.exe` | `dist-rust\MacDock.exe`; el registro también incluye `process:_pid:9888,ProcessStart:134425666580589473` |
| Fuera de la línea base | `{9C275541-D703-4AB4-A6D3-9B6FB000622D}` | 22:18:25.982 | 22:18:33.469 | `C:\Windows\System32\svchost.exe` | `dist-rust\MacDock.exe` |
| E13, aceptado | `{0D808DD2-0A78-47C0-BDD0-6AB610B3D13A}` | 22:18:49.489 | 22:19:08.261 | `C:\Windows\explorer.exe` | `Releases-rust\MacDock.exe` |

SHA-256 de v9 asociado a E13 según el manifiesto documentado
anteriormente y la identificación del usuario:
`30DC8DBF54F58FCE9F12E49A345A9A9FFEB10A8D32E5E8A182076F41034E9388`.
No se recalculó sobre el archivo en cuarentena.

El sufijo `!ml` identifica el nombre de la clasificación. E13 solo
incluye un recurso de archivo; el primer registro de `dist-rust`
incluye también un recurso de proceso. Los campos disponibles no
identifican por sí solos el origen del análisis ni acreditan que
Defender terminara el proceso de MacDock.

## Cronología y conclusión

| Hora local | Evidencia |
|---|---|
| Aproximadamente 22:18 | El usuario abrió Ajustes con la Isla activa, observó retraso y después el cierre del Dock. No hay marcas horarias independientes para esos tres hechos. |
| 22:18:09.859–22:18:33.469 | Defender registró las dos detecciones de `dist-rust\MacDock.exe` y su cuarentena. |
| 22:18:49.489–22:19:08.261 | Defender registró E13 y la cuarentena de `Releases-rust\MacDock.exe`. |

**Causa del retraso y del cierre: indeterminada.** Está confirmada la
cuarentena; no consta una hora de salida del Dock, un código de
excepción ni una línea `panic:` correlacionada. Tras activarse la
parada no se consultaron los registros Operational y Application ni
se copiaron `error.log` o `config.ini`. La distinción entre
terminación por Defender, pánico de Rust u otra causa queda
**NO VERIFICADA**.

**Sin publicación.** No se ejecutó ningún binario de MacDock ni se
cambió Defender. Los cambios de producto, la reproducción, las
pruebas, las comparativas y la limpieza quedan **NO VERIFICADOS**
por la parada. La comprobación de los 39 hashes de C# quedó
pendiente. Espacio libre observado: **39 247 015 936 B**; no hubo
limpieza ni medición posterior. Evidencia:
`%TEMP%\opencode\v14\forense\defender-diferencias.json`.
