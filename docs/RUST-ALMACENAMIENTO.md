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
