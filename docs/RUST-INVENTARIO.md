# RUST-INVENTARIO — Fase 0 (12/12/2026)

Origen: `mac-os-main/` (descomprimido de `mac-os-main.zip`) copiado verbatim a
`mac-os-rust/` (sin `.git`, `dist/`, `Releases/`, `build/`). El C# queda intacto en
`src/*.cs` como juez de paridad. Nada de `src/*.cs` se modifica en esta migración.

- Espacio libre inicial (Get-PSDrive C): **12.716.720.128 B (~11,84 GiB)** al empezar;
  11.990.704.128 B tras copiar el árbol y el intento de `cargo install rust-anything` (MSVC).
- Toolchain: `rustc/cargo 1.100.0`; targets instalados `x86_64-pc-windows-gnu` y
  `x86_64-pc-windows-msvc`; **no hay `link.exe` (MSVC)** → se usa el toolchain GNU
  (`+stable-x86_64-pc-windows-gnu`, gcc de WinLibs presente). Ver RUST-DECISIONES.md.
- Fuentes: 41 archivos `.cs`, **30.502 líneas** aprox., + `fonts/Inter-{Regular,Medium,SemiBold}.ttf`
  (66.912 / 66.992 / 67.144 B), `dock.ico`, `MacDock.manifest`, `app.config`.
- Reposo original a igualar (tools/medir.ps1, docs/RENDIMIENTO.md): Dock solo 33,77 MiB /
  0,000 % CPU; con Isla ~35,95–36,44 MiB; tras Centro+Lanzador ~41,67 MiB.

## Mapa archivo C# → crate Rust

Orden de port (abajo → arriba): core → battery/media puros → installer backups →
native/render → ventanas (dock/island/menubar/…) → app/instalador. Cada módulo:
`record` del original → port → `diff` a cero o diferencia justificada en REPORT.md.

| Archivo C# | Líneas | Crate destino | Estado |
|---|---:|---|---|
| `DisplayGeometry.cs` | 61 | `core` | Portado (puro, tests) |
| `Dock.cs` (parcial: `Program`, `Config`, `WinTapState`) | 5804 | `core` + `app` | Config/WinTap/--datos portados; ventana del Dock con puerta visual OK (reposo 0,320 %, lupa 0,868 %); resto del formulario **pendiente** |
| `Calc.cs` | 264 | `core` (o spotlight) | Portado (parser + unidades) |
| `BatteryHub.cs` | 132 | `battery` | Portado (modelo + scan dedup/timeout) |
| `PnpBatteryProvider.cs` | 142 | `battery`+`native` | `Kind()` portado; lectura PnP (cfgmgr32) **PENDIENTE** en native |
| `PeripheralBattery.cs` (lógica) | 660 | `battery` | Entry/State/Ring colores portados; pintado **PENDIENTE** |
| `MediaMonitor.cs` | 140 | `media` | `SamePausedTrack` + Track portados; timer/UI **PENDIENTE** |
| `Lyrics.cs` (Parse) | 183 | `media` | Parse LRC portado; red/caché **PENDIENTE** (sin TLS en std) |
| `IslandWeather.cs` (caché) | 140 | `media` | Caché `clima.txt` portada; red **PENDIENTE** |
| `InstallerBackups.cs` | 155 | `installer` | Parser `.reg` legacy portado; JSON setup **PENDIENTE** (parser mínimo) |
| `LegacySettings.cs` (puro) | 520 | `installer`/`core` | Rules/Shape/Text/Number **PENDIENTE** parcial; restore registro **NO** en seco |
| `Native.cs` | 487 | `native` | Subconjunto (DPI, FindWindow, PostMessage, monitors, layered+DIB) portado; COM iconos/AUMID **PENDIENTE** |
| `RenderSurface.cs` | 189 | `render` | Buffer premultiplicado + TileColumn lógica portada; GDI present vía native |
| `Ui.cs` (tokens, FitToArea) | 386 | `core`/`render` | Tokens ARGB + FitToArea portados; resto GUI **PENDIENTE** |
| `ControlCenterCapsules.cs` (validación piezas) | 999 | `control-center` (core) | ValidatePieceOrder/Sizes, ClampGlass portados; GUI **PENDIENTE** |
| `Island.cs` (`BoundOffset`) | 2562 | `island`/`core` | BoundOffset portado; GUI **PENDIENTE** |
| `DockPreview.cs` | 254 | `dock` | **PENDIENTE** (DWM thumbnails en native) |
| `Stack.cs` | 701 | `dock` | **PENDIENTE** |
| `ShellIconRecovery.cs` | 270 | `installer`/`native` | **PENDIENTE** (solo seco; nunca real) |
| `Ajustes.cs` + `AjustesControls.cs` | 2881 | `app` (ajustes) | **PENDIENTE** (GUI) |
| `Finder.cs` | 2056 | `finder` | **PENDIENTE** |
| `Spotlight.cs` | 699 | `spotlight` | **PENDIENTE** (usa Calc portado) |
| `QuickLook.cs` | 285 | `quicklook` | **PENDIENTE** (preview handlers COM) |
| `Launcher.cs` + `LauncherSurface.cs` | 2236 | `launcher` | **PENDIENTE** |
| `MenuBar.cs` (+ Centro) | 2261 | `menubar`/`control-center` | **PENDIENTE** |
| `Island.cs` (GUI) | 2562 | `island` | **PENDIENTE** |
| `WindowAnimations.cs` | 1616 | `dock` (anim) | **PENDIENTE** |
| `Saver.cs` (AppNap, brillo, stats) | 1512 | `core`/`native` | **PENDIENTE** |
| `SysToggles.cs` (Wi-Fi/BT) | 636 | `native` | **PENDIENTE** |
| `WindowsPreferences.cs` | 575 | `installer`/`core` | **PENDIENTE** (solo seco) |
| `Setup.cs` + `AdminRestart.cs` | 581 | `installer` | **PENDIENTE** (solo seco, DryRun) |
| `PowerActions.cs` | 254 | `native` | **PENDIENTE** (nunca ejecutar acciones reales en pruebas) |
| `FileOps.cs` | 166 | `finder`/`native` | **PENDIENTE** |
| `ShellMenu.cs` | 127 | `native` | **PENDIENTE** |
| `SystemActions.cs` | 30 | `native` | **PENDIENTE** |
| `WinWatch.cs` | 69 | `native` | **PENDIENTE** |
| `DeviceDrawer.cs` | 469 | `control-center` | **PENDIENTE** (DisplayName/glyph en battery) |
| `ControlCenterCapsules.cs` (GUI) | 999 | `control-center` | **PENDIENTE** |
| `app.config`, `MacDock.manifest`, `dock.ico`, fuentes | — | `app` (build) | Copiar en build-rust.ps1; manifiesto PerMonitorV2/asInvoker |

## APIs Win32/COM usadas (resumen por DLL)

- user32: ventanas, hooks (WH_KEYBOARD_LL), SendInput, RegisterHotKey, layered
  (`UpdateLayeredWindow`), DPI (`SetProcessDpiAwarenessContext`), timers, cursor,
  `SystemParametersInfo`, monitors (`EnumDisplayMonitors/GetMonitorInfo/GetDpiForMonitor`).
- gdi32/msimg32: `CreateDIBSection/CreateCompatibleDC/SelectObject`, gamma ramps, `AlphaBlend`.
- dwmapi: `DwmSetWindowAttribute/DwmExtendFrameIntoClientArea`, thumbnails de vista previa.
- shell32/ole32/shlwapi: `SHGetKnownFolderPath`, `SHAppBarMessage`, iconos
  (`IShellItemImageFactory`), `IShellLinkW` (.lnk), recycle bin, `SHFileOperation`,
  `AssocQueryString`, property stores (AUMID), menús contextuales (`IContextMenu2`).
- cfgmgr32: PnP Bluetooth (`CM_Get_Device_ID_List*`, `CM_Get_DevNode_Property*`).
- powrprof/dxva2/wlanapi/bthprops/ntdll: energía, brillo DDC/CI, Wi-Fi, Bluetooth, WNF.
- kernel32/advapi32/wtsapi32/shcore: procesos, tokens/elevación, sesión, DPI por monitor.

## Dependencias (grafo)

`app → {dock,island,menubar,launcher,finder,spotlight,quicklook,control-center} → render → native`;
`{dock,…,finder} → core`; `battery/media/installer → core (+native solo en bordes)`;
`core` no depende de nadie; `native` solo std + extern "system" propios.

## rust-anything

Instalado con `cargo install rust-anything` (v6.1.0). Primer intento con MSVC falló:
`linker link.exe not found`. Reintento con toolchain GNU en curso; si no termina,
se registra como NO VERIFICADO y se sigue con `cargo test`/diff manual documentado.

## Actualización Ola 1-7 (continuación)

- **Ola 1a native**: familias completas en `macdock-native` (win32, sys,
  fileops, shell_com, shell_menu, dwm, capture, winhttp, gdiplus) con el
  crate `windows` 0.62 para COM/DWM/Consola (features en su Cargo.toml).
- **Ola 1b render**: canvas GDI+ (`macdock-render::canvas`) con Inter desde
  memoria y `Ui.RoundPath`; token GDI+ único de proceso.
- **Ola 1c red**: WinHTTP real para letras y clima, verificado en vivo.
- **Ola 2**: ventanas de prueba Spotlight/QuickLook/idle y 60 ciclos en el
  binario (`MACDOCK_TEST_*`), `PowerActions` puro, `AnimationShape`,
  `FileOps` completo (salvo portapapeles OLE), menú shell nativo.
- **Ola 3-5 (parcial)**: gamma de Saver, popup BH1, tabla WindowsTuning +
  backup TSV, reglas LegacySettings, layout del Dock. Ventanas de
  Launcher/Finder/MenuBar/Centro/Ajustes: **siguen pendientes**.
- **Ola 6**: planes de instalación/desinstalación en seco (`setup_plan`);
  ejecución real **no** (decisión de seguridad del encargo).
- **Ola 7**: 60 ciclos sin fuga, idle bloqueante medido con
  `tools/medir.ps1` (1,34 MiB / 0,000 % del arnés, no del Dock),
  entrega con `build-rust.ps1`. Ver detalle en REPORT.md.
