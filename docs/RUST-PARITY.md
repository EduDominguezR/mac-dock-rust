# RUST-PARITY — Mapa de paridad C# → Rust

Base: commit `f4c4760`. Juez: `src/*.cs` (39 ficheros, SHA-256 idénticos a
`mac-os-main\src`, verificado 14/12/2026). Estados: **MIGRADO** (integrado y
probado), **PARCIAL** (parte sin integrar o sin validar), **PENDIENTE**,
**VALIDADO** = MIGRADO + prueba de paridad/visual en verde.
Un modelo puro o una ventana de prueba NO cuentan como integrados.

| Archivo C# | Comportamiento | Crate / módulo Rust | Estado | Prueba de paridad | Limitaciones |
|---|---|---|---|---|---|
| `Dock.cs` (`Program`, CLI) | `--datos`, `--exit`, `--trim`, `--finder`, `--spotlight`, singleton, DPI | `app/main.rs` | MIGRADO (Ola 0) | `--datos` rechaza real/relativo (exit 2); smoke: arranque vivo 10 s, `--exit` salida 0 | Instalador por bandera sigue en seco (Ola I) |
| `Dock.cs` (`Config`) | `config.ini` clave=valor, Save con orden/redondeos, alias y migración | `core/config.rs` | VALIDADO | Tests contra valores del original | `LegacySettings` aparte |
| `Dock.cs` (`DockForm`, layout) | `DoLayout` lupa, `Bounce`, suavizados | `dock/layout.rs` | MIGRADO | Tests `rest_layout`, `magnification_cos` | — |
| `Dock.cs` (`DockForm`, ventana) | Fondo en capas, iconos, lupa, tooltip, arrastre, reloj, periféricos, auto-hide, esquinas, menús | `app/dock_window.rs` | PARCIAL | **Puertas OK**: reposo 0,320 %, lupa 0,868 %, vista previa 0,497 %, pila 0,865 % (tol ±3, corrida completa verde) | Auto-hide/esquinas/menús integrados y probados; orientaciones NO APLICA (sin config en el original); menú de periféricos/ajustes/lanzador pendientes de sus olas |
| `Saver.cs` | Gamma, brillo, AppNap, audio | `battery/gamma.rs`, `native/sys.rs`, `native/win32.rs` | PARCIAL | Gamma portada; brillo de panel WMI + respaldo gamma en el Centro; AppNap EcoQoS con batería (backend, planificador y tick de 3 s; frenado real sin verificar en batería) | Timers del juez sin portar |
| `DockPreview.cs` | Miniaturas DWM sobre el icono (hover 400 ms, opacidad 0,97) | `app/dock_window.rs` (preview en `burst_loop`) | VALIDADO (puerta vista) | Puerta visual vista 0,487 % | Multi-ventana (hasta 4) y clic-enfocar implementados; contador +N sin ejercitar en la puerta |
| `Stack.cs` | Pila (agrupada por fecha/tipo, filtro, teclado, arrastre OLE) | `app/dock_window.rs` (pila integrada) + `native/ole.rs` | PARCIAL | **Puerta visual pila 0,865 % OK** (tol ±3) tras replicar `ClearTypeGridFit=5`, formatos `GenericDefault`/`NoWrap+Ellipsis` y `nf.Height×2.1`; test DROPFILES ida/vuelta | Menú contextual propio y foco de teclado reales pendientes (ventana NOACTIVATE) |
| `Dock.cs` (trim/log) | `TrimMemory` (cooldown+busy), `error.log` con dedup/rotación 256 KiB | `app/main.rs` (`append_log`, hook de pánico) | PARCIAL | `--trim` verificado en vivo (−0,20 MiB); `arranque.log`/`error.log` creados | Trim = vaciar cachés de iconos/columna (sin GC ni recorte de WS); dedup de 30/60 s no portada |
| `Calc.cs` | Parser + unidades (Spotlight) | `core/calc.rs` | MIGRADO | Tests del crate | — |
| `DisplayGeometry.cs` | Intersecciones de monitores | `core/geometry.rs` | MIGRADO | Tests | Multimonitor real NO VERIFICADO |
| `Native.cs` | Win32/GDI+/COM/DWM/PnP/energía/audio/DPI/monitores | `native` (12 módulos) | PARCIAL | Tests por familia + sondas vivas (clima, letras, iconos) | Audio Saver, `IContextMenu3` extra, `SHCreateStreamOnFileEx` |
| `RenderSurface.cs` | Superficie premultiplicada, TileColumn, Present | `render/canvas.rs` + `native/gdiplus.rs` | VALIDADO (Dock) | Test píxel-exacto en DC real; bytes Argb/PArgb contra .NET | Resto de superficies sin puerta visual |
| `Ui.cs` | Tokens, `RoundPath`, menús Mac | `core/tokens.rs`, `render` | PARCIAL | Tests de tokens | Menús/sombras pendientes |
| `BatteryHub.cs` + `PeripheralBattery.cs` | Scan/dedup/timeout, anillos/glifos/rayo, popup BH1 | `battery` (`lib`, `ring`, `popup`) + `app/battery_popup.rs` | PARCIAL | Tests + arnés BH1-C + **popup en runtime verificado en vivo** (clic/rueda/teclado/Esc, anclado al anillo) | Lecturas reales según hardware (snapshot PnP del arranque, sin refresco periódico aún); cajón de dispositivos del Centro → Ola D |
| `PnpBatteryProvider.cs` | Enumeración PnP (cfgmgr32) | `battery/pnp.rs` + `native` | PARCIAL | `Kind()` y scan probados | Cobertura de dispositivos real limitada |
| `MediaMonitor.cs` | GSMTC (misma pista pausada) | `media/lib.rs` | PARCIAL | `SamePausedTrack` portado | Fuente GSMTC completa pendiente (Ola B/H) |
| `Lyrics.cs` | Parseo LRC + red/caché | `media/lyrics.rs` | MIGRADO | Sonda viva `--lyrics-probe` exit 0, `.lrc` 2605 B | Sin proxy del sistema (anotado) |
| `IslandWeather.cs` | Caché `clima.txt` + red | `media/weather.rs` | MIGRADO | Sonda viva `--weather-probe Madrid` | — |
| `Island.cs` | Modelo de paneles/resorte/blink + ventana integrada | `island/model.rs`, `app/island_window.rs` (`create_runtime`+`tick`) | **PARCIAL** | Tests de modelo + 5 de ventana (resorte, fundido, wake, auto-contraer); arnés OK; compacta idéntica al original; expandida Hoy con layout exacto (cabecera, flechas, hora con segundos) verificado visualmente; puerta Dock completa OK (ver abajo) | **Pendiente** (Ola H o antes si hay presupuesto): música real GSMTC (en runtime no se ofrece el panel), carátulas + paleta, ecualizador real (WASAPI loopback en v4), arrastre/mover la Isla, mirada al cursor, volumen en Isla, microinteracciones (destellos, compresión al pulsar, gestos), movimiento reducido. Desplazamiento bajo la MenuBar: Ola C. Panel Sistema: layout replicado de `DrawStatusPanel`; captura en vivo contra el portable NO VERIFICADA (flechas inalcanzables por mensajes sintéticos) |
| `ControlCenterCapsules.cs` | Validación de piezas, paleta neutra, cristal | `control-center/lib.rs` + `app/centro_window.rs` | PARCIAL | Ventana de Cápsulas en runtime (rejilla, música a 2 filas, sliders); cristal vivo K con velo por tono y matriz GlassVibrance | Puerta numérica inestable por fondo vivo (80,98 % medido en K) |
| `DeviceDrawer.cs` | Cajón de dispositivos, glifos | `battery`, `control-center` | PARCIAL | `DisplayName` portado | Ventana pendiente (Ola D) |
| `Finder.cs` + `FileOps.cs` | Modelo (vistas, favoritos, filtro, búsqueda) y operaciones SHFileOperation | `finder/model.rs`, `finder/ops.rs`, `native/fileops.rs`, `app/finder_window.rs`, `app/context_menu.rs` | PARCIAL | Runtime verificada en vivo: barra lateral, clic/doble clic, arrastre OLE, drop, teclado completo (F2, Ctrl+C/X/V/A, Supr, Espacio→Quick Look), refresco por mtime, menú contextual con Etiquetas (almacén, columna, filtro); columnas y galería con Ctrl+1..4, menú y vista por defecto 0–3; geometría del juez (ventana 1060×660·s tope wa-80, topBar 50·s con semáforos/chevrones/título/SortMenu/vistas/búsqueda, sidebar 196·s, pathBar 28·s con migas y estado, columnas 340/160/140/90/132·s), barra de filtros 36·s con búsqueda avanzada (nombre/tipo/fecha/alcance, lotes, progreso, cancelación) y menú/arrastre de favoritos de la barra lateral con persistencia atómica y scroll (tests puros y arnés salida 0) | Puerta numérica contra el original pendiente; hover de la barra lateral y resto de puertas visuales sin verificar en vivo |
| `Spotlight.cs` | Ventana + calc primero | `spotlight/lib.rs` + `app/main.rs` (`run_spotlight_window`) | PARCIAL | Runtime verificada en vivo: calc («10/4»→2.5), apps/ajustes ranqueados, recientes persistidos, teclado/ratón/rueda, Shift+Espacio→QL | Archivos desde el índice propio del HOME (no OLE DB del juez); su fila verificada solo tras scroll |
| `QuickLook.cs` | Vista previa de texto/imagen | `app/finder_window.rs` (`run_quicklook`) + `native/ole.rs` (`try_preview_handler`) | PARCIAL | Verificado en vivo: texto, imagen e icono grande, PDF por visor COM real, y botón «Abrir con {app}» (AssocQueryString) visible; texto desplazable con rueda/teclado (test puro, sin captura en vivo) | Apertura del botón sin verificar (no lanzar apps en pruebas); scroll sin verificar en vivo |
| `Launcher.cs` + `LauncherSurface.cs` | Catálogo, cuadrícula/lista, búsqueda | `launcher/lib.rs` + `app/launcher_window.rs` | PARCIAL | Runtime verificada en vivo: cuadrícula/lista, chips de categoría, buscador web por motor, sección Recientes y Favoritos (tiles, Ver todos, siembra, clic derecho ancla/desancla), apps empaquetadas UWP con icono, pie (perfil, Bloquear, Energía con menú y confirmación), opciones (vista/orden/ocultar y borrar recientes), cabecera con A-Z/Z-A y menú contextual de celda (Abrir/administrador/anclar/ubicación/desinstalar), índice alfabético lateral y cabeceras de grupo (test puro; captura en vivo bloqueada); apertura con un clic en la cuadrícula lista/resultados (sin verificar en vivo) | Sin puerta numérica contra el portable; índice alfabético sin captura en vivo; clic simple sin probar (lanzaría apps) |
| `MenuBar.cs` (barra) | Barra superior: logo, app activa, título, reloj, CC, batería, volumen, Wi-Fi, bandeja; reserva AppBar; auto-hide; pantalla completa | `app/menubar_window.rs` | PARCIAL | Puerta visual de la franja **2,45 %** (relleno y posiciones exactos; residual de bordes AA); BASE medido 13,61 MiB (MenuBar +0,30) | La franja se dibuja sobre bitmap PArgb como `RenderSurface`. Clics: reloj (Win+N) y logo (Inicio) reales; Launcher (Ola F), bandeja del sistema, Centro de Control y menú de app/sistema completos pendientes (Olas D/F/G). `FixUnderMenuBar` replicado. La Isla ya se desplaza bajo la barra (`place_bounds` con alto) |
| `DockPreview.cs` (DWM) | Registro/actualización de miniaturas | `native/dwm.rs` | MIGRADO | Usado por la vista previa del Dock (puerta vista OK) | — |
| `WindowAnimations.cs` | `AnimationShape`, motor apertura/Genie/cierre | `dock/animations.rs`, `dock/window_anims.rs`, `app/anim_engine.rs` | PARCIAL | Tests puros + demo en vivo (156 fotogramas) | Sin integrar en el flujo real de ventanas (Ola A/B) |
| `Ajustes.cs` + `AjustesControls.cs` | Todas las categorías | `app/settings_window.rs` | PARCIAL | Runtime verificada en vivo: 13 secciones, filas enlazadas a Config con persistencia (magnificación y ReserveSpace medidos en disco), energía con confirmación y backend real; filas de elección de 2–4 opciones como radios verticales (10+26·n)·s con selección por clic y «Tema de la isla» con tres baldosas de vista previa (Claro/Oscuro/Automático, 116·s), scroll por alturas variables (tests puros) | Windows en solo lectura y aplicación en caliente completa |
| `MenuBar`/`SysToggles.cs` | Wi-Fi, Bluetooth, DND, volumen maestro, SSID, radios, Compartir, brillo WMI | `native/sys.rs` | PARCIAL | En el Centro en runtime: SSID real, radios WinRT, brillo WMI 45 % verificado en vivo, volumen maestro leído (sin tocarlo en pruebas) | Resto de SysToggles y acciones reales de radios según hardware (sin Bluetooth en esta máquina) |
| `Saver.cs` | Gamma, brillo, AppNap, audio | `battery/gamma.rs`, `native/sys.rs` | PARCIAL | Gamma portada; brillo de panel WMI + respaldo gamma en el Centro | Audio/AppNap/timers pendientes (T5/H) |
| `PowerActions.cs` | Lock/Suspender/Apagar/Reiniciar con confirmación | `core/power.rs` + `native` | PARCIAL | Backend falso en tests (una llamada/cancelar/doble/fallo) | Acciones reales nunca en pruebas; UI pendiente |
| `SystemActions.cs` | PressKeys/ShellExecute | `native` | PARCIAL | Nativos listos | Sin UI |
| `WindowsPreferences.cs` | Tabla WindowsTuning + backup TSV | `installer/windows_tuning.rs` | MIGRADO (seco) | Tests de tabla/`Valid`/backup | Nunca escribe el registro real en pruebas |
| `LegacySettings.cs` | Reglas de restauración | `installer/legacy_rules.rs` | PARCIAL | Tests de reglas | Restore real solo seco |
| `InstallerBackups.cs` | Parseo `.reg` legacy | `installer/lib.rs` | PARCIAL | Parser mínimo | JSON de setup pendiente |
| `Setup.cs` + `AdminRestart.cs` | Instalar/desinstalar, elevación, auto-inicio `.lnk` | `installer/setup_plan.rs` + `app/main.rs` | PARCIAL (solo seco) | `--install`/`--uninstall` en seco verificados (guarda con --datos exit 1; planes exit 0 sin escribir nada) | Ejecutables reales pendientes; AdminRestart sigue sin portar |
| `ShellIconRecovery.cs` | Recuperación de iconos elevada | — | PENDIENTE | — | Solo constaría el XML |
| `ShellMenu.cs` | Menú contextual real del shell | `native/shell_menu.rs` | MIGRADO (núcleo) | Tests de lectura/limpieza | Invocar verbos extra pendiente |
| `WinWatch.cs` | Hook de ventana 0x03–0x17 + 0x8000–0x8003 | `native/win32` | MIGRADO | Hilo propio con bucle bloqueante probado | — |
| `app.config` / manifiesto / `dock.ico` / fuentes | PerMonitorV2 asInvoker, x64 | `build-rust.ps1` (windres) | PARCIAL | Recursos incrustados si hay windres | MSVC NO VERIFICADO (sin link.exe en esta máquina) |

## Hallazgos del Paso 0 (14/12/2026)

- `cargo fmt --check`, `clippy -D warnings`, `cargo test` (106), build de
  workspace y release: **verdes**. Exe release: 1.330.176 B.
- `src/*.cs`: 39/39 idénticos por SHA-256 a `mac-os-main\src`.
- Discrepancia del encargo: los hashes `3BBE529A…`/`4622EC4F…` citados como
  «históricos C#» son en realidad los del exe/ZIP **Rust** de la entrega
  anterior (paquete C# vigente: exe `A7CE3E66…`, ver REPORT/CLAUDE.md).
  No se alteran las referencias C#.
- `unsafe` fuera de `macdock-native`: **ninguno** (verificado por búsqueda
  en los 14 crates restantes; solo comentarios «Sin unsafe»). El hallazgo
  (a) del encargo no se reproduce; queda el trabajo de documentar SAFETY
  dentro de native por familias.
- Crates sin uso en runtime: todos los de componentes (sus ventanas son
  arneses `MACDOCK_TEST_*`); `main` sin bandera sale con código 3 (Ola 0).
- Puerta visual: solo Dock (reposo/lupa) superada. El resto de superficies
  usa capturas del arnés sin comparador todavía.
