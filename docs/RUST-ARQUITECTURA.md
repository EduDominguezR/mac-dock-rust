# RUST-ARQUITECTURA — Estado y grafo

### Ronda v35

Se conserva el motor de `8ec634b`. La evaluación no modifica
los rangos WinEvent ni la preferencia de movimiento de Windows.

### Ronda v34

No se cambió el motor de animación ni la arquitectura de entrega.
El EXE v32 señalado corresponde al árbol `66f6d96`, anterior a
la ampliación de los rangos WinEvent de `8ec634b`.

### Animaciones de ventana v33

`TaskbarRuntime` ajusta los rangos de sus dos suscripciones
WinEvent. `AnimCore` recibe los eventos con un reloj monotónico
inyectable y decide inicio, cancelación y plazo. `AnimEngine`
solicita la captura al trabajador de UI existente y presenta
en una superficie por capas superior, sin activación ni entrada.
Cada Genie conserva su propia fuente DIB. Tras completar o
cancelar, el overlay se destruye y el bucle deja de despertarse
por esa animación. [Inventario y límites](RUST-PENDIENTES-V33.md).

### Diagnóstico de CPU v32

La compilación de medición se obtiene con `build-rust.ps1
-SoloCompilar -DiagnosticoCpu`. Distingue sonda, captura, recorte,
composición, desenfoque, pintura, presentación, widgets y
despacho de mensajes. El reloj de pared no se usa como CPU.
El Dock y los widgets comparten el hilo de interfaz; el
trabajador de cristal y el de bandeja/UIA se etiquetan aparte.
El segundo hilo por CPU en la ventana instrumentada fue
`macdock-glass`, confirmado por nombre y TID. Sonda, captura y
composición se ejecutan en ese trabajador; la pintura de los
widgets se ejecuta en `macdock-dock-ui`.
Véase [el informe de atribución](INFORME-CIERRE-V32.md#d-dónde-se-gasta-la-cpu-de-vivo).

En la evaluación v30 se mantuvo un solo trabajador para cristal y se
estudió un intervalo global en él. El agrupador puede esperar antes de
inspeccionar solicitudes urgentes. Véase [el análisis v30](INFORME-CIERRE-V30.md#7-liquid-glass).

En v31, al esperar el plazo de una captura normal el trabajador puede
recibir solicitudes nuevas. Una primera muestra o un cambio de región,
óptica o fondo avisado se antepone al trabajo normal. Se contabilizan
los inicios de las últimas cuatro capturas en una ventana de un
segundo. La espera de la toma normal se cuenta desde su inicio; el
sondeo en fondo fijo conserva el retroceso adaptativo.

## Bandeja en la ronda v27

Dock y barra superior comparten el trabajador MTA. La apertura y
la conciliación seleccionan ventanas de Explorer visibles, del
monitor del ancla, sin ocultación de DWM y con un rectángulo válido.
Al cambiar de pantalla se invalida la generación anterior. Al pulsar
en otro monitor durante una operación, una respuesta anterior deja
paso a la intención nueva y no reemplaza la ventana del monitor actual.
No se elige una ventana de otro monitor si el monitor solicitado
carece de desbordamiento.

El controlador vence la solicitud a los cinco segundos. El trabajador
limita a cuatro segundos la confirmación visual posterior a `Invoke`,
siempre que la llamada COM haya retornado. Un proveedor que no
retorne puede dejar ocupado al trabajador de forma indefinida: no
se fuerza la salida del hilo ni se duplica la solicitud. La UI vuelve
a conciliar cuando llega la respuesta tardía. La bandeja de Windows,
si está disponible, sigue siendo la alternativa manual.

## Integraciones de v20

- `TaskbarRuntime` posee un controlador de bandeja para ambos puntos de
  entrada. El trabajador perezoso usa un MTA y una cola acotada; los
  elementos COM se vuelven a consultar y no atraviesan el canal.
  El controlador confirma por ventana observada, no por el HRESULT de
  `Invoke`. La identidad UIA conservada contiene solo valores, no
  interfaces COM. La restauración de estilos sigue usando `taskbar.marker`.
- Finder enumera por lotes, cancela el receptor anterior y usa la misma
  función de lectura para la búsqueda. La barra de Galería comparte
  la selección y el desplazamiento de la lista. La llamada de renombrado
  no pide reemplazo; el destino sigue protegido si aparece concurrentemente.
- `macdock-menubar`, `macdock-spotlight` y `macdock-quicklook` son crates
  sin consumidor; sus ventanas de producto residen en `macdock-app`.
- El inventario de FFI de esta ronda está en
  `%TEMP%\opencode\v20\ffi-fuera-native.csv`. Los bloques de app en
  `crash_stack.rs` registran el fallo y deben respetar el ciclo de vida
  del manejador. El tono de `mixer.rs` es de arnés: el cliente, el búfer
  y el volumen corresponden a la sesión de prueba propia. No se
  trasladaron esos bloques sin una necesidad de ownership demostrada.

## Grafo histórico (`f4c4760`)

## Crates (15) y dependencias reales

```
app ──► dock, island, menubar*, launcher*, finder, spotlight*, quicklook*,
        control-center*, battery, media, installer, core
        (* solo tokens/modelo; sin ventana integrada todavía)
componentes ──► render ──► native
componentes ──► core
core ──► (sin dependencias Win32; solo std)
native ──► std + extern "system" propios + crate `windows` 0.62 (COM/DWM/consola)
```

Capas: `core` (config, geometría, modelos puros, validaciones sin Win32) →
`native` (único crate con `unsafe`: Win32, GDI+, COM, Shell, registro,
energía, Bluetooth, audio, DPI/monitores) → `render` (canvas GDI+ plano,
`Ui.RoundPath`, texto Inter) → componentes (`app` contiene hoy las ventanas
del Dock/Isla/Finder/popup; el resto está en crates modelo) → `app`
(arranque, CLI, eventos, apagado).

## Reglas de ownership de la base histórica

- Un único token GDI+ por proceso (`OnceLock` en `macdock-render`), nunca
  apagado entre lienzos (dejaría colgando la colección de fuentes).
- `BitmapImage` conserva copia propia de píxeles cuando nace de Scan0
  (GDI+ referencia el buffer del llamador); los bitmaps de trabajo se
  crean asignados (`scan0=NULL`) como en .NET.
- Handles opacos con `Drop` (brushes, plumas, rutas, fuentes, bitmaps,
  gráficos, DCs, hilos de hook). `unsafe` solo en `macdock-native`
  (verificado: cero bloques `unsafe` en los otros 14 crates).
- Sin `Arc<Mutex<T>>` salvo concurrencia real (hooks en hilo propio con
  canal acotado; servicios bajo demanda con `OnceLock`).
- Errores: `Option`/`bool` en bordes FFI mínimos y `Result` en parsers
  puros con contexto; sin `unwrap()` en rutas normales de `app` (hay
  `expect` solo en pruebas y en invariantes de ventana ya validados).

## Notas de la Ola A

- Caché de iconos del Dock: **LRU acotada a 1 MiB** (`IconCache` en
  `dock_window.rs`); una sola fuente premultiplicada por icono (128 px),
  escalado bicúbico bajo demanda por paso de 4 px. Tras barrer la lupa:
  40 entradas / 1.023.424 B (verificado en el banco).
- Ventanas opacas sin `WS_EX_LAYERED` (`LayeredWindow::create_opaque` en
  `native/window.rs`) para la pila: su `WM_PAINT` dibuja directo sobre el
  DC de la ventana porque el ClearType de GDI+ **no** produce franjas
  subpíxel sobre DIB (verificado con sondas en DIBSection, bitmap GDI+ y
  DDB: gris en todos; retiradas tras medir). La pila original es un
  formulario opaco con `DoubleBuffered`.
- Banco continuo de fotogramas: `MACDOCK_TEST_DOCK_BENCH_MS` (barrido
  triangular guionizado). Comparativa opt s/z/3 en REPORT.md.
- Fuentes cacheadas por lienzo (`Canvas.fonts`, misma familia+estilo+
  tamaño reutilizados; el original reutiliza `Font` por cubeta).
- Auto-ocultamiento por deslizamiento + pantalla completa y esquinas
  calientes en el bucle del Dock (despertares de 120 ms solo si hay
  algo que vigilar, como el timer `edge` del original).
- Menú contextual y pila como ventanas opacas con `WM_PAINT` directo;
  arrastre OLE con `IDataObject` manual en `macdock-native::ole`
  (único `unsafe` nuevo, aislado en native con su SAFETY).

## Lagunas conocidas (Paso 0 + Ola 0)

- Runtime real conectado solo para el Dock (`run_dock_window` con bucle
  bloqueante, `--exit`/`--trim`/`--finder`/`--spotlight` por mensajes);
  MenuBar e Isla se integran en Olas B/C. Las demás ventanas siguen en
  arneses `MACDOCK_TEST_*`.
- Fuentes: `draw_text` crea familia+fuente por llamada (churn de heap;
  pendiente caché por lienzo, ver RUST-MEMORIA.md).
- `cargo-bloat` instalado (atribución pobre con LTO fat: «Unknown» 73 %);
  `cargo-udeps` instalado pero exige nightly (ausente): análisis de
  dependencias queda NO VERIFICADO por esa vía (auditado a mano/clippy:
  retiradas las deps sin uso `macdock-spotlight` y
  `macdock-control-center` de `macdock-app` hasta Olas F/D).
- Perfil release: `opt-level="s"`, `lto="fat"`, `codegen-units=1`,
  `strip`, `panic="abort"` → exe 949.248 B (antes 1.330.176 B con opt 3/thin).
- MSVC NO VERIFICADO: no hay `link.exe` en esta máquina; se compila con
  GNU (`+stable-x86_64-pc-windows-gnu`) y no se declara MSVC validado.
