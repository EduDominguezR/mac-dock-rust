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
| 3. Medios ficticios | **APROBADO en pruebas aisladas**, integración real **NO VERIFICADA**. El fallback `fallback_now_playing` consultaba el título de una ventana del PID audible y usaba su ejecutable como artista; `MacDockWindow` es también el título que el Dock pasa a `LayeredWindow::create`, y MacDock no estaba excluido. La segunda pasada inventaba pistas a partir de procesos con ventana, incluso sin una sesión válida. `b7e7667` elimina ambas pasadas, acepta solo sesión GSMTC externa en pausa o en reproducción con metadatos y no devuelve la muestra anterior cuando la sesión desaparece. Conserva la carátula previa solo por identidad de pista. `media_requires_live_external_session_and_metadata` y la matriz del reproductor probaron estados y píxeles. El Centro C# usaba «Reproductor multimedia» (`src/Saver.cs:1400–1402`); el texto neutro pedido se usa en Rust. Quedan por comprobar la Isla compacta sin pista y la cadencia de detección en reposo. |
| 4. Animaciones | **PENDIENTE**. La auditoría por efecto, tiempos de código C# e interrupciones está en `5463e45:docs/RUST-ANIMACIONES.md`; el archivo tiene una eliminación local que se preservó. `anim_engine.rs`, `macdock-dock/src/animations.rs`, Dock y Lanzador también tienen cambios locales superpuestos. No hay mediciones comparables de p50/p95/máximo, CPU ni recursos tras 60 repeticiones. |
| 5. Isla: transiciones | **PENDIENTE**. Se revisó el resorte y el fundido existentes en `island_window.rs` y la referencia C# en `DYNAMIC-ISLAND-MOTION.md`. Falta acordar el módulo común que se conserva, probar cada transición a 60 Hz y medir 60 ciclos. 144 Hz y fluidez visual **NO VERIFICADOS**. |
| 6. Ojos | **APROBADO** el ciclo de párpados en pruebas; coste y aspecto **NO VERIFICADOS**. `island_window.rs` alimentaba la máquina con azar constante y podía conservar un evento armado al expandir; `BlinkMachine` no se rearmaba sola tras cancelarlo. `13d40f4` cancela el plazo con los ojos inactivos, lo rearma al volver, conserva coordenadas de punto flotante como `src/Island.cs:208–235` y prueba fotogramas intermedios con tiempo y azar inyectados. Faltan doble parpadeo, suavizado de mirada, matriz de ojos por DPI/tema, trazas del arnés y 180 s de CPU. |
| 7. Reproductor | **APROBADA** la matriz de disposición estática al tamaño actual. `eed4ec1` separa la etiqueta de la onda y deja la letra debajo de título y artista; prueba alfa fuera de la franja de antialias en ambos temas y 100/125/150 %. El borde en escritorio con vidrio, los tamaños nuevos y Ajustes de personalización siguen **PENDIENTES**. |
| 8. Cristal | **NO VERIFICADA** la matriz visual y de consumo. Véase el cotejo de rutas debajo. No se cambió el render Estático del Dock ni se acreditó identidad de píxeles. |
| 9. Ajustes | **PENDIENTE**. El mapa previo se deja abajo porque `RUST-PROGRESO.md` tiene cambios locales. No se aplicó ningún traslado de controles; faltan avanzar con el mapa en ese archivo y probar búsqueda, foco, grupos y restablecimiento. |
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
