# MacDock Rust v35 · evaluación aislada

## A. Veredicto

**v35 no se publica ni está lista para publicación.** El
candidato pasó el escaneo estático. La guardia de ejecución
compartida bloqueó los arranques por los tres IDs históricos
de v32. No hubo una detección nueva atribuida a v35.

## B. Hashes y comparación

Fuente v35: `112c625004cf06380fc62ebf74e91eae2f19208b`.
Incluye `8ec634b` en su historia. El árbol `rust/` difiere del
de v32 (`66f6d96`). Las tres detecciones de v32 correspondieron
a copias del mismo EXE, cuyo SHA-256 registrado era
`C9358A7D984848779339BEBAF043B7F0D078029FB9D85469FE3B80D2D7B2CEF4`.
Se compiló con `build-rust.ps1 -SoloCompilar`, rustc `1.100.0`
GNU x64 y el perfil `opt-level=z`, LTO fat, `strip=true` y
`panic=abort`.

SHA-256 de `MacDock.exe` v35 (2 117 632 B):
`B87ED479D45BB3A09FACB5EB022AC5B50D606150A1D581F61B5C9B775076CF8A`.
Difiere del hash asociado a las tres detecciones v32.

## C. Precauciones de aislamiento

Fuentes exportadas para la prueba y target dentro de
`%TEMP%\opencode\v35`. Protección en tiempo real activa al entrar.
La guardia de ejecución compartida se consultó sin lanzar MacDock:
continúa bloqueando por los tres registros v32 fuera de su lista.
No se cambió la guardia ni se aceptaron esos identificadores.
Se realizaron 0 de los 10 arranques supervisados. El EXE no
se ejecutó.

## D. Animaciones

Fotogramas de minimizar, restaurar, cerrar y lanzar desde icono:
**NO VERIFICADAS** en v35.
En el escritorio de consola, `SPI_GETCLIENTAREAANIMATION=0`.
No se cambió esa preferencia ni se usó el escritorio personal
como sustituto de una sesión aislada con movimiento activo.

## E. Regresión

Pasaron `cargo fmt --check` y Clippy con `-D warnings`, tanto
en normal como con `test-harness`. Cargo mostró el aviso de
`main.rs` compartido. Las puertas ejecutables y el A/B con
v28 quedan **NO VERIFICADAS**. El
[registro v35](RUST-PENDIENTES-V35.md) distingue las fases.

## F. Defender

En entrada: firmas `1.469.41.0`, 13 IDs observados, 10 de ellos
en la lista de 14 IDs aceptados. Los otros tres son las
cuarentenas de v32 registradas el 29/12. Se mantuvo la lista.

El 30/12/2026 a las 10:02:14 (UTC−08:00), `MpCmdRun` escaneó
la ruta exacta del candidato con firmas `1.469.41.0` y devolvió
0, sin amenazas. La consulta final de historial a las 10:05:15
mostró 0 IDs nuevos y 0 entradas de v35. Esta observación no
determina si la detección de v32 fue un falso positivo ni
predice el resultado al ejecutar v35.

## G. Archivos y hashes

Coinciden los diez archivos v32 presentes con sus SHA-256
registrados. Los dos EXE en cuarentena siguen ausentes.
Coinciden los 39 C# con el juez y el inventario de v33.
El manifiesto de respaldo v32 coincide; los EXE respaldados
no se releyeron.

Candidato: `%TEMP%\opencode\v35\candidato-v35`. El manifiesto
`SHA256SUMS.txt` acompaña al EXE. Se verificaron PE x64 GUI,
versión `3.7.0.0`, recursos, `asInvoker`, `PerMonitorV2` y
ausencia de los marcadores de arnés comprobados.

## H. Disco

28 669 849 600 B libres al registrar la entrada.
28 368 297 984 B libres al cierre.

## I. No verificado

Detecciones en ejecución, sesiones con movimiento permitido,
fotogramas, latencias, recursos al reposo y regresión de
escritorio: **NO VERIFICADAS**.

## J. Validación manual

Véase la [guía de animaciones](RUST-VERIFICACION-MANUAL.md#ronda-v33-animaciones-de-ventana).

## K. Siguiente prioridad

La matriz visual y la regresión siguen pendientes de un entorno
aislado que pase la guardia de ejecución y permita el movimiento
de Windows. La revisión de Microsoft sobre v32 sigue separada
de este resultado estático.
