# PUERTAS-PENDIENTES — Puertas visuales sin corrida válida

Una puerta solo cuenta con la sesión activa: `tools/visual-diff.ps1`
comprueba `OpenInputDesktop` y que el primer plano no sea `LockApp` ni
`LogonUI` al empezar, y aborta con código 2 («PUERTA NO VERIFICADA
(sesión no activa)») sin reintentar. Esta lista se ejecuta junta en
cuanto haya una sesión activa; ninguna tarea con puerta pendiente se
cierra como HECHA (queda PARCIAL con la puerta como último paso).

Comando único de la puerta del Dock (reposo/lupa/vista/pila):

```powershell
cargo +stable-x86_64-pc-windows-gnu build -p macdock-app --manifest-path rust\Cargo.toml
powershell -ExecutionPolicy Bypass -File tools\visual-diff.ps1
```

## Pendientes registradas

| Puerta | Comando | Motivo de la última corrida inválida |
|---|---|---|
| ~~Dock (reposo/lupa/vista/pila) tras T0~~ | `cargo build` + `toolsisual-diff.ps1` | **OK con el código final** (reposo 0,320 % / lupa 0,868 % / vista 0,448 % / pila 0,838 %). Una corrida intermedia falló por fondo cambiante entre capturas (chat en movimiento) y se repitió quieta. |
| ~~Dock (reposo/lupa/vista/pila) tras corrección del cursor guionizado~~ | `cargo build` + `tools\visual-diff.ps1` | **OK completa con sesión activa** (tol ±3): reposo 0,322 % / lupa **0,972 %** (alerta >0,95 %, registrada: AA de bordes de iconos y tooltip en captura de 1189×217 a 125 %) / vista 0,513 % / pila 0,899 %. `docs/img/rust-vs-original` actualizado con esta corrida. |
| Isla expandida — panel Hoy | Captura física sobre la Isla expandida contra el portable (`MACDOCK_TEST_CAPTURE_RECT` del binario Rust para ambos lados, clics reales) | Contenido y disposición idénticos; diff numérico (56 % en caja, 37 % sin la banda de la hora) contaminado por segundos, desplazamiento de ~2 px de la caja y fondo traslúcido cambiante. Sin ≤1 % limpio. |
| Isla expandida — panel Sistema | Igual que Hoy, flecha derecha alcanzada en AMBOS lados con ratón real | Contenido idéntico (CPU/Memoria, formatos «N%»); diff numérico por valores instantáneos (7 % vs 6 %), desplazamiento ~2 px y fondo. Sin ≤1 % limpio. |
| Isla expandida — panel Dispositivos | Igual que Hoy con ≥1 periférico Bluetooth real | Sin hardware en esta máquina; el arnés con sintéticos sí lo muestra (Isla PARCIAL). |
| MenuBar (franja completa) | Medición física 1920×40 contra el portable (protocolo de la Ola C) | **2,031 %** en captura de 40 px (mapa por segmentos: título 11,6 %, resto ≤1 % y gran parte 0,0 %). Composición corregida (directo sobre superficie + PixelOffsetHighQuality); residuo = AA del título DIB vs PArgb. Sin ≤1 % limpio. |
| Centro clásico (T3/Ola D, actualizada tras T5) | Clic real en CC con sesión activa; captura física 432×560 (1480,30) contra el portable, mismo config/tema | **Corrida válida tras T5: 3,082 %** (interior 2,296 %; sin medios 1,705 %; banda de medios 5,665 %). Rellenos idénticos; residuo: AA del texto y contenido vivo de la pista (distinto entre capturas). Repetir sin medios en reproducción para el ≤1 %. |
| Centro Cápsulas (T3/Ola D, cristal vivo K) | Clic real en CC con sesión activa; captura física 432×560 (1480,30) contra el portable, mismo config/tema | **Corrida válida tras K: 80,98 %** (antes 70,65 % en Static). El cristal vivo replica `BlurGlassInto`+`GlassVeil`+`GlassTone` del juez, pero el tono por pieza depende del fondo vivo en el instante de cada captura (secs entre una y otra): inestable por contenido, no por mecanismo. Sin ≤1 % limpio en escritorio animado. |
| Finder (T6/Ola E) | Captura física contra el formulario WinForms del portable con la misma carpeta/tema | Sin corrida numérica: el cromo difiere (ventana en capa propia frente a Form). Evidencia funcional en vivo sí hay (barra lateral, F2, Quick Look); la puerta numérica queda para la integración final. |
| Spotlight (T7/Ola F) | Captura física contra el portable con la misma consulta/tema | Verificada funcionalmente en vivo (calc, apps, ajustes y **archivos tras scroll**, con `nota-importante.txt` seleccionada); sin puerta numérica todavía. |
| Launcher (T7/Ola F) | Captura física contra el portable | Verificado funcionalmente en vivo (cuadrícula/lista, apps UWP, filtro, pie perfil/Bloquear/Energía, menú Energía y confirmación cancelada con Esc, opciones vista/orden/ocultar y limpiar recientes, menú de celda con 5 filas cerrado con Esc); sin puerta numérica. |
| Launcher — índice alfabético y cabeceras de grupo | Captura física del Lanzador con datos temporales | Captura negra (0 píxeles no negros) en la sesión actual: sesión no activa/bloqueada. Verificado solo por test puro (`alphabet_groups_index_and_hit`); repetir captura con sesión activa. |
| Quick Look (T7/Ola F) | Captura física contra el portable | Verificado funcionalmente en vivo (texto, imagen, PDF por visor COM); sin puerta numérica. |
| Ajustes (T8/Ola G) | Captura física contra el portable | Verificada funcionalmente en vivo (secciones, persistencia medida en disco, confirmación de energía); sin puerta numérica contra el formulario WinForms todavía. |
| Ajustes — Windows y energía (este commit) | Captura física contra el portable con `--datos` temporal y backend falso/mock para escrituras | Sesión sin captura: solo tests puros/mock de layout, hit-test, Aplicar/Restaurar y enlaces; escrituras reales prohibidas en pruebas. Sin puerta numérica. |
| Barra de tareas (`HideTaskbar`, este commit) | Smoke de `build-rust.ps1` + captura de escritorio con y sin barra | Ocultado/restaurado real durante el smoke (ventana y `--exit` 0) sin captura ni comparacion visual; sin puerta numerica. |
| Bandeja del sistema (`ShowTray`, este commit) | Clic real en la bandeja de la MenuBar con sesion activa + captura del flyout | Sin corrida: el clic/Win+B/flyout no se ejecuto en pruebas; logica pura de posicion y fases con tests. Sin puerta numerica. |
| Q2 · Tick con ventanas propias abiertas | En sesión activa y con datos temporales, medir lupa sobre el Dock, cambio de minuto en la barra superior y animación de la Isla mientras cada ventana siga abierta. Comprobar conmutación y cierre del Dock desde cada ventana. Repetir 60 ciclos por ventana, con muestras de Private Bytes, handles, GDI y USER cada 10. | **NO VERIFICADA**. WTS informó sesión bloqueada durante Q1; faltan las pruebas de escritorio de esta tanda. |

### Alcance de los casos v11

- `TaskbarCreated` se dirige al HWND propio con la integración de sistema
  desactivada. Comprueba entrega y consumo del mensaje; la recuperación
  de la barra nueva se verifica por separado con backend falso. Reinicio
  de Explorer y bandeja real: **NO VERIFICADOS**.
- La prueba de Finder usa un archivo temporal y atributos simulados.
  Verifica que el lector no se invoca con marcadores offline, recall
  o reparse; el proveedor y la hidratación de OneDrive son
  **NO VERIFICADOS**.
- El caso Q2 repinta una superficie propia durante la bomba modal.
  Bandeja de Windows, cambio visible de minuto y lupa sobre el Dock
  real con cada ventana abierta siguen **NO VERIFICADOS**.
