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
| `ControlCenterCapsules.cs` | `control-center` | Parcial | Validación de piezas/cristal sí; ventana **pendiente** |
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

  Progreso desde la primera corrida: reposo 27,423 % → 0,320 %; lupa
  37,802 % → 0,868 %. Capturas, mapa de calor y lado a lado en
  `docs\img\rust-vs-original\`. Causas corregidas (ver DECISIONES): bitmaps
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
- Entrega: `build-rust.ps1` — `dist\MacDock.exe` SHA-256
  `3BBE529A599BA88C673DE9B25A74BA93509B62E6C3D5CA245BD3C86F3212B6CB`;
  `Releases\MacDock-Portable.zip` SHA-256
  `4622EC4F4FA13E8B5988D057D070AD72AB6DC2D9B91B0C61DBC0359270B4D30E`.

## NO VERIFICADO / límites conocidos

- Paridad visual completa del resto de ventanas (Isla, Finder, Launcher,
  Centro, Spotlight, QuickLook, Ajustes): solo el Dock (reposo/lupa) tiene
  puerta visual superada.
- Reposo de la app completa con el bucle principal conectado (hoy `main`
  sin bandera sale con código 3) y bench de fotogramas en release contra
  el original: NO VERIFICADO (medido solo el arnés con la ventana del Dock).
- Ola 3-5 completas: faltan las ventanas de Launcher/Finder/MenuBar/Centro/
  Ajustes y el motor de animaciones; la lógica pura y los nativos están.
- `windows` crate en MSVC (aquí GNU), Windows 10, multimonitor real,
  instalador ejecutable (solo planes en seco), firma digital.
- Diferencias menores anotadas: WinHTTP sin proxy del sistema
  (`NO_PROXY`); `Home`/`End` del popup con lista vacía replican el original
  incluyendo el quirk de `PageDown`; `enable_token_privilege` no devuelve
  el matiz ERROR_NOT_ALL_ASSIGNED (1300) del original.
