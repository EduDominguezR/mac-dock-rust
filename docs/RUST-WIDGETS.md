# RUST-WIDGETS - Auditoría y validación de los widgets de escritorio

Al ocultar los widgets se detienen sus temporizadores. En la
evaluación v31, Baterías recibe la copia más reciente que conserva el
Dock antes de preparar el fotograma con el que reaparece. El
[registro v31](RUST-PENDIENTES-V31.md) separa esa comprobación del
reposo medido y de las pruebas con periféricos reales.

En el arnés aislado de v31, la lectura pasó de 19 %, no cargando y
antigua, a 68 %, cargando y fresca al reaparecer. Tres ventanas
ocultas y tres visibles de al menos 180 s: mediana de CPU del
proceso 0,001053 % frente a 0,060204 % y memoria privada 3,90 frente
a 3,93 MiB. En oculto no quedaron temporizadores de los widgets;
al volver se recuperaron. Estas cifras son del arnés de widgets,
no del Dock completo ni de periféricos físicos.

Fecha: 18/12/2026. Base: `e5f2af5` + cambios de esta tanda. Ámbito:
reloj, calendario y batería de periféricos del host de widgets.

Actualización de cierre: calendario y baterías conservan sus cuadrículas;
el contraste del día actual y del arco se documenta en `RUST-PROGRESO.md`.
El reproductor de escritorio dibuja una onda PCM del primer canal de la
mezcla WASAPI y mantiene el aspecto del disco. Los renders cubren los dos
temas; la captura PCM con tono propio y el fondo real siguen pendientes.

## 1. Regla de referencia

### Referencias recibidas para la ronda final

Los nombres de los archivos no coinciden con su contenido visual:

| Archivo | Contenido visual | Tamaño |
|---|---|---|
| `referencias/widgets/calendario.png` | Baterías, dos columnas de anillos | 274 × 316 px |
| `referencias/widgets/bateria.png` | Calendario con cabecera roja y día actual circular | 759 × 480 px |
| `referencias/widgets/escritorio-layout.png` | Reproductor con disco, onda y transporte | 741 × 505 px |
| `referencias/widgets/reproductor.png` | Distribución de escritorio con mosaicos a la izquierda | 527 × 299 px |

Las dimensiones incluyen el fondo cuando aparece. Son referencias
visuales, no recursos que se incorporen al programa. La referencia del
reloj sigue pendiente; el temporizador 25:00 y el visualizador circular
del escritorio quedan fuera del alcance de esta ronda.

Medidas aproximadas sobre las capturas, en píxeles de imagen:

| Contenido | Superficie visible | Elementos observados |
|---|---|---|
| Calendario | x=231–493, y=90–395 (263 × 306) | Cabecera en dos líneas, flechas a la derecha, siete columnas y seis filas; día actual en círculo rojo. |
| Baterías | x=8–270, y=13–315 (263 × 303) | Dos columnas; anillos de unos 60 px, icono central, porcentaje y nombre debajo. |
| Reproductor | x=229–491, y=101–406 (263 × 306) | Disco de unos 116 px, onda a su derecha, título y artista, barra de progreso y tres controles. |
| Escritorio | 527 × 299 | Mosaicos agrupados arriba a la izquierda y Dock centrado abajo; no determina los márgenes reales a otras escalas. |

Las cifras de la tabla son píxeles de los archivos recibidos. La
resolución del escritorio de origen, el DPI y cualquier reescalado de
las capturas son desconocidos. El tamaño de 264 × 306 de MacDock es una
decisión de diseño en unidades lógicas, no una deducción del DPI original.

| Elemento | Relación o ancla visible | Adaptación y diferencia pendiente |
|---|---|---|
| Calendario | Cabecera arriba a la izquierda, navegación alineada arriba a la derecha, cuadrícula de siete columnas debajo. | MacDock localiza el primer día de la semana y añade «Hoy». Falta comparar separación, contraste de fechas adyacentes y fondo en escritorio. |
| Baterías | Diámetro del anillo de unos 60 px frente a un ancho de tarjeta de unos 263 px, cerca de un cuarto. | MacDock usa una trayectoria de diámetro 54 más un trazo de 5, en una tarjeta lógica de ancho 264. Añade texto de estado y paginación cuando hay más dispositivos. Falta comparar peso visual y lectura sobre el fondo real. |
| Reproductor | Diámetro del disco de unos 116 px frente a 263 px de ancho; onda a la derecha y controles debajo de los metadatos. | La ventana independiente conserva esa relación y añade espacio para letras y la etiqueta de mezcla. Falta comparar el fondo y el movimiento con audio propio. |
| Escritorio | Grupo de widgets a la izquierda y Dock centrado abajo. | MacDock coloca las superficies dentro del área de trabajo disponible. Márgenes y visibilidad frente a Win+D/Peek siguen pendientes de escritorio. |
| Reloj | Sin referencia. | Diseño propio; no se evalúa fidelidad exacta. |

Las capturas muestran un solo tema y estado por imagen. Los renders
fuera de pantalla comprueban la adaptación de MacDock, no la fidelidad
del escritorio ni el comportamiento del original a otros DPI.

Muestras RGB puntuales, tomadas de las imágenes originales y no de renders:

| Archivo | Coordenada | RGB | Uso observado |
|---|---:|---:|---|
| `calendario.png` | (80, 91) | (194, 70, 56) | Borde rojo del anillo de batería |
| `calendario.png` | (80, 164) | (243, 244, 245) | Porcentaje claro |
| `calendario.png` | (135, 45) | (19, 29, 35) | Fondo oscuro de la tarjeta |
| `bateria.png` | (300, 150) | (26, 33, 43) | Fondo oscuro del calendario |
| `escritorio-layout.png` | (255, 276) | (250, 250, 248) | Texto claro del reproductor |
| `escritorio-layout.png` | (319, 325) | (255, 254, 251) | Indicador de progreso |

Son muestras de una captura compuesta con fondo, no valores exactos de
una paleta ni una prueba de contraste para las superficies implementadas.

Los widgets se recrean de forma independiente con Rust, Win32 y las APIs
documentadas. No se ha leído, copiado ni traducido código ni recursos de
FamiliarDesktop ni de otro repositorio de terceros. La referencia funcional
es el juez C# del propio proyecto (`src\*.cs`) y la especificación de la
tarea. La fidelidad visual queda **PENDIENTE** de validación en escritorio.

## 2. Auditoría por widget

| Widget | Comprobación | Estado previo | Evidencia | Resultado |
|---|---|---|---|---|
| Reloj | Hora local de Windows, 12/24 h, segundos opcionales, fecha | Completo | `widgets\clock.rs`: `GetLocalTime`, `GetTimeFormatEx`, `GetDateFormatEx`; `next_tick` cambia al minuto o al segundo; las agujas de hora incluyen los minutos; sin temporizador de alta frecuencia | **APROBADO (código y pruebas)** |
| Reloj | Aguja de segundos y redibujo | Completo | `hand_fractions` y `next_tick`; segundos solo cuando la opción está activa | **APROBADO (código y pruebas)** |
| Calendario | Cabecera, navegación, cuadrícula, hoy y selección | Completo | `widgets\calendar.rs`: mes anterior/siguiente, «Hoy», día seleccionado, punto de hoy, cambio de mes y de año, bisiestos y primer día de la semana | **APROBADO (código y pruebas)** |
| Calendario | Idioma y primer día de Windows | Completo | `Locale::windows` usa `GetUserDefaultUILanguage`, `LCIDToLocaleName`, `GetLocaleInfoEx` y `GetCalendarInfoEx`; los nombres de mes y día salen del idioma de la interfaz | **APROBADO (código y pruebas)** |
| Calendario | Hover de celda | **Faltaba** | No había estado de hover, ni `WM_MOUSEMOVE`/`WM_MOUSELEAVE`, ni resaltado | **CORREGIDO**: `day_at`, `hover_at`, `set_hover`, `TrackMouseEvent` y resaltado que no tapa hoy ni el día seleccionado; prueba `hover_tracks_valid_day_cells_only` |
| Calendario | Medianoche y hora del sistema | Completo | `until_midnight`; la selección solo cambia el estado del widget, nunca la hora del sistema | **APROBADO (código y pruebas)** |
| Batería | Lista compartida con Dock y Centro | Completo | `visible_peripherals` alimenta `widgets::update_batteries`; se reutiliza `macdock-battery` y el mismo filtro/orden | **APROBADO (código)** |
| Batería | Conectado, desconectado, sin lectura, lectura antigua | Completo | `PeripheralEntry::status_text`, `FRESH_MS`, `EXPIRED_MS`; filas con rueda y desplazamiento | **APROBADO (código y pruebas)** |
| Batería | Cargando solo si la fuente lo confirma | **Parcial** | Antes solo se distinguía `charging == Some(true)`; no había un estado explícito para «carga no disponible» | **CORREGIDO**: `status` distingue `Some(true)`, `Some(false)` y `None`; con `None` muestra «Carga no disponible»; nunca inventa «Cargando» |
| Batería | Batería interna del equipo separada de los periféricos | **Faltaba** | `system_battery()` existía pero el widget no lo pintaba | **CORREGIDO**: línea «Este equipo: N%» y «· Cargando» solo con confirmación; no se mezcla con las filas de periféricos |
| Integración | Cristal, tema, DPI y multi-monitor | Completo en código | Motor compartido `appearance.rs` (Static/Frosted/Live), opacidad, esquinas, sombra, tema y acento; posición y tamaño persistidos; `SetProcessDpiAwareness` PerMonitorV2; sin `SetParent` ni ganchos globales nuevos | **APROBADO (código y pruebas); escritorio real NO VERIFICADO** |
| Integración | Ventana oculta o widget desactivado | Completo | Ocultar por pantalla completa detiene temporizadores; desactivar elimina la ventana; no queda residente | **APROBADO (código y pruebas)** |

## 3. Hoja de referencia por widget

Las siguientes hojas describen la auditoría anterior a la recepción de las
imágenes indicadas arriba. Sus marcas **SIN REFERENCIA** son históricas y
siguen vigentes para el reloj y para los estados no mostrados.

### Reloj

| Campo | Implementado | Referencia disponible |
|---|---|---|
| Tamaño base | 256 × 188 px lógicos | **SIN REFERENCIA** |
| Contenido | Hora digital o esfera analógica; fecha opcional; 12/24 h; segundos opcionales | Especificación de la tarea |
| Tipografía | Tokens y fuentes del proyecto | **SIN REFERENCIA** |
| Color | Tinta del tema, acento para la hora; tinte neutro legible en claro y oscuro | **SIN REFERENCIA** |
| Estados | Digital/analógica, 12/24 h, con/sin segundos, con/sin fecha | **SIN REFERENCIA** |
| Falta | Captura del reloj de referencia en ambos temas y en los estados anteriores, a 100/125/150 % | — |

### Calendario

| Campo | Implementado | Referencia disponible |
|---|---|---|
| Tamaño base | 292 × 252 px lógicos | **SIN REFERENCIA** |
| Cuadrícula | 7 columnas × 6 filas; primer día según Windows | Especificación de la tarea |
| Cabecera | Mes y año, flechas anterior/siguiente, «Hoy» | **SIN REFERENCIA** |
| Estados | Hoy, seleccionado, hover, mes anterior/siguiente, cambio de año | **SIN REFERENCIA** |
| Color | Tinta del tema; acento para hoy, selección y hover | **SIN REFERENCIA** |
| Falta | Captura de referencia de cabecera, cuadrícula, hoy, selección y hover; nombres de mes/día en el idioma real; ambos temas y tres escalas | — |

### Batería de periféricos

| Campo | Implementado | Referencia disponible |
|---|---|---|
| Tamaño base | 270 × 200 px lógicos | **SIN REFERENCIA** |
| Filas | 4 visibles; rueda y desplazamiento | Especificación de la tarea |
| Estados | Conectado, desconectado, sin lectura, lectura antigua, cargando, carga no disponible | **SIN REFERENCIA** |
| Batería interna | Línea separada «Este equipo» | **SIN REFERENCIA** |
| Color | Tinta del tema y acento del proyecto | **SIN REFERENCIA** |
| Falta | Captura de referencia con cada estado, lista larga, batería interna y ambos temas/escalas; lectura de periféricos reales | — |

## 4. Cambios de esta tanda

### Ronda final: comparación fuera de pantalla

En `%TEMP%\opencode\FINAL-renders` quedaron 84 BMP: 18 de calendario,
24 de batería, 18 de reproductor y 24 de reloj (regresión, sin referencia).
Se probaron los dos temas y 100/125/150 %. Los tres tests de render pasaron.
Los estados de pista son datos de prueba en memoria; no se inicia ni se
controla ningún reproductor.

| Elemento | Referencia relativa al ancho | Render |
|---|---:|---:|
| Calendario, diámetro de hoy | ≈26/263 | 26/264 |
| Baterías, diámetro exterior del anillo | ≈60/263 | 59/264 |
| Reproductor, disco | ≈116/263 | 116/264 |
| Reproductor, pista de progreso | ≈218/263 | 220/264 |

Muestras a las tres escalas: pista del anillo de batería en (74,76),
RGB (80,86,92) claro y (171,177,181) oscuro; centro del disco sin
carátula en (84,84), RGB (216,64,53) en ambos temas. Se verificó
también el color del indicador de progreso en ambos temas. La muestra
del anillo corresponde a la pista, no al arco rojo de la referencia.
Cristal sobre fondo real, contraste e interacción en escritorio siguen
sin validación. La gráfica del reproductor muestra picos de endpoint,
no muestras PCM.

- **Ronda final, calendario:** tarjeta lógica de 264 × 306, mes en coral
  y año gris, navegación a la derecha, iniciales localizadas y 42 celdas.
  Hoy tiene un disco sólido; los días de otros meses se dibujan atenuados
  y no aceptan selección. Se conservan hover y el acceso «Hoy».
  Las tres pruebas de calendario pasan; revisión visual en escritorio pendiente.
- **Ronda final, baterías:** tarjeta lógica de 264 × 306, cuatro casillas
  en dos columnas, anillos de 59 unidades exteriores e iconos de línea.
  «Este equipo» ocupa una casilla fija si Windows informa que hay batería;
  la rueda y el menú desplazan únicamente los periféricos. Las dos pruebas
  de fuente, estados y geometría pasan.

- **Calendario**: estado de hover y resaltado de celda. El host escucha
  `WM_MOUSEMOVE` y `WM_MOUSELEAVE` solo para el calendario, activa
  `TrackMouseEvent(TME_LEAVE)` y pasa la celda a `set_hover`. No hay
  temporizador nuevo ni sondeo permanente. El resaltado no se pinta sobre
  el día de hoy ni sobre el seleccionado. Prueba pura de acierto de celda,
  fuera de cuadrícula y de `set_hover`.
- **Batería**: clasificación explícita de estados y línea de batería
  interna. `status` muestra «Carga no disponible» cuando la fuente no
  confirma el estado de carga, «Cargando» solo con `Some(true)` y
  «Conectado» con `Some(false)`. `system_battery()` se pinta aparte de las
  filas de periféricos. Pruebas de todas las combinaciones y de la línea
  del equipo.
- **Validación fuera de pantalla**: matriz de 66 renders (3 widgets ×
  2 temas × 3 escalas × estados) en `%TEMP%\opencode\WIDGET3\capturas`.
  Incluye reloj digital/analógico, 12/24 h, segundos y fecha; calendario
  mes/hover/selección; batería vacía, estados, sin sistema y scroll.
  El manifiesto registra tamaño y píxeles cambiados por render. No se
  guardó nada fuera de `%TEMP%\opencode`.
- **Pruebas**: 135 pruebas de `macdock-app`, 292 del workspace, con y sin
  `test-harness`. `fmt --check` y Clippy `-D warnings` limpios en ambas
  variantes. 60 ciclos del arnés de ventanas con los tres widgets:
  `fallos=0`, 60 verificaciones de widgets y peor ciclo de widgets 187 ms.

## 5. Memoria (release, `--datos` aislado, mediana 3×60 s)

Configuración base: `MenuBar=1`, `Isla=1`, `HideTaskbar=0`,
`DesktopMenu=0`, `Diagnostico=0`, `AppNap=0`. Los widgets se añaden con
`WidgetReloj`, `WidgetCalendario` y `WidgetBateria` activos.

| Estado | Private | WS | WS privado | CPU | Handles | GDI/USER |
|---|---:|---:|---:|---:|---:|---:|
| BASE (sin widgets) | **9,52 MiB** | 32,27 MiB | 9,52 MiB | 0,000 % | 375 | 50/11 |
| COMPLETO, widgets Static | **10,63 MiB** | 34,49 MiB | 10,63 MiB | 0,000 % | 373 | 56/16 |
| COMPLETO, widgets Live | **10,79 MiB** | 38,64 MiB | 10,79 MiB | 0,000 % | 377 | 56/17 |

Incremento de los tres widgets: **+1,11 MiB** Private en Static y
**+1,27 MiB** en Live. Working Set: +2,22 MiB y +6,37 MiB. GDI +6,
USER +5/+6, handles -2/+2. No se excluyó ningún widget ni se recortó la
medición para entrar en un umbral. Las muestras de CPU tuvieron máximos
de 0,194-0,195 % y mediana 0,000 % (cuantización de `GetProcessTimes`).
Binario release GNU `MacDock.exe` 1 801 728 B SHA-256
`4F8AFD99EF6E168D27C7CDB66859D87059AC26BBA37DA0191E099A83C8235683`.
Detalle de las tres corridas en `%TEMP%\opencode\WIDGET3\mem-*.txt`
(mediciones definitivas en `mem-base2`, `mem-widgets2` y
`mem-widgets-live2`).

## 6. Pendiente y no verificado

- **Fidelidad visual: PENDIENTE**. No hay referencia visual. Hace falta:
  captura de cada widget en ambos temas y a 100/125/150 %, con todos los
  estados de la hoja de referencia; para el calendario, además, el idioma
  y el primer día reales; para la batería, una lista real de periféricos
  con cargando, sin carga disponible y desconectado.
- **NO VERIFICADO**: interacción manual en el escritorio, cristal sobre un
  fondo real, cambio físico de monitor/DPI, multi-monitor, Windows 10,
  periféricos Bluetooth reales y batería interna de un portátil.
- La primera corrida de `MACDOCK_TEST_STABILITY_CYCLES=60` abortó en el
  ciclo 28 de Ajustes con un `APPCRASH` en `CoreMessaging.dll`; la
  repetición completa terminó con `fallos=0`. No se reprodujo y no afectó
  a los widgets, pero queda anotado como fallo intermitente del arnés.

## Estado de verificación de v20

Win+D, Peek, cambios físicos de monitor y hardware personal siguen
pendientes. Las pruebas de ventanas propias y de PCM sintético no
demuestran esos escenarios. La prueba de tono WASAPI y SMTC usa solo la
sesión propia del arnés, sin cambiar el volumen maestro. El fallo
histórico de CoreMessaging sigue abierto.
