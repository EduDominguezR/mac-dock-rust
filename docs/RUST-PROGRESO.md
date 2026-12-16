# RUST-PROGRESO — Estado de las olas (persistencia entre contextos)

Actualizado tras cada commit. Leer junto a RUST-DECISIONES.md,
RUST-PARITY.md, RUST-MEMORIA.md y REPORT.md. Espacio libre al inicio
del turno nocturno: 10.404.405.248 B.

| Ola | Estado | Commit | Última medición clave | Siguiente acción |
|---|---|---|---|---|
| Paso 0 | HECHA | `0c0566e` | src/*.cs 39/39 idénticos a mac-os-main | — |
| Ola 0 (runtime) | HECHA | `0c0566e` | smoke OK | — |
| Puerta visual Dock | HECHA | `f4c4760` | reposo/lupa OK | — |
| Ola A (Dock completo) | HECHA | `210cf61`+`63ce88b` | LRU 1 MiB; pila OLE | — |
| Correctivo pre-C (T1) | HECHA | `365670b` | Piso: Dock 12,75 / +Isla 13,31 / tras ciclo 13,21; **puerta completa verde** (pila 0,865 %); 124 tests | Regresión cerrada en T0 |
| T0 v5 (regresión memoria) | HECHA | (este commit) | Bisección: salto en 63ce88b (frame_scratch). Dock 9,75 / BASE 11,04 (3×60 s). Puerta visual NO VERIFICADA en su corrida (sesión bloqueada) | Repetir puerta en T1 con sesión activa |
| Ola B (Isla) | PARCIAL | `0f2f413` | Compacta idéntica; Hoy layout exacto; Isla +0,56 MiB | GSMTC/carátulas/ecualizador/arrastre/mirada/volumen/microinteracciones/mov. reducido → T5 (Ola H) |
| Ola C (MenuBar, parte de T2) | PARCIAL | `1463985` | BASE 13,61 MiB; franja 2,45 % (AA bordes) | Clics Centro/bandeja/Launcher → T4/T7 |
| BatteryHub runtime (T2) | PARCIAL | (este commit) | Popup BH1 en runtime verificado en vivo (Esc cierra, salida 0) | Cajón de dispositivos → T4; datos reales según hardware |
| Post-T0 (banco + palancas + puerta anti-regresión) | HECHA | (este commit) | Banco: p50 5,71/p95 7,07 (sin regresión vs pre-T0); BASE 11,15 MiB; puerta anti-regresión ≤+0,10/tarea | — |
| T1 v5 (puertas pendientes) | PARCIAL | (este commit) | Puerta Dock OK post-T0; BH1 refresco 2 s hecho; MenuBar 2,45 % e Isla expandida numéricos pendientes (ver PUERTAS-PENDIENTES.md) | Cerrar numéricos cuando el fondo esté estático; después T2/K0 |
| T2 = Ola K0 (experimento cristal) | HECHA | (este commit) | Ligera: 16 ms/update, +0,3–1,2 MiB, fidelidad 0,61 %, WDA excluye. GPU: +19,3 MiB dispositivo, fidelidad 0,00 %, WDA excluye. Decisión: ligera por defecto, GPU opcional OFF | Producción del Live en T9/K con captura DIB directa y carga diferida de DLLs |
| T3/T4 = Ola D (Centro) | PARCIAL | (este commit) | Clásico 3,111 % (interior 2,329 %); Cápsulas 70,7 % (cristal trasero real); SSID/radios/brillo 45 % en vivo; BASE 11,42 MiB (frío 12,46) | GSMTC de T5 baja la tarjeta de medios; cristal Live en T9/K; repetir puertas |
| T5 = Ola H (servicios + Isla) | PARCIAL | (este commit) | GSMTC único + fallback audible en Centro e Isla; puerta clásica 3,082 % (medios 5,665 % dependiente del vivo); BASE 12,6 MiB (1×60 s frío) | Ecualizador/letras/compacta de música pendientes; cristal Live en T9/K; AppNap hecho (frenado sin verificar en batería) |
| T6 = Ola E (Finder completo) | PARCIAL | (este commit) | Foco real + ratón/teclado/OLE/drop/Quick Look verificados en vivo (sidebar, F2 en disco, QL con Espacio); arnés exit 0 | Menús contextuales, etiquetas, visores COM QL (T7); puerta numérica pendiente |
| T7 = Ola F (Spotlight/QuickLook/Launcher) | PARCIAL | (este commit) | Spotlight calc/apps/ajustes en vivo; Launcher cuadrícula buscable; QL con visor COM (PDF real); foco con AttachThreadInput | Categorías/anclados UWP del Launcher, buscador web, botón Abrir con; puertas numéricas; verificar fila de archivos Spotlight con scroll |
| T8 = Ola G (Ajustes) | PARCIAL | (este commit) | 13 secciones enlazadas a Config; persistencia medida (Magnification=2.5, ReserveSpace 0→1); energía con confirmación (backend real); buscador con Resultados verificado en vivo | Radios con vista previa, Windows solo lectura, aplicación en caliente completa |
| T9 = Ola I (instalador seco) | PARCIAL | (este commit) | `--install`/`--uninstall` en seco: guarda con --datos exit 1; planes exit 0 sin crear nada | Ejecutable real nunca en pruebas; AdminRestart sin portar |
| T10 = Olas K-O (Live/Music/Volumen/Widgets) | PARCIAL | (este commit) | Cristal ligero en el Lanzador; volumen por app verificado (OpenCode 100%, brave 46%); letras en Isla (sin verificar en vivo) | Cristal del Dock/Isla en vivo, GPU; verificar letras con una pista real |
| T11 = Ola J/P (integración final) | PARCIAL | (este commit docs) | Puerta Dock OK (0,320/0,868/0,448/0,838); 60 ciclos sin fuga; BASE 9,48 MiB tras HeapCompact post-precarga | Cristal Live del Dock; puertas numéricas pendientes (Centro/Cápsulas/MenuBar/Isla); letras en vivo |

Puertas vigentes: Dock reposo 0,320 % / lupa 0,868 % / vista 0,448 % /
pila 0,838 % (todas OK, tol ±3; corrida final). Isla compacta 0,0 % en cápsula.
MenuBar 2,45 % (residuo AA). Centro clásico 3,082 % / Cápsulas 70,7 % (ver PUERTAS-PENDIENTES.md). Lanzador con índice alfabético y cabeceras de grupo (tests; captura en vivo bloqueada por BMP negro) y apertura con un clic (sin verificar en vivo); Quick Look con texto desplazable (tests); Finder con columnas, galería, menú contextual y F2 en columnas, geometría/barra superior, barra de filtros/búsqueda avanzada y menú/arrastre de favoritos de la barra lateral alineados con el juez; Ajustes con radios verticales para elecciones de 2–4 opciones y «Tema de la isla» con tres baldosas de vista previa (Claro/Oscuro/Automático; tests). Ajustes «Windows y energía» con motor `WindowsTuning` (respaldo atómico/rollback, backend falso), backend nativo powrprof/HKCU sin `unsafe` fuera de `macdock-native`, editor numérico/elecciones, Aplicar/Restaurar con confirmación y 12 enlaces de Preferencias (tests; sin captura ni escrituras reales). Tests: 189. Exe: 1.526.272 B (CB2BF241…FAE4A2A). Dedup de `Program.Log` (30 en 60 s, duplicado 5 s) con formato/rotación de `error.log` probados. BatteryHub con refresco periódico de 5 min gated por `SyncBatteryRefresh`, plazo PnP interno de 2 s y propagación a la Isla (tests puros) y debounce de reconexión de 1,5 s ante WM_DEVICECHANGE (test puro); ecualizador real con PeakMeter (IAudioMeterInformation) en el panel Música expandido (tests del trabajador y de las barras; sin música en vivo en pruebas) y pastilla compacta con música (`PresentMedia`: barras, carátula con resplandor, reloj/ojos; tests puros) y letras compactas `PresentLyrics` con karaoke por palabras (tests puros) y trabajadores de volumen/brillo de 50 ms con setter de panel WMI (test puro del coalescer; hardware sin tocar en pruebas); marcador gamma v2 con restauración al arranque/salida/pánico (test puro de marcador); menú de escritorio Mac (`DesktopMenuAt` + ShellMenu invocable) tras gancho de ratón conmutado por `DesktopMenu` (tests puros; sin clic real en pruebas). Siguiente acción: puertas numéricas pendientes; AppNap portado.

Memoria BASE (Dock+MenuBar+Isla compacta, 3×60 s): **10,23 MiB** con
K0 (techo anti-regresión vigente: 11,15 MiB; ver RUST-MEMORIA.md).
GPU en reposo: 0 (sin dispositivo D3D creado). BASE vigente (16/12/2026, exe B01BF360…9ACA): **7,67 MiB** (3×60 s, Dock+MenuBar+Isla compacta) — objetivo ≤10 MiB cumplido; techo anti-regresión vigente 7,77 MiB (ver RUST-MEMORIA.md).
