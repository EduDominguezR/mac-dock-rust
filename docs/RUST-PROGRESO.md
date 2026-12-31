# RUST-PROGRESO — Estado de las olas (persistencia entre contextos)

## Estado actual

### Ronda v38b: fusión local

`main` conserva los dos commits del clon GitHub y los 563 de la ruta
anterior. Las fuentes de v36 y v37 se cotejaron en árboles de recuperación;
su incorporación y el trabajo de fondo y bloqueo siguen pendientes de
validar la ejecución. Véase el [informe v38b](INFORME-CIERRE-V38B.md).

### Ronda v35: candidato aislado

El árbol de evaluación incluye el motor de animaciones de `8ec634b`.
La ronda no modifica la distribución. Véase el
[informe v35](INFORME-CIERRE-V35.md).

### Ronda v34: cuarentena de v32

Defender puso en cuarentena los EXE de `dist-rust` y
`Releases-rust`, además de la copia extraída en v33. La
investigación no acreditó la causa. No se publicó v34.
[Informe de cierre](INFORME-CIERRE-V34.md).

### Ronda v33: animaciones

El equipo de validación tiene las animaciones de cliente
desactivadas. v33 conserva la preferencia de Windows y explica
ese requisito en Ajustes. v32 permanece publicada.
[Informe y puertas](INFORME-CIERRE-V33.md).

### Ronda v32

v32 se publicó localmente tras verificar la cadencia sostenida,
la CPU y las puertas de regresión frente a v28. El
[informe de cierre](INFORME-CIERRE-V32.md) recoge la atribución,
los hashes y las comprobaciones pendientes.

### Ronda v31: evaluación

v28 sigue publicada. v31 supera 1 captura/s en las tres ventanas
cambiantes y el presupuesto fijo de CPU/memoria. La CPU cambiante
de 0,351685 % bajó solo un 4,55 %, por lo que se retiene el
candidato. Véase el [registro v31](RUST-PENDIENTES-V31.md).

### Ronda v30: evaluación

v28 sigue publicada. El comparativo de v30 redujo la CPU de Vivo con
fondo cambiante a 0,244949 %, todavía por encima del 0,1 %. El
tercer tramo bajó a 0,966 capturas/s, por debajo del mínimo de 1/s.
COMPLETO fijo pasó con 11,26 MiB y 0,034727 % de CPU; el EXE
extraído del ZIP portable completó 198 aperturas en 899,016 s. El
[informe v30](INFORME-CIERRE-V30.md) reúne las pruebas y los motivos
para retener el candidato.

### Ronda v29

Se publicó v28 desde el candidato de `816cb12`, con el EXE
intacto. Espacio pasó 20 rondas desde un Explorer de prueba.
COMPLETO fijo: 11,84 MiB / 0,040004 %. Vivo con fondo cambiante:
0,447464 % de CPU, **NO APROBADA**. Véanse [la publicación](RUST-RELEASE.md#ronda-v29-publicación-de-v28)
y [el registro cerrado](RUST-PENDIENTES-V28.md).

### Ronda v27

Se publicó v26 con el EXE candidato v25, que corrige
`Magnification=NaN`. La repetición intercalada de v27 aprobó COMPLETO:
11,24 MiB y 0,037895 % de CPU. El pico de la ronda anterior no se reprodujo.
Véanse [la entrega](RUST-RELEASE.md#ronda-v27-v26-publicada) y
[el registro de pendientes](RUST-PENDIENTES-V27.md).

### Ronda v26: cierre de las puertas v25

v23 sigue publicada. El release compilado desde `1ad7c4f` coincide
byte por byte con el candidato `14D7E7FE…22B10`. El paquete superó
el cotejo de binarios, LEEME, recursos, marcas de arnés y escaneo
estático por ruta. El portable completó 1838,24 s, pero el reposo
COMPLETO superó 0,1 % de CPU en las tres ventanas de v25. El candidato
queda retenido y la Parte B no se inició, según el orden solicitado.
Véase [RUST-RELEASE](RUST-RELEASE.md#ronda-v26-validación-del-candidato-v25).

Pasaron las dos suites de 414 unitarias, las 36 celdas de lupa,
los 60 ciclos por tipo, las 300 reentradas por clase y los 300
ciclos de Isla. Las comprobaciones restantes constan en
`%TEMP%\opencode\v26\tareas-v26.md`.

### Ronda v25 en curso

El [barrido v25](RUST-BARRIDO-V22.md#ronda-v25) verifica el cambio
de tamaño de iconos con Isla activa, la expansión por hover, el
arrastre del reloj por encima de ventanas, el cálculo de Spotlight
y la respuesta de Cristal Vivo a dos fondos propios. Se corrigieron
los puntos de prueba y las comprobaciones de estado del conductor.
`cargo fmt --check` y Clippy con y sin `test-harness` terminaron bien.

La campaña de configuración encontró que `Magnification=NaN` dejaba
un factor inválido en el modelo del Dock. La corrección conserva el
valor válido anterior y tiene regresión antes/después.

v23 sigue publicada. En `%TEMP%\opencode\v25\candidato-v25` quedan el
EXE corregido y ambos ZIP con los LEEME bilingües revisados. Los tres
EXE extraídos coinciden por SHA-256 con el suelto y las cuatro rutas
pasaron el escaneo estático. El binario de pruebas previo a la corrección
está en `%TEMP%\opencode\v25\candidato`.

### Ronda v24

v23 está publicada en `dist-rust` y `Releases-rust`; el EXE conserva
el SHA-256 `3D7A5C4C…9781381`. Se verificó el portable extraído:
arranque del Dock, apertura y cierre de Ajustes y Lanzador, y salida
0. El respaldo v21 y su manifiesto están en
[RUST-RELEASE](RUST-RELEASE.md#v23-publicada-en-la-ronda-v24).

El barrido de escritorio cerró cinco lotes con puntos de control en
[RUST-BARRIDO-V22](RUST-BARRIDO-V22.md#ronda-v24): Dock y favoritos,
Lanzador/Spotlight/Quick Look, Finder, Centro/Ajustes e
Isla/MenuBar/Widgets/Modo juego/Liquid Glass. Con el criterio de filas
completas se mantienen 5 aprobadas, 14 pendientes y 1 no disponible;
varias subpruebas nuevas quedaron acreditadas y el resto se detuvo en
límites del arnés (foco de fixture, hit-test de superficies propias,
texto de resultado no capturado y fondo de cristal sin diferencia).
No cambió el código de producto, así que la Parte C no aplicó y v23
sigue publicada. [RUST-ALMACENAMIENTO](RUST-ALMACENAMIENTO.md#ronda-v24)
registró **39 339 937 792 B** libres al entrar, un mínimo de
**39 321 690 112 B** y **39 380 041 728 B** al cerrar tras retirar
**16 920 586 B** regenerables (**+40 103 936 B** de saldo neto). Al
cierre se verificaron 39 hashes C#, las 10 copias publicadas, el
respaldo v21, 0 procesos propios vivos, 10 IDs observados de Defender
y 0 nuevos.

### Ronda v23, 26/12/2026

El [hook instalado](RUST-FORENSE-V22.md#ronda-v23-hook-instalado-en-windows-11)
reprodujo dos cierres de v21 instrumentada en el primer toque
marcado. En v22 instrumentada, 300 toques breves alternaron el
Lanzador sin cierre ni coincidencia con Inicio observada. No se
usó una tecla física. El árbol final repitió 300/300 toques. El clic
exterior corto del contexto del Dock se reprodujo y se corrigió;
10/10 verificaciones en el release. La bandeja completó 10 ciclos
por cada origen, con el Dock responsivo. Pasan 413 unitarias en
cada configuración, fmt y Clippy.
El portable completó 1 828,11 s en un solo PID. El reposo
intercalado tuvo doce ventanas válidas; COMPLETO midió 13,30 MiB
y 0,037408 % de CPU. El saldo de disco tras 120 s fue de
+293 609 472 B respecto de la entrada.
v21 permanece publicada. El barrido y las puertas de v23 se
registran en [RUST-PRUEBAS-FINAL](RUST-PRUEBAS-FINAL.md#ronda-v23).

### Ronda v22, 26/12/2026

La versión publicada sigue siendo v21 (`CEFC29FA…778C746`). El
[forense v22](RUST-FORENSE-V22.md) correlaciona `RefCell already
borrowed` en `keyboard_hook_proc` con Application Error `0xc0000409`.
Los tres callbacks ceden la reentrada y pasaron 300 rondas cada uno
con dobles. Los 18 casos de decisión Win no acreditan la tecla física
ni la exclusión mutua con Inicio.

Correcciones: hooks `6a791d7`, conmutación del Lanzador `ee07bc4`,
plazo de bandeja `9354efe`, mensajes de Finder `95e675b` y recursos
de entorno `0d0e35c`. Documentación bilingüe y fuente del LEEME
en `92d3ad1`, `81e43fe` y `13409b2`. El
[barrido](RUST-BARRIDO-V22.md) separa el arranque aislado de los casos
pendientes en escritorio. El desbordamiento nativo pasó desde Dock
y MenuBar con el arnés. CoreMessaging sigue abierto.

El release `8AFA6A96…F29AD59` quedó retenido bajo
`%TEMP%\opencode\v22\candidato-final`. Superó la alternancia del
Lanzador por mensaje al Dock propio y el portable ejercitó 1 831 s
con un solo PID. El requisito de Win en escritorio con la tecla
física sigue pendiente y bloquea la publicación.

Reposo intercalado, 12 válidas y dos descartadas: BASE 9,66 MiB /
0,003209 %; COMPLETO 13,02 MiB / 0,037426 %. Véase
[RUST-MEMORIA](RUST-MEMORIA.md) para comparar con v21.
Almacenamiento: −158 031 872 B netos tras la limpieza y la espera;
requisito de saldo no superado. Véase
[RUST-ALMACENAMIENTO](RUST-ALMACENAMIENTO.md#ronda-v22).

### Cierre v21, 26/12/2026

**Publicado v21**, reutilizando sin recompilar el candidato v20 de
`5586c94`. Doce ventanas intercaladas válidas: BASE 9,51 MiB /
0,00214 %; COMPLETO 12,91 MiB / 0,03634 %. Comparación sin regresión
frente a v18. Detalles en RUST-MEMORIA y RUST-REPOSO-V21.

EXE `CEFC29FA…778C746` y ambos ZIP verificados por SHA-256 en
`dist-rust/` y `Releases-rust/`. Respaldo de diez archivos v18:
`%TEMP%\opencode\RUST-prev-v18`. Las 409 pruebas por configuración,
Clippy, ciclos y portable de 1 829 s se reutilizan de v20.

Pendiente independiente: abrir/cerrar/reabrir bandeja desde MenuBar.
El arnés actual solo activa el Dock; lectura de ruta compartida no
equivale a prueba física. También siguen pendientes Windows 10,
monitor secundario, hardware e instalación real. CoreMessaging continúa
abierto. La auditoría siguiente describe la entrada histórica de v20.

El cierre completo sigue pendiente: además de MenuBar, el saldo global
de disco pasó de +3,52 MB tras limpiar a −2,36 MB en la comprobación
posterior. No se acredita el requisito de espacio neto; véase
RUST-ALMACENAMIENTO. La publicación permanece verificada.

### Auditoría P0 de v20 (entrada `1945f78`, rama `master`)

La siguiente tabla distingue código conectado de validación física.
Los resultados de v19 se conservan como historia, no como pruebas nuevas.

| Área | Estado | Problema real | Prioridad | Acción |
|---|---|---|---|---|
| Runtime | REAL | CoreMessaging 0xE0464645 sigue sin causa reproducida | P0 | Conservar diagnóstico y comprobar ciclo de vida |
| Dock | REAL | Dos rutas de bandeja y llamada síncrona | P0 | Compartir controlador y comprobar respuesta |
| `^` | PARCIAL | `show_tray` descarta el resultado UIA; estado y ventana divergen | P0 | Controlador asíncrono, confirmación por HWND |
| MenuBar | REAL | Comparte servicio pero no el estado de apertura del Dock | P0 | Una única ruta de bandeja |
| Isla | REAL | Escritorio físico pendiente; arnés v19 histórico | P1 | Regresión dirigida |
| Finder | PARCIAL | Galería sin scroll; búsqueda omite errores; renombrado pierde texto | P0 | Corregir las rutas compartidas y sus pruebas |
| Lanzador | REAL | Prueba Shell intermitente; primer fotograma medido solo en v19 | P1 | Aislar dependencia y muestra reducida |
| Spotlight | REAL | Modelo de crate no consumido; ventana en app | P1 | Auditar consumidor real |
| Quick Look | REAL | Modelo de crate no consumido; ventana en app | P1 | Verificar liberación y placeholders |
| Centro | REAL | Datos físicos y desaparición de dispositivos pendientes | P1 | Proveedor falso y sesión propia |
| Ajustes | REAL | Persistencia conectada; concurrencia por verificar | P1 | Pruebas de aplicación y escritura |
| Widgets | REAL | Win+D y Peek no verificados en este escritorio | P1 | Documentar alcance real |
| Música | REAL | PCM sintético no demuestra ciclo WASAPI completo | P1 | Auditar propietario y activación |
| Volumen por app | REAL | Prueba propia usa COM fuera de native | P1 | Revisar ownership sin tocar sesiones ajenas |
| Liquid Glass | REAL | Modos y capturas conectados; verificar despertares | P1 | Regresión dirigida |
| Memoria | PENDIENTE DE ESCRITORIO | No existe reposo válido de v19 | P0 | Medir v18 y candidato nuevo, aparcado autorizado |
| Distribución | PARCIAL | v18 publicada; candidato v19 retenido | P0 | Exportación nueva y puertas de publicación |

Los crates `macdock-menubar`, `macdock-spotlight` y `macdock-quicklook`
no tienen consumidores en los manifiestos del workspace. Sus ventanas
reales viven en `macdock-app`; no se eliminan por esa razón. `macdock-app`
es el ejecutable raíz. El inventario de coincidencias unsafe/FFI está en
`%TEMP%\opencode\v20\ffi-fuera-native.csv`: contiene comentarios además
de código. Los bloques reales de `crash_stack.rs` y las pruebas de
`mixer.rs` contradicen la afirmación antigua de «unsafe solo en native».

### Integraciones verificadas durante v20

- `48e6420`: el Dock aislado abrió, cerró y reabrió `^` en Windows
  11 26300.10251. El controlador y el trabajador son comunes con
  MenuBar; falta la confirmación física desde esa barra y con
  monitores secundarios.
- `dce493e`: Finder comparte la navegación de Galería con Lista,
  distingue errores de búsqueda y conserva texto ante colisiones de
  renombrado. La integración de OneDrive real sigue pendiente.
- `43afe37`: reproducido el fallo de icono de asociación en la suite
  paralela; se cubre el `HICON` nulo con el icono estándar de Windows.

[Evidencia y límites](RUST-PRUEBAS-FINAL.md#ronda-v20) ·
[Matriz de escritorio](RUST-VALIDACION-2.0.md#matriz-de-escritorio-v20)

**Cierre de v20.** Candidato `5586c94`, EXE `CEFC29FA…78C746`.
Portable extraído: 1 829,01 s y salida 0. La publicación vigente
es v18 (`8062DA1F…0AB6`). La comparación BASE/COMPLETO no se inició
porque había reproducción SMTC ajena en ambas precomprobaciones.
CoreMessaging sigue abierto.

**Revisión de consumidores.** Ajustes usa el guardia de préstamo del
despachador, que conserva la clausura durante `WM_NCDESTROY`; no se
cambiaron las llamadas de activación. Quick Look y Galería comprueban
atributos antes de pedir contenido. El reproductor inicia el receptor
PCM solo con pista en reproducción y visualizador activo y lo
descarta al dejar de necesitarlo. Esto describe el código en uso;
la evidencia de tono propio, cristal y hardware se valora por separado.

**v19, candidato sin publicar:** 180/180 aperturas cálidas con nombres
e iconos en el primer fotograma (p95 de 50–68 ms, máximo de 69 ms).
`^` abrió y se recolocó en escritorio real; el cierre por el mismo
control queda pendiente. El portable revisado completó 30 min,
pero el reposo BASE/COMPLETO no se pudo medir con el protocolo
acordado. Detalle en [Ronda v19](RUST-PRUEBAS-FINAL.md#ronda-v19).

**v18 publicado en `dist-rust\` y `Releases-rust\`** (EXE `2 071 552 B`, SHA-256 `8062DA1F6D83A7638C7A137FD891D1292EA1BD1E3EB67ED5E9B237D262090AB6`):
- **Reposo válido (18/18, 0 descartadas):** v17 `BASE` 9,211 MiB / 0,00211 %, `COMPLETO` 12,211 MiB / 0,08849 % (sin regresión respecto a v15 12,148 MiB / 0,07899 %).
- **Lanzador (`4533159`):** paquete secuencial de iconos `pack-{size}.bin` + lectura rápida de catálogo.
- **Iconos ocultos `^` y bandeja (`af30751`):** `IUIAutomation` perezoso sin teclas sintéticas, verificado en Windows 11 Build `26300.10251`.
- **Calidad y disco:** `fmt`, `clippy -D warnings`, **397/397 pruebas unitarias**, 0 DetectionID nuevos, 39/39 `src/*.cs` idénticos, **+5,76 MiB netos** libres tras limpieza (869,11 MiB recuperados). Detalle en [Ronda v18](RUST-PRUEBAS-FINAL.md#ronda-v18).

v15 parte de `1b61c75`, cierre documental `04390c9`. El bisect no
reprodujo el salto de BASE. El despacho Win32 común difiere las
notificaciones que pueden reenviarse y conserva la clausura si
el HWND se destruye dentro del manejador. Modo juego es una
adición de Rust; pasó 300 transiciones en el Dock aislado y los
ciclos de ventanas bajo carga sintética. Las mediciones y puertas
se registran en [Ronda v15](RUST-PRUEBAS-FINAL.md#ronda-v15).

La ronda v12 parte de `095e630`. La lupa al 200 % pasa de
17,47–17,77 ms a 10,59–11,34 ms de p95 (medianas por perfil de
tres pasadas). La matriz completa de escala y perfil pasa 16,7 ms.
El release extraído pasa el límite de CPU en tres ventanas consecutivas:
0,06241 / 0,07043 / 0,05736 % en COMPLETO y 0,000 % en BASE. Véanse
[RUST-MEMORIA.md](RUST-MEMORIA.md#reposo-comparado-por-release-v12) y
[RUST-PRUEBAS-FINAL.md](RUST-PRUEBAS-FINAL.md#ronda-v12).

La ronda v10 parte de `77d9207`. Reprodujo el código 101 de la Isla
con traza del panel Sistema, y comprobó el arrastre sintético del
Dock con persistencia. El desglose inicial de lupa está en
[RUST-MEMORIA.md](RUST-MEMORIA.md); los resultados de cierre de v10
se registran en [RUST-PRUEBAS-FINAL.md](RUST-PRUEBAS-FINAL.md).

La [ronda v9](RUST-PRUEBAS-FINAL.md) separa las pruebas ejecutadas en
esta máquina de las puertas de escritorio y hardware pendientes. El
Dock corrige el alfa de la columna cacheada (`347b773`); los tres
perfiles superaron la comprobación aislada de píxeles del borde.

| Área | Estado y evidencia |
|---|---|
| BASE (`f76b3be`) | 181,01 s; Private 9,61 / 10,38 / 10,34 MiB (mediana **10,34**); WS 32,60 MiB; CPU 0,01295 %; GDI/USER 50/11; 376 handles; 7 hilos; GPU sin dato. Meta ≤10 MiB no acreditada; 11,46 MiB no reproducidos. |
| COMPLETO tras B1, sin reproducción (`85683ed`) | Cada fila: duración; Private mediano; WS mediano; CPU del equipo; GDI/USER; handles; hilos. Tres ventanas de 60 s por perfil. Memoria GPU: sin muestras del PID en todos los perfiles. |
| Persistente | 182,09 s; **12,82 MiB**; 46,70 MiB; **0,22418 %**; 58/17; 426; 10. Primera corrida: 1,96054 % de CPU. |
| Sin periféricos | 189,55 s; 12,77 MiB; 46,63 MiB; 0,19990 %; 58/17; 426; 11. |
| Sin reproductor | 181,68 s; 12,22 MiB; 44,99 MiB; 0,09353 %; 56/16; 422; 11. |
| Sin widgets | 181,80 s; 11,61 MiB; 43,13 MiB; 0,17082 %; 52/12; 426; 10. |
| Cristales estáticos | 181,83 s; 12,55 MiB; 45,55 MiB; 0,09668 %; 58/16; 422; 10. |
| Sin Isla | 181,73 s; 12,33 MiB; 45,32 MiB; 0,12467 %; 56/16; 426; 11. |
| Cápsulas, mezclador cerrado | 181,80 s; 16,04 MiB; 55,14 MiB; 0,27503 %; 63/25; 455; 11. |
| Cápsulas, mezclador abierto | 181,82 s; 16,52 MiB; 56,96 MiB; 0,31688 %; 63/25; 455; 11. |
| Clásico, mezclador cerrado | 189,52 s; 16,01 MiB; 55,72 MiB; 0,28959 %; 63/25; 455; 11. |
| Clásico, mezclador abierto | 181,81 s; 16,55 MiB; 62,29 MiB; 0,49308 %; 65/29; 488; 12. |
| Lanzador abierto | 182,00 s; 20,62 MiB; 80,27 MiB; 0,29834 %; 64/30; 643,5; 13. |
| Incrementos frente a persistente (Private / CPU) | Periféricos +0,05 MiB / +0,02428 pp; reproductor +0,60 / +0,13065; tres widgets +1,21 / +0,05336; Vivo frente a Estático +0,27 / +0,12750; Isla y medios +0,49 / +0,09951; Cápsulas cerrado/abierto +3,22/+3,70 / +0,05085/+0,09271; Clásico cerrado/abierto +3,19/+3,73 / +0,06541/+0,26891; Lanzador +7,80 / +0,07416. Diferencias entre perfiles, sin atribución por asignación. |
| Techo y valores de inicio | **23 MiB Private** provisionales (máximo de 20,72 MiB con Lanzador y margen de 1,5 MiB, redondeado). Por decidir qué queda apagado al inicio: Vivo por superficie persistente, los tres widgets, el reproductor flotante y su visualizador, medios de Isla y letras en línea. Por decidir si el mezclador queda bajo demanda. Sin cambios de configuración. |
| Retorno al cerrar (`f8ee99b`) | En MiB de Private: antes / abierta / máximo abierto / 10 s / 60 s; coste mediano y retención tras el primer cierre. Perfil aislado distinto de COMPLETO. Los cinco casos vuelven a menos de 1 MiB de la base a los 10 s y a los 60 s. |
| Cápsulas | 11,09 / **13,79** / 14,93 / 11,40 / 11,09; coste +2,70; retención +0,54. |
| Clásico | 11,50 / **12,45** / 12,49 / 11,61 / 11,50; coste +0,95; retención +1,35. |
| Lanzador | 13,96 / **17,88** / 18,41 / 14,50 / 14,04; coste +3,91; retención +4,91. |
| Finder (2053 archivos) | 12,37 / **18,88** / 19,34 / 12,23 / 12,37; coste +6,51; retención +2,70. |
| Ajustes | 9,70 / **12,86** / 12,95 / 9,70 / 9,72; coste +3,17; retención +0,22. |
| Límite de la optimización de memoria | Cápsulas alcanza 13,79 MiB en el perfil aislado; en COMPLETO parte de 12,82 MiB y añade 3,22–3,70 MiB. El Lanzador queda por encima de 16 MiB en ambos perfiles: 17,88 MiB aislado y 20,62 MiB en COMPLETO. En el primer cierre del Lanzador quedan cargadas 46 DLL del sistema; retirar el trabajador inactivo no produjo una reducción fuera del ruido. Los datos no aíslan el coste de cada DLL o asignación. |
| Carga diferida en BASE | **NO VERIFICADA**. `dock_window.rs` inicia el barrido PnP aun sin consumidores visibles; la frecuencia posterior ya usa la configuración. `macdock-render` reserva 4096 bytes para las muestras de cada anillo `FrameStats`, muy por debajo de los 0,34 MiB que faltan. Se revisaron ambas rutas; falta una comparación de Private antes/después en el mismo perfil con un arnés medible, sin ejecutar release. No se atribuye ahorro ni se cambia el arranque sin medirlo. |
| Reproductor visible | 0,16836 → 0,07441 % de CPU al repintar solo cuando cambia la pista; quedan ~96 consultas GSMTC por 180 s. |
| Carpetas conocidas | Causa: Finder construía rutas físicas a partir de `USERPROFILE` y omitía las inexistentes. `macdock-native` resuelve los siete destinos del Shell; Finder conserva orden y límite, adapta en memoria las rutas físicas antiguas y muestra las no disponibles. Prueba con perfil y destinos separados aprobada (`validar-rust-20261220-212107-362`). Lectura de atributos: Documentos redirigidos 18 entradas (17 visibles), físicos 5 (2 visibles, 3 puntos de reanálisis), OneDrive 8 (7 visibles); 0 marcadores de nube detectados. Sin lectura de contenido; apertura real pendiente. Lanzador y Spotlight usan el mismo resolvedor; las pilas y el vigilante de Descargas ya resolvían el destino del Shell, y arrastre, Quick Look y Papelera reciben una ruta ya elegida o una ubicación virtual. |
| Indicador del Explorador | Causa comprobada por código: el filtro ya excluía clases del Shell distintas de `CabinetWClass`, pero la lista de ventanas se calculaba al construir el Dock y podía sobrevivir al cierre. Los WinEvent existentes actualizan esa lista y retiran ventanas ya no elegibles. Se aceptan `CabinetWClass` y `ExploreWClass`, y Finder se distingue por clase propia y PID (la misma ancla, como en C#). La prueba simulada de cero, una y dos ventanas, cierre y exclusión de ventanas auxiliares pasó (`validar-rust-20261220-212439-574`). Píxeles del Dock y cierre real **NO VERIFICADOS**; falta el juez autorizado y el escritorio. |
| Animaciones v5 | [Auditoría por efecto](RUST-ANIMACIONES.md). `5463e45` y `10d6248` comparten progreso y política de movimiento; `4807163` integra WinEvent y captura asíncrona cancelable (120 ms) en el Dock, opacidad de Cápsulas y fundido/asentamiento del Lanzador. Pruebas unitarias de reversión, reapertura y 60 ciclos; `AnimFueraPantalla` midió 60 repeticiones sintéticas por efecto con p95 máximo 1,971 ms y `AnimVentanas` una ventana propia. CPU, Private, handles y GDI reales en primer plano, captura visual de ventanas externas y cajones **NO VERIFICADOS**: la sesión no dio primer plano y no se forzó. El candidato aislado `f6c4cca` incluye estos cambios. |
| Finder B3/B5 | Iconos por atributos sin abrir contenido (`f30676b`, `8f41ab8`, prueba con proveedor espía); resultados de imagen y directorio acotados hasta su consumo y columnas por lotes con cancelación (`a32ca91`, 178 pruebas). Geometría del pulgar extraída sin cambiar el comportamiento (`8bea9a4`, 178 pruebas). Rueda, AvPág y arrastre llegan al manejador real en el nuevo caso (`d6b34b4`); compilado, ejecución pendiente del lote de escritorio. No se ha comprobado la carrera de cambio de atributos ni un marcador real de OneDrive. |
| Centro A1 | `centro_window.rs` cuenta `WM_PAINT` e invalidaciones con `Diagnostico=1`. En `error.log`, buscar `centro pintura`, esperar los datos iniciales y comparar el reposo con el puntero quieto fuera y dentro, con Aplicaciones abierto y con Vivo sobre fondo inmóvil. Dividir cada recuento por `ms/1000`: debe acercarse a cero cuando no cambie el contenido; un pico al abrir, redimensionar o mover el fondo no mide reposo. Compilado; tasa y parpadeo **NO VERIFICADOS**: falta ejecutar esos estados en el escritorio. |
| Barra A2 | `231f831` registra los WinEvent consumidos y `50d9cc7` reconcilia eventos retrasados. Con `HideTaskbar=0`, la traza podía leer una caché de barras sin inicializar; `21beeba` la prepara antes de leer la visibilidad. El backend falso cubre la lectura pasiva sin modificar auto-ocultar. En `barra-tareas.txt` de la carpeta aislada, comparar `WinEvent` y `barra` al cambiar de ventana o volver de pantalla completa. Visibilidad real **NO VERIFICADA**. |
| Pendientes | El cristal Vivo aún usa la sonda GDI; no hay garantía de 250 ms sin aviso del sistema. `CoreMessaging.dll (0xE0464645)` sigue **ABIERTO**. Ocurrió con y sin el guardia STA; `0bcefd5` mitiga el fallo solo en el arnés. |
| Superficies del escritorio | `80d440c` y `6010957`: posición y reaplicación del orden con APIs de ventanas normales; las pruebas con monitores simulados cubren margen, apilado y monitor retirado. Win+D/Peek **NO VERIFICADOS** en el escritorio: el orden inferior no garantiza que Explorer conserve la ventana visible. Sin SetParent, inyección ni ganchos nuevos. `bc935b9` prueba 96/120/144 DPI con mensaje sintético en la ventana del reproductor; transición física entre monitores pendiente. |
| PCM y letras | `746f507`: arranca PCM al reproducir con visualizador visible; ocultar o cerrar suelta el receptor. `0c2a7fd`: pruebas sintéticas de límites y saltos de letra y parada de picos; la prueba de sesión SMTC/tono WASAPI propios detecta ambos, sin ejercitar el ciclo de vida de PCM. `macdock-native/src/loopback.rs` captura la salida completa: falta validar el ciclo en una salida aislada para no captar audio ajeno. |
| Ajustes y cajones | `19bddab`/`b96f057`: opciones discretas y renders de las 18 secciones en dos temas y tres escalas. `6488c7b`: tarjeta compartida de Aplicaciones en Cápsulas y popup Clásico; `dff5fce` acota la espera del trabajador en Cápsulas y habilita Reintentar. Wi-Fi, Bluetooth y Salidas tienen plazo en `centro_drawer.rs`; Periféricos usa la instantánea del Dock. La matriz completa de fallos y el reintento en Aplicaciones Clásico **NO VERIFICADOS**: el popup actual distingue el vacío, pero su proveedor de instantáneas no expone un fallo. |
| FFI | `e62c84f`: menús, registro del temporizador y formatos del reloj/calendario en `macdock-native::win32`. `widgets.rs` conserva el callback seguro por su acceso al estado del widget; `main.rs` no declara FFI. `crash_stack.rs` conserva el manejador y las estructuras del diagnóstico de excepción, compilados solo con `test-harness`. |
| Puerta de calidad | v5 (`4807163`): `fmt --check` y Clippy `-D warnings` aprobados, con el aviso de Cargo por compartir `main.rs`. 359 pruebas sin arnés en 15 paquetes y 233 con arnés en los dos paquetes que lo admiten; una consulta de hardware excluida por corrida. 39 SHA-256 de `src/*.cs` idénticos. `Ciclos` final `validar-rust-20261221-181928-157`: 60 ventanas por grupo y 120 del Centro, `fallos=0`, `cierres-0xE0464645=0`; arnés `3CF4CF77E47D9DD2ED4101267E733CD65D9C53181D8D3F092805B17B329EEBA3`; logs `macdock-v5-final-*.log`. Árbol limpio salvo `referencias/`; target eliminado. |
| Lote de escritorio v3 | **PENDIENTE** por instrucción del usuario. `tools/validar-rust.ps1 -SoloArnes` incluye 60 ciclos y el caso FinderRueda. No se ejecutó el lote. La evidencia `validar-rust-20261220-195649-666` corresponde a `0bcefd5` y no acredita la revisión v3. |
| Binario de prueba | `prueba\MacDock.exe` v3, sin `test-harness`, desde `7726a49` (20/12/2026): 1 903 104 B, SHA-256 `9960671B1765DE762607BE130D5E6C5B5EF66863D690BFCAFDA978F7BDF66F4C`; escaneado y no ejecutado. Respaldo verificado y detalles en `RUST-RELEASE.md`. |
| Validación del usuario | Escritorio y hardware reales, cambios del fondo Vivo, reproducción y marcador real de OneDrive. Publicación pendiente de esta validación. |

Las secciones que siguen conservan el historial de cada ronda.

## Reconciliación de los cambios locales de v5

Los nueve cambios locales coincidían archivo por archivo con `8990880`.
Se comparó el hash Git normalizado de cada archivo y la ausencia del
archivo de auditoría. La reaplicación de los cambios posteriores dejó
vigentes `2f8e9fe`, `3a6dfe6` y `5463e45`. El estado anterior sigue
disponible en `8990880` y no se hallaron cambios sin clasificar.

| Archivo | `git diff --stat` inicial (+/−) | Cambios ya registrados |
|---|---:|---|
| `docs/RUST-ANIMACIONES.md` | 0/54 | Auditoría de `5463e45`. |
| `docs/RUST-PROGRESO.md` | 0/3 | Evidencia de Finder, indicador y animaciones. |
| `rust/crates/macdock-app/src/anim_engine.rs` | 0/7 | Preferencia de movimiento de `5463e45`. |
| `rust/crates/macdock-app/src/dock_window.rs` | 69/249 | Indicador de `3a6dfe6`; movimiento de `5463e45`. |
| `rust/crates/macdock-app/src/finder_window.rs` | 61/140 | Carpetas conocidas y favoritos de `2f8e9fe`. |
| `rust/crates/macdock-app/src/launcher_window.rs` | 3/35 | Fundido de `5463e45`. |
| `rust/crates/macdock-app/src/main.rs` | 6/6 | Uso de carpetas conocidas de `2f8e9fe`. |
| `rust/crates/macdock-dock/src/animations.rs` | 0/43 | Interpolación y prueba de reversión de `5463e45`. |
| `rust/crates/macdock-native/src/lib.rs` | 23/57 | Resolvedor de `2f8e9fe`. |

La validación unitaria de la aplicación con arnés pasó 187 pruebas;
se filtró la consulta de hardware. Incluyó las pruebas de redirección
de carpetas y del indicador de Explorer. SHA-256:
`5A325D37B25760B73481AD141E5052E32EF94A3F58889AF7EA40441B2785E455`.

## Mapa de Ajustes v5 antes de la reorganización

| Antes | Después |
|---|---|
| Isla y Reproductor ofrecen dos interruptores para `isla_media`. | Reproductor conserva «Música en la Isla» como única edición; Isla indica dónde está. |
| Isla intercala tema, contenido, tamaño y comportamiento. | Isla ordena primero apariencia y posición, después contenido y por último comportamiento. |
| Spotlight y Finder intercala opciones de ambas herramientas. | Finder reúne habilitación, archivos ocultos, vista y Quick Look; después quedan el atajo e historial de Spotlight. |
| Centro de Control muestra estilo, periféricos y HUD en un bloque. | Conserva sus opciones de Centro al principio y presenta juntas las cuatro opciones del HUD. |
| General tiene los controles de energía propios de MacDock; Windows y energía tiene la vista del plan. | Se conservan esas ubicaciones: la vista del plan es de solo lectura. |
| Volumen por aplicación, Periféricos, Lanzador, Widgets, Apariencia, Animaciones, Liquid Glass, Avanzado, Almacenamiento y Sistema. | Conservan sus ediciones y nombres; ninguna clave existente se renombra. |

## Cristal v5 por superficie

| Superficie | Hallazgo y alcance | Perfil propuesto para comparar |
|---|---|---|
| Dock | La capa común no se crea en Estático. El fondo de producción coincide píxel a píxel y por hash con la capa ausente, en ambos temas. | Estático |
| Barra | Usa la capa común. Escarchado reintenta si falla o no se convierte el primer fotograma, y deja de solicitar al obtenerlo. | Estático |
| Isla | Comparte la misma corrección de primer fotograma y recorte. | Estático |
| Lanzador | Usa `CaptureStream`; queda por cotejar la primera composición in situ. | Escarchado |
| Centro | Usa `CaptureStream`; queda por cotejar la primera composición en ambos estilos. | Escarchado |
| Spotlight | Material propio. Sin defecto del capturador reproducido. | Estático |
| Finder | Material propio. Sin defecto del capturador reproducido. | Estático |
| Widgets | Apariencia propia con capturador compartido. Falta una comparación visual en escritorio. | Estático por widget |
| Reproductor | Capa común y radio de tarjeta compartido con el contenido. | Estático |
| OSD | Material propio. Sin defecto del capturador reproducido. | Estático |

Liquid Glass muestra las seis vistas previas de perfiles que ofrece
actualmente; son muestras de material con un fondo sintético. Los
valores iniciales no cambian. La prueba del Dock cubre su ruta de fondo,
no una sesión con iconos y ventanas del usuario.

## Medición de COMPLETO v5

**NO VERIFICADA.** `validar-rust.ps1 -CasoArnes Completo` usa el arnés
identificado por Cargo y `medir.ps1 -PrimerPlano` comprueba su PID en
cada muestra. El Dock aislado se mostró con activación habilitada y
se pidió el primer plano por la API ordinaria. El HWND propio apareció,
pero a los 10 s el primer plano pertenecía a otro PID. Se cerró
normalmente el arnés y no empezó el muestreo. No se usaron uniones
de hilos ni entrada simulada para forzar el foco.

Intento `validar-rust-20261221-151330-270`, SHA-256 del arnés:
`51238E1C0F75323A9065D5D562F3B787AC3DC9788BD457BEFDEB892CE58F408D`.
Se conserva la medición histórica de COMPLETO.

## Compatibilidad y alcance del candidato v5

| Comprobación | Estado |
|---|---|
| Windows actual, 125 % de DPI | Arnés de Isla, Finder y casos unitarios verificados; no equivale a una prueba con release. |
| 100/125/150 %, claro y oscuro | Matrices excluidas de la superficie del escritorio: Ajustes, Finder y cristal de prueba. El cambio físico de monitor y 144 Hz quedan **NO VERIFICADOS**. |
| Windows 10 y Win+D/Peek | **NO VERIFICADOS** en esta ronda. |
| Bluetooth, PCM de la salida y marcador de nube | **NO VERIFICADOS**. Se conservan las pruebas sintéticas y recuentos por atributos. |
| Animaciones de ventanas externas, Cápsulas y Lanzador | **APROBADO en pruebas aisladas** (`4807163`). 60 repeticiones de rasterización sintética por efecto, p95 máximo 1,971 ms; ventana propia `AnimVentanas` con p95 3,44–4,37 ms; pruebas unitarias de reversión, reapertura y 60 ciclos. El coste en escritorio, CPU, Private, handles y GDI en primer plano, la captura visual externa y la paridad de cajones quedan **NO VERIFICADOS**. Véase [RUST-ANIMACIONES.md](RUST-ANIMACIONES.md). |
| Candidato aislado | **APROBADO en aislamiento**, desde `f6c4ccabc38a00ae62b410ffbf6f08896ccd3246` (código `4807163`), escaneado sin ejecutar; [ficha y hash](RUST-RELEASE.md). Sustituye al candidato parcial de `bf0042d`. |
| Medición interactiva | BASE y COMPLETO preparados en `tools\validar-rust.ps1`, vinculados al SHA-256 del candidato aislado vigente; comando y duración (7–9 min) en [RUST-VALIDACION-2.0.md](RUST-VALIDACION-2.0.md). El intento anterior no obtuvo primer plano, no se ejecutó la medición y no se repitió. |

El caso individual de 60 ciclos se ejecutó al cierre
(`validar-rust-20261221-181928-157`, árbol `4807163`, arnés
`3CF4CF77E47D9DD2ED4101267E733CD65D9C53181D8D3F092805B17B329EEBA3`):
60 ventanas por grupo y 120 del Centro, cero fallos y cero cierres
`0xE0464645`; catálogo, medios y mezcladores usan proveedores aislados.
La corrida previa fue `validar-rust-20261221-153120-747` con el arnés
`046AD2347F74A98E9A6E6AA0364AA27E45F7D5D737FF352588B5A008573842A2`.
Verifica ventanas visibles y dibujadas; la retención de Private de cada
animación no se midió. El lote de escritorio completo no se ejecutó.

## Histórico: auditoría de cierre en `473ff04`

El objetivo de 25–35 MB en `CLAUDE.md` corresponde a C#. Para Rust se
mantiene el objetivo de alrededor de 10 MiB Private en BASE; COMPLETO
requiere otro presupuesto. No se cambia el historial de las mediciones.

| Área | Estado en código | Problema o evidencia que falta | Prioridad | Acción |
|---|---|---|---|---|
| Runtime | Real; arnés Win32 de 60 ciclos aprobado en la ronda anterior | CoreMessaging abierto, no reproducido fuera del arnés | Alta | Conservar activación y repetir la puerta del arnés |
| Dock | Real; diagnósticos aislados | Regresión de escritorio no comprobada en esta ronda | Alta | Validar clics, superficies y trazas |
| MenuBar | Real, integrada | Bandeja, escalado y pantalla completa pendientes de escritorio | Media | Comprobar junto con Isla |
| Isla dinámica | Real, integrada | Continuidad en transiciones y suspensión pendientes de escritorio | Media | Verificar estados y plazos |
| Finder | Real, parcial | La enumeración confunde errores con carpeta vacía; carga, rueda y cachés incompletas | Máxima | Corregir enumeración antes de los demás cambios |
| Quick Look | Real en el módulo Finder | Proveedores COM y ciclos de recursos pendientes de escritorio | Media | Validar con archivos aislados |
| Spotlight | Real en la aplicación | Pruebas de foco, apertura y coste sobre árboles grandes pendientes | Media | Conservar trabajador y validar |
| Centro de Control | Real, Clásico y Cápsulas | Interacción real, hardware y fondo vivo pendientes | Media | Validar por estilo |
| Ajustes | Real, persistencia probada | Restablecer y aplicar en vivo pendientes de escritorio | Media | Validar sin escribir configuración real |
| Widgets | Reales; geometría y color fuera de pantalla probados | DPI del reproductor y visibilidad con Win+D/Peek pendientes | Media | Revisar integración sin rehacer diseños |
| Música | GSMTC real compartido; gráfica de picos | No hay capturador PCM ni sesión SMTC propia de prueba | Alta | Separar pruebas sintéticas de validación del sistema |
| Volumen por aplicación | Core Audio real; backend falso en pruebas | Hardware y comportamiento real pendientes | Media | No enviar cambios de volumen en pruebas |
| Liquid Glass | Motor real; recorte y agrupación probados | Live sigue tomando muestras periódicas; falta puerta visual por superficie | Alta | Verificar exclusión, fondo y coste |
| Memoria | BASE histórico de esta rama: 9,49 MiB; parcial Live: 12,90 MiB | Falta COMPLETO equivalente y atribución por función | Alta | Medir sin equiparar el perfil parcial a COMPLETO |
| Distribución | Paquetes históricos y copia manual previa | No corresponden al cierre actual | Alta | Solo candidato manual; publicación pendiente |

Tamaños iniciales: `dock_window.rs` 9 179 líneas, `finder_window.rs` 4 912,
`centro_window.rs` 3 869, `settings_window.rs` 3 482 y `main.rs` 3 422.
`macdock-menubar`, `macdock-quicklook` y `macdock-spotlight` no tienen
consumidores Cargo; sus ventanas reales siguen en `macdock-app`. El
inventario FFI fuera de `macdock-native` comprende `finder_window.rs`,
`widgets.rs`, `widgets/calendar.rs`, `widgets/clock.rs`, `main.rs` y
`crash_stack.rs` (solo arnés).

Disco al inicio: 7 031 083 008 B libres en C:. Inventario por carpeta en
`%TEMP%\opencode\cierre-inventario.txt`. No se encontraron destinos Cargo
que borrar. Se conservan los ZIP, las cachés Cargo y demás temporales.

## Histórico: investigación del cierre anterior

- **Fase 1: ABIERTA, no reproducida fuera del arnés, sin pila capturada.** El arnés aislado de Ajustes
  reprodujo `0xe0464645` en `CoreMessaging.dll`. Sin activar Ajustes no se
  reprodujo en las pruebas realizadas, pero tampoco recibió el foco.
  Omitir `AttachThreadInput` o usar `SwitchToThisWindow` tampoco consiguió
  el primer plano en la prueba; no son correcciones aceptables. Desunir
  las colas inmediatamente después de `SetForegroundWindow` falló en dos
  ejecuciones, tras los ciclos 80 y 58. Omitir solo `SetFocus` o
  `SetActiveWindow` también reprodujo el cierre. La causa exacta sigue
  sin confirmar; no se ha cambiado el comportamiento de activación.
  El manejador vectored exclusivo del arnés no recibió la excepción en la
  segunda ejecución de 150 ciclos, que terminó con `0xe0464645` tras el
  ciclo 39; no hay pila capturada por él. Posiblemente es un fast-fail o
  se origina fuera del alcance del manejador; no está confirmado. Sin `AttachThreadInput` se
  completaron 300 ciclos con 300 ventanas verificadas y cero fallos, pero
  la ventana no obtuvo el primer plano en la comprobación anterior. No
  equivale a un clic real ni prueba que el fallo sea exclusivo del arnés
  o que la aplicación esté libre del fallo. El supervisor `validar-rust.ps1`
  cuenta el código `0xe0464645` en los ciclos y reintenta una sola vez;
  los demás códigos siguen siendo fallos. Prueba simulada del supervisor:
  cierre y éxito posterior ejecutan dos intentos; otro código falla sin
  reintento. No se seguirá investigando en esta ronda.
- **Pruebas nativas:** inicializar COM antes de consultar asociaciones
  superó 100 ejecuciones completas del binario de pruebas nativas; formato,
  Clippy nativo y 38 pruebas nativas superados antes del commit `1c041e9`.
  La validación general sigue pendiente.
- La instrumentación actual solo se compila con `test-harness`. Las evidencias están en
  `%TEMP%\opencode\FINAL-p1`; no se ha generado ni publicado un paquete.
- Fases 2 a 6 y ejecutable para prueba manual: **PENDIENTES**. La fidelidad
  del reloj requiere una referencia visual. La publicación sigue pendiente
  de la validación del usuario en el escritorio.

## Continuación de MacDock 2.0

### Lista de comprobaciones en ese corte

- **3, reproductor:** diseño, disco animado, progreso y transporte
  implementados. El código Rust no tenía un capturador WASAPI loopback
  reutilizable: `PeakMeter` lee el pico del endpoint por Core Audio.
  La gráfica muestra el historial de esos picos reales de la mezcla del
  sistema, no una onda de muestras PCM. El requisito PCM queda **PENDIENTE**.
- **5, ubicación:** se crean cuatro ventanas de herramienta sin activación
  ni TOPMOST inicial. El modo escritorio usa el fondo del orden Z; el Dock
  repone el orden al cambiar el primer plano y al avisar `TaskbarCreated`.
  Hay cobertura de geometría con monitores simulados, no de Win+D, Peek,
  arrastre, pantalla completa ni reinicio real de Explorer. El reproductor
  aún no reajusta su lienzo al cambiar de DPI y ese caso queda **PENDIENTE**.
- **7, diagnóstico aislado:** `Diagnostico=1` registra el clic, la decisión
  Finder/Shell y el código de `ShellExecuteW` en `explorador-dock.txt`.
  `barra-tareas.txt` registra WinEvents recibidos, política y lectura de
  visibilidad tras ocultar/restaurar. Los archivos nuevos solo se habilitan
  en una carpeta canónica bajo `%TEMP%\opencode`. Pasaron 16 pruebas
  de barra con backend falso; no se cambió la barra ni se abrió Explorer.
- **8, K3/K2:** verificados los perfiles, la captura agrupada y el
  requisito WDA contra `glass_engine.rs` y sus llamadores. La nota
  vigente de `RUST-DECISIONES.md` distingue Centro Clásico de Cápsulas
  y separa la cadencia de captura de la decisión de repintar.
- **9, memoria:** BASE y perfil parcial medidos (9,49 y 12,90 MiB
  Private). **COMPLETO PENDIENTE**: falta una sesión SMTC propia y la
  captura PCM; las dos variantes del Centro y el mezclador abierto no
  se incluyeron en la corrida parcial. Datos y límite provisional en
  `RUST-MEMORIA.md`.
- **11, puerta de calidad:** `fmt --check` y Clippy con `-D warnings` en
  ambas variantes; 296 pruebas por variante, cero fallos. Arnés aislado
  de 60 ciclos: salida 0 y `fallos=0`, con 60 verificaciones de widgets
  y 60 del reproductor (visibles, tamaño no nulo, contenido y estilo).
  Los 39 C# conservan SHA-256. No se ejecutó el lote de escritorio.
- **12, prueba manual:** release GNU sin arnés, 1 825 280 B, SHA-256
  `2C32F7D52DFF072CB0522F4E3A37827C6B1A806E10ABB25C9644C7B1ACB241C8`.
  Defender sin detecciones nuevas; sin cadenas `MACDOCK_TEST_` o `PERF_TEST`
  en ASCII ni UTF-16LE. Copia verificada en `prueba\MacDock.exe`.
  Se eliminó `%TEMP%\opencode\FINAL-target`; quedaron 7 148 986 368 B libres
  en C:. El binario de prueba manual no se ejecutó ni se empaquetó.

| Paso | Estado | Auditoría al iniciar |
|---|---|---|
| Q1 · Memoria y CPU | NO VERIFICADA | Cerrado por plazo: último par 9,24/9,34 MiB y 0,006/0,014 % de CPU del equipo. No se reprodujo una regresión entre los extremos. Se conserva el techo histórico de 7,77 MiB sin declarar conformidad. |
| Q2 · Modales | NO VERIFICADA (código y arnés completos) | Tick compartido en Finder, Spotlight, Quick Look, Ajustes, Lanzador, Centro, menús y popups; el lote ejecuta 60 ciclos por ventana modal, cesión/cierre y `MACDOCK_TEST_Q2_TICKS` (60 ticks de reloj/hover). Los tests unitarios pasan; falta ejecutar `validar-rust.ps1` en escritorio activo. |
| Q3 · Higiene | SUPERADA (estática) | `fmt --check` y Clippy `-D warnings` en ambas variantes; **250 pruebas superadas, 0 fallidas, 0 ignoradas** con y sin `test-harness` (15 grupos por variante, lotes < 100 s). Release GNU temporal `F042F8FB...A0BDF0` (1 716 736 B) sin `MACDOCK_TEST_` ni `PERF_TEST` en ASCII/UTF-16LE; escaneo estático de Defender sin detecciones nuevas. Un lote nativo del arnés agotó 45 s y se repitió completo sin fallo; no se reprodujo. |
| K3/K2 · Cristal por componente | SUPERADA (código y pruebas) | Las peticiones cercanas se recortan desde una captura compartida y acotada; todas las superficies usan el motor. Dock, barra e Isla siguen en Static por defecto; perfil, intensidad, contraste y reflejo por componente, más diagnóstico de solicitudes/capturas/fallos. WDA sigue siendo requisito para capturar. Clippy, 91 pruebas de app y 24 de core superadas; cristal en escritorio y puertas visuales NO VERIFICADOS. |
| L2 · Música | SUPERADA (código y pruebas) | Un propietario MTA de GSMTC para Isla, Centro y reproductor flotante. Se comparte la carátula y su paleta; el flotante tiene transporte, nivel del endpoint y letras sincronizadas con estados. Ajustes ▸ Reproductor aplica presencia, visualizador y consulta optativa de letras. Clippy y 89 pruebas de app + 37 nativas superadas. Reproducción, transporte y letras reales NO VERIFICADOS. |
| M2 · Volumen por aplicación | SUPERADA (código y pruebas unitarias) | Servicio MTA persistente por eventos con liberación a 10 s (`8735641`), menú contextual Volumen/Silenciar (`b50188d`), filtro sistema/ocultas y gestión inicial (`5be9ee2`), cajón real Aplicaciones en Cápsulas con teclado/foco/seis filas y `VolumenAppAgrupar` en cajón y popup (`d9d8665`), gestión individual Ocultar/Mostrar por app incluidas ocultas sin sonido (`a903b63`). Pruebas del servicio serializadas para evitar la carrera que colgaba la suite nativa. `fmt --check`, Clippy `-D warnings`, 233 pruebas sin arnés y 233 con `macdock-app/test-harness`. NO VERIFICADA la interacción visual en escritorio y los reproductores reales. |
| N2 · Widgets | SUPERADA (código y pruebas) | Host independiente (`6060890`), reloj (`248305f`), calendario (`7fe750f`), batería de periféricos (`64a223a`), cristal por widget (`53bc02d`) y Ajustes en vivo (`0c28166`). Recolocación al volver de pantalla completa y dibujo fuera de pantalla (`d0a4de6`); pausa cuando Windows oculta la ventana (`becb3e3`). 242 pruebas superadas por variante, con y sin `test-harness`. |
| W1 · Widgets: hover, batería y validación | SUPERADA (código y pruebas; fidelidad visual PENDIENTE) | Hover del calendario con `WM_MOUSEMOVE`/`WM_MOUSELEAVE` y `TrackMouseEvent`, sin temporizador nuevo; batería con «Carga no disponible» y línea separada del equipo; matriz de 66 renders fuera de pantalla; 60 ciclos con `fallos=0`; memoria BASE/COMPLETO medida. Detalle en `docs/RUST-WIDGETS.md`. |
| D1 · Explorador desde el Dock | SUPERADA (código y pruebas) | `fce81ad`: `.lnk` y AUMID reales, `shell:AppsFolder` de respaldo, `plan_app_action`/`plan_launch_action` con backend falso, foco `AttachThreadInput`/`SwitchToThisWindow` y arnés `MACDOCK_TEST_DOCK_EXPLORER_ACTIONS`. Escritorio real NO VERIFICADO. |
| T1 · Barra de tareas | SUPERADA (código y pruebas; real NO VERIFICADA) | `e5f2af5`: backend falso y 10 pruebas de política/eventos; `TaskbarCreated`, primer plano, pantalla y pantalla completa; marcador y restauración. Barra real NO VERIFICADA. |
| O2 · Ajustes | SUPERADA (código y pruebas) | «Restablecer» por sección (Dock, Isla, Centro, Lanzador…), valores de Windows en solo lectura y aplicación en caliente del Dock (tamaño, posición, tema, cristal, widgets, música, barra, isla, gancho de escritorio y tarea). Verificado por Clippy y 95 pruebas de app; interacción visual y escritura real de Windows NO VERIFICADAS. |
| P2 · Validación y paquete | PENDIENTE (tras validación del usuario) | `validar-rust.ps1` ampliado con los arneses Q2; no se ejecutó en escritorio. No se generó paquete. |
| Q2 · Escritorio | NO VERIFICADA | El arnés compila y las pruebas unitarias pasan; la ejecución en escritorio real queda para el usuario. |

### Auditoría de pendientes del tramo final

La tabla histórica conserva las mediciones de cada ola. Esta lista recoge
lo que queda tras contrastarla con `RUST-PARITY.md` y los puntos de entrada
actuales de Rust.

| Ola | Hecho en código | Falta en código | Requiere escritorio o hardware |
|---|---|---|---|
| B/H · Isla y medios | L2, arrastre acotado y persistente, mirada al puntero, respuesta al pulsar, respeto al movimiento reducido, expansión por hover/pista y paginado de periféricos. | Ninguno en el alcance pedido. | Reproducción, sincronía, gestos y paridad visual. |
| C · MenuBar | Clics de reloj, sistema, app activa, Centro, Lanzador y bandeja. Wi-Fi, volumen y batería abren directamente su cajón. | Ninguno en el alcance pedido. | Bandeja y elección de destino en escritorio; puerta visual. |
| BatteryHub | Popup, retención de estado, refresco y reconexión, widget N2 y cajón del Centro con la instantánea compartida. | Ninguno en el alcance pedido. | Lecturas y reconexión de periféricos reales. |
| D · Centro | Clásico y Cápsulas, tarjeta GSMTC compartida, cajones Wi-Fi, Bluetooth, salidas y periféricos, controles de radio/brillo y mezcladores M2. El cajón usa la lista BatteryHub del Dock. Clippy y 92 pruebas de app superadas. | Ninguno en el alcance pedido. | Radio, brillo, audio, periféricos y paridad visual. |
| E · Finder | Menús contextuales, etiquetas persistidas, filtros y vistas (`finder_window.rs`). | Ninguno en el alcance pedido para Finder. | Puerta visual y arrastres del Shell. |
| F · Lanzador / Quick Look | Categorías, favoritos UWP, búsqueda web y «Abrir con» en Quick Look y en el resultado de una ruta de archivo local en Lanzador. | Ninguno en el alcance pedido. | Lanzamiento y asociaciones reales; puertas visuales. |
| G/O2 · Ajustes | Buscador, radios/vista previa, secciones con Restablecer, valores Windows en solo lectura y aplicación en caliente del Dock, apariencia, música, barra, isla, widgets y tarea. | Ninguno en el alcance pedido. | Interacción y lectura del estado en escritorio. |
| I · Instalador | Plan seco, guarda de `--datos` y reinicio administrador portado (`setup_plan.rs`, `main.rs`). | Ninguno dentro del alcance seco. | Elevación, instalación y desinstalación reales quedan fuera de esta tanda. |
| K–O/K2 · Cristal | Motor único, captura compartida y perfiles por componente; Dock, MenuBar e Isla en Static por defecto. Diagnóstico de solicitudes, capturas y fallos. | Ninguno de los elementos de K3 indicados arriba. | Captura, fidelidad y puertas numéricas en escritorio. DXGI sigue descartado según K0. |
| J/P y Q2 · Integración | Todas las ventanas propias llaman al tick común. `validar-rust.ps1` cubre 60 ciclos de Lanzador, Centro, Ajustes, Finder, Spotlight, Quick Look y Periféricos, cierre/cesión y ticks de reloj/hover. | Ninguno en el alcance de código. | Ejecutar el lote en escritorio activo; P2 y paquete después de la validación del usuario. |
| Q3 | `test-harness` separado del release; 250 pruebas por variante; release temporal comprobado sin cadenas de prueba y escaneado. | Ninguno en el alcance pedido. | Validación interactiva del usuario; P2 y paquete después. |

### N2 · Widgets de escritorio

- **Ajustes ▸ Widgets**: los tres empiezan apagados. La búsqueda encuentra
  cada opción. Tab y Mayús+Tab recorren los controles de Widgets; Espacio
  activa y las flechas cambian selecciones o valores. «Restablecer widgets»
  recupera las opciones y borra las posiciones y tamaños guardados.
- El host usa ventanas independientes sin activación. Arrastrar mueve el
  widget; el menú contextual cambia tamaño o recupera su posición inicial.
  El ajuste al área de trabajo y la separación usan los DPI del monitor.
  Ocultar por pantalla completa detiene los temporizadores; desactivar
  elimina la ventana.
- El reloj redibuja al cambiar el minuto o el segundo según su opción.
  El calendario calcula la cuadrícula localmente y toma los nombres del
  idioma de la interfaz de Windows y el primer día de la región. La batería
  usa la instantánea del Dock que también informa el indicador del Centro;
  distingue una lectura ausente, antigua o de un periférico desconectado.
- Cada widget tiene tema, esquinas, sombra, opacidad y perfil de cristal.
  Static no captura; Frosted actualiza al mostrar o mover; Live vuelve a
  muestrear hasta una vez por segundo mientras sea visible. El tinte neutro
  mantiene legibles la hora y los estados sobre fondos claros u oscuros;
  el acento distingue la hora y los días de interés.
- **Validación GNU de Windows**: `fmt --check` y Clippy con `-D warnings`
  en ambas variantes. `test --workspace --no-run` produjo 15 ejecutables
  por variante. Luego se ejecutaron en tres lotes de cinco: 33,23/8,13/10,03 s
  sin arnés y 33,28/8,12/9,98 s con arnés, con **242 superadas, 0 fallidas,
  0 ignoradas** en cada variante. Los 14 grupos de documentación por
  variante no contenían casos ejecutables. Cada ruta y SHA-256 de prueba
  se escaneó antes de su primera ejecución; sin detecciones nuevas.
- Las pruebas nuevas cubren configuración, posición en monitores con
  coordenadas negativas y tras desconexión, cadencia y agujas, cambio de
  mes, las lecturas de batería, búsqueda y foco en Ajustes y el dibujo
  fuera de pantalla a 100/125/150 % en ambos temas.
  **NO VERIFICADO**: interacción manual sobre el escritorio, cambios de
  monitor y DPI físicos, cristal sobre un fondo real y periféricos reales.
  Sin mediciones de rendimiento ni paquete.

### W1 · Widgets: fidelidad, hover y batería

- **Referencia**: no hay imágenes ni material visual de los widgets en el
  repositorio ni aportados por el usuario. Se recrean con Rust/Win32 y APIs
  documentadas; no se copia código ni recursos de FamiliarDesktop. La
  fidelidad visual queda **PENDIENTE** y la lista exacta de lo que falta
  está en `docs/RUST-WIDGETS.md`.
- **Calendario**: se añadió hover de celda con `WM_MOUSEMOVE` y
  `WM_MOUSELEAVE`, `TrackMouseEvent(TME_LEAVE)`, `day_at`/`hover_at`/
  `set_hover` y resaltado que respeta hoy y el día seleccionado. No hay
  sondeo ni temporizador nuevo.
- **Batería**: `status` distingue conectado, desconectado, sin lectura,
  lectura antigua, cargando y «Carga no disponible» (solo muestra
  «Cargando» con `Some(true)`). La batería interna del equipo se pinta en
  una línea separada con `system_battery()`; las filas de periféricos
  siguen saliendo de `visible_peripherals`, la misma lista y orden que el
  Dock y el Centro.
- **Validación fuera de pantalla**: 66 renders en
  `%TEMP%\opencode\WIDGET3\capturas` (3 widgets × 2 temas × 3 escalas ×
  estados), con manifiesto de tamaño y píxeles cambiados. Nada se guardó
  fuera de `%TEMP%\opencode`.
- **Pruebas**: 292 superadas, 0 fallidas, con y sin `test-harness`;
  `fmt --check` y Clippy `-D warnings` limpios. 60 ciclos de ventanas con
  los tres widgets: `fallos=0`, 60 verificaciones y peor ciclo de widgets
  187 ms. Un primer intento abortó en Ajustes 28 por un `APPCRASH` en
  `CoreMessaging.dll`; la repetición completa pasó y no se reprodujo.
- **Memoria** (release, `--datos` aislado, mediana 3×60 s): BASE 9,52 MiB
  Private / 32,27 MiB WS; widgets Static 10,63 / 34,49 MiB; widgets Live
  10,79 / 38,64 MiB. Handles 375/373/377; GDI/USER 50/11, 56/16 y 56/17.
  CPU 0,000 % de mediana (máximos de muestra 0,194-0,195 %). Sin
  exclusiones para cumplir un umbral.
- **NO VERIFICADO**: escritorio real, cristal sobre fondo real, cambios
  físicos de monitor/DPI, multi-monitor, Windows 10, periféricos reales y
  batería interna de un portátil. Sin paquete ni cambios en `dist-rust\`
  o `Releases-rust\`.

### D1 · Explorador desde el Dock

- `fce81ad` guarda la ruta del `.lnk` y su AUMID, usa
  `shell:AppsFolder` como respaldo y decide con funciones puras
  (`plan_app_action`, `plan_launch_action`) sobre un backend real o de
  prueba. El foco replica `AttachThreadInput`/`SwitchToThisWindow`.
- El arnés `MACDOCK_TEST_DOCK_EXPLORER_ACTIONS` devolvió `cargado ok=1`,
  `finder_ok=1`, `nativo_lnk_ok=1`, las dos variantes de `UseFinder`,
  minimizar, carpeta anclada, soltar en el Explorador, botón central y
  lupa. **NO VERIFICADO**: clic y foco reales en el escritorio.

### T1 · Barra de tareas

- `e5f2af5` separa la política en un `TaskbarBackend` con implementación
  real y falsa. Cubre ocultar/restaurar con marcador y dos ganchos, volver
  a ocultar tras un `SHOW`, menú Inicio, cambio en caliente, reinicio del
  Explorador con nueva bandeja, segundo monitor y `WM_DISPLAYCHANGE`,
  auto-ocultar cambiado por Windows, pantalla completa y restauración tras
  un cierre con marcador.
- **NO VERIFICADO**: barra de tareas real, tecla Windows física, bandeja
  real y reinicio real del Explorador.

- Partida: `f50bac1`. Las tres detecciones preexistentes del 16/12/2026
  (`Behavior:Win32/DefenseEvasion.A!ml`, UTC−08:00) se registraron antes de
  compilar: 18:54:55 y 18:55:04, `C:\Windows\explorer.exe`, en `dist\MacDock.exe`;
  18:54:16, `C:\Windows\System32\svchost.exe`, en
  `%TEMP%\a0733879-a918-4de1-8131-76aedf743b0c_MacDock-Portable.zip.b0c\MacDock.exe`.
  El usuario autorizó continuar el trabajo Rust al margen de esas detecciones.
- Q1: compilaciones GNU release con manifiesto e icono en
  `%TEMP%\opencode\Q1-20261216-202644\repro`. La primera tanda se
  descartó: al llegar a `9b4a5f7`, Cargo reutilizó `macdock-installer`
  de otra revisión pese a que el árbol exportado sí declaraba
  `admin_restart`. La repetición usa un destino nuevo y `tar -m` para
  invalidar las huellas locales de Cargo al extraer cada revisión.
  Las 19 revisiones compilaron en la segunda tanda, incluida `9b4a5f7`.
  Los SHA-256 de compilación están en `repro\binarios.txt`.
  `repro\escaneados.txt` confirma esos mismos 19 hashes tras el
  escaneo estático de Defender, sin detecciones nuevas.
  Los 39 `src\*.cs` coinciden por SHA-256 con la instantánea inicial.
  El conductor temporal
  `%TEMP%\opencode\Q1-medir.ps1` contrasta el historial de Defender
  con `Q1-defender-inicio.json`. Medición con `tools\medir.ps1`, 36 muestras de
  5 s por corrida, tres corridas por binario y la misma configuración.
  Se conserva `HideTaskbar=1` para comparar el camino de P1; `DesktopMenu`
  y `AppNap` quedan apagados. Cada corrida usa datos temporales nuevos.
  Se registra el SHA-256, la CPU acumulada por ventana y la lista de
  módulos. La política de ejecución de PowerShell frenó la primera
  invocación del conductor antes de escanear o ejecutar MacDock; se
  relanzó con `RemoteSigned` solo para el proceso de prueba.
  La consola de Windows informó escritorio de entrada `Default` y
  sesión desbloqueada (WTS), pero sin ventana en primer plano. El
  lote acepta ese estado solo si WTS lo confirma y el primer plano
  se mantiene igual; es una diferencia frente a P1, que usó OpenCode
  en primer plano.
  Al arrancar el lote real, WTS ya informó sesión bloqueada. El lote
  terminó antes de escanear o ejecutar binarios; no se produjo una
  detección nueva. Se pasó a los cambios de Q2 independientes de la
  medición. Una detección nueva detiene el trabajo.
- Q2: `modal_loop.rs` acorta la espera de las ventanas propias al
  próximo plazo del Dock. El tick procesa hover, reloj, Isla y
  solicitudes de apertura; la ventana actual cede antes de que el
  bucle exterior consuma la solicitud. Los diálogos nativos del Shell,
  OLE y `MessageBox` no pasan por este bucle de espera.
- Q3: Defender escaneó cada ejecutable de pruebas antes de correrlo;
  el historial no mostró detecciones nuevas después de las corridas.
  SHA-256 del release temporal:
  `C2FFBF0A33947A32E518383827F4094F6538B396F6C7C58003C13DFB66962B1A`.
  Cero `MACDOCK_TEST_` y `PERF_TEST` en ASCII y UTF-16LE (ambas
  alineaciones). El release no se ejecutó ni se empaquetó.
  El escaneo estático de ese release también terminó sin detecciones nuevas.
- K3: Clippy y las tres pruebas dirigidas de exclusión/cristal
  superadas tras el cambio de WDA. La prueba real de captura
  sigue NO VERIFICADA; esta comprobación no cierra K3.
- L2: `MusicaLetrasEnLinea` viene apagada, también al cargar un
  `config.ini` antiguo. Ajustes ▸ Reproductor aplica el cambio sin
  cerrar la ventana y permite restablecerlo. El trabajador compartido
  puede leer letras ya guardadas aun con la opción apagada. La
  consulta a LRCLIB lleva título y artista; apagar la opción cancela
  las consultas pendientes y descarta el resultado de una que ya
  hubiera salido.
  Clippy y cinco pruebas dirigidas de configuración, caché y Ajustes
  superadas. Interacción en escritorio y consulta de red NO VERIFICADAS.
- M2: `fmt --check` y Clippy superados con la liberación de la
  cadena de Core Audio. Sin prueba en vivo del popup ni medición de
  retención de COM. El último control de WTS seguía dando sesión
  bloqueada; Defender no registró detecciones nuevas.
- Q2: el script de escritorio solo cubre los dos arneses existentes
  (ciclos de Centro/Lanzador y conmutación/cierre). Hover, reloj y
  60 ciclos por ventana no están medidos; no se declara superada.
- K3/L2/O2: perfiles de vidrio y la opción de letras en línea se
  guardan en `config.ini` de forma aditiva y se pueden restablecer.
  La validación unitaria de esa instantánea se está comprobando.
- Lote de escritorio: `tools\validar-rust.ps1` y
  `tools\rust-validation-guards.ps1`; uso y duración aproximada en
  `docs\RUST-VALIDACION-2.0.md`. La puerta `tools\visual-diff.ps1` ya
  no extrae ni ejecuta el paquete marcado: exige una copia autorizada
  bajo `%TEMP%` y su SHA-256, y usa mensajes al Dock original en vez de
  pulsaciones físicas tras verificar el destino.
- Q1 no bloquea el trabajo restante. La comparación con los 7,67 MiB
  originales, las variables no registradas y los datos de ambos
  pares están en `RUST-MEMORIA.md`.
  Los cambios parciales de Q2, K3, L2 y M2 están en el árbol de trabajo;
  el commit de higiene corresponde a la instantánea probada en Q3.

Actualizado tras cada commit. Leer junto a RUST-DECISIONES.md,
RUST-PARITY.md, RUST-MEMORIA.md y REPORT.md. Espacio libre al inicio
del turno nocturno: 10.404.405.248 B.

| Ola | Estado | Commit | Última medición clave | Siguiente acción |
|---|---|---|---|---|
| Paso 0 | HECHA | `0c0566e` | src/*.cs 39/39 idénticos a mac-os-main | — |
| Ola 0 (runtime) | HECHA | `0c0566e` | smoke OK | — |
| Puerta visual Dock | HECHA | `f4c4760` | reposo/lupa OK | — |
| Ola A (Dock completo) | HECHA | `210cf61`+`63ce88b` | LRU 1 MiB; pila OLE | — |
| Correctivo pre-C (T1) | HECHA | `365670b` | Piso: Dock 12,75 / +Isla 13,31 / tras ciclo 13,21; **puerta completa verde** (pila 0,865 %); 124 tests | Regresión cerrada en T0 |
| T0 v5 (regresión memoria) | HECHA | (este commit) | Bisección: salto en 63ce88b (frame_scratch). Dock 9,75 / BASE 11,04 (3×60 s). Puerta visual NO VERIFICADA en su corrida (sesión bloqueada) | Repetir puerta en T1 con sesión activa |
| Ola B (Isla) | PARCIAL | `0f2f413` | Compacta idéntica; Hoy layout exacto; Isla +0,56 MiB | GSMTC/carátulas/ecualizador/arrastre/mirada/volumen/microinteracciones/mov. reducido → T5 (Ola H) |
| Ola C (MenuBar, parte de T2) | PARCIAL | `1463985` | BASE 13,61 MiB; franja 2,45 % (AA bordes) | Clics Centro/bandeja/Launcher → T4/T7 |
| BatteryHub runtime (T2) | PARCIAL | (este commit) | Popup BH1 en runtime verificado en vivo (Esc cierra, salida 0) | Cajón de dispositivos → T4; datos reales según hardware |
| Post-T0 (banco + palancas + puerta anti-regresión) | HECHA | (este commit) | Banco: p50 5,71/p95 7,07 (sin regresión vs pre-T0); BASE 11,15 MiB; puerta anti-regresión ≤+0,10/tarea | — |
| T1 v5 (puertas pendientes) | PARCIAL | (este commit) | Puerta Dock OK post-T0; BH1 refresco 2 s hecho; MenuBar 2,45 % e Isla expandida numéricos pendientes (ver PUERTAS-PENDIENTES.md) | Cerrar numéricos cuando el fondo esté estático; después T2/K0 |
| T2 = Ola K0 (experimento cristal) | HECHA | (este commit) | Ligera: 16 ms/update, +0,3–1,2 MiB, fidelidad 0,61 %, WDA excluye. GPU: +19,3 MiB dispositivo, fidelidad 0,00 %, WDA excluye. Decisión: ligera por defecto, GPU opcional OFF | Producción del Live en T9/K con captura DIB directa y carga diferida de DLLs |
| T3/T4 = Ola D (Centro) | PARCIAL | (este commit) | Clásico 3,111 % (interior 2,329 %); Cápsulas 70,7 % (cristal trasero real); SSID/radios/brillo 45 % en vivo; BASE 11,42 MiB (frío 12,46) | GSMTC de T5 baja la tarjeta de medios; cristal Live en T9/K; repetir puertas |
| T5 = Ola H (servicios + Isla) | PARCIAL | (este commit) | GSMTC único + fallback audible en Centro e Isla; puerta clásica 3,082 % (medios 5,665 % dependiente del vivo); BASE 12,6 MiB (1×60 s frío) | Ecualizador/letras/compacta de música pendientes; cristal Live en T9/K; AppNap hecho (frenado sin verificar en batería) |
| T6 = Ola E (Finder completo) | PARCIAL | (este commit) | Foco real + ratón/teclado/OLE/drop/Quick Look verificados en vivo (sidebar, F2 en disco, QL con Espacio); arnés exit 0 | Menús contextuales, etiquetas, visores COM QL (T7); puerta numérica pendiente |
| T7 = Ola F (Spotlight/QuickLook/Launcher) | PARCIAL | (este commit) | Spotlight calc/apps/ajustes en vivo; Launcher cuadrícula buscable; QL con visor COM (PDF real); foco con AttachThreadInput | Categorías/anclados UWP del Launcher, buscador web, botón Abrir con; puertas numéricas; verificar fila de archivos Spotlight con scroll |
| T8 = Ola G (Ajustes) | PARCIAL | (este commit) | 13 secciones enlazadas a Config; persistencia medida (Magnification=2.5, ReserveSpace 0→1); energía con confirmación (backend real); buscador con Resultados verificado en vivo | Radios con vista previa, Windows solo lectura, aplicación en caliente completa |
| T9 = Ola I (instalador seco) | PARCIAL | (este commit) | `--install`/`--uninstall` en seco: guarda con --datos exit 1; planes exit 0 sin crear nada | Ejecutable real nunca en pruebas; AdminRestart sin portar |
| T10 = Olas K-O (Live/Music/Volumen/Widgets) | PARCIAL | (este commit) | Cristal ligero en el Lanzador; volumen por app verificado (OpenCode 100%, brave 46%); letras en Isla (sin verificar en vivo) | Cristal del Dock/Isla en vivo, GPU; verificar letras con una pista real |
| T11 = Ola J/P (integración final) | PARCIAL | (este commit docs) | Puerta Dock OK (0,320/0,868/0,448/0,838); 60 ciclos sin fuga; BASE 9,48 MiB tras HeapCompact post-precarga | Cristal Live del Dock; puertas numéricas pendientes (Centro/Cápsulas/MenuBar/Isla); letras en vivo |
| Menú de sistema y de app en MenuBar | HECHA | `74489dc` | Tests 204; menú completo/compacto, app activa y energía con confirmación; exe 1.565.696 B (24C38EB6…2B7B); zip 800.908 B (84F63884…6007) | Tray y cajones del Centro (Wi-Fi/BT/audio/periféricos) |
| Menú compacto e icono del sistema en Dock | HECHA | (este commit) | `MenuSistemaCompacto` en MenuBar; icono «Menú del sistema» del Dock con `BarraMinima=1`; apply_config al cerrar Ajustes; exe 1.566.208 B (7A44DA55…F73C); zip 801.385 B (69BC4098…5D07) | Tray y cajones del Centro (Wi-Fi/BT/audio/periféricos) |
| Barra de tareas (`HideTaskbar`) | HECHA (sin captura) | (este commit) | `taskbar.rs`: auto-ocultar, `taskbar.marker` v3 + legados, WinEvent SHOW/HIDE en cola, `TaskbarCreated`, restauracion al salir; 207 tests; exe 1.579.008 B (0B981599…97E); zip 808.170 B (33C98163…3C19) | Bandeja (`ShowTray`) y cajones del Centro; verificar ocultar/restaurar la barra real en captura |
| Bandeja del sistema (`ShowTray`) | HECHA (sin captura) | (este commit) | `ShowTray` desde `PART_TRAY` de MenuBar: Win+B, barra invisible en capa, flyout por WinEvent SHOW/HIDE o `FindOverflow`, `PositionTray` + reajuste 80 ms, cierre por foco/plazo, restauracion; 209 tests; exe 1.585.664 B (417E7823…0776); zip 811.617 B (C0AB8FF9…4A83) | Clic/Win+B/flyout sin verificar en vivo; cajones del Centro |
| Ola S (Stability) | HECHA | (este commit) | Trabajador único `ui_worker` (catálogo/cristal/iconos del Lanzador y datos/cristal/medios del Centro fuera de la UI, generación por ventana, esqueleto al instante); `footer_stats` sin sleep (delta entre muestras); refresco de medios programado a 300 ms; conmutación Lanzador↔Centro (`other_open`); vigilante de pasos con `Diagnostico=1`. Antes: primera ventana ~370-660/210-266 ms; después 60 ciclos peor 255/229 ms (primera ventana ≲55 ms), mostrar medido 40/12 ms. 215 tests. BASE 3×60 s: 10,49 MiB nuevo vs 11,31 MiB del exe anterior con igual protocolo (sin regresión; techo 7,77 NO reproducido en esta sesión) | Modeless completo (Dock animando con ventana abierta) y resto de modales: PENDIENTE; cajones del Centro; puertas numéricas |
| Ola S — P1/P2 | HECHA | (este commit) | P1: A/B alternado 3×180 s por exe (A 11,25 / B 11,23 MiB de mediana; módulos 61=61, handles 368=368, hilos 6=6, CPU ~1,2 % en ambas): baseline reproducible ≈11,24 MiB, 7,67 no reproducido con este protocolo. P2: plazo de 3 s en Lanzador/Centro → aviso «Sin datos / Catálogo no disponible · Reintentar» + reintento automático/manual, ventana siempre cerrable. 216 tests | Higiene del arnés (P3), modales restantes (P4), Ola K2 |
| Ola S — P3 (arnés tras feature) | HECHA | (este commit) | `test-harness` apagada por defecto: brazos/funciones `MACDOCK_TEST_*` fuera del release (0 cadenas ASCII/UTF-16LE verificado en el paquete); 216 tests con/sin feature; arnés operativo con `--features test-harness` (debug). Defender: `Start-MpScan` OK en sesión limpia + MpCmdRun; protección en tiempo real activa | Modales restantes (P4), Ola K2 |
| Ola S — P4 (modales) | HECHA | (este commit) | Medido con arnés: Ajustes cede en 227 ms por marca; Finder/Spotlight/Periféricos cierran en 293/32/23 ms tras `WM_CLOSE`. Ajustes con conmutación `other_open` como Lanzador/Centro (sin su DPI repetido). Finder/Spotlight/popup siguen modales PENDIENTE: con cualquiera abierto, Dock sin hover, MenuBar sin reloj e Isla sin ticks hasta cerrar | Ola K2 |
| Ola K2 (Live Glass ligero) | PARCIAL | (este commit) | Motor único `glass_engine` (captura 1:1 + bicúbica + desenfoque CPU + vibración/saturación, perfiles Live/Frosted/Static) en el trabajador; Centro y Lanzador con WDA y recaptura a 1 Hz solo si cambió el fondo. Isla/Dock/MenuBar en Static documentado (paridad medida); DXGI no embarcado (K0: +19,3 MiB sin compensar). 218 tests; arnés de cristal ligero exit 0 y ciclos con vidrio OK (mostrar 5-44 ms) | Live en Isla/Dock/MenuBar con sus puertas; reproductor/widgets al nacer (L2/N2) sobre este motor; puertas numéricas de Centro/Lanzador |

Puertas: **Dock OK completa (corrida válida, tol ±3): reposo 0,322 % /
lupa 0,972 % (alerta >0,95 %, registrada) / vista 0,513 % / pila
0,899 %**. La guarda de `visual-diff.ps1` detecta `LockApp`/`LogonUI`
y sale 2. Isla compacta 0,0 % en cápsula.
MenuBar 2,45 % (residuo AA). Centro clásico 3,082 % / Cápsulas 70,7 % (ver PUERTAS-PENDIENTES.md). Lanzador con índice alfabético y cabeceras de grupo (tests; captura en vivo bloqueada por BMP negro) y apertura con un clic (sin verificar en vivo); Quick Look con texto desplazable (tests); Finder con columnas, galería, menú contextual y F2 en columnas, geometría/barra superior, barra de filtros/búsqueda avanzada y menú/arrastre de favoritos de la barra lateral alineados con el juez; Ajustes con radios verticales para elecciones de 2–4 opciones y «Tema de la isla» con tres baldosas de vista previa (Claro/Oscuro/Automático; tests). Ajustes «Windows y energía» con motor `WindowsTuning` (respaldo atómico/rollback, backend falso), backend nativo powrprof/HKCU sin `unsafe` fuera de `macdock-native`, editor numérico/elecciones, Aplicar/Restaurar con confirmación y 12 enlaces de Preferencias (tests; sin captura ni escrituras reales). Tests: 201 reales. Exe: 1.560.064 B (B116F19F…A380). Dedup de `Program.Log` (30 en 60 s, duplicado 5 s) con formato/rotación de `error.log` probados. BatteryHub con refresco periódico de 5 min gated por `SyncBatteryRefresh`, plazo PnP interno de 2 s y propagación a la Isla (tests puros) y debounce de reconexión de 1,5 s ante WM_DEVICECHANGE (test puro); ecualizador real con PeakMeter (IAudioMeterInformation) en el panel Música expandido (tests del trabajador y de las barras; sin música en vivo en pruebas) y pastilla compacta con música (`PresentMedia`: barras, carátula con resplandor, reloj/ojos; tests puros) y letras compactas `PresentLyrics` con karaoke por palabras (tests puros) y trabajadores de volumen/brillo de 50 ms con setter de panel WMI (test puro del coalescer; hardware sin tocar en pruebas); marcador gamma v2 con restauración al arranque/salida/pánico (test puro de marcador); menú de escritorio Mac (`DesktopMenuAt` + ShellMenu invocable) tras gancho de ratón conmutado por `DesktopMenu` (tests puros; sin clic real en pruebas); pila con menú contextual por entrada, Espacio→QuickLook y activación con cierre al desactivar (tests puros; sin clic en vivo); ruta LCD `\\.\LCD` en lectura/escritura de brillo (tests puros de byte; panel sin tocar en pruebas); DDC en todos los monitores físicos del cursor (test puro de escala); reinicio administrador solo-sesión (`AdminRestart`: `--admin` con espera al padre, confirmación y bloqueo por cuenta distinta; tests puros, sin elevar en pruebas); restauración de iconos antiguos de Explorer (`ShellIconRecovery`: CLIXML estricto, solicitud pid+digest y flujo elevado por HKLM; tests puros, sin tocar el registro). Corrección de la puerta del Dock: cursor guionizado cuantizado al píxel físico como el real (`dock_window.rs`); `visual-diff.ps1` detecta bloqueo por `LockApp`/`LogonUI` (código 2). Tests reales: 201. Exe: 1.560.064 B (B116F19F…A380). Puerta del Dock completa OK (0,322/0,972/0,513/0,899 %; alerta lupa >0,95 %). Menús de sistema y de app en MenuBar con `power_ui.rs` sobre `PowerActions` (tests puros de estructura; sin energía real). Tests reales: 204. Exe: 1.566.208 B (7A44DA55…F73C). Menú compacto corregido a `MenuSistemaCompacto` e icono «Menú del sistema» en el Dock con `BarraMinima=1`. Barra de tareas (`HideTaskbar`): `taskbar.rs` con política de auto-ocultar, marcador v3/legados, WinEvent y `TaskbarCreated`, restauración al salir. Bandeja del sistema (`ShowTray`): clic en `PART_TRAY` de MenuBar con Win+B, barra invisible en capa, flyout por WinEvent/`FindOverflow`, `PositionTray` y restauración; tests reales: 209. Exe: 1.585.664 B (417E7823…0776). Siguiente acción: cajones del Centro (Wi-Fi/Bluetooth/audio/periféricos); puertas numéricas pendientes.

Memoria BASE (Dock+MenuBar+Isla compacta, 3×60 s): **10,23 MiB** con
K0 (techo anti-regresión vigente: 11,15 MiB; ver RUST-MEMORIA.md).
GPU en reposo: 0 (sin dispositivo D3D creado). BASE vigente (16/12/2026, exe B01BF360…9ACA): **7,67 MiB** (3×60 s, Dock+MenuBar+Isla compacta) — objetivo ≤10 MiB cumplido; techo anti-regresión vigente 7,77 MiB (ver RUST-MEMORIA.md).

## Cierre final (18/12/2026)

Base de partida: `473ff04`. Auditoría en el apartado «Auditoría de cierre»
de este documento.

### Ítem 1 — Finder: carpetas y archivos que no aparecen

Causa raíz, reproducida sobre el perfil real (`USERPROFILE`: 57 entradas,
10 puntos de unión, 17 con atributo de sistema) y sobre casos creados en
`%TEMP%\opencode`:

1. `load_entries` descartaba en silencio toda entrada cuyo `metadata()`
   fallaba (`continue`). Un archivo o carpeta de OneDrive sin materializar,
   un punto de unión roto o un elemento con error de metadatos desaparecía
   del listado, y la carpeta se mostraba como vacía.
2. `entry.metadata()` no sigue los enlaces: un enlace simbólico a una
   carpeta se clasificaba como archivo (`is_dir = false`).
3. Cualquier error de `read_dir` devolvía una lista vacía indistinguible de
   «Carpeta vacía»; el usuario no veía nunca el error de Windows.

Corrección: `load_entries` devuelve `(entradas, aviso)`; el aviso mapea el
código Win32 a «Acceso denegado», «Unidad no disponible», «Ubicación de red
no disponible», «Ruta no encontrada», «Error al enumerar la carpeta» o
«Listado parcial: …»; el tipo se decide con `DirEntry::file_type`
(`is_symlink_dir`), y las entradas con metadatos ilegibles se listan igual
con tamaño 0. El estado se dibuja en la barra inferior con «· F5 para
reintentar» (sin diálogos modales), y se distingue vacía de error.

Prueba `finder_listing_sees_real_folders_and_reports_errors` (casos reales:
carpeta, archivo, oculto, enlace a carpeta, ruta de más de MAX_PATH, ruta
inexistente, archivo usado como carpeta, carpeta vacía). Falla con el código
anterior en los casos 1–3 y pasa con el actual.

### Ítem 2 — Finder: desplazamiento en todas las vistas

Un solo modelo (`content_scroll` en filas para Iconos y Lista; `scroll` en
cada columna para Columnas) compartido por dibujo, acierto de ratón y
selección:

- Rueda sobre el contenido desplaza la vista (3 filas); en Columnas, la
  columna bajo el puntero.
- Flechas, RePág/AvPág, Inicio/Fin mueven la selección y `ensure_visible`
  la mantiene a la vista (también en Columnas y con DPI escalado).
- `column_layout` recibe la columna activa: la activa siempre queda
  completa a la vista y las primeras columnas reaparecen al navegar a la
  izquierda.
- Barra de posición discreta (4·s de ancho, solo si hay desbordamiento)
  en Iconos/Lista y en cada columna, con pulgar proporcional (mínimo
  24·s), zona de arrastre y color de acento mientras se arrastra.
- Al cambiar de vista, de carpeta o de filtro se vuelve arriba; al
  recargar (F5, renombrar, nueva carpeta) se conserva la posición.

Pruebas: `finder_scroll_thumb_and_drag_share_one_model` (pulgar, arrastre
ida y vuelta, sin pulgar si cabe, geometría Lista/Iconos a 100 y 150 %) y
`finder_view_mapping_layout_and_gallery_width` (columna activa visible).
PENDIENTE: prueba automatizada del bucle de mensajes real (rueda, teclado
y arrastre sobre la ventana creada); el lote de escritorio la valida.

### Ítem 3 — Finder: carga asíncrona

La ventana se crea y se pinta al instante con «Cargando…» (estado vacío y
texto en la barra inferior). `run_finder_window_at` ya no enumera ni
precarga iconos antes de crear la ventana.

- `reload_async(keep_selection)` incrementa la generación, cancela la
  carga anterior (`AtomicBool`), vacía el listado y envía
  `enumerate_batches` al `ui_worker` compartido (un solo hilo, sin hilo
  por archivo).
- El trabajador lee `read_dir` y envía lotes de 128 entradas
  (`ListMsg::Batch`), luego `Done` con el aviso de error parcial.
- `poll_load` drena los lotes sin bloquear: descarta mensajes de
  generación vieja, ordena y filtra el conjunto acumulado una vez por lote
  (no por archivo), restaura la selección por ruta y solo marca `dirty`
  una vez por lote; el bucle usa 40 ms de plazo mientras carga.
- Navegar, atrás/adelante resetean selección y desplazamiento; F5,
  ordenar, renombrar, nueva carpeta, pegar, reciclar, soltar y el vigilante
  conservan la selección por ruta. Renombrar y nueva carpeta dejan el
  elemento creado seleccionado al llegar su lote.
- Columnas sigue enumerando de forma síncrona (PENDIENTE pasar sus
  columnas al mismo trabajador).

Prueba `finder_async_enumeration_batches_and_cancel` (dos lotes exactos,
cancelación previa, carpeta inexistente con aviso).

### Ítem 4 — Finder: iconos y miniaturas bajo demanda

- La vista Iconos ya no precarga los iconos de toda la carpeta al crear la
  ventana. Antes de pintar se piden al `ui_worker` compartido solo las rutas
  visibles (según `content_scroll` y el tamaño de la rejilla); una tarea por
  icono, cancelable con `icon_cancel` al cambiar de carpeta, con generación
  (`icon_gen`) para descartar resultados viejos.
- Por defecto se dibuja el marcador de carpeta/archivo; el icono aparece al
  llegar del trabajador y se guarda en caché FIFO de 256 entradas
  (`ICON_CACHE_MAX`), incluidos los fallos (`None`) para no repetir consultas.
  Al desalojar una entrada se quita también su `BitmapImage` de la UI.
- La vista Galería pide la vista previa en segundo plano: miniatura real
  (`SIIGBF_THUMBNAILONLY`) solo para extensiones de medios/PDF, si no icono
  (`SIIGBF_ICONONLY`), con estado «Cargando vista previa.» y «Vista previa no
  disponible». Antes de este ítem la galería bloqueaba la UI en cada selección.
- `finder_capture` (arnés) conserva su precarga síncrona con `icon_pixels`.

Pruebas: `finder_icon_cache_evicts_oldest_without_duplicates` (tope, repetir
no duplica, FIFO desaloja la más antigua) y
`finder_gallery_only_requests_thumbnails_for_media`.
PENDIENTE: verificación visual con archivos reales y proveedores lentos en
el lote de escritorio.

### Ítem 5 — Finder: hover, foco y barra superior

- Resalte bajo el puntero (`hover_at`, `HoverState`) con `WM_MOUSEMOVE`,
  `WM_MOUSELEAVE` (`TrackMouseEvent(TME_LEAVE)`, sin temporizador) y
  `dirty` solo si cambia el estado.
- Barra lateral: fila hover con el color `tokens::hover` del juez
  (`sideHoverBrush`), sin resaltar encabezados ni filas fuera del área
  visible; se conserva el acento de la carpeta activa.
- Barra superior: semáforos con símbolos al pasar el puntero sobre el
  grupo (equis, guion y dos triángulos, como `TrafficLights.Draw`) y
  apagados cuando la ventana está inactiva (`WM_ACTIVATE`), como el juez.
  Hover en atrás/adelante (solo si están habilitados), orden y selector
  de vista; la caja de búsqueda muestra anillo de foco (`tokens::focus`)
  con ventana activa y cursor visible al final del texto.
- Corregido de paso un aviso de Clippy (`collapsible_if` en
  `enumerate_batches`).

Prueba `finder_hover_rows_and_lights` (rect del grupo de semáforos, fila
encabezado sin hover, fila visible, desplazamiento, barra lateral fuera y
barra de filtros).
PENDIENTE: gestos de primer plano y verificación visual real; arrastrar la
ventana, minimizar y maximizar siguen fuera de esta ventana en capa.

### Ítem 6 — Finder: lista, búsqueda y navegación

Al iniciar la búsqueda recursiva se cancela la enumeración pendiente de
la carpeta para que sus lotes no se mezclen con los resultados. El filtro
rápido convierte la consulta a minúsculas una vez por actualización.
Intro abre la selección si el foco está en la lista; con el foco en la
búsqueda, ejecuta la consulta. Flecha abajo desde la búsqueda transfiere
el foco sin saltar la selección y Escape al limpiar la búsqueda devuelve
la vista al principio de la carpeta.

Clippy sin avisos y 15 pruebas del filtro `finder_` superadas tras
escanear el binario exacto con Defender. El recorrido de teclado en
escritorio queda sin verificar.

### Ítem 7 — Finder: operaciones de archivo

Finder usa `plan_drop` para descartar elementos que ya están en el destino
y evitar soltar una carpeta dentro de sí misma. Sin modificadores, la
comparación usa el prefijo de Windows: dos recursos compartidos distintos
se tratan como destinos distintos. Ctrl y Mayús conservan la prioridad
para copiar y mover.

`drop_plans` superada tras escanear el binario de pruebas con Defender.
La prueba ejercita la planificación; el arrastre y las operaciones del
Shell en escritorio quedan sin verificar.

### Ítem 8 — Lanzador: texto de búsqueda y catálogo

El buscador usa la fuente Inter embebida, igual que las etiquetas del
Lanzador. La ruta anterior buscaba Inter entre las fuentes instaladas y
omitía el dibujo si no la encontraba. Los recientes se resuelven junto
con el catálogo en el trabajador. Una carga lenta conserva su receptor:
antes, superar tres segundos descartaba el resultado y encolaba otra
enumeración detrás de la primera. Un fallo del trabajador mantiene el
reintento manual.

Clippy y 15 pruebas del Lanzador superadas tras el escaneo de Defender.
Primera apertura, escritura real y tiempos de escritorio: no verificados.

### Ítem 9 — Finder: separación del código de imágenes

`finder_window/images.rs` reúne el acceso a iconos y miniaturas del Shell,
los resultados del trabajador y la política de expulsión de la caché.
La ventana conserva la selección, la programación del trabajo y el dibujo.
Las 15 pruebas `finder_` pasan tras el escaneo de Defender.

### Ítem 10 — Widgets: ajuste a las referencias de escritorio

Se conserva la cuadrícula existente. El día actual del calendario usa
coral con texto de contraste 6,35:1 en claro y 6,57:1 en oscuro. En
Baterías el arco de carga se distingue de la pista (5,14:1 en claro y
4,15:1 en oscuro) y el equipo tiene glifo de portátil. El reproductor
incorpora el orificio central del disco. No hay cambios de diseño en el
reloj, que carece de referencia.

Tras el escaneo de Defender: 12 pruebas de widgets y 2 del reproductor
superadas, con renders fuera de pantalla. Fondo real y fidelidad visual
en escritorio: no verificados.

### Ítem 11 — Música: propietario GSMTC y onda WASAPI

El reproductor pide muestras directamente al propietario GSMTC compartido,
sin ocupar el trabajador de interfaz mientras WinRT responde. La gráfica
del reproductor lee muestras PCM con WASAPI loopback del dispositivo de
salida predeterminado; se representa el primer canal en 24 puntos y no se
persisten muestras. Se abre solo durante la reproducción con el visualizador
habilitado y se libera al pausarlo, ocultarlo o cerrarlo. Se conserva la
selección de letras sincronizadas por posición de la sesión.

Superadas la prueba de conversión PCM y las dos del reproductor tras el
escaneo de Defender; Clippy sin avisos. La captura real con tono y sesión
SMTC propios, el cambio de dispositivo y la sincronía de letras en
escritorio siguen sin verificar.

### Ítem 12 — Liquid Glass: tolerancia a fallos de captura

Las superficies que usan `Layer` conservan la última imagen válida si
falla una captura o la creación del bitmap. En modo Vivo, el siguiente
intento espera cinco segundos tras un fallo; al desaparecer el rectángulo
se invalida la imagen y se cancela el plazo. Se conservan los perfiles
Estático y Congelado.

Cinco pruebas del motor superadas tras escanear el binario con Defender.
Exclusión de ventanas y aspecto sobre el escritorio real: sin verificar.

### Ítem 13 — Superficies: reapertura del reproductor

Al ocultar la superficie se descartan la pista, la carátula y los comandos
pendientes. Al mostrarla se presenta un fotograma inicial y se pide una
muestra nueva; así el visualizador y los controles no se reactivan usando
la sesión anterior. Cambiar las opciones adelanta el siguiente dibujo.

Dos pruebas del reproductor superadas tras el escaneo con Defender.
Reapertura, Win+D y cambios de monitor en escritorio: no verificados.

### Ítem 14 — Diagnóstico: fotogramas de Finder

Con Diagnostico activo, Finder registra al cerrar el resumen del anillo
de 512 fotogramas: p50, p95, máximo, conteos sobre 16 y 24 ms, escala y
DPI. La medición incluye el dibujo y la presentación. Con Diagnostico
apagado no se reserva el anillo ni se consulta el reloj por fotograma.
Clippy superado; escritura del resumen en escritorio sin verificar.

### Ítem 15 — Revisión de FFI fuera de `macdock-native`

Finder, Dock y Spotlight usan las funciones de `macdock-native` para
leer y liberar `HDROP`, consultar el estado de teclas del mensaje y
clasificar unidades. El propietario de `HDROP` llama a `DragFinish`
también si la extracción termina prematuramente.

El inventario residual de `git grep` se concentra en
`widgets.rs` (temporizadores y menú Win32), `widgets/calendar.rs` y
`widgets/clock.rs` (fecha, hora y formatos regionales), y `crash_stack.rs`
(manejador de excepciones del arnés). Clippy de aplicación y nativo con
todas las características superado. El soltado real queda sin verificar.

### Ítem 16 — Memoria y CPU

Mediciones nuevas con `tools/medir.ps1`: BASE 11,46 MiB Private, frente a
14,84 y 14,89 MiB en las dos corridas del perfil parcial con Live. El CPU
del parcial supera repetidamente 0,1 %. El perfil COMPLETO sigue sin
verificar. Evidencia, hash y ventanas en `docs/RUST-MEMORIA.md`.

### Ítem 17 — Puerta de calidad y compatibilidad

`tools/validar-rust.ps1 -CasoArnes` permite ejecutar cada caso aislado.
La puerta completa comprueba que el release carece de marcas de prueba
en ASCII y UTF-16LE.

| Entorno o caso | Resultado del cierre |
|---|---|
| Workspace Rust, pruebas unitarias | 302 superadas. Dos pruebas de lectura del pico real se excluyeron por falta de sesión de audio propia. |
| Escritorio de prueba Windows, estabilidad | 60 ciclos por superficie, cero fallos y cero cierres `0xE0464645`. Evidencia: `%TEMP%\opencode\validar-rust-20261218-210100-107\MACDOCK_TEST_STABILITY_CYCLES\intento-1\stability.txt`. La causa histórica sigue abierta. |
| Cesión, ticks, WinTap, Ajustes, Descargas | Los cinco casos individuales salieron con código 0. |
| Temas claro y oscuro, escalas 100/125/150 % | Renders de widgets y reproductor fuera de pantalla. |
| Windows 10, varios monitores, 144 Hz, Bluetooth real | No verificados. |
| Paridad de escritorio con el original | No verificada; no se ejecutó un binario C# de referencia. |

### Ítem 18 — Documentación

La guía de validación describe los casos divisibles y distingue BASE,
PARCIAL y COMPLETO. Los documentos de widgets, paridad, decisiones,
memoria y distribución enlazan la evidencia de esta ronda y conservan
los datos históricos.

### Ítem 19 — Ejecutable para prueba manual

Candidato aislado en
`%TEMP%\opencode\MacDock-prueba-manual-20261218-210906\MacDock.exe`.
El SHA-256 coincide con la salida del compilador, el archivo exacto pasó
Defender y las cadenas de arnés están ausentes en ambas codificaciones.
Binario con recursos sin ejecutar. Instrucciones y hash completo en
`docs/RUST-RELEASE.md`. SHA-256 de los 39 `src/*.cs` idénticos a `473ff04`.
Se retiró `%TEMP%\opencode\CIERRE-target`: 573 526 016 bytes recuperados;
5 077 524 480 bytes libres en C: tras la limpieza.

## Continuación v2 (19/12/2026)

Inicio en `80dfca5`. `git status` ya mostraba una eliminación local de
42 líneas al principio de este documento y `prueba/` y `referencias/`
sin seguimiento. Se conservó esa edición ajena. Los 39 `src/*.cs`
coinciden por SHA-256 con `874ba8e`. El objetivo de 25–35 MB de
`CLAUDE.md` es de C#; para Rust la referencia BASE es ~10 MiB Private.

- **A1 — PENDIENTE.** La revisión encontró dos vías de repintado
  redundante: el hover invalidaba en cada movimiento aunque siguiera
  en el mismo control y toda respuesta de medios invalidaba aunque
  el contenido fuera idéntico. `centro_window.rs` también dibujaba
  directamente en el DC visible. Se preparó un búfer fuera de pantalla,
  una única copia por pintura y una prueba de deduplicación de medios,
  con cambios en ese archivo y `macdock-native/src/capture.rs`.
  `fmt --check` pasó. La guarda detuvo `test --no-run` con
  494 841 856 bytes libres, por debajo de 1,5 GiB. Falta compilar,
  medir pinturas y verificar el parpadeo en ambos estilos, con los
  cajones y Live. El cambio queda sin commit hasta la prueba.
- **A2–A6, B3–B7, B9–B10 — PENDIENTES.** Sin aceptación nueva; se
  requiere espacio para compilar y validar los cambios. B1 y B2
  conservan sus hallazgos previos en `127a3fb` y `80dfca5`; no hay
  mediciones posteriores.
- **B8 — APROBADO (documentación), `c2f2066`.** Se separaron los
  píxeles observados, la escala desconocida y las proporciones de
  la adaptación. La fidelidad en escritorio queda pendiente.
- **B11 — PENDIENTE.** `tools/validar-rust.ps1 -SoloArnes` tiene
  sintaxis verificada y no se ejecutó. Falta compilar y ampliar los
  ciclos de Finder y de Aplicaciones. Véase la matriz en
  `docs/RUST-VALIDACION-2.0.md`.
- **B12 — BLOQUEADO POR ESPACIO.** No se construyó ni copió un
  ejecutable nuevo; `prueba/MacDock.exe` se conservó. No se creó un
  target nuevo. Hace falta recuperar espacio en C: sin borrar
  archivos ajenos. CoreMessaging sigue abierto.

### Reanudación con espacio disponible

Inicio en `c2f2066`, con 52 652 281 856 bytes libres. Se retomaron los
cambios previos sin reemplazar la edición local de este documento.

| Ítem | Commit | Evidencia y estado |
|---|---|---|
| A1 | `5d89c3f` | Dibujo fuera de pantalla y deduplicación de hover/medios. Cuatro pruebas del Centro pasaron. Faltan los conteos en escritorio, cajones y Live: NO VERIFICADA. |
| A2 | `50d9cc7` | La visibilidad del HWND se vuelve a leer al recibir SHOW/HIDE y se reconcilia la política con el cambio de primer plano. 17 pruebas con backend falso, incluida una notificación HIDE retrasada. Barra real: NO VERIFICADA. |
| A3 | `19bddab` | Automático y ocho muestras de la paleta real del anillo. Controles trasladados a Periféricos; búsqueda, teclado y restablecimiento cubiertos. Diez pruebas de Ajustes pasaron. Recorte y contraste reales en ambos temas: PENDIENTE. |
| A4 | `d8c86bc` | El relleno rectangular se sustituyó por relleno de extremos curvos. Píxeles comprobados a 100/125/150 % para cero, relleno menor que el alto y lleno. Hover y pulsación reales: NO VERIFICADA. |
| A5 | `ff34206` | Un trabajador sin respuesta dejaba el cajón consultando indefinidamente. Plazo de 3 s, estado de error y reintento; prueba con respuesta tardía descartada. Falta el acordeón en ambos estilos, iconos reales y validación con sesiones y tono propios: PENDIENTE. |
| A6 | `b08791d` | El selector antes solo mostraba dos vistas. Los cuatro rectángulos comparten dibujo y selección. Pasaron 16 pruebas `finder_`. Perfiles reales y comparación en escritorio: PENDIENTE. |
| B1–B2 | `127a3fb`, `80dfca5` | Hallazgos previos vigentes; sin cifras nuevas comparables de CPU Live o Private BASE. |
| B3 | `dd827ab` | Se recuperan atributos cuando falla `metadata`; tipo desconocido si no se puede probar. La prueba espía impide invocar proveedores para marcadores y reparse. Pendientes el icono de tipo por atributos, la carrera ante cambios de atributos, ACL, OneDrive real y diagnóstico sin nombres. |
| B4 | `83be922` | El margen derecho de Iconos podía seleccionar la primera celda de la fila siguiente; el panel de Galería aceptaba clics de lista. Los límites se prueban con 18 pruebas `finder_`; validación en escritorio pendiente. |
| B5 | `c8a5471` | Columnas enumera en el trabajador, cancela mediante vigencia de la petición y distingue carga y error. Pasaron 19 pruebas `finder_` con 2048 archivos. Faltan lotes de columnas, cotas globales de trabajo y retirar las consultas restantes del hilo de interfaz. |
| B6 | `907b34b` | Arnés de escritorio: `WM_KEYDOWN` produjo la consulta `a`, cambiaron 953 píxeles de la caja; 140 entradas y 18 iconos, 11 ms para escribir. El arnés interceptó el clic antes de lanzar la app. Falta matriz de DPI/temas, pérdida de foco y desglose de tiempos. |
| B7 | `0c2a7fd` | Dos pruebas de pico sustituidas por datos sintéticos; prueba de avance y salto atrás de letras superada. Win+D/Peek y liberación de WASAPI en escritorio siguen pendientes. |
| B8 | `c2f2066` | Documentación de proporciones y escala de captura, sin atribuir fidelidad al render aislado. |
| B9 | — | COMPLETO no medido. Sin sesión SMTC propia, la activación del visualizador puede leer la mezcla real del usuario. No se propone un tope sin mediciones. |
| B10 | `1559044` | Geometría del selector extraída sin cambio de conducta; 19 pruebas `finder_` superadas. |

CoreMessaging `0xE0464645` sigue abierto. Las pruebas de escritorio
pendientes requieren la sesión del usuario y, para audio, una sesión
aislada de MacDock. No se cambiaron resolución, DPI ni monitores.

### Incidente de aislamiento

Un selector por nombre lanzó el binario normal sin `--datos` (PID 11740,
cerrado por el usuario). La creación de la salida sitúa el inicio
aproximado el 19/12/2026 a las 15:15:29 local; no hay hora independiente
corroborada. Solo se consultaron nombres, tamaños y fechas del perfil:
`arranque.log`, 620 bytes, 19/12/2026 15:15:29; `config.ini`, 2288 bytes,
18/12/2026 22:40:05 (anterior). No estaba presente `taskbar.marker`.
No se leyó contenido ni se alteró ningún archivo del perfil en la revisión.

La selección unitaria usa los artefactos de prueba del JSON de Cargo,
con ruta bajo el target, escaneo y verificación de SHA-256. Se rechazaron
sin iniciar procesos una llamada sin `--datos` y un artefacto normal
`MacDock.exe` etiquetado como prueba. `medir.ps1` solo observa un PID
aislado; no inicia la aplicación.

### B12 — Entrega para validación manual

Se actualizó únicamente `prueba/MacDock.exe` en `prueba/`: 1 887 744
bytes, PE x64, Rust GNU 1.100.0, perfil release sin arnés,
manifiesto `asInvoker`/`PerMonitorV2`.
SHA-256 `464E270BB8EC2A61982C0DEE85FA6819321F8C8D771A2CA9596DDDBF6CC788FE`,
idéntico a la salida del target. Ambas rutas se escanearon con Defender.
Sin marcas de prueba en ASCII o UTF-16LE; no se ejecutó la copia.
Los 39 SHA-256 de C# coinciden con la base. Tras retirar el target y
las pruebas temporales propias, C: tenía 49 805 074 432 bytes libres.

B11 conserva la validación de 155 pruebas de aplicación con y sin
arnés, 39 nativas sin arnés, formato y Clippy; el lote de escritorio
ampliado y la suite completa en ambas configuraciones quedan pendientes.
La edición previa de este documento sigue sin incluirse en los commits.


### Continuación 2.0 — A5 (Aplicaciones)

- Tarjeta compartida mixer.rs para Cápsulas (acordeón dentro del Centro, antes del pie, con redimensionado) y popup clásico (volume_popup.rs): paleta neutra CC2, tipografía Inter, píldoras, seis filas con desplazamiento, estado vacío/cargando, foco visible y teclado.
- Iconos reales desde AUMID empaquetado (identificador de instancia Core Audio, path_aumid o ventana del proceso) y, si falta, ruta del ejecutable; respaldo neutro si el shell no devuelve icono. shell_com::ensure_com acepta COM ya inicializado en MTA.
- Pruebas: own_wasapi_tone_and_smtc_session_are_detected crea un tono WASAPI y una sesión SMTC propios; render fuera de pantalla en Cápsulas y Clásico, dos temas y 100/125/150 % DPI; 60 ciclos deterministas con caché acotada. Puerta unitaria: 164 pruebas con arnés en macdock-app, formato y Clippy -D warnings sin avisos.
- Arnés: 60 ciclos de Volumen por aplicación añadidos a MACDOCK_TEST_STABILITY_CYCLES; no ejecutado en escritorio. NO VERIFICADO: aceptación visual real y sesión de escritorio.


### Continuación 2.0 — A3 (Ajustes)

- Auditoría de las 18 secciones: los deslizadores solo cubren campos numéricos (tamaño, magnificación, tiempos, desplazamientos, opacidad y óptica); colores, modos e índices son elecciones. Los controles de Dock y periféricos están en sus secciones; «Color de la batería» usa la paleta de nueve muestras en Periféricos.
- La lista lateral ajusta el paso a la altura disponible para que las 18 secciones quepan a 100/125/150 % DPI y la última sea visible y clicable. Pruebas nuevas: todos los controles escriben y leen Config; render fuera de pantalla de las 18 secciones en dos temas y tres DPI con desplazamiento al final y comprobación de que la primera fila no queda recortada.
- Puerta unitaria: 166 pruebas con arnés en macdock-app; formato y Clippy sin avisos. La ventana real en escritorio sigue sin ejecutarse.

### Histórico: punto de partida de la continuación 2.0

1. A5, cajón de Aplicaciones e iconos reales: hecho (`6488c7b`).
2. A3, auditoría de controles: hecho (`19bddab`, `b96f057`).
3. B1, CPU de Live por superficie: pendiente en ese corte.
4. B2, medición BASE: hecho (`52308bb`).
5. B9, medición COMPLETO: pendiente en ese corte.
6. A6, revisión visual de Finder: pendiente en ese corte.
7. B3, iconos de nube y límites globales: pendiente en ese corte.
8. B6, matriz del Lanzador: pendiente en ese corte.

### B11 · Puerta de calidad

333 pruebas por variante, con y sin arnés, en los 15 paquetes; cero
fallos y una consulta de hardware excluida. Formato y Clippy del
workspace sin avisos. La puerta espera el código de salida de cada
PID: el ejecutable de pruebas de subsistema Windows podía devolver el
control al script antes de terminar. El lote de escritorio queda
pendiente. Comando desde la raíz:

```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -SoloArnes
```

### B12 · Ejecutable de prueba manual

Se sustituyó `prueba\MacDock.exe` por el release de `d7694ec`, escaneado
y verificado sin ejecutar. Archivo, SHA-256, instrucciones y respaldo
en `RUST-RELEASE.md`. B1 conserva la limitación del sondeo GDI y B11
deja pendiente el lote de escritorio; CoreMessaging sigue abierto.

### B1 · Cristal Vivo con sonda adaptativa

Las siete mediciones y los contadores están en `RUST-MEMORIA.md`. Seis
superficies quedaron por debajo de 0,1 % de CPU. El reproductor visible
quedó en 0,15659 %. La primera captura de cada fondo sigue tomando
contenido real; sobre fondo quieto las sondas reutilizan el fotograma
sin repetir captura completa ni desenfoque.

B1 sigue parcial: no se verifica el límite de 250 ms para cambios
sin aviso del sistema, ni la oclusión por varias ventanas. GDI aún
muestrea a baja frecuencia cuando el fondo permanece quieto.

Formato y Clippy del workspace con `-D warnings` aprobados. Pasaron
335 pruebas por variante, con y sin `test-harness`, en 15 paquetes;
se excluyó la consulta de hardware del Centro.

Se reemplazó `prueba\MacDock.exe` por el release GNU x64 sin arnés,
de 1 904 640 bytes, con manifiesto `asInvoker`/`PerMonitorV2`. Defender
escaneó el binario compilado y el archivo de entrega por sus rutas
exactas, sin detecciones. SHA-256 de ambos:
`114699A3EDEFA85A4BCA3E47829BE219AF3A39CF725F88D07F74106FBFA5AD9D`.
No hay cadenas `MACDOCK_TEST_` o `PERF_TEST` en ASCII ni UTF-16LE. La
copia no se ejecutó. Respaldo verificado en
`%TEMP%\opencode\b1-entrega-20261220-163156\previo.bak`. Se eliminó
el target de Cargo; quedaron 49 155 338 240 bytes libres en C:.

## Histórico: continuación del cierre (estado en ese corte)

Inicio: `874ba8ec20faf9556f87d066c14756ff8cb8f9d2`, sin cambios
rastreados; solo `prueba/` y `referencias/` sin seguimiento. C: tenía
5 106 974 720 bytes libres. El objetivo de 25–35 MB de `CLAUDE.md` es
de C#; la referencia de Rust es aproximadamente 10 MiB Private en BASE.

### 1. Live Glass — pendiente en ese corte

La revisión de `glass_engine.rs`, `widgets/appearance.rs`,
`centro_window.rs` y `launcher_window.rs` encontró plazos periódicos que
solicitan captura aunque no cambie el fondo. El trabajador agrupa
rectángulos cercanos, pero el motor compara la imagen en `Layer` después
de la captura y del desenfoque. Es una causa comprobable de trabajo
redundante, no una atribución de CPU por superficie.

El backend GDI usado actualmente no proporciona notificación de daño
del fondo compuesto por región. Las notificaciones de movimiento o
visibilidad no detectan un vídeo u otro dibujo en una ventana inmóvil.
Quitar el sondeo sin sustituirlo congelaría Live; conservarlo incumple
el requisito de cero capturas en reposo. No se degradaron modos ni se
cambió el motor. Falta una fuente de daño compatible y una medición por
superficie. Es una limitación del backend dentro del alcance autorizado;
el perfil histórico no constituye validación posterior al cambio.

### 2. Memoria BASE — pendiente en ese corte

Las configuraciones guardadas de la muestra histórica de 9,49 MiB y
la de 11,46 MiB tienen SHA-256 idéntico. Ambas usan 36 muestras cada
cinco segundos, pero la segunda no acredita el primer plano con la
misma comprobación. No se encontraron en `%TEMP%\opencode` los dos
binarios exactos identificados por los hashes de `RUST-MEMORIA.md`.

La revisión de `launcher_window.rs`, `finder_window.rs`,
`player_window.rs` y `glass_engine.rs` no encontró carga nueva de esos
recursos en el camino BASE: el catálogo y caché se crean al abrir sus
ventanas, el reproductor está deshabilitado y Static no encola captura.
El cambio entre revisiones en `dock_window.rs` afecta al soltado, no al
arranque. No se eliminó ninguna función ni se atribuyó la diferencia a
un commit. Queda por reconstruir el par con la misma configuración,
perfil, espera y control de primer plano; depende de una nueva medición.

## v6: volumen por aplicación desde el Dock

El menú «Volumen…» y la rueda abren el mismo selector junto al icono
ampliado. La ruta completa o el AUMID se cotejan antes de agrupar y se
vuelven a comprobar antes de escribir en Core Audio. La barra superior
conserva su ruta por PID y la lista del Centro conserva todas sus apps.
Si la app del Dock no tiene sesión visible, el selector muestra «Sin
audio». `VolumenAppDock`, `VolumenAppOSD` y `VolumenAppOSDSeg` conservan
sus valores y significado. No hay clave nueva.

`dock_window.rs` y `volume_popup.rs` mantienen una sola ventana de
selector y la reutilizan al cambiar de icono. El Dock permanece visible
mientras está abierta. La cabecera permite arrastrarla; el pulgar se
puede arrastrar fuera de la tarjeta. Se abre sin activar y, después de
clicar dentro, admite Esc, flechas y M. Cierra tras tres segundos sin
uso fuera de ella. Dock lateral: no aplica al runtime Rust actual.

`mixer.rs` reutiliza las filas, tipografía y paleta del Centro Cápsulas;
`glass_engine.rs` comparte su perfil Estático, Esmerilado y Vivo con
exclusión de captura. La tinta neutra del selector mantiene un contraste
calculado de al menos 5,17:1 para su texto secundario sobre los fondos
extremos. El volumen no pide capturas. La transición comparte el
fundido del Centro y respeta `AnimVentanas` y la preferencia de Windows.
`audio_service.rs` entrega los cambios por mensaje y suelta la suscripción
al cerrar; conserva los diez segundos de gracia de Core Audio.

Las 198 pruebas de la aplicación sin arnés pasaron, incluidas ruta,
AUMID, agrupación, desaparición de sesión y dibujos en claro/oscuro a
100/125/150/200 %. El test de SMTC y WASAPI cambió solo el tono propio:
el volumen general leído antes y después fue 100 %, sin silencio.

El arnés `validar-rust-20261221-222758-970` pasó los 60 ciclos por
superficie, con 120 del Centro y cero cierres `0xE0464645`. El selector
mantuvo 487 handles y 49 objetos GDI. Private pasó de 11,48 a 11,65 MiB
en los primeros diez ciclos y se mantuvo en 11,65 MiB hasta el 60. En
cada ciclo probó dos identidades sobre el mismo HWND, sin activar la
ventana. La prueba de recursos usa la tarjeta estática con «Sin audio»;
Core Audio se comprueba por separado con el tono propio.

### Inventario C1

Punto de partida en C: 40 614 510 592 bytes libres. Antes de retirar
los intermedios propios se identificaron estos archivos y carpetas de
rondas anteriores. Se conservan para decisión del usuario:

| Ruta | Bytes |
|---|---:|
| `%USERPROFILE%\.cargo\registry` | 1 263 650 347 |
| `%TEMP%\opencode\diagcap` | 298 564 367 |
| `%TEMP%\opencode\validar-rust-20261219-222753-914` | 150 929 904 |
| `%TEMP%\opencode\validar-rust-20261219-223053-007` | 150 814 316 |
| `%TEMP%\opencode\validar-rust-20261219-223537-987` | 150 412 103 |
| `%TEMP%\opencode\validar-rust-20261221-144450-394` | 150 127 693 |
| `%TEMP%\opencode\validar-rust-20261220-184357-643` | 150 127 374 |
| `%TEMP%\opencode\candidato-20261221-154036-055` | 1 917 955 |
| `%TEMP%\opencode\candidato-20261221-190737-127` | 1 956 806 |
| `Releases\MacDock-Portable.zip` | 678 362 |
| `Releases-rust\MacDock-Portable.zip` | 784 997 |
| `Releases-rust\anteriores\MacDock-Portable-417E7823.zip` | 811 617 |
| `Releases-rust\anteriores\MacDock-Portable-5CB3CA3F.zip` | 782 029 |
| `Releases-rust\anteriores\MacDock-Portable-DD41D5D6.zip` | 831 850 |

Se retiraron solamente intermedios de v6 bajo
`C:\Users\reyes\AppData\Local\Temp\opencode\`:
`macdock-v6-baseline`, `validar-rust-20261221-223158-500`,
`validar-rust-20261221-223245-294` y `validar-rust-20261221-222520-514`.
El primer lote de fuente y pruebas con datos tenía 5 725 229 bytes.
C: pasó de 40 125 800 448 a 40 131 792 896 bytes libres en ese lote.
Se conservan las muestras de medición y el informe de los 60 ciclos.
El único target de Cargo se reutiliza para la puerta final y se elimina
tras verificar el candidato.

### Puerta final D1

La puerta de escritorio usa `tools/validar-rust.ps1`. Los ejecutables de
prueba se escanean por su ruta exacta y se vuelve a cotejar su SHA-256
antes de ejecutarlos. Pasaron `fmt --check` y Clippy con `-D warnings`
en ambas variantes. Las dos suites unitarias pasaron **364 pruebas en
15 paquetes cada una** (`validar-rust-20261221-225914-661` sin arnés y
`validar-rust-20261221-230055-922` con arnés), incluida la lectura de
100 % sin silencio antes y después del ensayo con el tono propio.

El arnés final (`validar-rust-20261221-230227-413`, SHA-256
`B2B4BA4D7DEFB28647618E71ED8CDBD9E91925967B80B77B56A901BEDA0E9167`)
pasó los 60 ciclos, con 120 del Centro, cero fallos y cero cierres
`0xE0464645`. El selector se mantuvo en 481 handles y 49 objetos GDI;
Private pasó de 10,19 a 10,38 MiB en los primeros diez ciclos y se
mantuvo en 10,38 hasta el ciclo 60. Se cotejaron los 39 SHA-256 de
`src\*.cs`: coinciden todos con la referencia previa a v6.

Quedan sin verificar la interacción manual con apps reales, varios
monitores físicos con DPI distintos y la GPU por PID. Las pruebas a
100/125/150/200 % son de geometría y renderizado fuera de pantalla.
El consumo incremental medido está en `RUST-MEMORIA.md`.

### Candidato D2

El candidato se compiló desde `0105c9193e5009208c5d36279bf0a6433e5630db`
con `git archive`, GNU x64 GUI y `test-harness` deshabilitado.

- Ruta: `%TEMP%\opencode\candidato-20261221-231137-642\MacDock.exe`
  (1 968 128 bytes).
- SHA-256: `B940A6938FBFC5846FAE1C109DE298669783F39410F49E83E1CF47E59833AC9D`.
  Registrado en `verificacion.json` junto al binario y fijado en
  `tools\validar-rust.ps1`.
- El PE contiene un único manifiesto `RT_MANIFEST` #1, idéntico a
  `src\MacDock.manifest`, y el icono de `src\dock.ico`. Se comprobó
  `asInvoker`, `PerMonitorV2`, `3.7.0.0` en el manifiesto y la ausencia
  de cadenas del arnés en ASCII y UTF-16LE.
- El primer enlace incluía dos manifiestos con el mismo identificador.
  Se retiró `default-manifest.o` mediante una especificación local de GCC,
  se relincó y se descartó ese primer binario.
- Defender escaneó el candidato final por su ruta exacta sin
  detecciones. No se ejecutó, instaló, empaquetó ni publicó. Esta
  revisión posterior solo fija el hash y documenta la entrega.

Se eliminaron los intermedios propios `macdock-v6-target` (756 030 159 B),
`macdock-v6-fuente-candidato`, `candidato-20261221-230636-284`,
`macdock-v6-candidato.ps1`, `macdock-v6-recursos.py`,
`macdock-v6-unitarias.ps1` y `validar-rust-20261221-225317-559` de
`%TEMP%\opencode`. C: tenía **39 781 523 456 B** libres antes de la
limpieza final y **40 526 282 752 B** después. El SHA-256 del candidato
volvió a coincidir tras la limpieza.
## Ronda v16

Se incorporaron B1–B6; sus límites y resultados están en `RUST-PRUEBAS-FINAL.md`. El candidato de `dd65814` pasó el arranque desde el ZIP portable y BASE en tres ventanas. COMPLETO excedió tanto memoria como CPU en las tres y no se publicó. Los tiempos calientes de B2 superan el objetivo; la campaña interactiva tampoco cerró todas las puertas.
