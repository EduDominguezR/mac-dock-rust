# RUST-DECISIONES

Registro de decisiones autónomas (sin confirmaciones) y de limpiezas de disco.

## Ola 1 (continuación, decisiones del encargo)

1. **HTTPS por WinHTTP** en `macdock-native` (TLS del sistema, cero
   dependencias nuevas): `winhttp.rs` propio (10 funciones, trivial).
   `Lyrics`/`IslandWeather` completan red+caché sobre ese cliente con
   los mismos plazos (3,5 s) y topes (512 KiB / 32 KiB) del original.
2. **Render GDI+ plano** (`gdiplus.dll`) desde `macdock-native` con
   envoltorios seguros en `macdock-render`, para igualar píxel a píxel.
   Direct2D/tiny-skia solo si el diff de píxeles no empeora (de momento no).
3. **Crate `windows` 0.62 adoptado** en `macdock-native` (compila y corre
   en GNU; sonda previa en %TEMP%). Features mínimas justificadas:
   `Win32_Foundation`, `Win32_System_Com`, `Win32_System_Console`,
   `Win32_System_PropertiesSystem`, `Win32_UI_Shell`,
   `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Dwm`,
   `Win32_Graphics_Gdi`. Se usa para COM de Shell (iconos, .lnk, AUMID,
   menú contextual), DWM y consola. Bindings propios donde son triviales
   (cfgmgr32, powrprof, wlanapi, hooks, WinHTTP) o el crate no llega.
4. **Subsistema `windows`** en el exe final: `--help/--version/--battery-probe`
   hacen `AttachConsole(ATTACH_PARENT_PROCESS)` y escriben a esa consola
   (`macdock-native::console_println`, CreateFileW CONOUT$).
5. **Toolchain**: MSVC primero; sin `link.exe` se usa GNU
   (`+stable-x86_64-pc-windows-gnu`). En esta máquina: **GNU**.

## Decisiones

1. **Raíz del trabajo**: `mac-os-rust/` replica la estructura original
   (`src/*.cs` verbatim como referencia, `docs/`, `tools/`, `LICENSE`, `build.ps1`)
   y añade `rust/` (workspace), `build-rust.ps1`, `dist/` y `Releases/`.
   No se borra ni modifica ningún `.cs` hasta paridad total (no alcanzada: ver REPORT).
2. **Toolchain GNU, no MSVC**: no existe `link.exe` en esta máquina (sin Visual
   Studio/Build Tools); sí `x86_64-pc-windows-gnu` + gcc WinLibs. Todos los
   comandos cargo usan `+stable-x86_64-pc-windows-gnu`. `build-rust.ps1` lo
   detecta y cae a MSVC si apareciera el linker. Riesgo: binario enlazado con
   MinGW (libgcc/libstdc++ si los hubiera; código Rust puro+extern "system"
   no las necesita en runtime salvo `-static` — verificar con el `.exe` final).
3. **`windows` crate NO usado (desviación justificada)**: descargarlo+compilarlo
   con 12 GiB libres es la opción arriesgada; se usan bindings `extern "system"`
   propios y mínimos en el crate `native` (único con `unsafe`). Si se instala
   MSVC, migrar esos bindings al crate `windows` sin cambiar las API seguras.
4. **Render = superficie de software premultiplicada + GDI**, igual que
   `RenderSurface.cs` (directa con `CreateDIBSection`+`UpdateLayeredWindow`),
   en vez de Direct2D/tiny-skia: iguala píxel a píxel la ruta original y no añade
   dependencias. El rasterizado de texto (GDI+ en C#) queda PENDIENTE; no se
   inventa un rasterizador nuevo sin comparar.
5. **Sin dependencias externas** (solo std) en esta primera pasada: config,
   calc, geometría, letras, caché de clima, baterías y backups .reg son
   lógica pura portable. HTTPS (Lyrics/IslandWeather) no existe en std:
   queda tras un trait `Fetcher`; caché y parsers sí portados.
6. **Config en disco idéntica**: mismo `config.ini` (clave=valor, CRLF al
   guardar, orden y redondeos de `Config.Save()`), misma lectura tolerante
   (clamp, alias `AnimCerrarScale`, migración `AnimApertura→AnimVentanas`,
   `BatteryHubDevice=id|nombre` con escape URL). Sin migración de datos.
7. **Instalador/registro**: solo lectura/parser en seco. Nunca escribir en
   `HKCU\...\Run`, `Uninstall`, Inicio real ni `%LOCALAPPDATA%\MacDock` en
   pruebas; `--datos` rechaza rutas relativas y la carpeta real (exit 2).
8. **Binario único** `macdock.exe` en `rust/macdock-app`; sin runtime externo
   (salvo lo que exija el enlace GNU, ver decisión 2). Fuentes Inter y
   `dock.ico`/manifiesto se incrustan/copian en `build-rust.ps1`.
9. **Alcance honesto**: mareas GUI (DockForm, Ajustes, Finder, Launcher,
   MenuBar, Island, Centro, Spotlight, QuickLook, animaciones, Saver) NO
   están portadas en esta pasada; constan como PENDIENTE en el inventario y
   en REPORT.md con la causa. Lo portado pasa `cargo test` contra valores del
   original (ver REPORT.md por módulo).

## rust-anything (herramienta)

- Instalado `rust-anything v6.1.0` con el toolchain GNU
  (`cargo +stable-x86_64-pc-windows-gnu install rust-anything`, 7m31s);
  el intento MSVC falló sin `link.exe`. `rust-anything setup` ejecutado
  (MCP/skill registrados en los agentes; con respaldo de sus configs).
- `rust-anything analyze .` → `docs/RUST-ANYTHING-PLAN.md`: 41 ficheros,
  0 unidades con exports bridgeables (clases `internal`/UI), por lo que
  el lane `bridge/record/diff/gate` no se pudo aplicar a los módulos;
  la comparación se hizo con tests Rust + aserciones de `tools/DryRun.cs`
  (ver REPORT.md). Queda **NO VERIFICADO**.
- `rust-anything rules --add` (en `rust/RULES.md`): (1) `ValidatePieceSizes`
  acepta 0/1 en 0-7 y solo exige '1' en 8-9; (2) `Math.Round` de C# es
  ties-to-even: usar `round_ties_even`.
- `rust-anything doctor`: todo lo requerido OK (solo opcionales ausentes).

## Limpiezas de almacenamiento

- Fase 0: borrados `inventory.py`/`inventory.txt` (48.566 B) tras el inventario.
- Al cerrar la Fase 6: borrado `%TEMP%\opencode\macdock-rust-target`
  (284.196.115 B, compilaciones debug/release ya copiadas a `dist\` y
  `Releases\` con SHA-256 verificado).
- **Recuperado medido: 275.947.520 B** (libre 11.527.143.424 → 11.803.090.944).
- Espacio libre inicial → final: 12.716.720.128 → 11.803.090.944 B.
  El consumo neto (~0,9 GiB) es la caché de la instalación de
  rust-anything (`C:\dev\so-target` y registro de cargo, compartidos y
  en parte preexistentes): no se borra el registro de cargo porque
  quedan >5 GiB libres y la regla solo lo permite bajo ese umbral.

## Ola 1-7 (continuación): notas y limpiezas

- `windows` 0.62 adoptado en `macdock-native` para COM de Shell, DWM y
  consola (sonda previa OK en GNU); bindings propios en el resto de
  familias (cfgmgr32, powrprof, wlanapi, hooks, WinHTTP) por triviales.
  Features: Foundation, System_Com (+StructuredStorage), System_Console,
  UI_Shell (+PropertiesSystem), UI_WindowsAndMessaging, Graphics_Dwm,
  Graphics_Gdi, Storage_FileSystem, System_Variant.
- Token GDI+ **único de proceso** (OnceLock): apagarlo entre lienzos
  dejaba colgando la colección de fuentes y rompía el 2.º uso (AV en el
  banco de 60 ciclos; corregido y re-verificado: handles planos).
  `GdipDrawString` recibe el StringFormat por valor, no su dirección.
- Borrado intermedio de esta tanda: sonda `%TEMP%\opencode\winprobe`
  (129.020.522 B).
- Al cerrar la entrega: borrados el `CARGO_TARGET_DIR`
  `%TEMP%\opencode\macdock-rust-target` (743.873.656 B) y la carpeta de
  datos de prueba `%TEMP%\opencode\macdock-test-data` (1.813.370 B,
  capturas ya resumidas en REPORT.md). Total liberado en la entrega:
  745.687.026 B.
- Espacio libre: al empezar esta tanda 11.771.023.360 B; al terminar
  11.839.565.824 B (neto +68.542.464 B; el resto lo consumió la caché de
  `windows`/dependencias en el registro de cargo, que se conserva).
