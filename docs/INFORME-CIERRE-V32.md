# MacDock Rust v32 · evaluación

## A. Veredicto

v28 sigue publicada mientras se evalúa el candidato v32.
El criterio de esta ronda admite que Vivo con fondo cambiante
exceda el 0,1 % si no empeora frente a v28 más allá del ruido
y conserva su cadencia. Las demás puertas siguen siendo obligatorias.

## B. Código

La espera global de Vivo vuelve a ser de 250 ms desde el fin
de la captura ordinaria, como en v28. Cada superficie vuelve
a esperar 1 000 ms cuando acumula cambios. El trabajador conserva
la prioridad de solicitudes urgentes y el límite de cuatro
inicios de captura por segundo.
El cambio está en `66f6d96`: la prueba con reloj simulado reprodujo
los 800 ms de la versión anterior. Con la corrección pasaron 18
pruebas dirigidas, incluida la prioridad urgente y su tope global.

Se probó reutilizar el lienzo en un banco de nueve fotogramas de
Reloj, Calendario y Baterías. Los píxeles finales coincidieron en
los nueve casos (delta máximo 0). El tiempo total de pared fue
114,981 ms con lienzo nuevo y 101,556 ms reutilizado. Una pasada
de banco no demuestra una reducción de CPU en Vivo: **sin ganancia
demostrada**. La reutilización no entra en el candidato.

## C. Mediciones v28 y v32

NO VERIFICADA la comparación v32. En rondas anteriores, el
mismo EXE v28 dio 0,454852 % y 0,368432 % con fondo cambiante.
Esa variación entre rondas no es un intervalo de confianza.

## D. Dónde se gasta la CPU de Vivo

En la segunda ventana válida (185,698 s), `macdock-dock-ui` consumió
3 937,500 ms de CPU y `macdock-glass`, 2 109,375 ms. El nombre
interno de `macdock-glass`, registrado por el propio hilo, coincide
con el TID 17880 y la entrada `MacDock.exe+0x1727c0`. Era el
segundo hilo por CPU. El hilo COM arrancó en `combase.dll+0x136250`
y el de GDI+ en `gdiplus.dll+0xe97e0`; ambos dieron 0 ms en
esa ventana. El trabajador `macdock-media` compartía el mismo
punto de entrada genérico de Rust, pero su TID era distinto y
también dio 0 ms.

Contadores de esa pasada, incluidos calentamiento y cierre
(198,546 s; 6 500 ms de CPU total, 4 265,625 ms del hilo del Dock):

| Categoría | Hilo | Llamadas | Pared (ms) | CPU (ms) | % CPU del proceso medido |
|---|---|---:|---:|---:|---:|
| Sonda | Cristal | 983 | 14 591,239 | 390,625 | 6,01 |
| Captura completa | Cristal | 290 | 4 322,796 | 500,000 | 7,69 |
| Recorte | Cristal | 484 | 54,212 | 0,000 | 0,00 |
| Composición | Cristal | 484 | 810,038 | 515,625 | 7,93 |
| Desenfoque, incluido en composición | Cristal | 255 | 85,886 | 218,750 | 3,37 |
| Pintura del Dock | Interfaz | 36 | 299,395 | 250,000 | 3,85 |
| Presentación | Interfaz | 267 | 26,918 | 140,625 | 2,16 |
| Actualización de widgets | Interfaz | 4 991 | 1 227,765 | 1 296,875 | 19,95 |
| Pintura de widgets | Interfaz | 127 | 1 133,577 | 1 046,875 | 16,11 |
| Afinidad de widgets | Interfaz | 558 | 48,715 | 0,000 | 0,00 |
| Despacho de mensajes | Interfaz | 572 | 131,626 | 234,375 | 3,61 |

Las categorías anidadas no se suman. La pintura de widgets
representó el 26,19 % de los ciclos del hilo del Dock y las
llamadas de afinidad el 0,98 %. El reloj de CPU de Windows se
cuantiza: los 0 ms de afinidad no implican coste nulo y, en zonas
cortas, el tiempo de CPU medido puede superar el de pared.
En la ventana de reposo, 15,625 ms quedaron fuera de los dos hilos
principales. En los contadores por zona queda CPU sin atribuir:
las zonas no abarcan toda la ejecución y algunas se solapan.
Evidencia: `%TEMP%\opencode\v32\sin-forzar-foco\atribucion-i2.csv`.

Bancos aislados: 60 lecturas directas de sonda 32×24, media de
pared 16,425 ms en el fondo de franjas. En 120 repintados del Dock
Vivo a 125 % con el fondo ya capturado, pintar dio p50/p95
6,09/7,61 ms y presentar 0,13/0,20 ms. Son bancos de pared,
no estimaciones de CPU. Evidencia:
`captura-124206830` y `repintado-124140848` bajo `%TEMP%\opencode\v32`.

## E. Puertas

Validación del candidato pendiente.

## F. Defender

Entrada: protección activa, firmas `1.469.10.0`, diez IDs
observados de catorce admitidos.

## G. Archivos y hashes

Entrada: los 39 C# coinciden con el juez y los doce archivos
publicados con el inventario anterior. El EXE de v28 tiene SHA-256
`95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5`.

## H. Disco

34 276 712 448 B libres al entrar. Inventarios y muestras bajo
`%TEMP%\opencode\v32`.

## I. No verificado

No se atribuye una causa al incidente histórico de CoreMessaging
`28246`, WER `28247–28248`.

## J. Validación manual

Pendientes Win y Espacio físicos, Windows 10, monitor secundario,
DPI real, instalación real y comparación de Vivo y Esmerilado con
el fondo animado habitual.

## K. Siguiente prioridad

Comprobar que el EXE exacto recupera la cadencia de v28 en el
comparativo intercalado y que supera todas las puertas de entrega.
