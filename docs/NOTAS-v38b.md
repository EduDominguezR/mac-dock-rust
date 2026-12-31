# v38b: fusión local y comprobación de la base

Lectura adoptada: unir localmente ambos historiales, recuperar v36 y v37
en orden y continuar con el fondo y la pantalla de bloqueo solo si la
base queda verificada.

Fases: 0 guardas, 1 fusión, 2 reconciliación, 3 recuperación,
4 regresión, 5 fondo y bloqueo y 6 informe.

- `main` inicial: `07537f2a729abf11bed8214236d5093b9d570073`.
- `master` anterior: `c18c8f9b4556076ca5f9d2a8b0037f1e82975ab9`.
- C: 39 397 609 472 bytes libres en la consulta inicial.
- Defender: firmas `1.469.58.0`, protección en tiempo real activa.
  13 DetectionID observados, 10 de los 14 admitidos. Los tres Wacatac
  del 29/12 siguen en el historial, con cuarentena completada e inactivos.

Seguimiento: [RUST-PENDIENTES-V38B.md](RUST-PENDIENTES-V38B.md).

## Resultado de la fusión

- `ba1f794d10bb6373409c312ed33bac24a6c27121` une `07537f2` y `c18c8f9`.
  La etiqueta `pre-merge-v38b` conserva el primer padre. La referencia
  temporal `old-master` se eliminó tras la fusión.
- Los conflictos add/add de `README.md`, `docs/NOTAS-v35.md` y
  `docs/RUST-RELEASE.md` se resolvieron con el contenido de la rama de
  ingeniería anterior. `d9ce104` aplica después los cuatro cambios
  seguidos del parche v38, incluida la eliminación de `README.nuevo.md`.
- `README v2.md` ya estaba en el clon y coincide con la copia no
  seguida de la ruta anterior al normalizar CRLF/LF. Se conserva la
  entrada existente. Tras reconciliar, también coincide con `README.md`
  al normalizar los finales de línea; queda señalado como duplicado.
- `9abf3a2` deja los seis archivos de `referencias/` ignorados y fuera del
  índice; los seis siguen en disco. No se leyó su contenido.
- `rust/` sigue idéntico a `c18c8f9`. Se verificó la presencia de los
  322 archivos del árbol anterior incluidos en el cotejo, excluidas las
  rutas protegidas `referencias/` y `capturas/`.

## C# y recuperación

La búsqueda por nombre y archivos distintivos en las raíces locales de
proyectos y las carpetas de prueba no encontró un juez independiente.
La ruta nominal no existe. Se cotejaron los SHA-256 de los 39 C# entre
clones: los hashes de archivo difieren por CRLF/LF, los 39 contenidos
normalizados y los blobs Git coinciden. El cotejo directo con el juez
queda **NO VERIFICADO**. Evidencia: `%TEMP%\opencode\v38b\csharp.csv`.

Las fuentes de v36 y v37 siguen sin commit en sus árboles originales.
Se prepararon dos árboles de recuperación enlazados al clon canónico,
en `%TEMP%\opencode\v38b\recuperacion-v36` y `recuperacion-v37`, con
cotejo SHA-256 de los archivos trasladados. No se restauró
`README.nuevo.md`, eliminado en la reconciliación.

En TEMP quedaron dos parches de fuente y README comprobados con
`git apply --check`: `recuperar-v36.patch` contra la base reconciliada y
`recuperar-v37-sobre-v36.patch` contra el árbol recuperado de v36.
Las notas de cada ronda se conservan en sus árboles de recuperación.
