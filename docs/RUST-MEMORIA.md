# RUST-MEMORIA — Presupuesto y desglose de memoria (MacDock Rust)

Commit base: `f4c4760` (puerta visual del Dock). Fecha de medición: 14/12/2026.
Magnitud oficial: **Private Bytes** (`tools/medir.ps1`, agregado de todos los
procesos `MacDock`, mediana 3×60 s). Working Set solo como dato.
Objetivo final (Ola C en adelante): ≤10.485.760 B (10 MiB) con Dock + MenuBar
+ Isla compacta activos y sin ventanas auxiliares abiertas.

## Mediciones (release, 1 proceso, --datos en %TEMP%)

| Estado | Private | WS | WS privado | CPU | Handles | GDI/USER | Hilos |
|---|---:|---:|---:|---:|---:|---:|---:|
| A. Base del proceso (arnés idle, ventana oculta 1×1, sin lienzo del Dock) | 1,47 MiB | 8,72 MiB | 1,47 MiB | 0,000 % | 119 | 2/3 | 2 |
| B. Ventana del Dock quieta (hold, cursor real) | **10,05 MiB** | 32,25 MiB | 10,05 MiB | 0,000 % | 330 | 46/7 | 2–7 |
| Δ Dock (B−A) | **≈8,58 MiB** | | | | +211 | +44/+4 | |

Defender: exe temporal escaneado con `Start-MpScan` sin detecciones nuevas
antes de ejecutar. El 60 ciclos de lupa sobre B quedó plano (ver REPORT.md).

**Runtime real (Ola 0, mismo exe release por la vía normal, datos vacíos
sin Apps ancladas): Private mediana 8,56 MiB** (8,43–8,59), WS 28,33 MiB,
WS privado 8,56 MiB, CPU 0,000 %, handles 324, GDI/USER 46/7. Tras
`--trim`: 8,36 MiB (−0,20 MiB: cachés de iconos vacías). Con los 13 iconos
de la puerta el arnés B da 10,05 MiB: la diferencia son los píxeles
fuente de iconos retenidos (~0,8 MiB) y la caché caliente posterior al
primer pintado. El objetivo ≤10 MiB agregado rige desde la Ola C.

## Línea base realista (Oficial) y cuotas

Configuración de referencia (la de `tools\visual-diff.ps1`): `IconSize=48`,
`Magnification=1.8`, `Magnify=1`, `AutoHide=0`, `HideTaskbar=0`, `MenuBar=0`,
`Isla=0`, `AutoTheme=0`, `LanzadorEnDock=1`, `InicioEnDock=1`,
`PerifericosDock=0`, `BarraMinima=0`; 13 elementos (Inicio, Lanzador,
Explorador, Bloc de notas, Calculadora, Edge, Brave, terminal, separador,
reloj, Escritorio, Descargas, Papelera y transitorias en curso).

| Medición (runtime, datos de puerta) | Private mediana |
|---|---:|
| Antes de la LRU (reposo) | 11,07 MiB |
| Tras LRU 1 MiB (reposo) | **10,00 MiB** |
| Tras barrer la lupa (caché llena: 40 entradas / 1.023.424 B) | 11,29 MiB (muestra única) |

Cuotas por componente (incremental medido sobre la base idle de 1,47 MiB;
si una ola excede su cuota se optimiza antes de cerrar):

| Componente | Cuota incremental | Medido |
|---|---:|---:|
| Dock (ventana + iconos + cachés) | ≤9,6 MiB en reposo; caché acotada a 1 MiB | 8,53 MiB en reposo (10,00−1,47); 9,82 tras barrido (11,29−1,47) |
| MenuBar | ≤0,75 MiB (Ola C) | pendiente de integrar |
| Isla compacta | ≤0,75 MiB (Ola B) | pendiente de integrar |
| Resto de servicios al arrancar | ≤1,5 MiB | incluido en la base/Dock hoy |

## Desglose estimado del Δ Dock (≈8,58 MiB) — ESTIMADO, no medido por componente

| Pieza | Tamaño | Base |
|---|---:|---|
| DIBSection del Dock (1302×193×4) | 0,96 MiB exactos | 1.005.144 B |
| Píxeles fuente de iconos retenidos (13 × 128×128×4 en `Vec<u32>`) | ≈0,82 MiB | `shell_icon` 128 px |
| Caché de iconos preescalados GDI+ (~13 × paso²×4) | ≈0,2 MiB | paso ≈60–108 px |
| Colección Inter privada + caché de rasterización de fuentes | 0,2–0,5 MiB (estimado) | 3 TTF embebidos + glifos usados |
| Heap retenido por churn (fuentes/brushes/plumas/rutas creados y liberados por fotograma; páginas de heap ya comprometidas no vuelven al SO) | **resto, estimado 3–5 MiB** | `draw_text` crea fuente por llamada; el fondo crea pinceles/plumas por fotograma |
| COM/Shell (extracción de iconos, recién liberado pero retenido en pools ole32) | 0,5–1,5 MiB (estimado) | lección PERF5 del original |
| Pilas de hilos y DCs GDI/GDI+ | 0,2–0,5 MiB (estimado) | |

Es decir: el coste irreducible visible (DIB + iconos) es ≈2 MiB; el resto
es retención de heap por churn y pools COM. La palanca principal no es
recortar features sino **dejar de asignar por fotograma** (cachés de
fuentes/pinceles/rutas en el lienzo) y liberar al cerrar (`--trim`).

## Presupuesto por componente (objetivo, a corregir con mediciones)

| Componente | Presupuesto |
|---|---:|
| Runtime y estado global (base medida A: 1,47 MiB) | 1,5 MiB |
| Dock | 3,0 MiB (hoy ≈10,05 total con base; reducir churn) |
| MenuBar | 0,75 MiB |
| Isla compacta | 0,75 MiB |
| Renderizado/servicios/cachés | 2,5 MiB |
| Margen | 1,5 MiB |
| **Total** | **10 MiB** |

Ventana auxiliar abierta: objetivo inicial ≤16 MiB total; al cerrar debe
volver al presupuesto de reposo (liberar superficies y cachés).

## Piso de memoria (etapas, release, mediana 3×30 s salvo d)

| Etapa | Private | Δ |
|---|---:|---:|
| (a) Vacío: solo bucle de mensajes | 1,39 MiB | — |
| (b) + GDI+ (token + lienzo 1×1 + fuente) | 2,22 MiB | +0,83 |
| (c) + ventana en capa 1302×193 | 2,57 MiB | +0,35 |
| (d) Dock real con 13 iconos (reposo limpio) | 10,00 MiB | +7,43 |
| (d) Tras abrir/cerrar vista previa y menú y barrer | ≈14,2–14,5 MiB | retención de heap |
| (e) Dock + Isla=1 tras expandir/contraer (3×60 s) | 13,08 MiB | retención de heap incl. superficie de la Isla |

Irreducible: (a)+(b) ≈2,2 MiB de runtime+GDI+; la superficie del Dock
es 0,96 MiB teóricos (en (c) solo se comprometen ~0,35 MiB de páginas
tocadas). El salto (d−c) son fuentes de iconos (~0,6 MiB), cachés
(~0,2 MiB en reposo), la colección de fuentes y, sobre todo, la
**retención de heap** del pico de arranque (bitmapas transitorios de
fondo/tapas, COM de iconos): tras interactuar el Private sube a
~14,3 MiB y ni la expiración de la caché de iconos a los 10 s lo baja
(14,29→14,22 MiB medido: las páginas de heap/GDI+ no vuelven al SO).

**Veredicto ≤10 MiB agregados: NO alcanzable** con funcionalidad
completa a 125 % y 13 iconos: piso (c) 2,57 + contenido del Dock
≈7,4 (reposo) ≈ 10,0 ya sin MenuBar ni Isla; sumando sus cuotas
(~0,6 + ~0,5 MiB) el total esperado es **≈11,0–11,3 MiB** en reposo
limpio (más la retención tras interactuar). Recortar hasta 10 MiB
exigiría bajar el contenido del Dock ~1 MiB (p. ej. fuentes de iconos
a 96 px, con riesgo visual en la lupa a 108 px) o eliminar heap de
arranque; se deja como palanca futura, no como recorte ahora.

Cuotas revisadas (incremental sobre la base, a medir al integrar):
MenuBar ≤0,6 MiB, Isla compacta ≤0,5 MiB, Dock ≤9,6 MiB en reposo
limpio (hoy cumplida: 10,00−1,47=8,53 sobre la base idle).

## NO VERIFICADO / pendiente

- Desglose por componente medido directamente (ETW/heap snapshot): no
  hecho; la tabla superior mezcla medidas A/B con tamaños teóricos.
- Efecto de `--trim` (vaciar cachés) sobre Private: se medirá con el
  runtime de la Ola 0.
- Repo completo (Dock+MenuBar+Isla+servicios) en reposo: la Isla ya está
  integrada (Ola B; (e) arriba incluye retención tras expandir, no es el
  reposo limpio); la MenuBar sigue pendiente y el ≤10 MiB agregado rige
  desde el cierre de la Ola C.
- Windows 10, multimonitor y DPI mixto: NO VERIFICADO.
