# Inventario para la revisión de Defender

Revisión estática de `5463e4595d23f0cac7532cb1292f32f38efd96cb`. Las líneas
corresponden a ese commit; no incluyen los cambios locales. «Por defecto»
describe una configuración nueva de Rust y el arranque normal, no un
perfil existente ni el arnés. Las referencias relativas de la tabla
parten de `rust/crates/`.

| Comportamiento | Código y finalidad | Activación y controles visibles |
|---|---|---|
| Gancho global de teclado (`WH_KEYBOARD_LL`) | `macdock-native/src/win32.rs:1748`, `macdock-app/src/dock_window.rs:92–146`. Distingue un toque de Win de una combinación para abrir el Lanzador y detecta Espacio en el Explorador para Quick Look. | Ambos desactivados por defecto (`macdock-core/src/config.rs:262,273`). `QuickLookExplorer` tiene interruptor «Quick Look en el Explorador», en «Spotlight y Finder». `LanzadorTeclaWin` es un valor INI; el selector «Atajo del Lanzador» es un atajo distinto. |
| Gancho global de ratón (`WH_MOUSE_LL`) | `macdock-native/src/win32.rs:1779`, `macdock-app/src/dock_window.rs:6396–6428`. Detecta el clic derecho en el escritorio para ofrecer el menú contextual de MacDock. | `DesktopMenu` desactivado por defecto (`config.rs:274`); interruptor en Ajustes ▸ General (`settings_window.rs:535`). |
| Captura local de pantalla (GDI `BitBlt`) y exclusión de captura (`WDA_EXCLUDEFROMCAPTURE`) | `macdock-native/src/capture.rs:208–265`, `macdock-app/src/glass_engine.rs:212,500–549`, `centro_window.rs:3105–3108`, `launcher_window.rs:2162–2164`, `widgets/appearance.rs:72`. El vidrio toma muestras de la zona situada detrás de la ventana; la exclusión de la ventana propia evita realimentar su imagen. El motor procesa píxeles en memoria. `capture.rs:310` también copia entre superficies para pintura, sin leer el escritorio por sí solo. | Estático no captura el fondo. Los perfiles explícitos se eligen en Ajustes ▸ Liquid Glass o, para widgets, en sus opciones de apariencia. Las superficies sin perfil usan Estático salvo Centro/Lanzador, que consultan sus opciones heredadas: Centro las tiene activadas, pero arranca en Clásico y su rama heredada no activa la exclusión de Cápsulas; Lanzador tiene `LanzadorVidrio=0` (`config.rs:268,349–351`). Capturas de pruebas y BMP de diagnóstico son rutas del arnés, no una exportación automática del vidrio. |
| Enumeración de ventanas y eventos de visibilidad | `macdock-native/src/win32.rs:269`, `macdock-app/src/dock_window.rs:2608,8430`, `taskbar.rs:265,1300–1313`, `macdock-native/src/sys.rs:1401,3338,3523`. El Dock asocia ventanas con iconos y permite seleccionarlas; se identifican barras, ventanas de pantalla completa y, en este commit, títulos para el fallback multimedia. | El Dock las consulta en funcionamiento normal; no hay un interruptor general. «Vista previa de ventanas» controla las miniaturas, no la enumeración. El diagnóstico de barra registra eventos y visibilidad en una carpeta aislada. |
| Ocultación de la barra y automatización de la bandeja | `macdock-app/src/taskbar.rs:762–797,1119–1172,1300–1335`. Localiza las barras, guarda y restaura su estado y usa la bandeja de Windows al abrir iconos ocultos desde la barra superior. La política de ocultación puede escribir el estado `AppBar` de auto-ocultar; no es una mera superposición gráfica. | `HideTaskbar=1` por defecto (`config.rs:288`); Ajustes ▸ Avanzado ▸ «Ocultar la barra de tareas de Windows». La automatización de bandeja se activa al pulsar su control en la barra superior, habilitada por defecto (`config.rs:252`); no abre la bandeja periódicamente. |
| WASAPI loopback | `macdock-native/src/loopback.rs:7,93`, `macdock-app/src/player_window.rs:221–242,384–397`. La onda se calcula a partir de la mezcla de salida del dispositivo predeterminado; se usa el receptor de muestras en memoria y se suelta al dejar de reproducir, ocultar o cerrar. No se presenta como audio aislado por aplicación. | Visualizador habilitado en la configuración, pero ventana flotante desactivada por defecto (`config.rs:316–317`). Ajustes ▸ Reproductor. La captura necesita reproductor mostrado y reproducción detectada. |
| Enumeración de sesiones de audio y GSMTC | `macdock-native/src/audio_service.rs:331`, `sys.rs:3308,3558,3639`, `macdock-app/src/centro_window.rs:2449–2460`, `player_window.rs:303–309`. Lee sesiones, PID, volumen, silencio y metadatos para controles multimedia y del mezclador. El fallback de este commit consulta sesiones activas y títulos de ventana (`sys.rs:3338–3460`). | Ajustes ▸ Volumen por aplicación controla la rueda del Dock/de la barra y el mezclador del Centro (habilitados por defecto, `config.rs:300–302`; la consulta depende de su uso). Ajustes ▸ Reproductor: música del Centro habilitada; música de Isla y ventana flotante deshabilitadas por defecto (`config.rs:313–316`). |
| Consulta HTTPS de letras con WinHTTP | `macdock-native/src/winhttp.rs:116–136`, `macdock-media/src/lyrics.rs:38–53,414`, `macdock-app/src/player_window.rs:324–345`, `island_window.rs:1640`. Busca letras sincronizadas en `lrclib.net` y conserva caché en la carpeta de datos. | Desactivada por defecto (`config.rs:314`). Ajustes ▸ Reproductor ▸ «Buscar letras en línea» informa de que envía título y artista a LRCLIB. Los parámetros de esa consulta no incluyen una captura ni el audio. |
| Escrituras en el registro | `macdock-app/src/centro_window.rs:3846–3847`, `dock_window.rs:5049–5055`: aplica tema de Windows. `windows_tuning_backend.rs:112`: escribe `HideFileExt` al cambiar la preferencia. `main.rs:338–390`: recuperación de iconos del shell en `HKLM`. La API de registro está en `macdock-native/src/registry.rs:195,223,247,328,363`. | El tema automático está deshabilitado por defecto (`config.rs:256`); se configura en Apariencia o se cambia en el Centro. Preferencias de Windows y recuperación de iconos requieren una acción explícita; el botón de recuperación aparece en Sistema cuando está disponible. `--datos` selecciona la carpeta de datos; no virtualiza el registro. |
| Escrituras de archivo fuera de la carpeta de datos | `macdock-app/src/dock_window.rs:4864,5080`, `finder_window.rs` y `macdock-finder/src/ops.rs`: vaciar Papelera, mover, copiar, renombrar o reciclar archivos elegidos mediante Finder, menús o arrastre. `macdock-installer/src/setup_plan.rs:112–225`: describe copia e instalación, accesos directos y limpieza, incluida la clave `Uninstall` y la entrada histórica `Run`. | Las operaciones sobre archivos requieren acción del usuario y usan el destino elegido, aunque esté fuera de `--datos`; no tienen interruptor global en Ajustes. El plan de instalación/desinstalación que muestra el ejecutable en `main.rs:245–300` es de simulación; no equivale a instalar durante el arranque del Dock. |
| Enumeración y consulta de procesos | `macdock-native/src/win32.rs:1106–1150,1233`, `sys.rs:1401–1449,1978,3445`. Obtiene nombres y PID para resolver ventanas y aplicaciones activas, comprobar procesos del sistema y buscar propietarios de sesiones multimedia. | No hay interruptor único. La asociación de ventanas es parte del Dock; las consultas de audio y opciones de Windows dependen de su función. No se confunde la enumeración con la creación de procesos. |

Defender registró `Trojan:Win32/Bearfoos.A!ml` sobre `prueba\MacDock.exe`
el 20/12/2026 a las 22:09:00 y 22:09:13 UTC−08:00. Los procesos registrados
fueron `RtkAudUService64.exe` y `svchost.exe`, respectivamente. El registro
no identifica qué comportamiento disparó la clasificación. Este
inventario no verifica la ejecución del binario detectado ni determina
si la alerta es un falso positivo.

## Incidentes confirmados y auditoría de fuentes, 22/12/2026

Revisión de solo lectura del runtime Rust y los scripts de compilación y
validación en `6913f04534840a828d5e995a7ea83043594e098d`. Esta revisión no
ejecutó los binarios detectados y no inspeccionó su cuarentena.

| Binario | Detección (UTC−08:00) | Clasificación | `ProcessName` registrado |
|---|---|---|---|
| `prueba\MacDock.exe` | 2026-12-20 22:09:00 | `Trojan:Win32/Bearfoos.A!ml` | `RtkAudUService64.exe` |
| `prueba\MacDock.exe` | 2026-12-20 22:09:13 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Windows\System32\svchost.exe` |
| `%TEMP%\opencode\candidato-20261221-231137-642\MacDock.exe` | 2026-12-21 23:17:23 | `Trojan:Win32/Bearfoos.A!ml` | `RtkAudUService64.exe` |
| `%TEMP%\opencode\candidato-20261221-231137-642\MacDock.exe` | 2026-12-21 23:17:48 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Windows\System32\svchost.exe` |

En ambos casos, Realtek figura bajo
`C:\Windows\System32\DriverStore\FileRepository\realtekservice.inf_amd64_d4e2f40b8460b254\`.
Son los procesos que aparecen en el registro, sin atribución causal.
Para el segundo binario, el recurso de Defender indica PID `10660` e
inicio a las 23:16:52,326; el usuario informó que lo abrió y la primera
alerta apareció unos 31 s después. El escaneo estático inicial no
registró detecciones. El SHA-256 registrado al compilarlo fue
`B940A6938FBFC5846FAE1C109DE298669783F39410F49E83E1CF47E59833AC9D`.
El SHA-256 histórico de la copia en `prueba`, según `RUST-RELEASE.md`,
es `9960671B1765DE762607BE130D5E6C5B5EF66863D690BFCAFDA978F7BDF66F4C`;
no se volvió a calcular en esa carpeta.

### Dependencias y compilación

Inventario completo de `rust/Cargo.lock` (30 paquetes):

| Origen | Paquetes y versiones |
|---|---|
| Workspace, todos `3.7.0` | `macdock-app`, `macdock-battery`, `macdock-control-center`, `macdock-core`, `macdock-dock`, `macdock-finder`, `macdock-installer`, `macdock-island`, `macdock-launcher`, `macdock-media`, `macdock-menubar`, `macdock-native`, `macdock-quicklook`, `macdock-render`, `macdock-spotlight` |
| crates.io, macros y sintaxis | `proc-macro2 1.0.107`, `quote 1.0.47`, `syn 2.0.119`, `unicode-ident 1.0.27` |
| crates.io, APIs de Windows | `windows 0.62.2`, `windows-collections 0.3.2`, `windows-core 0.62.2`, `windows-future 0.3.2`, `windows-implement 0.60.2`, `windows-interface 0.59.3`, `windows-link 0.2.1`, `windows-numerics 0.3.1`, `windows-result 0.4.1`, `windows-strings 0.5.1`, `windows-threading 0.2.1` |

Las 15 descargas `.crate` de la caché local coinciden con sus SHA-256 del
lockfile. Se cotejaron también sus 1 058 archivos extraídos con el
contenido de esas descargas, sin diferencias. El lockfile no fija
dependencias Git. Scripts revisados:

| Script | Qué ejecuta o configura |
|---|---|
| `rust/crates/macdock-app/build.rs:1–13` | Solo emite el argumento de subsistema Windows al enlazador. |
| `rust/crates/macdock-native/build.rs:1–14` | Solo indica las bibliotecas del sistema que debe enlazar Rust. |
| `proc-macro2 1.0.107/build.rs`, `do_compile_probe` y `rustc_minor_version` | Invoca `rustc --version` y compila sondas locales de características en `OUT_DIR`; respeta los wrappers del entorno de Cargo si se definen. |
| `quote 1.0.47/build.rs`, `rustc_minor_version` | Invoca `rustc --version` para decidir opciones de diagnóstico. Los otros 13 paquetes de registro no tienen script de compilación activo. |
| `build-rust.ps1:31–61,121–131,169` | Compila recursos con `windres` y Rust con Cargo, ejecuta una prueba del paquete release y empaqueta. No se usó en esta revisión. |
| `build.ps1:12–51` | Compila y empaqueta la edición C# con `csc.exe`. |
| `tools/validar-rust.ps1` y `tools/rust-validation-guards.ps1` | Preparan datos aislados, compilan y verifican ejecutables de prueba, escanean por ruta y comprueban SHA-256 antes de ejecutar. |

`rustup 1.29.3` reside en `%USERPROFILE%\.cargo\bin`. El toolchain GNU
activo para esta revisión se resolvió bajo
`%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu`: `rustc
1.100.0` (`0ef1bc386`), LLVM `23.1.5` y Cargo `1.100.0` (`3acc79c0c`).
Su manifiesto local apunta a `static.rust-lang.org/dist/2026-11-12/`.
El registro local de Winget identifica
`BrechtSanders.WinLibs.POSIX.MSVCRT`, editor Brecht Sanders, paquete
`16.2.0-14.0.0-r2`: GCC `16.2.0` y `ld`/`windres` `2.47.20260726`.
Se verificaron las rutas, metadatos y versiones locales; no se cotejaron
los ejecutables instalados con una distribución independiente.

### Red, procesos y persistencia en Rust

| Ruta en `6913f04` | Comportamiento comprobado en código |
|---|---|
| `rust/crates/macdock-media/src/lyrics.rs:38–56`; `weather.rs:58,118,136`; `macdock-app/src/island_window.rs:1489–1540`; `macdock-native/src/winhttp.rs:116–199` | WinHTTP consulta LRCLIB (título y artista) y Open-Meteo (ciudad o coordenadas). Respuestas limitadas y leídas como datos; ambas opciones desactivadas por defecto (`macdock-core/src/config.rs:347,392`). No encontré una vía de descarga y ejecución de actualizaciones en Rust. |
| `rust/crates/macdock-app/src/launcher_window.rs:29–31,719–727`; `dock_window.rs:2256–2301,2375`; `main.rs:540–548,1912–1927`; `macdock-native/src/lib.rs:305–357` | El Shell abre el destino del icono, el resultado elegido o la búsqueda web en el navegador predeterminado. `--finder` abre Explorer si al pedirle Finder a MacDock no hay una instancia que responda. |
| `rust/crates/macdock-app/src/finder_window.rs:5852–5872`; `centro_window.rs:3793–3794`; `menubar_window.rs:1085–1099`; `settings_window.rs:2551–2586,2951` | Acciones explícitas: abrir consola en la carpeta, cambiar pantalla, abrir Administrador de tareas o Configuración, y relanzar MacDock con el verbo `runas`. La consola usa `System32\cmd.exe` con la carpeta como directorio de trabajo. |
| `rust/crates/macdock-app/src/main.rs:260–298,421–478`; `macdock-installer/src/setup_plan.rs:112–225`; `tools/instalar.ps1:13–45` | El ejecutable muestra planes de instalación, incluida la limpieza de la entrada histórica `Run`; el arranque normal no aplica esos planes. La recuperación de iconos es una acción explícita y puede escribir en el registro. El instalador PowerShell es separado: copia, arranca y comprueba el binario instalado. |
| `rust/crates/macdock-app/src/dock_window.rs:5049–5065`; `macdock-native/src/win32.rs:1268–1304`; `macdock-app/src/taskbar.rs:1119–1172` | Tema automático, cambios del estado de la barra y eficiencia de procesos (AppNap) son rutas separadas. No encontré escritura de memoria remota ni creación de hilos remotos en el código Rust revisado. |

No se ha explicado qué originó las alertas ni qué secuencia realizó el
binario en ese arranque. La inspección de fuentes y de caché de Cargo no
demuestra por sí sola el comportamiento de una compilación concreta ni
permite clasificar las detecciones como falsos positivos.

### Texto para solicitar revisión a Microsoft

> Solicito revisar `Trojan:Win32/Bearfoos.A!ml` sobre MacDock Rust,
> aplicación de escritorio Windows compilada desde `0105c9193e5009208c5d36279bf0a6433e5630db`
> con Rust GNU x64 1.100.0. SHA-256:
> `B940A6938FBFC5846FAE1C109DE298669783F39410F49E83E1CF47E59833AC9D`.
> El escaneo estático previo no detectó amenazas. El 21/12/2026 a las
> 23:17:23 (UTC−08:00) Defender registró la detección, unos 31 s después
> del inicio, y a las 23:17:48 registró un segundo evento sobre el mismo
> archivo. El programa usa Core Audio para el mezclador, GDI para el
> fondo de cristal y APIs del Shell para abrir destinos elegidos. No
> sabemos qué comportamiento activó la clasificación; solicito que se
> determine si corresponde a un falso positivo.

## Instantánea de detecciones aceptadas (22/12/2026)

Lectura de solo lectura de `Get-MpThreatDetection` y `Get-MpThreat` antes
de modificar la guarda. Las tres amenazas registradas tenían
`IsActive = False` (`Bearfoos.A!ml`, `DefenseEvasion.A!ml` y
`MaleficAms.B`). La guarda de `tools/rust-validation-guards.ps1` acepta
solo los siguientes `DetectionID` exactos; cualquier otro detiene la
validación aunque repita archivo, ruta, nombre o fecha. No se filtró por
nombre, carpeta ni intervalo de fechas.

| DetectionID | Fecha y hora (UTC−08:00) | Amenaza | Ruta o recurso registrado |
|---|---|---|---|
| `{D58AF946-6C05-4EC3-B1C9-6A20B1B1C458}` | 2026-12-07 16:34:30 | `Behavior:Win32/MaleficAms.B` | Sin ruta de archivo; `powershell.exe` (PID 6880), recurso de comportamiento |
| `{8054F2C7-FCFB-4F6C-913B-4E25DB98644D}` | 2026-12-08 23:49:46 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\AppData\Local\MacDock\MacDock.exe`; accesos del menú Inicio y claves `Run`/`Uninstall` |
| `{1AB1877A-5BB1-4ED6-A8B4-E5EE7F8C51FA}` | 2026-12-08 23:49:57 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\AppData\Local\MacDock\MacDock.exe` |
| `{15228462-AEDA-4FD3-9068-784E88D6A9C4}` | 2026-12-09 10:17:31 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\AppData\Local\Temp\1d9c4159-6142-40bb-85b4-415414a2547c_MacDock-Instalador.zip.47c\Instalar MacDock.exe` |
| `{D35D7689-B40A-4573-A17D-CCF70BE64C87}` | 2026-12-09 10:31:23 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-main\dist\Instalar MacDock.exe` |
| `{2C9AB703-23D8-4089-B40C-EB897FA6939B}` | 2026-12-16 18:54:16 | `Behavior:Win32/DefenseEvasion.A!ml` | `C:\Users\reyes\AppData\Local\Temp\a0733879-a918-4de1-8131-76aedf743b0c_MacDock-Portable.zip.b0c\MacDock.exe` |
| `{0E96EBA7-8520-4462-881C-F32448458594}` | 2026-12-16 18:54:55 | `Behavior:Win32/DefenseEvasion.A!ml` | `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust\dist\MacDock.exe` |
| `{82C3C693-0084-4F85-BABD-E11DBE3F97AC}` | 2026-12-16 18:55:04 | `Behavior:Win32/DefenseEvasion.A!ml` | `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust\dist\MacDock.exe` |
| `{65908C10-908A-40AE-ABDD-03AF37DB4B9D}` | 2026-12-20 22:09:00 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust\prueba\MacDock.exe` |
| `{3D9867D7-3816-4161-AC5A-276E2D9CBDBA}` | 2026-12-20 22:09:13 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust\prueba\MacDock.exe` |
| `{6CD31911-0361-4A03-A086-CE5C18C84DFE}` | 2026-12-21 23:17:23 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\AppData\Local\Temp\opencode\candidato-20261221-231137-642\MacDock.exe` |
| `{BD0EC4BF-4988-4F09-8FE7-C997704614A9}` | 2026-12-21 23:17:48 | `Trojan:Win32/Bearfoos.A!ml` | `C:\Users\reyes\AppData\Local\Temp\opencode\candidato-20261221-231137-642\MacDock.exe` |

La prueba `tools/probar-guardas-defender.ps1` usa registros falsos: un
`DetectionID` conocido pasa y uno nuevo detiene la guarda. Los archivos
detectados siguen sin ejecutarse, restaurarse ni reconstruirse.
