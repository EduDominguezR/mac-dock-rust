# Forense v22: tecla Windows

## Ronda v23: hook instalado en Windows 11

Dos exportaciones, `c608f19` (ANTES) y `0cf2671` (DESPUÉS), con
la admisión de Win marcado habilitada solo en el arnés. El conductor
usó `SendInput`; no envió `MacDockWinTap` ni invocó el Lanzador
directamente. El modo `--primer-plano` no instala el hook, por lo
que se excluyeron los ensayos iniciales que lo usaron. Pasadas
válidas con `--datos`, `HideTaskbar=0` y una ventana de prueba propia.

| Toque breve, integración activa | Enviados | Cierres | Inicio + Lanzador | Inicio suprimido | Una apertura / un cierre |
|---|---:|---:|---:|---:|---:|
| ANTES, arranques separados | 2 | 2 | 0 observadas | 0 | 0 / 0 |
| DESPUÉS, izquierda/derecha alternadas | 300 | 0 | 0 observadas | 300 | 150 / 150 |
| DESPUÉS, árbol final `893191d` | 300 | 0 | 0 observadas | 300 | 150 / 150 |

ANTES se cerró en el primer toque de cada arranque, Win izquierda
de 27 ms y Win derecha de 27 ms. Eventos Application Error 29046
y 29058: `0xc0000409`. Ambos `error.log` registran `RefCell already
borrowed` en `win32.rs:1954:26` de la exportación instrumentada.
El proceso aún aparecía vivo en el sondeo al registrar cada toque;
el cierre se confirmó después en el evento. La reentrada del
callback sí se reprodujo. No se observó la coincidencia original
ni se identificó en una traza qué evento causó la reentrada.

DESPUÉS: Win desactivada en el INI, 6/6 Inicio y sin Lanzador; Win
sostenida 1 s, 6/6 Inicio y sin Lanzador; Win+Izquierda, 4/4 movieron
la ventana de prueba sin abrir Inicio ni Lanzador. No hubo cierre ni
`error.log` en esos lotes. Inicio se observó por ventana visible en
primer plano (sin ocultación DWM); la coincidencia se buscó por
muestreo, que no descarta transiciones más breves que el intervalo.

Evidencia en `%TEMP%\opencode\v23`: `toques-antes-122941-531`,
`toques-antes-144333-757`, `toques-despues-123020-397`,
`toques-despues-123151-774`, `toques-despues-123508-756`,
`toques-despues-123824-823`, `toques-despues-123858-202` y
`toques-despues-144129-046`. La tecla física queda pendiente.
Los dos cierres se copiaron también a `v23\forense`, con seis
archivos cotejados en `SHA256.csv`.

Árbol final: `toques-arnes-final-144923-203` y
`toques-arnes-final-145302-749`. Solo el primer toque de la segunda
serie comenzó con Ajustes visible: se abrió el Lanzador y se cerró
Ajustes. Los 149 posteriores de esa serie no cuentan como toques con
Ajustes abierto. Desde la pulsación inicial hasta el primer sondeo
con cambio visible, p95 de apertura/cierre 126/123 ms, máximos 136/137
ms. Incluye el tiempo de mantener la tecla y el intervalo del sondeo;
no es latencia del callback ni el banco de Lanzador caliente.
Otros 12 toques con puntero sobre el Dock alternaron el Lanzador sin
cierre ni Inicio observado (`toques-arnes-final-155205-192`). Win+E no
abrió el Lanzador; tampoco se detectó un HWND nuevo de Explorer en
1,42 s y se deja la acción nativa **NO VERIFICADA**
(`toques-arnes-final-155246-071\win-e.json`).

## Investigación original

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
