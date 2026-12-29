# MacDock Rust

[English](#english)

## Qué es MacDock

MacDock es un Dock inspirado en macOS para Windows, escrito en Rust.
Es un proyecto independiente, sin afiliación con Apple. El código C#
original se conserva como referencia.

## Requisitos y descarga

- Windows 11 x64: probado en el entorno descrito en [las pruebas](docs/RUST-PRUEBAS-FINAL.md).
  Windows 10: **NO VERIFICADO**.
- La entrega es **v28**. Consulta sus [notas de publicación](docs/NOTAS-v28.md).
- Descarga `MacDock-Portable.zip` y `SHA256SUMS.txt` de la misma entrega
  en [Releases-rust](Releases-rust/). En la carpeta de descarga, ejecuta
  `Get-FileHash -Algorithm SHA256 .\MacDock-Portable.zip` en PowerShell
  y compara el resultado con la línea del ZIP en el manifiesto.
- Extrae el ZIP completo y abre `MacDock.exe`. El portable no necesita
  instalarse. Cierra MacDock desde su menú antes de sustituir el EXE.
- `MacDock-Instalador.zip` contiene ejecutables de mantenimiento por
  usuario. Con `--dry-run` muestran el plan; sin él, la confirmación
  puede escribir archivos, el registro HKCU y accesos del menú Inicio.
  Instalación, actualización y desinstalación reales: **NO VERIFICADAS**.
  Usa el portable si no necesitas esos cambios.

## Primer inicio y controles

Abre **Ajustes de MacDock** desde el menú contextual del Dock.
Las funciones siguientes están implementadas; el alcance de las
pruebas por componente está en [RUST-PRUEBAS-FINAL](docs/RUST-PRUEBAS-FINAL.md).

| Función | Uso |
|---|---|
| Dock | Pasa el puntero por los iconos para usar la lupa. Haz clic para abrir o activar una ventana; arrastra para reordenar los favoritos. |
| Barra superior e Isla | Actívalas en Ajustes. La barra ofrece reloj y accesos a paneles; la Isla cambia entre su vista compacta y la expandida. |
| Lanzador | Ábrelo desde el Dock y escribe para buscar. `LanzadorTeclaWin` en `config.ini` controla el toque de la tecla Windows. |
| Finder, Spotlight y Quick Look | Finder navega en iconos, lista, columnas o galería. Spotlight reúne búsqueda y calculadora. Espacio sobre un archivo admitido abre Quick Look; la integración con Explorer tiene su propio interruptor. |
| Centro de Control, Ajustes y widgets | Elige Clásico o Cápsulas en Ajustes; activa allí también los widgets de reloj, calendario y batería. Los controles de hardware real tienen cobertura limitada. |
| Modo juego y `^` | Modo juego suspende integraciones según su configuración. `^` abre el desbordamiento nativo de la bandeja. Se verificaron diez secuencias de apertura y cierre desde el Dock y diez desde la barra superior. |

## Datos y rendimiento

La carpeta habitual es `%LOCALAPPDATA%\MacDock`, también para el
portable. Guarda una copia de `config.ini` antes de cambiar de versión.
Para probar sin usar esa carpeta, abre PowerShell junto al EXE y usa:

```powershell
$datos = Join-Path $env:TEMP 'opencode\macdock-prueba'
New-Item -ItemType Directory -Force -Path $datos | Out-Null
.\MacDock.exe --datos $datos
```

No abras una segunda instancia si MacDock ya está activo. En reposo
con fondo fijo y el perfil COMPLETO, v28 registró **11,84 MiB de
memoria privada y 0,040004 % de CPU**. Con fondo cambiante y cristal
Vivo: **0,447464 % de CPU, NO APROBADA** frente al 0,1 %.
Vivo limita la frecuencia de recaptura; un fondo animado que cambie
los píxeles capturados puede provocar ese segundo régimen.
El portable completó 203 aperturas en una prueba de uso mixto de
15 minutos, sin eventos de aplicación. Consulta [las mediciones](docs/RUST-PRUEBAS-FINAL.md#puertas-del-candidato-exacto-v28).

En v30 se evaluó una cadencia global experimental, con un
suelo exigido de una captura por segundo durante cambios sostenidos.
El binario de prueba midió **0,244949 % de CPU** con fondo cambiante:
**NO APROBADA**. Consulta [el comparativo y sus límites](docs/RUST-PRUEBAS-FINAL.md#vivo-con-fondo-cambiante).
Las [pruebas de v31](docs/RUST-PRUEBAS-FINAL.md#ronda-v31) corresponden
a una compilación de evaluación. La entrega actual es v32.

Con un fondo animado, elige Esmerilado o Estático si quieres
reducir el uso de CPU. En el [banco de v32](docs/INFORME-CIERRE-V32.md),
con el mismo fondo cambiante y tres ventanas por modo, las medianas
fueron 0,445 % en Vivo, 0,028 % en Esmerilado y 0,016 % en Estático.
Son resultados del candidato v32 con ese fondo de prueba.

Las animaciones de ventana requieren el interruptor de MacDock y
«Efectos de animación» de Windows. La visibilidad del candidato
v33 con ambos activados sigue [sin verificar](docs/INFORME-CIERRE-V33.md).
Defender señaló el EXE extraído del portable v32. Trata los
[artefactos publicados de v32](docs/RUST-DEFENDER.md#detección-en-el-portable-v32)
como señalados hasta que se revise la detección.

## Límites, Defender y preguntas frecuentes

- **NO VERIFICADO:** Win y Espacio físicos, Windows 10, segundo monitor y escalas mixtas,
  radios y periféricos reales, juegos con anti-trampas, OneDrive a
  demanda, UNC/USB y mantenimiento real. Consulta
  [las comprobaciones manuales](docs/RUST-VERIFICACION-MANUAL.md#ronda-v29-teclas-físicas-en-v28)
  y [el registro de límites](docs/RUST-PENDIENTES-V28.md).
- **¿Aparece Inicio junto al Lanzador o MacDock se cierra?** Cierra
  MacDock y pon `LanzadorTeclaWin=0` en `config.ini`. Consulta el
  [informe del cierre registrado en v21](docs/RUST-FORENSE-V22.md).
- **¿Win abre Inicio, pero no el Lanzador?** Si PowerToys Keyboard
  Manager, AutoHotkey, el software del teclado o un escritorio remoto
  reenvían Win como entrada inyectada, MacDock ignora ese toque. Windows
  puede abrir Inicio según cómo se reenvíe la tecla. El icono del
  Lanzador en el Dock sigue disponible.
- **¿Espacio afecta al Explorador?** Desactiva **Quick Look en el
  Explorador** (`QuickLookExplorer=0`). Esto no desactiva Quick Look
  dentro de Finder. Las dos opciones apagadas deshabilitan el hook de
  teclado de MacDock.
- **¿Defender o SmartScreen muestra un aviso?** Los EXE no están
  firmados. No restaures archivos, no añadas exclusiones ni eludas el
  aviso. Anota SHA-256, hora y DetectionID si aparece y consulta
  [cómo solicitar revisión](docs/RUST-DEFENDER.md).
- **¿Vas a informar de un fallo?** Si existe `error.log` en la
  carpeta de datos de prueba, adjunta el fragmento pertinente sin
  rutas personales. Indica la versión, el SHA-256 y cómo reproducirlo.

## Compilar desde el código

Desde la raíz en PowerShell, `.\build-rust.ps1 -SoloCompilar` compila
sin ejecutar ni publicar. El script usa MSVC si encuentra `link.exe`;
si no, usa el toolchain Rust `stable-x86_64-pc-windows-gnu`.
MinGW `windres` incrusta el icono y el manifiesto. El script imprime
la ruta y el SHA-256 del EXE. Las funciones Cargo `test-harness`
(pruebas e instrumentación) y `herramientas-elevadas` (mantenimiento
de desarrollo que puede requerir elevación) se excluyen de la entrega.

## Repositorio, documentación y licencia

- `rust/crates/`: aplicación Rust y sus módulos; `src/`: referencia C#.
- `docs/`: [estado](docs/RUST-PROGRESO.md), [inventario](docs/RUST-INVENTARIO.md),
  [pruebas](docs/RUST-PRUEBAS-FINAL.md) y [publicación](docs/RUST-RELEASE.md).
- `dist-rust/`: archivos sueltos; `Releases-rust/`: paquetes y manifiestos.
- [MIT](LICENSE), basado en [Cristhianmcc/macdock](https://github.com/Cristhianmcc/macdock).
  Inter es de The Inter Project Authors y se distribuye bajo
  [SIL Open Font License 1.1](src/fonts/OFL.txt).

## English

[Español](#macdock-rust)

### What MacDock is

MacDock is a macOS-inspired dock for Windows, written in Rust.
It is an independent project with no affiliation to Apple. The
original C# code remains in the repository as a reference.

### Requirements and download

- Windows 11 x64 was tested in the environment described in the
  [test report](docs/RUST-PRUEBAS-FINAL.md). Windows 10 is **UNVERIFIED**.
- This release is **v28**. See its [release notes](docs/NOTAS-v28.md).
- Download `MacDock-Portable.zip` and `SHA256SUMS.txt` from the same
  release in [Releases-rust](Releases-rust/). From the download folder
  in PowerShell, run `Get-FileHash -Algorithm SHA256 .\MacDock-Portable.zip`
  and compare the result with the ZIP entry in the manifest.
- Extract the entire archive and open `MacDock.exe`. The portable
  build needs no installation. Exit MacDock from its menu before
  replacing the executable.
- `MacDock-Instalador.zip` contains per-user setup tools. With
  `--dry-run` they show the plan. Without it, confirming can write
  files, HKCU registry entries and Start menu shortcuts.
  Real installation, updating and removal are **UNVERIFIED**. Use
  the portable build if you do not need those changes.

### First run and controls

Open **MacDock Settings** from the Dock context menu. The following
features are implemented; coverage by component is in the
[test report](docs/RUST-PRUEBAS-FINAL.md).

| Feature | How to use it |
|---|---|
| Dock | Hover over icons to magnify them. Click to open or activate a window; drag to reorder favorites. |
| MenuBar and Dynamic Island | Enable them in Settings. MenuBar provides a clock and panel shortcuts; the Island switches between compact and expanded views. |
| Launcher | Open it from the Dock and type to search. `LanzadorTeclaWin` in `config.ini` controls the Windows-key tap. |
| Finder, Spotlight and Quick Look | Finder has icon, list, column and gallery views. Spotlight combines search and calculation. Space opens Quick Look for supported files; Explorer integration has its own switch. |
| Control Center, Settings and widgets | Choose Classic or Capsules in Settings, where you can also enable clock, calendar and battery widgets. Physical hardware controls have limited coverage. |
| Game mode and `^` | Game mode suspends integrations according to its settings. `^` opens the Windows tray overflow. Ten open-and-close sequences were verified from the Dock and ten from MenuBar. |

### Data and performance

The usual data folder is `%LOCALAPPDATA%\MacDock`, including for the
portable build. Back up `config.ini` before changing versions.
To test with separate data, open PowerShell next to the executable:

```powershell
$data = Join-Path $env:TEMP 'opencode\macdock-test'
New-Item -ItemType Directory -Force -Path $data | Out-Null
.\MacDock.exe --datos $data
```

Do not open a second instance while MacDock is active. With a fixed
backdrop and the COMPLETO test profile, v28 used **11.84 MiB of
private memory and 0.040004% CPU** at idle. With a changing backdrop
and Live glass: **0.447464% CPU, NOT APPROVED** against the 0.1% limit.
Live glass caps the capture rate; an animated wallpaper that changes
the captured pixels can cause the second result. The portable build
completed 203 panel openings in a 15-minute mixed-use test with no
application events. See the [measurements](docs/RUST-PRUEBAS-FINAL.md#puertas-del-candidato-exacto-v28).

v30 evaluated an experimental app-wide capture rate, with a required
floor of one capture per second during sustained changes. The test
binary used **0.244949% CPU** with a changing backdrop: **NOT APPROVED**.
See [the comparison and its limits](docs/RUST-PRUEBAS-FINAL.md#vivo-con-fondo-cambiante).
The [v31 test results](docs/RUST-PRUEBAS-FINAL.md#ronda-v31) are for an
evaluation build. The current release is v32.

With animated wallpaper, choose Frosted or Static to reduce CPU
use. In the [v32 benchmark](docs/INFORME-CIERRE-V32.md), using the
same changing backdrop and three measurement windows per mode,
median CPU was 0.445% for Live, 0.028% for Frosted, and 0.016% for
Static. These results are for the v32 candidate with that test backdrop.

Window animations require both the MacDock switch and Windows
Animation effects. The v33 candidate's visibility with both
enabled is still [unverified](docs/INFORME-CIERRE-V33.md).
Defender flagged the EXE extracted from the v32 portable ZIP.
Treat the [published v32 artifacts](docs/RUST-DEFENDER.md#detección-en-el-portable-v32)
as flagged pending review of the detection.

### Limitations, Defender and FAQ

- **UNVERIFIED:** physical Win and Space keys, Windows 10, secondary monitors and mixed scaling,
  physical radios and peripherals, games with anti-cheat,
  OneDrive on-demand, UNC/USB and real setup or removal. See the
  [manual checks](docs/RUST-VERIFICACION-MANUAL.md#ronda-v29-teclas-físicas-en-v28)
  and the [known limitations](docs/RUST-PENDIENTES-V28.md).
- **Start opens with the Launcher, or MacDock closes?** Exit MacDock
  and set `LanzadorTeclaWin=0` in `config.ini`. See the
  [report on the crash recorded in v21](docs/RUST-FORENSE-V22.md).
- **Win opens Start, but not the Launcher?** If PowerToys Keyboard
  Manager, AutoHotkey, keyboard software or a remote desktop forwards Win
  as injected input, MacDock ignores the tap. Windows may open Start,
  depending on how the key is forwarded. You can still open the Launcher
  from the Dock.
- **Space affects Explorer?** Turn off **Quick Look in Explorer**
  (`QuickLookExplorer=0`). Quick Look inside Finder stays available.
  With both options off, MacDock disables its keyboard hook.
- **Defender or SmartScreen shows a warning?** The EXEs are unsigned.
  Do not restore files, add exclusions or bypass the warning. Record
  the SHA-256, time and DetectionID if shown and see
  [how to request a review](docs/RUST-DEFENDER.md).
- **Reporting a bug?** If the isolated data folder contains
  `error.log`, attach the relevant excerpt with personal paths
  removed. Include the version, SHA-256 and steps to reproduce it.

### Build from source

From the repository root in PowerShell, `.\build-rust.ps1 -SoloCompilar`
builds without running or publishing. It uses MSVC if `link.exe`
is available, otherwise the Rust `stable-x86_64-pc-windows-gnu`
toolchain. MinGW `windres` embeds the icon and manifest. The build
prints the EXE path and SHA-256. The Cargo features `test-harness`
(tests and instrumentation) and `herramientas-elevadas` (developer
maintenance tools that may require elevation) are excluded from releases.

### Repository, docs and license

- `rust/crates/`: Rust application and modules; `src/`: C# reference.
- `docs/`: [status](docs/RUST-PROGRESO.md), [inventory](docs/RUST-INVENTARIO.md),
  [tests](docs/RUST-PRUEBAS-FINAL.md) and [release notes](docs/RUST-RELEASE.md).
- `dist-rust/`: unpacked files; `Releases-rust/`: packages and manifests.
- [MIT](LICENSE), based on [Cristhianmcc/macdock](https://github.com/Cristhianmcc/macdock).
  Inter is by The Inter Project Authors and is distributed under the
  [SIL Open Font License 1.1](src/fonts/OFL.txt).
