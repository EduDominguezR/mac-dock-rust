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
| 1. Carpetas conocidas | **APROBADO en pruebas aisladas** tras `41942be`. Los cambios locales coincidían con `8990880`; se reaplicó la corrección `2f8e9fe`, incluida la migración en memoria de favoritos y su test. |
| 2. Indicador de Explorer | **APROBADO en pruebas aisladas** tras reconciliar `3a6dfe6`. Se revalidó la prueba de filtros y retirada tras el cierre. Píxeles del indicador con ventanas reales **NO VERIFICADOS**. |
| 3. Medios ficticios | **APROBADO en pruebas aisladas**, integración real **NO VERIFICADA**. `b7e7667` elimina las dos pasadas que inventaban metadatos a partir de ventanas y procesos y acepta solo una sesión GSMTC externa en pausa o en reproducción, con metadatos. `44d07ec` limpia posición, carátula y letras al desaparecer la pista o desactivar Música en Isla. El arnés recibió una muestra en pausa seguida de una respuesta vacía y registró `compacta_sin_pista=true`, sin consultar GSMTC real. Falta medir la cadencia en reposo. |
| 4. Animaciones | **APROBADO en pruebas aisladas; paridad de escritorio PARCIAL**. Se conservó la auditoría y el código de `5463e45`; `10d6248` comparte el cálculo de progreso y la política de movimiento. `4807163` integra los WinEvent del Dock con captura asíncrona cancelable (120 ms), fundido de Cápsulas y fundido/asentamiento del Lanzador. Cobertura unitaria de reversión, reapertura y 60 ciclos; `AnimFueraPantalla` midió 60 repeticiones sintéticas por efecto (p95 máximo 1,971 ms) y `AnimVentanas` una ventana propia. Captura visual externa, cajones reales y CPU/Private/handles/GDI en primer plano quedan **NO VERIFICADOS**: requieren primer plano no concedido y no se forzó. El candidato aislado incluye estos cambios. Detalle en [RUST-ANIMACIONES.md](RUST-ANIMACIONES.md). |
| 5. Isla: transiciones | **APROBADO en arnés** el asentamiento de expansión, contracción y dos transiciones de panel, con p95 ≤2,58 ms a 120 DPI. Sin plazo de fotograma en reposo del caso aislado. Cadencia real, CPU y 60 repeticiones **NO VERIFICADAS**. |
| 6. Ojos | **APROBADO en pruebas aisladas**. `13d40f4` corrige el plazo y conserva las coordenadas de punto flotante. `92bfc42` añade doble parpadeo ocasional, mirada gradual y guiño por clic aunque el parpadeo automático esté apagado. El arnés registró dos cierres. El dibujado de ojos abiertos, entrecerrados, cerrados y el guiño se probó en los dos temas a 100/125/150 %. CPU de 180 s y aspecto en el escritorio habitual **NO VERIFICADOS**. |
| 7. Reproductor | **APROBADO en pruebas aisladas**. `eed4ec1` separa la etiqueta de la onda y deja la letra debajo de título y artista. `2332d33` añade Pequeño (85 %), Mediano (100 %) y Grande (120 %), limitados al área de trabajo; las configuraciones antiguas conservan Mediano. Ajustes, persistencia, cambio de tamaño conservando el HWND y coordenadas del transporte probados. Borde con vidrio real, movimiento entre monitores y ciclo PCM **NO VERIFICADOS**. |
| 8. Cristal | **APROBADO en pruebas aisladas** el primer fotograma de la capa común (`e0a8068`): 24 combinaciones de dos modos, cuatro fondos sintéticos y tres escalas; la base se conserva hasta recibir el fotograma y no hay píxeles fuera del recorte. Matriz visual de todas las superficies, vistas previas del producto, identidad del Dock Estático y consumo **NO VERIFICADOS**. |
| 9. Ajustes | **APROBADOS en pruebas aisladas** búsqueda, foco, desplegable y restablecimiento del Dock (`67c3f87`). Se eliminaron duplicados de General; las opciones del Dock y el control de diagnóstico tienen una sola ubicación. Los controles de energía de MacDock quedan en General porque «Windows y energía» muestra una vista especial de solo lectura. No existe un ajuste de posición del Dock para trasladar. |
| 10. Centro y barra | **APROBADO en arnés** el recuento de A1. De 8,4 a 11,6 s: 0 pinturas e invalidaciones en reposo, con Aplicaciones y con Vivo sobre un fondo estable. Un `WM_MOUSEMOVE` al Centro propio produjo 1 pintura y 1 invalidación en 1,047 s, seguido de cinco muestras sin pintura. A2 conserva `21beeba`: WinEvent y lectura real de visibilidad en modo pasivo, con backend falso probado. Parpadeo y barra en el escritorio habitual siguen **NO VERIFICADOS**. |
| 11. Finder y mezclador Clásico | **APROBADO en arnés** `FinderRueda` sobre 2048 archivos aislados. `bd48b4c` extrae la persistencia de favoritos y anonimiza la matriz: 72 renders, 18 entradas de Documentos y 8 de OneDrive obtenidas solo por atributos; sin marcadores observados. `52e960e` distingue vacío, fallo y espera agotada en Clásico. La navegación real en un marcador y el proveedor real del mezclador siguen **NO VERIFICADOS**. |
| 12. CPU de COMPLETO | **NO VERIFICADA**. `9860959` habilita la activación del Dock aislado y comprueba su PID durante el muestreo. Windows no le concedió primer plano; se cerró normalmente antes de medir. No se sustituye el **0,22418 %** histórico. La rama interactiva `-Candidato` quedó preparada con el SHA-256 del candidato aislado vigente (con las animaciones de `4807163`); comando único y duración (7–9 min) en [RUST-VALIDACION-2.0.md](RUST-VALIDACION-2.0.md). No se ejecutó y no se reintentó el arnés. |
| 13. Escritorio, DPI y PCM | **APROBADA** la prueba sintética de DPI ya existente (`bc935b9`). Win+D y Peek reales, y el ciclo del visualizador con una salida aislada, **NO VERIFICADOS**. No se añadió TOPMOST, SetParent, inyección ni ganchos. Detectar la sesión propia y el tono no prueba el ciclo de loopback. |
| 14. Documentación | Matriz y `RUST-PROGRESO.md` actualizados con las animaciones de `4807163`, la medición interactiva y la puerta final; BASE, COMPLETO y techo de **23 MiB Private** siguen en `RUST-MEMORIA.md`. |
| 15. Calidad | Formato y Clippy `-D warnings`: **APROBADOS** en el árbol `4807163`, con aviso de Cargo por compartir `main.rs` entre el binario y el arnés. 359 pruebas sin arnés en 15 paquetes y 233 con arnés en los dos paquetes que lo admiten; una consulta de hardware excluida por corrida. Los 39 SHA-256 de C# coinciden. `Ciclos` final: `validar-rust-20261221-181928-157`, 60 ventanas por grupo y 120 del Centro, `fallos=0`, `cierres-0xE0464645=0`, arnés `3CF4CF77E47D9DD2ED4101267E733CD65D9C53181D8D3F092805B17B329EEBA3`. Árbol limpio salvo `referencias/`. El lote de escritorio completo no se ejecutó. |
| 16 y P2 | **NO APLICA** en esta ronda por instrucción del usuario. No se creó ningún release ni paquete, ni se accedió al ejecutable detectado. Solo se compiló el candidato aislado, sin ejecutar. |

El candidato aislado v5 vigente se compiló desde `f6c4cca` (código con
`4807163`), tiene SHA-256
`2EF12567C935EECEE43567F6564FD630BDFBCADC41C40ED6B524D9439770945A`, pasó
`Start-MpScan` sin detecciones y no se ejecutó ni publicó; sustituye al
candidato parcial de `bf0042d`. `dist-rust\`, `Releases-rust\`, `prueba\`
y `src\*.cs` no se modificaron.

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
