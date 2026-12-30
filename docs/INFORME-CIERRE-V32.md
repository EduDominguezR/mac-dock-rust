# MacDock Rust v32 · informe de cierre

## A. Veredicto

**v32 publicada localmente** en `dist-rust` y `Releases-rust`.
Pasaron las puertas de publicación: BASE y COMPLETO fijo quedaron
dentro de presupuesto, y con fondo cambiante se conservó la
cadencia sostenida sin aumento de CPU frente a v28. Sigue superado
el límite absoluto del 0,1 % en Vivo cambiante.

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

Medianas del A/B intercalado con los dos EXE exactos:

| Perfil y fondo | Ventanas por EXE | Privada v28 → v32 (MiB) | CPU v28 → v32 |
|---|---:|---:|---:|
| BASE, fijo | 3 | 7,43 → 7,42 | 0,000000 % → 0,000000 % |
| COMPLETO, fijo | 3 | 11,75 → 11,78 | 0,041057 % → 0,054728 % |
| COMPLETO, Vivo cambiante | 5 | 11,93 → 11,29 | 0,414815 % → 0,378760 % |

Vivo cambiante: mediana de **2,290 → 2,399 capturas/s**, con
**1,933 → 2,213 capturas/s** en el peor tramo completo por EXE.
En cuatro de cinco pares subió la tasa; en el quinto fue
2,354 → 2,318 capturas/s. No hubo fallos de captura registrados.
La CPU mediana bajó 0,0361 puntos porcentuales (8,7 % relativo);
los rangos se solapan y no se atribuye un ahorro al cambio.
Las ventanas cambiantes duraron 185,51–185,65 s, con el fondo
propio a 8,96–8,98 cambios/s y CPU del sistema de 3,77–5,49 %.

Se descartaron dos intentos de COMPLETO fijo por cambio de
`GetLastInputInfo` (v28 a las 13:53 y v32 a las 14:00). Se completó
cada celda con un reintento válido. Los intentos descartados no
entran en las medianas.

Comparativo separado de tres ventanas por modo con el mismo
EXE v32, fondo e INI COMPLETO salvo el modo de cristal:

| Modo | CPU mediana | Privada mediana (MiB) | CPU del sistema |
|---|---:|---:|---:|
| Vivo | 0,445391 % | 11,25 | 3,013690 % |
| Esmerilado | 0,028418 % | 11,13 | 2,121528 % |
| Estático | 0,015787 % | 10,64 | 2,250750 % |

Vivo cambiante queda **NO APROBADA** frente al 0,1 % absoluto.
Para fondos animados, Esmerilado y Estático consumieron menos CPU
en este banco. El resultado corresponde al candidato y al fondo
de prueba; no hay una medición equivalente con fondos de terceros.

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

Compilación GNU del árbol `66f6d96`, 2 115 072 B. Comprobados el
PE x64, la versión `3.7.0.0`, los recursos, el manifiesto
`asInvoker` y `PerMonitorV2` y la ausencia de las marcas de arnés
en ASCII y UTF-16LE. Los ZIP de evaluación se extrajeron en
carpetas nuevas; sus tres EXE coinciden con el candidato.

- `fmt` y Clippy aprobados en ambos perfiles de compilación.
  Unitarias: 437 normales y 440 con arnés, 15 crates por suite.
  Finder recorrió 20 000 entradas. Los hooks de teclado, ratón y
  WinEvent pasaron 300 reentradas independientes cada uno.
- Pasaron 60 ciclos y 300 reentradas por cada una de 15 clases,
  Isla (300), Centro (48), TaskbarCreated, ModoJuego, CristalPaneles,
  Lanzador en frío/caliente y las 36 celdas de Lupa.
- Estático conservó los hashes claro y oscuro y el halo frente
  a v28. Pasaron 300 toques Win marcados y 20/20 de Espacio en
  Explorer propio. Instalación y desinstalación: modo seco, salida 0.
- Portable: 899,020 s, 194 aperturas, cero eventos de aplicación.
- El portable final extraído en limpio pasó apertura y cierre de
  Ajustes, Lanzador y Spotlight con `--datos`; salida 0.
- Baterías: tres ventanas por estado; mediana de 3,92 MiB / 0 %
  oculta y 3,83 MiB / 0,048581 % visible. Sin temporizadores propios
  mientras estuvo oculta. Al reaparecer mostró la lectura fresca
  de 68 % y estado de carga en los tres ensayos.
- Mezclador: 10/10 aperturas y cierres con la sesión de tono propio
  identificada, entre 54 y 91 ms. Ambos ensayos dirigidos usaron
  arneses aislados del mismo árbol; el EXE de entrega conserva
  el hash de la campaña.

## F. Defender

Entrada: protección activa, firmas `1.469.10.0`, diez IDs
observados de catorce admitidos.
Escaneo estático por ruta exacta sin detecciones en el EXE
de evaluación ni en los tres EXE extraídos de sus ZIP.
El cotejo de salida de la campaña confirmó protección activa,
las mismas firmas y cero IDs nuevos.
El EXE del ZIP final, extraído para la prueba de arranque,
también pasó el escaneo estático por ruta exacta.

## G. Archivos y hashes

Entrada: los 39 C# coinciden con el juez y los doce archivos
publicados con el inventario anterior. El EXE de v28 tiene SHA-256
`95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5`.
Al terminar la campaña, los 39 C# y los 12 archivos de v28
seguían intactos.

Paquetes publicados:

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `C9358A7D984848779339BEBAF043B7F0D078029FB9D85469FE3B80D2D7B2CEF4` |
| `MacDock-Portable.zip` | `9BF8DE3FA2B912B3ECF15A982D19DFEC4C8802C654A7A6B7B863E828F26ECB38` |
| `MacDock-Instalador.zip` | `7D2E34DBD28BE6D3EA59E5642C2579801995D56CD408D0839EAC47D2EBE38A44` |
| `LEEME.txt` | `B9F8195DA3A12067007590C0814E3255DF57879CEB1A47B27E1281D0DDE8DC1A` |

Doce archivos de v32 verificados (seis en cada directorio,
incluidos manifiesto SHA-256 y notas). El candidato de evaluación
se conserva en `%TEMP%\opencode\v32\candidato-v32`: el EXE es
idéntico; en los ZIP finales se actualizó el LEEME bilingüe.

Respaldo de los diez archivos de v28 sustituidos:
`%TEMP%\opencode\RUST-prev-v28`, manifiesto SHA-256
`9EC7BAEB5D7A0A8D9B0E2F224EF732B8FB3D7B21646F0CAA948916694C6AD60C`.
Las dos copias de `NOTAS-v28.md` siguen en su sitio.

## H. Disco

34 276 712 448 B libres al entrar y 28 206 350 336 B al terminar
la campaña. Tras retirar el target regenerable
`%TEMP%\opencode\macdock-v32-target`, quedaron 30 005 264 384 B
libres. Se conservaron el candidato, la entrega limpia, el
respaldo y las evidencias bajo `%TEMP%\opencode`.
La auditoría final confirmó 39 C#, 12 archivos publicados,
cero IDs nuevos de Defender y ningún MacDock de prueba abierto.

## I. No verificado

**NO VERIFICADA** la causa del incidente histórico de CoreMessaging
`28246`, WER `28247–28248`.

Revisión del controlador a las 16:04: etapas de reposo, modos,
calidad y escritorio terminadas. La sonda de Baterías comenzó a
las 16:02 y estaba escribiendo evidencia nueva. No se encontró
una celda atascada ni se cerraron procesos. El controlador terminó
a las 16:28 con las seis fases en salida 0.

## J. Validación manual

**NO VERIFICADA** la comprobación manual de Win y Espacio físicos,
Windows 10, monitor secundario, DPI real, instalación real,
periféricos reales y Vivo frente a Esmerilado con fondos de terceros.

## K. Siguiente prioridad

Si se reproduce CoreMessaging, conservar el evento y una pila
atribuible. La prueba automática cerró sin aportar esa evidencia.
