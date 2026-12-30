# REPORT — Migración C# → Rust (MacDock)

Método: tests Rust que codifican valores leídos de `src/*.cs` y casos de
`tools/DryRun.cs`, más ejecución real del binario Rust en ventanas de
prueba aisladas (`--datos` en %TEMP%) con captura BMP. El lane
`record/diff/gate` de rust-anything sigue **NO VERIFICADO** (`analyze`:
0 unidades bridgeables; no se compila el original por riesgo Defender).
Estado tras Ola 1-7: tests **85 en verde** (ver desglose abajo),
`clippy -D warnings` limpio, `cargo build --release` OK en GNU
(MSVC **NO VERIFICADO**: sin `link.exe` aquí). Defender no marcó nada.

## Por módulo

| Módulo C# | Crate Rust | Estado | Evidencia |
|---|---|---|---|
| `Config`, `WinTapState`, `Program.UseDataDir` | `core` | **Migrado** | defaults/clamps/alias/round-trip; casos DryRun L5/entradas |
| `DisplayGeometry.cs`, `Ui.FitToArea`, `HotCorners` | `core::geometry` | **Migrado** | Casos exactos de DryRun (580,240; 1140×840; DPI 125 %) |
| `Ui.cs` tokens | `core::tokens` | **Migrado** | ARGB exactos + franja de cristal |
| `Calc.cs` | `core::calc` | **Migrado** | Igualdad con ties-to-even de `Math.Round` |
| `PowerActions.cs` (lógica) | `core::power` + backend en `native::sys`/app | **Migrado** | Casos EN1 con backend falso (1 llamada, cancelar=0, doble=bloqueado, sin S3 no llama); textos exactos. Acciones reales nunca en pruebas |
| `BatteryHub.cs` | `battery` | **Migrado** | Dedup + plazo 2 s |
| `PeripheralBattery.cs` lógica + popup BH1 | `battery` (+`popup`) | **Migrado** (sin pintado) | StatusText/Bucket/Glyph/paleta; navegación AvPag/RePag/Inicio/Fin/rueda y selección por id |
| `PnpBatteryProvider.cs` | `battery::pnp` + cfgmgr32 | **Migrado** | `--battery-probe` real (exit 0 en esta máquina) |
| `Saver.cs` gamma | `battery::gamma` | **Migrado** (puro) | RampLooksValid, base64 1536 B, tabla `0.45+0.55·clamp` lineal con ties-to-even |
| `MediaMonitor.cs` | `media` | **Parcial** | `SamePausedTrack` sí; GSMTC/timers **pendientes** |
| `Lyrics.cs` | `media::lyrics` | **Migrado** | Parser LRC + caché 32×128 KiB + **red WinHTTP verificada en vivo** (Bohemian Rhapsody cacheada en disco, 2605 B) |
| `IslandWeather.cs` | `media::weather` | **Migrado** | Caché `clima.txt` + **red WinHTTP verificada** (Madrid: 0° código 45 escritos a clima.txt), plazo total 3,5 s |
| `InstallerBackups.cs` + `LegacySettings` reglas | `installer` (+`legacy_rules`) | **Migrado en seco** | Parser `.reg`, plan JSON/heredado, tabla Rules/`AllowedKind`/`LocalPath` |
| `WindowsPreferences.cs` (WindowsTuning) | `installer::windows_tuning` | **Migrado en seco** | Tabla Options verbatim, `Valid`, backup TSV cabecera `MacDock.WindowsTuning/1` con rechazos |
| `Setup.cs` + auto-inicio | `installer::setup_plan` | **Migrado en seco** | Planes install/uninstall como datos, guardas y clasificador de auto-inicio; nunca escribe registro/Inicio |
| `AdminRestart.cs` | — | **PENDIENTE** | Elevación/reinicio administrativo sin portar |
| `Native.cs` | `native` | **Parcial-avanzado** | Ola 1a completa por familias: user32 (hooks WH_KEYBOARD_LL/WinEvent en hilo propio, SendInput, hotkeys, timers, SPI, cursor), gdi32 (captura BitBlt/PrintWindow/GetDIBits), dwmapi (atributos+thumbnails vía crate `windows`), shell32/ole32 COM (iconos `IShellItemImageFactory`, .lnk, AUMID), powrprof, dxva2, wlanapi, bthprops, WNF, advapi32 (token), DEVMODE, cfgmgr32. Sin portar: `Saver` audio (IMMDevice), `IContextMenu3`/verbos extra, `SHCreateStreamOnFileEx` |
| `RenderSurface.cs` + GDI+ | `render` (+`native::gdiplus`) | **Migrado** (pipeline) | Canvas GDI+ plano: rutas redondeadas de `Ui.RoundPath` (arcos reales), degradados, elipses, texto Inter; bitmaps asignados Argb/PArgb (scan0=NULL) verificados byte a byte contra .NET; test píxel-exacto en DC real |
| `Ui.cs` (resto) | `render`/`native` | Parcial | Tokens+RoundPath sí; sombras/menús Mac **pendientes** |
| `MediaMonitor.cs` + GSMTC (`Saver.MediaControl`) | `media` + `native/sys` | **Parcial** (T5/Ola H) | Lector GSMTC único + fallback audible/`FormatTrack`; Centro e Isla consumen la misma pista; transporte por teclas multimedia |
| `ControlCenterCapsules.cs` | `control-center` + `app/centro_window` | **Parcial** (T3/Ola D) | Ventana de Cápsulas en runtime con material Static neutro; puerta 70,7 % frente al cristal sobre fondo real del original (pendiente Ola K). La ventana clásica (`MenuBar.cs`) también corre en runtime: puerta 3,111 % (interior 2,329 %) con SSID/radios/brillo WMI reales verificados. Detalle en RUST-DECISIONES.md (T3) y PUERTAS-PENDIENTES.md |
| `Island.cs` | `island` | Parcial | `BoundOffset` sí; paneles/clima (red ya migrada) y ventana **pendientes** |
| `WindowAnimations.cs` | `dock::animations` | Parcial | Config + matemática `AnimationShape` sí; motor de captura/overlay **pendiente** |
| `Dock.cs` (layout + ventana) | `dock::layout` + `app::dock_window` | Parcial | `DoLayout` lupa (coseno, spread Ic·2.7), HitIndex, rebote, suavizado exp; ventana del Dock (fondo en capas TileColumn, iconos preescalados, lupa, tooltip, arrastre) con **puerta visual OK** (reposo 0,320 %, lupa 0,868 %); el resto del formulario (eventos reales/menús) **pendiente** |
| `DockPreview.cs` | `native::dwm` | Parcial | Registro/actualización de miniaturas DWM listos; ventana **pendiente** |
| `Stack.cs` | `dock` | **PENDIENTE** | Sin portar |
| `Ajustes.cs` + `AjustesControls.cs` | app | **PENDIENTE** | GUI de ajustes sin portar (el catálogo de opciones de `InitMacFeatures` no se transcribió) |
| `Finder.cs` | `finder` | Parcial | `FileOps` puro+ejecución sí; la ventana **pendiente** |
| `FileOps.cs` | `finder::ops` + `native::fileops` | **Migrado** | SHFileOperation (papelera/mover/copiar/renombrar), propiedades, Abrir con, mostrar en Explorador. Portapapeles OLE **pendiente** |
| `ShellMenu.cs` | `native::shell_menu` | **Migrado** (núcleo) | Lectura del menú real (IShellFolder/IContextMenu2) con limpieza/separadores del original; invocar comandos. Sin UI que lo muestre aún |
| `Launcher.cs` + `LauncherSurface.cs` | `launcher` | Parcial | `LayoutBounds` sí (caso DryRun L2); catálogo/ventana **pendientes** |
| `MenuBar.cs` | `menubar` | **PENDIENTE** | Sin ventana (sí: tokens, SysToggles nativos, reloj no portado) |
| `Spotlight.cs` | `spotlight` + ventana de prueba | Parcial | Calc primero + ventana real Ola 2 con captura (ver números); búsqueda/resultados **pendientes** |
| `QuickLook.cs` | ventana de prueba | Parcial | Vista previa de texto propia renderizada; preview handlers COM **pendientes** |
| `WinWatch.cs` | `native::win32::WinWatch` | **Migrado** | Un hook 0x03-0x17 + 0x8000-0x8003 en hilo propio con bucle bloqueante |
| `SystemActions.cs` | `native` (piezas) | Parcial | PressKeys/ShellExecute/ShutdownPrivilege listos; sin UI que los dispare |
| `SysToggles.cs` | `native::sys` | Parcial | wlanapi (interfaces/redes), bthprops, WNF No molestar; UI **pendiente** |
| `Saver.cs` (resto) | `battery::gamma` + `native::sys` | Parcial | Gamma/CPU/memoria/brillo dxva2 listos; audio/AppNap/timers **pendientes** |
| `ShellIconRecovery.cs` | — | **PENDIENTE** | Solo constaría el XML; no portado |
| `DeviceDrawer.cs` | `battery` | Parcial | `DisplayName` sí; la ventana **pendiente** |

## Números medidos (esta tanda)

- Tests por crate: **106 en total** en verde (`cargo test --workspace`;
  antes 85; incluye el test de bytes del bitmap Argb asignado contra .NET).
- **Auditoría Paso 0 (esta tanda)**: discrepancias encontradas y corregidas:
  (1) `fileops::struct_sizes` afirmaba 104 para `SHELLEXECUTEINFOW`; el
  tamaño real x64 es 112 (aserción corregida, struct sin cambios).
  (2) El desglose anterior sumaba 83 pero `native` ya tenía 12 tests
  (shell_menu y window): total real 85. Resto verificado: git limpio,
  39 `.cs` idénticos al original por SHA-256, hashes de dist/Releases
  coincidentes con lo registrado, clippy limpio, release OK.
- Red real: `--weather-probe Madrid` → 0° código 45 (escribió
  `clima.txt`); `--lyrics-probe "Bohemian Rhapsody|Queen"` → exit 0 y
  fichero `.lrc` de 2605 B en la caché aislada.
- Ventanas Ola 2 (proceso aislado `--datos` en %TEMP%, captura PrintWindow):
  Spotlight 800×150 (escala 1,25): centro píxel exacto (40,40,44) del token
  oscuro, esquina con alfa 0 en la capa, texto renderizado (~293 píxeles
  claros); QuickLook 700×475: centro (246,246,248). Banco de 60/30
  fotogramas ejecutado en cada prueba (salida a consola del padre).
- **60 ciclos** crear/dibujar/destruir ventana: handles 145→155 en el
  ciclo 10 y **planos en 155** hasta el 60; Private 1,78→2,52 MiB y plano
  desde el ciclo 10. Sin fuga lineal (criterio CLAUDE.md: sube y se estabiliza).
- **Reposo del arnés idle** (`MACDOCK_TEST_IDLE`, ventana oculta 1×1 con
  bucle bloqueante, release): mediana 3×60 s = **1,34 MiB Private,
  0,000 % CPU**, 110 handles planos, 2 hilos. Es el coste base del proceso,
  **NO VERIFICADO como reposo del Dock** (la ventana del Dock no existe aún;
  el original da ~36 MiB / 0,000 % con Dock+Isla).
- **Puerta visual del Dock** (`tools\visual-diff.ps1` + `tools\visual_diff.py`;
  mismo `--datos`, geometría 1302×193 en (309,887) a escala 1,25, cursor sobre
  el Explorador para la lupa; tolerancia ±3 por canal, umbral ≤1 %):
  | pieza | % fuera de ±3 | diff medio | estado |
  |---|---:|---:|---|
  | reposo | 0,320 % | 0,069 | OK |
  | lupa | 0,868 % | 0,242 | OK |

  Progreso desde la primera corrida: reposo 27,423 % → 0,331 %; lupa
  37,802 % → 0,879 %. Puertas añadidas en Ola A: **vista previa 0,487 % OK**
  (DWM, hover 400 ms, opacidad 0,97) y **pila 2,096 % FAIL** (layout,
  posición y contenido idénticos; quedan diferencias de métricas de texto
  ±1–4 px: el ClearType de la pila va sobre el DC de pintado porque en el
  DIB GDI+ rasteriza en gris, verificado con sondas). Capturas, mapa de
  calor y lado a lado en `docs\img\rust-vs-original\`. Causas corregidas
  (ver DECISIONES): bitmaps
  asignados Argb/PArgb en vez de Scan0 externo, exports reales
  `GdipGetImageGraphicsContext`/`GdipBitmapUnlockBits`, columna TileColumn
  cacheada copiada por bytes, tapas en PArgb copiadas por bytes, arcos y
  rectángulos reales (sin truncar), degradado lineal float e
  `AntiAliasGridFit` (3, no ClearType 4).
- **Reposo con la ventana del Dock** (exe release del arnés
  `MACDOCK_TEST_DOCK_HOLD_MS` con cursor real quieto; `tools\medir.ps1`,
  mediana 3×60 s): **10,00 MiB Private** (9,94–10,04), **0,000 % CPU**,
  328 handles, 46 GDI. 60 ciclos de lupa (cursor entra/sale): Private
  9,94→10,16 MiB, plano en 10,11 desde el ciclo 10; handles 326 planos;
  GDI 46 plano. Sin crecimiento lineal. OJO: es el proceso del arnés de
  prueba; el bucle principal real aún no está conectado (`main` sin
  bandera sale con código 3), así que el reposo de la app completa sigue
  **NO VERIFICADO**.
- **Paso 0 MacDock 2.0 (14/12/2026)**: fmt/clippy/test (106) y builds
  workspace+release en verde; `src/*.cs` 39/39 idénticos a `mac-os-main`.
  Discrepancias del encargo: (1) los hashes citados como históricos C#
  (`3BBE529A…`/`4622EC4F…`) son del exe/ZIP **Rust** anterior, no del C#
  (vigente `A7CE3E66…`); (2) no hay `unsafe` fuera de `macdock-native`
  (búsqueda en los 14 crates restantes: cero bloques, solo comentarios).
  Perfil release: opt-level 3/thin (1.330.176 B) → `s`/fat/abort
  (949.248 B) y, tras el banco de la Ola A, **`z`/fat/abort (921.600 B
  en entrega)**, bajo los 1.066.496 B del C#. `cargo-bloat` instalado
  (con LTO fat domina «Unknown» 73 %: atribución limitada);
  `cargo-udeps` instalado pero exige nightly (no disponible: análisis
  NO VERIFICADO; se auditaron dependencias a mano y por clippy).
- **Ola 0 runtime**: `main` sin banderas arranca el Dock real con bucle
  bloqueante (antes salía con código 3), instancia única, `arranque.log`
  y hook de pánico a `error.log` (rotación 256 KiB, Dock.cs:117).
  `--exit` (WM_CLOSE), `--trim` (vacía cachés de iconos/columna, sin
  tocar el working set), `--finder` y `--spotlight` (mensajes registrados;
  abren sus ventanas persistentes y vuelven al Dock) verificados en vivo.
  Reposo del runtime (datos de prueba vacíos, `tools\medir.ps1` agregado
  3×60 s): **8,56 MiB Private mediana** (8,43–8,59), CPU 0,000 %; con los
  13 iconos de la puerta, el arnés da 10,05 MiB (ver RUST-MEMORIA.md).
  Tras `--trim`: 8,36 MiB (−0,20). Smoke test en `build-rust.ps1`
  superado (Defender limpio, ventana `MacDockWindow` a los 10 s, salida 0).
  **Línea base real** (datos de la puerta: config IconSize=48/Magnification=1.8
  y 13 elementos, ver RUST-MEMORIA.md): runtime **11,07 MiB** antes de la
  LRU → **10,00 MiB** tras acotar la caché de iconos a 1 MiB (40 entradas /
  1.023.424 B tras barrer la lupa; 11,29 MiB medidos justo tras el barrido).
  **Banco continuo** (`MACDOCK_TEST_DOCK_BENCH_MS`, barrido triangular
  12 s, n=512): opt `s` p50 7,37/p95 10,73/máx 13,40 ms (949.248 B);
  opt `z` p50 7,12/**p95 8,66**/máx 14,19 (867.328 B en build sin windres;
  921.600 B en entrega); opt `3` p50 6,76/p95 11,10/máx 14,43
  (1.030.656 B). Adoptado `z` (menor binario y mejor p95 en esta muestra;
  objetivo p95 ≤16,7 ms cumplido en los tres).
- **Resto de la Ola A**: auto-ocultamiento por deslizamiento (si una
  ventana tapa el Dock o hay pantalla completa, con peek en el borde
  inferior), esquinas calientes puras y probadas (`macdock-dock::corners`:
  Win+Tab/Win+D reales; la del Lanzador queda detectada y probada, su
  ventana es Ola F), menús contextuales del Dock (clic derecho, estilo
  MacRenderer, submenús aplanados documentados; verificado en vivo:
  abre, Esc cierra y `--exit` sale 0) y **arrastre OLE** de archivos
  fuera de la pila (`IDataObject` CF_HDROP manual en `native::ole`, con
  test de ida y vuelta del DROPFILES). Orientaciones laterales: **NO
  APLICA** (el original no tiene orientación del Dock configurable;
  solo existe `dmDisplayOrientation` de DEVMODE). Banco ×3 por perfil
  (n=512 c/u): medianas de p95 `z` 6,94 / `s` 6,78 / `3` 6,63 ms —
  confirmado `z` por tamaño. Piso de memoria y veredicto ≤10 MiB en
  RUST-MEMORIA.md (**no alcanzable**: ≈11,0 MiB esperados con
  MenuBar+Isla; demostrado con números).
- **Ola B (Isla integrada)**: con `Isla=1`, el runtime real muestra la
  cápsula compacta (ojos/reloj según config) y la tickea en `burst_loop`
  con despertares acotados (`wake_ms`: 16 ms animando, 250 ms parpadeo/
  auto-contracción, 1 s reloj; bloqueante si no hay nada que animar).
  Clic = expandir/contraer, rueda = cambiar de panel con fundido,
  auto-contracción según config. Verificado en vivo contra el portable
  C#: compacta **idéntica** (diff 0,0 % en la cápsula, tol ±3), expandida
  muestra el panel Hoy real y `--exit` sale 0. Panel Música real (GSMTC)
  pendiente de la Ola H: en runtime no se ofrece. Reposo Dock+Isla tras
  expandir/contraer: **13,08 MiB** (mediana 3×60 s, con retención).
  La puerta visual del Dock de esta tanda quedó **contaminada** por una
  ventana del escritorio en la zona de captura (el Dock coincide píxel a
  píxel por inspección; NO VERIFICADO en esta corrida).
- **Bloque correctivo pre-Ola C**: piso re-medido (Dock solo 12,75 MiB;
  +Isla limpia 13,31, incremental +0,56; tras expandir/contraer 13,21
  con buffer de fundido reutilizado y `HeapCompact` al contraer);
  despertares por plazo único (sin timer fijo de 120 ms ni de 1 s;
  reposo 60 s: 0,00 ms de CPU en Dock solo e Isla por defecto,
  15,6–31,3 ms con parpadeo; contextos/s NO DISPONIBLE sin PDH);
  **puerta visual completa en verde** (reposo 0,320 %, lupa 0,868 %,
  vista 0,497 %, **pila 0,865 %**) tras replicar `ClearTypeGridFit=5`
  y los formatos/medidas exactos de `Stack.cs`; Isla expandida
  reescrita desde `PresentExpanded` (Hoy verificado en vivo; Sistema
  en el portable NO VERIFICADO). La Isla consta **PARCIAL** con su
  lista pendiente (GSMTC, carátulas, ecualizador, arrastre, mirada,
  volumen, microinteracciones, movimiento reducido). Tests: **124**.
  El estado BASE ≤10 MiB sigue incumplido (Dock solo 12,75): deuda
  explícita de recorte, sin relajar el objetivo (ver RUST-MEMORIA.md).
- **Ola C (MenuBar integrada)**: barra superior en el runtime con
  `MenuBar=1` (logo, app activa con FileDescription real, título,
  reloj, CC, batería, volumen, Wi-Fi y bandeja; reserva AppBar,
  auto-ocultación por deslizamiento, ocultación a pantalla completa y
  `FixUnderMenuBar`). Dibujo sobre bitmap PArgb como `RenderSurface`;
  puerta de la franja **2,45 %** (relleno/posiciones exactos, residuo
  de bordes AA en app/título; tol ±3 sin subir). **BASE medido:
  13,61 MiB** (Dock+MenuBar+Isla compacta, 3×60 s; MenuBar +0,30).
  Clics reales: reloj (Win+N) y logo (Inicio); el resto espera a sus
  olas (D/F/G). Tests: **126**.
- **Cierre T2 (BatteryHub en runtime)**: el popup BH1 pasa de arnés a
  ventana del runtime (clic en «Periféricos» o menú «Ver periféricos»:
  filas con anillo/glifo/estado, selección por clic, rueda y teclado,
  Esc/clic fuera cierran; verificado en vivo con salida 0). La Isla y
  la MenuBar constan PARCIAL con sus listas pendientes (ver
  RUST-PARITY.md). Estado de olas y siguiente acción (T3/K0) en
  `docs/RUST-PROGRESO.md`; resumen nocturno en `docs/INFORME-NOCTURNO.md`.
- **T0 (v5, regresión de memoria)**: bisección con worktree en 6 commits
  (10,01 → **12,96 en 63ce88b** → 12,89 en HEAD). Causa: `frame_scratch`
  y `caps_scratch` retenidos. Palancas medidas una a una (tabla en
  RUST-MEMORIA.md): liberar el frame por fotograma (−2,84 MiB), tapas
  sin retener (−0,13), HeapCompact post-arranque (−0,06), columna por
  LockBits (neutro), temporal de MenuBar persistente (BASE −0,62);
  revertidas por empeorar: soltar fuentes de iconos, LFH, caché de
  pinceles, iconos a 96 px. Confirmación 3×60 s: Dock **9,75**,
  Dock+Isla **10,25**, **BASE 11,04 MiB** (objetivo ≤10 incumplido por
  ~1,0 MiB de retención difusa, sin relajarlo). `contextos.ps1` pasa a
  `QueryProcessCycleTime` (0 ciclos en reposo). **Puerta visual tras
  T0: NO VERIFICADA en esta corrida** (sesión bloqueada durante las
  capturas; la última corrida válida, pre-T0, fue verde completa).
- **Post-T0 + T1**: banco continuo (3 corridas, n=512): liberar por
  fotograma subía el p50 un 13 %; con retención en animación +
  liberación ociosa a 1,5 s el coste desaparece (p50 5,71/p95 7,07 ms,
  como pre-T0). Palancas restantes medidas (COM perezoso ✓ en el
  arrastre; hilo corto de iconos y superficie al contenido ✘ con
  números en RUST-MEMORIA.md). **BASE final: 11,15 MiB** (3×60 s) con
  **puerta anti-regresión** registrada (≤+0,10 MiB por tarea sin
  compensación). Puerta Dock repetida con sesión activa: **OK**
  (0,331/0,879/0,487/0,868 %); `visual-diff.ps1` aborta con código 2
  si la sesión está bloqueada y las pendientes viven en
  `docs/PUERTAS-PENDIENTES.md`. BH1 con refresco PnP por plazo único
  de 2 s solo con el anillo visible. Tests: **130**.
- **K0 (T2, experimento del cristal)**: ligera GDI (StretchBlt 1/8 +
  blur CPU + bicúbico) 16 ms/update, fidelidad 0,61 %, ΔPrivate
  ≤1,2 MiB; GPU DXGI+D3D11 fidelidad 0,00 % pero +19,3 MiB de
  dispositivo. `WDA_EXCLUDEFROMCAPTURE` excluye en ambas rutas.
  Decisión: **Live por defecto = ligera**; GPU opcional desactivado.
  BASE con K0 enlazado: 10,23 MiB (sin regresión; deuda de carga
  diferida de d3d11/dxgi registrada para la Ola K).
- Entrega: `build-rust.ps1` — `dist-rust\MacDock.exe` (1.003.008 B) SHA-256
  `1BAEAA13E41A3834D71965F620944E7FB50A7933E2BB2957E69C59338FF313C6`;
  `Releases-rust\MacDock-Portable.zip` SHA-256
  `25DCA0A13C02A9F276AE9EF66B3751DEB1C18CD298EF21F9D74A7EC39714C50C`.

## NO VERIFICADO / límites conocidos

- Paridad visual completa del resto de ventanas (Finder, Launcher,
  Centro, Spotlight, QuickLook, Ajustes): del Dock tienen puerta superada
  reposo/lupa/vista/**pila 0,865 %** (corrida completa verde tras el
  bloque correctivo; la pila ya no está al 2,1 %); la Isla compacta
  coincide con el original (0,0 % en la cápsula) y el panel Hoy expandido
  coincide en disposición (diff numérico contaminado por fondo traslúcido
  cambiante y segundos; contenido y posición
  idénticos; difieren las métricas de texto ClearType ±1–4 px) y DPI 150 %
  no se ha podido medir sin cambiar el DPI del sistema (prohibido).
- Reposo con Dock+MenuBar+Isla compacta y servicios (desde la Ola C rige
  el ≤10 MiB agregado; hoy Dock+Isla integrados, MenuBar pendiente) y bench continuo de
  fotogramas en release (el arnés solo registró n=3 cambios:
  p50 10,26 ms / p95 29,96 ms): NO VERIFICADO.
- Ola 3-5 completas: faltan las ventanas de Launcher/Finder/MenuBar/Centro/
  Ajustes y el motor de animaciones; la lógica pura y los nativos están.
- `windows` crate en MSVC (aquí GNU), Windows 10, multimonitor real,
  instalador ejecutable (solo planes en seco), firma digital.
- Diferencias menores anotadas: WinHTTP sin proxy del sistema
  (`NO_PROXY`); `Home`/`End` del popup con lista vacía replican el original
  incluyendo el quirk de `PageDown`; `enable_token_privilege` no devuelve
  el matiz ERROR_NOT_ALL_ASSIGNED (1300) del original.
