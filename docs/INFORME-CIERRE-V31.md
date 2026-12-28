# MacDock Rust v31 · informe de evaluación

## A. Veredicto

**v31 retenida; v28 sigue publicada.** La CPU de Vivo con fondo
cambiante pasó de 0,368432 % a 0,351685 %. La reducción del 4,55 %
no alcanza la alternativa del 30 %, y la CPU queda por encima del
0,1 %. Véase el [registro de trabajo](RUST-PENDIENTES-V31.md).

## B. Código

| Commit | Cambio |
|---|---|
| `07934c0` | Cadencia desde el inicio de cada toma y prioridad para solicitudes urgentes, respetando el límite global. |
| `e7ef18b` | 300 reentradas independientes por cada procedimiento de hook. |
| `c816e49` | Banco de captura GDI en el arnés. El producto conserva la ruta de captura. |
| `66a3fb3` | La primera pintura de Baterías recibe la última copia del hub. |
| `d0489f5` | El mezclador espera a que su ventana esté visible para solicitar la primera toma. |

## C. Mediciones

En 18 ventanas intercaladas sin forzar foco, BASE aprobó con
7,45 MiB privados y 0,000000 % de CPU mediana. COMPLETO fijo aprobó
con 11,28 MiB y 0,032646 %. Vivo cambiante dio 11,98 MiB y la tasa
mediana fue 1,401 capturas/s, con mínimo de 1,354/s por ventana.
La comparación, las mediciones diagnósticas y el banco GDI figuran
en [las pruebas de v31](RUST-PRUEBAS-FINAL.md#ronda-v31). Ninguna
variante GDI justificó sustituir la ruta actual.

## D. Puertas

Pruebas dirigidas aprobadas: reloj simulado de Vivo, tres hooks,
transición de Baterías con datos simulados y diez aperturas del
mezclador con fondo propio. En la fuente exacta pasaron formato,
Clippy con `-D warnings`, 437 pruebas normales y 440 con arnés, en
15 ejecutables por variante. Finder pasó por separado con 20 000
archivos en 13,55 s. Reposo fijo y cadencia sostenida aprobados;
CPU cambiante **NO APROBADA**. Regresión de escritorio en ejecución.

## E. Defender

Entrada: protección en tiempo real activa, firmas `1.469.1.0`,
10 IDs observados frente a 14 permitidos, 0 nuevos. Las rutas
ejecutadas se escanearon por separado y se cotejó SHA-256 antes
del arranque. El candidato y los tres EXE extraídos de sus ZIP
pasaron el escaneo estático de sus rutas exactas.

## F. Archivos y hashes

El EXE intermedio `323208AD3D9C12F258A081722F07BAA843D99FADDB296255974834DDA50B2172`
pertenece a `07934c0`. El EXE publicado de v28 conserva SHA-256
`95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5`.

El candidato de `d0489f5` está en `%TEMP%\opencode\v31\candidato-v31`.
Rust GNU 1.100.0 (`0ef1bc386`), EXE de 2 115 072 B. Las diez entradas
del manifiesto coinciden (SHA-256 del manifiesto
`DC63A7B7D74F376251EDA271F9CA527EBAD1C0D36DA7A815EC6B27D2FF918856`).
PE x64, versión 3.7.0.0, manifiesto PerMonitorV2 y recursos presentes. No se
encontraron los marcadores de arnés en ASCII o UTF-16LE.

| Archivo de evaluación | SHA-256 |
|---|---|
| `MacDock.exe` | `6824493CB77DB0D18A87E6FC165D596801AAA4978E84EABCA270D480E58C0D0A` |
| `MacDock-Portable.zip` | `0EDDCAD397ABDA88EDBFA2A41DCF3E5F4DBFCD28D0035D68DD37E9D599AADF78` |
| `MacDock-Instalador.zip` | `39245625A7005EA2AF42B094BE42A2C5FF7450D0BA36087113E61E2A28CA1228` |
| `LEEME.txt` | `CFCFF2D00A9FE3DC0A2B3DAA87D7BDE7D7308440DC82059AA0E2045FA15B2D19` |

## G. Disco y conservación

Entrada: 34 887 467 008 B libres. Evidencia en `%TEMP%\opencode\v31`.
Se verificó el respaldo de las guías en `%TEMP%\opencode\README-prev`.
Los diez archivos de `RUST-prev-v26` coinciden con su manifiesto
`9959C675CF654846A71D5ED77310561C246976D7D8DDF7D2F20050CCE5B15B62`.

## H. No verificado

CoreMessaging sigue abierto: no hay una pila que explique el evento
`28246` ni los informes WER `28247` y `28248`. El banco del mezclador
no usa una sesión de audio real.

## I. Validación manual

Usar v28 para uso habitual. Para las pruebas físicas, verificar el
paquete correspondiente y seguir la
[lista manual](RUST-VERIFICACION-MANUAL.md#ronda-v31-comprobaciones-reservadas).

## J. Prioridad siguiente

Medir el coste de las sondas y los repintados frente a la captura
completa. Reducir el número de capturas no produjo una reducción
comparable de CPU; la siguiente variante debe mantener el mínimo
de Vivo y cotejar píxeles finales.
