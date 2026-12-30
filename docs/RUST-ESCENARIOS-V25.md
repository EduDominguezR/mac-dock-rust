# Escenarios de la ronda v25

Los resultados de esta ronda son históricos. Para el cierre v30,
consultar [las pruebas por versión y el estado de cada escenario](RUST-PENDIENTES-V30.md).

### Finder en la evaluación v30

La suite de aplicación de `10951c9` confirmó cuatro casos del
listado: `finder_async_enumeration_batches_and_cancel`,
`finder_column_worker_lists_large_folder_and_honors_cancellation`,
`finder_listing_sees_real_folders_and_reports_errors` y
`search_distinguishes_missing_empty_and_cancelled`. El caso explícito
de 20 000 entradas queda fuera de la ejecución por defecto; se
ejecutó aparte y pasó en 12,54 s. Registro:
`%TEMP%\opencode\v30\finder-20000\resultado.txt` y
`%TEMP%\opencode\v30\cristal-tests-app-202844991`. Se conserva el
comportamiento existente; estos casos no reproducen diálogos reales
de shell, proveedores bloqueados ni desconexiones de disco.

## v28: rama de Columnas

El arnés abrió tres columnas sobre archivos propios bajo `--datos`.
Al volver a seleccionar el padre, se mantuvieron tres rutas,
las tres filas seleccionadas y los desplazamientos 11, 10 y 9.
Los renders muestran la misma rama y la selección de
`Entrada 12.txt` antes y después; el título pasó de «Rama de
prueba» a «Subcarpeta de prueba». No hubo eventos de aplicación
ni `error.log`. Evidencia: `%TEMP%\opencode\v28\finder-columnas-165839831`
(`columnas-rama.bmp`, `columnas-padre.bmp` y `columnas-estado.txt`).
Es una prueba de estado y pintado en el arnés, sin clic físico.

## Continuación v27

La entrega v26 ya está publicada. El
[registro v27](RUST-PENDIENTES-V27.md) conserva el estado por fila.

### B0: entradas numéricas

El inventario `%TEMP%\opencode\v27\inventario-numeros.txt` registra
74 coincidencias de `parse` y `from_str_radix` en Rust, incluidas
pruebas y CLI. No es un inventario de todas las conversiones de FFI.

| Ruta | Evidencia antes y después |
|---|---|
| JSON de clima y letras | `1e309` se convertía en infinito. El lector ahora exige sintaxis numérica JSON y valores finitos; conserva cero negativo y subnormales. `json-antes.txt`, `json-despues.txt`. |
| Reloj de SMTC | Un tiempo de actualización fuera de rango causaba desbordamiento en la resta de una prueba de depuración. Se omite el avance con marcas no positivas o futuras. `gsmc-antes.txt` conserva el fallo; la regresión pasó en `numericos-tests-native-083849348`. Caso con doble, sin leer ni controlar sesiones ajenas. |
| INI | 141 claves emitidas por `to_ini_text` × 16 valores. En las 2256 lecturas se comprobaron tamaño de iconos, magnificación, escala de Isla y duración del HUD por aplicación. Las claves con acciones del escritorio solo se prueban aquí mediante el parser. |

Pasaron 30 unitarias de `core`, 14 de `media` y 49 de `native`.
No se certifica cada conversión de FFI, cada alias de INI ni el mensaje
de error por clave. Los casos pendientes permanecen en el registro v27.

El portable publicado de v26 completó 16 arranques aislados con
esos mismos valores aplicados a `IconSize`, `Magnification`,
`IslaEscala` y `VolumenAppOsdSeg`. Dock e Isla aparecieron con
dimensiones dentro de la pantalla y los 16 procesos salieron con
código 0, sin eventos 1000/1001/1002. Con valor vacío y con `NaN`,
Dock conservó 877×154 e Isla 390×160. Los controles con efectos
externos se mantuvieron desactivados. Evidencia:
`%TEMP%\opencode\v27\numerico-humo-083917303\resultados.csv`.

### B1: pánicos y reentrada

- Finder deja el icono de reserva o la vista previa no disponible
  si no consigue un bitmap; eliminó dos `unwrap` en el pintado.
  Un nombre relativo Unicode ya no se toma como raíz de unidad al
  comprobar etiquetas. Pasaron las dos pruebas dirigidas entre
  238 unitarias de aplicación y 49 de `native`.
- La primera campaña de reentrada ampliada salió con `0xc0000409`
  durante el selector de volumen. El evento 1000, registro 29155,
  identifica `windows.storage.dll`. No hubo `error.log` ni pila
  Rust. No se atribuye este incidente a `CoreMessaging 0xE0464645`.
  Evidencia: `%TEMP%\opencode\v27\arnes-Ciclos-085740-285`.
- En el arnés, el selector usaba una ruta de unidad ficticia que
  llegaba a la resolución de iconos del shell. Se sustituyó por
  identificadores de proceso que no resuelven aplicaciones. Con
  el mismo perfil de depuración, la segunda tanda completó dos
  ciclos por tipo y 2048 rondas en cada una de las 15 clases,
  con orden rotado de activación, foco y captura. Salió con código 0
  en 8,00 s, sin eventos nuevos del ejecutable ni `error.log`.
  Evidencia: `%TEMP%\opencode\v27\arnes-Ciclos-090030-975`.
  El pase no identifica el fallo interno del proveedor del shell.
  No se inyectaron punteros ni se destruyeron ventanas ajenas.

### B2: límites de archivos

Quick Look leía el texto completo antes de dibujar la vista previa.
Limita ahora la lectura a 256 KiB más un byte de comprobación y
avisa si queda contenido. Con una entrada de 1 048 576 B, el lector
anterior entregó el archivo completo y el nuevo conservó 262 143 B
de texto, respetando el carácter UTF-8 cortado en el límite. También
pasaron el caso vacío y el texto con UTF-8 truncado.

En un árbol propio de 40 niveles, Windows bloqueó el renombrado
mientras otro manejador mantenía el archivo abierto sin compartirlo.
Al soltarlo, se renombró sin alterar el contenido. La ruta de prueba
tenía 353 unidades UTF-16, con emoji, marca combinante y texto árabe.
Evidencia: `%TEMP%\opencode\v27\finder-tests-app-090448294`.

En Windows 11, Quick Look abrió y cerró el texto propio de
1 248 000 B, un PNG truncado de 8 B y un PDF truncado de 9 B.
Hubo una captura de cada ventana propia y Finder siguió vivo.
Esto verifica el ciclo de vista previa sin caída; no identifica qué
proveedor produjo el contenido ni acredita un PDF válido.
Evidencia en `toques-arnes-final-090606-051`,
`toques-arnes-final-090648-015` y `toques-arnes-final-090728-452`.

### B3: configuración ilegible

La lectura anterior sustituía un INI con UTF-8 inválido por los
valores de fábrica. La regresión falló en
`%TEMP%\opencode\v27\finder-tests-app-091003611`. El inicio ahora
registra el error, usa valores de fábrica en memoria y conserva
el archivo. Si no existe, `create_new` evita sobrescribir un INI
que aparezca durante la inicialización.

Pasaron la conservación byte a byte del archivo inválido y del
archivo válido bloqueado, y la lectura del primer campo tras un
BOM UTF-8. La prueba de BOM usa finales mixtos CRLF/LF y dos
entradas de magnificación (se conserva la última). También pasó
la prueba existente del paquete de iconos truncado. Suites:
31 unitarias de `core`, 241 de aplicación; evidencia en
`numericos-tests-core-091119243` y `finder-tests-app-091145039`.

La salida redirigida de la campaña de ciclos guardaba solo la primera
línea. `console_println` cerraba el identificador prestado por
`GetStdHandle` al fallar la apertura de `CONOUT$`. En la repetición,
el arnés escribió las 73 líneas del informe por stdout, incluidas las
15 clases y el resumen final con cero fallos. Evidencia:
`arnes-Ciclos-090030-975\salida.txt` (antes) y
`arnes-Ciclos-091244-295\salida.txt` (después), en `%TEMP%\opencode\v27`.

### B4: arranque y cierre

El arnés con los datos aislados completó 50 arranques con PID
distinto y 50 cierres con código 0. El sondeo encontró la ventana
del Dock en 185–286 ms; había 361–398 handles al tomar la muestra.
En el primer caso, la segunda instancia terminó con código 0
mientras el Dock original de prueba seguía vivo. No hubo registros
1000/1001/1002 ni `error.log`. Evidencia:
`%TEMP%\opencode\v27\ciclo-vida-091318577\resultados.csv`.

### B5: presión de CPU y memoria

El proceso propio reservó 128 MiB y registró 195 739 648 B de memoria
privada al cerrar. Promedió 2,700142 % de la CPU del equipo durante
32,98 s. El arnés completó durante esa carga dos ciclos por tipo y
2048 pruebas de reentrada por clase en 7,97 s, con salida 0.
La carga se cerró al terminar. Evidencia: `carga-091521232` y
`arnes-Ciclos-091545-674` en `%TEMP%\opencode\v27`. El uso mixto
prolongado se mide por separado, sin el proceso de carga.

El portable v26 extraído completó 1831,57 s sin carga sintética:
144 aperturas y cierres de Ajustes, 144 de Lanzador y 136 de
Spotlight. El Dock respondió en cada vuelta; el proceso cerró
normalmente y no se registraron eventos de aplicación asociados.
La memoria privada media por tramo de cinco minutos fue de
13,03 a 14,51 MiB; los handles acabaron en 572 (rango 379–583).
El recuento total no identifica los propietarios de los handles.
Evidencia: `%TEMP%\opencode\v27\soak-b5`. Este pase corresponde
a v26; la puerta del candidato v27 requiere su propio ensayo.

### B6: lecturas de Windows

El arnés de solo lectura informó el mismo plan activo que `powercfg`
y la misma batería que WMI (100 %). Tanto MacDock como WMI
informaron un brillo de 0; el comparador inicial de PowerShell
interpretó el cero devuelto por el filtro como falso. No se
modificaron ajustes. Evidencia: `lecturas-094819717\lecturas.txt`
en `%TEMP%\opencode\v27`. No cubre dispositivos ausentes ni
recuperación de proveedores.

### B7: Espacio en Explorer

En Windows 11, el conductor conservó la ventana preexistente de
Explorer. Confirmó un HWND nuevo de `explorer.exe`, la carpeta
aislada y la selección del archivo propio antes de enviar Espacio
marcado. Quick Look abrió, se capturó y cerró con Escape. El
conductor confirmó el cierre del Explorer de prueba. Evidencia:
`%TEMP%\opencode\v27\toques-arnes-final-094903-768`.
La aceptación de la marca en el hook solo se compila con
`test-harness`; la tecla física queda sin verificar.

### B8: tecla Windows

El mismo arnés de B7 registró 300 toques marcados: 150 de cada
tecla, 150 aperturas y 150 cierres del Lanzador. Cada uno produjo
una transición; no se observó Inicio ni cierre de MacDock.
El p95 desde la pulsación hasta el sondeo fue de 123 ms al abrir
y 110 ms al cerrar (máximos 139 y 125 ms). Incluye la duración
del toque; no mide el primer fotograma. Se conservan seis lotes
completos, uno iniciado con Ajustes visible; el lote 3 interrumpido
por el límite del conductor no se suma. Evidencia:
`%TEMP%\opencode\v27\win-matriz.json` y `toques-lote-1.csv` a
`toques-lote-6.csv`.

### B9: barrido del Dock y paneles

El conductor reordenó los accesos de prueba A/B a B/A y añadió C
entre ambos por arrastre. Abrió el Lanzador desde el Dock, introdujo
una consulta y cerró con Escape. Ajustes abrió desde el menú
contextual y cerró con Escape. Los cinco casos salieron sin eventos
de aplicación ni cambios en el área de trabajo.

La ventana maximizada del conductor es `WindowsForms10`, clase
que `dock_covered` excluye de la detección de cobertura. Ese caso
no verifica la autoocultación. La ventana sin bordes sí obtuvo el
foco y cubrió el monitor; el Dock siguió visible y respondió. Esto
no reproduce pantalla completa exclusiva, condición para ocultar
el Dock en modo juego. Evidencia:
`%TEMP%\opencode\v27\b9-100215420.csv` y las rutas que enumera.

## Historial v25

Base: `e8b53c0`. La entrega publicada sigue siendo v23. Las pruebas
interactivas usan una instancia con `--datos` en `%TEMP%\opencode\v25`
y verifican el propietario de la ventana antes de enviar entrada.
La entrada sintética no verifica las teclas físicas.

| Lote | Escenarios | Criterio | Estado |
|---|---|---|---|
| A | Foco, hit-test, hover, Win y Espacio, capturas, humo con Bloc de notas aislado | La entrada llega a la ventana propia y se observa el efecto | Parcial: Espacio se detuvo al detectar ventanas de Explorer ya abiertas. El Bloc de notas registrado puede restaurar pestañas del usuario. |
| B1 | Arranque, instancia única y cierre | Segunda invocación y salida sin procesos propios sobrantes | Pendiente en v25 |
| B2 | Configuración, datos propios truncados y errores de E/S | Estado coherente, sin pérdida de datos ajenos ni cierre inesperado | Parcial: regresión de `Magnification=NaN` reproducida y corregida. |
| B3 | Mensajes y reentrada de superficies propias | Apertura, reversión y cierre sin pánico | Pendiente en v25 |
| B4 | Recursos y carga limitada | Sin crecimiento lineal tras 60 ciclos ni nuevos handles propios | Pendiente en v25 |
| B5 | Dock, favoritos, autoocultación, barra y Modo juego | Cambios de estado observados con una ventana elegible | Parcial: foco de ventana sin bordes; falta acreditar el modo exclusivo y la autoocultación. |
| B6 | Lanzador, Spotlight, Finder y Quick Look | Resultado visible; operaciones solo sobre fixtures y cierre confirmado | Parcial: búsqueda en Lanzador y `2+2` en Spotlight |
| B7 | Isla, widgets, Ajustes, Centro y cristal | Interacción visible, persistencia y restauración cuando aplique | Parcial: expansión de Isla, arrastre de reloj por encima de ventanas, ajuste de tamaño de iconos y cambio de fondo en Cristal Vivo. |

Pulsaciones físicas, Windows 10, segundo monitor, cambios reales de DPI,
radios, juegos, OneDrive a demanda, UNC/USB e instalación y desinstalación
reales quedan fuera de esta campaña. El cambio de versión requiere además
las puertas de compilación, estabilidad, escaneo, recursos y reposo.

## Continuación v26

La Parte B requiere que v25 esté publicada. No se reabre ni se
reinicia el barrido anterior: sus resultados parciales se conservan.

| Lote | Casos nuevos | Estado |
|---|---|---|
| B0 | Entradas numéricas externas y límites por clave de configuración | PENDIENTE |
| B1 | Pánicos y reentrada en procedimientos de ventana propios | PENDIENTE |
| B2 | Nombres, árboles, formatos dañados y bloqueos de archivos de prueba | PENDIENTE |
| B3 | Corrupción de configuración y caché con datos aislados | PENDIENTE |
| B4 | Ciclo de vida, foco y temporización | PENDIENTE |
| B5 | Carga propia limitada y recursos en uso mixto | PENDIENTE |
| B6 | Ausencias y fallos de dependencias con dobles o lectura | PENDIENTE |
| B7 | Espacio en una nueva ventana de Explorer identificada por HWND y carpeta propia | PENDIENTE |
| B8 | Regresión de Win y latencia del hook | PENDIENTE |
| B9 | Filas aptas del barrido de escritorio | PENDIENTE |

Observación de la Parte A para B3/B4: al redirigir stdout del arnés
Isla solo se conservó la primera línea, aunque el proceso terminó
con código 0. `console_println` cierra el resultado de `GetStdHandle`
cuando falla `CONOUT$`. Queda pendiente la regresión de salida
redirigida y la corrección en la Parte B.
