# Continuación v5 tras la alerta de Defender

Punto de partida: `5463e45`. El [inventario de Defender](RUST-DETECCION-DEFENDER.md)
corresponde a ese árbol. `prueba\MacDock.exe` y los paquetes quedan fuera
de esta ronda. Hubo cambios locales preexistentes en `RUST-PROGRESO.md`,
Finder, Dock, Lanzador, el punto de entrada, el módulo de animaciones
y `macdock-native/src/lib.rs`, además de una eliminación local de
`RUST-ANIMACIONES.md`. Se conservaron; la documentación nueva se registra
aquí y en la matriz de validación.

| Punto | Estado y evidencia |
|---|---|
| 1. Carpetas conocidas | **PENDIENTE** en el árbol de trabajo. `2f8e9fe` documenta y corrige en el árbol comprometido la causa: favoritos construidos con `USERPROFILE` y nombres de carpetas físicas. La búsqueda de `USERPROFILE` en ese árbol solo encontró el fallback nativo. Los cambios locales afectan `finder_window.rs`, `main.rs` y el resolvedor de `macdock-native/src/lib.rs`; es necesario resolver qué versión conservar antes de acreditar el arreglo en este escritorio. |
| 2. Indicador de Explorer | **PENDIENTE** en el árbol de trabajo. `3a6dfe6` distingue clases de ventana de archivos y filtra visibilidad, ocultación DWM, propietarios y ventanas de herramienta; reevalúa el punto cuando cambia la lista de ventanas. `dock_window.rs` tiene cambios locales en esa misma ruta. Falta verificar la versión seleccionada y no hubo juez C# autorizado para la puerta de píxeles. |
| 3. Medios ficticios | **APROBADO en pruebas aisladas**, integración real **NO VERIFICADA**. `b7e7667` elimina las dos pasadas que inventaban metadatos a partir de ventanas y procesos y acepta solo una sesión GSMTC externa en pausa o en reproducción, con metadatos. `44d07ec` limpia posición, carátula y letras al desaparecer la pista o desactivar Música en Isla. El arnés recibió una muestra en pausa seguida de una respuesta vacía y registró `compacta_sin_pista=true`, sin consultar GSMTC real. Falta medir la cadencia en reposo. |
| 4. Animaciones | **PENDIENTE**. La auditoría por efecto, tiempos de código C# e interrupciones está en `5463e45:docs/RUST-ANIMACIONES.md`; el archivo tiene una eliminación local que se preservó. `anim_engine.rs`, `macdock-dock/src/animations.rs`, Dock y Lanzador también tienen cambios locales superpuestos. No hay mediciones comparables de p50/p95/máximo, CPU ni recursos tras 60 repeticiones. |
| 5. Isla: transiciones | **PENDIENTE**. Se revisó el resorte y el fundido existentes en `island_window.rs` y la referencia C# en `DYNAMIC-ISLAND-MOTION.md`. Falta acordar el módulo común que se conserva, probar cada transición a 60 Hz y medir 60 ciclos. 144 Hz y fluidez visual **NO VERIFICADOS**. |
| 6. Ojos | **APROBADO en pruebas aisladas**. `13d40f4` corrige el plazo y conserva las coordenadas de punto flotante. `92bfc42` añade doble parpadeo ocasional, mirada gradual y guiño por clic aunque el parpadeo automático esté apagado. El arnés registró dos cierres. El dibujado de ojos abiertos, entrecerrados, cerrados y el guiño se probó en los dos temas a 100/125/150 %. CPU de 180 s y aspecto en el escritorio habitual **NO VERIFICADOS**. |
| 7. Reproductor | **APROBADO en pruebas aisladas**. `eed4ec1` separa la etiqueta de la onda y deja la letra debajo de título y artista. `2332d33` añade Pequeño (85 %), Mediano (100 %) y Grande (120 %), limitados al área de trabajo; las configuraciones antiguas conservan Mediano. Ajustes, persistencia, cambio de tamaño conservando el HWND y coordenadas del transporte probados. Borde con vidrio real, movimiento entre monitores y ciclo PCM **NO VERIFICADOS**. |
| 8. Cristal | **APROBADO en pruebas aisladas** el primer fotograma de la capa común (`e0a8068`): 24 combinaciones de dos modos, cuatro fondos sintéticos y tres escalas; la base se conserva hasta recibir el fotograma y no hay píxeles fuera del recorte. Matriz visual de todas las superficies, vistas previas del producto, identidad del Dock Estático y consumo **NO VERIFICADOS**. |
| 9. Ajustes | **APROBADOS en pruebas aisladas** búsqueda, foco, desplegable y restablecimiento del Dock (`67c3f87`). Se eliminaron duplicados de General; las opciones del Dock y el control de diagnóstico tienen una sola ubicación. Los controles de energía de MacDock quedan en General porque «Windows y energía» muestra una vista especial de solo lectura. No existe un ajuste de posición del Dock para trasladar. |
| 10. Centro y barra | **APROBADO en arnés** el recuento de A1. De 8,4 a 11,6 s: 0 pinturas e invalidaciones en reposo, con Aplicaciones y con Vivo sobre un fondo estable. Un `WM_MOUSEMOVE` al Centro propio produjo 1 pintura y 1 invalidación en 1,047 s, seguido de cinco muestras sin pintura. A2 conserva `21beeba`: WinEvent y lectura real de visibilidad en modo pasivo, con backend falso probado. Parpadeo y barra en el escritorio habitual siguen **NO VERIFICADOS**. |
| 11. Finder y mezclador Clásico | **APROBADO en arnés** `FinderRueda` sobre 2048 archivos aislados, por ruta y SHA-256 de Cargo. `52e960e` lleva el fallo y «Reintentar» a Clásico: el proveedor antes publicaba el mismo resultado para fallo y lista vacía, o no publicaba una generación nueva si no abría el endpoint. La prueba distingue vacío, fallo y plazo de 3 s. La extracción final de Finder y la inspección visual de la carpeta real quedan **PENDIENTES** por los cambios locales superpuestos y la matriz pendiente. |
| 12. CPU de COMPLETO | **NO VERIFICADA**. Eliminar el fallback quitó enumeraciones de procesos y ventanas de la ruta sin medios. Se preparó el mismo `config.ini` histórico, con el arnés escaneado, pero la ventana no adquirió el primer plano. Se cerró normalmente la instancia de prueba sin iniciar los 180 s. No se sustituye el **0,22418 %** histórico. |
| 13. Escritorio, DPI y PCM | **APROBADA** la prueba sintética de DPI ya existente (`bc935b9`). Win+D y Peek reales, y el ciclo del visualizador con una salida aislada, **NO VERIFICADOS**. No se añadió TOPMOST, SetParent, inyección ni ganchos. Detectar la sesión propia y el tono no prueba el ciclo de loopback. |
| 14. Documentación | Matriz actualizada; BASE, COMPLETO y techo de **23 MiB Private** siguen en `RUST-MEMORIA.md`. `RUST-PROGRESO.md` se preservó por su edición local. |
| 15. Calidad | Formato y Clippy `-D warnings`: **APROBADOS** en el árbol probado, con aviso de Cargo por compartir `main.rs` entre el binario y el arnés. 338 pruebas sin arnés y 218 con arnés en los paquetes que lo admiten; una consulta de hardware excluida. Los 39 SHA-256 de C# coinciden. Árbol limpio y lote de 60 ciclos: **PENDIENTES**. `d641404` obtiene el ejecutable de escritorio de `cargo test --no-run` y lo escanea antes del lanzamiento. Solo se ejecutaron casos individuales, no el lote. |
| 16 y P2 | **NO APLICA** en esta ronda por instrucción del usuario. No se creó ningún release ni paquete, ni se accedió al ejecutable detectado. |

### Lectura de carpetas reales

Solo enumeración de primer nivel y atributos, sin abrir contenidos ni
solicitar iconos/miniaturas. Máscaras de atributos, sin nombres:

| Carpeta conocida | Entradas por máscara | Total |
|---|---|---:|
| Documentos | `0x10`: 8; `0x20`: 9; `0x26`: 1 | 18 |
| Escritorio | `0x20`: 15; `0x26`: 1 | 16 |
| Imágenes | `0x10`: 2; `0x11`: 2; `0x20`: 1; `0x26`: 1 | 6 |
| OneDrive | `0x10`: 4; `0x11`: 3; `0x26`: 1 | 8 |

No aparecieron los atributos de recuperación, desconexión o punto de
reanálisis en esas entradas. La ausencia de marcadores detectables en
ese nivel no valida un marcador real ni la interfaz del Finder.

### Cristal: revisión de rutas

| Superficie | Hallazgo y causa | Pendiente o comprobación |
|---|---|---|
| Dock | El motor común recibe su perfil; la rama Estático evita la captura. | No se cambió su dibujo en esta ronda. Identidad de píxeles **NO VERIFICADA**: sin juez C# ni hash de referencia válido para el árbol local. |
| Barra superior e Isla | Usan `glass_engine::Layer` con perfil y geometría propios; `Layer::draw` recorta al radio recibido. | Comparar radio, contraste y recorte con las cuatro clases de fondo. |
| Centro y Lanzador | Usan `CaptureStream` y exclusión WDA en sus ramas compatibles; las opciones heredadas y los perfiles explícitos eligen caminos distintos. | Verificar el primer fotograma y el fallback en ambos estilos del Centro; la muestra A1 solo acredita reposo tras estabilizar. |
| Spotlight, Finder y OSD | No se identificó una conexión al motor Live en las rutas de dibujo revisadas. | Antes de añadir captura, comprobar si el material propio necesita vidrio y medir el coste. |
| Widgets | La capa de apariencia comparte el capturador y configura exclusión propia. | Sigue sin medir el recorte y la visibilidad con el escritorio real; Estático es la comparación de menor coste. |
| Reproductor | Capa común separada del contenido de la tarjeta. | Alfa aprobado fuera de la franja de antialias en el render Estático de prueba; no se reproduce el borde reportado con el vidrio real. |

No se acreditó ningún defecto visual de esa matriz por lectura de
código. Se mantienen los valores de inicio. Para decidir con mediciones:
comparar Estático y Escarchado en Centro/Lanzador, y conservar Estático
como referencia del Dock, barra superior, Isla, widgets y reproductor
hasta medir el coste de cada modo.

### Propuesta de orden de Ajustes

| Ubicación actual | Destino propuesto |
|---|---|
| Dock: Tamaño de iconos, Magnificar iconos, Magnificación y Ocultar automáticamente | Dock: primeras filas, en ese orden; Magnificación queda subordinada a Magnificar iconos. No se identificó un control existente de posición del Dock en esa sección. |
| Liquid Glass: opciones del Dock | Mantener su única edición en Liquid Glass; referencia desde Apariencia del Dock, sin duplicar claves. |
| Dock: Lanzador y botón Inicio; opciones de periféricos asociadas al Dock | Dock ▸ Elementos del Dock. Las funciones propias de Lanzador y las preferencias comunes de periféricos quedan en su sección. |
| Dock: Reservar espacio; Avanzado: Diagnóstico | Dock ▸ Avanzado, plegado. «Reservar espacio» explica que reduce el área de trabajo para otras ventanas. |
| General: App Nap, gancho de escritorio, límite de frecuencia | Mantener un único control por ajuste global. Menú del escritorio en Avanzado; energía en Windows y energía, sin cambiar permisos ni valores. |
| General y sus secciones: Barra superior, Isla y Tema automático | Dejar cada interruptor en su sección funcional (Barra superior, Isla dinámica y Apariencia), manteniendo la búsqueda global. |

Los informes y hashes quedaron en `%TEMP%\opencode\macdock-v5-*.log`;
el arnés de Finder, A1 y el intento de COMPLETO usó
`DF2B53FFBE540750B0FEA33F5FE3835FBD9CDD86D7D87C36B48F87D98944BA4A`.

### Evidencia de Isla, Ajustes y tamaños

| Prueba | Resultado |
|---|---|
| `MACDOCK_TEST_ISLA_WINDOW`, `validar-rust` con ejecutable de `cargo test --no-run` | SHA-256 `730BA1E9B4FE2598057927C314886318445079E695B3E578EE2EF87DEF091E50`; 123 fotogramas a 120 DPI, p50 0,77 ms, p95 2,88 ms, máximo 5,53 ms y ninguno sobre 16 ms. Es coste de dibujado de una secuencia del arnés, sin comparación antes/después ni medida de cadencia, CPU o estabilidad de 60 ciclos. |
| `validar-rust.ps1 -CasoArnes Ajustes` | Aprobado en la edición de texto aislada; SHA-256 `BA4CEA4B003F10468445088ABAFE9DBC6E4D969B137C2DCC19A051A991CF152A`. La interacción con el plegado del Dock se probó aparte mediante las rutas de teclado de Ajustes. |
| Unitarias dirigidas | `macdock-island`: 12 aprobadas; `macdock-core`: 24; `macdock-app`: 185 con arnés y 185 sin arnés, una consulta de hardware filtrada en cada corrida. Formato y Clippy del workspace aprobados; sigue el aviso de Cargo por compartir `main.rs`. |
