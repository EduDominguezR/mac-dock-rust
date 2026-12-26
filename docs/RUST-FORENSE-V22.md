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

La corrección envía la máscara antes de devolver el `keyup` a la
cadena, etiqueta la pareja `0xE8` y publica el mensaje al Dock solo
si `SendInput` acepta ambas entradas. El orden de entrega que
observa Inicio y su reacción a una pulsación real no están medidos.

Por separado, la ruta anterior consultaba DND y el escritorio de
entrada dentro del hook, y volvía a comprobarlos al recibir el
mensaje. Esas rutas son riesgos de latencia y de divergencia de
decisión; el volcado disponible no demuestra que hayan provocado
este cierre. No hay evidencia de que el fallo se originara al
activar el HWND del Lanzador. El incidente histórico
`CoreMessaging.dll` (`0xE0464645`) sigue abierto.

## Segundo defecto: la orden Win no cerraba el Lanzador

En el primer release v22 (`EC5C1CDB…2798D2`), se reprodujo una
segunda falla enviando el mensaje registrado `MacDockWinTap` al
HWND del Dock propio. El primer mensaje abrió el Lanzador; el
segundo dejó la ventana visible 5 015 ms después. El PID seguía
vivo. Registro: `v22\humo-candidato-101534-653\mensajes.csv`.
Es una repetición del camino de UI posterior al hook; no simula
un toque físico ni la respuesta de Inicio.

El consumidor trataba Win igual que una petición explícita de
activar el Lanzador. `ee07bc4` separa las peticiones: Win conmuta,
mientras las aperturas explícitas conservan su comportamiento.
La ventana aplica la orden en su bucle, sin activar o cerrar un
HWND bajo el préstamo de estado del Dock. Los toques pendientes
guardan paridad y el fundido puede aceptar una reapertura.

En el release final (`8AFA6A96…F29AD59`), cuatro mensajes al PID
11672 abrieron, cerraron, reabrieron y cerraron en 26,06 / 25,79 /
35,32 / 47,32 ms. El PID se mantuvo vivo y terminó al solicitar
el cierre. Evidencia: `v22\humo-candidato-102035-655\humo.json`.
El tiempo incluye el sondeo del observador. Pulsaciones Win
físicas: cero en ambos releases.
