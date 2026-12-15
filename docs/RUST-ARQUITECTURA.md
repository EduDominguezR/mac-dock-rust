# RUST-ARQUITECTURA — Estado y grafo (base `f4c4760`)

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

## Reglas de ownership en vigor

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
