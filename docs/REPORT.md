# REPORT — Migración C# → Rust (MacDock)

Método de comparación: `rust-anything analyze` (plan en
`docs/RUST-ANYTHING-PLAN.md`: 0 unidades bridgeables — las clases son
`internal`/UI de WinForms, `bridge` no tiene export público que llevarse)
+ caracterización con tests Rust que codifican los valores del original
leídos de `src/*.cs` y cruzados con las aserciones de `tools/DryRun.cs`.
El lane `record/diff/gate` de rust-anything queda **NO VERIFICADO** (no
compilamos el original C#: Defender ha marcado builds de MacDock antes;
ver CLAUDE.md). `cargo test`: **44 tests, 0 fallos**; `clippy -D warnings`
limpio; `cargo build --release` OK (GNU; MSVC **NO VERIFICADO**, sin
`link.exe` en esta máquina).

## Por módulo

| Módulo C# | Crate Rust | Estado | Evidencia |
|---|---|---|---|
| `Config`, `WinTapState`, `Program.UseDataDir` | `macdock-core` | **Migrado** | 18 tests: defaults, clamps, alias `AnimCerrarScale`, migración `AnimApertura`, `BatteryHubDevice`, round-trip `config.ini` byte a byte, casos DryRun L5/entradas |
| `DisplayGeometry.cs` + `Ui.FitToArea` + `HotCorners.PhysicalCorner` | `macdock-core::geometry` | **Migrado** | Casos exactos de DryRun (580,240 / 1140×840 / DPI 125 %) |
| `Ui.cs` (tokens) | `macdock-core::tokens` | **Migrado** (solo literales) | Test de ARGB exactos y de franja de cristal |
| `Calc.cs` | `macdock-core::calc` | **Migrado** | Aritmética, `%`, `^`, conversiones y rechazos; redondeo ties-to-even como `Math.Round` |
| `BatteryHub.cs` | `macdock-battery` | **Migrado** (scan puro) | Dedup sin caso, preferencia por % presente, plazo 2 s entre lecturas |
| `PeripheralBattery.cs` (lógica) | `macdock-battery` | **Migrado** (sin pintado) | `StatusText`/`Bucket`/`GlyphFor`/paleta/contraste con textos exactos |
| `PnpBatteryProvider.cs` | `macdock-battery::pnp` + `macdock-native` (cfgmgr32) | **Migrado** | `--battery-probe` ejecuta la lectura PnP real (exit 0; en esta máquina: «ningún periférico con lectura») |
| `DeviceDrawer.cs` (`DisplayName`) | `macdock-battery` | **Migrado** | Casos Realtek/audio |
| `MediaMonitor.cs` (lógica) | `macdock-media` | **Migrado** parcial | `SamePausedTrack` sí; timers/hilo UI **pendientes** |
| `Lyrics.cs` (Parse + caché) | `macdock-media::lyrics` | **Migrado** parcial | Parser LRC (offset, palabras, orden estable) + caché 32×128 KiB con SHA-256; la descarga HTTPS **pendiente** (sin TLS en std) |
| `IslandWeather.cs` (caché) | `macdock-media::weather` | **Migrado** parcial | Formato `clima.txt`, frescura 30 min, validación y URLs Open-Meteo; la descarga **pendiente** |
| `InstallerBackups.cs` + parte pura de `LegacySettings.cs` | `macdock-installer` | **Migrado en seco** | Parser `.reg` UTF-16 (dword/hex de StuckRects3), plan desde `setup-settings-backup.json` o `respaldo/`, archivado `.restaurado`; **nunca** escribe registro |
| `Native.cs` (subconjunto) | `macdock-native` | **Migrado** parcial | DPI, FindWindow/PostMessage, monitores+DPI, capa GDI/DIBSection, mutex singleton, marcadores atómicos, Descargas; iconos COM/AUMID **pendientes** |
| `RenderSurface.cs` | `macdock-render` + native | **Migrado** (lógica) | Premultiplicado, source-over, `TileColumn`, anillo de fotogramas p50/p95/max; el pintado GDI+ de las ventanas **pendiente** |
| `ControlCenterCapsules.cs` (validación) | `macdock-control-center` | **Migrado** (reglas) | `ValidatePieceOrder/Sizes`, `ClampGlass`, factor de desenfoque |
| `Island.cs` (`BoundOffset`) | `macdock-island` | **Migrado** (regla) | Clamp ±16384 |
| `Launcher.cs` (`LayoutBounds`) | `macdock-launcher` | **Migrado** (regla) | Caso DryRun L2 al 100/125/150 % |
| `Spotlight.cs` (vía Calc) | `macdock-spotlight` | **Migrado** parcial | `Calc.Try` primero, como el original |
| Resto de GUI: DockForm, DockPreview, Stack, WindowAnimations, Ajustes(+Controls), Finder, Launcher (ventana), MenuBar, Island (ventana), Centro (ventana), Spotlight (ventana), QuickLook, Saver, SysToggles, WindowsPreferences (UI), Setup/AdminRestart (ejecución), PowerActions (ejecución) | crates `dock`, `menubar`, `finder`, `quicklook`, `island`, `control-center`, `launcher` | **PENDIENTE** | Constan en `PENDING_REASON` de cada crate y en RUST-INVENTARIO.md; el binario sale con aviso y código 3 al arrancar sin opción |

## Números medidos

- `cargo build --release` (GNU): OK. `dist\MacDock.exe` **673.280 B**
  (C# original: 1.066.496 B). SHA-256 en la salida de `build-rust.ps1`
  y en el `LEEME.txt` portable. Imports: solo DLL del sistema
  (KERNEL32/USER32/SHELL32/CFGMGR32/NTDLL/msvcrt/…), sin runtime extra.
- Manifiesto PerMonitorV2 y `dock.ico` **incrustados** como recursos
  (`.rsrc` presente, `PerMonitorV2` verificable en el binario) e
  Inter embebida con `#[used]`.
- Tests: 44 en verde (core 18, battery 6, installer 5, media 8,
  render 3, geometry incluidos en core, launcher 1, spotlight 1,
  island 1, control-center 1).
- `--datos` inválido (relativo o carpeta real) → exit 2, como el original.
- **NO VERIFICADO**: reposo 3×60 s y CPU con `tools/medir.ps1` (la GUI
  no arranca todavía: igualar ~36 MiB / 0,000 % queda pendiente de la
  Fase 3), paridad visual por píxel, instalador/desinstalador reales
  (solo en seco por diseño), build MSVC, Windows 10, multimonitor
  real (solo geometría simulada de DryRun), `Start-MpScan` del exe.

## Diferencias justificadas

- `windows` crate no usado: bindings propios en `macdock-native`
  (decisión 3 de RUST-DECISIONES.md).
- HTTPS sin implementar (traits `LyricsFetcher`/`WeatherFetcher`):
  std no trae TLS y no se añade dependencia sin MSVC.
- `PnpBatteryProvider` materializa la lista en vez de `yield`: el
  plazo de 2 s se comprueba entre proveedores.
- `Cfg` de isla: el umbral de batería se limita a 5..50 como en el
  código (la doc antigua decía 75).
