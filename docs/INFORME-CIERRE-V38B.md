# v38b: fusión local y recuperación

## A. Veredicto

Se unieron los historiales en el `main` del clon canónico y se
reconcilió la documentación anterior. La guardia compartida de
Defender bloqueó las pruebas ejecutables por tres DetectionID
históricos. La recuperación de v36/v37 se preparó sin commit y el
trabajo de fondo y bloqueo no pasó a implementación.

## B. Fusión de historiales

`ba1f794d10bb6373409c312ed33bac24a6c27121` tiene como padres
`07537f2a729abf11bed8214236d5093b9d570073` y
`c18c8f9b4556076ca5f9d2a8b0037f1e82975ab9`. Conserva los 2 commits
del clon nuevo y los 563 de la historia anterior. Justo después
de fusionar, `main` estaba 564 commits por delante y 0 por detrás
de `origin/main` local. `pre-merge-v38b` apunta al primer padre.

Conflictos add/add resueltos con el contenido de la historia de
ingeniería anterior: `README.md`, `docs/NOTAS-v35.md` y
`docs/RUST-RELEASE.md`. El árbol `rust/` coincide con el segundo
padre. Se retiró la referencia temporal `old-master`. No se
contactó `origin`.

## C. Reconciliación del trabajo anterior

`d9ce104` aplicó el parche de los tres documentos y la eliminación de
`README.nuevo.md`. El contenido coincide con el que ya tenía el clon
nuevo antes de la fusión. `README v2.md` ya estaba en esa historia y
coincidía byte a byte con el archivo sin seguimiento de la ruta
anterior tras normalizar los finales de línea CRLF/LF; no se añadió de
nuevo. Tras la reconciliación también coincide con `README.md` al
normalizar CRLF/LF; queda señalado para revisión como duplicado.

`9abf3a2` dejó las seis referencias heredadas fuera del índice e
ignoradas. Los seis archivos siguen en disco. Se comprobó la
presencia de 322 de 322 archivos del inventario anterior, excluidas
las rutas protegidas. No se escribieron archivos en la ruta anterior.

## D. Recuperación de v36 y v37

Ambos árboles originales de TEMP tienen como base `c18c8f9` y el
trabajo sigue sin commit. El `main` reconciliado no contiene esos
cambios. Se copiaron y cotejaron las fuentes en
`%TEMP%\opencode\v38b\recuperacion-v36` y `recuperacion-v37`, enlazados
al clon canónico. El primero contiene los valores de animación
apagados y las 17 insignias. El segundo incorpora esa base y la
marca EDRIONYX. No se resucitó el README alternativo eliminado.

Se prepararon parches binarios de fuente y README sin commits. Pasaron
`git apply --check`, v36 en el clon canónico y v37 sobre v36.

## E. Fondo y bloqueo

La fase quedó pendiente de las pruebas de las fuentes recuperadas.
La causa del comportamiento reportado y el respaldo del fondo anterior
quedan **NO VERIFICADOS**. No se cambió el escritorio ni el bloqueo.

## F. Regresión

Véase [la entrada v38b](RUST-PRUEBAS-FINAL.md#ronda-v38b).

## G. Defender

La consulta inicial y la de cierre mostraron firmas `1.469.58.0`, protección en tiempo
real activa, 13 DetectionID observados y 10 coincidencias con la lista
de 14. Los otros tres corresponden al Wacatac de v32 del 29/12:
cuarentenas completadas, sin amenazas activas.
La guardia de ejecución devolvió código 1 por esos tres registros.
El cierre no registró DetectionID nuevos ni detecciones en v38b.

## H. Archivos y hashes

El bundle importado de `%TEMP%\opencode\v38` se verificó antes de
usarlo: SHA-256
`967FBE5A08778E0C10A5C6284D91D9A2E045B58814C785585979ADD9D03E2116`.
El parche reconciliado tenía SHA-256
`B57B4B461982FFC9CDD9A14570B48995937BE9888B83A2DBED2A1DFCF35DC5BF`.
SHA-256 de `recuperar-v36.patch`:
`52EFFBB9BEC4D1AF474C6F35C5D5202CFF5A51AF9761E8A10C7F14EF00BC9A31`.
SHA-256 de `recuperar-v37-sobre-v36.patch`:
`C5E7A8454EFAD66CFDF36D59297E1EF2A1BD8BBF7B1401BD5362CAED86EEC80F`.
No se creó candidato v38b ni se publicó.

## I. Disco

Inicio: 39 397 609 472 bytes libres en C:. Cierre: 37 956 939 776.

## J. No verificado

El juez nominal no se encontró en las rutas locales consultadas.
Los 39 C# coinciden entre clones al normalizar CRLF/LF, y los blobs
Git son idénticos; el SHA-256 de la copia de trabajo no coincide por
los finales de línea. Cotejo contra un juez independiente,
unitarias en ejecución y matriz de escritorio: **NO VERIFICADOS**.

## K. Validación manual

No hay candidato para validar la personalización. La
[guía v38b](RUST-VERIFICACION-MANUAL.md#ronda-v38b) recoge el requisito
de una sesión aislada y la captura previa de cualquier estado real
que se pretenda cambiar.

## L. Siguiente prioridad

Completar las unitarias en un entorno que pase la guardia, integrar
v36 y v37 en orden y continuar con la auditoría del fondo y bloqueo.
La fusión queda local. El push sigue siendo una decisión posterior
del usuario.
