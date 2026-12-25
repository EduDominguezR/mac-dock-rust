# Almacenamiento de la ronda Rust v14b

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
