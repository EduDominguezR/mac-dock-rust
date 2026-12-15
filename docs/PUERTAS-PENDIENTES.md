# PUERTAS-PENDIENTES — Puertas visuales sin corrida válida

Una puerta solo cuenta con la sesión activa: `tools/visual-diff.ps1`
comprueba `OpenInputDesktop` al empezar y aborta con código 2
(«PUERTA NO VERIFICADA (sesión no activa)») sin reintentar. Esta lista
se ejecuta junta en cuanto haya una sesión activa; ninguna tarea con
puerta pendiente se cierra como HECHA (queda PARCIAL con la puerta
como último paso).

Comando único de la puerta del Dock (reposo/lupa/vista/pila):

```powershell
cargo +stable-x86_64-pc-windows-gnu build -p macdock-app --manifest-path rust\Cargo.toml
powershell -ExecutionPolicy Bypass -File tools\visual-diff.ps1
```

## Pendientes registradas

| Puerta | Comando | Motivo de la última corrida inválida |
|---|---|---|
| ~~Dock (reposo/lupa/vista/pila) tras T0~~ | `cargo build` + `tools\visual-diff.ps1` | **Repetida con sesión activa: OK** (0,331/0,879/0,487/0,868 %). La primera repetición dio lupa 1,006 % por fondo cambiante. |
| Isla expandida — panel Hoy | Captura física sobre la Isla expandida contra el portable (`MACDOCK_TEST_CAPTURE_RECT` del binario Rust para ambos lados, clics reales) | Contenido y disposición idénticos; diff numérico (56 % en caja, 37 % sin la banda de la hora) contaminado por segundos, desplazamiento de ~2 px de la caja y fondo traslúcido cambiante. Sin ≤1 % limpio. |
| Isla expandida — panel Sistema | Igual que Hoy, flecha derecha alcanzada en AMBOS lados con ratón real | Contenido idéntico (CPU/Memoria, formatos «N%»); diff numérico por valores instantáneos (7 % vs 6 %), desplazamiento ~2 px y fondo. Sin ≤1 % limpio. |
| Isla expandida — panel Dispositivos | Igual que Hoy con ≥1 periférico Bluetooth real | Sin hardware en esta máquina; el arnés con sintéticos sí lo muestra (Isla PARCIAL). |
| MenuBar (franja completa) | Medición física 1920×34 contra el portable (protocolo de la Ola C) | Último valor 2,45 % (umbral 1 %): relleno y posiciones exactos; residuo de bordes AA app/título. Repetir tras cualquier cambio de superficie. |
| Centro (clásico y Cápsulas) | Puerta propia de la Ola D (T3) | Sin implementar aún. |
| Finder / Spotlight / Quick Look / Launcher / Ajustes | Puertas propias de T5–T7 | Ventanas de arnés sin comparador todavía. |
