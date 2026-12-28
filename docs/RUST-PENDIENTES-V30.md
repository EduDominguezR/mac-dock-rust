# Registro de pendientes v30

El [registro v28](RUST-PENDIENTES-V28.md) conserva el alcance de sus
pruebas cerradas. Esta tabla separa los resultados del ejecutable en
evaluación de las pruebas históricas de v28.

| Área | Estado y evidencia |
|---|---|
| Vivo, fondo cambiante | **BLOQUEADO** para publicación. CPU residual 0,244949 % (límite 0,1 %). Hay mejora en tres ventanas intercaladas, pero la espera global tras la captura puede dejar la cadencia por debajo de 1/s, y la espera del agrupador puede retrasar un cambio urgente. Sin cotejo de fotogramas del candidato. [Medición](RUST-PRUEBAS-FINAL.md#vivo-con-fondo-cambiante). |
| Finder: estados y trabajo asíncrono | **CERRADO** para la revisión de `listing_error`, `read_entry` y `enumerate_batches`: códigos Windows de acceso, ruta, red y unidad diferenciados; primer error conservado en el listado, con generación por lote. Los casos de arnés, lista parcial y ruta larga se remiten a B1–B5 de v28. |
| Finder: shell, proveedores externos y cierres adversos | **BLOQUEADO**: falta una forma aislada de atribuir a la prueba el diálogo del shell y el destino OLE; tampoco se fuerza una desconexión del escritorio real ni se hidrata OneDrive. Las pruebas nativas de clasificación no validan la interacción. |
| Dock, barra superior, Isla y Centro en escritorio real | **NO VERIFICADO**: no se cambiaron DPI, monitor, modo de pantalla ni accesos del usuario. En v30 pasaron los casos de indicador de Explorer, exclusión de utilidades con barra superior, borrado de muestra del ecualizador y esquema de cápsulas. Las 36 celdas de Lupa y las esquinas y transiciones de v28 siguen siendo evidencia histórica. |
| Bandeja y barra de tareas | **CERRADO** para revisión de selección de monitor: `tray_worker.rs` filtra por clases nativas y PID de Explorer, y usa `MonitorFromWindow` contra el monitor del ancla. COM MTA y la generación de peticiones permanecen en el trabajador. Pasaron los dobles de restauración de bandeja secundaria, carrera de `TaskbarCreated` y diferencias de pantalla completa. Segundo monitor, bandeja ajena y proveedor UIA colgado **NO VERIFICADOS**. |
| Lanzador | **NO VERIFICADO** para latencia y escritura visible de v30. Pasaron `damaged_catalog_is_rejected_without_rewriting_it`, `load_catalog_completes_off_ui_thread` y el cotejo de idioma y ajustes de la cabecera de caché; los 42–45 ms cálidos son de v28. La presencia en el catálogo no acredita que una aplicación se abra. |
| Widgets ocultos | **BLOQUEADO** para acreditar la recuperación del widget Baterías: `update_batteries` omite también la copia de datos cuando está oculto. Al mostrarse, `show` dibuja la última copia, sin sincronizarla con BatteryHub. El contador unitario comprueba omisiones, no la frescura al volver a mostrar. |
| Música y volumen por aplicación | **NO VERIFICADO** con sesiones reales. La reproducción, el bucle WASAPI y el mezclador por aplicación necesitan una muestra propia; no se manipularon sesiones ajenas. El visualizador se documenta como mezcla del sistema. |
| Quick Look y Spotlight | **NO VERIFICADO** para recorridos físicos de v30. Sigue vigente para v28 la evidencia de 20 aperturas y cierres de Quick Look desde Explorer, y las pruebas previas de historial y búsqueda de Spotlight. |
| Estabilidad nativa | **BLOQUEADO** para completar la validación de FFI y reentrada de v30. La revisión de captura encontró un contrato GDI pendiente: `GetDIBits` se llama con el bitmap aún seleccionado en el DC compatible. No se observó fallo reproducible del escenario que justifique alterar esa ruta durante este cierre. |
| CoreMessaging `0xE0464645` | **ABIERTO**. Evento histórico `28246`, WER `28247–28248`, sin pila que permita atribuirlo. No se afirma un arreglo. |
| Compatibilidad y mantenimiento real | **NO VERIFICADO**: Win y Espacio físicos, Windows 10, segundo monitor, DPI mixto, alta frecuencia, juegos, periféricos, instalación, desinstalación, actualización y reversión reales. |

Resultados unitarios de aplicación:
`%TEMP%\opencode\v30\cristal-tests-app-202844991`.
