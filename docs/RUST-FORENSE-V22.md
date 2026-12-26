# Forense v22: tecla Windows

Base `c608f192d8682aecad8db16aa8ae13fc833aa01b`; el ejecutable
publicado v21 coincide con el candidato v20 (`CEFC29FA…778C746`).
Se copiaron en modo de solo lectura `error.log` y seis eventos de
aplicación de las últimas 48 horas a `%TEMP%\opencode\v22\forense`.
No se encontraron volcados en la carpeta inspeccionada.

## Cierre observado

`error.log`, líneas 5201–5203, 26/12/2026 09:35:40 hora local:

```text
panic: panicked at crates\macdock-native\src\win32.rs:1948:26:
RefCell already borrowed
Hilo: sin nombre
```

La pila publicada no tiene símbolos útiles. El evento Application
Error 1000, registro 29025, coincide en el segundo (17:35:40 UTC).
Ruta: `Releases-rust\MacDock.exe`. PID `0x3950`, excepción
`0xc0000409`, módulo `MacDock.exe`, desplazamiento `0x14c9c5`.
WER: registros 29026 y 29027, ambos 1001. No se encontró evento 1002
de MacDock en la consulta. El evento anterior 28852 corresponde al
candidato v16, no al EXE actual.

## Qué acredita el registro

La línea exacta en `c608f19` es `let mut slot = h.borrow_mut()` en
`keyboard_hook_proc`. El sitio está fuera del `catch_unwind` y la
configuración de release usa `panic = "abort"`. Se acredita una
segunda entrada al préstamo del handler de teclado; el registro no
identifica qué evento la causó. El toque Win llama a `SendInput`
para enmascarar Inicio mientras el préstamo sigue activo. Es la
hipótesis que explica el cierre informado; el log no registra la
visibilidad de Inicio ni del Lanzador. `0xc0000409` por sí solo
tampoco identifica el origen de la reentrada.

Por separado, la ruta anterior consultaba DND y el escritorio de
entrada dentro del hook, y volvía a comprobarlos al recibir el
mensaje. Esas rutas son riesgos de latencia y de divergencia de
decisión; el volcado disponible no demuestra que hayan provocado
este cierre. No hay evidencia de que el fallo se originara al
activar el HWND del Lanzador. El incidente histórico
`CoreMessaging.dll` (`0xE0464645`) sigue abierto.
