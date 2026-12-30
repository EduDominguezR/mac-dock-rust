# Rust: auditoría B5 y reproducción en escritorio aislado

Referencia: `src/Dock.cs`, `src/MenuBar.cs`, `src/Ajustes.cs`, `src/Launcher.cs`,
`src/Spotlight.cs`, `src/Finder.cs`, `src/Island.cs` y las ventanas que llaman.
«Conectado» significa que la opción llega a código de ejecución. La comparación
por código o una prueba unitaria no confirma el comportamiento del escritorio.

## Configuración

| Opciones INI | Consumidor y hallazgos |
|---|---|
| `IconSize`, `Magnification`, `Magnify`, `AutoHide`, `ReserveSpace`, `HideTaskbar` | Dock: medidas, lupa, ocultación, reserva y gestión de barra. El arnés no oculta ni altera la barra real. |
| `AutoRefresh`, `AppNap`, `HotCorners`, `LanzadorEsquina` | Dock: alimentación, EcoQoS y esquinas. B5 conectó la frecuencia y la acción de abrir el Lanzador; se probó la selección pura de Hz. |
| `MenuBar`, `MenuBarAutoHide`, `BarraMinima`, `MenuSistemaCompacto` | Barra superior: creación, ocultación, vista compacta y menú. Ventanas de otras apps que ocupan el área de trabajo: revisión por código. |
| `AutoTheme`, `LightFrom`, `DarkFrom` | Dock: el horario ahora se aplica, incluidos los intervalos que cruzan medianoche; escritura real del tema no probada. |
| `UseFinder`, `InicioEnDock`, `LanzadorEnDock`, `LanzadorEnBarra` | Inserción de entradas y rutas de apertura. Explorer respeta `UseFinder` cuando no hay una ventana de esa entrada que activar. |
| `Spotlight`, `LanzadorAtajo`, `LanzadorTeclaWin`, `QuickLookExplorer`, `DesktopMenu` | Mensajes de atajo y ganchos. B5 conectó los cuatro primeros; `DesktopMenu` ya tenía consumidor. No se enviaron atajos globales ni se abrió el Explorador del usuario. |
| `SpotlightHistory`, `FinderHidden`, `FinderDefaultView` | Spotlight deja de leer y escribir los recientes sin borrarlos al desactivar el historial. Finder aplica visibilidad de ocultos y vista inicial. |
| `LanzadorBuscadorWeb`, `LanzadorCategorias`, `LanzadorAncladosIniciales`, `LanzadorHerramientas` | Lanzador: motor, categorías y siembra única. B5 aplica herramientas del sistema a la cuadrícula inicial y grupos; la búsqueda sigue pudiendo encontrarlas. |
| `LanzadorVidrio`, `LanzadorPerfilVidrio`, `LanzadorVidrioIntensidad`, `LanzadorVidrioDesenfoque` | Material de Lanzador. Perfiles de cristal son una opción adicional de Rust. |
| `BatteryHub`, `BatteryHubDevice`, `PerifericosDock`, `PerifericosIsla`, `PerifericosCentro`, `PerifericosPorcentaje`, `PerifericosLado`, `PerifericosColor`, `PerifericosForma` | Proyección de lecturas: B5 aplica alias y ocultación y separa la visibilidad de cada superficie. Edición interactiva de alias/ocultación y periféricos reales: pendiente. |
| `Clock12h`, `Diagnostico` | Relojes y trazas del producto. El mosaico del Dock abre la portada del Centro. |
| `AnimApertura`, `AnimVentanas`, `AnimAbrirScale`, `AnimMinGenie`, `AnimGenieVel`, `AnimCerrarScale`, `VistaPrevia` | `AnimApertura` es migración del INI. Las demás llegan a animación/miniatura; no se animaron aplicaciones del usuario. |
| `VolumeHud`, `VolumeHudStyle`, `VolumeHudPosition`, `VolumeHudDurationMs` | Indicador del sistema conectado: paso de 1/16, silencio, segmentos/barra, posición y duración. Registro global, bloqueo de sesión y salida de audio reales no probados. |
| `VolumenAppDock`, `VolumenAppMenu`, `VolumenAppCentro`, `VolumenAppPaso`, `VolumenAppOsd`, `VolumenAppOsdSeg`, `VolumenAppAgrupar`, `VolumenAppSistema`, `VolumenAppOcultas` | Opciones adicionales de Rust. Dock y barra usan el trabajador de volumen; Centro tiene mezclador. No se modificó audio real. |
| `Isla`, `IslaMedia`, `IslaLetras`, `IslaPrioridad`, `IslaBateria`, `IslaUmbralBateria`, `IslaAvisoSeg` | Isla: presencia, música, letras, prioridad y avisos. B5 conecta el cruce de batería baja y la duración, con prueba pura del umbral. |
| `IslaTamano`, `IslaOjos`, `IslaParpadeo`, `IslaReposo`, `IslaBrillo`, `IslaVidrio`, `IslaBrilloCaratula`, `IslaAncho`, `IslaEscala`, `IslaTema` | Apariencia y escala. B5 separa escala visual de DPI al guardar un desplazamiento. |
| `IslaRecordarPanel`, `IslaUltimoPanel`, `IslaModo`, `IslaPanelHoy`, `IslaPanelSistema`, `IslaAnimaciones`, `IslaAutoContraer`, `IslaExpandirHover`, `IslaExpandirEventos`, `IslaAutoContraerSeg`, `IslaExpandirHoverMs` | Modelo y navegación. B5 guarda y restaura Música/Dispositivos. Configuración completa de la Isla desde la interfaz y paridad visual de las transiciones: pendiente. |
| `IslaPosicion`, `IslaSeparacion`, `IslaMovible`, `IslaDX`, `IslaDY`, `IslaClima`, `IslaCiudad` | Posición y clima. Caché validada por ciudad y fecha; el acceso de red va fuera de UI. La ciudad configurada en el INI se usa; el editor de ciudad de C# no está disponible en Ajustes Rust. |
| `MusicaLetrasEnLinea`, `MusicaCentro`, `MusicaVentana`, `MusicaVisualizador` | Superficies de audio adicionales de Rust; las lecturas del reproductor no se usaron para iniciar reproducción. |
| `CentroEstilo`, `CentroPiezas`, `CentroVidrio`, `CentroPerfilVidrio`, `CentroVidrioIntensidad`, `CentroVidrioDesenfoque`, `CentroOrden`, `CentroTamanos` | Centro: diseño y ordenar/redimensionar piezas. El selector B3 modifica el estilo persistido. |
| Entradas `Widget.*`, reloj de widget y perfiles ópticos de superficies | Opciones adicionales de Rust, con consumidores en `widgets.rs` y `glass_engine.rs`. No equivalen a opciones de C# en esta rama. |

## Interacciones y ventanas

| Entrada | Comparación y estado |
|---|---|
| Dock: Inicio, Lanzador, menú del sistema, reloj | Inicio remite a Windows; Lanzador y Centro cierran con una segunda petición. El reloj conserva el mosaico pulsado y ancla el Centro por encima del Dock, como C#. |
| Dock: app, Explorer, separador | App compara raíz y propietario de la ventana activa. Finder según `UseFinder`; separador no interactivo. |
| Dock: Descargas, pila, periféricos, Papelera | Abren la pila, popup o Papelera; Descargas reinicia la insignia. Queda pendiente el observador de nuevas descargas que actualiza la insignia y el de anclados de la barra de tareas de Windows. |
| Dock: arrastres | Anclados reordenables; `WM_DROPFILES` admite anclar, reciclar, copiar/mover y pasar rutas. Falta el indicador OLE de destino y efecto previo a soltar de C#. |
| Barra: logo, app, Lanzador, bandeja, reloj | Menú del sistema, menú de app, Lanzador, bandeja y calendario/notificaciones, respectivamente. Rueda de audio de la app es adicional de Rust. |
| Barra: Wi-Fi, volumen, batería y Centro | Las cuatro zonas abren la portada, como C#. Un cajón requiere pulsar su control dentro del Centro. |
| Lanzador, Centro, Ajustes, Finder, Spotlight, Quick Look, Periféricos | Ventanas con rutas de apertura/cierre del runtime. El test anterior no comprobaba por ciclo el contenido de ventana y el del Launcher no ejercía búsqueda y rueda. |
| Dock, barra, Isla, widgets, volumen del sistema, reproductor, menús, pilas, miniaturas y confirmaciones | Superficies revisadas por sus rutas de creación/destrucción; las acciones de energía, audio, archivos y procesos del usuario quedan fuera de las pruebas de ventana. |

## Reproducción con datos reales

Se copió `config.ini` de solo lectura y se comprobó SHA-256 coincidente. Cada
variante usa su propia carpeta `--datos`, con una copia de `Apps\*.lnk` (dos
archivos) y `order.txt`. El Lanzador lee además el menú Inicio y las aplicaciones
instaladas reales. `Diagnostico=1` se activó en las copias. Dock centrado abajo;
`IslaPosicion` corresponde a la Isla, desactivada en esta configuración.

Claves efectivas distintas frente al arnés anterior (incluye `Diagnostico`,
cambiada adrede en la copia):
`AnimVentanas`, `AutoRefresh`, `BatteryHub`, `CentroOrden`, `CentroTamanos`,
`CentroVidrio`, `CentroVidrioDesenfoque`, `CentroVidrioIntensidad`, `DesktopMenu`,
`Diagnostico`, `FinderDefaultView`, `FinderHidden`, `HideTaskbar`, `IconSize`,
`InicioEnDock`, `IslaAncho`, `IslaAutoContraer`, `IslaBateria`, `IslaCiudad`,
`IslaClima`, `IslaDX`, `IslaDY`, `IslaEscala`, `IslaExpandirEventos`, `IslaLetras`,
`IslaMedia`, `IslaModo`, `IslaOjos`, `IslaParpadeo`, `IslaPosicion`, `IslaTamano`,
`LanzadorBuscadorWeb`, `LanzadorCategorias`, `LanzadorTeclaWin`,
`MenuBarAutoHide`, `PerifericosColor`, `QuickLookExplorer`, `VolumeHudDurationMs`.

- Reloj: 125 % real y layout 100 % simulado, con/sin lupa. Se movió el cursor al
  mosaico dibujado y se verificó la ventana bajo el punto antes de enviar los
  mensajes. También abrió con Ajustes y Lanzador abiertos o recién cerrados.
  A 125 % con lupa, un clic que terminó nueve píxeles después pasó de índice 6
  (reloj) a índice 7. Antes se cancelaba en `WM_LBUTTONUP` y no había snapshot ni
  trabajo para el Centro. Después activa el índice pulsado, consume `open_centro`,
  muestra una ventana y solicita sus datos a `ui_worker`. El Centro se sitúa
  sobre el ancla y usa el área de trabajo del monitor.
- Lanzador: con 140 entradas reales y sin inyectar demora, todos los pasos
  respondieron en menos de 500 ms; la primera tanda de iconos tardó 302 ms. Con
  una demora controlada de 750 ms en `shell_icon`, el watchdog falló a los 513 ms
  durante la apertura, con un `.lnk` real del menú Inicio. Tras mover la
  extracción al trabajador, el mismo test pasó (40 ms apertura, 4 ms escribir,
  3 ms rueda, 0 ms clic, 2 ms cierre). El clic registra el destino pero no lanza
  una app. No se confirmó un acceso lento a OneDrive, red, ni un bloqueo
  espontáneo de COM.

**NO VERIFICADO**: el síntoma exacto en el escritorio del usuario; DPI real
100 %, otros monitores y estados de ocultación real de la barra de Windows;
arrastre externo real, teclas globales, cambios de vídeo/audio, reproducción,
periféricos y servicios meteorológicos reales.
