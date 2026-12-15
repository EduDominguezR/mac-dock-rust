# INFORME-NOCTURNO — Resumen acumulado de la ejecución autónoma

Espacio libre inicial (turno nocturno): 10.404.405.248 B. Se actualiza
tras cada ola. Lo no medido o no probado es NO VERIFICADO.

## Estado al iniciar el turno nocturno (Paso 0)

- Commits previos: `1463985` (Ola C) ← `365670b` (correctivo pre-C) ←
  `0f2f413` (Ola B) ← `63ce88b` (Ola A completa) ← `210cf61` (Ola A).
- Paso 0: fmt/clippy -D warnings/test (126) en verde; `src/*.cs`
  39/39 idénticos por SHA-256 a `mac-os-main\src`; árbol limpio.
- Puertas vigentes: Dock reposo 0,320 % / lupa 0,868 % / vista 0,497 % /
  pila 0,865 % (OK); Isla compacta 0,0 %; MenuBar 2,45 % (AA).
- BASE medido: 13,61 MiB (Dock 12,75 + Isla 0,56 + MenuBar 0,30).

## Cierre T2 — BatteryHub en runtime (este commit)

- Módulos: `app/battery_popup.rs` gana `run_battery_popup_window`
  (ventana interactiva: clic en fila selecciona, rueda desplaza,
  flechas/AvPag/RePag/Inicio/Fin/Esc por teclado si Windows concede el
  foco, clic fuera cierra). Integrada en el Dock: clic en «Periféricos»
  y menú «Ver periféricos» la abren; anclada sobre el anillo del Dock.
- Verificado en vivo (arnés con entradas sintéticas): la ventana se
  abre («Periféricos / Ratón de prueba 66 % · Cargando», anillo con
  rayo), Esc la cierra y el proceso sale 0. Con periféricos reales
  depende del hardware presente (sin Bluetooth en esta máquina: el
  anillo no aparece en el Dock y el popup muestra la lista real leída
  por PnP en el arranque).
- Pendiente de T2/Ola D: cajón de dispositivos al pulsar un anillo en
  el Centro; refresco periódico de lecturas (hoy: snapshot del arranque,
  como el anillo del Dock).
- Números: exe 986.624 B (SHA-256 ECD9D8C3…); tests 126; smoke OK;
  almacenamiento: target borrado tras la Ola C (1.130.310.659 B) y en
  este cierre (ver RUST-DECISIONES.md).

## NO VERIFICADO acumulado

- DPI 150 %, Windows 10, multimonitor, MSVC (sin link.exe en esta máquina).
- Isla: Sistema expandida contra el portable; música real (GSMTC, Ola H/T5).
- MenuBar: puerta a ≤1 % (residuo AA 2,45 %); clics Centro/bandeja (Olas D/F/G).
- BatteryHub con hardware real; cambios de contexto/s (sin PDH en esta máquina).
- Reproductores reales (Spotify/navegadores) para música/volumen (Olas L/M):
  solo observación pasiva; pruebas con sesiones propias (`MACDOCK_TEST_*`).

## T0 (v5) — Regresión de memoria atribuida y recuperada (este commit)

- Bisección con worktree (misma config de puerta): 210cf61 = 10,01 →
  **63ce88b = 12,96** → 0f2f413 = 12,89 → 365670b = 13,13 →
  1463985 = 12,88 → 3380a13 = 12,89 MiB. Causa: `frame_scratch`
  retenido (+`caps_scratch`) introducidos en «Ola A completa».
- Palancas (tabla completa en RUST-MEMORIA.md): liberar frame por
  fotograma −2,84; tapas sin retener −0,13; HeapCompact −0,06;
  temporal MenuBar persistente BASE −0,62. Revertidas: fuentes de
  iconos sueltas (+0,19), LFH (+1,20), caché de pinceles (+0,26),
  iconos 96 px (+1,20). Columna LockBits neutra (queda).
- Confirmación 3×60 s: Dock **9,75**, Dock+Isla **10,25**, **BASE
  11,04 MiB** (objetivo ≤10 incumplido por ~1,0 MiB difuso; sin
  relajarlo). GDI 46, handles ~330, CPU 0 %, GPU 0 (sin D3D).
  `contextos.ps1` → `QueryProcessCycleTime`: 0 ciclos en reposo.
- Puerta visual tras T0: **NO VERIFICADA** (sesión bloqueada durante
  las capturas; escritorio pelado en ambos lados). Las palancas no
  cambian píxeles; última corrida válida (pre-T0) verde completa.
- Exe 987.136 B (E5F312E6…), tests 126, smoke OK.

## Siguiente paso

T1 v5: repetir la puerta Dock con la sesión activa; MenuBar ≤1 %;
puerta Sistema de la Isla; BH1 con refresco por plazo de 2 s. Después
T2/K0 (experimento del cristal).
