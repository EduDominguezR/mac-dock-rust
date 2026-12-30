# RUST-PARITY — Mapa de paridad C# → Rust

v35: la visibilidad de minimizar, restaurar, cerrar y lanzar
sigue **NO VERIFICADA**. [Estado de las pruebas](INFORME-CIERRE-V35.md#d-animaciones).

v34 no añade resultados de paridad: minimizar, restaurar,
cerrar y lanzar siguen **NO VERIFICADAS** en pantalla para
`8ec634b`. [Puertas de animación](INFORME-CIERRE-V34.md#e-animaciones-y-puertas).

La [tabla de animaciones v33](RUST-PENDIENTES-V33.md#ajustes-y-rutas-de-v32)
compara minimizar, restaurar, cerrar y lanzar. El candidato
respeta `SPI_GETCLIENTAREAANIMATION`, igual que C#. El trayecto
desde el icono deja que Windows muestre la ventana normalmente.
La visibilidad de las cuatro rutas en el EXE exacto con movimiento
permitido sigue **NO VERIFICADA**.

La [ronda v32](RUST-PENDIENTES-V32.md) usa el ejecutable publicado
de v28 como referencia de cadencia, consumo y píxeles. Los
diagnósticos instrumentados no sustituyen las puertas del candidato.

La [evaluación v31](RUST-PENDIENTES-V31.md) registra por separado la
primera captura del mezclador, la equivalencia de píxeles y la
cadencia medida. Una mejora de latencia o CPU no basta para acreditar
la paridad visual.

La [matriz v30](INFORME-CIERRE-V30.md#matriz-de-validación) separa
implementación, arnés y escritorio real. La cadencia experimental de
Vivo no acredita paridad temporal; los resultados de v28 se mantienen
identificados por versión.

**Estado de v20.** Finder conserva las cuatro vistas y carga las
columnas por lotes, fuera del hilo de interfaz. Galería usa el mismo
desplazamiento y hit-test que Lista; la búsqueda distingue fallos del
listado y conserva resultados parciales. El renombrado rechaza
colisiones sin sustituir el destino. Los proveedores de contenido
siguen bloqueados para marcadores de nube y puntos de reanálisis.
La bandeja de Windows se confirma por HWND y se invoca por UIA en un
trabajador compartido por el Dock y MenuBar. La prueba real de v20
verificó apertura, cierre y reapertura desde el Dock; véase
[Ronda v20](RUST-PRUEBAS-FINAL.md#ronda-v20).

Base: commit `f4c4760`. Juez: `src/*.cs` (39 ficheros, SHA-256 idénticos a
`mac-os-main\src`, verificado 14/12/2026). Estados: **MIGRADO** (integrado y
probado), **PARCIAL** (parte sin integrar o sin validar), **PENDIENTE**,
**VALIDADO** = MIGRADO + prueba de paridad/visual en verde.

**v16, nombres del Lanzador:** los accesos directos y sus categorías
usan nombres de presentación del Shell. La búsqueda también coincide
con el nombre de archivo. La caché de nombres se invalida por idioma
de interfaz y cambios en el acceso directo o su `desktop.ini`.
El Shell sigue enumerando las aplicaciones empaquetadas.

**v15, Modo juego (solo Rust):** C# no tiene esta función. Rust persiste
Desactivado, Automático o Siempre y reconoce señales de Windows y
nombres de ejecutables elegidos por el usuario. La comprobación de
procesos nuevos consulta solo el nombre y la hora de arranque. Juegos
reales, antitrampas, pantalla completa exclusiva y VRR se mantienen
**NO VERIFICADOS**.

**v14b:** la edición sin `herramientas-elevadas` no ofrece el reinicio
con elevación, el relanzamiento estándar desde una instancia elevada,
la restauración de iconos en HKLM ni «Ejecutar como administrador»
del Lanzador.
Es una diferencia deliberada respecto de las funciones
equivalentes del port anterior.

**v12, lupa:** p95 ≤ 16,7 ms en las cuatro escalas y los tres perfiles
del arnés. A partir de 200 %, el dibujo directo de iconos solo se usa
durante el movimiento. Los nueve fotogramas comparados al volver al
reposo fueron idénticos a la ruta de v11. El barrido modifica píxeles
en movimiento; el delta medido figura en [RUST-MEMORIA.md](RUST-MEMORIA.md#lupa-v12-con-alfa-normalizado).
El cambio de monitor y el DPI físico siguen **NO VERIFICADOS**.

**Histórico, 18/12/2026:** Finder pasó los ciclos de apertura y cierre
cuando la enumeración de Columnas todavía era síncrona. La comparación
visual con C# sigue pendiente. Consultar el alcance actual en
[RUST-PROGRESO.md](RUST-PROGRESO.md).
Un modelo puro o una ventana de prueba NO cuentan como integrados.

**v10:** el arrastre de dos anclas de prueba pasa por `WM_LBUTTONDOWN`,
`WM_MOUSEMOVE` y `WM_LBUTTONUP` del Dock aislado y deja el orden esperado
en `order.txt`. No hay orientación lateral en el Dock C# de referencia.
La comprobación real de monitor/DPI, `TaskbarCreated` y OneDrive queda
**NO VERIFICADA**; existen rutas de código para esos tres casos.

| Archivo C# | Comportamiento | Crate / módulo Rust | Estado | Prueba de paridad | Limitaciones |
|---|---|---|---|---|---|
| `Dock.cs` (`Program`, CLI) | `--datos`, `--exit`, `--trim`, `--finder`, `--spotlight`, singleton, DPI | `app/main.rs` | MIGRADO (Ola 0) | `--datos` rechaza real/relativo (exit 2); smoke: arranque vivo 10 s, `--exit` salida 0 | Instalador por bandera sigue en seco (Ola I) |
| `Dock.cs` (`Config`) | `config.ini` clave=valor, Save con orden/redondeos, alias y migración | `core/config.rs` | VALIDADO | Tests contra valores del original | `LegacySettings` aparte |
| `Dock.cs` (`DockForm`, layout) | `DoLayout` lupa, `Bounce`, suavizados | `dock/layout.rs` | MIGRADO | Tests `rest_layout`, `magnification_cos` | — |
| `Dock.cs` (`DockForm`, ventana) | Fondo en capas, iconos, lupa, tooltip, arrastre, reloj, periféricos, auto-hide, esquinas, menús | `app/dock_window.rs` | PARCIAL | **Puertas OK**: reposo 0,320 %, lupa 0,868 %, vista previa 0,497 %, pila 0,865 % (tol ±3); corrida válida tras corregir cursor guionizado: reposo 0,322 %, lupa 0,972 % (alerta >0,95 %), vista 0,513 %, pila 0,899 % (ver PUERTAS-PENDIENTES.md) | Auto-hide/esquinas/menús integrados y probados; orientaciones NO APLICA (sin config en el original); menú de periféricos/ajustes/lanzador pendientes de sus olas; barra de tareas (`HideTaskbar`) y bandeja (`ShowTray`) portadas en `app/taskbar.rs` + `PART_TRAY` de `menubar_window.rs` (auto-ocultar, marcador v3/legados, WinEvent y `TaskbarCreated`, Win+B/flyout/posicion; sin verificar en vivo, sin captura) |
| `Saver.cs` | Gamma, brillo, AppNap, audio | `battery/gamma.rs`, `native/sys.rs`, `native/win32.rs` | PARCIAL | Gamma portada; brillo de panel WMI + respaldo gamma en el Centro; AppNap EcoQoS con batería (backend, planificador y tick de 3 s; frenado real sin verificar en batería); PeakMeter con tests (nativo de solo lectura, trabajador start/stop y forma de barras); trabajadores de volumen/brillo de 50 ms con test puro del coalescer (sin tocar el hardware en pruebas); marcador gamma v2 (roundtrip/legacy/líneas malas, test puro); LCD `\\.\LCD` leer/escribir con tests puros de byte; DDC en todos los monitores físicos del cursor con test puro de escala | Sin verificación en vivo de LCD/DDC/gamma (prohibido en pruebas); aplicación real de volumen NO VERIFICADA |
| `DockPreview.cs` | Miniaturas DWM sobre el icono (hover 400 ms, opacidad 0,97) | `app/dock_window.rs` (preview en `burst_loop`) | VALIDADO (puerta vista) | Puerta visual vista 0,487 % | Multi-ventana (hasta 4) y clic-enfocar implementados; contador +N sin ejercitar en la puerta |
| `Stack.cs` | Pila (agrupada por fecha/tipo, filtro, teclado, arrastre OLE) | `app/dock_window.rs` (pila integrada) + `native/ole.rs` | PARCIAL | **Puerta visual pila 0,865 % OK** (tol ±3) tras replicar `ClearTypeGridFit=5`, formatos `GenericDefault`/`NoWrap+Ellipsis` y `nf.Height×2.1`; test DROPFILES ida/vuelta; menú contextual por entrada, Espacio→QuickLook y activación/cierre al desactivar con tests puros | Sin captura en vivo del menú ni del foco de la pila en esta sesión |
| `Dock.cs` (trim/log) | `TrimMemory` (cooldown+busy), `error.log` con dedup/rotación 256 KiB | `app/main.rs` (`log_error`/`LogDedup`, hook de pánico) | PARCIAL | `--trim` verificado en vivo (−0,20 MiB); `arranque.log`/`error.log` creados; dedup 30/60 s + duplicado 5 s, formato doble CRLF y rotación 256 KiB con tests puros y de fichero | Trim = vaciar cachés de iconos/columna (sin GC ni recorte de WS, deliberado); `Program.Log` se ejerce hoy solo vía el hook de pánico (sin llamadores generales equivalentes a los `catch` del juez) |
| `Calc.cs` | Parser + unidades (Spotlight) | `core/calc.rs` | MIGRADO | Tests del crate | — |
| `DisplayGeometry.cs` | Intersecciones de monitores | `core/geometry.rs` | MIGRADO | Tests | Multimonitor real NO VERIFICADO |
| `Native.cs` | Win32/GDI+/COM/DWM/PnP/energía/audio/DPI/monitores | `native` (12 módulos) | PARCIAL | Tests por familia + sondas vivas (clima, letras, iconos) | Audio Saver, `IContextMenu3` extra, `SHCreateStreamOnFileEx` |
| `RenderSurface.cs` | Superficie premultiplicada, TileColumn, Present | `render/canvas.rs` + `native/gdiplus.rs` | VALIDADO (Dock) | Test píxel-exacto en DC real; bytes Argb/PArgb contra .NET | Resto de superficies sin puerta visual |
| `Ui.cs` | Tokens, `RoundPath`, menús Mac | `core/tokens.rs`, `render` | PARCIAL | Tests de tokens | Menús/sombras pendientes |
| `BatteryHub.cs` + `PeripheralBattery.cs` | Scan/dedup/timeout, anillos/glifos/rayo, popup BH1 | `battery` (`lib`, `ring`, `popup`) + `app/battery_popup.rs` | PARCIAL | Tests + arnés BH1-C + **popup en runtime verificado en vivo** (clic/rueda/teclado/Esc, anclado al anillo); refresco periódico 5 min con puerta `SyncBatteryRefresh`, plazo PnP interno de 2 s, propagación Dock/popup/Isla y debounce de reconexión 1,5 s ante WM_DEVICECHANGE con tests puros | Lecturas reales según hardware (esta máquina sin periféricos BT con batería legible en la sonda); escaneo síncrono en el tick del Dock (sin hilo aparte; acotado por el plazo interno de 2 s); cajón de dispositivos del Centro → Ola D |
| `PnpBatteryProvider.cs` | Enumeración PnP (cfgmgr32) | `battery/pnp.rs` + `native` | PARCIAL | `Kind()` y scan probados | Cobertura de dispositivos real limitada |
| `MediaMonitor.cs` | GSMTC (misma pista pausada) | `media/lib.rs` | PARCIAL | `SamePausedTrack` portado | Fuente GSMTC completa pendiente (Ola B/H) |
| `Lyrics.cs` | Parseo LRC + red/caché | `media/lyrics.rs` | MIGRADO | Sonda viva `--lyrics-probe` exit 0, `.lrc` 2605 B | Sin proxy del sistema (anotado) |
| `IslandWeather.cs` | Caché `clima.txt` + red | `media/weather.rs` | MIGRADO | Sonda viva `--weather-probe Madrid` | — |
| `Island.cs` | Modelo de paneles/resorte/blink + ventana integrada | `island/model.rs`, `app/island_window.rs` (`create_runtime`+`tick`) | **PARCIAL** | Tests de modelo + 5 de ventana (resorte, fundido, wake, auto-contraer); arnés OK; compacta idéntica al original; expandida Hoy con layout exacto (cabecera, flechas, hora con segundos) verificado visualmente; puerta Dock completa OK (ver abajo); ecualizador con PeakMeter real en el panel Música expandido (tests de trabajador/barras; sin música en vivo en pruebas); pastilla compacta con música `PresentMedia` (tests puros de geometría/glow/letra; sin captura en vivo); letras compactas `PresentLyrics` con karaoke por palabras (tests puros de palabra/slide/UTF-16; sin captura en vivo) | **Pendiente** (Ola H o antes si hay presupuesto): carátulas + paleta, cruce animado de carátula sin portar, arrastre/mover la Isla, mirada al cursor, volumen en Isla, microinteracciones (destellos, compresión al pulsar, gestos), movimiento reducido. Desplazamiento bajo la MenuBar: Ola C. Panel Sistema: layout replicado de `DrawStatusPanel`; captura en vivo contra el portable NO VERIFICADA (flechas inalcanzables por mensajes sintéticos) |
| `ControlCenterCapsules.cs` | Validación de piezas, paleta neutra, cristal | `control-center/lib.rs` + `app/centro_window.rs` | PARCIAL | Ventana de Cápsulas en runtime (rejilla, música a 2 filas, sliders); cristal vivo K con velo por tono y matriz GlassVibrance | Puerta numérica inestable por fondo vivo (80,98 % medido en K) |
| `DeviceDrawer.cs` | Cajón de dispositivos, glifos | `battery`, `control-center` | PARCIAL | `DisplayName` portado | Ventana pendiente (Ola D) |
| `Finder.cs` + `FileOps.cs` | Modelo (vistas, favoritos, filtro, búsqueda) y operaciones SHFileOperation | `finder/model.rs`, `finder/ops.rs`, `native/fileops.rs`, `app/finder_window.rs`, `app/context_menu.rs` | PARCIAL | Runtime verificada en vivo: barra lateral, clic/doble clic, arrastre OLE, drop, teclado completo (F2, Ctrl+C/X/V/A, Supr, Espacio→Quick Look), refresco por mtime, menú contextual con Etiquetas (almacén, columna, filtro); columnas y galería con Ctrl+1..4, menú y vista por defecto 0–3; geometría del juez (ventana 1060×660·s tope wa-80, topBar 50·s con semáforos/chevrones/título/SortMenu/vistas/búsqueda, sidebar 196·s, pathBar 28·s con migas y estado, columnas 340/160/140/90/132·s), barra de filtros 36·s con búsqueda avanzada (nombre/tipo/fecha/alcance, lotes, progreso, cancelación) y menú/arrastre de favoritos de la barra lateral con persistencia atómica y scroll (tests puros y arnés salida 0) | Puerta numérica contra el original pendiente; hover de la barra lateral y resto de puertas visuales sin verificar en vivo |
| `Spotlight.cs` | Ventana + calc primero | `spotlight/lib.rs` + `app/main.rs` (`run_spotlight_window`) | PARCIAL | Runtime verificada en vivo: calc («10/4»→2.5), apps/ajustes ranqueados, recientes persistidos, teclado/ratón/rueda, Shift+Espacio→QL | Archivos desde el índice propio del HOME (no OLE DB del juez); su fila verificada solo tras scroll |
| `QuickLook.cs` | Vista previa de texto/imagen | `app/finder_window.rs` (`run_quicklook`) + `native/ole.rs` (`try_preview_handler`) | PARCIAL | Verificado en vivo: texto, imagen e icono grande, PDF por visor COM real, y botón «Abrir con {app}» (AssocQueryString) visible; texto desplazable con rueda/teclado (test puro, sin captura en vivo) | Apertura del botón sin verificar (no lanzar apps en pruebas); scroll sin verificar en vivo |
| `Launcher.cs` + `LauncherSurface.cs` | Catálogo, cuadrícula/lista, búsqueda | `launcher/lib.rs` + `app/launcher_window.rs` | PARCIAL | Runtime verificada en vivo: cuadrícula/lista, chips de categoría, buscador web por motor, sección Recientes y Favoritos (tiles, Ver todos, siembra, clic derecho ancla/desancla), apps empaquetadas UWP con icono, pie (perfil, Bloquear, Energía con menú y confirmación), opciones (vista/orden/ocultar y borrar recientes), cabecera con A-Z/Z-A y menú contextual de celda (Abrir/administrador/anclar/ubicación/desinstalar), índice alfabético lateral y cabeceras de grupo (test puro; captura en vivo bloqueada); apertura con un clic en la cuadrícula lista/resultados (sin verificar en vivo) | Sin puerta numérica contra el portable; índice alfabético sin captura en vivo; clic simple sin probar (lanzaría apps) |
| `MenuBar.cs` (barra) | Barra superior: logo, app activa, título, reloj, CC, batería, volumen, Wi-Fi, bandeja; reserva AppBar; auto-hide; pantalla completa | `app/menubar_window.rs` | PARCIAL | Puerta visual de la franja **2,45 %** (relleno y posiciones exactos; residual de bordes AA); BASE agregado vigente 7,67 MiB (Dock+MenuBar+Isla compacta, 3×60 s, ver RUST-MEMORIA.md) | La franja se dibuja sobre bitmap PArgb como `RenderSurface`. Clics: reloj (Win+N), logo (menú del sistema completo/compacto), app activa (Minimizar/Maximizar-Restaurar/Cerrar), CC/Wi-Fi/Vol/Bat (Centro) y Launcher; pendientes bandeja del sistema y cajones de conexiones. `FixUnderMenuBar` replicado. La Isla ya se desplaza bajo la barra (`place_bounds` con alto). Con `BarraMinima=1` el Dock antepone el icono «Menú del sistema» (`ItemKind::SystemMenu`) y abre el mismo menú anclado a la pieza |
| `DockPreview.cs` (DWM) | Registro/actualización de miniaturas | `native/dwm.rs` | MIGRADO | Usado por la vista previa del Dock (puerta vista OK) | — |
| `WindowAnimations.cs` | `AnimationShape`, motor apertura/Genie/cierre | `dock/animations.rs`, `dock/window_anims.rs`, `app/anim_engine.rs` | PARCIAL | Tests puros + demo en vivo (156 fotogramas) | Sin integrar en el flujo real de ventanas (Ola A/B) |
| `Ajustes.cs` + `AjustesControls.cs` | Todas las categorías | `app/settings_window.rs` | PARCIAL | Runtime verificada en vivo: 13 secciones, filas enlazadas a Config con persistencia (magnificación y ReserveSpace medidos en disco), energía con confirmación y backend real; filas de elección de 2–4 opciones como radios verticales (10+26·n)·s con selección por clic y «Tema de la isla» con tres baldosas de vista previa (Claro/Oscuro/Automático, 116·s), scroll por alturas variables; «Windows y energía» con plan, Batería/Corriente, 7 ajustes, Aplicar/Restaurar y 12 enlaces (tests puros/mock) | Captura numérica y escrituras reales de «Windows y energía» no verificadas; aplicación en caliente completa |
| `MenuBar`/`SysToggles.cs` | Wi-Fi, Bluetooth, DND, volumen maestro, SSID, radios, Compartir, brillo WMI | `native/sys.rs` | PARCIAL | En el Centro en runtime: SSID real, radios WinRT, brillo WMI 45 % verificado en vivo, volumen maestro leído (sin tocarlo en pruebas) | Resto de SysToggles y acciones reales de radios según hardware (sin Bluetooth en esta máquina) |
| `Saver.cs` | Gamma, brillo, AppNap, audio | `battery/gamma.rs`, `native/sys.rs` | PARCIAL | Gamma portada; brillo de panel WMI + respaldo gamma en el Centro; PeakMeter/ecualizador en la Isla; trabajadores de volumen/brillo de 50 ms; marcador gamma v2 con restauración; ruta LCD `\\.\LCD`; DDC en todos los físicos del cursor | Sin verificación en vivo de LCD/DDC/gamma ni de AppNap en batería (prohibido tocar hardware en pruebas) |
| `PowerActions.cs` | Lock/Suspender/Apagar/Reiniciar con confirmación | `core/power.rs` + `native` + `app/power_ui.rs` | PARCIAL | Backend falso en tests (una llamada/cancelar/doble/fallo); UI de menú con confirmación Sí/No (No por defecto), antirrebote 1,5 s y aviso de fallo | Acciones reales nunca en pruebas; ruta real sin verificar en vivo |
| `SystemActions.cs` | PressKeys/ShellExecute | `native` + `app/menubar_window.rs` | PARCIAL | Nativos listos; acciones del menú del sistema y de la app conectadas en MenuBar | Bandeja (`ShowTray`) conectada al Dock via `take_tray_anchor` (sin verificar en vivo) |
| `WindowsPreferences.cs` | Tabla WindowsTuning, motor de lectura/cambio con respaldo atómico/rollback y backend nativo; UI «Windows y energía» | `installer/windows_tuning.rs`, `app/settings_windows.rs`, `app/windows_tuning_backend.rs`, `native/sys.rs`, `native/registry.rs` | MIGRADO (escrituras reales NO VERIFICADAS) | Tests con backend falso: tabla/`Valid`/backup, lectura, disponibilidad, cambio+confirmación, rollback, restauración, límites, UI hit-test/aplicar/restaurar/enlaces | Nunca se escribe el registro ni el plan real en pruebas; captura visual de la sección pendiente |
| `LegacySettings.cs` | Reglas de restauración | `installer/legacy_rules.rs` | PARCIAL | Tests de reglas | Restore real solo seco |
| `InstallerBackups.cs` | Parseo `.reg` legacy | `installer/lib.rs` | PARCIAL | Parser mínimo | JSON de setup pendiente |
| `Setup.cs` + `AdminRestart.cs` | Instalar/desinstalar, elevación, auto-inicio `.lnk` | `installer/setup_plan.rs` + `app/main.rs` | PARCIAL (solo seco) | `--install`/`--uninstall` en seco verificados (guarda con --datos exit 1; planes exit 0 sin escribir nada); AdminRestart: argumentos/validación/textos y `--admin` con espera al padre (tests puros; tokens leídos sin elevar) | Ejecutables reales pendientes (instalador/desinstalador sin ejecutar en pruebas); elevación real NO VERIFICADA |
| `ShellIconRecovery.cs` | Recuperación de iconos elevada (respaldo CLIXML, solicitud pid+digest, flujo `--restore-shell-icons`) | `installer/shell_icon_recovery.rs`, `app/main.rs`, `app/settings_window.rs`, `native/registry.rs` | MIGRADO (elevación real NO VERIFICADA) | Tests puros: parseo CLIXML (valores/ausentes/rechazos), TrustedIcon, decode `_xHHHH_`, solicitud (pid/digest/edad) y NeedsRecovery | Sin ejecutar el flujo elevado ni escribir HKLM en pruebas; parser XML subconjunto CLIXML estricto (sin DTD) |
| `ShellMenu.cs` | Menú contextual real del shell + menú de escritorio (`DesktopMenuAt`) con gancho de ratón | `native/shell_menu.rs`, `app/desktop_menu.rs`, `native/win32.rs` (`MouseHook`) | MIGRADO (clic real NO VERIFICADO) | Tests de limpieza de texto y de estructura del menú (filas/submenús/comandos); invocación por ID como el juez | Submenús en dos pasos (sin vuelo lateral); el gancho solo se instala con `DesktopMenu=1` y solo come el clic con iconos ocultos; clic derecho real en el escritorio sin verificar en vivo |
| `WinWatch.cs` | Hook de ventana 0x03–0x17 + 0x8000–0x8003 | `native/win32` | MIGRADO | Hilo propio con bucle bloqueante probado | — |
| `app.config` / manifiesto / `dock.ico` / fuentes | PerMonitorV2 asInvoker, x64 | `build-rust.ps1` (windres) | PARCIAL | Recursos incrustados si hay windres | MSVC NO VERIFICADO (sin link.exe en esta máquina) |

## Validación v9

El Dock mantiene la forma y los perfiles de cristal, pero entrega al
compositor la columna de fondo con alfa premultiplicado (`347b773`).
La comparación con el ARGB directo reprodujo y eliminó el borde casi
blanco en un DIB aislado; la comparación física con el escritorio
queda **NO VERIFICADA**. Véase la
[matriz de pruebas](RUST-PRUEBAS-FINAL.md).

## Cierre de huecos (17/12/2026)

Estados: **HECHO** = implementado y con prueba automática o de arnés;
**FALTA** = implementación pendiente; **ESCRITORIO/HARDWARE** = no se puede
cerrar sin la sesión real, un dispositivo o una acción que las reglas prohíben
en pruebas. La lista de configuración se contrastó campo a campo con
`macdock-core/src/config.rs`.

| Elemento | Referencia C# | Estado | Evidencia o bloqueo |
|---|---|---|---|
| Tecla Windows sola / combinaciones / DND / pantalla completa | `Dock.cs:828-1100` | HECHO | `WinTapGate`, pruebas de toque/atajo y arnés `WIN_TAP`; teclas físicas reales: ESCRITORIO |
| Atajo Spotlight y atajo del Lanzador | `Dock.cs:849-859, 4591-4607` | HECHO | `sync_hotkey`, mensajes `WM_HOTKEY`; teclas globales reales: ESCRITORIO |
| Quick Look del Explorador | `Dock.cs:1035-1097` | HECHO | Gancho, consulta COM fuera de UI y prueba de clasificación; Explorador real: ESCRITORIO |
| Ciudad del clima | `Dock.cs:2547-2551` | HECHO | Fila de texto, arnés `SETTINGS_TEXT` (Madrid guardado) |
| Editor de Isla | `Dock.cs:2415-2540` | HECHO | Filas de tamaño, ojos, reposo, modo, ancho, posición, animaciones, prioridad, brillo, cristal, arrastre, auto-contraer, hover, aviso, separación, desplazamiento y escala; paridad visual: ESCRITORIO |
| Alias y ocultación de periféricos | `MenuBar.cs:1512`, `Dock.cs:305-316` | HECHO | Filas `BatteryHubDevice` y `battery_hidden`; arnés `SETTINGS_TEXT`; descubrir un dispositivo nuevo: HARDWARE |
| Observador de Descargas | `Dock.cs:1100-1134` | HECHO | Sondeo 1 s, insignia y rebote; arnés `DOWNLOADS` en carpeta temporal |
| Anclados nuevos de la barra de tareas | `Dock.cs:1180-1206` | HECHO | Sondeo 2 s y copia al Dock; prueba de filtro `.lnk`; anclado real de Windows: ESCRITORIO |
| Efecto OLE al arrastrar sobre el Dock | `Dock.cs:1208-1283` | HECHO | `IDropTarget` mínimo con CF_HDROP; prueba con `IDataObject` real; arrastre externo real: ESCRITORIO |
| Categorías, anclados UWP y búsqueda web del Lanzador | `Launcher.cs` | HECHO | Rutas existentes y pruebas del Lanzador; captura/puerta numérica: ESCRITORIO |
| Menú de periféricos, Ajustes y Lanzador del Dock | `Dock.cs` | HECHO | Menús conectados; clic visual real: ESCRITORIO |
| Auto-hide, esquinas y barra superior | `Dock.cs`, `MenuBar.cs` | HECHO | Código y pruebas de layout; comportamiento con apps reales: ESCRITORIO |
| Barra de tareas y bandeja | `Dock.cs`, `Taskbar` | HECHO | `HideTaskbar`/`ShowTray`, WinEvent y `TaskbarCreated`; barra real: ESCRITORIO |
| Pila, vista previa, miniaturas y +N | `Stack.cs`, `DockPreview.cs` | HECHO | Pila y preview integradas; +N/ventanas reales: ESCRITORIO |
| Log, trim y deduplicación | `Dock.cs` | HECHO | Pruebas de rotación/dedup; GC/recorte de Working Set no se hace (límite deliberado) |
| Audio de Saver, `IContextMenu3` extra y `SHCreateStreamOnFileEx` | `Saver.cs`, `Native.cs` | FALTA | No son hardware, pero son rutas COM/audio sin consumidor; se dejan fuera de esta entrega para no abrir una regresión de audio |
| Tokens, menús y sombras de `Ui.cs` | `Ui.cs` | HECHO | Tokens y menús usados; igualdad visual: ESCRITORIO |
| BatteryHub/PnP y popup | `BatteryHub.cs`, `PeripheralBattery.cs` | HECHO | Escaneo, anillos, popup y propagación; periféricos reales: HARDWARE |
| MediaMonitor/GSMTC | `MediaMonitor.cs` | ESCRITORIO/HARDWARE | Requiere una pista real; no se inicia reproducción en pruebas |
| Isla: carátulas, transiciones y microinteracciones | `Island.cs` | ESCRITORIO | Modelo/ventana y pruebas; igualdad visual y movimiento real: ESCRITORIO |
| Centro de Control/Cápsulas | `ControlCenterCapsules.cs` | HECHO | Ventana, estilos, cristal y mezclador; puerta numérica: ESCRITORIO |
| Cajón de dispositivos | `DeviceDrawer.cs` | HECHO | Cajón integrado y abierto desde el Centro; hardware real: ESCRITORIO |
| Finder y FileOps | `Finder.cs`, `FileOps.cs` | HECHO | Ventana, navegación, operaciones y arnés; puerta numérica: ESCRITORIO |
| Spotlight | `Spotlight.cs` | HECHO | Ventana, calc, apps, recientes y Quick Look; índice OLE DB del juez no portado (índice propio del HOME) |
| Quick Look: abrir con app y scroll real | `QuickLook.cs` | ESCRITORIO | No se lanzan apps en pruebas |
| Lanzador: clic simple y captura | `Launcher.cs` | ESCRITORIO | El clic abriría apps; índice y puerta visual pendientes |
| Animaciones de ventanas | `WindowAnimations.cs` | ESCRITORIO | Motor probado; integración con apps reales no verificada |
| Ajustes y Windows y energía | `Ajustes.cs`, `WindowsPreferences.cs` | ESCRITORIO | UI y backend falso probados; escrituras reales de registro/plan no se ejecutan |
| SysToggles/radios/Bluetooth/volumen real | `SysToggles.cs`, `Saver.cs` | HARDWARE | Sin Bluetooth/audio real en pruebas; volumen solo lectura |
| Energía real | `PowerActions.cs` | HARDWARE | Backend falso; no se bloquea/suspende/apaga el equipo |
| Instalador, desinstalador, elevación y auto-inicio | `Setup.cs`, `AdminRestart.cs` | ESCRITORIO | Solo planes en seco; no se ejecutan instaladores ni UAC |
| Recuperación de iconos de Explorer | `ShellIconRecovery.cs`, `ShellIconRecovery` | ESCRITORIO | Flujo elevado no ejecutado |
| Menú contextual real del shell/escritorio | `ShellMenu.cs` | ESCRITORIO | Estructura probada; clic derecho real no ejecutado |
| Watcher de ventanas | `WinWatch.cs` | HECHO | Hilo propio; eventos reales: ESCRITORIO |
| Manifiesto/icono/x64 | `app.config`, `dock.ico` | HECHO | Incrustado con windres; MSVC no probado (no hay `link.exe`) |
| `Config.Widgets`, `WidgetClock`, `BatteryNames` | `Dock.cs` | HECHO | Widgets, reloj y alias/ocultación tienen consumidor y editor; `AnimApertura` es migración legacy |
| Widgets de escritorio (reloj, calendario, batería) | Especificación de la tarea (sin juez C# de widgets) | HECHO (código y pruebas; fidelidad visual PENDIENTE) | Hover del calendario y batería con estados explícitos y línea del equipo (`docs/RUST-WIDGETS.md`); 292 pruebas; 66 renders fuera de pantalla; 60 ciclos con `fallos=0`. Sin referencia visual: capturas necesarias en `docs/RUST-WIDGETS.md` |
| Explorador desde el Dock | `Dock.cs` (`Explorer`) | HECHO (código y pruebas; escritorio NO VERIFICADO) | `fce81ad`: `.lnk`/AUMID, `shell:AppsFolder`, backend falso, foco `AttachThreadInput`/`SwitchToThisWindow` y arnés `MACDOCK_TEST_DOCK_EXPLORER_ACTIONS` |
| Barra de tareas (`HideTaskbar`, bandeja) | `Dock.cs` (`Taskbar`) | HECHO (código y pruebas; real NO VERIFICADO) | `e5f2af5`: `TaskbarBackend` real/falso, 10 pruebas de política y eventos (`TaskbarCreated`, primer plano, pantalla, pantalla completa, marcador y restauración) |
| Resto de claves INI | `Dock.cs` | HECHO | `AutoTheme`, `AutoRefresh`, `VolumeHud*`, `Lanzador*`, `Isla*`, `Perifericos*`, `SpotlightHistory`, `QuickLookExplorer` y `MenuBar*` llegan a ejecución; las que dependen de hardware quedan arriba |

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
## Ronda v16

- Dock: se añadieron el acceso al desbordamiento y el selector de distribución de teclado. El proveedor simulado pasó. Desbordamiento y cambio de distribución de Windows: **NO VERIFICADOS**.
- Lanzador: se muestran nombres localizados del Shell conservando la búsqueda por nombre de archivo. La caché de catálogo e iconos funciona, pero los 120–181 ms de creación en caliente no cumplen los 100 ms solicitados.
- Centro: Cápsulas agrupa Wi-Fi, medios, acciones y sesiones de Aplicaciones; el Centro clásico comparte los controles verticales de brillo y sonido. Hay accesos a Ajustes en ambos estilos y en el Lanzador. La entrega de foco de esos accesos en escritorio queda **NO VERIFICADA**.
- Movimiento: tiempos compartidos para Centro, Lanzador, volumen, botón propio de bandeja, Finder y Spotlight. La reapertura reversible de la misma instancia está conectada en el volumen por aplicación y en el realce del botón de bandeja. El banco fuera de pantalla no acredita suavidad de DWM ni cada ventana.
