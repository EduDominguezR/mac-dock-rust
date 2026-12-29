# MacDock Rust v34 · cierre de investigación

## A. Veredicto

**v34 no publicada.** Defender puso en cuarentena las dos copias
publicadas de `MacDock.exe` v32 y la copia extraída en v33. Los
ZIP siguen presentes; se trata v32 como señalada. No se restauró
ningún archivo, no se reemplazó v32 y no se publicó v28.

## B. Línea de tiempo

29/12/2026, UTC−08:00. La copia de `%TEMP%` se extrajo en
v33 antes de la primera medición. Se acreditaron cinco arranques
entre 08:37:21 y 08:48:39. El siguiente intento se bloqueó en
`Get-FileHash`, antes del escaneo previo y de un nuevo arranque.

| Detección | Recurso | Cuarentena confirmada |
|---|---|---|
| 08:52:29 | `%TEMP%\opencode\v33\v32-portable\MacDock.exe` | 08:52:53 |
| 09:10:00 | `dist-rust\MacDock.exe` | 09:10:22 |
| 09:10:11 | `Releases-rust\MacDock.exe` | 09:10:38 |

En las dos detecciones de las 09:10 Defender anotó `explorer.exe`
y `FastPath`. No hay un nuevo arranque de MacDock acreditado a
esa hora ni una acción de Explorer que pueda atribuirse a un
comando de la campaña.

## C. Causa investigada

**Sin causa nueva identificada.** Se compararon el v28 del respaldo
verificado y una copia histórica de evaluación de v32, sin alertas
en esas rutas y con sus SHA-256 de publicación. La comparación
leyó las secciones de esas copias; no abrió las rutas en cuarentena.

| Sección PE | Bytes en disco v28 → v32 | Entropía v28 → v32 (bits/byte) |
|---|---:|---:|
| `.text` | 1 611 264 → 1 613 824 | 6,31174 → 6,31316 |
| `.data` | 4 096 → 4 096 | 0,42335 → 0,42007 |
| `.rdata` | 367 104 → 367 616 | 5,82853 → 5,82467 |
| `.rsrc` | 6 848 → 6 848 | 7,19303 → 7,19303 |

El tamaño total pasó de 2 112 000 a 2 115 072 B. La entropía
de Shannon se calculó sobre los bytes en disco, incluido el
relleno de alineación. Los valores no identifican la causa de
Defender ni demuestran un falso positivo. No se midió una
distribución de binarios de la industria.

El EXE detectado corresponde a la entrega de `66f6d96` y precede
a `8ec634b`. La revisión de los cambios de producto de v33 no
halló nuevas rutas de inyección, carga de código ofuscado,
auto-modificación ni elevación. El cambio de eventos modifica
los rangos de las dos suscripciones existentes. Entre v28 y v32
el cambio de `build-rust.ps1` añade una opción de diagnóstico
desactivada en el release; no cambian `Cargo.toml`, `Cargo.lock`
ni el script de recursos. El registro de v32 indica rustc
`1.100.0`, GNU x64, LLVM `23.1.5`; cambio efectivo de versión
frente a v28: **NO VERIFICADA**.

## D. Mitigaciones legítimas

Se conservó `opt-level=z`, LTO `fat`, `strip=true` y `panic=abort`.
No se ensayaron perfiles alternativos ni se cambió código por
el resultado del escáner. Authenticode queda documentado como
opción de atribución: no se encontró en `My` un certificado
vigente de firma de código con clave privada asociada.

## E. Animaciones y puertas

`8ec634b` permanece como corrección **NO VERIFICADA en pantalla**.
La guardia vigente rechaza los tres IDs fuera de su lista. La
entrega exacta de referencia v32 está señalada y no se identificó
un escritorio aislado para ejecutar de forma válida la matriz
con movimiento permitido. Pasó `cargo fmt --check`. No se
construyó ni ejecutó v34, ni se repitieron Clippy y las unitarias
tras la parada: los resultados previos quedan en el informe de
v33. Sin mediciones nuevas de fotogramas, temporizadores o
regresión.

## F. Defender

Las tres entradas dicen `Trojan:Script/Wacatac.H!ml`, gravedad
Grave, ThreatID `2147814524`, firmas `1.469.17.0` y
motor `1.1.26110.12`. Consultada la protección en tiempo real,
estaba activa, con inteligencia `1.469.20.0`,
`MAPSReporting=2` y `SubmitSamplesConsent=1`. Eso registra la
configuración, no un envío: se revisaron 79 eventos entre 08:40
y 10:00 y no se encontró confirmación de envío de muestra.
Envío automático: **NO VERIFICADA**.
Al cierre: trece IDs observados; diez están en la lista de
catorce aceptados y los tres incidentes de v32 quedan fuera.

[Identificadores, eventos y borrador para Microsoft](RUST-DEFENDER.md#detecciones-de-v32-y-cuarentena).
El borrador no se envió.

## G. Archivos y hashes

- v32: [hashes de publicación](INFORME-CIERRE-V32.md#g-archivos-y-hashes).
  Los dos EXE publicados no están presentes; no se reabrieron,
  y los cuatro ZIP publicados no se abrieron ni se escanearon en v34.
- Respaldo v28: 10/10 archivos igual al manifiesto
  `9EC7BAEB5D7A0A8D9B0E2F224EF732B8FB3D7B21646F0CAA948916694C6AD60C`.
  Cero detecciones en esas rutas antes y después del cotejo. Esto
  acredita integridad y ausencia de alertas registradas; la
  seguridad de ejecución sigue **NO VERIFICADA**.
- Respaldo v32: manifiesto de diez entradas
  `6B4906EF619AE8752AF79617F04F9639820D1047F698E6CBBE7BD36C9C462AC1`.
  Sin reemplazo ni recotejo de los binarios del respaldo.
- Los 39 C# coinciden con el juez y el inventario de entrada de v33.
  La lectura de PE quedó en `%TEMP%\opencode\v34\pe-secciones.csv`.

## H. Disco

41 738 371 072 B libres al entrar y 41 740 853 248 B al cierre.
Evidencias bajo
`%TEMP%\opencode\v34`; no se eliminaron respaldos.

## I. No verificado

Causa del veredicto, envío automático de muestra, estado de los
ZIP ante un examen de Defender, seguridad de ejecución de v28,
visibilidad de las cuatro animaciones y regresión v34.

## J. Validación manual del usuario

Para contrastar el incidente, consulta las entradas de las tres
horas indicadas en el Historial de protección. No hace falta abrir
los ZIP o restaurar un EXE. La [guía manual](RUST-VERIFICACION-MANUAL.md)
reserva las comprobaciones visuales para un candidato autorizado
y un entorno de prueba separado.

## K. Siguiente prioridad

Revisión de Microsoft de la identidad y detecciones de v32.
La validación visual queda pendiente de un candidato y un
comparador admisibles bajo las guardias.
