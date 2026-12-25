# MacDock Rust v14: incidente del 23 de diciembre de 2026

**Guarda de la primera ronda (sustituida en v14b).** El historial de `05387d2` contiene 12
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

## Continuación v14b

La guarda revisada acepta los tres identificadores de la tabla como
**un solo incidente E13**. La consulta de entrada encontró 11 de los
12 identificadores históricos, los tres de E13 y ninguno adicional.
Los 39 SHA-256 de `src/*.cs` coincidieron con `mac-os-main`.

| Hora en Tijuana | Evidencia adicional |
|---|---|
| 22:17:38.058 | `ProcessStart` del PID 9888, convertido desde FILETIME. Coincide con el PID `0x26A0` y la hora de inicio del evento Application 1000. |
| 22:18:09.875 | Defender 1116, registro 10339: detección local, tipo `Concreto`, protección en tiempo real, inicialmente sobre `dist-rust\MacDock.exe`. Pasaron 31,817 s desde el arranque hasta el evento. |
| 22:18:25 | La copia de `error.log` registra `panic` en `settings_window.rs:2696:40`: `RefCell already borrowed`. En `44248a6` esa línea toma el préstamo mutable al entrar en el manejador de Ajustes. |
| 22:18:26.008 | Application 1000, registro 28697: el PID 9888 falla en `dist-rust\MacDock.exe`, módulo `MacDock.exe`, excepción `0xc0000409`, desplazamiento `0x131805`. |
| 22:18:28.250 y 22:18:30.179 | WER 1001, registros 28698 y 28699: `BEX64`, mismo informe, firma `c0000409` y parámetro `7`. No se encontró un 1002 de MacDock entre las 18:00 y medianoche. |
| 22:18:33.417 | Defender 1117, registro 10342: cuarentena completada (`0x00000000`), con recurso de archivo y referencia al PID 9888. Pasaron 23,542 s desde el primer 1116; el evento de fallo ya estaba registrado. |
| 22:18:49.675–22:19:08.265 | Registros 10345–10346: detección `FastPath` y cuarentena de la copia de `Releases-rust`, ambas en protección en tiempo real. |

**Conclusión B para el cierre:** el pánico por préstamo reentrante
inmediatamente anterior al *fail-fast* es la explicación respaldada
por el log y WER. La detección ya estaba en curso, pero la cuarentena
registrada llegó después del evento de fallo. El mensaje concreto que
reentró y la causa del retraso previo siguen **NO VERIFICADOS**.
Clasificar toda la secuencia como terminación externa o dar por casual
la apertura de Ajustes contradice o excede la evidencia.

Entre las 22:00 y las 23:00, de los identificadores solicitados,
Operational solo devolvió 1116 y 1117. No consta un evento 1015 ni
un 5007 en esa ventana; las etiquetas `Concreto`, `FastPath` y `!ml`
no identifican por sí solas el clasificador ni prueban participación
de la nube o bloqueo a primera vista.

La copia de `config.ini` tenía Isla, medios de Isla, visualizador,
Quick Look para Explorer, toque de Win para el Lanzador, Spotlight,
menú de escritorio, ocultación de barra y widget de reloj habilitados.
El Lanzador no tenía atajo adicional y las letras en línea estaban
desactivadas. Es el estado copiado después del incidente, no un
volcado del proceso al fallar. La última escritura del EXE ausente y
si era su primera ejecución quedan **NO VERIFICADAS**; la fecha del
manifiesto de hashes no es la fecha de escritura del ejecutable.

Evidencia de solo lectura: `%TEMP%\opencode\v14\forense\`.

## Comprobación de v16

`44248a6:rust/crates/macdock-app/src/settings_window.rs:2696` toma
`state_handler.borrow_mut()` antes de examinar el mensaje. Con ese
préstamo vivo, `WM_LBUTTONUP` podía llamar a `ReleaseCapture` y
recibir `WM_CAPTURECHANGED`; `WM_LBUTTONDOWN` también podía
recibir avisos de activación al llamar a `activate_window`.
La copia del log registra el fallo del préstamo, sin traza de
mensajes ni identificador del mensaje entrante. El mensaje
concreto de E13 sigue **NO VERIFICADO**.
