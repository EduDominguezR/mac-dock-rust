# Barrido v22

## Ronda v26

La campaña continúa a partir de la
[matriz v25](RUST-ESCENARIOS-V25.md). Los casos B0–B9 quedan
pendientes: v25 no superó el límite de CPU en reposo COMPLETO y
v23 conserva la publicación. No se trasladan los resultados de un
arnés anterior al release.

## Ronda v25

Matriz: [RUST-ESCENARIOS-V25](RUST-ESCENARIOS-V25.md). Evidencia en
`%TEMP%\opencode\v25`. Estos pases no cierran las filas completas de v24.

| Escenario | Resultado | Evidencia |
|---|---|---|
| Ajustes con Isla | El conductor pulsaba la fila Restablecer, situada antes de Tamaño de iconos. Al corregir la altura del clic, se guardó `48 → 56 → 48`, reabriendo Ajustes entre ambos cambios y con el mismo HWND de Isla. | `toques-release-192938-473\ajustes-persistencia.csv` |
| Hover en Isla | La ventana conserva el mismo rectángulo. Los puntos de la rejilla que pertenecen a la superficie subieron de 102 a 1124 al mantener el puntero sobre ella. Tras retirar el puntero siguió expandida con la contracción automática desactivada. | `toques-arnes-final-194412-001\superficies.csv` |
| Arrastre del reloj | Con el reloj por encima de las ventanas, `(15,60)` pasó a `(85,110)`, se escribió `85 110 100` y el arrastre inverso recuperó `(15,60)`. El conductor espera el último sondeo del widget antes de devolver el puntero. Falta verificar la colocación en el escritorio y la recarga de la posición. | `toques-arnes-final-194412-001\widget-mover.json` |
| Lanzador y Spotlight | Los atajos abrieron ambos paneles y Esc los cerró. La captura de Spotlight muestra `2+2` y `= 4`. | `toques-arnes-final-194442-761\atajos.csv`, `resultado-2.png` |
| Win izquierda y derecha | Cuatro toques marcados alternaron el Lanzador, con una transición por toque, sin Inicio observado. | `toques-arnes-final-194602-377\toques.csv` |
| Modo juego | La ventana propia sin bordes obtuvo el foco a `1920 × 1080`. En modo permanente, el Dock siguió visible y respondió. No se acreditó modo exclusivo. | `toques-arnes-final-194532-487\juego.json` |
| Espacio en Explorer | El conductor encontró ventanas de Explorer abiertas y detuvo ese caso antes de abrir el archivo o enviar entrada. | `toques-arnes-final-194750-106\watchdog.csv` |
| Cristal Vivo | Con fondo propio enfocado y 5,5 s por fondo, cambiaron 1905 de 2860 píxeles del recorte del Dock al pasar de blanco a negro. No mide el halo ni la suspensión al ocultar. | `toques-arnes-final-194851-518\cristal.csv` y `cristal-True.png` / `cristal-False.png` |
| Magnificación en INI inválido | El analizador aceptaba `NaN` como factor de lupa. Con v23 el Dock pasó de 1042 a 1536 px lógicos de ancho, todo el ancho de la pantalla. El candidato conserva 1042 px con y sin la entrada inválida. La regresión reprodujo `NaN` en lugar de `1,8` antes del cambio y pasó después. | `magnification-antes.txt`, `magnification-despues.txt`, `humo-magnification-antes.csv`, `humo-magnification-despues.csv` |

Los arneses de Modo juego, operaciones aisladas de Finder, Isla y
Ajustes con Isla devolvieron código 0. El modo exclusivo fue simulado
por el arnés; Finder comprobó copia, movimiento, renombrado y borrado
de archivos propios. En Isla, p95 máximo de 3,56 ms en los cinco pasos
del arnés a escala 125 %.

La compilación de `git archive e8b53c0` sin funciones de prueba produjo
el SHA-256 exacto del EXE v23 publicado. No aparecieron `MACDOCK_TEST_`,
`PERF_TEST`, `4D442301` ni `4D44_2301` en ASCII o UTF-16LE. La comprobación
de ese ejecutable no sustituye las puertas de publicación de v25.

## Ronda v24

Punto de partida: 5 aprobadas, 14 pendientes y 1 no disponible.
El conductor `%TEMP%\opencode\v24\conductor.ps1` usa PowerShell/C#:
`SendInput`, `SetCursorPos`, comprobación del HWND y PID bajo el
puntero, lectura del foco y de recursos de la instancia, y
`CopyFromScreen` limitado a superficies propias. No usa las
herramientas de navegador para controlar ventanas nativas.
Los estados por subprueba no cambian automáticamente el estado
de su fila original: para cerrar una fila deben estar acreditados
los escenarios solicitados o constar su exclusión expresa.

| Pendiente al entrar | Motivo registrado en v23 |
|---|---|
| Win izquierda/derecha | Foco del Dock y pulsaciones físicas pendientes. |
| Win y coexistencia | Menú, vista previa y arrastre sin probar; en pantalla completa no se recuperó el foco tras un toque. |
| Toques repetidos y combinaciones | Faltaban ráfagas y combinaciones; Win+E no mostró un HWND nuevo en plazo. |
| Instancia única y barra de tareas | Sin prueba de ocultación; guardas del sistema. |
| Dock | Solo se cerró el fallo de clic exterior; faltaban los demás escenarios. |
| MenuBar | Centro verificado; faltaban los demás controles. |
| Isla dinámica | Expansión visual, avisos y sesión propia no acreditados. |
| Lanzador | Faltaban búsqueda, categorías y apertura de una app. |
| Spotlight y Quick Look | Faltaban resultados, otros formatos y Espacio en Explorer, que el release filtra si es inyectado. |
| Finder | Faltaban búsqueda, operaciones y verificación visual de las vistas. |
| Centro | Faltaban sesión propia, dispositivos y valores reversibles. |
| Ajustes | Faltaban secciones, persistencia y restablecimiento. |
| Widgets | Punto de arrastre fuera del HWND; faltaban desplazamiento y guardado. |
| Liquid Glass | Faltaban fondos de prueba. |

### Lote 1: Dock

| Función | Pasos | Esperado | Observado | Estado | Evidencia en `v24` | Cambio |
|---|---|---|---|---|---|---|
| Menú contextual | Diez clics derechos y clic exterior de 65 ms | Diez aperturas y diez cierres | 10/10, sin ventanas sobrantes ni eventos; 377 handles, 49 GDI y 17 USER | APROBADO | `toques-release-172209-035` | `893191d` |
| Favoritos: reordenar y añadir | Arrastrar dos accesos de prueba y soltar un tercero desde una ventana propia | Guardar orden e incorporar un único acceso | `A,B` → `B,A` → `B,C,A`; una copia de C. El primer arrastre exterior no llegó al Dock; se corrigieron foco y altura del punto de prueba. | APROBADO | `toques-release-172259-857`, `toques-release-172357-487` | Conductor |
| Autoocultación | Maximizar una ventana de prueba con `AutoHide=1` y observar su rectángulo y el del Dock | Se oculta si una ventana elegible lo cubre | Dock inmóvil. La ventana de prueba WinForms pertenece a una clase excluida por `dock_covered`; no se ejerció el caso elegible. | PENDIENTE | `toques-release-172435-982\autoocultar.json` | — |
| Retirar favorito, lupa, indicador, rebote, vista previa, pila y esquina | Restantes escenarios de Dock | Efecto visible y limitado a datos de prueba | Sin evidencia suficiente en este lote. | PENDIENTE | — | — |

### Lote 2: Lanzador, Spotlight y Quick Look

| Función | Pasos | Esperado | Observado | Estado | Evidencia en `v24` | Cambio |
|---|---|---|---|---|---|---|
| Lanzador: búsqueda y pie | Buscar `notepad`; abrir el pie desde el icono del Dock y cancelar | Consulta visible, Energía cancelada y Ajustes abre y cierra | Texto visible en las capturas. Ajustes abrió y Energía se canceló con Esc. No se pulsó Bloquear, que ejecuta la acción sin preguntar. | APROBADO | `toques-release-172537-458`, `toques-release-172610-169` | — |
| Lanzador: categorías y ejecutar | Elegir categoría y abrir una app del sistema | Una sola apertura de una app identificada | Sin comprobar. | PENDIENTE | — | — |
| Spotlight | Alt+Espacio, teclear `2+2` y cerrar con Esc | Consulta, resultado y cierre | Tres aperturas y cierres. `CapturePanel` no produjo imagen del resultado: exige que las esquinas del recorte pertenezcan al HWND. No se acredita el cálculo. | PENDIENTE | `toques-release-172537-458`, `toques-release-172705-968` | — |
| Quick Look en Explorer | Espacio sobre un archivo aislado | Se abre vista previa por el hook | El release descarta Espacio inyectado. La comprobación física queda pendiente; la de Finder se hace en el lote 3. | PENDIENTE | `dock_window.rs`, condición `!injected` | — |

### Lote 3: Finder

| Función | Pasos | Esperado | Observado | Estado | Evidencia en `v24` | Cambio |
|---|---|---|---|---|---|---|
| Arrastre, vistas y carpeta grande | Soltar carpeta de 2 000 archivos sobre el acceso Explorer propio; Ctrl+1/2/3/4 | Finder abre la carpeta y sigue respondiendo | Finder abierto, cuatro atajos enviados sin error ni cambio de HWND; 466 handles, 51 GDI y 25 USER. La imagen de cada vista y la rueda de Galería quedan sin comprobar. | PENDIENTE | `toques-release-172812-930\finder.csv` | — |
| Quick Look en Finder | Inicio, Espacio y Esc sobre un archivo de texto de la carpeta aislada | Abre y cierra un único panel | Abrió un HWND de Quick Look y cerró con Esc; Finder siguió abierto. | APROBADO | `toques-release-172812-930\quicklook.json` | — |
| Renombrar y crear carpeta | F2 con nombre inválido, colisión, solo mayúsculas y nombre nuevo; Ctrl+Mayús+N | Rechazar los dos primeros, conservar contenido y crear una sola carpeta | 4/4 nombres y SHA-256 esperados, destino de colisión intacto, una carpeta nueva. El texto de error no se capturó. | APROBADO | `toques-release-172812-930\renombrar.csv`, `carpeta.json` | — |
| Búsqueda, portapapeles, Papelera, favoritos, etiquetas y arrastre de salida | Operaciones con datos aislados | Sin alteraciones fuera de la carpeta de prueba | Sin evidencia suficiente; no se accedió al portapapeles del usuario. | PENDIENTE | — | — |

### Lote 4: Centro y Ajustes

| Función | Pasos | Esperado | Observado | Estado | Evidencia en `v24` | Cambio |
|---|---|---|---|---|---|---|
| Centro Clásico y Cápsulas | Clic en el control de MenuBar y luego en la ventana de prueba, tres veces por estilo | Abrir y cerrar cada estilo | 3/3 por estilo; GDI 51, USER 22/24 respectivamente, sin eventos ni `error.log`. | APROBADO | `toques-release-173027-763`, `toques-release-173057-962` | — |
| Centro: controles y sesión propia | Variar y restaurar valores; inspeccionar el cajón y periféricos | Variación limitada y restauración comprobada | Pendiente la sesión propia. No se cambiaron volumen, brillo, mute ni radios. | PENDIENTE | — | — |
| Ajustes con Isla | Abrir desde el contexto y ajustar el tamaño de iconos | Aplicar 56, reabrir y restaurar 48 | El conductor envió los clics y detectó Isla activa; `IconSize` quedó en 48. Se detuvo con «No se confirmó el tamaño del icono». No se confirmó que el clic alcanzara el deslizador. | PENDIENTE | `toques-release-172959-247\ajustes-persistencia.csv` | — |

### Lote 5: Isla, MenuBar, Widgets, Modo juego y Liquid Glass

| Función | Pasos | Esperado | Observado | Estado | Evidencia en `v24` | Cambio |
|---|---|---|---|---|---|---|
| Isla dinámica | Con `IslaExpandirHover=1` e `IslaExpandirHoverMs=200`, dos pases de reposo, hover y salida | El rectángulo cambia al entrar y vuelve al salir | 2/2: `573,-8,963,152` sin variación; 372 handles, 50 GDI y 14 USER; sin eventos ni `error.log`. No se acreditó expansión visual. | PENDIENTE | `toques-release-173225-421\superficies.csv` | — |
| MenuBar | Clic en el icono de MenuBar (lote 4) y Win+D en este lote | Centro abre y los demás controles propios responden | Centro abrió 3/3 por estilo en el lote 4. En este lote solo se comprobó Win+D con ventana maximizada y Widget. Reloj, calendario, menús, radio, audio, batería y ocultar/mostrar siguen pendientes. | PENDIENTE | `toques-release-173225-421\win-d.json` | — |
| Widgets | Win+D, segundo Win+D y arrastre de 70x50 px con restauración | Escritorio con reloj visible, foco devuelto y posición persistente | Escritorio mostrado, Widget 591654 visible y `Topmost=False`, foco devuelto a la fixture. `MoveWidget` devolvió `Entrada=false`: el punto de prueba no alcanzó el HWND del Widget, sin desplazamiento ni guardado. | PENDIENTE | `superficies.csv`, `widget-mover.json`, `win-d.json` | — |
| Modo juego | Con `ModoJuego=1`, ventana de prueba a pantalla completa `0,0,1536,864` | Ventana propia activa y Dock oculto o atenuado según la política | `FocoFixture=false`; la ventana de prueba estaba maximizada pero el foco no era suyo. Dock `219,710,1316,864` antes y durante, visible y responde. No se ejerció la condición de juego. | PENDIENTE | `toques-release-173259-302\juego.json` | — |
| Liquid Glass | Perfiles 1, 2 y 3 (`Static`, `Frosted`, `Live`), fondo de fixture blanco y negro, captura de 130x22 del Dock y lupa | Cambio visible con el fondo, sin halo ni parpadeo | 3/3 con dos capturas por perfil; `Captura=true` y `lupa.json` con captura, pero 0 píxeles distintos entre fondo blanco y negro en cada perfil (700, 214 y 214 colores). No se acreditó respuesta al fondo, halo ni suspensión. | PENDIENTE | `toques-release-173329-408`, `toques-release-173401-372`, `toques-release-173433-910` | — |

Los seis pases del lote 5 no dejaron `error.log`, eventos 1000/1001 de la instancia, ventanas sobrantes ni incidencias del watchdog; todos los procesos propios terminaron. El producto no cambió en esta ronda: `git diff --name-only 893191d HEAD -- rust build-rust.ps1` no devolvió rutas, por lo que no se ejecutó la Parte C ni se reemplazó v23.

## Continuación v23

La matriz histórica se conserva debajo (4 aprobados, 15
pendientes, 1 no disponible). Los resultados de cada subprueba
no se extrapolan a toda su fila.

Con el criterio de filas completas, v23 lleva 5 aprobadas,
14 pendientes y 1 no disponible. Se cerró el estrés de `^` desde
ambos orígenes y se corrigió el fallo del menú contextual del Dock;
el resto de esa fila de Dock aún requiere comprobaciones.

El pie Bloquear ejecuta la acción al pulsarlo, sin confirmación;
queda fuera del barrido real. No se cambió la ocultación de la
barra de Windows. Las pruebas de Espacio de Finder no sustituyen
la tecla física en Explorer: ahí el hook descarta la inyección.

| Función | Resultado v23 | Evidencia en `%TEMP%\opencode\v23` |
|---|---|---|
| Win izquierda/derecha, Lanzador abierto y cerrado | 300 toques breves en el hook instalado, 150 aperturas y 150 cierres, sin Inicio observado ni cierres del proceso. Otros 12 con puntero sobre el Dock dieron un cambio cada uno. Foco del Dock y pulsaciones físicas pendientes. | [Forense](RUST-FORENSE-V22.md#ronda-v23-hook-instalado-en-windows-11) |
| Win y coexistencia | Un toque con Ajustes visible abrió el Lanzador y cerró Ajustes. Con Modo juego y una ventana de prueba a pantalla completa, un toque dejó abrir Inicio; el lote se detuvo al no recuperar el foco. Ambos PID siguieron vivos. Menú, vista previa y arrastre pendientes. | `toques-arnes-final-145302-749\toques.csv`, `toques-arnes-final-150742-664\toques.csv` |
| Toques repetidos y combinaciones | 6/6 de 1 s dejaron abrir Inicio; 4/4 Win+Izquierda cambiaron la posición de la ventana de prueba. Win+E no abrió el Lanzador ni mostró un HWND nuevo en el plazo. Win+D mostrado y deshecho. Ráfagas y demás combinaciones pendientes. | `toques-despues-123858-202`, `toques-despues-144129-046`, `toques-arnes-final-155246-071`, `toques-equivalencia-151811-806\win-d.json` |
| Instancia única y barra de tareas | No se cambió la configuración del sistema ni se probó la política de ocultación. | — |
| Dock | Reproducido: clic exterior de 65 ms no cerró el contexto. Dos clics de 600 ms sí. Con el sondeo temporal, 10/10 clics de 65 ms cerraron; PID vivo, sin error.log ni eventos de aplicación. Resto de la fila pendiente. | `toques-release-144159-447`, `toques-release-144255-309`, `toques-equivalencia-144502-717`; `893191d` |
| `^` con clic y estrés | Aprobado: 10/10 secuencias en cada origen, con Dock responsivo. Abrir/cerrar/reabrir/cerrar fuera, incluida la espera del conductor: MenuBar 203–229 / 198–220 / 204–216 / 286–319 ms; Dock 200–225 / 207–224 / 203–220 / 285–318 ms. Rectángulos en coordenadas lógicas: MenuBar `(1104,34)–(1298,108)`, Dock `(734,710)–(928,784)`. La barra de Windows cubrió el punto bajo del icono del Dock (`Shell_TrayWnd`); el conductor usó el borde alto del mismo icono sin cambiar la barra. Se retiró el icono propio al salir. | `toques-equivalencia-150944-237\bandeja.csv`, `toques-equivalencia-151625-372\bandeja.csv` |
| MenuBar | Se abrió el Centro Clásico 3/3 veces por clic en el icono, se cerró al pulsar fuera y se restauró el área de trabajo al salir. Pendientes los demás controles. | `toques-equivalencia-150839-460` |
| Isla dinámica | Reloj visible. El puntero se situó sobre la zona visible tras corregir el punto de prueba; los rectángulos externos no variaron. No se acredita expansión visual, avisos ni sesión propia. | `toques-equivalencia-151542-505\superficies.csv`, `toques-equivalencia-151811-806\superficies.csv` |
| Lanzador | 4/4 aperturas por Ctrl+Mayús+F11 y 4/4 por clic en su icono del Dock, todas cerradas con Esc. Desde el pie se abrieron Ajustes y Energía y se cerraron con Esc sin ejecutar una acción de energía. Pendientes búsqueda, categorías y apertura de una app. | `toques-release-124135-190\atajos.csv`, `toques-equivalencia-151305-515\atajos.csv`, `toques-equivalencia-155041-004\pie.csv` |
| Spotlight y Quick Look | 4/4 aperturas de Spotlight con Alt+Espacio y cierre con Esc. Espacio abrió Quick Look dentro del Finder de prueba; Esc lo cerró. Pendientes resultados, otros formatos y la ruta de Explorer: el release ignora Espacio inyectado en ese hook. | `toques-release-124135-190\atajos.csv`, `toques-equivalencia-151508-547\quicklook.json` |
| Finder | Arrastrar una carpeta aislada al icono Explorer abrió Finder. Se enviaron los cuatro atajos de vista sobre 2 000 archivos sin cierre, error ni aumento de handles (509), GDI (51) o USER (24) en las cuatro muestras. Pendientes búsqueda, operaciones y validación visual de cada vista. | `toques-equivalencia-151508-547\finder.csv` |
| Centro | Clásico y Cápsulas: 3/3 aperturas y cierres por clic exterior en cada estilo. No se cambiaron volumen, mute ni brillo. Pendiente el recorrido con sesión propia, dispositivos y valores reversibles. | `toques-equivalencia-150839-460\centro.csv`, `toques-equivalencia-151334-677\centro.csv` |
| Ajustes | 4/4 aperturas por clic en el contexto y cierres con Esc; 403 handles, 49 GDI y 20 USER en las cuatro muestras. Pendiente el recorrido de secciones, persistencia y restablecimiento. | `toques-equivalencia-144639-179\menu.csv` |
| Widgets | Reloj visible y `WS_EX_TOPMOST` desactivado. Win+D mostró el escritorio con el reloj visible y un segundo Win+D devolvió el foco a la ventana de prueba. El arrastre no se envió: el punto de prueba no alcanzó el HWND del reloj. Persiste pendiente el desplazamiento y guardado. | `toques-equivalencia-151811-806\superficies.csv`, `win-d.json`, `widget-mover.json` |
| Liquid Glass | Pendiente la campaña con fondos de prueba. | — |

## Tecla Windows

El fallo informado quedó registrado en la versión publicada. Véase
[RUST-FORENSE-V22](RUST-FORENSE-V22.md). No se obtuvo una repetición
interactiva: la sesión de herramientas solo ofrece control de pestañas
del navegador. No hay entrada nativa observada con esa interfaz.
Una tecla generada por `SendInput` lleva una marca de inyección que
MacDock excluye del reconocimiento; no se cuenta como toque físico.

Arranque de referencia en escritorio real, EXE release de `c608f19`
sin arnés, escaneo exacto, `LanzadorTeclaWin=1` y `QuickLookExplorer=1`:
HWND propio visible y cierre solicitado a ese HWND. Configuración,
PID, recursos y hash en `%TEMP%\opencode\v22\humo-base\`.
Toques reales antes/después: **0 / 0**. Conteos de Inicio+Lanzador
y cierres por toque: **NO VERIFICADOS**.

Las condiciones físicas pendientes son Win izquierda y derecha,
sin interacción, con foco en el Dock, con hover, Lanzador ya abierto,
Ajustes, menú contextual, vista previa, arrastre, Modo juego, doble y
triple toque, Win sostenida, Win+D, Win+E, Win+flechas y Win+S/R/X.
En cada una quedan sin medir Inicio, Lanzador, PID, log, eventos y
recursos. La matriz unitaria de 18 casos cubre la decisión del hook;
no ejerce esos estados de escritorio.

| Área | APROBADO | FALLIDO abierto | PENDIENTE | NO DISPONIBLE |
|---|---:|---:|---:|---:|
| Win y Lanzador por mensaje | 1 | 0 | 3 | 0 |
| Bandeja Dock y MenuBar | 2 | 0 | 1 | 0 |
| Arranque y demás superficies | 1 | 0 | 11 | 0 |
| Entorno excluido | 0 | 0 | 0 | 1 |

Se corrigió un fallo reproducido por mensaje al Lanzador. El cierre
original por Win físico sigue pendiente de comprobación final.

| Función | Pasos | Esperado | Observado | Estado | Evidencia | Cambio |
|---|---|---|---|---|---|---|
| Arranque y cierre | Release base con `--datos`; localizar su HWND; cierre normal a ese HWND | Una ventana propia y fin del proceso | PID 9884, HWND 395228; cierre dentro del plazo | APROBADO | `v22\humo-base\humo.json` | — |
| Conmutación posterior al hook | Cuatro `MacDockWinTap` dirigidos al HWND del Dock final | Abrir, cerrar, abrir, cerrar | 4/4 estados en 26,06 / 25,79 / 35,32 / 47,32 ms; PID vivo | APROBADO | `v22\humo-candidato-102035-655\humo.json` | `ee07bc4` |
| Win izquierda/derecha | En reposo, foco y hover; Lanzador cerrado y abierto | Un cambio del Lanzador, Inicio ausente y proceso vivo | Sin entrada física de prueba | PENDIENTE | Forense y unitarias dirigidas | Véase RUST-PROGRESO |
| Win y coexistencia | Ajustes, menú contextual, vista previa, arrastre y Modo juego | Sin cierre; respetar bloqueos | Sin maniobras interactivas | PENDIENTE | — | — |
| Toques repetidos y combinaciones | Doble, triple, mantenida y Win+D/E/S/R/X/flechas | Sin duplicar; los atajos nativos pasan | No medido en escritorio | PENDIENTE | — | — |
| Instancia única y barra de tareas | Segundo arranque; `HideTaskbar` activado/desactivado | Reutilizar instancia y restaurar barra | No probado | PENDIENTE | — | — |
| Dock | Lupa, actividad, rebote, favoritos, vistas previas, pilas, autoocultación, esquinas, idioma, Genie | Respuesta correcta con fixture | No probado en escritorio | PENDIENTE | — | — |
| `^` desde el Dock | Arnés, abrir y cerrar en frío y caliente | Ventana nativa coherente, dentro del área de trabajo | Apertura 162/115 ms, cierre 31/27 ms. Ancla `(1117,990)`. Rectángulo `(1593,947)-(1836,1040)` → `(996,887)-(1239,980)` | APROBADO | `validar-rust-20261226-095957-080\MACDOCK_TEST_DOCK_WINDOW-MACDOCK_TEST_TRAY_DESKTOP\tray-escritorio.csv` | `9354efe` |
| `^` desde MenuBar | Arnés temporal: invocar `handle_click(PART_TRAY)`, abrir, cerrar con la misma ruta y reabrir | Desbordamiento nativo, por debajo del ancla | Apertura 180/119 ms, cierre 31/30 ms. Ancla `(1497,32)`, rectángulo `(1593,947)-(1836,1040)` → `(1376,42)-(1619,135)`, área `(0,32)-(1920,1080)` | APROBADO | `v22\validar-rust-20261226-100458-251\MACDOCK_TEST_DOCK_WINDOW-MACDOCK_TEST_TRAY_DESKTOP\tray-escritorio.csv` | Arnés temporal sobre `0d0e35c` |
| `^` con clic físico y estrés | Clic fuera, foco y diez repeticiones desde ambos controles | Desbordamiento nativo y cierre fiable | No hay pase interactivo de diez ciclos | PENDIENTE | — | — |
| MenuBar | Reloj, calendario, menús, Wi‑Fi, audio, batería, Centro, ocultar/mostrar | Panel correcto y sin perder servicios | No probado en escritorio | PENDIENTE | — | — |
| Isla dinámica | Compacta, expandida, reversión, aviso, HUD, sesión propia y movimiento reducido | Estado y cierre coherentes | No probado en escritorio | PENDIENTE | — | — |
| Lanzador | Abrir frío/caliente, buscar, categorías, app de Windows, soltar, pie, Esc | Función solicitada y cancelación de confirmaciones | No probado en escritorio | PENDIENTE | — | — |
| Spotlight y Quick Look | Consulta, cálculo, resultados, texto/imagen/PDF, no admitido y Espacio en Explorer | Resultado o mensaje adecuado, cierre | No probado en escritorio | PENDIENTE | — | — |
| Finder | Cuatro vistas, historial, búsqueda, nombres, copiar/mover/papelera, arrastre, favoritos, etiquetas y carpeta grande | Cambios solo en fixtures y mensajes para fallos | No probado en escritorio | PENDIENTE | — | Véase RUST-PROGRESO |
| Centro | Ambos estilos, foco, sonido y brillo reversibles, dispositivos, sesión propia y radios de solo lectura | Estado visible y valores restaurados | No se modificaron valores ni sesiones | PENDIENTE | — | — |
| Ajustes | Secciones, persistencia, aplicar con Isla y hooks, restablecer, config inválida | Aplicar y reabrir sin perder estado | No probado en escritorio | PENDIENTE | — | — |
| Widgets | Reloj, calendario, batería, reproductor, colocación, z-order, Win+D | Posición persistente y sin TOPMOST | No probado en escritorio | PENDIENTE | — | — |
| Liquid Glass | Static/Frosted/Live, lupa, fondos claros/oscuros y suspensión al ocultar | Sin halo, flash ni fondo obsoleto | No probado en escritorio | PENDIENTE | — | — |
| Entorno excluido | Windows 10, segundo monitor, DPI físico, radios, instalación, Explorer, UNC, USB, OneDrive y juegos reales | Sin alterar el equipo | No ensayado por alcance | NO DISPONIBLE | — | — |

Los dos arneses usaron un icono temporal y llamaron `NIM_DELETE`
al salir. El de MenuBar se compiló solo en TEMP y ejecutó el handler
del control real, sin inyectar clics. `arnes-menubar.diff` documenta
el disparador. Se ejercita el desbordamiento de Windows, no la
entrada física ni otro icono.
Al salir del arnés MenuBar, el origen superior del área de trabajo
volvió a `Y=0`; Explorer conservó PID 15344 y su hora de inicio.
No hubo capturas, pulsaciones físicas ni cambios de volumen,
brillo, mute o radios. Un resultado unitario no se cuenta como caso
de escritorio aprobado. La excepción `CoreMessaging 0xE0464645`
sigue abierta.
