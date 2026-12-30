# Inventario de subsistemas de MacDock Rust (cierre v30)

Estado verificado al entrar en v30 sobre `cdeadf3` y la entrega
v28 publicada. Fuente: auditoría de código y evidencias de v28/v29.
`NO VERIFICADA` significa que no existe medición o prueba propia
que acredite el comportamiento; `implementado` no implica validado.

| Subsistema | Estado actual | Evidencia | Problema | Acción |
|---|---|---|---|---|
| Runtime | Arranque aislado, instancia única, `--datos`, cierre normal, trabajadores `ui_worker`, `radio_thread`, bandeja y captura | 433 pruebas por variante; 203 aperturas en 900 s; 50 arranques v27 | Ninguno registrado en las puertas; `panic=abort` en release, por lo que `catch_unwind` es inerte en producción | Auditar desenrollado y rutas de pánico sin introducir cambios no demostrados |
| Dock | Lupa, magnificación, indicadores, favoritos, arrastre, menú contextual y modo juego | 36 celdas de Lupa (p95 máx. 10,98 ms), 60 ciclos, 300 reentradas, v29 20 aperturas de Quick Look | Autoocultación y ocultación por juego sin acreditar en escritorio; física no verificada | Conservar; revisar solo defectos demostrables |
| MenuBar | Reloj, paneles y accesos; configuración independiente | 60 ciclos y 300 reentradas; 10 secuencias de desbordamiento en v23 | No se comprobó en escritorio real con fondo ajeno | Conservar y documentar límites |
| Isla | Cápsula centrada, estados, GSMTC y transiciones | 300 ciclos de Isla; `docs/DYNAMIC-ISLAND-MOTION.md` | Juego y DPI físicos pendientes | Conservar |
| Finder | Iconos, lista, columnas, galería, búsqueda, operaciones y vistas previas | `docs/RUST-PENDIENTES-V28.md` (B1–B5), 20 000 entradas, columna con rama, datos dañados y ruta de 347 caracteres | Cancelación real de shell, portapapeles aislado, OLE y proveedores externos sin acreditar | Revisar rutas de error y mantener bloqueos documentados |
| Quick Look | Ventana propia, formatos, cancelación y cierre | v29: 20 aperturas y 20 cierres desde Explorer de prueba (33–81 / 39–55 ms) | Espacio físico y formatos personales pendientes | Conservar camino verificado |
| Spotlight | Búsqueda, cálculo e historial | 60 ciclos; historial dañado y `SpotlightHistory=0` | Índice externo y uso personal pendientes | Conservar |
| Centro | Clásico y Cápsulas, controles, volumen y brillo | 48 esquinas; volumen reversible en v27; 433 pruebas | Hardware real y cambios de brillo no ejecutados | Conservar |
| Ajustes | Persistencia INI, opciones y BOM | 433 pruebas; `unreadable_config_is_preserved`; persistencia verificada | Permisos reales del directorio de datos fuera de la carpeta aislada | Conservar |
| Widgets | Reloj, calendario y batería con BatteryHub compartido | `docs/RUST-WIDGETS.md`; 29 pruebas con dobles | Correspondencia visual de referencia limitada | Revisar suspensión de actualizaciones cuando están ocultos |
| Música | GSMTC único, PCM por bucle de retorno y letras LRC | Pruebas unitarias y nativas; sin sesión ajena | Sesiones reales, Bluetooth y PCM en escritorio pendientes | Revisar propiedad y suspensión sin tocar sesiones ajenas |
| Volumen por aplicación | Sesiones Core Audio, mezclador y rueda sobre el icono | Dobles de volumen y tono propio del arnés | La detección de una sesión no prueba el recorrido de la rueda ni el aislamiento del volumen maestro | Probar solo con sesión y ventana propias |
| Liquid Glass | Estático, Esmerilado y Vivo; sondeo 32×24, recaptura y cadencia de cambios sostenidos | `docs/RUST-PRUEBAS-FINAL.md#ronda-v29`: fijo 0,040004 %; cambiante 0,447464 %; captura 17,72 ms | Vivo con fondo cambiante supera 0,1 %; sigue **NO APROBADA** | Medir fases y aplicar solo un ahorro demostrado sin cambiar píxeles |
| Memoria | Cachés acotadas, trabajadores y liberación de recursos | 11,84 MiB fijo; 900 s sin eventos; 39 C# intactos | Ninguna fuga sostenida registrada en las puertas | Cotejar Private, WS, handles y GDI/USER en el comparativo |
| Distribución técnica | Configuración, manifiesto `asInvoker`/`PerMonitorV2`, recursos y VERSIONINFO | Inspección del PE y cotejo de los artefactos v28 | Configuración física fuera del entorno medido | Contrastar arquitectura, manifiesto, versión y recursos de la evaluación |
