# Informe técnico v30

## 1. Estado inicial

v28 publicada en `dist-rust` y `Releases-rust`. SHA-256 de `MacDock.exe`:
`95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5`.
Se cotejaron 12 archivos publicados, 39 C# y el respaldo `RUST-prev-v26`.

## 2. HEAD inicial y fuente evaluada

Inicio en `master`, `cdeadf3`. El EXE evaluado se compiló del archivo
de Git de `10951c9`. Los commits posteriores de documentación no
cambian ese código. Los controles de cierre están en
[el registro de almacenamiento](RUST-ALMACENAMIENTO.md#ronda-v30).

## 3. Cambios

Cadencia experimental de Vivo y omisión de trabajo en widgets ocultos.
El muestreo temporal usa HWND estable, registra propietario y clase y
mantiene el PID aislado. No requiere que el Dock posea el foco.

## 4. Archivos modificados

Código: `rust/crates/macdock-app/src/glass_engine.rs` y `widgets.rs`
del mismo directorio. Documentación: guías bilingües, inventario,
notas de evaluación, registro y pruebas, vinculados desde este informe.

## 5. Commits

| Commit | Contenido |
|---|---|
| `1dd4b10` | Inventario y guardias iniciales |
| `6831f01` | Protocolo de primer plano corregido |
| `a2ac7a3` | Temporizado experimental de Vivo |
| `10951c9` | Suspensión de actualizaciones de widgets ocultos |
| `18e1a2b` | Comparativo de CPU y límites de cadencia |
| `fa26895` | Guías bilingües con resultados separados por versión |
| `4f90889` | Estados de Finder y cancelación cotejados con la suite |
| `9e0f01b` | Matriz de validación y documentación del candidato retenido |
| `fcc5711` | Medición de la caída bajo el mínimo de capturas |
| `72f562a` | Distribución de evaluación y prueba de medios |
| `ea438cb` | Widgets, propietario GSMTC y recursos |
| `d6a6600` | Comparativo fijo BASE y COMPLETO |
| `d3333fc` | Suites, búsqueda masiva y reentrada |
| `0794b5d` | Puertas de escritorio y fallos |
| `11644a9` | Diferencia visual de Lupa y alcance del intento Win deshabilitado |

El detalle de rutas por commit está disponible con
`git log --format='%h %s' --name-only cdeadf3..HEAD`.

## 6. Arquitectura

15 crates en el workspace. Sin cambios en dependencias ni en el perfil
release (`panic=abort`, LTO, x64 GNU en esta compilación). Las pruebas
con desenrollado no acreditan recuperación de pánico en release.

## 7. Liquid Glass

En fondo cambiante, v28 0,454852 % y evaluación v30 0,244949 % de CPU
del proceso: **NO APROBADA** frente al 0,1 %. Hubo 1,015 capturas/s
de mediana, pero el tercer tramo bajó a **0,966/s**, por debajo
del suelo. El mecanismo experimental espera después de capturar y
puede recoger tarde peticiones urgentes. La equivalencia de fotogramas
no quedó acreditada. El
[desglose por etapa](RUST-PRUEBAS-FINAL.md#vivo-con-fondo-cambiante)
identifica 16,390 ms en la llamada a BitBlt y 0,072 ms de lectura.

## 8. Finder

Revisión sin cambio de código. Se distinguen vacíos, carga y error;
la enumeración por lotes conserva el primer error y los datos válidos.
OLE y proveedores externos tienen los límites del
[registro](RUST-PENDIENTES-V30.md).

## 9. Dock

No se cambió su renderizador ni su integración. Las mediciones de
Lupa pasaron las 36 celdas, con p95 máximo de 10,4865 ms en
Rápida y 10,3500 ms en Automática. El primer intento de
Estático/Rápida a 125 % registró 307 diferencias de reposo;
no se reprodujo en la única repetición. Autoocultación y modo de
juego físicos no verificados.

El Lanzador presentó los primeros resultados en 41–45 ms con caché
y 804–2374 ms en frío en seis parejas de arnés. La prueba de caché
truncada pasó; no se atribuyó la demora en frío a una sola etapa.

## 10. Barra superior

Se conserva el acceso a paneles y la resolución de bandeja por
monitor. No se verificó con un segundo monitor físico.

## 11. Dynamic Island

Se conserva la cápsula, el origen de datos y las transiciones.
Pasaron 300 ciclos en el arnés de v30; no prueban el uso diario.

## 12. Centro

Las esquinas pasaron en el arnés v30. Brillo y porcentaje de batería
coincidieron con WMI, en lectura. Los controles reales requieren la
comprobación manual. El escenario Vivo del banco de cristal de
paneles salió con error: el mezclador no acreditó una captura de
calentamiento. Lanzador y Centro aprobaron sus condiciones.
`dock_window.rs` conserva los datos de periféricos en el estado
del Dock y entrega la misma lista al widget y a la Isla cuando
corresponde. La comparación de firmas evita repintar el Dock
cuando no cambia esa lista. Esto no mide todas las lecturas de
batería del sistema que realizan las otras superficies.

## 13. Widgets

El contador de prueba confirma las omisiones de las llamadas en
oculto; no verifica el origen de las lecturas ni la instantánea de
batería al mostrar. La copia puede quedarse desactualizada hasta
que llegue el siguiente resultado del hub.

| Pieza | Alcance comprobado |
|---|---|
| Calendario | Pruebas de celdas y puntero. No se puso a prueba el cambio de región. |
| Baterías | Unidad: distingue lectura, carga, desconexión y dato no disponible; la batería del sistema se separa de periféricos. Frescura al reaparecer pendiente. |
| Reproductor | Ventana de `player_window.rs`; prueba de reescalado del lienzo y detección del tono propio. Controles de una sesión real pendientes. |
| Disposición de escritorio | Colocación con coordenadas negativas y separación comprobada con geometría sintética. Win+D, Peek y monitores reales pendientes. |

La correspondencia de nombres de referencia del propietario es
`bateria.png` → Calendario, `calendario.png` → Baterías,
`escritorio-layout.png` → Reproductor y `reproductor.png` →
Disposición. No se infiere fidelidad visual de ese listado.

## 14. Música

La revisión encontró el bucle de captura en la ventana del
reproductor y el mezclador nativo. Pasó la detección de un tono
WASAPI y una sesión SMTC propios. Esto no acredita un recorrido de
reproducción, letras y volumen con una sesión real.
Al finalizar la reproducción, el reproductor suelta el receptor de
PCM; el visualizador usa la mezcla del sistema. La petición de
letras consulta el permiso de red y se limita al título y artista.
`MusicaLetrasEnLinea` viene desactivada por defecto.
No se ensayó la consulta a un servicio en línea.
`macdock-native/src/sys.rs` concentra lectura y transporte GSMTC
en un trabajador MTA con cola de ocho. Libera el gestor y COM tras
10 s sin peticiones; cada solicitud de lectura puede consultar el
gestor, por lo que un solo propietario no demuestra una sola lectura
por intervalo. No se midió ese solapamiento.

## 15. Spotlight

Filtrado, cancelación e historial conservados. El comportamiento
con datos personales y resultados reales queda pendiente.

## 16. Quick Look

Sin cambios de ruta. El arnés de la misma fuente de v30 completó
20 aperturas (36–72 ms) y 20 cierres (35–49 ms) desde un Explorer
propio, sin eventos de aplicación. Espacio físico sigue pendiente.

## 17. Estabilidad nativa

Se documentaron el contrato de selección de bitmap durante
`GetDIBits` y el alcance de la revisión. CoreMessaging `0xE0464645`
sigue abierto: evento `28246`, WER `28247–28248`, sin pila atribuible.

El procedimiento de ventana conserva una referencia a su manejador
durante la entrega, pone `GWLP_USERDATA` a cero en `WM_NCDESTROY`
y aplaza solo mensajes sin punteros temporales si el manejador
ya está prestado. El código de bucle PCM valida el ancho de muestra
contra el paso de trama y copia una onda acotada antes de liberar
el búfer del proveedor. Quedan sin acreditar los fallos de
proveedores reales y la revisión exhaustiva de todos los callbacks.

## 18. CPU

Ventanas de al menos 180 s, entrada y puntero verificados y HWND
registrado. Los porcentajes de aplicación son relativos a la
capacidad total de CPU. Se registró la máquina por separado.

## 19. Memoria

Con fondo cambiante: mediana 11,51 → 11,63 MiB privados y
52,96 → 52,62 MiB de Working Set. Son métricas distintas.
En tres ventanas por EXE, la mediana de COMPLETO fijo fue
11,77 → 11,26 MiB privados y 0,045230 → 0,034727 % de CPU.
BASE quedó en 7,63 → 7,68 MiB, con mediana de CPU de 0,000000 %
en ambos. [Recursos por régimen](RUST-MEMORIA.md#fondo-fijo-v30).

## 20. Pruebas

| Categoría | Evidencia |
|---|---|
| Unitaria | 434 por variante, 15 ejecutables por suite; el caso de 20 000 entradas pasó aparte en 12,54 s |
| Integración | 60 ciclos y 300 reentradas por cada una de 15 clases en el EXE `macdock_desktop` de arnés |
| Arnés | Costes por etapa, 36 celdas de Lupa y seis lotes Win: 300 toques, 600 callbacks, p95 0,3296 ms |
| Windows real aislado | Comparativo del fondo propio sin operar la instalación real |
| Manual pendiente | [Lista reservada](RUST-VERIFICACION-MANUAL.md) |

El portable extraído completó 899,016 s, con 198 aperturas de
Ajustes, Lanzador y Spotlight, 0 eventos de aplicación y 0 bytes
de `error.log` durante 200 muestras. El primer minuto concentró
la subida de handles; el intervalo posterior fue 550–555. El
detalle de cada escenario está en [las puertas de v30](RUST-PRUEBAS-FINAL.md#puertas-sobre-la-fuente-del-candidato).
No se repitió el cotejo histórico del hash de Estático y halo
contra v28. Tampoco se ensayaron 300 reentradas por separado
en los tres procedimientos de hook. Las 600 llamadas de Win
son callbacks medidos, no una prueba de reentrada de los otros hooks.

## 21. Compatibilidad

| Sistema o condición | Estado |
|---|---|
| Windows 11 x64 y PerMonitorV2 | APROBADO para arranque aislado y manifiesto del binario medido; sin generalizar a otros equipos |
| 100/125/150/200 % | APROBADO en las 36 celdas del arnés v30, con un descarte previo a 125 %. DPI físicos fuera del entorno medido, NO VERIFICADOS |
| Windows 10, varios monitores y DPI mixto | NO VERIFICADOS |
| Cambio real de pantalla, resolución y alta frecuencia | NO VERIFICADOS |

## 22. Pendientes

[Registro v30](RUST-PENDIENTES-V30.md). Prioridad: suelo y latencia de
Vivo, banco del mezclador sin captura de calentamiento y frescura
de batería al mostrar. La diferencia inicial de Lupa no reapareció.

## 23. Limitaciones

Las pruebas de ventanas propias no acreditan el escritorio del
usuario. El arnés mide tiempos de pared; el tiempo de transferencia
no es CPU exclusiva. No se extrapola el coste al fondo animado de
un usuario ni se atribuyen los datos a una aplicación de fondos.

## 24. Estado del candidato

**REQUIERE CORRECCIONES ADICIONALES.** No se publica v30. Se
conserva la compilación de evaluación en
`%TEMP%\opencode\v30\candidato-v30`, con el EXE de `10951c9`,
2 112 000 B, Rust GNU `1.100.0 (0ef1bc386 2026-11-09)` y SHA-256
`93493A2C917703DE5721FCFD931D606497303C4EEFECE9BD00E78119308BBADD`.
El manifiesto `SHA256SUMS.txt` enumera los dos ZIP, los archivos
fuente y el EXE; SHA-256 del manifiesto
`AE618A4F383113A5B46143117E756D5320194A92E04123FDC56F792391D9F3B4`.
Se cotejaron las tres extracciones de EXE con
el binario, y el LEEME con `tools/README-usuario.txt`. Defender no
detectó amenazas en esas cuatro rutas; PE x64 GUI, icono,
VERSIONINFO 3.7.0.0, manifiesto `asInvoker`/`PerMonitorV2` y
ausencia de marcas del arnés verificados.

## Matriz de validación

| Área | Implementado | Test automatizado | Prueba real | Estado |
|---|---|---|---|---|
| Liquid Glass | Estático, Esmerilado, Vivo | Costes por etapa y comparativo | Fondo propio | Cadencia y meta absoluta pendientes |
| Finder | Vistas, listados, búsqueda y operaciones | Lotes y cancelación | Rutas propias v28/v29 | Shell y externos pendientes |
| Dock | Lupa, eventos y arrastre | 36 celdas de Lupa en v30 | Uso diario pendiente | Parcial |
| Barra superior | Reloj y paneles | Ciclos históricos | Segundo monitor pendiente | Parcial |
| Dynamic Island | Estados y transiciones | 300 ciclos de arnés v30 | Uso diario pendiente | Parcial |
| Centro | Cápsulas, Clásico y controles | Esquinas de arnés v30 | Lectura de brillo y batería contrastada | Parcial |
| Widgets | Reloj, calendario y batería | Omisiones en oculto | Actualización al mostrar pendiente | Bloqueado |
| Música | GSMTC, visualizador, LRC, volumen por app | Pruebas parciales por componente | Sesión real pendiente | No verificado para v30 |
| Spotlight | Búsqueda y navegación | Ciclos e historial de v28 | Datos propios pendientes | Parcial |
| Quick Look | Vista previa y cancelación | Espacio marcado de v30 | Espacio físico pendiente | Parcial |
| Bandeja | Desbordamiento nativo y monitor | Dobles y `TaskbarCreated` en ventana propia | Bandeja secundaria pendiente | Parcial |
| Rendimiento | Reposo y trazas | Muestreo por ventanas | Fondo propio controlado | Ver valores y límites |

## VALIDACIÓN MANUAL RESERVADA AL USUARIO

Usar [el procedimiento manual](RUST-VERIFICACION-MANUAL.md#ronda-v30-validación-reservada)
con la versión publicada v28. La compilación de evaluación no
sustituye a la entrega estable.
