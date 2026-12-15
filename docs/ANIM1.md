# ANIM1: la animacion de apertura no funcionaba por configuracion (causa A)

Base `8d48d9a`. Compilaciones de prueba en `%TEMP%\opencode\ANIM1\bin` (mismo `csc` y parametros
que `build.ps1`, defines `L1_TEST,PERF_TEST`), ya borradas en la limpieza final. El binario
release de comprobacion no se ejecuto. Sin cambios en `dist\` ni `Releases\`: el campo
REPUBLISH no venia relleno y, al ser causa A, no hay correccion que publicar.

## Causa: dos interruptores en serie, ambos apagados en la sesion de prueba

1. **MacDock**: `AnimVentanas` vale `false` por defecto (`Config` en `src\Dock.cs`). Con el
   interruptor general apagado, `WindowAnimationManager.OnWindowEvent` sale sin animar. Es el
   valor de una instalacion nueva o de una carpeta `--datos` fresca. En Ajustes >
   Animaciones esta como «Animaciones de ventanas»; «Animar al abrir» (`AnimAbrirScale`)
   viene encendido por defecto y no es el problema.
2. **Windows**: `Ui.ClientAreaAnimation` (`SPI_GETCLIENTAREAANIMATION`) devolvio **False** en
   esta sesion. MacDock respeta el ajuste de movimiento reducido de Windows a proposito: con
   el apagado registra `apertura omitida ... motivo=ClientAreaAnimation=0` y no anima aunque
   el interruptor de MacDock este encendido. Se resintoniza solo al cambiar el ajuste
   (`WM_SETTINGCHANGE` en `Dock.WndProc` -> `SyncAnimConfig`).

Para que vuelva a animar hacen falta los dos: activar «Animaciones de ventanas» en Ajustes >
Animaciones de MacDock y activar los efectos de animacion en Configuracion de Windows
(Accesibilidad > Efectos visuales). No se cambio ningun valor por defecto.

## Evidencia (arnes nuevo `MACDOCK_TEST_ANIM1=1` en `tools\DryRun.cs`, solo PERF_TEST)

Compilacion instrumentada de `HEAD`, DockForm real en una carpeta `--datos` aislada y una
ventana nueva de Notepad creada por el propio arnes (se enumera el escritorio antes y despues
y solo se mandan mensajes a la ventana nueva; si el lanzamiento reutiliza una ventana
existente, el arnes lo reporta y no la toca):

| Fase | Resultado |
|---|---|
| Config fresca | `AnimVentanas=False`, `AnimAbrirScale=True`, `Diagnostico=False` |
| Base con el ajuste real de Windows | overlays=0; log `apertura omitida ... motivo=ClientAreaAnimation=0` |
| Apertura forzando `ClientArea=True` en el proceso | overlays=1, 6 ticks |
| Minimizacion (Genie) | overlays=1, 11 ticks |
| Restauracion | overlays=1, 7 ticks |
| Cierre | overlays=1, 6 ticks |
| 60 ciclos Genie/Abrir | los 120 overlays creados; Private 40,02 -> 40,85 MiB (tramo 31-final +0,44), handles 580 -> 572, GDI 59 -> 59 |
| Interruptor apagado | overlays=0; hilo de captura parado, 0 timers diferidos |
| Muestra de Ajustes («Reproducir muestra», Abrir) | el timer arranca y para |

El arnes A1 ya existente (ejecutable separado con ventana propia) confirma el mismo
`ClientAreaAnimation=False` real; su asercion de restauracion falla porque invoca el evento a
mano inmediatamente despues de `WindowState=Normal`, antes de que la ventana deje de estar
iconica. El arnes integrado espera a `!IsIconic && Visible` (como hace el evento real
`EVENT_SYSTEM_MINIMIZEEND`) y la restauracion anima.

## Descarte de regresion de codigo

- `git log b532dce..HEAD -- src/WindowAnimations.cs src/WinWatch.cs src/DockPreview.cs` esta
  vacio: el motor y el hook no cambiaron desde «A1: Afinar animaciones de ventana».
- En `src\Dock.cs`, los terminos `SyncAnimConfig`, `WindowAnimationManager`, `OnWindowEvent`,
  `animateClientArea` y `AnimVentanas` no cambiaron de conteo desde `b532dce`
  (`git log -S` vacio). PERF3-B solo toco el perfil de SlowTick, temporizadores de bateria y
  el intervalo de papelera; PERF4 anadio el anillo de diagnostico de fotogramas. Ninguno toca
  la ruta de eventos de animacion.
- Con los dos interruptores encendidos, `HEAD` anima apertura, Genie, restauracion y cierre
  en una ventana real. No hay primer commit malo que buscar: no se hizo biseccion.
- Release frente a instrumentada: `WindowAnimations.cs`, `WinWatch.cs`, `Dock.cs` y `Ui.cs`
  de la copia release coinciden con `HEAD` (`git hash-object`); el unico condicional de
  prueba en el motor es `A1_TEST`, ausente en ambas. El exe release de comprobacion no
  contiene `MACDOCK_TEST_` ni `PERF_TEST` en ASCII ni en UTF-16LE, y su escaneo estatico fue
  SUPERADA. No se ejecuto.

## Cambios

Ninguno en `src\`. Solo se anade el arnes de diagnostico/regresion `MACDOCK_TEST_ANIM1=1` en
`tools\DryRun.cs` (PERF_TEST; no entra en el paquete release) y esta documentacion. La suite
por defecto (`--l1-test` sin variables) sigue pasando (codigo 0, 23 s).

## Limpieza de disco (hecha en esta tarea)

- Espacio libre en C: al empezar 12,06 GiB (12 943 998 976 B); justo antes de limpiar
  12,04 GiB; despues 12,08 GiB (12 973 580 288 B).
- Borrado (44,9 MiB): `ANIM1\` (12,21), `CC2\` (3,58), `EN1\` (6,32),
  `PUB-FINAL\src-copy`+`unzip`+logs (11,33) y `PUB-FINAL-2\src-copy`+`unzip`+logs (11,43).
  En el proyecto no habia carpeta `build\`.
- Conservado: `PUB-FINAL\previo\arbol-antes.txt` y todo `PUB-FINAL-2\previo-2\` (rollback del
  paquete sin EN1, verificado por hashes). Los hashes de `dist\` y `Releases\` no cambiaron.
- Al inventariar ya no existian en `%TEMP%\opencode\` las carpetas de tareas antiguas
  (PERF1-PERF6, RC2, BH1, S-*, micforge-*, macdock-1.0, eapo.exe, zips de VB-CABLE): su
  ausencia es previa a ANIM1 y no es de esta limpieza. Tampoco quedaba `PERF4\parches\` ni
  `PERF5\parches\` al inventariar; no los borro esta tarea.
- Sigue grande y fuera de las raices permitidas (no tocado): datos de OpenCode
  `~\.local\share\opencode` 312,6 MiB, cache `~\.cache\opencode` 15,1 MiB y papelera 14,4 MiB.
  Comandos exactos si el usuario decide, en el informe final.

## NO VERIFICADO

- Comprobacion visual real de la animacion en el escritorio con los dos interruptores
  encendidos: debe verla el usuario.
- El binario release no se ejecuto; el instalador y el desinstalador, tampoco.
- Windows 10, multi-monitor y 144 Hz.
- Firma digital: el ejecutable no va firmado.
