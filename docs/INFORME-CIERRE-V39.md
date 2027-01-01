# v39: guardia de Defender, integración y fondo de Windows

## A. Veredicto

La guardia de validación volvió a admitir la ejecución de pruebas
después de incorporar los tres registros históricos de v32.

## B. Corrección de la guardia

`465de92` amplió la lista de 14 a 17 ID exactos. El estado real dio
13 observados y 0 desconocidos; el ensayo con un ID sintético adicional
se detuvo. Se conservan la comparación, el escaneo y la comprobación
del SHA-256 antes de ejecutar. Las horas y estados de remediación
están en [RUST-DEFENDER](RUST-DEFENDER.md#ronda-v39-lista-histórica-de-17-id).

## C. Regresión en la base

Formato y Clippy con `-D warnings` aprobados. Las suites ejecutaron
15 binarios por variante: 440 unitarias normales y 443 con arnés
aprobadas, 0 fallos y un caso grande de Finder ignorado por variante.
El caso separado de Finder pasó con 20 000 archivos; el proceso de
prueba informó 15,25 s incluida la preparación.
También pasaron 60 ciclos, 300 reentradas en cada una de 15 clases,
48 casos del Centro, `TaskbarCreated` y los dos planes en seco. El
caso Win por mensaje pasó; no equivale a los 300 toques marcados.
El primer conductor dejó cinco casos sin ejecutar por intentar
validar su carpeta antes de crearla. Con el orden corregido pasaron
ModoJuego y los tres perfiles de CristalPaneles. El lote agotó su
plazo durante Isla; al ejecutarla aparte, completó 300/300 en 221,84 s.

El hash estático de la base se conserva en
`%TEMP%\opencode\v39\compilacion-base\escaneo.json`:
`5E8437773DAE0D7BAFD39B3B34DD0E8CCFBFB627A7AF49DBA02A58F0BFF9AE83`.
No se encontró
el binario v28 con el hash registrado en [NOTAS-v28](NOTAS-v28.md).
El ensayo de píxeles estáticos pasó en las unitarias, pero el halo
y el comparativo de reposo contra v28 quedan **NO VERIFICADOS**.

## D. Integración

v36 quedó en `230bb45`. La prueba del inventario detectó 18 secciones donde
el parche esperaba 17. Se cubrió «Sistema» con la insignia y la caché
de «Windows y energía», manteniendo 34 PNG (25 148 bytes). Pasaron
las suites de app (254, 1 ignorada), core (31) y dock (21), el fixture
de primer arranque y el guardado y reapertura de controles de animación.
En escritorio a 125 % pasaron apertura, Genie, cierre, animación fuera
de pantalla y edición de Ajustes; p95 de las tres fases: 2,84, 3,48
y 2,90 ms respectivamente, sin fotogramas de más de 16 ms.

v37 quedó en `5fe5934`. Pasaron VERSIONINFO 3.7.0.0 sin la marca
anterior, `--version`, la comprobación de los 34 PNG, las 29
unitarias del instalador y los planes de instalación y desinstalación
en seco. El directorio de datos permanece en
`%LOCALAPPDATA%\MacDock`. Un `MacDock.lnk` previo que apunta al EXE
de nombre antiguo no se reconoce como enlace propio del nuevo EXE.
El código conserva ese enlace y puede rechazar la actualización si
se solicita inicio automático. La migración desde una instalación
real queda **NO VERIFICADA**.

## E. Fondo y bloqueo

La [auditoría del código](RUST-FONDO-BLOQUEO-V39.md) encontró enlaces a
las páginas de Windows, lecturas y notificaciones, pero no una ruta
Rust que aplique una imagen de escritorio o bloqueo. No hay un estilo
integrado ni un respaldo de imagen que restaurar. La causa del
comportamiento observado en el equipo queda **NO VERIFICADA**.

## F. Regresión combinada

Formato y Clippy con `-D warnings` pasaron en las dos variantes
del árbol combinado. Las pruebas de consola y planes en seco usaron
el EXE combinado, escaneado por ruta exacta antes de cada ejecución.
Los 15 crates pasaron en ambas variantes: 442 unitarias normales
y 445 con arnés, con 0 fallos y 1 caso ignorado por suite. Finder
pasó por separado con 20 000 entradas, 39 ms de búsqueda y 5,81 s
de ejecución incluida la preparación.

Pasaron Centro (48), `TaskbarCreated`, ModoJuego, Isla (300), Win por
mensaje y los planes en seco. Los tres perfiles de CristalPaneles
dieron «muestra incompleta» y el ensayo de 60 ciclos agotó su plazo:
el arnés aún buscaba los títulos anteriores de los paneles. La
corrección usa la clase Win32 y exige que el PID sea del propio arnés.
En `71eea6d` pasaron los tres perfiles de CristalPaneles, los 60
ciclos y las 300 reentradas en cada una de 15 clases. También pasaron
las pruebas de reversión (18 casos) y cesión entre paneles.

| Ensayo con arnés | Resultado |
| --- | --- |
| Win marcado | 300 toques: 150 aperturas y 150 cierres. |
| Lupa | 36/36 celdas válidas (100/125/150/200 % simulados × 3 perfiles × 3 calidades). p95 máximo: Exacta 17,65 ms, Rápida 12,76 ms, Automática 10,92 ms. |
| Lanzador | Un par frío/caliente: primeros resultados en 760/47 ms; todos los iconos en 1 066/47 ms. |

## G. Defender

Las comprobaciones durante la base y hasta la integración de v37
observaron 13 ID, ninguno nuevo y 0 amenazas activas.
Firmas `1.469.58.0` y protección en tiempo real activa en las consultas
registradas. Los resultados de un escaneo estático no constituyen un
diagnóstico de falso positivo ni prueban la ejecución de otro EXE.

## H. Integridad de C# y entregables

Primera compilación combinada GNU x64: `Edrionyx.exe`, 2 146 304 bytes,
SHA-256 `D56C9ED0EC9B20B2125E09E33704D442A7A4E651F7C62391B70655A501624FA4`.
La compilación después del ajuste del arnés mide lo mismo y tiene
SHA-256 `1D9DF0D0678D585C2F4ECD29EC2B2FEFF82F104FA33790B11A8708C5F2533AC3`.
Difieren 18 bytes: fecha y suma de la cabecera PE, y 14 números
de línea de diagnóstico en `.rdata`. `.text` y recursos son idénticos.
PE de subsistema GUI, sin firma Authenticode, con manifiesto
`asInvoker`/`PerMonitorV2`, icono y VERSIONINFO. El EXE no contiene
los marcadores de arnés comprobados.

Los 39 archivos del clon canónico coinciden por SHA-256 con el
inventario v38b y los blobs no difieren de `c18c8f9`. La comparación
con un juez C# independiente está **NO VERIFICADA**: la búsqueda
local sin hidratar archivos solo encontró los dos clones Rust.

## I. Disco

Al inicio: 38 714 576 896 bytes libres en C:.

## J. No verificado

Comparación directa con v28, juez C# independiente, causa del cambio
de imagen observado en Windows, instalación y desinstalación reales.
El DPI físico y los dispositivos reales no forman parte de las
pruebas con ventanas de fixture.

## K. Validación manual

La [guía de verificación](RUST-VERIFICACION-MANUAL.md) documenta las
pruebas de teclado físico, DPI y mantenimiento. Esta ronda solo
autoriza datos de prueba y mantenimiento en seco.

## L. Estado de entrega
