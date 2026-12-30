# RUST-MEMORIA — Presupuesto y desglose de memoria (MacDock Rust)

v33: cada capa de animación tiene su imagen y, para Genie, una
fuente DIB propia; se liberan al terminar o cancelarse. La
regresión del presupuesto de memoria y CPU queda registrada en
el [informe v33](INFORME-CIERRE-V33.md#e-puertas).

Las cifras por hilo de v32 y el tiempo de pared de GDI están
separados en [la atribución de CPU](INFORME-CIERRE-V32.md#d-dónde-se-gasta-la-cpu-de-vivo).
Un descenso de capturas completas no se contabiliza como ahorro
de CPU sin un comparativo del proceso.

En v32, el A/B exacto con fondo fijo dio 7,42 MiB de privada y
0 % de CPU en BASE; en COMPLETO, 11,78 MiB y 0,054728 %.
Con fondo cambiante, la mediana de Vivo fue 11,29 MiB y
0,378760 %. Son medianas de ventanas de al menos 180 s.

El [comparativo v31](RUST-PRUEBAS-FINAL.md#ronda-v31) distingue
memoria privada de Working Set, CPU de proceso de CPU del sistema y
el régimen fijo del cambiante. En el candidato exacto, BASE fijo:
7,45 MiB y 0,000000 %; COMPLETO fijo: 11,28 MiB y 0,032646 %;
Vivo cambiante: 11,98 MiB y 0,351685 % de CPU de MacDock.

Evaluación v30 con fondo cambiante: 11,63 MiB de memoria privada y
52,62 MiB de Working Set (v28: 11,51 y 52,96 MiB). Se mide cada
régimen por separado; ver [muestras](RUST-PRUEBAS-FINAL.md#ronda-v30).
Medianas de recursos, v28 → v30: handles 434 → 433, GDI 61 → 61,
USER 24 → 24 e hilos 9 → 9. No hubo una muestra GPU utilizable.

### Fondo fijo v30

Tres ventanas intercaladas por versión y perfil, al menos 180 s
cada una. La CPU de aplicación se normaliza por CPUs lógicas; la
CPU del sistema se mide aparte. `0,000000 %` es la mediana a la
resolución de la medición y no una garantía de actividad nula.

| Perfil y EXE | Private MiB | Working Set MiB | CPU app / sistema | Handles | GDI/USER | Hilos |
|---|---:|---:|---:|---:|---:|---:|
| BASE v28 | 7,63 | 33,38 | 0,000000 % / 2,131871 % | 381 | 49/15 | 7 |
| BASE v30 | 7,68 | 33,44 | 0,000000 % / 2,176773 % | 381 | 49/15 | 7 |
| COMPLETO v28 | 11,77 | 51,74 | 0,045230 % / 5,668672 % | 435 | 61/24 | 9 |
| COMPLETO v30 | 11,26 | 51,36 | 0,034727 % / 4,537196 % | 432 | 61/24 | 9 |

COMPLETO fijo cumple 13,5 MiB y 0,1 %. Los cambios de memoria
privada quedan dentro del margen de ±1,5 MiB. Se observó un
único incremento de tiempo de CPU (15,625 ms) en una ventana
BASE de cada versión. Sin muestra de GPU aprovechable.
Evidencia: `%TEMP%\opencode\v30\ab-Fijo-*.csv` y los resúmenes
`resumen-BASE.json`, `resumen-COMPLETO.json`.

## Ronda v27: repetición intercalada de v23 y v26

Medianas de tres ventanas válidas por combinación. El incremento
de memoria privada de BASE a COMPLETO fue 3,31 MiB en v23 y 3,20 MiB
en v26. No se atribuye el incremento a una función concreta.

| Versión y perfil | Private (MiB) | Working Set (MiB) | Handles | GDI | USER | Hilos |
|---|---:|---:|---:|---:|---:|---:|
| v23 BASE | 8,00 | 34,77 | 394 | 51 | 16 | 7 |
| v23 COMPLETO | 11,31 | 51,34 | 432 | 61 | 24 | 9 |
| v26 BASE | 8,04 | 34,82 | 394 | 51 | 16 | 7 |
| v26 COMPLETO | 11,24 | 51,28 | 434 | 61 | 24 | 9 |

No hubo muestra de GPU dedicada o compartida. Véase el
[protocolo y resultados de CPU](RUST-PRUEBAS-FINAL.md#confirmación-intercalada-de-reposo).

## Ronda v23: reposo intercalado

Doce ventanas válidas de 182,655–182,816 s, tres por celda,
en orden v21 BASE, v23 BASE, v21 COMPLETO, v23 COMPLETO.
Sin descartes ni cambios de foco o entrada durante las ventanas.
Las 132 consultas SMTC no encontraron sesiones. Se utilizó
`tools/medir.ps1` con datos aislados y el puntero aparcado.

| Perfil | v21 Private / CPU | v23 Private / CPU |
|---|---:|---:|
| BASE | 9,88 MiB / 0,002137 % | 9,78 MiB / 0,002139 % |
| COMPLETO | 13,08 MiB / 0,042746 % | 13,30 MiB / 0,037408 % |

COMPLETO cumple 13,5 MiB / 0,1 %. Frente a v21: +0,22 MiB y
−12,49 % relativo de CPU. Frente al candidato v22 de la ronda
anterior: BASE +0,12 MiB y −0,001070 puntos de CPU; COMPLETO
+0,28 MiB y −0,000018 puntos. En BASE la variación frente a v22
supera el 20 % relativo sobre CPU casi nula; la comparación
intercalada con v21 queda dentro del ruido.

Detalle por ventana y hashes en `%TEMP%\opencode\v23\REPOSO-v23.md`,
`comparacion-v23.json` y `presupuestos-v23.json`.

## Ronda v22: reposo frente a v21

Doce ventanas válidas, tres por celda, con `tools/medir.ps1` después
de los arneses y del soak. Orden: v21 BASE, v22 BASE, v21 COMPLETO,
v22 COMPLETO; tres rondas, entre 11:17 y 12:05 UTC−08 del 26/12/2026.
Se excluyeron dos ventanas v22 COMPLETO por pérdida de primer plano a
26,45 y 156,52 s; ambas conservan resultado y motivo en TEMP. Las
ventanas válidas duraron 182,608–182,927 s; se comprobó foco, timestamp
de entrada y puntero aparcado fuera de las zonas activas. Las 143
consultas SMTC no encontraron sesiones; no hubo espera ni control de
audio. Los perfiles son iguales entre versiones y tienen Win y Quick
Look de Explorer desactivados; esto no mide el coste del hook activo.

| Perfil | v21 Private / CPU | v22 Private / CPU |
|---|---:|---:|
| BASE | 9,61 MiB / 0,001069 % | 9,66 MiB / 0,003209 % |
| COMPLETO | 12,93 MiB / 0,039560 % | 13,02 MiB / 0,037426 % |

Private: mediana de las medianas de ventana. CPU: mediana de la
integración de cada ventana, normalizada por procesadores lógicos.
COMPLETO cumple 13,5 MiB / 0,1 % y queda dentro del ruido: +0,09 MiB
y −5,40 % relativo de CPU. BASE cumple el presupuesto aproximado;
la CPU subió 0,002140 puntos: supera el 20 % relativo sobre un valor
casi nulo (unos pocos pasos de contador) y no demuestra una regresión
repetible por encima del umbral absoluto. Módulos: mediana 63 en BASE
y 67 en COMPLETO para ambas versiones.

Mínimo, mediana, máximo y amplitud por ventana, con hashes y rutas:
[RUST-REPOSO-V22](RUST-REPOSO-V22.md). Descartes y datos brutos:
`%TEMP%\opencode\v22\reposo-descartadas-v22.json` y `ventana-*`.

## Ronda v21: comparación intercalada válida

Tres ventanas por celda, 12/12 válidas y cero descartes en el medidor
corregido. Orden `v20 BASE → v18 BASE → v20 COMPLETO → v18 COMPLETO`,
repetido tres veces, el 26/12/2026 entre 01:03 y 01:47 (UTC−08).
Duración por ventana: 182,586–182,732 s, siete muestras cada 26 s.

| Perfil | v18 Private | v20 publicado como v21 | v18 CPU | v21 CPU |
|---|---:|---:|---:|---:|
| BASE | 9,57 MiB | 9,51 MiB | 0,002139 % | 0,002139 % |
| COMPLETO | 12,88 MiB | 12,91 MiB | 0,035295 % | 0,036341 % |

Private es la mediana de las medianas de ventana; CPU, la mediana
de CPU integrada durante cada ventana y normalizada por núcleos.
COMPLETO: +0,03 MiB y +0,001045 puntos de CPU (+2,96 % relativo),
dentro de ±1,5 MiB / ±20 % y de 13,5 MiB / 0,1 %. BASE ronda 10 MiB.
No procede atribución adicional: CPU COMPLETO no supera 0,09 %.
Módulos: 63 BASE y 67 COMPLETO en ambas versiones, sin variación.

Primer plano, timestamp de entrada y aparcado comprobados por muestra.
SMTC previo sin sesiones; configuración aislada guardada por ventana.
Working Set solo informativo. Mínimo/mediana/máximo/amplitud de Private,
Working Set, CPU, handles, GDI, USER, hilos y módulos en
[RUST-REPOSO-V21.md](RUST-REPOSO-V21.md).
Las 29 filas antiguas v18 BASE y las ejecuciones truncadas se excluyen;
no demuestran una regresión del candidato.

## Ronda v20: reposo sin ventana admisible

El EXE publicado de v18 se verificó por SHA-256 y se escaneó la copia
aislada. Las dos precomprobaciones (antes y después del ensayo del
portable, a las 21:00 y 21:34) detectaron `ytm-rs.exe:Playing`, una
sesión SMTC ajena. El rechazo ocurrió antes de lanzar el Dock de
medición. No se movió el puntero ni se controló la reproducción. El
aparcado por rectángulos y `tools\medir.ps1` quedaron preparados, pero
no llegaron a ejecutar una ventana de medida.

| Perfil | v18: Private / CPU | v20: Private / CPU | Ventanas iniciadas / descartadas |
|---|---|---|---|
| BASE | NO VERIFICADA | NO VERIFICADA | 0 / 0 |
| COMPLETO | NO VERIFICADA | NO VERIFICADA | 0 / 0 |

Hubo **dos precomprobaciones rechazadas**, no dos ventanas
descartadas. La sesión de entrada estaba disponible. Las cifras
de las rondas anteriores no se trataron como mediciones actuales.
Evidencia: `%TEMP%\opencode\v20\reposo-intentos.csv` y
`reposo-v18-base*-stderr.txt`.

## Ronda v19: precomprobación de reposo

La sesión estaba activa y el puntero en `(815, 662)`, fuera de la zona
superior central admitida: `(768, 10) ±40 px` en ambos ejes. El guion
adaptado de v18 no movió el puntero ni inició ventanas de medida: **0
ventanas válidas, 0 iniciadas, 2 precomprobaciones rechazadas**. No se
obtuvo una comparación nueva de CPU o Private Bytes para BASE o COMPLETO,
y las cifras históricas de abajo no se usaron como puerta de v19.
Evidencia: `descartadas.csv` en `%TEMP%\opencode\v19\reposo-20261225-150641-126`
y `reposo-20261225-161649-290`.

## Ronda v18: medición válida intercalada (`v15` / `v16` / `v17`)

Protocolo de escritorio quieto: puntero aparcado en `(768, 10)` sobre pantalla `1536×864` (8 procesadores lógicos), `GetLastInputInfo` sin cambios, foco estable, sin sesiones SMTC activas y sin eventos nuevos de Defender. **18/18 ventanas válidas de 181 s, 0 descartadas.** Ejecutables release extraídos de los ZIP portables.

| Versión | Perfil | Private mediana (rango, MiB) | CPU máquina mediana (rango, %) | Hilos | Handles | GDI / USER | Módulos | EXE (B) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| v15 (`a681b45`) | BASE | **9,395** (9,266–9,430) | **0,00211** (0,00105–0,00632) | 6 | 376 | 48 / 10 | 60–61 | 1 980 416 |
| v16 (`dd65814`) | BASE | **9,203** (9,195–9,234) | **0,00105** (0,00105–0,00316) | 6 | 376 | 48 / 10 | 60 | 2 032 640 |
| v17 (`7ee69d9`) | BASE | **9,211** (9,188–9,215) | **0,00211** (0,00000–0,00527) | 6 | 376 | 48 / 10 | 60 | 2 058 240 |
| v15 (`a681b45`) | COMPLETO | **12,148** (12,078–12,758) | **0,07899** (0,07264–0,10111) | 8 | 416 | 58 / 18 | 65 | 1 980 416 |
| v16 (`dd65814`) | COMPLETO | **12,062** (12,027–12,758) | **0,07897** (0,07159–0,08635) | 8 | 416 | 58 / 18 | 65 | 2 032 640 |
| v17 (`7ee69d9`) | COMPLETO | **12,211** (12,035–12,402) | **0,08849** (0,08741–0,09901) | 8 | 416 | 58 / 18 | 65 | 2 058 240 |

**Veredicto:** **NO hubo regresión de `COMPLETO` en v16 ni v17.** Las tres ventanas de v17 `COMPLETO` cumplen `≤ 13,5 MiB` y `≤ 0,1 %` CPU. Se omite la bisección. Evidencia: `%TEMP%\opencode\v18\reposo\resultados.csv`.

## Ronda v16: reposo del v15 corregido

El portable extraído de `a681b45` dio **8,895–9,130 MiB** en
BASE y **12,630–13,190 MiB** en COMPLETO. BASE consumió
0 / 62,5 / 46,875 ms de CPU de proceso en ventanas de más de
180 s; falló el objetivo de 0,000 % en las dos últimas. En la
tercera ventana el primer hilo sumó 46,875 ms. En la segunda los
hilos presentes en ambas muestras sumaron 0 ms: la atribución
de los 62,5 ms queda **NO VERIFICADA**.
En `medir.txt` solo hubo CPU distinta de cero en la muestra 23
de la segunda pasada y en las muestras 30 y 32 de la tercera.
El proceso pasó de diez hilos a dos en las muestras 21, 23 y 23,
respectivamente. Ese cambio coincide con la actividad de la
segunda pasada; en la tercera, la actividad fue posterior. Las
muestras no establecen un intervalo periódico compartido.

[Resultados por pasada](RUST-PRUEBAS-FINAL.md#ronda-v16).

## Ronda v15: bisect de BASE

Las tres revisiones se exportaron con `git archive` y se compilaron
para GNU x64 en perfil release, con los mismos ajustes de optimización.
La primera compilación reutilizó un `target` entre exportaciones y
Cargo enlazó un `macdock-core` obsoleto al compilar `1b61c75`. La
compilación con destino nuevo pasó; solo se midieron EXE completos.

| Revisión | EXE (B) | `.text` | `.data` | `.bss` | `.rdata` |
|---|---:|---:|---:|---:|---:|
| `9bcabb7` | 1 986 560 | `16e550` | `dd0` | `2c0` | `57f28` |
| `24a0324` | 1 986 560 | `16e550` | `dd0` | `2c0` | `57f28` |
| `1b61c75` | 1 961 472 | `168f10` | `de0` | `2c0` | `577a8` |
| `a681b45` (v15) | 1 980 416 | `16ca70` | `e20` | `2c0` | `57c48` |

Las secciones se muestran en bytes, en hexadecimal. Se midió Private
Bytes en primer plano (mediana de tres ventanas de 60 s); las columnas
de regiones son bytes comprometidos al terminar cada medición de BASE,
clasificados por `VirtualQueryEx` sobre el propio PID de prueba.

| Orden | Revisión | Private (MiB) | CPU equipo (%) | Imagen (B) | Mapeada (B) | Región privada (B) |
|---:|---|---:|---:|---:|---:|---:|
| 1 | `9bcabb7` | 8,695 | 0,00094 | 79 208 448 | 38 400 000 | 6 787 072 |
| 2 | `24a0324` | 8,740 | 0,00000 | 79 208 448 | 38 400 000 | 6 787 072 |
| 3 | `1b61c75` | 8,650 | 0,00000 | 79 183 872 | 38 400 000 | 6 696 960 |
| 4 | `9bcabb7` | 8,610 | 0,00000 | 79 208 448 | 38 400 000 | 6 656 000 |
| 5 | `1b61c75` | 8,725 | 0,00000 | 79 183 872 | 38 400 000 | 6 721 536 |
| 6 | v14b original, `725D…44CE` | 8,640 | 0,00099 | 79 183 872 | 38 400 000 | 6 692 864 |

El v14b original también dio **12,39 MiB y 0,05465 %** en COMPLETO
(196,57 s). Antes había dado 12,49–12,62 MiB en BASE con ese mismo
hash y 16,03–16,20 MiB en COMPLETO. No apareció un salto repetible
de 2 MiB entre commits. En la primera corrida alta de v14b BASE
había 93 módulos frente a 62 en la nueva; entre los 31 ausentes
están `appresolver.dll`, `StartTileData.dll` y `Windows.UI.Xaml.dll`.
La correlación no identifica qué activó esos módulos ni cuánto
aportó cada uno a Private. Causa exacta y atribución por heap, pila
y asignación: **NO VERIFICADAS**. Sin una reproducción del salto, no
se atribuye a la lupa ni se cambia el tamaño de las cachés.

Evidencia: `%TEMP%\opencode\v15\bisect-*` (`SHA256.txt`,
`secciones.txt` y `datos-*`) y `datos-v14b-original`.

## Reposo comparado por release, v12

Cinco corridas en primer plano, con el mismo perfil aislado, sin
reproducción y con ocho procesadores lógicos. BASE dio 0,000 % en
las cinco corridas (8,88–9,15 MiB Private).

| Orden | COMPLETO, CPU máquina | CPU un núcleo | Private (MiB) | Ventana (s) |
|---|---:|---:|---:|---:|
| v11 | 0,10675 % | 0,85397 % | 12,62 | 193,95 |
| v9 | 0,07656 % | 0,61244 % | 12,77 | 193,90 |
| v10 | 0,08969 % | 0,71754 % | 13,31 | 193,80 |
| v9 | 0,10183 % | 0,81462 % | 13,18 | 193,73 |
| v11 | 0,09869 % | 0,78956 % | 13,23 | 193,94 |

Informes: `%TEMP%\opencode\v12\interleave3`. La serie no reproduce
0,434–0,463 % de v11. El recolector por hilo no generó archivo en este
lote. Dos corridas anteriores válidas de v11 (`interleave2`,
`threads.csv`) registraron 1390,6/1171,9 ms en el hilo principal y
234,4/281,3 ms en el trabajador más activo; su función exacta está
sin verificar. Esos deltas incluyen el arranque.

La primera variante v12 (`v12a`, aún experimental) registró tres
ventanas válidas de COMPLETO: **0,08847 / 0,08245 / 0,06944 %**
(194,27 / 194,25 / 194,08 s; 13,30 / 13,04 / 13,92 MiB Private).
BASE quedó en 0,000 % y 8,84–9,01 MiB. Los resultados corresponden
al EXE `DA5248EF…2C4A9D` y se conservan en
`%TEMP%\opencode\v12\reposo-v12a-{1,2,3}`. No acreditan un EXE posterior.
Las tres series de medianas por minuto de COMPLETO fueron
13,78 → 13,30 → 13,30; 12,97 → 13,16 → 13,04 y
13,94 → 13,92 → 13,92 MiB. No muestran crecimiento sostenido.

El sondeo corto de 45 s (`quick-compare.txt`) registró
265,6/203,1 ms en el hilo principal de v11 frente a 78,1/78,1 ms
en v12a. El trabajador más activo registró 46,9/15,6 ms frente a
46,9/62,5 ms. Sirve para orientar el diagnóstico, no para aprobar el
límite. En v11 cada llamada a `IslandRuntime::tick` podía repintar
la Isla sin cambios si habían pasado 16 ms; el cristal podía provocar
otro repintado en ese mismo paso. La variante evita ese trabajo al
estar compacta, sin música ni cambios visibles, mostrando los ojos.

### Release v12 extraído del ZIP

En primer plano, sin reproducción. Las tres ventanas de COMPLETO
se tomaron consecutivamente del mismo proceso (PID 18912).
La CPU de la máquina se calcula sobre ocho procesadores lógicos.

| Perfil y ventana | CPU máquina | CPU un núcleo | Private mediana (MiB) | Intervalo Private (MiB) | Duración (s) |
|---|---:|---:|---:|---:|---:|
| BASE 1 | 0,00000 % | 0,00000 % | 9,08 | 8,93–9,20 | 204,39 |
| COMPLETO 1 | 0,06241 % | 0,49926 % | 13,20 | 12,77–13,20 | 194,04 |
| COMPLETO 2 | 0,07043 % | 0,56345 % | 13,20 | 12,91–13,23 | 194,12 |
| COMPLETO 3 | 0,05736 % | 0,45889 % | 12,90 | 12,87–12,91 | 194,08 |

**PASS**: las tres ventanas de COMPLETO cumplen 0,1 %. BASE registró
0,000 % y las medianas de Private de COMPLETO no crecieron. El hilo
principal consumió 703,1 / 921,9 / 734,4 ms y el trabajador más activo
203,1 / 156,3 / 125,0 ms. Ese trabajador nació 254 ms tras el inicio;
la API no devolvió su nombre. Los deltas de v12 se tomaron dentro
de las ventanas y los de v11 citados antes incluyen arranque.
Las muestras de hilos no incluyen los que murieron durante una ventana.
Evidencia: `%TEMP%\opencode\v12\reposo-contiguo-20261223-210737`.

### Referencia de lupa para v12

Ruta de renderizado de v11 con instrumentación, compilada en perfil
release con arnés. Tres pasadas de 120 pasos por celda; p95 en ms:

| Escala | Static | Frosted | Live |
|---:|---|---|---|
| 100 % | 6,98 / 6,65 / 6,41 | 6,50 / 6,31 / 6,90 | 6,47 / 6,67 / 7,44 |
| 125 % | 8,49 / 8,30 / 8,31 | 8,50 / 8,84 / 8,82 | 10,66 / 8,64 / 8,40 |
| 150 % | 10,23 / 10,36 / 10,33 | 10,72 / 10,87 / 10,66 | 13,37 / 10,79 / 10,40 |
| 200 % | 17,47 / 17,45 / 17,65 | 17,63 / 18,21 / 17,68 | 17,74 / 17,77 / 17,79 |

En cada pasada al 200 %: 880 aciertos y 320 fallos (73,3 % de
aciertos), 23 873 088 B de bitmaps reescalados y 3 143 360 B en caché
al final del barrido. Se copiaron 116 246 784 B al DIB en 120 llamadas.
La copia de banda dio 0,07–0,09 ms de p95; el reescalado de iconos,
5,28–5,41 ms. No hubo solicitudes, capturas ni desenfoques durante
la lupa; Frosted y Live capturaron antes y al salir.

Pruebas individuales a 200 %, p95 de las tres pasadas (ms):

| Variante | Static | Frosted | Live |
|---|---|---|---|
| Unir recortes de tapas | 17,45 / 18,52 / 18,27 | 18,14 / 17,84 / 19,41 | 18,13 / 22,54 / 17,68 |
| Caché de iconos de 8 MiB | 16,92 / 16,90 / 17,07 | 17,14 / 18,66 / 17,38 | 17,14 / 17,28 / 17,05 |

La caché de 8 MiB terminó con 8 112 384 B. Dio el 91,8 % de
aciertos, 7 743 744 B de nuevos bitmaps y p95 de reescalado entre
4,37 y 4,72 ms. Ninguno de estos dos cambios se conserva.

El dibujo directo durante el movimiento dio p95 de **12,64–14,40 ms**
con interpolación bilineal y **9,89–10,75 ms** con bicúbica de alta
calidad, siempre al 200 %. En un fotograma por pasada (591 360 píxeles)
la variante bilineal cambió 47 064–47 216 píxeles con delta máximo de
255 por canal; la bicúbica, 46 716–46 897 con delta máximo de 163.
En la bicúbica, 5487–6922 píxeles superaron un delta de 32; la
repetición del render de referencia dio cero diferencias. Estos
ensayos no extrapolan el delta máximo a todo el barrido.

### Lupa v12 con alfa normalizado

**PASS** para 16,7 ms: las 36 pasadas de la matriz (120 pasos por
pasada, tres por escala y perfil) quedaron por debajo de ese límite.
**FAIL** para 6,9 ms como objetivo repetible de toda la matriz.
Los p95 totales, en ms, fueron:

| Escala | Static | Frosted | Live |
|---:|---|---|---|
| 100 % | 6,33 / 6,58 / 6,14 | 6,77 / 6,55 / 7,59 | 7,47 / 6,45 / 7,38 |
| 125 % | 8,28 / 8,11 / 8,77 | 8,47 / 8,35 / 8,37 | 8,08 / 8,54 / 8,62 |
| 150 % | 10,28 / 10,32 / 10,58 | 10,30 / 11,56 / 11,04 | 10,72 / 10,56 / 10,50 |
| 200 % | 10,34 / 10,59 / 10,93 | 10,68 / 11,40 / 11,34 | 11,06 / 10,82 / 10,86 |

Medianas de las tres pasadas al 200 %. Cada valor es `p50/p95` en
ms, de la referencia instrumentada a la variante v12. Los p95 de
subfases no se suman.

| Fase | Static | Frosted | Live |
|---|---|---|---|
| Total | 15,10/17,47 → 9,51/10,59 | 15,16/17,68 → 9,67/11,34 | 15,20/17,77 → 9,59/10,86 |
| Pintura | 14,64/17,00 → 9,12/10,18 | 14,72/17,34 → 9,29/10,97 | 14,79/17,34 → 9,22/10,50 |
| Limpieza y geometría | 0,19/0,27 → 0,19/0,26 | 0,19/0,30 → 0,19/0,30 | 0,19/0,29 → 0,19/0,24 |
| Banda y tapas | 2,30/2,52 → 2,31/2,93 | 2,30/2,51 → 2,31/3,03 | 2,31/2,55 → 2,31/2,68 |
| Preparar bitmap de tapas | 0,00/0,00 → 0,00/0,00 | 0,00/0,00 → 0,00/0,00 | 0,00/0,00 → 0,00/0,00 |
| Copia al DIB | 0,05/0,07 → 0,05/0,07 | 0,05/0,08 → 0,04/0,07 | 0,04/0,08 → 0,04/0,08 |
| Cristal | — | 0,07/0,09 → 0,07/0,09 | 0,07/0,09 → 0,07/0,09 |
| Iconos e indicadores | 11,33/13,67 → 5,05/5,61 | 11,30/13,62 → 5,07/5,71 | 11,34/13,68 → 5,07/5,65 |
| Reescalado previo de iconos | 3,24/5,29 → 0,00/0,00 | 3,25/5,29 → 0,00/0,00 | 3,28/5,34 → 0,00/0,00 |
| Normalización de alfa | — → 0,63/0,65 | — → 0,63/0,65 | — → 0,63/0,66 |
| Presentación | 0,35/0,43 → 0,34/0,39 | 0,35/0,42 → 0,34/0,41 | 0,35/0,41 → 0,35/0,41 |

Cada pasada al 200 % dibujó 1200 iconos directamente: cero consultas
a la caché de escalas y cero bitmaps reescalados. Quedaron 368 640 B
de caché del calentamiento; las 120 copias de banda siguen sumando
116 246 784 B. El contador de copias no incluye los píxeles de origen
del icono copiados al crear su bitmap GDI+. El barrido no hizo capturas
ni desenfoques. En
Frosted y Live hubo dos fotogramas de más de 24 ms por pasada al
200 %; el máximo de la matriz fue 32,12 ms.

En los nueve fotogramas de movimiento comparados, de 591 360 píxeles,
cambiaron 47 463–47 644; 5946–7381 superaron un delta de 32 y el
máximo fue 161 por canal. Pasaron los nueve controles de reposo con
cero píxeles distintos frente a la ruta de v11 y cero píxeles
nuevos con RGB superior a alfa durante el movimiento. Los archivos
por pasada están en `%TEMP%\opencode\v12\lupa-final-20261223-203658`;
la referencia, en `lupa-referencia-20261223-201703`.

## Diagnóstico inicial de lupa v10

120 fotogramas por celda, con arnés instrumentado y escalas
simuladas. p95 total en ms:

| Escala | Static | Frosted | Live |
|---:|---:|---:|---:|
| 100 % | 7,37 | 13,11 | 13,69 |
| 125 % | 9,54 | 17,96 | 16,51 |
| 150 % | 10,65 | 28,41 | 24,07 |
| 200 % | 17,96 | 41,08 | 37,92 |

Desglose p95 al 200 %. Las subfases están incluidas en la fase
superior; los percentiles se calculan por separado y no se suman.

| Fase (ms) | Static | Frosted | Live |
|---|---:|---:|---:|
| Limpieza y geometría | 0,27 | 0,44 | 0,32 |
| Banda y tapas | 3,74 | 3,95 | 4,06 |
| ↳ Preparar bitmap de tapas | 0,47 | 0,44 | 0,47 |
| ↳ Copia al DIB | 0,11 | 0,15 | 0,15 |
| Cristal GDI+ (escala, recorte y tinte) | — | 22,00 | 19,29 |
| Iconos e indicadores | 12,88 | 14,00 | 13,85 |
| ↳ Reconstruir escalas de iconos | 4,84 | 5,14 | 5,14 |
| Presentación (`UpdateLayeredWindow`) | 0,40 | 0,47 | 0,45 |

La columna premultiplicada pertenece a la banda, común a los tres
modos. Los tintes neutros de Cápsulas no se ejecutan en este banco
del Dock. Estas mediciones identifican dónde se gasta el tiempo en
v10; no aíslan por sí solas una diferencia causal entre v8 y v9.
Ninguna celda alcanzó 6,9 ms. Evidencia:
`%TEMP%\opencode\validar-rust-20261223-101014-678\*\hover-cristal.txt`.

### Lupa con la franja congelada

La banda Frosted/Live se compone una vez al tamaño de la captura. En
la lupa se copian solo las filas redondeadas de la banda, con un
búfer reutilizado. Static conserva el camino anterior. La columna
PArgb deja de clonarse, se reutiliza el bitmap de tapas y el dibujo
ya no clona los píxeles de cada icono.
La copia parcial corresponde a la banda de cristal. El Dock
continúa limpiando y presentando la superficie completa, y puede
crear bitmaps al encontrar tamaños de icono aún no cacheados.

| Escala | Static p95 (ms) | Frosted p95 (ms) | Live p95 (ms) |
|---:|---:|---:|---:|
| 100 % | 6,88 | 6,09 | 6,37 |
| 125 % | 8,43 | 10,09 | 8,54 |
| 150 % | 11,91 | 10,44 | 13,78 |
| 200 % | 17,59 | 17,87 | 18,00 |

| Fase a 200 % (p95, ms) | Static | Frosted | Live |
|---|---:|---:|---:|
| Limpieza y geometría | 0,26 | 0,27 | 0,31 |
| Banda y tapas | 3,24 | 3,31 | 3,47 |
| ↳ Copia al DIB | 0,09 | 0,09 | 0,10 |
| Cristal (composición y copia) | — | 0,12 | 0,11 |
| Iconos e indicadores | 12,88 | 13,01 | 13,03 |
| ↳ Reconstruir escalas de iconos | 4,84 | 4,89 | 4,91 |
| Presentación | 0,41 | 0,43 | 0,44 |

El objetivo de 16,7 ms se cumple en esta corrida hasta el 150 %. A
200 % los iconos dominan lo medido y los tres modos superan la meta.
Las tres variantes quedan por debajo de 6,9 ms solo en la corrida
del 100 %; no se acredita un resultado repetible a 144 Hz.
No hubo captura ni desenfoque durante el paso de lupa.
Evidencia: `%TEMP%\opencode\validar-rust-20261223-103108-897`.

## Estado actual

| Área | Última medición válida o estado |
|---|---|
| BASE | **10,34 MiB Private**, 32,60 MiB WS, 0,01295 % de CPU en 181,01 s, GDI/USER 50/11, 376 handles y 7 hilos (`f76b3be`); GPU sin dato. Meta ≤10 MiB **NO VERIFICADA**. No se demostró ahorro del barrido PnP inicial ni del anillo de 4096 B con diagnóstico apagado. |
| COMPLETO, sin reproducción | **12,82 MiB**, 0,22418 % de CPU en la repetición; primera corrida 1,96054 %. Presupuesto provisional: **23 MiB**, incluido Lanzador abierto. |
| Incrementos en COMPLETO | Periféricos +0,05 MiB; reproductor +0,60; tres widgets +1,21; Vivo frente a Estático +0,27; Isla y medios +0,49; Cápsulas cerrado/abierto +3,22/+3,70; Clásico cerrado/abierto +3,19/+3,73; Lanzador +7,80. Son diferencias de perfiles; no hay muestras de GPU por PID. |
| Apertura y retorno (Private, MiB) | Antes / abierta / 10 s / 60 s: Cápsulas 11,09/13,79/11,40/11,09; Clásico 11,50/12,45/11,61/11,50; Lanzador 13,96/17,88/14,50/14,04; Finder 12,37/18,88/12,23/12,37 (2053 archivos); Ajustes 9,70/12,86/9,70/9,72. Máximo 19,34 MiB en Finder en este perfil; en COMPLETO el Lanzador llegó a 20,72 MiB. |
| Valores de inicio por decidir | Vivo o Estático por superficie persistente, tres widgets, reproductor flotante y visualizador, medios de Isla, letras en línea y mezclador bajo demanda. |
| Reproductor visible | CPU 0,16836 → **0,07441 %** al repintar solo cuando cambia la pista; quedan ~96 consultas GSMTC por 180 s, inherentes a detectarla en 2 s. |
| Pendientes | B1 sigue con sondeo GDI adaptativo y sin garantía de 250 ms para cambios sin aviso. `CoreMessaging.dll (0xE0464645)` sigue **ABIERTO**: también falló sin el guardia STA (retirado en `bcdeb34`). La ventana oculta de `0bcefd5` solo mitiga el fallo del arnés; no demuestra que la aplicación esté libre del fallo. |
| Puerta de calidad | Formato, Clippy y 17 corridas de pruebas unitarias aprobados en la revisión v3. Tras `21beeba`, 179 pruebas de la aplicación aprobadas en cada variante. El lote de 60 ciclos aprobado en `0bcefd5` es histórico; el lote de escritorio de v3 queda pendiente. |
| Binario de prueba | La entrega v3 es histórica. Tras la alerta sobre `prueba\MacDock.exe`, no se reconstruye ni se usa ese archivo. Véase `RUST-DETECCION-DEFENDER.md`. |
| COMPLETO v5 | **NO VERIFICADO**: el arnés escaneado no quedó en primer plano; no se inició la medición. Se conserva la medición pos-B1 en la tabla, sin atribuirla a v5. |
| v6 | Mediciones con primer plano y arnés aislado en el [protocolo v6](#protocolo-v6-selector-cerrado-y-abierto). |
| Validación del usuario | Escritorio habitual con sus monitores y tema, fondo Vivo con cambios reales, hardware, reproducción, marcador real de OneDrive y validación visual antes de publicar. |

Las secciones siguientes conservan el historial de cada ronda; el estado vigente es la tabla anterior.

## Protocolo v6: selector cerrado y abierto

Desde un escritorio desbloqueado y sin MacDock en ejecución, ejecutar
cada caso por separado. El script compila y escanea el arnés GNU; no
necesita el candidato release.

```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -CasoArnes MedirBase
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -CasoArnes MedirCompleto
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -CasoArnes MedirSelector
```

Dejar el Dock del arnés en primer plano. Para darle foco se puede clicar
en él: este modo del arnés no abre aplicaciones con ese clic. El selector
se abre sobre MacDock sin cambiar el volumen y permanece visible durante
`MedirSelector`. La prueba cancela la muestra si cambia el HWND en
primer plano, comienza la reproducción GSMTC o se cierra el selector en
ese perfil. `memoria.json` conserva el SHA-256, la mediana de tres
ventanas de 60 s de Private y la CPU agregada en dos escalas: un núcleo
y todo el equipo. `medir.txt` registra Working Set y GPU por PID cuando
el contador GPU está disponible.

Primer COMPLETO v6 con el selector cerrado (`validar-rust-20261221-223446-739`):
13,03 / 12,93 / 12,89 MiB Private; mediana **12,93 MiB**, Working Set
54,95 MiB y CPU **0,09608 % del equipo** (0,76863 % de un núcleo), en
205,32 s. GPU: 0 de 36 muestras disponibles. SHA-256 del arnés:
`00645815576F2EBFFE887F85A90621875FDCE85EEBEF4E744E0A3DFB675D677A`.
La primera corrida BASE de `69a95ff` terminó antes del muestreo:
Windows no mantuvo su HWND en primer plano durante la estabilización.
El segundo intento, con la activación confinada al arnés de `69a95ff`,
dio **10,86 MiB** Private (10,96 / 10,86 / 8,98 MiB), 36,29 MiB de
Working Set y 0,00000 % de CPU en 194,84 s
(`validar-rust-20261221-223929-578`). SHA-256:
`B10FA5A0D77FBBE7E8150B5B41CE8C65C59A5E264E1E442DB19579DAC5FB8265`.

Con esa misma compilación de `69a95ff`, COMPLETO dio 13,13 MiB Private
(13,13 / 13,135 / 13,10 MiB) y **0,09408 % del equipo** (0,75268 % de
un núcleo) en 195,14 s, `validar-rust-20261221-224354-356`. El cambio
observado con el selector v6 cerrado fue −0,20 MiB y +0,00200 puntos
porcentuales, dentro del ruido. El selector, su superficie y el
consumidor de audio se crean bajo demanda.

B2 conserva los valores de inicio: ambas muestras COMPLETO ya quedan
por debajo del 0,1 % del equipo. BASE quedó 0,86 MiB por encima de
10 MiB en la mediana y se asentó por debajo en la última ventana;
esa diferencia entra en el margen de 1–1,5 MiB. No se atribuye un
ahorro a ninguna optimización sin una diferencia medible. Valores
por decidir: cristal Vivo por superficie persistente, widgets al
inicio, reproductor flotante y visualizador, medios de Isla y letras.

| Perfil v6 | Private por ventana (MiB) | Mediana Private | CPU equipo | CPU un núcleo | Duración |
|---|---|---:|---:|---:|---:|
| BASE | 9,37 / 9,27 / 9,11 | 9,27 MiB | 0,00000 % | 0,00000 % | 194,95 s |
| COMPLETO, selector cerrado | 13,03 / 12,93 / 12,89 | 12,93 MiB | 0,09608 % | 0,76863 % | 205,32 s |
| COMPLETO, selector abierto | 14,19 / 14,71 / 14,65 | 14,65 MiB | 0,56564 % | 4,52516 % | 202,69 s |

La repetición de BASE (`validar-rust-20261221-225453-405`) pasó tras
una primera corrida v6 invalidada por pérdida de primer plano.
El selector abierto usó el perfil Vivo de COMPLETO, con MacDock
seleccionado y sin reproducir. Resultado en `validar-rust-20261221-224813-960`:
+1,72 MiB Private y +0,46956 puntos porcentuales del equipo frente al
selector cerrado. Es una diferencia entre perfiles completos, sin
atribución a una función. Working Set mediano: 35,41 MiB en BASE,
54,95 MiB cerrado y 58,39 MiB abierto. Sin muestras GPU por PID.

SHA-256: arnés BASE
`B2B4BA4D7DEFB28647618E71ED8CDBD9E91925967B80B77B56A901BEDA0E9167`;
arnés SELECTOR
`C92B97AB653A8C1AF2378B43CC5A9D9F308033EA9EB99CBFB245402B9E5108C6`.
Las diferencias de código entre estos arneses no cambian el perfil de
reposo cerrado: corrigen el selector en uso y el control de primer plano
del arnés. No se conservó una optimización adicional en B2.

## Evidencia B9 · COMPLETO después de B1

Arnés GNU x64 de `49f2840`, Rust 1.100.0, dev sin símbolos ni
incremental. SHA-256
`111B549412266CE0CC9393EA710A3996568D8FAAE2EE239149C2D3A15946E95A`.
Se reutilizó el `config.ini` de cada perfil histórico: Vivo en las
superficies configuradas, visualizador habilitado sin reproducción,
tres widgets y periféricos, con las excepciones de la tabla. Defender
escaneó el ejecutable exacto antes de cada apertura. Un PID y datos
aislados, 10 s de estabilización, 36 muestras cada 5 s en tres ventanas;
la CPU acumulada abarca al menos 180 s. No hubo muestras del contador
GPU de ese PID.

| Perfil | s | Private por 60 s → mediana (MiB) | Private mín–máx | WS mediano (MiB) | CPU antes → ahora |
|---|---:|---|---|---:|---:|
| Persistente | 182,09 | 12,67 / 12,82 / 12,89 → **12,82** | 12,41–12,89 | 46,70 | 0,99797 → **0,22418 %** |
| Sin integración de periféricos | 189,55 | 12,48 / 12,77 / 12,80 → 12,77 | 12,26–12,84 | 46,63 | 0,88175 → 0,19990 % |
| Sin reproductor | 181,68 | 12,18 / 12,22 / 12,23 → 12,22 | 11,48–12,28 | 44,99 | 0,53755 → 0,09353 % |
| Sin widgets | 181,80 | 11,62 / 11,55 / 11,61 → 11,61 | 10,88–11,95 | 43,13 | 0,64307 → 0,17082 % |
| Cristales estáticos | 181,83 | 12,55 / 12,52 / 12,55 → 12,55 | 12,12–12,66 | 45,55 | 0,18049 → 0,09668 % |
| Sin Isla | 181,73 | 12,05 / 12,35 / 12,33 → 12,33 | 11,60–12,46 | 45,32 | 0,74097 → 0,12467 % |
| Cápsulas, mezclador cerrado | 181,80 | 16,00 / 16,07 / 16,04 → 16,04 | 15,85–16,23 | 55,14 | 1,91323 → 0,27503 % |
| Cápsulas, mezclador abierto | 181,82 | 16,57 / 16,52 / 16,50 → 16,52 | 16,25–16,61 | 56,96 | 1,91063 → 0,31688 % |
| Clásico, mezclador cerrado | 189,52 | 15,93 / 16,04 / 16,01 → 16,01 | 15,91–16,04 | 55,72 | 1,17142 → 0,28959 % |
| Clásico, mezclador abierto | 181,81 | 16,58 / 16,55 / 16,54 → 16,55 | 16,17–16,62 | 62,29 | 1,01403 → 0,49308 % |
| Lanzador abierto | 182,00 | 20,62 / 20,68 / 20,62 → 20,62 | 20,54–20,72 | 80,27 | 1,59037 → 0,29834 % |

Medianas GDI/USER, handles y hilos: persistente 58/17, 426 y 10;
sin periféricos 58/17, 426 y 11; sin reproductor 56/16, 422 y 11;
sin widgets 52/12, 426 y 10; estático 58/16, 422 y 10; sin Isla
56/16, 426 y 11; Cápsulas cerrado/abierto 63/25, 455 y 11 en ambos;
Clásico cerrado 63/25, 455 y 11, abierto 65/29, 488 y 12;
Lanzador 64/30, 643,5 y 13. Working Set solo informativo.

| Diferencia frente a persistente | Private (MiB) | CPU (pp) |
|---|---:|---:|
| Con integración de periféricos | +0,05 | +0,02428 |
| Con reproductor | +0,60 | +0,13065 |
| Con tres widgets | +1,21 | +0,05336 |
| Vivo frente a Estático | +0,27 | +0,12750 |
| Con Isla y medios | +0,49 | +0,09951 |
| Abrir Cápsulas, mezclador cerrado / abierto | +3,22 / +3,70 | +0,05085 / +0,09271 |
| Abrir Clásico, mezclador cerrado / abierto | +3,19 / +3,73 | +0,06541 / +0,26891 |
| Abrir Lanzador | +7,80 | +0,07416 |

Son diferencias de perfiles, no atribuciones de heap. El Clásico
cerrado no tomó el primer plano; el popup abierto sí. Cápsulas siguió
visible sin primer plano. La primera corrida persistente dio 1,96054 %
(1,90967 % en el hilo principal); la repetición dio 0,22418 %. Se
conservan ambas: la variación no permite atribuir el coste a una sola
función ni usar 0,22418 % como máximo.

**Techo provisional de Private: 23 MiB** (20,72 de máximo observado en
Lanzador más 1,5 MiB de ruido, redondeado). Decisiones pendientes:
Vivo o Estático por superficie persistente; tres widgets al inicio;
reproductor flotante y visualizador; medios de Isla y letras en línea;
mezclador bajo demanda. No se cambiaron los valores de inicio.

Evidencia: `%TEMP%\opencode\v2-reposo-CompletoB1-*` (`memoria.json`,
`config.ini` y `muestras.txt` por perfil).

## Reproductor visible · atribución de CPU (20/12/2026)

Perfil `MusicaVentana=1`, `WidgetsUbicacion=1`,
`Vidrio.reproductor=3,50,50,0` y `Diagnostico=1`, sin reproducción:
ventana del reproductor visible con el visualizador. Arnés GNU x64,
SHA-256 `110EEE51202C25F9868C697D78D70D1DF7B3D6E87D03C6785B35BA7AE13B5182`,
36 muestras cada 5 s durante 181 s, CPU acumulada normalizada al equipo.
El mismo binario midió las dos variantes: `MACDOCK_TEST_PLAYER_PERFIL=antes`
restaura el repintado anterior y `despues` usa el actual, así que la
diferencia no es del arnés.

| Dato | Antes | Después |
|---|---:|---:|
| CPU del equipo | 0,16836 % | **0,07441 %** |
| CPU de un núcleo | 1,34685 % | 0,59530 % |
| Hilo principal | 0,11547 % | 0,02912 % |
| Repintados en 181 s | 99 | 4 |
| Pintura acumulada | 1 188 480 µs | 17 264 µs |

Los ticks (304 y 303), las solicitudes a GSMTC (96) y las esperas (96)
no cambian: la diferencia es solo la pintura. Cada respuesta de GSMTC
pedía un repintado aunque la pista fuera la misma; a dos consultas por
segundo eran 99 repintados de 6,6 ms. Ahora `track_changed` compara
pista, estado, posición y duración, y solo repinta cuando cambian
(prueba unitaria `repeated_paused_sample_does_not_request_repaint`).

Queda 0,07441 % (0,02912 % en el hilo principal): 17 ms de pintura y
unas 96 consultas GSMTC de 2 s (~11 ms cada una) más 303 ticks de
~590 ms. La miniatura ya se reutiliza por clave y la caché del
trabajador de medios dura 750 ms. Bajar de ahí exige espaciar la
consulta, lo que retrasaría hasta ese plazo la detección de una pista
nueva: no se hizo. Evidencia:
`%TEMP%\opencode\v2-reposo-ReproductorPerfil-antes-20261220-173540` y
`...-despues-20261220-173922` (`error.log` con los contadores).

## Retorno de memoria al cerrar ventanas (20/12/2026)

Arnés GNU x64
`110EEE51202C25F9868C697D78D70D1DF7B3D6E87D03C6785B35BA7AE13B5182`,
perfil sin reproductor, sin Isla de medios y sin widgets de música
(`MenuBar=1`, `Isla=1`, `IslaMedia=0`, `MusicaVentana=0`, `UseFinder=1`).
Diez ciclos por caso: Private antes de abrir, con la ventana abierta
(4 s después), y 10 s y 60 s después de cerrarla. Finder abre una carpeta
aislada de 2053 archivos. Valores en MiB; «abierta» y «Δ al cerrar» son
medianas de los diez ciclos, «máx.» el mayor valor abierto y «coste»
la mediana de abierta menos antes.

| Caso | Antes | Abierta | Máx. | 10 s | 60 s | Δ al cerrar | Coste | Retenido tras el 1.er ciclo |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Cápsulas | 11,09 | 13,79 | 14,93 | 11,40 | 11,09 | +0,004 | +2,70 | +0,54 |
| Clásico | 11,50 | 12,45 | 12,49 | 11,61 | 11,50 | −0,004 | +0,95 | +1,35 |
| Lanzador | 13,96 | 17,88 | 18,41 | 14,50 | 14,04 | +0,17 | +3,91 | +4,91 |
| Finder (2053) | 12,37 | 18,88 | 19,34 | 12,23 | 12,37 | −0,002 | +6,51 | +2,70 |
| Ajustes | 9,70 | 12,86 | 12,95 | 9,70 | 9,72 | +0,002 | +3,17 | +0,22 |

Al cerrar, los cinco casos vuelven a la línea base con menos de 1 MiB
de diferencia (Δ60 entre −0,004 y +0,17 MiB) y ya a los 10 s. Las nueve
aperturas siguientes no acumulan: la mediana de Δ60 no crece entre
ciclos ni el 60 s se separa del «antes» del ciclo siguiente.

Lo retenido tras el primer ciclo es la carga única de DLL del sistema,
en el diff de módulos entre el ciclo 1 antes y el ciclo 1 a 60 s:
Cápsulas y Clásico 19 (medios, radios y Bluetooth, WMI, Windows.UI),
Lanzador 46 (`appresolver`, `StateRepository`, XAML, Web…), Finder 14,
Ajustes 5. No es heap propio y Windows no las descarga. En Lanzador el
primer «antes» es 9,55, el del ciclo 2 sube a 13,84 y los ciclos 2–10
quedan planos en 13,85–14,6: se paga una vez por proceso.

Se probó un trabajador de UI que se retira a los 15 s inactivo; no
cambió la retención (Lanzador +4,29 MiB frente a +3,90 del arnés
anterior, dentro del ruido) y se retiró el cambio. El guardia STA con
`CoUninitialize` se probó en esa ronda y se retiró después en `bcdeb34`. Presupuesto de
ventana abierta: máximo total 19,34 MiB (Finder, +6,97 sobre su línea
base); ningún caso supera +7 MiB ni el techo de 23 MiB. Evidencia:
`%TEMP%\opencode\retorno-*-20261220-*` (`ciclos.csv`,
`1-antes-modulos.txt`, `10-60s-modulos.txt`).

## Histórico: B1 · Muestreo adaptativo antes de capturar el fondo (20/12/2026)

La comprobación GDI obtiene hasta 32 × 24 píxeles sin filtrar. Si región,
óptica y muestra coinciden, devuelve el fotograma anterior sin captura
completa, desenfoque ni composición. Tras tres comprobaciones iguales
con plazo de 250 ms, pasa a 1 s en la cuarta y a 5 s en la octava. Una
muestra distinta vuelve al plazo de 250 ms. El trabajador común comprueba
las solicitudes y agrupa las capturas completas compatibles. La versión final lee las
muestras del lote juntas en GDI. Los avisos de primer plano que recibe
el Dock y los mensajes de pantalla y fondo invalidan la cadencia. No
se instalaron hooks.

Se comprueba el bloqueo de sesión y se descartan solicitudes de HWND
ocultos, minimizados o cubiertos por una ventana opaca en primer plano
que esté encima. La oclusión por varias ventanas no se detecta. La
versión final concentra los plazos de cristal de los widgets en la
espera del Dock, en vez de armar un temporizador Win32 por widget.
GDI no avisa de cambios de píxeles en ventanas quietas. El respaldo
lento espera 5 s antes de volver a pedir una muestra, y un cambio fuera
de la cuadrícula puede pasar inadvertido. La prueba simula 9,75 s de
plazos: ocho muestras iguales no capturan ni procesan otro fotograma;
la novena, distinta, sí lo hace y restablece la cadencia de 250 ms.
Eso no certifica una latencia de 250 ms desde un cambio real en pantalla.

Primera serie con sonda individual, arnés GNU x64, SHA-256
`E10F08416DB912BC159AC6404C296FB355C99478E4FF836565238DBD37A7F895`.
Un proceso aislado, 10 s de estabilización, 36 muestras cada 5 s,
CPU acumulada normalizada al equipo. Se activó `Diagnostico=1` para
obtener los contadores; los anteriores no registraban captura por
segundo ni duración. Los conteos incluyen la estabilización y el cierre,
mientras que la CPU usa solo la ventana de medida.

| Superficie | CPU de referencia | CPU con sonda | Capturas completas/s | ms/captura | Comprobaciones / capturas / procesados |
|---|---:|---:|---:|---:|---:|
| Lanzador | 0,35986 % | 0,07882 % | 0,026 | 22,04 | 58 / 5 / 5 |
| Centro Cápsulas | 0,20093 % | 0,08314 % | 0,005 | 13,45 | 44 / 1 / 1 |
| Reproductor | 0,39306 % | 0,39091 % | 0,005 | 13,62 | 45 / 1 / 1 |

Centro visible sin primer plano. En esta primera serie, el reproductor
seguía repintando aun sin avance de pista: el hilo principal consumió
0,33908 % de CPU del equipo pese a una sola captura completa.

Trazas en `%TEMP%\opencode\v2-reposo-Sonda-*`.

### Medición del código final de B1

GNU x64 1.100.0; release
`B6BA6DD285D361AC00B1AF7558F61D8525F47AC82A5D52D0B73E16D24BC5DE67`
para Dock, barra, Isla y widgets; arnés
`29E51C1210EDC572C5BEC9CA8BE0BD6E938C35F1326B44D50374A7B68AC610C1`
para Centro, Lanzador y reproductor. Un perfil por proceso con solo el
cristal indicado en Vivo, 10 s de estabilización, tres ventanas de 60 s
(12 muestras cada una) y CPU acumulada durante 180,83–180,88 s. La CPU
es del proceso completo, normalizada al equipo. El Lanzador estuvo en
primer plano; Centro Cápsulas estuvo visible sin tomar el primer plano.

| Superficie | CPU anterior | CPU actual | Capturas completas/s | ms/captura | Sondas / capturas / procesados |
|---|---:|---:|---:|---:|---:|
| Dock | 0,08103 % | 0,00972 % | 0,0052 | 13,96 | 45 / 1 / 1 |
| Barra de menús | 0,07346 % | 0,01620 % | 0,0052 | 11,51 | 45 / 1 / 1 |
| Isla compacta | 0,10146 % | 0,03240 % | 0,0052 | 13,42 | 45 / 1 / 1 |
| Centro Cápsulas | 0,20093 % | 0,08208 % | 0,0052 | 17,39 | 44 / 1 / 1 |
| Lanzador | 0,35986 % | 0,07885 % | 0,0052 | 28,81 | 42 / 1 / 1 |
| Tres widgets | 0,20960 % | 0,01404 % | 0,0105 | 16,47 | 135 / 2 / 3 |
| Reproductor visible | 0,39306 % | **0,15659 %** | 0,0052 | 17,66 | 45 / 1 / 1 |

Las tasas de captura incluyen el arranque (conteo total dividido por los
180 s de medida más 10 s de estabilización). A partir de la primera traza
periódica, no hubo otra captura ni desenfoque en ninguna corrida, y no se
registraron fallos de captura. Los perfiles históricos no midieron tasas
ni tiempos de captura. Las sesiones anteriores y actuales son distintas;
las diferencias de CPU no aíslan el coste de GDI.

En la posición de escritorio, el reproductor quedó cubierto: 0,10583 %
con 38 solicitudes descartadas y cero sondas, capturas y procesados.
Se repitió con `WidgetsUbicacion=1` para que el reproductor propio
quedara por encima, sin cambiar la ventana del usuario. El mínimo
válido con la superficie visible fue 0,15659 %: 0,10691 % correspondió
al hilo principal. El reproductor dejó de repintar periódicamente con
la vista vacía, pero conserva consultas a GSMTC y puede repintar al
recibir una pista pausada. Queda sin atribuir el coste exacto de esas
operaciones. La salida del arnés por detectar una sesión reproduciendo
se descartó y no se controló ningún reproductor externo.

Trazas bajo `%TEMP%\opencode`: `v2-perfil-20261220-154928`,
`v2-perfil-20261220-155309`, `v2-perfil-20261220-155651`,
`v2-perfil-20261220-160033` y `v2-reposo-B1Sonda*`.
Medianas de Private en las tres ventanas, en MiB: Dock 9,57 / 9,64 /
9,58; barra 10,24 / 10,21 / 10,18; Isla 9,60 / 9,62 / 9,59; Centro
13,78 / 13,78 / 13,75; Lanzador 17,97 / 17,97 / 17,91; widgets 11,22 /
11,16 / 11,16; reproductor visible 11,30 / 11,66 / 11,70.

## B2 · BASE de la continuación v2

Release GNU x64 de `f76b3be`, SHA-256
`482F64E1E3E629800924B29DB837E1BD3197535A1DB1F938C65679CAFEECD840`.
Se escaneó la ruta exacta con Defender antes de ejecutar. Un proceso con
`--datos` aislado, primer plano comprobado antes y después y 36 muestras
de `tools/medir.ps1` cada 5 s tras 10 s de espera.

| Duración | Private por ventana → mediana (MiB) | WS (MiB) | CPU equipo | GDI/USER | Handles | Hilos |
|---:|---|---:|---:|---:|---:|---:|
| 181,01 s | 9,61 / 10,38 / 10,34 → **10,34** | 32,60 | 0,01295 % | 50/11 | 376 | 7 |

Dock, barra e Isla compacta activos; widgets, reproductor, visualizador,
medios de Isla, atajos globales y cambios de barra de tareas y frecuencia
desactivados en el perfil de prueba. Configuración y muestras en
`%TEMP%\opencode\v2-B2-medicion-20261219-215441`.

El BASE queda 0,34 MiB por encima de la meta. La diferencia de 0,82 MiB
frente a 9,52 MiB cae dentro del ruido y los protocolos difieren: la
muestra histórica usó tres arranques de 60 muestras cada 1 s y 5 s de
espera. Su `config.ini` no fija los valores de medios y atajos; el
ejecutable original ya no está en la ruta que usaba `medir-estado.ps1`.
**La regresión a 11,46 MiB no se reprodujo.** Quedan 0,34 MiB sobre la
meta de ~10 MiB. Los candidatos para carga diferida son el primer
barrido PnP cuando ninguna superficie muestra periféricos y la
reserva para estadísticas de fotogramas cuando el diagnóstico está
apagado. Son candidatos de la revisión del arranque; no hay un ahorro
medido ni evidencia que atribuya la diferencia a un commit.

## B9 · Incremento de widgets estáticos

Mismo ejecutable y protocolo de B2. Se activaron únicamente los tres
widgets con cristal estático. El resto del perfil coincide con BASE.

| Perfil | Duración | Private (MiB) | WS (MiB) | CPU equipo | GDI/USER | Handles | Hilos |
|---|---:|---:|---:|---:|---:|---:|---:|
| BASE | 181,01 s | 10,34 | 32,60 | 0,01295 % | 50/11 | 376 | 7 |
| Reloj, calendario y batería | 180,93 s | 10,75 | 35,14 | 0,00108 % | 56/16 | 375 | 6 |
| Diferencia | | +0,41 | +2,54 | −0,01187 pp | +6/+5 | −1 | −1 |

Las tres medianas de Private fueron 10,81 / 10,75 / 10,75 MiB. El
incremento de Private está dentro del ruido; la diferencia de CPU no
demuestra un ahorro. Datos en
`%TEMP%\opencode\v2-B9-medicion-20261219-215934`.

Por defecto, los widgets, la ventana del reproductor, los medios de la
Isla y las letras en línea están desactivados. El visualizador está
habilitado como opción del reproductor, que no se abre de inicio.
Aplicaciones del Centro se abre bajo demanda.

Esta corrida solo mide el incremento conjunto de los widgets estáticos.
La prueba con reproducción activa es distinta del protocolo de reposo:
WASAPI loopback lee la mezcla completa del dispositivo incluso si se
publica una sesión SMTC propia.

### Histórico: B9 · COMPLETO en reposo antes de B1

Binario de arnés GNU x64, `rustc 1.100.0`, perfil dev sin símbolos ni
incremental. Fuente de `3a5c410` con arnés de reposo y contador GPU de esta
ronda, antes del límite de capturas de `74e269d`; SHA-256
`7A9BDC8D7381CC5D202EE72159659479D62718E9852EB122EA51FBA96BA41A08`.
Escaneo exacto previo, `--datos` separado por caso, 10 s de estabilización
y 36 muestras cada 5 s. El arnés no activa el loopback ni el ecualizador
ante reproducción activa: invalida el perfil. En reposo el visualizador
está habilitado en ajustes y no se abre una sesión de captura PCM.

Configuración común: Dock, barra, Isla y medios de Isla, medios del Centro,
reproductor y visualizador, mezclador, tres widgets y periféricos
habilitados. Los seis perfiles `Vidrio.*` usan `3,50,50,0` y los widgets
`1,3,1,1,95,0,1`. El lanzador queda disponible, cerrado cuando el Centro
está abierto. No se cambian volumen, barra de tareas, frecuencia ni tema
del sistema. Letras en línea y AppNap quedan apagados.

| Estado | s | Private mín/med/máx (MiB) | WS mín/med/máx (MiB) | CPU media equipo | GDI mín/med/máx | USER mín/med/máx | Handles mín/med/máx | Hilos mín/med/máx | GPU comprometida |
|---|---:|---|---|---:|---|---|---|---|---|
| Persistente, Centro y Lanzador cerrados | 181,62 | 12,37/12,68/15,58 | 52,07/52,32/54,82 | 0,99797 % | 58/58/62 | 20/20/21 | 424/427/433 | 9/11/15 | Sin muestras del PID |
| Persistente, sin integración de periféricos | 189,17 | 12,39/12,70/14,41 | 51,64/52,35/53,23 | 0,88175 % | 58/58/61 | 20/20/21 | 424/426/432 | 9/10/16 | Sin muestras del PID |
| Persistente, sin reproductor | 181,67 | 11,71/11,98/13,07 | 49,59/49,70/50,82 | 0,53755 % | 56/56/59 | 19/19/20 | 418/420/425 | 9/10/15 | Sin muestras del PID |
| Persistente, sin los tres widgets | 181,62 | 10,89/11,20/12,61 | 45,58/45,82/46,68 | 0,64307 % | 52/52/55 | 12/12/13 | 424/427/433 | 9/11/15 | Sin muestras del PID |
| Persistente, todos los cristales estáticos | 181,80 | 12,21/12,65/12,76 | 45,50/45,68/45,70 | 0,18049 % | 58/58/58 | 16/16/17 | 422/424/430 | 8/10/15 | Sin muestras del PID |
| Persistente, sin Isla | 190,05 | 11,98/12,31/15,61 | 49,57/49,99/52,07 | 0,74097 % | 56/56/59 | 19/19/20 | 422/424/429 | 9/10/14 | Sin muestras del PID |
| Cápsulas, mezclador cerrado | 183,96 | 19,21/19,94/25,01 | 64,20/64,89/69,55 | 1,91323 % | 63/63/66 | 32/32/32 | 491/494/494 | 12/14/17 | Sin muestras del PID |
| Cápsulas, mezclador abierto | 181,75 | 20,03/20,36/23,53 | 58,36/65,45/68,38 | 1,91063 % | 63/63/63 | 32/32/32 | 490/494/494 | 11/14/17 | Sin muestras del PID |
| Clásico, mezclador cerrado | 192,41 | 15,55/16,40/20,12 | 57,26/58,34/61,50 | 1,17142 % | 63/63/63 | 28/28/29 | 451/453/459 | 9/11/15 | Sin muestras del PID |
| Clásico, mezclador abierto | 181,82 | 15,90/16,10/18,29 | 61,97/62,20/64,28 | 1,01403 % | 65/65/68 | 32/32/33 | 484/486/494 | 10/12/16 | Sin muestras del PID |
| Lanzador abierto, Centro cerrado | 181,76 | 20,11/20,25/34,99 | 80,99/81,06/95,54 | 1,59037 % | 64/64/67 | 32/33/38 | 632/642,5/661 | 9/13/19 | Sin muestras del PID |

| Incremento frente a COMPLETO persistente | Private mediano (MiB) | WS mediano (MiB) | CPU media equipo (pp) |
|---|---:|---:|---:|
| Centro Cápsulas cerrado/abierto el mezclador | +7,26 / +7,68 | +12,57 / +13,13 | +0,91527 / +0,91267 |
| Centro Clásico cerrado/abierto el mezclador | +3,72 / +3,42 | +6,02 / +9,88 | +0,17346 / +0,01607 |
| Lanzador abierto | +7,57 | +28,74 | +0,59240 |
| Integración de periféricos activada | −0,02 | −0,03 | +0,11622 |
| Reproductor visible en Vivo, sin reproducción | +0,70 | +2,62 | +0,46042 |
| Tres widgets en Vivo | +1,48 | +6,50 | +0,35490 |
| Vivo frente a Estático en superficies persistentes | +0,03 | +6,64 | +0,81748 |
| Isla compacta, medios de Isla habilitados | +0,37 | +2,33 | +0,25699 |

La diferencia de memoria de periféricos está dentro del ruido. La medida
con `BatteryHub=0` conserva habilitado el widget de batería para aislar
los interruptores de integración; no acredita un cambio con hardware
conectado o desconectado durante la corrida.

En Cápsulas, abrir el mezclador añadió 0,42 MiB de Private y 0,56 MiB de
Working Set en las medianas. La diferencia de CPU fue −0,00260 pp; no
acredita un ahorro.

El Centro Clásico cerrado permaneció visible, con otra ventana estable
en primer plano; abierto, el popup quedó en primer plano. Cambiaron las
medianas en −0,30 MiB de Private, +3,86 MiB de Working Set, +2 GDI,
+4 USER, +33 handles, +1 hilo y −0,15739 pp de CPU. La diferencia de
primer plano impide atribuir estos cambios únicamente al mezclador.

Presupuesto provisional de Private para este perfil: **37 MiB** para
incluir el máximo observado al abrir el Lanzador (34,99 MiB) y el
margen de ruido de 1,5 MiB. Conviene decidir por separado si Live queda
apagado en superficies persistentes, si los tres widgets y el reproductor
siguen apagados al iniciar y si los medios de Isla y las letras en línea
siguen apagados. Con Live generalizado, ningún caso de esta tabla cumple
0,1 % de CPU.

Datos en `%TEMP%\opencode`: `v2-reposo-Completo-Capsulas-Cerrado-20261219-223842`,
`v2-reposo-Completo-Capsulas-Abierto-20261219-224239`,
`v2-reposo-Completo-Clasico-Cerrado-20261220-101333`,
`v2-reposo-Completo-Clasico-Abierto-20261220-101727` y
`v2-reposo-Completo-Lanzador-20261220-102111`,
`v2-reposo-Completo-Persistente-20261220-102456`,
`v2-reposo-Completo-SinPerifericos-20261220-102843`,
`v2-reposo-Completo-SinReproductor-20261220-103233`,
`v2-reposo-Completo-SinWidgets-20261220-103614`,
`v2-reposo-Completo-Estatico-20261220-103957` y
`v2-reposo-Completo-SinIsla-20261220-104344`.

## B1 · CPU por superficie con cristal Vivo

Mismo release GNU x64 y protocolo de B2, con una sola superficie en Vivo
por corrida. Los porcentajes son promedios del proceso completo,
normalizados al equipo; el incremento usa el BASE de 0,01295 %.

| Superficie | Duración | CPU equipo | Incremento sobre BASE |
|---|---:|---:|---:|
| Dock | 180,96 s | 1,39660 % | +1,38365 pp |
| Barra de menús | 180,93 s | 1,39580 % | +1,38286 pp |
| Isla compacta | 180,94 s | 1,73250 % | +1,71956 pp |
| Tres widgets | 180,90 s | 1,19627 % | +1,18332 pp |

Muestras en `%TEMP%\opencode\v2-perfil-20261219-221027`,
`v2-perfil-20261219-221428`, `v2-perfil-20261219-222408` y
`v2-perfil-20261219-223135`, respectivamente. Las cuatro cifras
rebasan 0,1 %. El trabajador ahora aplica una separación mínima de
250 ms también cuando los rectángulos no se pueden agrupar; la prueba
con dos grupos lejanos cubre el límite. Sigue pendiente medir el
resultado y reemplazar el sondeo periódico del fondo compuesto en GDI.

Los siguientes casos usan el arnés de reposo de B9, con una sola superficie
en Vivo y el resto en Estático. CPU del proceso completo; las dos ventanas
se probaron por separado. No se resta el BASE de otro ejecutable.

| Superficie | Duración | CPU equipo antes de reutilizar fotogramas |
|---|---:|---:|
| Centro Cápsulas, visible sin primer plano | 180,86 s | 0,36825 % |
| Lanzador en primer plano | 180,78 s | 0,87513 % |
| Reproductor sin reproducción | 180,82 s | 0,41803 % |

Trazas bajo `%TEMP%\opencode`: `v2-reposo-B1-Centro-Live-20261220-104801`,
`v2-reposo-B1-Lanzador-Live-20261220-105141` y
`v2-reposo-B1-Reproductor-Live-20261220-105520`.

El trabajador compara dimensiones, óptica y píxeles de la imagen reducida.
Si coinciden, devuelve el mismo fotograma y evita repetir desenfoque,
reescalado y óptica. Una prueba exige reutilizar la instancia para dos
fondos idénticos y generar otra cuando cambian los píxeles. Pasó la puerta
de aplicación con arnés (173 pruebas). GDI todavía necesita capturar y
reducir el fondo para comprobar esa igualdad; el cambio no elimina el
sondeo de las superficies visibles.

Con el mismo protocolo, el Lanzador conservó el primer plano y el Centro
siguió visible sin tomarlo. Los tres casos quedan por encima de 0,1 %.
SHA-256 del arnés posterior:
`0DEA1D56DC319D9232FA899F9FD0198E18B48ED44EE7BAF47A2DC6814F0A7C3F`.

| Superficie | s | CPU posterior | Cambio CPU (pp) | Cambio Private mediano (MiB) | Cambio WS mediano (MiB) |
|---|---:|---:|---:|---:|---:|
| Lanzador | 180,73 | 0,35986 % | −0,51527 | +0,31 | +0,45 |
| Centro Cápsulas | 180,80 | 0,20093 % | −0,16732 | +0,24 | +0,18 |
| Reproductor | 180,87 | 0,39306 % | −0,02496 | −0,09 | −0,06 |

Datos posteriores en `%TEMP%\opencode`:
`v2-reposo-B1-Lanzador-Live-Despues-20261220-105955`,
`v2-reposo-B1-Centro-Live-Despues-20261220-110339` y
`v2-reposo-B1-Reproductor-Live-Despues-20261220-110718`.

Las corridas siguientes usaron release GNU x64 con los mismos perfiles
de superficie que la primera tabla. SHA-256 posterior:
`A38A4F1257C3D3CC9D3BE98D138D4FFE9D7AC277E5AFD0D62462E8987249C5D7`.
Las tandas se hicieron en sesiones distintas, con el primer plano estable
dentro de cada corrida. La diferencia no aísla el coste del desenfoque.

| Superficie | s | CPU posterior | Cambio CPU (pp) | Private posterior (MiB) |
|---|---:|---:|---:|---:|
| Dock | 180,78 | 0,08103 % | −1,31557 | 9,42 |
| Barra de menús | 180,79 | 0,07346 % | −1,32234 | 9,54 |
| Isla compacta | 180,95 | 0,10146 % | −1,63104 | 9,47 |
| Tres widgets | 180,78 | 0,20960 % | −0,98667 | 11,12 |

Trazas posteriores en `%TEMP%\opencode`: `v2-perfil-20261220-111142`,
`v2-perfil-20261220-111522`, `v2-perfil-20261220-111903` y
`v2-perfil-20261220-112244`. El Dock y la barra quedaron por debajo
del umbral en esta corrida; Isla, widgets, Centro, Lanzador y reproductor
no lo cumplieron. B1 queda abierto para eliminar el sondeo de GDI:
las notificaciones de geometría no detectan cambios de píxeles dentro
de ventanas inmóviles.

## Cierre: BASE y perfil parcial con Live

Release `F22DF88479897558F84061F05C36529E7139D0B7C66207DA0305606F4D30380B`
(`fc0b536`). Un proceso, datos aislados, escaneo previo de Defender y
36 muestras cada 5 segundos con `tools/medir.ps1`. La cifra de Private
es la mediana de las tres ventanas de 60 segundos.

| Perfil | Private por ventana → mediana (MiB) | WS mediano (MiB) | CPU media por ventana (%) |
|---|---|---:|---|
| BASE | 11,56 / 11,46 / 11,38 → **11,46** | 49,14 | 0,000 / 0,007 / 0,000 |
| Parcial Live | 14,81 / 14,84 / 15,03 → **14,84** | 62,48 | 2,490 / 2,428 / 2,519 |
| Parcial Live, repetición | 14,89 / 14,88 / 15,63 → **14,89** | 61,48 | 0,716 / 0,702 / 0,796 |

BASE queda por encima de la referencia de 10 MiB. En las dos corridas
del perfil parcial, Live más widgets y funciones de música y periféricos
superan al BASE en Private por más de 3 MiB y el CPU supera el umbral
de 0,1 %. Es una comparación de perfiles, no una atribución individual
ni una prueba de fuga. La medición no reprodujo un tono ni controló audio:
la muestra COMPLETO, con sesión SMTC de prueba propia, tono, PCM activo
y superficies bajo demanda, queda sin verificar.

Datos brutos en `%TEMP%\opencode`, subcarpetas `CIERRE-base-204523`,
`CIERRE-parcial-204840` y `CIERRE-parcial-r2-205208`.

## Ronda final: BASE y perfil parcial con Live

Release `1E9B26E1E8C6ED9B80081D001590B954F998F5E26B0C0B42AAA5D4C1504CED7D`;
un proceso, datos aislados, 36 muestras cada 5 s con `tools\medir.ps1`,
agrupadas en tres ventanas de 60 s. CPU del equipo acumulada durante toda
la corrida; el primer plano se mantuvo. Working Set solo informativo.

| Perfil | Private MiB (3 ventanas → mediana) | WS MiB | CPU equipo | GDI/USER | Handles | Hilos |
|---|---|---:|---:|---:|---:|---:|
| BASE, 180,73 s | 9,53 / 9,49 / 9,43 → **9,49** | 31,80 | 0,0043 % | 50/11 | 375 | 7 |
| Parcial con Live, 180,67 s | 12,62 / 12,90 / 14,64 → **12,90** | 50,10 | 0,7805 % | 58/22 | 430 | 10 |
| Incremento conjunto | **+3,41** | +18,30 | +0,7762 pp | +8/+11 | +55 | +3 |

El perfil parcial activa periféricos, tres widgets, reproductor y los
perfiles Live; Centro y Lanzador permanecen cerrados. No se controló
ningún reproductor. El binario no publica una sesión SMTC propia y no
hay captura PCM por loopback. Por tanto no se midió COMPLETO ni los
incrementos individuales. Datos: `%TEMP%\opencode\FINAL-medicion-base-141208`
y `%TEMP%\opencode\FINAL-medicion-parcial-141608`.

Se propone **16 MiB de Private como límite provisional del perfil parcial**
(máximo observado 15,57 MiB). Falta medir para fijar el de COMPLETO.
El CPU parcial requiere confirmación antes de aceptar Live generalizado.
Centro, Lanzador, mezclador y letras son bajo demanda; la consulta de
letras por red sigue apagada. Decisiones pendientes: Live frente a Static
en superficies persistentes, widgets y reproductor visibles de inicio,
y consulta de letras en línea.

Commit base: `f4c4760` (puerta visual del Dock). Fecha de medición: 14/12/2026.
Magnitud oficial: **Private Bytes** (`tools/medir.ps1`, agregado de todos los
procesos `MacDock`, mediana 3×60 s). Working Set solo como dato.
Objetivo final (Ola C en adelante): ≤10.485.760 B (10 MiB) con Dock + MenuBar
+ Isla compacta activos y sin ventanas auxiliares abiertas.

## Mediciones (release, 1 proceso, --datos en %TEMP%)

| Estado | Private | WS | WS privado | CPU | Handles | GDI/USER | Hilos |
|---|---:|---:|---:|---:|---:|---:|---:|
| A. Base del proceso (arnés idle, ventana oculta 1×1, sin lienzo del Dock) | 1,47 MiB | 8,72 MiB | 1,47 MiB | 0,000 % | 119 | 2/3 | 2 |
| B. Ventana del Dock quieta (hold, cursor real) | **10,05 MiB** | 32,25 MiB | 10,05 MiB | 0,000 % | 330 | 46/7 | 2–7 |
| Δ Dock (B−A) | **≈8,58 MiB** | | | | +211 | +44/+4 | |

Defender: exe temporal escaneado con `Start-MpScan` sin detecciones nuevas
antes de ejecutar. El 60 ciclos de lupa sobre B quedó plano (ver REPORT.md).

**Runtime real (Ola 0, mismo exe release por la vía normal, datos vacíos
sin Apps ancladas): Private mediana 8,56 MiB** (8,43–8,59), WS 28,33 MiB,
WS privado 8,56 MiB, CPU 0,000 %, handles 324, GDI/USER 46/7. Tras
`--trim`: 8,36 MiB (−0,20 MiB: cachés de iconos vacías). Con los 13 iconos
de la puerta el arnés B da 10,05 MiB: la diferencia son los píxeles
fuente de iconos retenidos (~0,8 MiB) y la caché caliente posterior al
primer pintado. El objetivo ≤10 MiB agregado rige desde la Ola C.

## Línea base realista (Oficial) y cuotas

Configuración de referencia (la de `tools\visual-diff.ps1`): `IconSize=48`,
`Magnification=1.8`, `Magnify=1`, `AutoHide=0`, `HideTaskbar=0`, `MenuBar=0`,
`Isla=0`, `AutoTheme=0`, `LanzadorEnDock=1`, `InicioEnDock=1`,
`PerifericosDock=0`, `BarraMinima=0`; 13 elementos (Inicio, Lanzador,
Explorador, Bloc de notas, Calculadora, Edge, Brave, terminal, separador,
reloj, Escritorio, Descargas, Papelera y transitorias en curso).

| Medición (runtime, datos de puerta) | Private mediana |
|---|---:|
| Antes de la LRU (reposo) | 11,07 MiB |
| Tras LRU 1 MiB (reposo) | **10,00 MiB** |
| Tras barrer la lupa (caché llena: 40 entradas / 1.023.424 B) | 11,29 MiB (muestra única) |

Cuotas por componente (incremental medido sobre la base idle de 1,47 MiB;
si una ola excede su cuota se optimiza antes de cerrar):

| Componente | Cuota incremental | Medido |
|---|---:|---:|
| Dock (ventana + iconos + cachés) | ≤9,6 MiB en reposo; caché acotada a 1 MiB | 8,53 MiB en reposo (10,00−1,47); 9,82 tras barrido (11,29−1,47) |
| MenuBar | ≤0,75 MiB (Ola C) | pendiente de integrar |
| Isla compacta | ≤0,75 MiB (Ola B) | pendiente de integrar |
| Resto de servicios al arrancar | ≤1,5 MiB | incluido en la base/Dock hoy |

## Desglose estimado del Δ Dock (≈8,58 MiB) — ESTIMADO, no medido por componente

| Pieza | Tamaño | Base |
|---|---:|---|
| DIBSection del Dock (1302×193×4) | 0,96 MiB exactos | 1.005.144 B |
| Píxeles fuente de iconos retenidos (13 × 128×128×4 en `Vec<u32>`) | ≈0,82 MiB | `shell_icon` 128 px |
| Caché de iconos preescalados GDI+ (~13 × paso²×4) | ≈0,2 MiB | paso ≈60–108 px |
| Colección Inter privada + caché de rasterización de fuentes | 0,2–0,5 MiB (estimado) | 3 TTF embebidos + glifos usados |
| Heap retenido por churn (fuentes/brushes/plumas/rutas creados y liberados por fotograma; páginas de heap ya comprometidas no vuelven al SO) | **resto, estimado 3–5 MiB** | `draw_text` crea fuente por llamada; el fondo crea pinceles/plumas por fotograma |
| COM/Shell (extracción de iconos, recién liberado pero retenido en pools ole32) | 0,5–1,5 MiB (estimado) | lección PERF5 del original |
| Pilas de hilos y DCs GDI/GDI+ | 0,2–0,5 MiB (estimado) | |

Es decir: el coste irreducible visible (DIB + iconos) es ≈2 MiB; el resto
es retención de heap por churn y pools COM. La palanca principal no es
recortar features sino **dejar de asignar por fotograma** (cachés de
fuentes/pinceles/rutas en el lienzo) y liberar al cerrar (`--trim`).

## Presupuesto por componente (objetivo, a corregir con mediciones)

| Componente | Presupuesto |
|---|---:|
| Runtime y estado global (base medida A: 1,47 MiB) | 1,5 MiB |
| Dock | 3,0 MiB (hoy ≈10,05 total con base; reducir churn) |
| MenuBar | 0,75 MiB |
| Isla compacta | 0,75 MiB |
| Renderizado/servicios/cachés | 2,5 MiB |
| Margen | 1,5 MiB |
| **Total** | **10 MiB** |

Ventana auxiliar abierta: objetivo inicial ≤16 MiB total; al cerrar debe
volver al presupuesto de reposo (liberar superficies y cachés).

## Piso de memoria (etapas, release, mediana 3×30 s salvo d)

| Etapa | Private | Δ |
|---|---:|---:|
| (a) Vacío: solo bucle de mensajes | 1,39 MiB | — |
| (b) + GDI+ (token + lienzo 1×1 + fuente) | 2,22 MiB | +0,83 |
| (c) + ventana en capa 1302×193 | 2,57 MiB | +0,35 |
| (d) Dock runtime real, 13 iconos, Isla=0 (reposo limpio, 3×60 s) | 12,75 MiB → **9,75 MiB tras T0** | +10,18 → +7,18 |
| (d') El mismo Dock por el arnés (`MACDOCK_TEST_DOCK_HOLD_MS`) | 12,94 MiB | ≈ (d) |
| (e) Dock + Isla compacta LIMPIA sin expandir (3×60 s) | 13,31 MiB | Isla: **+0,56** (cuota ≤0,75 ✔) |
| (f) Tras expandir y contraer (buffer reutilizado + `HeapCompact` al asentar) | 13,21 MiB | −0,10 vs (e): vuelve al reposo ±0,2 ✔ |
| (d) histórico Ola A por el arnés (ya no se reproduce con el binario actual) | 10,00 MiB | regresión ≈+2,8 MiB sin atribuir; deuda Ola P |

El Δ Isla compacta (+0,56) es casi todo su DIB de movimiento
(488×189×4 ≈ 0,35 MiB) más fuentes: cerca de irreducible en compacta.
Irreducible probado: (a)+(b) = 2,22 MiB (runtime + GDI+). El resto del
Dock (d−c ≈ 10,2 MiB) es contenido + retención de heap de arranque:
las etapas (a)–(c) no han cambiado desde la Ola A; la regresión de (d)
apareció entre la Ola A y este bloque sin atribuir a una ruta concreta
(el arnés y el runtime coinciden en ~12,8–12,9, así que no es la vía
de arranque). Hasta recortarla, el estado BASE (Dock+MenuBar+Isla
compacta) **supera los 10 MiB ya solo con el Dock**: veredicto abajo.

## Trabajo en reposo (despertares, 60 s por medida)

| Configuración | Δ CPU (kernel+usuario) | Mecanismo |
|---|---:|---|
| Dock solo (Isla=0) | 0,00 ms | bloqueado en `MsgWait…` sin plazo |
| Dock+Isla (ojos, sin parpadeo ni reloj: defectos) | 0,00 ms | sin plazo pendiente: bloquea |
| Dock+Isla con parpadeo (`IslaParpadeo=1`) | 15,63–31,25 ms (0,026–0,052 %) | un disparo por gesto (plazo 4–9 s + pasos de 16 ms durante 150 ms) |
| Reloj (`IslaReposo=1`) | NO VERIFICADO en ventana de 60 s | un disparo alineado al siguiente minuto (`ms_to_next_minute`) |

Cambios de contexto/s: **NO DISPONIBLE** en esta máquina (el conjunto
PDH `\Process` no existe: `CounterApiError`); la herramienta
`tools/contextos.ps1` reporta el Δ de CPU con `GetProcessTimes`
(quantum de 15,625 ms: por debajo de eso se lee 0,00). Sin timers
fijos: el borde (120 ms) ya no despierta — se revisa al moverse el
cursor o al vencer la permanencia de esquina (350 ms, un disparo);
la Isla solo programa plazos reales (parpadeo, minuto, auto-contraer).

## Módulos cargados en reposo (Dock solo, EnumProcessModules vía PS)

49 módulos. Sin `d3d11`/`dxgi`/`mmdevapi`/`audioses` (nada de audio ni
D3D residente sin función activa, regla D2 de la ampliación v4). Con
`gdiplus`, `dwmapi`, `combase/ole32`, `cfgmgr32` (PnP), `winhttp`,
`windows.storage`, `thumbcache`, `DWrite` (vía shell/comctl).

Irreducible: (a)+(b) ≈2,2 MiB de runtime+GDI+; la superficie del Dock
es 0,96 MiB teóricos (en (c) solo se comprometen ~0,35 MiB de páginas
tocadas). El salto (d−c) son fuentes de iconos (~0,6 MiB), cachés
(~0,2 MiB en reposo), la colección de fuentes y, sobre todo, la
**retención de heap** del pico de arranque (bitmapas transitorios de
fondo/tapas, COM de iconos): tras interactuar el Private sube a
~14,3 MiB y ni la expiración de la caché de iconos a los 10 s lo baja
(14,29→14,22 MiB medido: las páginas de heap/GDI+ no vuelven al SO).

**Veredicto ≤10 MiB (estado BASE): NO alcanzado (11,15 MiB medidos tras
T0+T1).** La regresión de ~2,8 MiB quedó atribuida y recuperada (ver
sección T0); el resto es retención difusa de arranque sin palanca
única restante probada. El objetivo no se relaja.

Cuotas por función (incremental medido o presupuesto):
MenuBar ≤0,75 MiB (presupuesto, a medir en la Ola C),
Isla compacta +0,56 MiB medido (cuota ≤0,75 ✔),
Dock ≤9,6 MiB (hoy incumplido: 12,75 total; deuda Ola P).

**Estado COMPLETO (v4):** solo existe con Live Glass/música/volumen/
widgets (Olas K–O): tope y desglose se medirán ahí; GPU aparte (hoy
0: no se carga D3D en reposo, ver módulos arriba).

**BASE medido (Ola C):** Dock + MenuBar + Isla compacta = **13,61 MiB**
(mediana 3×60 s). Incremental MenuBar sobre (e): **+0,30 MiB** (cuota
≤0,75 ✔). Sigue por encima del objetivo ≤10 MiB por el Dock (d);
la MenuBar no es el problema.

## T0: bisección de la regresión y palancas (commit 63ce88b)

Private en reposo por commit (misma config de puerta, 30 s + 3 muestras):

| Commit | Private | Nota |
|---|---:|---|
| 210cf61 (Ola A base) | 10,01 MiB | referencia sana |
| **63ce88b (Ola A completa)** | **12,96 MiB** | **+2,95: aquí se atribuye** |
| 0f2f413 (Ola B) | 12,89 MiB | |
| 365670b (correctivo) | 13,13 MiB | |
| 1463985 (Ola C) | 12,88 MiB | |
| 3380a13 (HEAD de partida) | 12,89 MiB | |

Causa en 63ce88b: `frame_scratch` (Vec de 1302×193 retenido entre
fotogramas, ≈1,0 MiB que antes se asignaba y liberaba por fotograma
vía VirtualAlloc) + `caps_scratch` retenido (bitmap de tapas) y el
churn asociado. Palancas medidas una a una (Dock solo, cribado
30 s+3×10 s salvo confirmación 3×60 s):

| Palanca | Antes | Después | Estado |
|---|---:|---:|---|
| 1. Liberar frame_scratch tras cada fotograma (`clear+shrink_to_fit`) | 12,89 | **10,05** | ✔ queda (−2,84) |
| 2. No retener caps_scratch (crear/liberar por fotograma) | 10,05 | 9,92 | ✔ queda (−0,13) |
| 3. Soltar fuentes de iconos tras cachear (+regenerar) | 9,92 | 10,11 | ✘ revertido (+0,19: churn de regeneración en arena) |
| 4a. HeapSetInformation LFH | 9,92 | 11,12 | ✘ revertido (LFH reserva segmentos) |
| 4b. HeapCompact tras el arranque (+al expirar iconos) | 9,92 | 9,86 | ✔ queda (−0,06) |
| 5. Caché de pinceles/plumas en Canvas | 9,86 | 10,12 | ✘ revertido (+0,26) |
| 6. Columna de fondo sin leer el frame (LockBits 1 columna) | 9,94 | 10,02 | ✔ queda (neutro, menos churn) |
| 7. Iconos a 96 px (antes 128) | ~9,9 | 11,14 | ✘ revertido (128 está cacheado por el shell) |
| 8. Bitmap temporal de MenuBar persistente (no por repintado) | BASE 11,66 | **BASE 11,04** | ✔ queda (−0,62) |

Confirmación 3×60 s tras las palancas: Dock solo **9,75 MiB**,
Dock+Isla **10,25 MiB** (Isla +0,50), **BASE 11,04 MiB** (MenuBar
+0,79 con su temporal persistente; DIB+temporal ≈0,5 MiB).
**El BASE ≤10 MiB sigue incumplido por ~1,0 MiB**, ya sin una causa
única: es retención difusa de arena/heap tras el arranque (fuentes de
iconos, COM/Shell, DIBs) sobre el piso (c) de 2,57 MiB. El objetivo
no se relaja; el siguiente recorte natural son las superficies
exactas de Isla/MenuBar en sus olas, no recortar funciones.

Contextos: `tools/contextos.ps1` usa ahora `QueryProcessCycleTime`
(sin quantum de 15,6 ms): Dock solo en reposo = **0 ciclos** en 10 s
de prueba y 0,00 ms en 60 s con GetProcessTimes; contextos/s sigue
**NO DISPONIBLE** (sin conjunto PDH `\Process` en esta máquina).

## Coste de la liberación por fotograma (banco continuo, 3 corridas)

Banco de lupa (`MACDOCK_TEST_DOCK_BENCH_MS=12000`, n=512, release `z`;
referencia Ola A: p95 8,66 ms). Medianas de 3:

| Versión | p50 | p95 | Nota |
|---|---:|---:|---|
| Pre-T0 (3380a13, frame retenido) | 5,72 ms | 7,06–7,63 ms | |
| T0 liberar por fotograma (shrink) | 6,47 ms (+13 %) | 7,95 ms | p50 penalizado por realocar+limpiar 1 MiB |
| **Actual: retener en animación, liberar ocioso a 1,5 s** | **5,71 ms** | **7,07 ms** | tapas sí por fotograma (si no, reposo +~1 MiB en el pool GDI+) |

Conclusión: se conserva la política híbrida (frame retenido durante
la actividad + un disparo de liberación a los 1,5 s sin uso; tapas
creadas/liberadas por fotograma). p95/p50 indistinguibles del estado
previo a T0 y reposo equivalente al shrink por fotograma (~9,9–10,0
MiB en cribado; la varianza en frío con COM de iconos es ±1–2 MiB).

## Palancas restantes hacia ≤10 MiB (medidas en T1)

| Palanca | Resultado medido | Decisión |
|---|---|---|
| OleInitialize perezoso | Sonda sin COM (iconos placeholder): 5,03 MiB; con COM sin iconos: 5,36 MiB → la inicialización COM solo retiene ~0,33 MiB; el resto del coste de iconos es churn de extracción retenido en arena | `OleInitialize` perezoso (`Once`) antes de `DoDragDrop` ✔; el COM de arranque viene de la extracción de iconos, no del arrastre |
| COM/Shell de iconos en hilo corto | El churn de extracción (4,5 MiB sobre el suelo sin iconos) queda en la arena del proceso aunque el hilo muera con `CoUninitialize` | ✘ no implementado: ganancia esperada ≤0,3 MiB y el hilo principal reinicializa COM en el primer `collect_transients` |
| Superficie del Dock al contenido | Ahorro estimado ~0,5 MiB (DIB 193→97 px de alto) | ✘ rechazada: el original usa ventana fija con hueco de magnificación; cambiarlo altera comportamiento/ventana |
| Buffer de la Isla al contraer | Ya hecho en el correctivo (`shrink_to_fit` + `HeapCompact`); ciclo ±0,10 MiB | ✔ vigente |
| Temporal de MenuBar persistente | BASE 11,66 → 11,04 MiB | ✔ hecho en T0 |

**BASE vigente: 11,15 MiB** (3×60 s con la política final).
**PUERTA ANTI-REGRESIÓN**: ninguna tarea posterior puede subir el
BASE más de **0,10 MiB** sobre el valor vigente sin justificación
registrada y optimización compensatoria en la misma tarea.

## K0 — Experimento del cristal (T2, región tras el Dock 1302×193)

Arneses `MACDOCK_TEST_GLASS_LIGHT` / `MACDOCK_TEST_GLASS_GPU`
(30 fotogramas, escritorio estático; fidelidad = % píxeles fuera de
±8 frente a desenfoque a resolución completa):

| Ruta | Captura | Proceso CPU | Δ Private | Fidelidad | WDA excluye |
|---|---|---:|---:|---:|---|
| (a) Ligera GDI: StretchBlt HALFTONE a 1/8 + blur CPU + bicúbico | 10,0–10,6 ms (BitBlt 1:1: 15,9 ms) | blur 2,7–2,9 + comp 2,9–3,9 ms | +0,27…+1,22 MiB (buffers, 1ª vez) | 0,61 % | **sí** (BitBlt) |
| (b) GPU: DXGI Duplication + D3D11 staging | acquire 4,4–6,0 ms | downscale+blur+comp 10,0–11,5 ms | **dispositivo +19,3 MiB** (total +21,6) | 0,00 % | **sí** (Duplication) |

GPU aparte: no medida por API en el arnés (el coste ya domina en
Private del proceso: +19,3 MiB solo crear el dispositivo).
**Decisión**: Live por defecto = **ligera** (sin DLL nuevas en
runtime, fidelidad suficiente a esta escala); GPU queda como perfil
opcional **desactivado** (+19,3 MiB no cabe en el BASE). Condiciones
de producción de la ligera (Ola K): captura BitBlt directa a
DIBSection sin conversión `GetDIBits` completa, reducción en CPU,
actualización solo por cambios a ≤4 Hz (a 4 Hz fijos serían ~6 % de
CPU: inaceptable en reposo; en reposo no se captura), y
`WDA_EXCLUDEFROMCAPTURE` en toda ventana glass (probado: excluye en
BitBlt y en Duplication en este equipo, Win11). Deuda registrada:
d3d11/dxgi están enlazados (54 módulos en reposo frente a 49) aunque
sin coste Private apreciable medido; al activar Live en producción
se cargarán de forma diferida (`LoadLibrary`/delay-load) para que el
BASE vuelva a 49 módulos sin la función activa. BASE con K0
enlazado: **10,23 MiB** (3×60 s), sin regresión (varianza en frío
±1 MiB; el techo anti-regresión operativo sigue en 11,15 MiB).

**BASE tras T3/Ola D** (Centro integrado en el binario, sin abrirlo
durante la medida): 11,42 MiB (3×60 s); segundo arranque en frío:
12,46 MiB. Varianza en frío ±1 MiB entre procesos: el valor no se
puede atribuir de forma repetible a T3 frente al techo vigente de
11,15 MiB, y tampoco se declara regresión cero: queda NO VERIFICADO
como superación/conformidad de la puerta anti-regresión hasta
medir con más arranques en la integración final. El objetivo
≤10 MiB sigue incumplido (preexistente desde T0).

**BASE tras T5** (sondeo GSMTC de la Isla activo): 12,6 MiB en
1×60 s de comprobación (arranque en frío), handles 371 planos,
CPU ~0 %. Dentro de la varianza entre arranques ya medida en T3
(11,42–12,46 MiB): sin disparada atribuible al sondeo (hilos cortos
y carátula solo al cambiar de pista). La medición completa 3×60 s
queda para la integración final.

**BASE final (exe de `dist-rust`, 3×60 s, con HeapCompact tras la
precarga de iconos)**: medianas 9,90 / 9,48 / 9,41 → **9,48 MiB**
(handles ~365 planos, CPU 0 %). Objetivo **≤10 MiB ALCANZADO**
(antes de esta palanca: 12,23 MiB en T11). Techo anti-regresión
vigente para tareas futuras: **9,58 MiB**. La puerta del Dock
tras el cambio: OK (0,320/0,868/0,448/0,838 %).

**BASE vigente (16/12/2026, exe `B01BF360…9ACA`, Dock+MenuBar+Isla
compacta con `Isla=1` sembrada, `--datos` temporal, 3×60 s con
`tools/medir.ps1`)**: medianas por ventana 7,73 / 7,67 / 7,67 →
**7,67 MiB** (handles 365–367 planos, GDI 48, CPU mediana 0 % en las
tres ventanas; la tercera tuvo un transitorio de hasta 9,86 MiB en
muestras sueltas sin mover la mediana). Sin Isla (config por
defecto): 7,82 MiB con el mismo protocolo. Objetivo **≤10 MiB**
cumplido con margen; techo anti-regresión vigente para tareas
futuras: **7,77 MiB** (sustituye al de 9,58 MiB).

Puerta visual tras T0: repetida con la sesión activa — **OK**
(reposo 0,331 %, lupa 0,879 %, vista 0,487 %, pila 0,868 %); la
primera repetición dio lupa 1,006 % por fondo cambiante entre
capturas. Las palancas no cambian píxeles (mismos buffers).

## NO VERIFICADO / pendiente

### Q1: cierre NO VERIFICADA

Último par alternado, con OpenCode en primer plano y el cursor en
`(1103,548)` fuera del Dock al inicio y al final de ambas ventanas:

| Binario | s | Private MiB | WS MiB | Handles | GDI/USER | Hilos | CPU equipo / 1 núcleo | Módulos |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `0c5e2b3` recompilado | 181,03 | 9,24 | 31,56 | 367 | 50/9 | 7 | 0,006 % / 0,052 % | 61 |
| HEAD (`f50bac1`, mismo código que `795788c`) | 180,59 | 9,34 | 31,38 | 361 | 50/10 | 6 | 0,014 % / 0,112 % | 58 |

**No reproducida en código; probablemente entorno o protocolo (no
demostrado).** Los dos extremos coinciden dentro del ruido tanto en el
par final como en las corridas anteriores, aunque el consumo de ambas
versiones cambió entre tandas. Se cierra Q1 sin atribuir un commit
culpable ni introducir un ajuste de rendimiento infundado. La retirada
de tres importaciones en `453c5e5` sí está confirmada en PE.

| Variable | Registro de 7,67 MiB | Último par |
|---|---|---|
| Ejecutable de `0c5e2b3` | SHA-256 `B01BF360…9ACA` | Recompilado, SHA-256 `47228469…20C7B` |
| Ventana y primer plano | 3 × 60 s; primer plano no registrado | 180 s por versión; OpenCode |
| Módulos | Referencia de 49 módulos sin DXGI/D3D11; el inventario dice Dock solo y no conserva lista exacta asociada a los 7,67 MiB | 61 en `0c5e2b3`; 58 en HEAD, sin `d3d11.dll`, `dxgi.dll` ni `PSAPI.DLL` |
| Windows | Compilación no registrada | Windows 11 Pro `26300.10251` |
| Controlador | Versión no registrada | Intel Iris Xe `32.0.101.7088` |
| Configuración | `Isla=1`; no se conservó el `config.ini` exacto | `MenuBar=1`, `Isla=1`, `HideTaskbar=1`, `AppNap=0`, `DesktopMenu=0`, `Diagnostico=0`; sin carpeta `Apps` sembrada |
| Cursor | Posición no registrada | `(1103,548)`, fuera del Dock en ambos extremos |

Se mantiene **7,77 MiB como techo histórico**, sin declarar que se
cumpla. El presupuesto de COMPLETO sigue pendiente de medición.
Resultados en `%TEMP%\opencode\Q1-20261216-202644\repro`, subcarpetas
`par-final-1` de ambas revisiones.

- **Q1, reanudación en escritorio activo:** tres ventanas válidas
  con OpenCode en primer plano. Una cuarta (`f50bac1`, corrida 2)
  se descartó porque falló la guarda de `visual-diff.ps1` al terminar.
  CPU acumulada de la ventana, normalizada al equipo y a un núcleo:

  | Revisión / corrida | Private MiB | WS MiB | Handles | GDI/USER | Hilos | CPU equipo / 1 núcleo | Módulos |
  |---|---:|---:|---:|---:|---:|---:|---:|
  | `0c5e2b3` / 1 | 10,89 | 33,40 | 366 | 50/9 | 6 | 1,143 % / 9,142 % | 61 |
  | `f50bac1` / 1 | 10,89 | 34,59 | 365 | 50/10 | 7 | 1,125 % / 9,002 % | 58 |
  | `0c5e2b3` / 2 | 10,94 | 34,18 | 366 | 50/9 | 7 | 1,166 % / 9,325 % | 61 |

  En estas tres ventanas el BASE recompilado ya ronda 10,9 MiB y
  1,1 % de CPU del equipo. No se reprodujo el salto histórico
  de 7,67 MiB / 0 % entre los extremos. Son resultados parciales:
  faltan corridas y medir los puntos intermedios seleccionados.
  HEAD cargó tres DLL menos (`d3d11`, `dxgi`, `PSAPI`). En las
  tablas de importación PE, las tres están en `8f3ac59` y desaparecen
  en su sucesor `453c5e5`, que separó el arnés. Falta verificar las
  listas de módulos de ese par en ejecución.
- **Q1 (continuación de 2.0): NO VERIFICADA.** Se compilaron las
  19 revisiones de `0c5e2b3` a `f50bac1` seleccionadas para la
  bisección. Los hashes de los ejecutables coinciden antes y después
  del escaneo estático de Defender (sin detecciones nuevas); están en
  `%TEMP%\opencode\Q1-20261216-202644\repro\escaneados.txt`.
  WTS confirmó sesión bloqueada antes del primer intento.
  No se cerró la regresión ni se cambió el techo. Se conservan
  el objetivo de BASE ≤10 MiB y la meta de medir COMPLETO antes de
  proponer su presupuesto.
- Desglose por componente medido directamente (ETW/heap snapshot): no
  hecho; la tabla superior mezcla medidas A/B con tamaños teóricos.
- Efecto de `--trim` (vaciar cachés) sobre Private: se medirá con el
  runtime de la Ola 0.
- Repo completo (Dock+MenuBar+Isla+servicios) en reposo: medido como
  agregado en el proceso único (arriba, 16/12/2026); sigue sin
  desglose por componente (ETW/heap snapshot).
- Windows 10, multimonitor y DPI mixto: NO VERIFICADO.

## Widgets de escritorio: BASE y COMPLETO (18/12/2026)

Binario release GNU `MacDock.exe` 1 801 728 B SHA-256
`4F8AFD99EF6E168D27C7CDB66859D87059AC26BBA37DA0191E099A83C8235683`,
medido con `tools\medir.ps1` (agregado de todos los procesos `MacDock`,
mediana de 60 muestras de 1 s × 3 corridas, `--datos` bajo
`%TEMP%\opencode\WIDGET3`). Configuración base: `MenuBar=1`, `Isla=1`,
`HideTaskbar=0`, `DesktopMenu=0`, `Diagnostico=0`, `AppNap=0`. Los
widgets se activan con `WidgetReloj`, `WidgetCalendario` y
`WidgetBateria` a `1,<cristal>,1,1,95,0,1` (cristal 0 = Static,
2 = Live). Sin exclusiones para cumplir ningún umbral.

| Estado | Private | WS | WS privado | CPU | Handles | GDI/USER |
|---|---:|---:|---:|---:|---:|---:|
| BASE (sin widgets) | **9,52 MiB** | 32,27 MiB | 9,52 MiB | 0,000 % | 375 | 50/11 |
| COMPLETO, widgets Static | **10,63 MiB** | 34,49 MiB | 10,63 MiB | 0,000 % | 373 | 56/16 |
| COMPLETO, widgets Live | **10,79 MiB** | 38,64 MiB | 10,79 MiB | 0,000 % | 377 | 56/17 |

- Incremento de los tres widgets: **+1,11 MiB** Private en Static y
  **+1,27 MiB** en Live; WS +2,22 y +6,37 MiB; GDI +6, USER +5/+6,
  handles -2/+2.
- Mediana de CPU 0,000 %; los máximos de muestra fueron 0,194-0,195 %
  (cuantización de `GetProcessTimes`).
- Corridas definitivas: `mem-base2.txt`, `mem-widgets2.txt` y
  `mem-widgets-live2.txt` en `%TEMP%\opencode\WIDGET3`. Detalle de la
  auditoría y de la fidelidad pendiente en `docs\RUST-WIDGETS.md`.

## Cristal del Dock durante la lupa

Medición en primer plano con `MACDOCK_TEST_DOCK_WINDOW=1` y
`MACDOCK_TEST_DOCK_GLASS_BENCH=1`, arnés dev GNU x64, DPI 120, lupa 1,8×.
Los ensayos usaron `Vidrio.Dock=1,65,50,0` para Static y el primer campo
`2` o `3` para Frosted o Live. Se midieron 120 posiciones por perfil
con el mismo barrido y una pausa de 16 ms entre pasos, excluida del
tiempo indicado. Antes de usar cada ejecutable, se escaneó su ruta
exacta y se comprobó su SHA-256.

| Perfil | Antes p50 / p95 / máx. (ms) | Después p50 / p95 / máx. (ms) | Capturas / desenfoques durante el barrido |
|---|---:|---:|---:|
| Static | 12,81 / 15,88 / 22,63 | 6,54 / 8,49 / 10,37 | 0 / 0 → 0 / 0 |
| Frosted | 24,13 / 26,38 / 43,04 | 13,16 / 14,99 / 21,43 | 19 / 16 → 0 / 0 |
| Live | 24,44 / 34,28 / 44,41 | 13,21 / 14,91 / 16,45 | 18 / 10 → 0 / 0 |

Al cambiar el rectángulo de la barra, `Layer::tick_profile` descartaba
el fondo y pedía otro. El Dock pintaba una vez por el movimiento y otra
al invalidarse el cristal: 240 pinturas para 120 pasos en Frosted y Live.
El trabajador acumuló 212/305 ms de captura y 20/11 ms de desenfoque
(Frosted/Live); esos tiempos corren en otro hilo y no se suman al tiempo
por paso. Tras el ajuste hay 120 pinturas por perfil. El Dock conserva
el fondo mientras la lupa está activa, y al salir solicita uno nuevo:
Frosted hizo una captura; Live hizo dos sondas y reutilizó el fondo.
Mientras el fondo está congelado, el Dock comprueba el puntero cada
50 ms para detectar salidas sin mensaje de ratón. Esa espera deja de
aplicarse al salir.

La composición del fondo copia solo la banda ocupada y lee de GDI+
solo las dos tapas. El buffer de la banda se reutiliza; el bitmap
temporal de las tapas sigue siendo por fotograma. La limpieza y
presentación de la superficie siguen siendo completas para retirar
iconos y etiquetas de su posición previa. La pintura completa p95
quedó en 8,27/14,70/14,70 ms; incluye dibujo de iconos y cristal.
Las 49 entradas GDI se mantuvieron en los tres perfiles.

La repetición instrumentada dio p95 de 8,68/14,60/14,51 ms para el
paso completo. Desglose p50/p95 en ms, por pintura:

| Tramo | Static | Frosted | Live |
|---|---:|---:|---:|
| Recomponer banda y tapas (incluye asignación) | 1,50 / 2,43 | 1,48 / 1,59 | 1,48 / 1,63 |
| Crear el bitmap de tapas, una vez por pintura | 0,19 / 0,27 | 0,20 / 0,22 | 0,20 / 0,21 |
| Dibujar cristal y tinte con GDI+ | — | 6,73 / 7,11 | 6,73 / 6,99 |

El resto de la pintura incluye la limpieza, el layout, iconos y texto;
la tabla no suma percentiles ni separa cada asignación interna de GDI+.

El arnés exige una pintura por paso y cero solicitudes, capturas o
desenfoques durante los 120 pasos. También comprueba que al salir
Frosted y Live vuelvan a solicitar una actualización.

En reposo Live, con el puntero fuera y el Dock en primer plano,
`tools/medir.ps1` tomó tres ventanas de 60 s por versión. CPU agregada
sobre todo el equipo: 0,005370 % antes y 0,005378 % después. Mediana de
Private: 11,21 → 8,98 MiB. Mediana de handles: 387 en ambas; GDI: 49.
La prueba A/B del fondo Static a 100 % obtuvo los mismos hashes de
píxeles en las dos versiones: `18cb566dde1646ca` en claro y
`e0dadd0760b76f81` en oscuro.

### Lanzador, Centro y selector de volumen

`MACDOCK_TEST_GLASS_PANELS=1` abre las tres ventanas en el arnés aislado.
Compara 120 intervalos de 16 ms sin entrada con 120 movimientos de
ratón por ventana, sin clics ni cambios de volumen. El selector es el
anclado al icono, con una aplicación de prueba sin sesión de audio.

| Ventana | Static | Frosted | Live |
|---|---:|---:|---:|
| Lanzador | Sin repintado | Sin repintado | Sin repintado |
| Centro (Cápsulas) | 7,14 / 8,85 / 8,89 ms | 7,66 / 8,83 / 8,85 ms | 6,89 / 8,48 / 8,58 ms |
| Selector | Sin repintado | Sin repintado | Sin repintado |

El Centro hizo 23 pinturas por perfil (p50/p95/máximo en la tabla).
Ninguna ventana capturó ni desenfocó durante el barrido. Frosted
capturó al abrir; Live hizo dos sondas por ventana en el barrido,
frente a 3/4/3 en reposo. El rectángulo de captura se mantiene fijo
durante el hover en las tres ventanas. El Lanzador y el selector
anclado tampoco invalidan su pintura por mover el cursor sin arrastrar.
No se requirieron cambios de comportamiento en esos paneles.

Resultados del arnés en `%TEMP%\opencode`:

| Caso | Carpeta |
|---|---|
| Dock antes, después y repetición instrumentada | `hover-Hover-20261222-084544-102`, `hover-Hover-20261222-084958-676`, `hover-Hover-20261222-090839-207` |
| Tres paneles | `hover-Paneles-20261222-085635-195` |
| Reposo Live A/B | `macdock-cristal-ab\medicion-20261222-090036-196` |

### Validación dev

`cargo fmt --all --check` y Clippy (`--workspace --all-targets
--all-features -- -D warnings`) aprobados. Pasaron 364 pruebas
unitarias sin arnés y 364 con `test-harness` (15 binarios por variante),
y 60 ciclos de escritorio con cero fallos. La prueba de audio leyó
volumen general al 100 %, sin silenciar, antes y después.

Los 39 SHA-256 de `src\*.cs` coinciden con el inventario previo.
Defender no registró alertas nuevas durante esta validación.
Carpetas: `hover-Unitarias-20261222-090949-921`,
`hover-UnitariasArnes-20261222-091111-399` y
`hover-Ciclos-20261222-091223-530`.

### Diferencias visuales entre perfiles

Static conserva el fondo propio de cada superficie y no pide capturas.
Frosted suaviza más los detalles y reduce la saturación de la captura.
Live conserva más detalle, usa menos tinte en las superficies dibujadas
por el motor común y sigue los cambios del fondo. La vista previa de
Ajustes usa ese mismo tratamiento sobre un fondo de muestra.

Los dos selectores de perfil del Centro y el Lanzador comparten ahora
el mismo ajuste efectivo. Antes, un valor explícito de `Vidrio.*` podía
ignorar lo que se elegía en la sección propia del panel. Al cambiar
cualquiera de los dos selectores, se actualiza el otro y la elección
persiste al volver a abrir Ajustes.

El Lanzador y el Centro vuelven a intentar la captura inicial en
Frosted si falla, y conservan el último fondo válido si falla una
actualización. En Live, una sonda no disponible permite una captura
completa con intervalo de un segundo. El Dock sigue actualizando Live
al pasar el ratón si la lupa está a 1×.

Validación en Windows 11 (DPI 120): los tres perfiles produjeron
píxeles distintos en la vista previa, en claro y oscuro. El Dock dio
8,50 / 15,83 / 15,62 ms de p95 para Static / Frosted / Live, con cero
capturas durante 120 pasos de lupa. El mismo ejecutable de escritorio
completó el barrido de los tres paneles y 60 ciclos sin fallos. Pasaron
`fmt`, Clippy `-D warnings` y 366 unitarias por variante. La segunda
ejecución de ciclos fue interrumpida por el límite del proceso de
validación; el SHA-256 coincidía con el ejecutable de la corrida completa.

El registro de Windows conserva fallos históricos `0xc0000409` y
`0xe0464645`; no registró uno nuevo de MacDock durante esta ronda.
Defender tampoco registró nuevas detecciones. Se retiró el target
temporal de compilación: 466,6 MiB recuperados en C:.

## Ronda v8

### Vista previa del Dock

`PreviewHit` en `src/Dock.cs` exige que la aplicación esté en ejecución.
Rust armaba la espera de 400 ms también para iconos sin ventanas. Ahora
`preview_target` comprueba `running`, el mismo estado que alimenta el
indicador del Dock.

El caso `VistaPreviaDock` usa el mismo punto del icono en ambos estados,
sin lanzar la aplicación ni mover el puntero. Falló antes del cambio
(`validar-rust-20261222-175926-834`, salida 1) y pasó después
(`validar-rust-20261222-180012-404`). Se escanearon ambos arneses por su
ruta exacta antes de ejecutarlos.

- Antes: `490CB9C703328D1CCB5C9C23462B5700C125B5018BF052EA9A13A91C1C90FD30`.
- Después: `387E7EA26C99B3CA705B0CEB3786F66AFA175779D5013438F21D6706B1CE22BB`.

### Auditoría funcional

Se compararon las rutas de `src/Dock.cs` con `rust/crates/macdock-app/src/dock_window.rs`.
Las pruebas citadas acreditan los casos que ejercitan; las acciones sobre
el escritorio del usuario quedan fuera de la validación.

| Función en C# | Ruta en Rust | Evidencia y diferencia pendiente |
|---|---|---|
| `OnMouseDown` / `OnMouseUp` / `Activate` | `WM_LBUTTONDOWN/UP`, `activate` | Conserva el icono de la pulsación aunque se mueva con la lupa y limita la distancia al soltar. El arnés existente `CLOCK_SLIP` cubre el caso del reloj; no se repitió. Abrir o enfocar aplicaciones reales y cerrar la vista previa en la pulsación quedan sin verificar. |
| `OnMouseMove` / `SaveOrder` / `OnDragDrop` | `move_pin`, `save_order`, `plan_dock_drop` | `dock_drag_reorders_only_pinned_entries` comprueba el reordenado entre anclas y `dock_drop_pins_only_application_files` los tipos admitidos. El arrastre físico y la persistencia después de soltar fuera del Dock quedan sin comprobar. |
| `TrackPreview` / `PreviewHit` / `PreviewBlocked` | `preview_target`, `open_preview`, `burst_loop_inner` | Corregida la elegibilidad de aplicaciones sin ventanas. La geometría de una y más de cuatro miniaturas tiene pruebas. Rust conserva 400 ms también al cambiar de icono; C# usa 120 ms si ya hay una vista. El corredor al panel, el foco, la bandeja y el cierre al pulsar no tienen la misma cobertura de condiciones que el original. |
| `BuildDockMenu` / `ShowMenu` | `build_menu_items`, `open_menu_window` | Rust lista las ventanas y acciones en el mismo plano. C# agrupa «Ventanas abiertas» y «Opciones». El menú real y su navegación quedan sin verificar. |
| `ToggleStack` / `TogglePeripherals` / `OpenLauncher` | `activate`, `open_stack_window`, bucle de ventanas propias | Pruebas existentes de grupos, menú de pila y rueda del Finder; `WinTap` prueba la ruta aislada al Lanzador. Quedan pendientes el foco de la pila, hardware de periféricos y los accesos reales. |
| `FastTick` / `EdgeTick` / `RefreshDisplay` | `burst_loop_inner`, `show_dock`, `hide_dock`, `hide_fullscreen`, `WM_DPICHANGED` | `Ticks` registró 60 ciclos, con 30 actualizaciones de reloj y 30 de hover. La escala del banco se simula; no prueba la transición DPI real, las esquinas ni la convivencia con la barra de tareas. |
| Volumen por aplicación | `WM_MOUSEWHEEL`, `app_volume_target`, `queue_app_volume`, `VolumePopup` | Rueda acotada al rectángulo del icono y al destino identificado; menú y rueda usan el mismo selector. `0105c91` prueba aislamiento con sesiones propias. Se midió el reposo con el selector abierto; no se alteró el volumen general. |

### Pendientes de v5 y del tramo de cristal v7

| Punto | Estado en v8 |
|---|---|
| Carpetas conocidas, Explorer y Finder (v5 1, 2 y 11) | Conservadas las pruebas de rutas redirigidas y de 0/1/2 ventanas (`2f8e9fe`, `3a6dfe6`), la rueda aislada de Finder y la prueba por atributos (`bd48b4c`). Indicador real y archivos a demanda de OneDrive: **NO VERIFICADOS**. |
| Medios, animaciones, Isla, ojos y reproductor (v5 3–7 y 13) | `b7e7667`, `44d07ec`, `4807163`, `13d40f4`, `92bfc42`, `eed4ec1`, `2332d33` y `bc935b9` ya contienen las correcciones y pruebas aisladas. Quedan la cadencia y los recursos de las animaciones en escritorio, GSMTC y PCM reales, Win+D/Peek y DPI físico. |
| Cristal (v5 8, v7) | `e0a8068` cubre el primer fotograma; `7278e3a` corrige perfiles, sincronización de Ajustes y recuperación de captura. Los resultados de Lanzador, Centro y selector ya están en este documento. La meta de tiempo del Dock se revisa con el banco por escala. La fidelidad con fondo real sigue **NO VERIFICADA**. |
| Ajustes, Centro y barra (v5 9–11) | `67c3f87`, `21beeba` y `52e960e`: pruebas de ajustes, lectura pasiva de barra y estados del mezclador. La continuación v5 ya midió cero pinturas e invalidaciones del Centro en reposo. Parpadeo, visibilidad real de la barra y proveedor real de audio quedan abiertos. |
| CPU de COMPLETO, documentación y calidad (v5 12 y 14–16) | Se conservan las series históricas de COMPLETO. La medición del selector corresponde a su perfil aislado y no sustituye esas cifras. La auditoría de esta ronda usa solo arneses dev. |
| Arranque de BASE, anotado en `RUST-PROGRESO.md` | `setup_dock` aún hace el barrido inicial PnP. No hay un A/B de Private en el perfil BASE que permita atribuirle una mejora; se conserva el comportamiento. |

### Selector de volumen abierto en reposo

`9be2d52` aumenta a un segundo el sondeo sin interacción y respeta los
plazos del cristal. Conserva 40 ms durante el uso y 16 ms durante una
transición o el suavizado. Dos arneses aislados en primer plano,
36 muestras cada 5 s agrupadas en tres ventanas de 60 s:

| Estado | CPU del equipo | CPU de un núcleo | Private mediana | Handles / GDI medianos |
|---|---:|---:|---:|---:|
| Cerrado, referencia previa | 0,0961 % | 0,769 % | — | — |
| Abierto, antes (206,13 s) | 0,5941 % | 4,753 % | 14,62 MiB | 458 / 63 |
| Abierto, después (202,92 s) | 0,1261 % | 1,009 % | 14,15 MiB | 457 / 63 |

El selector abierto consume un 79 % menos CPU en esta comparación.
Aún queda 0,0300 pp por encima de la referencia cerrada; la diferencia
de 0,47 MiB en Private queda dentro del ruido. Informes conservados en
`%TEMP%\opencode\v8-medir-selector-{antes,1000}.log`.

### Lupa por escala

`tools\validar-rust.ps1 -CasoArnes LupaDpi` usa un arnés dev escaneado
por ruta exacta y 120 pasos de lupa a 1,8× por perfil. La escala se aplica al
Dock de prueba; el DPI de Windows sigue en 120. Cada fila muestra el
p95 del paso completo en milisegundos y la meta es ≤6,9 ms.

| Escala (DPI simulado) | Static | Frosted | Live |
|---|---:|---:|---:|
| 100 % (96) | **6,77** | 11,62 | 10,98 |
| 125 % (120) | 10,36 | 16,43 | 15,68 |
| 150 % (144) | 10,53 | 21,79 | 20,29 |
| 200 % (192) | 19,53 | 44,28 | 38,63 |

Solo Static al 100 % cumple en esta corrida. Referencia previa al
125 %: 8,50 / 15,83 / 15,62 ms; esta matriz amplía la medición y
no cambia el dibujado del producto. En las 12 combinaciones hubo
exactamente una pintura por paso, cero solicitudes, sondas, capturas y
desenfoques durante la lupa y 49 → 49 objetos GDI. Frosted capturó al
salir; Live hizo dos sondas y reutilizó el fondo.

A 200 %, dibujar el cristal en GDI+ da 23,67 ms de p95 en Frosted
y 18,58 ms en Live. Crear el bitmap de las tapas solo da 0,42–0,46 ms.
Eliminar esa asignación no cerraría la diferencia; no se cambió la
composición. La meta y el DPI físico a las demás escalas siguen sin
acreditarse. Informes `hover-cristal.txt` en
`%TEMP%\opencode\validar-rust-20261222-180128-951`.

### Puerta de calidad dev

| Comprobación | Evidencia |
|---|---|
| Formato y Clippy | `cargo fmt --all --check` y `cargo clippy --workspace --all-targets --all-features -- -D warnings`: aprobados. Cargo avisa de que `main.rs` se comparte entre aplicación y arnés. |
| Unitarias | 367 aprobadas en cada variante final, con y sin `test-harness`, en 15 binarios escaneados por variante. Incluyen `idle_wake_keeps_glass_deadline_and_caps_idle_poll`. Informes `v8-unitarias-final-normal.log` y `v8-unitarias-final-arnes.log` bajo `%TEMP%\opencode`. |
| C# y entregas | 39 de 39 SHA-256 de `src\*.cs` coinciden con el inventario de entrada; sin cambios de Git desde `05387d2` en C# ni en directorios de paquetes. |
| Detecciones admitidas | `05387d2`: la guarda compara los `DetectionID` con los doce exactos del [inventario](RUST-DETECCION-DEFENDER.md). El test de la guarda acepta el conocido y detiene el nuevo. Verificación final: 12 eventos conocidos, 0 desconocidos y 3 registros de amenaza inactivos. |

El primer `-SoloArnes` (`validar-rust-20261222-180759-677`) verificó
las 60 ventanas del Finder y falló al borrar su carpeta de prueba
inmediatamente después. `6073eb1` lleva ese borrado al final del arnés
y registra el error del sistema si persiste. El segundo lote
(`validar-rust-20261222-181055-171`) completó 60 ciclos por grupo
(120 del Centro), con cero fallos y cero cierres `0xE0464645`. También
pasaron Cesión, Ticks (`60/30/30`) y WinTap.

Ese lote se detuvo después en Ajustes: la ciudad quedaba fuera de
las filas que el arnés buscaba a 125 %. `a86cd3b` localiza la ciudad
en los resultados de búsqueda y envía los mensajes directamente a su
propia ventana. El caso aislado pasó en
`validar-rust-20261222-181630-501`: guardó `Madrid`, comprobó el alias
`Nuevo` y luego ocultó el periférico, que se representa con un alias vacío.
También pasaron por separado Descargas (`validar-rust-20261222-181714-018`)
y FinderRueda (`validar-rust-20261222-181742-672`). Los tres usaron el
mismo arnés escaneado: `54B4BAF145D9A496FA9FA708711354DC27C5E3B6737036C13AF2EFD2F3C822FF`.

**NO VERIFICADA:** paridad visual contra C# en el escritorio;
interacción real con menús, miniaturas, aplicaciones y barra de tareas;
Win+D/Peek; Windows 10, varios monitores, DPI físico y 144 Hz; Bluetooth
y otros periféricos reales; GSMTC, PCM y volumen en sesiones ajenas;
archivos a demanda de OneDrive; energía, arranque e instalación reales.
Los límites visuales anteriores están en
[PUERTAS-PENDIENTES.md](PUERTAS-PENDIENTES.md).

### Espacio

Se retiraron 76 rutas propias inventariadas antes de borrar: `v8-target`
y datos de los arneses. El inventario exacto y la medición se conservan
en `%TEMP%\opencode\v8-limpieza.csv` y `v8-limpieza-resultado.json`, junto
con los informes de prueba. El volumen C: pasó de **39 119 142 912** a
**39 736 856 576 bytes libres**: **617 713 664 bytes recuperados**
(589,1 MiB).

Datos ajenos a v8 que se conservaron (tamaños lógicos):

| Ruta | Bytes |
|---|---:|
| `%USERPROFILE%\.cargo\registry` | 1 263 650 347 |
| `%TEMP%\opencode\diagcap` | 298 564 367 |
| `%TEMP%\opencode\validar-rust-20261219-222753-914` | 150 929 904 |
| `%TEMP%\opencode\validar-rust-20261219-223053-007` | 150 814 316 |
| `%TEMP%\opencode\validar-rust-20261219-223537-987` | 150 412 103 |
| `%TEMP%\opencode\validar-rust-20261221-144450-394` | 150 127 693 |

## Ronda v9: fondo del Dock

El DIB de `UpdateLayeredWindow` exige alfa premultiplicado. La
columna cacheada de la barra se copiaba en ARGB directo; las tapas
ya usaban PArgb. En el DIB oscuro a 100 %, los tres perfiles
entregaban `0x1AFEFEFE` en `(37,29)`, por encima de `y=30`, y 246
píxeles casi blancos en ese borde. A 150 % eran 370 por perfil.
`347b773` pinta y lee la columna en PArgb. La misma prueba dejó cero
píxeles inválidos y cero casi blancos arriba de la barra en las 18
combinaciones de perfil, tema y escala.

El primer barrido v9 al 100 % dio p95 de 6,89 / 11,88 / 11,57 ms
(Static / Frosted / Live; v8: 6,77 / 11,62 / 10,98). No se generaron
solicitudes, sondas, capturas ni desenfoques durante la lupa. Al
150 % Static, la banda y tapas dieron 2,68 ms frente a 2,64 ms en v8,
pero el paso completo subió de 10,53 a 13,00 ms en esta corrida.
La repetición dio 11,35 ms para el paso y 2,52 ms en la banda y
tapas. A 100 % repitió 7,07 / 11,94 / 11,68 ms: sin regresión
repetida fuera del margen establecido; el objetivo de 6,9 ms no
se sostuvo. El detalle y la evidencia están en
[RUST-PRUEBAS-FINAL.md](RUST-PRUEBAS-FINAL.md).

Reposo del arnés v9 en primer plano (`tools\medir.ps1`, 3 × 60 s):
BASE, **9,19 MiB** de Private, **0,0000 %** de CPU del equipo en
204,78 s y 66 módulos; COMPLETO, **12,97 MiB**, **0,0831 %** en
194,99 s y 72 módulos. No se observaron marcas de CPU en la serie
BASE. Ambos procesos del arnés cargaron `dxgi.dll` y `d3d11.dll`;
el inventario no permite atribuir esas cargas a la captura.
## Banco de lupa v11: primera variante

Tres pasadas independientes de 120 pasos por escala y perfil. Cada celda
contiene los tres p95 en ms, en orden de ejecución. Datos originales:
`%TEMP%\opencode\validar-rust-20261223-152219-479\**\hover-cristal.txt`.

| Escala | Static | Frosted | Live |
|---|---|---|---|
| 100 % | 6,60 / 6,67 / 7,29 | 6,80 / 6,98 / 6,97 | 7,11 / 6,20 / 8,16 |
| 125 % | 8,70 / 10,92 / 9,10 | 9,61 / 8,36 / 9,21 | 9,11 / 9,05 / 9,98 |
| 150 % | 11,14 / 11,15 / 11,15 | 11,01 / 11,20 / 11,71 | 10,99 / 11,11 / 12,54 |
| 200 % | 22,59 / 18,85 / 18,89 | 21,54 / 19,22 / 21,43 | 18,95 / 18,97 / 19,19 |

| 200 %: perfil y pasada | Repintado | Iconos | Banda y tapas | Presentación |
|---|---:|---:|---:|---:|
| Static 1 | 21,67 | 16,66 | 3,87 | 0,88 |
| Static 2 | 18,12 | 13,98 | 3,28 | 0,76 |
| Static 3 | 18,27 | 14,05 | 3,10 | 0,75 |
| Frosted 1 | 20,61 | 14,85 | 3,58 | 0,83 |
| Frosted 2 | 18,51 | 13,98 | 3,37 | 0,74 |
| Frosted 3 | 20,67 | 15,10 | 3,31 | 0,83 |
| Live 1 | 18,23 | 13,90 | 3,26 | 0,73 |
| Live 2 | 18,25 | 13,95 | 3,50 | 0,72 |
| Live 3 | 18,57 | 14,02 | 3,32 | 0,79 |

Los p95 por fase no son aditivos. Ninguna pasada al 200 % alcanzó
16,7 ms ni 6,9 ms. Las medianas de los p95 (18,89/21,43/18,97 ms)
tampoco mejoraron la referencia v10 (17,59/17,87/18,00 ms). La fase
de presentación costó 0,72–0,88 ms frente a 0,41–0,44 ms en v10.
Se retiró la presentación parcial por filas: requería comparar y
retener otro fotograma completo sin demostrar un ahorro.

### Importaciones del release

`objdump -p` dio las mismas 24 DLL importadas directamente en ambos
candidatos. Entre las gráficas figuran `dwmapi.dll` y `gdiplus.dll`;
`dxgi.dll` y `d3d11.dll` no figuran en la tabla. Los inventarios están
en `%TEMP%\opencode\v11\importaciones-{v10,v11}.txt`. Este recuento
del PE no mide las DLL cargadas durante la ejecución.

## Lupa v11 sin presentación parcial

Tres pasadas de 120 pasos por celda. p95 total, en ms:

| Escala | Static | Frosted | Live |
|---|---|---|---|
| 100 % | 7,08 / 6,65 / 6,50 | 6,82 / 6,61 / 6,74 | 6,84 / 7,17 / 7,10 |
| 125 % | 8,47 / 9,31 / 8,40 | 9,13 / 8,54 / 8,75 | 8,50 / 9,56 / 8,50 |
| 150 % | 10,84 / 11,18 / 10,75 | 11,72 / 10,96 / 10,88 | 10,96 / 10,92 / 11,06 |
| 200 % | 18,24 / 18,40 / 18,19 | 18,69 / 18,68 / 18,72 | 18,36 / 18,70 / 20,10 |

| 200 %: perfil y pasada | Repintado | Iconos | Reescalado | Banda y tapas | Cristal | Presentación |
|---|---:|---:|---:|---:|---:|---:|
| Static 1 | 17,81 | 13,93 | 5,50 | 3,15 | 0,00 | 0,44 |
| Static 2 | 17,99 | 13,89 | 5,50 | 3,27 | 0,00 | 0,42 |
| Static 3 | 17,77 | 13,88 | 5,51 | 3,10 | 0,00 | 0,41 |
| Frosted 1 | 18,32 | 13,96 | 5,51 | 3,14 | 0,11 | 0,40 |
| Frosted 2 | 18,26 | 13,93 | 5,47 | 3,33 | 0,12 | 0,42 |
| Frosted 3 | 18,28 | 13,85 | 5,48 | 3,19 | 0,12 | 0,44 |
| Live 1 | 17,93 | 13,85 | 5,46 | 2,97 | 0,11 | 0,43 |
| Live 2 | 18,31 | 13,84 | 5,49 | 3,33 | 0,12 | 0,41 |
| Live 3 | 19,56 | 14,13 | 5,61 | 3,99 | 0,23 | 0,44 |

Al 200 %, la presentación volvió a 0,40–0,44 ms. El reescalado de
iconos dio 5,46–5,61 ms y el cristal cacheado 0,11–0,23 ms en
Frosted/Live. Las medianas totales (18,24/18,69/18,70 ms) quedaron
dentro de ±20 % de v10 y
no demuestran una mejora. **FAIL** para 16,7 ms y 6,9 ms al 200 %.
Informes: `%TEMP%\opencode\validar-rust-20261223-154255-640\**\hover-cristal.txt`.

## Reposo del release v11

| Perfil y corrida | Private: 3 medianas de 60 s (MiB) | Mediana | CPU máquina | CPU un núcleo | Ventana CPU | DLL |
|---|---|---:|---:|---:|---:|---:|
| BASE 1 | 9,08 / 8,945 / 8,87 | 8,945 | 0,000 % | 0,000 % | 205,34 s | 62 |
| BASE 2 | 9,50 / 9,315 / 9,23 | 9,315 | 0,000 % | 0,000 % | 203,31 s | 63 |
| COMPLETO 1 | 13,04 / 13,21 / 13,27 | 13,21 | 0,434 % | 3,472 % | 193,97 s | 69 |
| COMPLETO 2 | 12,99 / 12,97 / 13,00 | 12,99 | 0,463 % | 3,705 % | 194,01 s | 69 |

BASE: 393,5 y 391,5 handles (medianas), 49 GDI y 17 USER en ambas
corridas. COMPLETO: 444 handles, 61 GDI y 26 USER en ambas. Working
Set como referencia: 35,22/32,98 MiB en BASE y 52,19/52,18 MiB
en COMPLETO. No hubo muestras de GPU comprometida (0/36 por corrida).
**FAIL:** COMPLETO superó el límite de 0,1 % de CPU en las dos corridas.
No hay una medición v10 con foco estable con la que atribuir ese coste
a un cambio de v11.

Las siete DLL adicionales de COMPLETO fueron `AUDIOSES.DLL`,
`MMDevApi.dll`, `netprofm.dll`, `npmproxy.dll`,
`OneCoreUAPCommonProxyStub.dll`, `TextShaping.dll` y
`Windows.Media.MediaControl.dll`. Los inventarios no contienen
`d3d11.dll` ni `dxgi.dll`. Informes:
`%TEMP%\opencode\v11\reposo-v11\medicion-release-20261223-154729-136`
y `medicion-release-20261223-164814-246`.
## Ronda v16: portable extraído

Tres procesos por perfil, en primer plano, sin reproducción externa activa. Cada resultado de Private Bytes es la mediana de las tres medianas de 60 s del mismo proceso. CPU como porcentaje de todos los procesadores lógicos.

| Perfil | Private MiB, por ventana | CPU %, por ventana | Estado |
|---|---|---|---|
| BASE | 9,295 / 9,350 / 9,280 | 0,000 / 0,000 / 0,000 | PASS (≤10 MiB; CPU cero) |
| COMPLETO | 15,890 / 16,420 / 15,975 | 0,15930 / 0,16433 / 0,14906 | FAIL (≤13,5 MiB; ≤0,1 %) |

En las dos primeras ventanas COMPLETO, el hilo más antiguo acumuló 2 234 y 2 281 ms de CPU. Los CSV no traen nombres de hilos ni atribuyen el tiempo a una tarea. Evidencia: `%TEMP%\opencode\v16\reposo-{1,2,3}\medicion-release-*`.

Modo juego, con el mismo EXE y la configuración BASE más `ModoJuego=2`: **9,285 MiB, 0,000 % de CPU en 204,09 s** con carga GDI/CPU separada. La mediana BASE fue 9,295 MiB; los 0,010 MiB de diferencia no demuestran ahorro. Evidencia: `%TEMP%\opencode\v16\reposo-juego` y `%TEMP%\opencode\v16\reposo-juego-carga\fotogramas.txt`.
