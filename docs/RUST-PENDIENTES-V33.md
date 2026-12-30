# Registro de trabajo v33

Lectura adoptada: medir las cuatro animaciones en pantalla con ventanas
propias, corregir las causas sin interferir con otras aplicaciones y
publicar solo si el ejecutable exacto pasa las puertas.

| Fase | Estado |
|---|---|
| 0. Guardias | Entrada `6ab9ea3`; 43 105 267 712 B libres; 39 C# iguales al juez; 12 archivos publicados v32 cotejados. Defender activo, firmas `1.469.17.0`, diez IDs observados. |
| 1. Inventario | Windows: `SPI_GETCLIENTAREAANIMATION=0`, `SPI_GETANIMATION=0`, DWM activo, primario a 120 DPI. Ambos productos consultan el primer valor; el interruptor maestro viene desactivado. Los rangos de WinEvent de v32 solo subscriben primer plano, mostrar y ocultar. |
| 2. Reproducción | BitBlt en el v32 exacto confirmó minimizar, restaurar y cerrar, sin overlay. Captura a ≥60 muestras/s y lanzamiento completo: NO VERIFICADA. |
| 3. Corrección | `8ec634b`, NO VERIFICADA en pantalla. Reloj simulado: regresión reproducida y corrección aprobada en la suite normal. |
| 4. Fotogramas | NO VERIFICADA para v33: parada por Defender. |
| 5. Ajustes | Dependencia de Windows explicada; ensayo de persistencia compilado, ejecución NO VERIFICADA. |
| 6. Regresión | Suite normal: 439 aprobadas en 15 crates antes del último cambio de Ajustes. Con arnés y escritorio exacto: NO VERIFICADA tras la parada. |
| 7. Publicación | **DETENIDA**. v32 sigue publicada; no se compiló un candidato de entrega. |
| 8–9. Documentación e informe | [Informe A–K de cierre](INFORME-CIERRE-V33.md). |

**DETECTADO**: `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`
(`Trojan:Script/Wacatac.H!ml`) en el EXE extraído del portable
v32. Los artefactos publicados de v32 se tratan como señalados.
Evidencia en `%TEMP%\opencode\v33\parada-defender.json`.

TaskList y manifiestos de entrada: `%TEMP%\opencode\v33`.
Diez archivos de v32 respaldados y cotejados en
`%TEMP%\opencode\RUST-prev-v32`. SHA-256 del manifiesto:
`6B4906EF619AE8752AF79617F04F9639820D1047F698E6CBBE7BD36C9C462AC1`.
Guías sueltas respaldadas en `README-prev\v33-20261229-083320501`;
los ZIP originales están incluidos en el respaldo de v32.

## Ajustes y rutas de v32

`AnimVentanas=0` gobierna `AnimAbrirScale=1`, `AnimMinGenie=1` y
`AnimCerrarScale=1`. `AnimGenieVel` ausente usa 290 ms; 0, 1 y 2
seleccionan 500, 350 y 250 ms. `AnimApertura=0` es legado y solo
migra si falta la clave maestra. `VistaPrevia=1` gobierna las
miniaturas al pasar por el Dock, no la captura del motor. Ajustes
expone los interruptores y la velocidad en Animaciones.

| Acción | C# (`WindowAnimations.cs`, `Dock.cs`) | Rust v32 (`window_anims.rs`, `anim_engine.rs`, `dock_window.rs`) | Estado |
|---|---|---|---|
| Minimizar | `MINIMIZESTART`, captura del primer plano; Genie coseno con segmentos hacia icono, o escala/fundido hacia un destino alternativo. Valida `GetWindowPlacement` si ya está minimizada. | Espera el evento pero el registro no lo entrega. Si ya está minimizada, solo acepta una captura maximizada. No recibe el centro de icono del Dock. | Diferencias verificadas por inspección. |
| Restaurar | `MINIMIZEEND`; captura nueva en 120 ms; escala centrada 0,88→1, alfa 210→255, 200 ms, cuadrática saliente. | Motor de apertura compartido con `SHOW`; el registro omite `MINIMIZEEND`. | Diferencia verificada por inspección. |
| Cerrar | `HIDE` conserva la última captura; `DESTROY` confirma; escala 1→0,92 y fundido en 160 ms. | `HIDE` crea la previsualización y espera confirmación; `DESTROY` no está suscrito en este bucle. | Diferencia verificada por inspección. |
| Lanzar desde Dock | Rebote de icono hasta 1,6 s o hasta detectar ventana; `SHOW` anima su superficie. | Rebote cuando el lanzamiento tiene éxito; apertura mediante `SHOW` y el reloj de 200 ms. | Lanzamiento visible NO VERIFICADO. |

C# usa captura de pantalla o `PrintWindow` bajo sus guardas. Su
overlay es superior, sin activación ni entrada, y usa
`UpdateLayeredWindow`. Rust usa captura de pantalla y una ventana
por capas sin activación ni entrada; v32 no pide z-order superior
para el overlay. No se encontró supresión de la transición nativa
en la ruta de C# inspeccionada.

Rust omite el motor en Modo juego; también rechaza ventanas
ocultas, minimizadas al capturar, cloaked, sin ruta o sin título
de marco, no raíz, muy pequeñas y de pantalla completa no
maximizadas. No se requiere una miniatura DWM para este motor.
AutoHide no es una condición del motor v32. `ApplicationFrameWindow`
no se excluye por nombre; si la ruta del proceso no se puede leer
se omite, independientemente de su elevación. UWP, ventanas elevadas
y AutoHide en escritorio real: **NO VERIFICADA**.
