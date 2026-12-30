# Almacenamiento de las rondas Rust

## Ronda v30

| Punto | Bytes libres en C: |
|---|---:|
| Entrada | 34 724 065 280 |
| Arneses de desarrollo y release compilados | 33 049 944 064 |
| Antes de limpiar, mínimo observado | 33 000 083 456 |
| Cierre, después de 120 s | 34 889 326 592 |

Saldo: **+165 261 312 B**. Son lecturas de espacio libre del
volumen; incluyen actividad ajena al proyecto. Se retiraron el
destino `macdock-v30-target`, copias de ejecutables de prueba y
extracciones regenerables. Se preservaron los ZIP de evaluación,
`fuente.zip`, los manifiestos, los resultados, las diferencias
de instrumentación, el respaldo v26 y las guías previas.
Registros: `%TEMP%\opencode\v30\entrada.json`, `disco-arneses.json`,
`disco-antes-de-limpiar.json` y `cierre.json`.

El cotejo final confirmó los 39 C#, 12 archivos publicados y 10
archivos del respaldo v26. Defender estaba activo, con firmas
`1.469.1.0`: 10 IDs observados de 14 admitidos, cero nuevos.
No quedaron procesos MacDock de prueba.

La prueba de Espacio y los seis lotes Win registraron el mismo
rectángulo de área de trabajo antes y después. No se operó un
icono de bandeja ajeno ni se cambió el volumen maestro, brillo o
silencio. La prueba `TaskbarCreated` solo entregó el mensaje al
HWND propio con integración desactivada; el reinicio real de
Explorer y la restauración física de su bandeja quedan sin verificar.

## Ronda v29

| Punto | Bytes libres en C: |
|---|---:|
| Entrada | 34 389 643 264 |
| Arnés de costes compilado | 34 029 281 280 |
| Antes de limpiar, mínimo observado | 33 974 816 768 |
| Tras limpiar | 34 363 727 872 |
| 120 s después | 34 363 056 128 |

El saldo final es de **26 587 136 B menos** que a la entrada
(25,36 MiB). Se retiraron el `macdock-v29-target`, la fuente
temporal del arnés, la copia ejecutable de la muestra y las
copias de preparación de la publicación. Se conservaron el
respaldo v26, el candidato exacto v28, los respaldos anteriores,
las evidencias y las cachés reutilizables. Registros:
`%TEMP%\opencode\v29\entrada.json`, `disco-peak.json`,
`disco-previo-limpieza.json`, `limpieza.json` y `cierre.json`.

## Ronda v27

Se preservan los respaldos `RUST-prev-v21` y `RUST-prev-v23` bajo
`%TEMP%\opencode`. El segundo contiene los diez archivos sustituidos
y el manifiesto verificado registrado en [RUST-RELEASE](RUST-RELEASE.md#ronda-v27-v26-publicada).
El respaldo de los textos y LEEME anteriores quedó en
`%TEMP%\opencode\README-prev`.

## Ronda v26

Entrada: 38 577 664 000 B libres con `(Get-PSDrive C).Free`.
Se reutilizó `%TEMP%\opencode\macdock-rust-target`. El árbol exportado
para las puertas y las extracciones de los ZIP se crearon bajo
`%TEMP%\opencode\v26`; el candidato se conserva en la carpeta de v25.
`README-prev` conserva los tres textos sueltos existentes y los dos
LEEME de los ZIP publicados. Los cinco respaldos se cotejaron por
SHA-256 contra sus originales.
El mínimo registrado fue de 37 994 934 272 B libres. Con las
compilaciones terminadas se retiraron cinco rutas regenerables:
el target compartido, el árbol exportado, su TAR y las dos
extracciones de ZIP. Contenían 1 192 079 398 B según el inventario.
Se conservaron el candidato v25, los respaldos y la evidencia de
ejecución.
Tras 120 s, C: tenía 39 326 912 512 B libres, un saldo de
+749 248 512 B respecto a la entrada. El detalle se guarda en
`%TEMP%\opencode\v26\disco-final-v26.json` y `limpieza-v26.csv`.

## Ronda v25

Entrada: 39 373 271 040 B libres en C: con `(Get-PSDrive C).Free`.
La ronda usa un solo target bajo `%TEMP%\opencode\macdock-rust-target`.
En `%TEMP%\opencode\v25` se conservan el respaldo de los textos
originales, los LEEME extraídos de los dos ZIP publicados y la
evidencia de las pruebas. Las publicaciones v23 conservan sus hashes.
Se retiraron 80 769 043 B del árbol exportado y su TAR, ambos
regenerables. Se conservaron el diff de compilación, los candidatos
y el respaldo v21.
Tras 120 s se midieron 38 568 693 760 B libres, un saldo de
−804 577 280 B respecto a la entrada. El target sigue disponible
para continuar la campaña.

## Ronda v24

Entrada: 39 339 937 792 B libres en C: con `(Get-PSDrive C).Free`.
Respaldo de diez archivos de v21 en `%TEMP%\opencode\RUST-prev-v21`,
cotejado antes de la publicación y conservado. Su manifiesto consta
en [RUST-RELEASE](RUST-RELEASE.md#v23-publicada-en-la-ronda-v24).

## Ronda v23

Entrada: 39 053 635 584 B libres en C:, medidos con
`(Get-PSDrive C).Free`. El inventario de los 30 mayores directorios
se conserva en `%TEMP%\opencode\v23\inventario.csv` (incluye los
restantes). Los mayores fueron `diagcap` (298 564 367 B) y `v15`
(260 409 286 B). `README-prev` ocupaba 46 031 B, el forense v22
260 196 B y su candidato 5 304 113 B. No se localizó
`%TEMP%\opencode\RUST-prev-v21`; no se creó otro respaldo.

El saldo negativo de v22 no pudo atribuirse: no se encontró ningún
archivo de `registry\cache` o `registry\index` con fecha de creación
dentro de aquella ronda. Eso no mide cambios en archivos preexistentes
ni el consumo ajeno al proyecto.

La primera limpieza de v23 retiró 328 854 663 B: 87 salidas
`validar-rust-*` sin cita encontrada (139 164 430 B) y el target
regenerable de `v15\candidato-3b8403b` (189 690 233 B). Registro
`v23\retirados-previos.csv`. Se conservan las evidencias citadas,
los respaldos de README y los forenses.

Las rutas históricas de evidencia v9–v21 se conservan como entradas
relativas a `opencode` dentro de `v23\evidencia-v9-v21.zip`
(`CAF2D58D4D9ABE5901958B98F5373640FBD1650A499D98B68F4E13DC3454824E`).
Se cotejaron 10 967 entradas por SHA-256 contra `SHA256.csv`
antes de retirar sus originales: 364 280 747 B frente a 185 265 406 B
del ZIP. Se retiraron además 21 EXE y ZIP de candidatos superados,
35 683 960 B, tras cotejar sus manifiestos originales, que se
conservan (`v23\retirados-paquetes-previos.csv`).

También se retiraron 117 940 971 B de 15 paquetes Cargo
desempaquetados por v23. Los `.crate` correspondientes se
cotejaron con `Cargo.lock` y siguen en caché. No se atribuyó
crecimiento a archivos nuevos en `registry\cache` o `registry\index`
en esta ronda (`v23\cargo-inventario-v23.json`,
`v23\limpieza-cargo-v23.csv`).

| Momento | Bytes libres en C: |
|---|---:|
| Entrada | 39 053 635 584 |
| Mínimo observado | 37 310 345 216 |
| Antes de la limpieza final | 37 603 082 240 |
| Tras limpiar y esperar 120 s | 39 347 245 056 |
| Saldo | **+293 609 472** |

La última limpieza retiró 1 761 964 037 B de temporales de v23
(target, exportaciones, copias extraídas y archivos de prueba).
Se conservan el candidato, el archivo histórico y la evidencia.
Los 39 archivos C# y los diez publicados de v21 coinciden con
sus hashes previos. Defender: 10 IDs observados de 14 admitidos,
0 nuevos. No quedaron procesos MacDock de prueba.
Inventario y cierre: `v23\retirados-v23.csv` y `v23\salida-v23.json`.

## Ronda v22

Medición con `(Get-PSDrive C).Free`. Se usó un solo target y se lo
retiró al terminar los arneses. El mínimo es el menor valor
muestreado, no un mínimo continuo del disco.

| Momento | Bytes libres en C: |
|---|---:|
| Entrada | 39 199 170 560 |
| Mínimo observado, antes de limpiar | 37 414 871 040 |
| Tras retirar temporales | 38 897 819 648 |
| Tras limpiar también Cargo y esperar 120 s | 39 041 138 688 |
| Saldo final frente a la entrada | −158 031 872 |

**Saldo no superado.** La medida global quedó 150,71 MiB por debajo
de la entrada pese a la retirada de 1 469 374 363 B de archivos.
No se atribuye el consumo restante a un proceso concreto.
La toma de las 12:08:46 UTC−08 está en `v22\espacio-tras-cargo.json`.

Se retiraron 1 351 433 392 B de temporales propios: target, fuentes
exportadas, candidato previo (manifiesto conservado), EXE de medida,
extracciones y capturas no citadas. Se retiraron además 117 940 971 B
de 15 paquetes desempaquetados por esta ronda; sus archivos `.crate`
siguen disponibles y coinciden con `Cargo.lock`. No se encontraron
checkouts de Cargo creados en v22. Inventarios:
`v22\limpieza-v22.csv` y `v22\limpieza-cargo-v22.csv`.

Se conservan el candidato final, `README-prev`, `v22\forense` y
las muestras citadas. Se verificaron los 39 hashes C# y los diez de
v21, más el LEEME publicado. No quedaron procesos propios de prueba.
Defender: cero IDs nuevos; sin eventos MacDock 1000/1001/1002 nuevos
en la consulta de cierre. Evidencia: `%TEMP%\opencode\v22\salida-v22.json`.

## Ronda v21

| Momento | Espacio libre en C: |
|---|---:|
| Entrada registrada | 39 281 221 632 B |
| Tras publicación y limpieza | 39 284 740 096 B |
| Diferencia en ese punto | +3 518 464 B |
| Comprobación posterior, 01:53:10 UTC−08 | 39 278 866 432 B |
| Diferencia posterior | −2 355 200 B |

**Saldo neto final NO SUPERADO.** La ganancia observada al limpiar no
se mantuvo durante la documentación y el commit. No se ha atribuido
el cambio global de disco a un proceso concreto. No se borran evidencias,
el candidato ni respaldos para compensarlo; queda pendiente este
requisito de cierre. La publicación y sus hashes ya estaban verificados.
Registro posterior: `v21\verificacion-final.json`.

Se retiraron 140 953 599 B: 66 copias EXE y dos ZIP regenerables bajo
`%TEMP%\opencode\v21`, previa comprobación de hashes conocidos.
No hubo compilación ni target nuevo. Se conservan todas las muestras,
configuraciones, scripts y logs existentes, el candidato v20 y el
respaldo `RUST-prev-v18` de diez archivos. No se limpiaron datos ajenos.

Inventario de retirada `v21\limpieza-v21.csv`; comprobación de salida
`v21\salida-v21.json`: 39 hashes C# intactos, diez copias v21 y diez
respaldos v18 verificados, cero DetectionID nuevos, cero MacDock
abiertos. El informe de reposo se conserva además en el repositorio.

## Ronda v20

| Momento | Espacio libre en C: |
|---|---:|
| Entrada | 39 328 481 280 B |
| Mínimo observado | 37 892 300 800 B |
| Antes de limpiar | 37 949 132 800 B |
| Salida | 39 332 200 448 B |

Se retiraron **1 399 217 384 B** de archivos y quedaron **3 719 168 B**
(+3,55 MiB) libres respecto a la entrada. La compilación compartió
`target-v20`: 1 216 817 045 B retirados al cierre. Se limpiaron
también las fuentes exportadas, las extracciones, las copias de
medición, los paquetes v19 sustituidos y 117 940 971 B de paquetes
Cargo desempaquetados cuyo `.crate` seguía en caché. No se retiraron
toolchains ni cachés comprimidas.

Se conservaron el candidato v20, los manifiestos de v19, las
muestras y los registros citados. El inventario por subcarpeta de
`%TEMP%\opencode` está en `v20\inventario-salida.csv`; las retiradas,
en `v20\limpieza.csv`. Los 39 hashes de C# y los 10 hashes de v18
publicada coincidieron después de limpiar.

## Ronda v14b

## Ronda v19

| Momento | Espacio libre en C: |
|---|---:|
| Entrada | 39 199 518 720 B |
| Mínimo observado durante las compilaciones | 37 741 694 976 B |
| Antes de limpiar | 37 849 624 576 B |
| Salida | 39 397 294 080 B |

La limpieza retiró 1 555 842 110 B (1 483,77 MiB) de archivos. Quedaron
197 775 360 B (+188,61 MiB) libres respecto a la entrada. Se retiraron
los directorios de compilación temporales, fuentes exportadas, ZIP
extraídos, paquetes sustituidos y 360 cachés de iconos de prueba. Se
retiraron también 117 940 971 B de fuentes desempaquetadas de Cargo,
tras comprobar que cada paquete tenía su `.crate` en `registry\cache`.
No había checkouts de Cargo. Se conservaron el candidato revisado,
los manifiestos, las muestras y los registros de las dos compilaciones.

Evidencia: `%TEMP%\opencode\v19\espacio-final.json`,
`espacio-muestras.csv`, `limpieza.csv`, `inventario-temporal.csv` e
`inventario-temporal-salida.csv`.

## Ronda v14b

Espacio libre en C: al entrar: **39 231 496 192 B**. El inventario
de trabajo está bajo `%TEMP%\opencode\v14`, fuera de los destinos
de publicación.

| Ruta relativa | Archivos | Bytes inventariados |
|---|---:|---:|
| `forense` | 5 | 283 705 |
| `target-check` | 1 448 | 671 949 347 |
| `target-tests` | 394 | 296 328 472 |
| `candidato-final` | 458 | 209 309 486 |

La instantánea se tomó antes del escaneo de los ZIP y de la última
compilación de las suites. En ese momento C: tenía 37 882 519 552 B
libres. Las cifras de carpetas son la suma de tamaños de archivos;
el espacio libre incluye también actividad ajena a la ronda.

Las copias forenses, hashes, informes y paquetes del candidato se
conservan. Los candidatos antiguos quedan fuera de la limpieza
hasta que v14b supere sus pruebas. En esta instantánea no se había
borrado ningún archivo.

## Cierre

Se retiraron únicamente nueve copias de preparación de ZIP,
de `candidato-final/stage-portable` y `stage-instalador`.
Eran archivos regenerables a partir del candidato y sumaban
**5 899 495 B**. Se conservaron los paquetes, sus copias extraídas
y escaneadas, fuentes, cachés, toolchains y evidencia. No se
borraron candidatos v10–v13 porque v14b no superó BASE.

C: tenía **37 347 758 080 B** libres antes de retirar las copias
y **37 353 684 992 B** después: **5 926 912 B** más. Evidencia:
`%TEMP%\opencode\v14\almacenamiento-cierre.json`.

## Ronda v15

C: tenía **37 359 529 984 B** libres al entrar y **35 018 694 656 B**
al cierre de las guardas. **Recuperado: 0 MiB.** La limpieza
condicionada a verificar el candidato no se ejecutó: el reposo
del EXE corregido quedó sin medición por reproducción activa.
Inventario previo en `%TEMP%\opencode\v15\inventario-previo.csv`.

| Ruta inventariada en TEMP | Bytes antes de la decisión | Bytes retirados |
|---|---:|---:|
| `v14\target-check` | 1 034 034 038 | 0 |
| `v14\target-tests` | 392 726 954 | 0 |
| `v15\target-check` | 1 130 541 250 | 0 |
| `v15\target-bisect` | 187 547 905 | 0 |
| `v15\target-bisect-1b61c75` | 189 509 501 | 0 |
| `v10\candidato-final` | 1 975 167 | 0 |
| `v11\candidato-final` | 5 242 432 | 0 |
| `v12\candidato-final` | 5 377 346 | 0 |

Para liberar espacio desde OneDrive, «Liberar espacio» deja los
archivos disponibles en línea. El tamaño lógico inventariado de
`Releases` fue 678 362 B; `dist`, 15 686 B; `prueba`, 0 B. No se
midió cuánto ocupan físicamente. Storage Sense y la Papelera
también permiten recuperar espacio según su configuración y
contenido; sus tamaños no se midieron ni se modificaron.
## Ronda v16

Espacio libre al entrar: **35 204 108 288 B**. Inventario de cierre: `%TEMP%\opencode\v16\inventario-cierre.csv`, con TEMP, carpetas del proyecto, Cargo y rustup. No se encontraron `target` dentro de `rust\` en OneDrive. Los tamaños de las carpetas son lógicos; el espacio libre refleja también actividad del sistema.

La primera limpieza dejó **40 614 354 944 B** libres, desde **34 017 464 320 B**: **6 596 890 624 B** más. Se retiraron **6 659 845 169 B** lógicos.

| Ruta (bajo `%TEMP%\opencode` salvo indicación) | Antes (B) | Después (B) |
|---|---:|---:|
| `macdock-rust-target` | 197 885 524 | 0 |
| `target-v16` | 2 045 173 059 | 0 |
| `v14\target-check` | 1 034 034 038 | 0 |
| `v14\target-tests` | 392 726 954 | 0 |
| `v14\candidato-final\target` | 189 513 410 | 0 |
| `v15\target-check` | 1 130 542 282 | 0 |
| `v15\target-bisect` | 187 547 905 | 0 |
| `v15\target-bisect-1b61c75` | 189 509 501 | 0 |
| `v15\candidato-final\target` | 189 691 254 | 0 |
| `v15\candidato-final\src-copy`, `fuentes.tar` | 9 056 691 | 0 |
| `v15\candidato-final\stage-portable`, `stage-instalador` | 5 956 258 | 0 |
| `v16\fuente-candidato` y su tar | 9 237 990 | 0 |
| `v16\MacDock-Instalador-extraido` | 4 069 908 | 0 |
| EXE y ZIP de los candidatos v10–v12 | 11 942 511 | 0 |
| `%CARGO_HOME%\registry\src` | 1 062 957 884 | 0 |
| `%CARGO_HOME%\git\checkouts` | 0 | 0 |

No existía candidato v13. Se conservaron los informes y manifiestos de los candidatos antiguos, la evidencia forense, los paquetes v16 y v15, las cachés comprimidas de Cargo y las toolchains. Todos los paquetes de `registry\src` tenían su `.crate` en `registry\cache`. Se conservaron los directorios de pruebas históricas y capturas cuya procedencia no quedó acreditada.

Detalle por ruta: `%TEMP%\opencode\v16\almacenamiento-cambios.csv`.

Tras los 30 minutos de Interaction, se retiró `v16\MacDock-Portable-extraido` (**2 042 560 → 0 B**). El volumen pasó de **40 625 741 824** a **40 627 802 112 B** libres (**2 060 288 B** más). Total de los dos intervalos de limpieza: **6 598 950 912 B** de espacio libre recuperado; **6 661 887 729 B** lógicos retirados. Se comprobó `SHA256SUMS.txt` después de borrar el duplicado. Evidencia complementaria: `%TEMP%\opencode\v16\almacenamiento-portable-extraido.json`.

## Ronda v24

Espacio libre en C: al entrar: **39 339 937 792 B**. Punto más bajo
registrado durante la ronda: **39 321 690 112 B** (18 247 680 B menos
que la entrada). Tras retirar los artefactos propios regenerables y
esperar 120 s, el cierre quedó en **39 380 041 728 B** libres:
**+40 103 936 B / +38,25 MiB** de saldo neto frente a la entrada.

| Ruta retirada | Bytes lógicos |
|---|---:|
| 8 copias `copia-*-previo` de `v24` | 10 578 592 |
| `extraidos-171832506` (portable extraído para el humo) | 6 319 104 |
| `toques-release-172812-930\archivos` (fixture de 2 000 archivos) | 22 890 |
| **Total lógico retirado** | **16 920 586** |

Se conservaron la evidencia de los cinco lotes (`toques-*`,
`conductor.ps1`, CSV, JSON y capturas), `README-prev`, `humo`,
`SHA256SUMS.txt`, el candidato v23 verificado en `v23\candidato-final`,
el respaldo v21 en `RUST-prev-v21`, la caché de Cargo y las
toolchains. Antes y después de los 120 s se comprobaron 39 hashes de
`src\*.cs`, las 10 copias publicadas en `dist-rust\` y `Releases-rust\`,
las 10 entradas del respaldo v21 (`SHA256SUMS.txt`
`EACB8359E121D89FE378F4E3C2E78C0C8B906423981E4ADAE903A190784724B8`),
0 procesos MacDock propios vivos y 10 IDs observados de Defender con
**0 nuevos**. No se modificó `dist-rust\` ni `Releases-rust\` ni se
publicó un EXE v24: el código de producto no cambió respecto de
`893191d`, por lo que la Parte C no aplicaba. Evidencia:
`%TEMP%\opencode\v24\salida.json`, `retirados.csv` y `espacio.csv`.

## Ronda v18

Espacio libre en C: al entrar: **39 578 808 320 B**. Punto más bajo (pico de uso durante la compilación release con destino compartido único): **38 673 518 592 B** (~905 MB de pico). Espacio libre al cierre tras limpieza: **39 584 849 920 B** (**+6 041 600 B / +5,76 MiB de ganancia neta** frente a la entrada).

Se usó un único `CARGO_TARGET_DIR` fuera de OneDrive (`%TEMP%\opencode\v18\shared-target`) con `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` y `CARGO_INCREMENTAL=0`.

| Ruta retirada | Bytes lógicos |
|---|---:|
| `%TEMP%\opencode\v18\shared-target` | 789 420 465 |
| `%USERPROFILE%\.cargo\registry\src` | 117 940 971 |
| **Recuperado medido en C:** | **911 331 328 (869,11 MiB)** |

Se conservaron `v18\candidato-final`, las cachés comprimidas `%USERPROFILE%\.cargo\registry\cache`, las toolchains de `.rustup`, `.git`, fuentes, `referencias\`, `README*`, `capturas\` y `Releases-rust\anteriores\`.

### Inventario de solo lectura para el usuario (sin borrados)

| Ruta | Tamaño (MiB) | ¿Seguro para limpiar? | Cómo limpiarla |
|---|---:|---|---|
| `C:\Users\reyes\AppData\Roaming` | 16 685,3 | Revisar por subcarpeta | Inspeccionar cachés de apps; no borrar datos de perfil ni licencias. |
| `C:\Users\reyes\AppData\Local\Temp` | 11 392,9 | Sí (archivos antiguos) | Sensor de almacenamiento de Windows o Liberador de espacio en disco. |
| `C:\Users\reyes\OneDrive` | 7 013,0 | Sí (sin borrar en la nube) | Clic derecho → **Liberar espacio** (deja los archivos solo en línea). |
| `C:\Users\reyes\AppData\Local\Packages` | 2 984,2 | Parcial | Usar Configuración → Aplicaciones instaladas para restablecer/desinstalar apps UWP. |
| `C:\Users\reyes\AppData\Local\Microsoft` | 2 910,2 | Parcial | Cachés de Edge/Teams/Windows mediante Sensor de almacenamiento. |
| `C:\Users\reyes\AppData\Local\BraveSoftware` | 2 903,0 | Parcial (solo caché) | Borrar caché desde la configuración de Brave (no borrar contraseñas/marcadores). |
| `C:\Users\reyes\Downloads` | 1 887,6 | Revisar manualmente | Eliminar instaladores o ZIP ya no necesarios y vaciar la Papelera. |
| `C:\Users\reyes\.rustup` | 1 681,1 | No (toolchains activas) | Conservar para compilar MacDock Rust. |
| `C:\Users\reyes\AppData\Local\npm-cache` | 1 078,3 | Sí | Ejecutar `npm cache clean --force`. |
| `C:\Users\reyes\.cargo\registry\cache` | 128,8 | Conservar | Evita descargas repetidas de Cargo. |
| `C:\Users\reyes\.cache` | 37,1 | Sí (regenerable) | Borrar subcarpetas de herramientas sin uso. |
| `C:\Users\reyes\Documents` | 11,0 | Revisar manualmente | Documentos del usuario. |
| `C:\Users\reyes\.gemini` | 9,9 | No | Datos de conversación/configuración del agente. |
| `C:\Users\reyes\AppData\Local\Docker` | 1,7 | Revisar | `docker system prune` si aplica. |
| `hiberfil.sys`, `pagefile.sys`, `Windows.old`, Delivery Optimization | No presente o no legible | — | Requieren privilegios o no existen en la ruta consultada. |
