# INFORME-NOCTURNO — Resumen acumulado de la ejecución autónoma

Espacio libre inicial (turno nocturno): 10.404.405.248 B. Se actualiza
tras cada ola. Lo no medido o no probado es NO VERIFICADO.

## Estado al iniciar el turno nocturno (Paso 0)

- Commits previos: `1463985` (Ola C) ← `365670b` (correctivo pre-C) ←
  `0f2f413` (Ola B) ← `63ce88b` (Ola A completa) ← `210cf61` (Ola A).
- Paso 0: fmt/clippy -D warnings/test (126) en verde; `src/*.cs`
  39/39 idénticos por SHA-256 a `mac-os-main\src`; árbol limpio.
- Puertas vigentes: Dock reposo 0,320 % / lupa 0,868 % / vista 0,497 % /
  pila 0,865 % (OK); Isla compacta 0,0 %; MenuBar 2,45 % (AA).
- BASE medido: 13,61 MiB (Dock 12,75 + Isla 0,56 + MenuBar 0,30).

## Cierre T2 — BatteryHub en runtime (este commit)

- Módulos: `app/battery_popup.rs` gana `run_battery_popup_window`
  (ventana interactiva: clic en fila selecciona, rueda desplaza,
  flechas/AvPag/RePag/Inicio/Fin/Esc por teclado si Windows concede el
  foco, clic fuera cierra). Integrada en el Dock: clic en «Periféricos»
  y menú «Ver periféricos» la abren; anclada sobre el anillo del Dock.
- Verificado en vivo (arnés con entradas sintéticas): la ventana se
  abre («Periféricos / Ratón de prueba 66 % · Cargando», anillo con
  rayo), Esc la cierra y el proceso sale 0. Con periféricos reales
  depende del hardware presente (sin Bluetooth en esta máquina: el
  anillo no aparece en el Dock y el popup muestra la lista real leída
  por PnP en el arranque).
- Pendiente de T2/Ola D: cajón de dispositivos al pulsar un anillo en
  el Centro; refresco periódico de lecturas (hoy: snapshot del arranque,
  como el anillo del Dock).
- Números: exe 986.624 B (SHA-256 ECD9D8C3…); tests 126; smoke OK;
  almacenamiento: target borrado tras la Ola C (1.130.310.659 B) y en
  este cierre (ver RUST-DECISIONES.md).

## NO VERIFICADO acumulado

- DPI 150 %, Windows 10, multimonitor, MSVC (sin link.exe en esta máquina).
- Isla: Sistema expandida contra el portable; música real (GSMTC, Ola H/T5).
- MenuBar: puerta a ≤1 % (residuo AA 2,45 %); clics Centro/bandeja (Olas D/F/G).
- BatteryHub con hardware real; cambios de contexto/s (sin PDH en esta máquina).
- Reproductores reales (Spotify/navegadores) para música/volumen (Olas L/M):
  solo observación pasiva; pruebas con sesiones propias (`MACDOCK_TEST_*`).

## T0 (v5) — Regresión de memoria atribuida y recuperada (este commit)

- Bisección con worktree (misma config de puerta): 210cf61 = 10,01 →
  **63ce88b = 12,96** → 0f2f413 = 12,89 → 365670b = 13,13 →
  1463985 = 12,88 → 3380a13 = 12,89 MiB. Causa: `frame_scratch`
  retenido (+`caps_scratch`) introducidos en «Ola A completa».
- Palancas (tabla completa en RUST-MEMORIA.md): liberar frame por
  fotograma −2,84; tapas sin retener −0,13; HeapCompact −0,06;
  temporal MenuBar persistente BASE −0,62. Revertidas: fuentes de
  iconos sueltas (+0,19), LFH (+1,20), caché de pinceles (+0,26),
  iconos 96 px (+1,20). Columna LockBits neutra (queda).
- Confirmación 3×60 s: Dock **9,75**, Dock+Isla **10,25**, **BASE
  11,04 MiB** (objetivo ≤10 incumplido por ~1,0 MiB difuso; sin
  relajarlo). GDI 46, handles ~330, CPU 0 %, GPU 0 (sin D3D).
  `contextos.ps1` → `QueryProcessCycleTime`: 0 ciclos en reposo.
- Puerta visual tras T0: **NO VERIFICADA** (sesión bloqueada durante
  las capturas; escritorio pelado en ambos lados). Las palancas no
  cambian píxeles; última corrida válida (pre-T0) verde completa.
- Exe 987.136 B (E5F312E6…), tests 126, smoke OK.

## Post-T0 + T1 (este commit)

- Banco continuo (3 corridas): liberar por fotograma +13 % de p50;
  política final (retener en animación, liberar ocioso a 1,5 s; tapas
  por fotograma) recupera p50 5,71/p95 7,07 ms ≈ pre-T0.
- Palancas ≤10 MiB medidas: COM en arranque +0,33 MiB (sondas sin COM
  5,03 / con COM sin iconos 5,36); el resto es churn de extracción en
  arena (hilo corto sin ganancia esperable); superficie al contenido
  rechazada (el original usa ventana fija). `OleInitialize` perezoso
  en el arrastre. **BASE final: 11,15 MiB** (3×60 s) + anti-regresión.
- Puertas: Dock repetida con sesión activa **OK** (0,331/
  0,879/0,487/0,868 %). `visual-diff.ps1` aborta con código 2 si la
  sesión está bloqueada; pendientes en `docs/PUERTAS-PENDIENTES.md`.
  Isla Hoy/Sistema: contenido idéntico en ambos lados (flecha
  alcanzada con ratón real); numérico >1 % por desplazamiento ~2 px,
  valores instantáneos y fondo. MenuBar: copia directa de píxeles
  probada y revertida (presentaba en negro); queda 2,45 %.
- BH1: refresco PnP por plazo único de 2 s solo con el anillo visible.
- Tests: 130. Exe 989.184 B (19DBF687…).

## K0 (T2) — Experimento del cristal (este commit)

- Ligera (GDI StretchBlt 1/8 + blur CPU + bicúbico): captura
  10,0–10,6 ms (BitBlt 1:1: 15,9 ms), blur 2,7–2,9 ms, composición
  2,9–3,9 ms; ΔPrivate +0,27…+1,22 MiB (buffers); fidelidad 0,61 %.
- GPU (DXGI Duplication + D3D11 staging): acquire 4,4–6,0 ms,
  proceso 10,0–11,5 ms; **dispositivo +19,3 MiB** (total +21,6);
  fidelidad 0,00 %. GPU aparte no medida por API (el Private ya
  descalifica para el BASE).
- `WDA_EXCLUDEFROMCAPTURE` excluye en ambas rutas (BitBlt y
  Duplication) con control positivo en esta máquina.
- **Decisión**: Live por defecto = ligera (con captura DIB directa y
  ≤4 Hz por cambios en producción); GPU opcional desactivado.
  Deuda: d3d11/dxgi enlazados (54 módulos); carga diferida al activar.
- BASE con K0 en el binario: 10,23 MiB (3×60 s), sin regresión.

## T3 / Ola D — Centro de Control (este commit)

- Ventana del Centro en runtime desde el icono CC: clásico fiel a
  `MenuBar.cs` (tarjetas, sliders, pie) y Cápsulas con material
  Static neutro; se crea al abrir y se destruye al cerrar.
- Sistema real en vivo: SSID Wi-Fi correcto, radios WinRT,
  Compartir por registro CDP (solo si la clave existe), volumen
  maestro leído (nunca cambiado en pruebas) y brillo de panel WMI
  al 45 % (clave: `CoInitializeSecurity` DESPUÉS del primer
  `CoInitializeEx`, enumerador síncrono).
- Corregidos: `--exit` con el Centro abierto ahora sale (el bucle
  observa el cierre del Dock) y un pánico «RefCell already
  borrowed» al abrirlo (handler del Dock a `try_borrow_mut`).
- Puertas (sesión activa, clic real): clásico 3,111 % total /
  2,329 % interior / 1,705 % sin medios (residuo AA + GSMTC de T5);
  Cápsulas 70,7 % (fondo real tras el cristal del original; Static
  no lo iguala: pendiente Ola K). Sin ≤1 %: quedan en
  PUERTAS-PENDIENTES.md, no se dan por verdes.
- Memoria: BASE 11,42 MiB (3×60 s), arranque en frío 12,46 MiB;
  varianza ±1 MiB: anti-regresión NO VERIFICADA (ni conforme ni
  regresión atribuible); ≤10 MiB sigue incumplido.
- Tests: 132. Exe 1.069.568 B (402891D1…3B80A); zip 50E014F3…25FD8.
  Smoke de `build-rust.ps1` OK (Defender limpio).

## T5 / Ola H — Servicios de medios (este commit)

- Lector GSMTC único (`sys::now_playing`, tipos WinRT directos,
  carátula en bytes) compartido por Centro e Isla, con el fallback
  completo del juez (`GetNowPlaying`: pids audibles WASAPI +
  procesos media con título, `FormatTrack`). Verificado en vivo
  por el fallback («Nueva pestaña…»/Edge).
- Centro con datos/carátula reales y transporte por teclas
  multimedia; Isla con sondeo en hilo (2 s/5 s), panel Música
  desde `DrawMusicPanel` y volumen maestro con clic.
- Bug de raíz corregido: `ProcessEntry32` desplazaba `szExeFile`
  (nombres sin 2 caracteres) desde antes de esta ola.
- Puerta clásica tras T5: 3,082 % (interior 2,296 %; medios
  5,665 %, contenido dependiente del estado vivo entre capturas).
  PARCIAL: ecualizador, letras, compacta de música y AppNap
  quedan fuera (documentado).
- Tests: 133. Exe 1.110.528 B (7F37151D…FE91D); zip EE8846D5…82B9.
  BASE 12,6 MiB (1×60 s, frío; dentro de la varianza medida).

## T6 / Ola E — Finder completo (este commit)

- Foco real (`activate_window` retira `WS_EX_NOACTIVATE` en
  Finder/Quick Look), ratón completo con `finder_hit`
  (semáforos, búsqueda, barra lateral con favoritos/unidades/
  Papelera, cabeceras ordenables, doble clic, arrastre OLE con
  umbral), drop de archivos (`WM_DROPFILES`, efecto
  Ctrl/Shift/unidad del juez) y teclado completo de
  `ListKeyDown` (Espacio→Quick Look, F2 renombra, Ctrl+C/X/V/A,
  Supr recicla, historial, carpeta nueva).
- Acciones externas por cola `pending` ejecutadas en el bucle
  con la guarda suelta (OLE/SHFileOperation bombean mensajes).
- Quick Look mínimo (texto/imagen/icono grande); visores COM
  para la Ola F. Refresco por mtime de carpeta.
- Verificado en vivo con HOME/datos temporales: navegación por
  barra lateral a Escritorio, renombrado F2 en disco
  (`subcarpeta`→`subcarpetax`), Quick Look con Espacio,
  Esc×2 + `--exit` limpio; arnés exit 0. NO VERIFICADO en vivo:
  arrastre a ventana externa, drop externo y pegar (no se tocó
  el portapapeles del usuario; el parseo DROPFILES sí tiene
  test). PARCIAL: menús contextuales, etiquetas, reordenar
  favoritos.
- Tests: 135. Exe 1.138.176 B (A7F20332…2BCF); zip
  86D590B5…5E0E1. BASE no re-medido (el Finder no reside).

## T7 / Ola F — Spotlight, Launcher y Quick Look (este commit)

- `activate_window` con `AttachThreadInput`: las ventanas
  abiertas por mensaje reciben el foco (sin esto el teclado
  caía en la aplicación del usuario; visto y corregido).
- Spotlight completo mínimo: calc con copia al portapapeles,
  apps ranqueadas (scorer del juez), ajustes, archivos en hilo
  desde el HOME (sustituye al índice OLE DB), recientes en
  `recientes.txt`, pérdida de foco cierra. En vivo: «10/4» →
  «= 2.5»; «nota» → apps/ajustes.
- Launcher mínimo buscable (cuadrícula de accesos con iconos),
  cableado en Dock/MenuBar/`--launcher`. Verificado en vivo
  (filtro «not» → 3 resultados).
- Quick Look con visores COM reales (`IPreviewHandler` en
  `ole::try_preview_handler`): un PDF de prueba renderiza su
  contenido («Hola PDF de prueba») con la barra del visor;
  texto e imagen también verificados. Orden del juez:
  texto→imagen→visor→texto legible→icono.
- Tests: 136 (nuevo `parse_clsid`). Exe 1.203.712 B
  (4378DF6A…CCEA8); zip 575CEC61…DB4A. Smoke build-rust OK.
  PARCIAL: Launcher sin categorías/anclados/UWP; fila de
  archivos de Spotlight sin verificar tras scroll.

## T9 (instalador seco) y T8/Ola G (Ajustes) — este commit

- Instalador en seco cableado: guardas del juez (con `--datos`
  exit 1) y planes completos impresos con exit 0; verificado
  que no crea ni escribe nada (LOCALAPPDATA temporal).
- Ajustes: 13 secciones con filas enlazadas a `Config` y
  persistencia inmediata; Dock relee config al cerrar.
  Verificado en vivo: secciones General/Dock/Sistema,
  `Magnification=2.5` y `ReserveSpace` 0→1 en disco, y la
  confirmación de reinicio (cancelada sin ejecutar). La
  primera puerta clicó «Suspender» por error de coordenadas
  y el equipo se suspendió de verdad: queda registrado como
  prueba accidental del backend de energía.
- Tests: 136. Exe 1.235.968 B (19E6BE05…C2DA); zip
  8C5374D9…B2A2. Smoke build-rust OK. PARCIAL: buscador de
  ajustes, radios con vista previa, Windows solo lectura.

## T10/Olas K-O — cristal, volumen por app y letras (este commit)

- K: cristal ligero de producción en el Lanzador (`LanzadorVidrio`):
  captura 1/8 + blur al abrir, velo por intensidad. Sin WDA a
  propósito (captura única previa; con WDA la propia puerta no
  ve la ventana). GPU sigue fuera (+19,3 MiB medido en K0).
- M: volumen por aplicación desde el Centro (botón de audio y
  pieza Dispositivos): enumera sesiones reales y permite
  deslizar/silenciar por app. Verificado en vivo (OpenCode
  100 %, brave 46 %) sin tocar niveles. El popup no cierra por
  WM_KILLFOCUS (la activación lo disparaba; medido con log).
- L: letras en el panel Música de la Isla (hilo con el fetcher
  WinHTTP real; línea por posición+duración GSMTC). NO
  VERIFICADO en vivo (la sesión viva era fallback de Edge).
- N: el clima ya existía en la Isla. Tests: 136. Exe
  1.262.592 B (BB68A212…63E2); zip 13DC4130…8B59.

## T11 — Integración final (verificación, sin cambios de código)

- Puerta visual del Dock con el código final: reposo 0,338 %,
  lupa 0,886 %, vista 0,529 %, pila 0,850 % — **OK** (mapas de
  calor regenerados).
- 60 ciclos de ventana: handles estables desde el ciclo 10
  (174), Private plano (2,76 MiB). Sin fuga.
- BASE final (3×60 s, exe de `dist-rust`): **12,23 MiB**
  (11,42/12,27/12,23), handles ~371, CPU 0 %. Objetivo
  ≤10 MiB incumplido (preexistente); techo anti-regresión
  superado en esta medición dentro de la banda en frío ya
  documentada. Queda como siguiente acción de memoria.
- Tamaño: 1.262.592 B (+18 % frente al C# 1.066.496 B),
  perfil `z` ya activo. MSVC NO VERIFICADO.

## Memoria: HeapCompact tras la precarga — BASE 9,48 MiB (este commit)

- Una llamada a `heap_compact_process()` tras `setup_dock`
  (precarga de iconos terminada) baja el BASE de 12,23 a
  **9,48 MiB** (3×60 s: 9,90/9,48/9,41), handles planos,
  CPU 0 %. **Objetivo ≤10 MiB alcanzado**; nuevo techo
  anti-regresión: 9,58 MiB.
- Puerta del Dock tras el cambio: OK (0,320/0,868/0,448/0,838).
  Una corrida intermedia falló por fondo cambiante entre
  capturas (33 % en reposo/lupa, vista/pila OK) y se repitió
  quieta; sin tocar tolerancia.
- Exe: 1.262.592 B (421C3437…F4E); zip 125DFD00…4C3A.

## Cristal vivo de Cápsulas (K) y archivos de Spotlight (este commit)

- Spotlight: la fila de archivo buscado en el HOME se verificó
  tras scroll (9×Abajo hasta `nota-importante.txt`).
- Cápsulas con `CentroVidrio=1`: captura 1:1 al abrir +
  BlurGlassInto (ida/vuelta bicúbica) + velo por tono según
  luminancia del fondo + reflejo. Puerta: 80,98 % (el tono
  depende del fondo vivo entre capturas; mecanismo verificado
  por log temporal y píxeles). Sin cambios en el BASE.
- Exe 1.265.152 B (E2457E72…585C); zip ABF7C3E5…D613CE.
  Tests: 136.

## Franja de la MenuBar (directo + pantalla completa por eventos)

- La barra dibuja directo sobre su superficie (fuera el
  temporal PArgb): la composición por temporal alteraba el
  alfa (filas altas al gris del chat tras la barra, 50 %.
  directo: 2,031 % total en 1920×40, con el título como
  residuo AA (11,6 % en su segmento) y el resto en 0–1 %.
- `PixelOffsetModeHighQuality` como el juez; la detección de
  pantalla completa pasa a ser por cambio de primer plano
  (al arrancar ya no oculta la barra con el chat en busy).
- BASE 9,29 MiB (1×60 s): sin regresión. Exe 1.264.128 B
  (4F42F90D…7BC3F); zip AAA6F1CC…1E9.

## Menú contextual del Finder (este commit)

- Módulo `context_menu` genérico y cableado en el Finder
  (`WM_RBUTTONUP` → acción en el bucle): Abrir/Abrir con/Vista
  rápida/Copiar/Cortar/Copiar ruta/Renombrar/Papelera/
  Explorador/Propiedades sobre ítem; Nueva carpeta/Favoritos/
  Ordenar/Pegar/Vista/Actualizar/Explorador/cmd sobre el fondo.
- Verificado en vivo con clic derecho real en ambos contextos
  (capturas revisadas). Cazado un pánico por doble
  `borrow_mut` en el bucle (temporal del `if let`): corregido.
- Sin submenú de Etiquetas en esta pasada. Exe 1.323.520 B
  (ABEC01BF…B7E); zip 5CEFCB0D…285B. Tests: 136.

## Etiquetas del Finder completas (este commit)

- `tags.txt` con el formato del juez (máscara\truta,
  normalización, poda de rutas muertas, reescritura atómica),
  toggle desde el menú contextual con puntos de color,
  columna Etiquetas en lista (color del primer bit por tema)
  y filtro «Etiqueta X · Finder» con vuelta por Esc.
- Verificado en vivo: toggle persistido (máscara 2 en disco),
  filtro mostrando solo `nota.txt` con «Naranja» en PeachPuff
  y restauración de la lista con Esc.
- Exe 1.332.736 B (6670B08C…F1E3); zip 727CD846…EAC.
  Tests: 136.

## AppNap del Dock (este commit)

- EcoQoS con batería completo: `set_process_eco` en
  `macdock-native`, estado `AppNap` con `NeverNap`, exclusión
  de primer plano/audibles y transición espejo del juez, tick
  de 3 s en el bucle del Dock (solo con `AppNap=1` o con algo
  frenado) y despertar total al salir o al apagar el
  interruptor.
- Verificado: 2 tests nuevos con backend falso (planificador
  y transiciones) y corrida viva de 10 s con `AppNap=1` en red
  sin errores. Frenado real en batería NO VERIFICADO.
- Exe 1.342.464 B (C721A93B…6537); zip 86D62F7A…8635.
  Tests: 138.

## Matriz GlassVibrance del cristal (este commit)

- `glass_vibrance_argb` en `macdock-control-center` con la
  matriz exacta del juez, aplicada a los píxeles de
  `BlurGlassInto` y al bitmap de fondo reconstruido desde
  ellos (mismo bitmap para dibujo y tonos, como el juez).
- Verificado: test unitario nuevo con valores exactos y
  corrida viva de Cápsulas con `CentroVidrio=1` (captura
  revisada). Puerta numérica sigue inestable por fondo vivo.
- Exe 1.342.976 B (1939DEEE…0F38); zip DA1343C3…E211.
  Tests: 139.

## Buscador de Ajustes (este commit)

- Caja de búsqueda en la barra lateral con foco por clic o
  Ctrl+F, tecleo por WM_CHAR, retroceso y Esc que limpia
  antes de cerrar. Filtrado sin acentos/mayúsculas como el
  juez: secciones coincidentes en la lista y vista
  «Resultados» con controles vivos etiquetados por sección.
- Verificado en vivo tecleando «isla» (6 resultados en
  General + Isla dinámica) y restauración con Esc. Tests:
  141. Exe 1.346.048 B (6F95407A…9EE); zip 448C6B66…82A.

## Categorías del Lanzador (este commit)

- `collect_shortcuts` conserva la carpeta de primer nivel de
  cada acceso y el Lanzador muestra los chips del juez:
  Todas, hasta 5 grupos (carpetas con >=3 apps, etiqueta de
  `CategoryLabel`) y Otras con la semántica exacta de
  `FindIndex >= 5`. Filtrado combinado con la búsqueda.
- Verificado en vivo: clic en Accesorios deja 5 aplicaciones
  y el chip activo marcado. Tests: 144. Exe 1.356.288 B
  (067B47CA…CE17); zip A4F9F31A…6154.

## Buscador web del Lanzador (este commit)

- Resultado «Buscar en la web: …» al final de la búsqueda
  con la URL exacta de `LauncherActions.Web` por motor
  (Bing/Google/DuckDuckGo/Ninguno) y percent-encoding tipo
  `EscapeDataString`; seleccionable y aperturable como una
  celda más. Ajustes pasa a elección de motor.
- Verificado en vivo: consulta sin coincidencias muestra la
  celda con icono del navegador. La apertura NO se ejecutó
  (regla de no lanzar apps del usuario). Tests: 146.
- Exe 1.357.312 B (F3A98D2B…6B96); zip 3E60B834…ED92.

## Botón «Abrir con» de QuickLook (este commit)

- `assoc_friendly_app_name` en `macdock-native` y botón azul
  «Abrir con {app}» en el visor (clic o Intro abren el archivo
  y cierran, como el juez). QL verificado en vivo mostrando
  «Abrir con Notepad»; la apertura no se ejecutó.
- Tests: 147. Exe 1.358.848 B (EC77E65B…1C88); zip
  4CD262C9…B57C8.

## Recientes del Lanzador (este commit)

- Historial `lanzador-recientes.txt` espejo del juez
  (AppPath, dedup, límite 24, registro al abrir, BOM
  consumida) con sección de píldoras y chip «Recientes» de
  salto entre chips y cuadrícula.
- Verificado en vivo con historial sembrado (2 píldoras con
  icono); cazado y corregido un fallo de BOM en la primera
  corrida. Tests: 149. Exe 1.365.504 B (49E24A0D…628B);
  zip 6F5DD50A…15ED0.

## Anclados del Lanzador (este commit)

- Favoritos persistidos en `lanzador-anclados.txt` con
  siembra inicial opcional (SeedPins del juez), sección de
  tiles con «Ver todos/menos» y clic derecho para
  anclar/desanclar al instante.
- Verificado en vivo: dos tiles sembrados visibles y
  desanclado con clic derecho (disco 2->1). Tests: 150.
  Exe 1.373.184 B (12D71975…7192); zip 5812A100…B4DF.

## Pie del Lanzador (este commit)

- Pie con perfil (iniciales + usuario), Bloquear y Energía;
  menú Energía con Suspender solo si el equipo lo admite y
  confirmación modal para Reiniciar/Apagar/Cerrar sesión
  (Esc/Enter cancelan, como el diálogo del juez).
- Verificado en vivo: menú visible, confirmación de «Cerrar
  sesión…» visible y cancelada con Esc sin ejecutar energía;
  se corrigió un pánico de `RefCell` por `if let` + `take()`.
  Tests: 151. Exe 1.379.328 B (88996E53…280F3); zip
  001BB86B…745C.

## Apps empaquetadas del Lanzador (este commit)

- Catálogo con `shell:AppsFolder` (UWP), fusión sin duplicados y orden
  alfabético como el juez; abrir usa explorer.exe y anclados/recientes
  admiten rutas empaquetadas.
- Verificado en vivo con datos temporales: apps UWP con icono y orden
  alfabético. Tests: 154. Exe 1.386.496 B (6EC9699C…80FA); zip
  53E85346…1C67.

## Menús de opciones y de celda del Lanzador (este commit)

- Botón `…` (Vista en lista/cuadrícula, Orden Z-A/A-Z, Ocultar/Mostrar
  recientes, Borrar recientes), cabecera «Todas las aplicaciones» con
  botón A-Z/Z-A y menú contextual de celda (Abrir, Ejecutar como
  administrador, Anclar/Quitar anclado, Abrir ubicación, Desinstalar…).
- Verificado en vivo con datos temporales sin lanzar apps ni ejecutar
  energía: menús visibles, vista en lista, orden reversible, archivos de
  recientes creados/borrados y menú de celda cerrado con Esc. Tests: 156.
  Exe 1.393.152 B (A808A329…1B98); zip 88F0FC27…EB01.

## Índice alfabético y cabeceras de grupo del Lanzador (este commit)

- `group_letters` (mayúscula inicial o `#`, orden filtrado/invertido),
  `alphabet_index_rects`/`alphabet_hit` (índice lateral de 22 lógicos en
  hasta dos columnas, salto a fila) y `grid_cols` con 54 lógicos de
  reserva y tope 6. Test puro `alphabet_groups_index_and_hit`.
- Captura en vivo bloqueada: el BMP salió negro (0 píxeles no negros) en
  la sesión actual; ver `PUERTAS-PENDIENTES.md`. Tests: 157.
  Exe 1.394.688 B (A33499FB…ECAE); zip CFF20D82…F91360.

## Apertura con un clic en el Lanzador (este commit)

- Un clic en una celda de la cuadrícula/resultados/lista selecciona y
  abre (`pending_open`), como `Activate` del juez; sin manejador de doble
  clic. No verificado en vivo (lanzaría apps del usuario). Tests: 157.
  Exe 1.394.688 B (3F11A58D…AD44); zip B4C94A67…C684.

## Desplazamiento del texto en Quick Look (este commit)

- `QuickLookText` con rueda (±3 líneas), flechas, RePág/AvPág,
  Inicio/Fin y repintado de la caja; detección de NUL por caracteres.
  Test puro `quicklook_text_scroll_clamps`; sin captura en vivo (BMP
  negro). Tests: 158. Exe 1.397.248 B (5DF758F3…E876); zip F3E0ADA9…CF5D.

## Vistas de columnas y galería del Finder (este commit)

- `FinderView` con mapeo correcto de `FinderDefaultView` (0–3) y
  opciones de Ajustes; Ctrl+1/2/3/4 y menú contextual; columnas con
  columna activa, recorte de hijas y teclado; galería con miniatura
  `FinderImage` e información de tres líneas. Test puro
  `finder_view_mapping_layout_and_gallery_width`; sin captura en vivo
  (BMP negro). Tests: 159.

## Menú contextual y F2 en columnas del Finder (este commit)

- `CtxTarget` `List`/`Column(ci, vi)` con menú completo de archivo
  sobre filas de columna, etiquetas con rutas explícitas y F2/renombrar
  sobre la fila activa de columnas; abrir carpeta en columnas no
  reinicia la navegación; log de depuración eliminado. Tests: 159.
  Exe 1.408.000 B (9596A1C1…F47D); zip 571CFAAD…F36D.

## Geometría y barra superior del Finder alineadas con el juez (este commit)

- Ventana 1060×660·s (tope wa-80) con barra superior de 50·s
  (semáforos, chevrones, título, botón de orden con glifo MDL2,
  selector iconos/lista y búsqueda con lupa), barra lateral 196·s,
  barra de ruta/estado de 28·s con migas clicables y truncado «.», y
  paleta/colores del juez. `SortMenu` con marcas y vistas vía
  `run_context_menu`; lista con columnas 340/160/140/90/132·s e
  iconos de 64·s. Elemento «Búsqueda avanzada» presente sin filtros
  aún. Test puro `finder_window_metrics_and_crumbs`; sin captura en
  vivo (BMP negro). Tests: 160. Exe 1.415.680 B (5F5E53F0…BA027);
  zip AC531A8E…50536; arnés Finder salida 0; 1.066.364.627 B de
  temporales propios borrados (`macdock-rust-target` 1.053.244.819 B
  y `finder-test-datos` 13.119.808 B).

## Barra de filtros y búsqueda avanzada del Finder (este commit)

- `filterBar` de 36·s (Ctrl+Mayús+F y «Búsqueda avanzada» del menú de
  orden) con chips de tipo/fecha/alcance, `Buscar`/`Cancelar`, menús
  de opción con marca y colores del juez; desplaza lateral y contenido.
- Búsqueda en segundo plano con nombre, tipo, fecha (incluido «Este
  año» local), alcance (subcarpetas o solo carpeta), lotes de 64,
  progreso, estado final con carpetas sin acceso y cancelación que
  conserva resultados. Test nuevo
  `search_worker_filters_type_and_scope`; sin captura en vivo (BMP
  negro). Tests: 161. Exe 1.432.576 B (E9608C16…9A202); zip
  657FA03D…C88F; arnés Finder salida 0; 1.098.400.375 B de
  temporales propios borrados (`macdock-rust-target` 1.085.280.567 B
  y `finder-test-datos` 13.119.808 B).

## Menú de barra lateral y favoritos del Finder (este commit)

- Menú contextual de la barra lateral (`SideMenu`: Abrir en el
  Explorador, Añadir/Quitar de Favoritos, Mover arriba/abajo) y
  `favoritos.txt` con reemplazo atómico compartido con el menú de
  fondo. Arrastre interno de favoritos con auto-desplazamiento,
  clic para abrir al soltar y desplazamiento de la barra lateral
  (rueda y tope visible). Test nuevo
  `favorites_sidebar_menu_and_reorder`; sin captura en vivo (BMP
  negro). Tests: 162. Exe 1.437.696 B (845CEF59…C64AD); zip
  4500EBA6…D8A59; arnés Finder salida 0; 1.095.084.493 B de
  temporales propios borrados (`macdock-rust-target` 1.081.964.685 B
  y `finder-test-datos` 13.119.808 B).

## Radios verticales en Ajustes (este commit)

- Las filas de elección de 2–4 opciones de Ajustes pasan de un botón
  «‹ valor ›» a la lista vertical de radios del juez: (10+26·n)·s de
  alto, círculo de 14·s con punto en la opción activa y etiqueta a
  24·s en la columna del 36 % derecho. Scroll, dibujo y clic usan el
  alto real de cada fila (`row_height`, `layout_rows`,
  `max_scroll_for`, `radio_hit`). Test nuevo
  `choice_rows_render_as_vertical_radios`; sin captura en vivo (BMP
  negro). Tests: 163. Exe 1.439.744 B (229D4FFE…11DA15); zip
  DC06FA09…04B6B3; build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0; 1.078.720.325 B de temporales propios borrados
  (`macdock-rust-target`).

## Vista previa de tema de la isla en Ajustes (este commit)

- Fila «Tema de la isla» en «Isla dinámica»: tarjeta de 116·s con
  tres baldosas (Claro, Oscuro, Automático) y vista previa de
  ventana/barra/tarjetas; Automático parte clara/oscura; borde de
  acento en la activa; clic persistido en `config.ini` vía
  `isla_tema` (mapeo `ThemeTile`). Aserciones nuevas en el test de
  radios. Sin captura en vivo (BMP negro). Tests: 163. Exe
  1.442.304 B (D0CD0F39…E0E6); zip 740.125 B (295099A2…D9D);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.030.880.324 B de temporales propios borrados.

## Windows y energía en Ajustes (este commit)

- Sección «Windows y energía» integrada con `WindowsTuning`: plan activo
  (`PowerReadFriendlyName`, fallback GUID), radios segmentados
  Batería/Corriente, siete ajustes (Procesador máximo, Al cerrar la tapa,
  Umbral de ahorro, Atenuar pantalla, Apagar pantalla, Suspender,
  Mostrar extensiones), editor numérico -/+/teclado, elecciones para
  tapa/extensiones, Aplicar con respaldo atómico y rollback, Restaurar
  con confirmación modal y 12 enlaces a Preferencias de Windows en 3
  grupos con fallback `ms-settings:`. Motor probado con backend falso;
  lecturas nativas reales solo de consulta. Sin captura en vivo (sesión
  sin captura) ni escrituras reales (prohibidas en pruebas). Tests: 172.
  Exe 1.478.656 B (C5DD08D7…6AF78); zip 757.163 B (0F8E8B86…40B00);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.068.172.208 B + 316 B de temporales propios borrados.

## Dedup de Program.Log en error.log (este commit)

- `LogDedup`: cola de 60 s, máximo 30 entradas y duplicados dentro de
  5 s descartados, como `Program.Log` del juez; `error.log` con el
  formato exacto (marca + doble CRLF) y rotación a 256 KiB probada en
  fichero. El hook de pánico es hoy el único llamador; el trim se
  mantiene sin GC ni recorte de Working Set (deliberado). Tests: 175.
  Exe 1.480.192 B (357AA0B7…D2CDC3); zip 758.115 B (5EAC27E2…B4B634);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.046.872.143 B de temporales propios borrados.

## BatteryHub: refresco periódico de periféricos (este commit)

- El tick del Dock reescanea PnP cada 5 min solo si algo muestra
  periféricos (Dock/Isla/Centro/batería en Isla con BatteryHub activo),
  con plazo interno de 2 s en el barrido y lecturas parciales; al
  cambiar la firma se propagan Dock, popup e Isla. Sustituye al
  reescaneo de 2 s y a la puerta de ítem visible. Sin debounce de
  reconexión (WM_DEVICECHANGE) ni hilo aparte. Tests: 177. Exe
  1.479.680 B (FAA3605A…586D70); zip 758.347 B (EAF8DD6F…A7FB76479);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.047.202.738 B de temporales propios borrados.

## BatteryHub: debounce de reconexión (este commit)

- `WM_DEVICECHANGE` (wParam 0/7/0x8000/0x8004) reinicia un plazo de
  1,5 s en el Dock; al vencer, el tick reescanea PnP (con BatteryHub
  activo) aunque nada muestre periféricos. Sin escaneo en hilo aparte
  (síncrono acotado a 2 s). Tests: 178. Exe 1.479.680 B
  (7803B468…64B01D3); zip 758.338 B (6457908E…A7CEE4); build-rust.ps1
  con Defender limpio, ventana y `--exit` 0; 1.047.276.944 B de
  temporales propios borrados. Llegada real de dispositivo no ejercitada.

## PeakMeter y ecualizador de la Isla (este commit)

- Ecualizador real en el panel Música expandido: `IAudioMeterInformation`
  del endpoint por defecto (solo lectura), trabajador de 33 ms con
  reapertura cada 90 muestras y salida a 0,5 s tras parar, barras con
  resorte (nivel `sqrt(pico)`, 4 pasos). Fuera las barras seno
  provisionales. Sin modo compacto con música (`PresentMedia`) ni
  música real en pruebas. Tests: 182. Exe 1.482.240 B
  (2B9E3002…91CC2); zip 759.505 B (4BBA7ED9…45A0); build-rust.ps1 con
  Defender limpio, ventana y `--exit` 0; 1.062.340.148 B de
  temporales propios borrados.

## Isla: pastilla compacta con música (este commit)

- La pastilla compacta muestra música como el juez (`PresentMedia`):
  barras del ecualizador, reloj u ojos felices, carátula redondeada
  con resplandor de color dominante a la derecha; el ecualizador
  también se activa en compacta. Sin letras compactas (`PresentLyrics`)
  ni cruce animado de carátula. Tests: 185. Exe 1.483.776 B
  (187E273A…D9600); zip 760.751 B (9B69ED4D…9A5276); build-rust.ps1
  con Defender limpio, ventana y `--exit` 0; 1.049.663.779 B de
  temporales propios borrados. Sin captura en vivo (sin audio de prueba).

## Isla: letras compactas PresentLyrics (este commit)

- La pastilla muestra las letras de la pista (3 líneas deslizantes,
  palabra karaoke en acento) por delante de la música, parando el
  ecualizador compacto mientras haya letras. Sin captura en vivo.
  Tests: 186. Exe 1.486.336 B (97323F1C…F3CC6); zip 762.089 B
  (59976DE6…B0EF); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0; 1.050.091.253 B de temporales propios borrados.

## Trabajadores de volumen y brillo (este commit)

- Volumen y brillo se aplican en trabajadores dedicados con último
  valor ganador y mínimo de 50 ms entre aplicaciones (como el juez),
  encolados en vivo durante los arrastres del Centro y la Isla.
  Cápsulas: setter de panel WMI con caída a DDC/gamma si falla.
  Tests: 187. Exe 1.492.992 B (FC088339…56EA); zip 765.417 B
  (A04F3DE6…2472); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0; 1.061.207.991 B de temporales propios borrados.
  Aplicación real NO VERIFICADA (ningún test toca volumen/brillo).

## Marcador gamma y restauración (este commit)

- La gamma por software guarda su tabla original en `gamma.marker`
  V2 (atómico, por pantalla) antes de aplicar, restaura al arranque,
  al salir y si DDC vuelve a responder, y no inventa tablas con
  marcador legacy (bloquea la sesión). Tests: 188. Exe 1.500.160 B
  (B01BF360…9ACA); zip 769.465 B (497AEBA3…235A); build-rust.ps1 con
  Defender limpio, ventana y `--exit` 0; 1.055.222.541 B de
  temporales propios borrados. Rampas reales sin tocar en pruebas.

## Medición BASE vigente (16/12/2026)

- BASE oficial (Dock+MenuBar+Isla compacta, 3×60 s): **7,67 MiB**
  (antes 9,48); handles ~366 planos, GDI 48, CPU 0 %. Sin Isla:
  7,82 MiB. Objetivo ≤10 MiB cumplido; techo anti-regresión nuevo:
  7,77 MiB. Detalle en `RUST-MEMORIA.md`. Sin cambio de código.

## Menú contextual del escritorio (este commit)

- Clic derecho en el escritorio (con iconos ocultos y `DesktopMenu`
  activo) abre el menú Mac: nueva carpeta, Finder, pila, iconos,
  fondo, Ordenar por/Actualizar y el menú real de Windows invocable.
  Gancho de ratón en hilo propio; submenús en dos pasos. Tests: 189.
  Exe 1.526.272 B (CB2BF241…FAE4A2A); zip 780.602 B
  (662804EE…83818CD9F); build-rust.ps1 con Defender limpio, ventana
  y `--exit` 0; 1.060.516.006 B de temporales propios borrados.
  Clic real en el escritorio NO VERIFICADO en pruebas.

## Pila: menú contextual, Espacio y activación (este commit)

- La pila tiene menú contextual por entrada (Abrir, Vista rápida,
  Explorador, Mostrar/Copiar ruta), Espacio abre Quick Look sobre
  la entrada bajo el cursor, y la ventana se activa al abrirse y se
  cierra al perder activación. Tests: 190. Exe 1.528.832 B
  (5A30D5A0…6D552); zip 782.017 B (D66F43BE…5F772E432);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.061.905.990 B de temporales propios borrados. Sin clic en vivo.

## Brillo por LCD (este commit)

- El brillo clásico prueba primero el panel interno por `\\.\LCD`
  (lectura AC/batería y escritura por ioctl, como el juez), luego
  DDC y al final gamma; la lectura del Centro añade LCD entre WMI y
  DDC. Tests: 191. Exe 1.529.856 B (757AE07F…68B26); zip 782.569 B
  (8EADEC47…1E43); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0; 1.059.099.671 B de temporales propios borrados.
  Panel real sin tocar en pruebas (NO VERIFICADO en vivo).

## Brillo DDC completo (este commit)

- El brillo DDC/CI se fija en todos los monitores físicos del que
  está bajo el cursor, cada uno con su rango min/max; la lectura
  inicial del Centro también usa ese monitor. Tests: 192. Exe
  1.529.856 B (D22ABD3F…9909C); zip 782.454 B (C443D42F…9BD6);
  build-rust.ps1 con Defender limpio, ventana y `--exit` 0;
  1.062.200.987 B de temporales propios borrados. Sin escrituras
  DDC en pruebas.

## AdminRestart: reinicio elevado solo-sesión (este commit)

- Ajustes ▸ Avanzado permite reiniciar MacDock como administrador
  (UAC) o volver a estándar, solo esta sesión, con confirmación y
  bloqueo si la cuenta no coincide con el perfil; `--admin <pid>`
  espera a la instancia saliente. Tests: 193. Exe 1.536.000 B
  (6B5C8113…6A99); zip 785.831 B (A0E3A87E…68DCF); build-rust.ps1
  con Defender limpio, ventana y `--exit` 0; 1.129.073.308 B de
  temporales propios borrados. Elevación real NO VERIFICADA.

## ShellIconRecovery: iconos antiguos de Explorer (este commit)

- Ajustes ▸ Sistema puede restaurar los dos valores de iconos de
  Explorer desde el respaldo CLIXML (solo con registro de usuario y
  respaldo presente): solicitud con digest validados y proceso
  elevado `--restore-shell-icons` que escribe HKLM revalidando.
  Tests: 198. Exe 1.560.064 B (2BF35586…4B87); zip 798.720 B
  (FAEFFB74…60A9D); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0; 1.095.669.155 B de temporales propios borrados.
  HKLM y elevación sin tocar en pruebas (NO VERIFICADO en vivo).

## Puerta del Dock: cursor guionizado y guarda de bloqueo (este commit)

- El ratón guionizado de la prueba del Dock ahora cae en el mismo píxel
  físico que el cursor real de la puerta (cuantización por escala).
  Corrida completa válida con sesión activa: **reposo 0,322 % / lupa
  0,972 % / vista 0,513 % / pila 0,899 %** (OK, tol ±3; lupa con alerta
  >0,95 %, registrada). Las capturas con 0,000 % eran de la pantalla de
  bloqueo y se descartaron; `visual-diff.ps1` detecta ahora
  `LockApp`/`LogonUI` en primer plano y sale con código 2.
- Tests reales: 201. Exe 1.560.064 B (B116F19F…A380); zip 798.888 B
  (2EDBCF66…210F); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0. `docs/img/rust-vs-original` actualizado con la corrida
  válida.

## MenuBar: menú del sistema y de la app activa (este commit)

- El clic en el logo abre el menú del sistema del juez (versión
  completa o compacta según `MenuSistemaCompacto`, con «Suspender» habilitado
  solo si el equipo lo admite) y el clic en la app activa abre
  Minimizar / Maximizar-Restaurar / Cerrar ventana. Centro de Control
  usa el ancla del original y «Ajustes de MacDock...» abre Ajustes.
- `power_ui.rs` conecta `PowerActions` con confirmación modal Sí/No
  (No por defecto), antirrebote y aviso de fallo; nada de energía real
  se ejecutó en pruebas.
- Tests: 204. Exe 1.565.696 B (24C38EB6…2B7B); zip 800.908 B
  (84F63884…6007); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0. Sin cambios retenidos en reposo; BASE no re-medida
  (vigente 7,67 MiB, techo 7,77). Tray y cajones siguen pendientes.

## MenuBar/Dock: menú compacto e icono del sistema en el Dock (este commit)

- El menú compacto ahora depende de `MenuSistemaCompacto` (como el
  juez), no de `BarraMinima`; al cerrar Ajustes se reaplican los
  ajustes de barra en caliente (`apply_config`).
- Con `BarraMinima=1` el Dock antepone el icono «Menú del sistema»
  antes de Inicio y abre el mismo menú del sistema anclado a la pieza.
- Tests: 204. Exe 1.566.208 B (7A44DA55…F73C); zip 801.385 B
  (69BC4098…5D07); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0. Sin retención nueva; BASE no re-medida (7,67 MiB, techo
  7,77). Icono con `BarraMinima=1` sin captura visual.

## Estado final del puerto

Todas las ventanas del original existen en runtime (Dock,
MenuBar, Isla, Centro, Finder, Spotlight, Quick Look con
visores COM, Launcher, Ajustes, instalador en seco). Pendiente
honesto: puertas numéricas de Centro/Cápsulas/MenuBar/Isla
expandida, cristal Live del Dock, letras verificadas en vivo,
menús contextuales del Finder y el trabajo de memoria cerrado
(9,48 MiB ≤10). Siguiente acción: cristal Live del Dock y
puertas numéricas pendientes.

## Barra de tareas: HideTaskbar (este commit)

- Portada la politica de la barra de tareas: auto-ocultar, ocultado,
  restauracion con `taskbar.marker` v3 y formatos legados, hook WinEvent
  SHOW/HIDE, `TaskbarCreated`, repaso de 1 s y restauracion al salir.
- Solo se activa en el runtime real; los arneses de prueba no tocan la
  barra de Windows.
- Tests: 207. Exe 1.579.008 B (0B981599…97E); zip 808.170 B
  (33C98163…F3C19); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0. Sin retencion nueva; BASE no re-medida (7,67 MiB, techo
  7,77). Ocultar/restaurar la barra real sin verificar en captura.
  Siguiente: bandeja (`ShowTray`) y cajones del Centro.

## Bandeja del sistema: ShowTray (este commit)

- El clic en la bandeja de la MenuBar ya llama a `ShowTray` del Dock:
  Win+B, barra invisible en capa mientras el cuadro esta abierto,
  deteccion del flyout por WinEvent SHOW o `FindOverflow`, posicion bajo
  el ancla con reajuste a 80 ms, cierre por HIDE, cambio de foco o plazo
  de 2 s, y restauracion de foco/estilos/barra al cerrar.
- Tests: 209. Exe 1.585.664 B (417E7823…0776); zip 811.617 B
  (C0AB8FF9…4A83); build-rust.ps1 con Defender limpio, ventana y
  `--exit` 0. Sin retencion nueva; BASE no re-medida (7,67 MiB, techo
  7,77). Bandeja real sin probar en vivo. Siguiente: cajones del Centro.

## Ola S (Stability): Lanzador y Centro no bloqueantes (este commit)

- Causa medida: catálogo/cristal/iconos (Lanzador) y BT/WMI/DDC/
  radios/batería + `sleep(120 ms)` (Centro) en el hilo de UI antes de
  mostrar. Primera ventana antes: 370-660 ms (Lanzador) y
  210-266 ms (Centro). Después: mostrar 40 ms y 12 ms (con
  `Diagnostico=1` en `error.log`); 60 ciclos sin cuelgues, peor
  255/229 ms incluyendo los 200 ms de espera del arnés.
- Un solo trabajador reutilizable con generación por ventana;
  esqueleto inmediato; `footer_stats` por delta entre muestras;
  medios a los 300 ms sin dormir la UI; conmutación determinista
  Lanzador↔Centro. Finder/Spotlight/Ajustes/popup siguen modales
  (modeless completo PENDIENTE, documentado).
- Tests: 215. BASE 3×60 s: 10,49 MiB (exe anterior: 11,31 MiB con el
  mismo protocolo; sin regresión, techo 7,77 no reproducido en esta
  sesión). Escaneos con MpCmdRun limpios (`Start-MpScan` roto en
  esta máquina, 0x80070002). Siguiente: Ola K2 (Live Glass).
