# Animaciones de MacDock Rust

Referencia de solo lectura: `src/`. La revisión distingue el efecto
visible del reloj que lo alimenta. Las duraciones son del código; no son
mediciones de fluidez o coste por fotograma.

| Efecto | Referencia C#: disparador, perfil e interrupción | Estado Rust antes de v4 | p50/p95/máx antes y después |
|---|---|---|---|
| Dock: lupa | `Dock.cs`, `FastTick`: entrar/salir; convergencia con constante de 60 ms, admite cambiar de destino. | Parcial: el interruptor de ventanas sustituía la preferencia de movimiento de Windows. | No medidos |
| Dock: seguimiento del puntero | `FastTick`: constante de 22 ms al pasar por iconos; en la entrada actualiza el origen. | Parcial: la posición inicial podía venir del hover anterior. | No medidos |
| Dock: rebote | `Bounce`: lanzamiento (1,6 s) o descarga nueva (0,9 s); termina si la app ya está abierta. | Parcial: dibujaba desplazamiento pero no pedía fotogramas solo por el rebote. | No medidos |
| Dock: ocultar/mostrar | `FastTick`: AutoHide, constante de 50 ms, nuevo destino desde la posición actual. | Parcial: interpolaba aun con movimiento reducido. | No medidos |
| Dock: alta, baja y orden | `RefreshRunning` recompone la lista; `DoLayout` recalcula posiciones. No se halló duración ni curva propia para alta/baja. | Reordenación directa; desplazamiento interpolado de alta/baja no se prescribe en esta revisión. | No aplica a alta/baja |
| Dock: arrastre | `OnMouseMove` mueve con el puntero; el soltado aplica el nuevo orden. | Implementado el arrastre directo; paridad visual pendiente. | No medidos |
| Pila y abanico | `StackPopup` desde el ancla; se revisó el disparador. | Ventana y disposición presentes. Cadencia y curva del abanico pendientes de cotejo. | No medidos |
| Punto de ejecución | `RefreshRunning` cambia el conjunto de ventanas; `Render` decide si dibuja el indicador. | Cambio discreto, corregida la actualización poscierre. | No aplica |
| Ventana: apertura | `WindowAnimations.cs`: evento de apertura/restauración; escala 0,88→1 y alfa 210→255, 200 ms cuadrática saliente. | Motor y prueba aislada; `on_event` no está conectado al Dock real. | No medidos en v4 |
| Ventana: cierre | Confirmación de destrucción; escala 1→0,92 y alfa 255→0, 160 ms cuadrática; cancela previsualización si vuelve a mostrarse. | Motor y prueba aislada; sin integración y sin comparación de interrupción. | No medidos en v4 |
| Ventana: minimizar/restaurar | Genie 250/290/350/500 ms, coseno; restauración con escala de apertura. `AnimVentanas` y `ClientAreaAnimation` condicionan el motor. | Solo motor/arnés. El original tampoco revierte todos los efectos en curso: varios caminos descartan la repetición. | No medidos en v4 |
| Centro: apertura/cierre | `CapsuleTick`: apertura 0,38→1 en 160 ms con `EaseOut`; cierre inmediato en el camino revisado. | Apertura directa; falta el fundido de Cápsulas. | No medidos |
| Centro: cajones/edición | Niveles de Cápsulas 140 ms, edición 220 ms amortiguados; la tarjeta Rust de Aplicaciones no tiene paridad directa de montaje. | Cambio de layout inmediato; falta cotejar transición por cajón antes de introducirla. | No medidos |
| Lanzador: apertura y cierre | `FadeTick`: 112 ms, cuadrática saliente; apertura también usa resorte (tope 250 ms), cierre por pérdida de foco es inmediato. | Aparición y cierre inmediatos en Rust. | No medidos |
| Lanzador: menú y arrastre | `LauncherSurface` programa altura de menú con `EaseOut` y vuelve al destino tras soltar. | Menú y orden presentes; asentamiento parcial. | No medidos |
| Finder | No se encontró un fundido propio en `Finder.cs`. | Abre y cierra directamente. | No aplica al efecto propio |
| Spotlight | El temporizador de 140 ms en `Spotlight.cs` es de búsqueda, no de aparición. | Abre y cierra directamente. | No aplica al efecto propio |
| Quick Look | `QuickLook.cs` muestra y descarga el contenido sin fundido propio identificado. | Abre y cierra directamente. | No aplica al efecto propio |
| Isla: tamaño y módulos | `Island.cs`: resorte reversible, cruce de panel 240 ms con coseno; detalle en `DYNAMIC-ISLAND-MOTION.md`. | Motor Rust con transiciones y movimiento reducido; paridad por módulo pendiente. | No medidos en v4 |
| Barra de menús | `MenuBar.cs`: los caminos revisados invocan el menú correspondiente. No se acreditó curva propia. | Menús presentes; paridad de transiciones pendiente. | No medidos |
| Widgets | Las ventanas adicionales de Rust no tienen equivalente directo de aparición en los archivos C# revisados. | Arrastre y ajuste existentes; sin animación nueva. | No aplica a paridad C# |
| Reproductor | El reproductor flotante es adicional de Rust. | Disco y progreso avanzan al reproducir. | No aplica a paridad C# |
| OSD | Efecto de desaparición por comparar entre las rutas de volumen del sistema y por aplicación. | HUD del sistema respeta movimiento reducido; OSD por aplicación requiere cotejo separado. | No medidos |

## Cambios v4 y límites de esta ronda

- El Dock comparte la interpolación de lupa, seguimiento y AutoHide.
  Aplica la preferencia de movimiento de Windows y AppNap en batería.
  El rebote por lanzamiento correcto o descarga alimenta el tick
  existente mientras dura; después se limpia su marca y deja de pedir
  fotogramas. El puntero quieto ya no mantiene activa la lupa asentada.
- Lanzador comparte el fundido de 112 ms. El cierre explícito parte
  del alfa visible; ceder el paso a otra ventana sigue siendo inmediato.
  El resorte de apertura y el asentamiento del menú no están portados.
- La prueba de curva, reversión, reposo y movimiento reducido pasó
  (`validar-rust-20261220-213001-724`). No mide el coste del render.

El motor externo de `anim_engine.rs` mantiene la captura síncrona y
`on_event` sin consumidor de producción; no se conectó al hilo de UI:
primero falta una captura cancelable con plazos, el ciclo de vida de
overlays probado con ventanas propias y un arnés que mida el camino
real sin tomar el control de aplicaciones del usuario. También faltan
la comparación de los cajones, la escala del Lanzador y el cotejo visual
del resto de la tabla. No hay p50/p95/máximo, CPU o memoria de 60
repeticiones comparables para v4. 60 Hz, 144 Hz y fluidez visual quedan
**NO VERIFICADOS**; dependen del arnés y del escritorio de validación.

## Continuación v5

`10d6248` usa el mismo cálculo de progreso en el fundido del Lanzador y
en los paneles de Isla. El plazo de Isla es monotónico y termina al
contraer, activar movimiento reducido o completar el cambio. Un segundo
desplazamiento toma como punto de partida la imagen visible. La política
común respeta `AnimVentanas`, `ClientAreaAnimation` y App Nap en batería.

El caso individual `Isla` usó una pista sintética. Los efectos asentaron
y al desactivar las fuentes de actividad no quedó plazo de fotograma.
El fundido direccional recorta la imagen saliente a la cápsula y
conserva la escala de la captura. Los casos individuales `Isla` y
`AnimVentanas` usaron el mismo arnés escaneado, SHA-256
`046AD2347F74A98E9A6E6AA0364AA27E45F7D5D737FF352588B5A008573842A2`.
`AnimVentanas` usó una ventana propia y verificó que el motor terminó los
tres efectos.

| Efecto a 120 DPI | Fotogramas | p50 | p95 | Máx. |
|---|---:|---:|---:|---:|
| Ojos | 42 | 0,64 ms | 0,96 ms | 5,26 ms |
| Expansión | 26 | 0,71 ms | 1,08 ms | 1,15 ms |
| Panel Sistema | 14 | 2,00 ms | 2,58 ms | 2,58 ms |
| Panel Dispositivos | 15 | 1,92 ms | 2,55 ms | 2,55 ms |
| Contracción | 26 | 0,62 ms | 1,36 ms | 2,21 ms |
| Apertura de ventana propia | 50 | 1,61 ms | 1,78 ms | 2,44 ms |
| Genie de ventana propia | 75 | 1,11 ms | 1,89 ms | 2,28 ms |
| Cierre de ventana propia | 40 | 1,62 ms | 1,78 ms | 2,47 ms |

Es coste de dibujado; no mide latencia hasta la pantalla, 144 Hz,
regresión de CPU ni Private tras 60 repeticiones.

Siguen pendientes la entrada de ventanas externas con captura cancelable,
las animaciones de Cápsulas y cajones, el resorte del Lanzador y las
medidas por efecto fuera de Isla. La revisión de los efectos sin curva
propia en C# se conserva en la tabla.

## Cambios incorporados tras el candidato parcial

- Ventanas externas: el Dock consume los WinEvent que ya recibía. Las
  capturas se solicitan al trabajador existente, con caducidad de 120 ms,
  comprobación de identidad y recorte a la ventana en primer plano. Al
  reaparecer una ventana, el motor retira su presentación saliente.
  Movimiento desactivado libera la presentación y la solicitud pendiente.
- Cápsulas: apertura y cierre con opacidad sobre su propia ventana.
  Lanzador: fundido y asentamiento vertical, conservando el tamaño y las
  zonas de interacción. El cierre explícito parte de la opacidad visible.
  Las dos superficies dejan de despertar por la animación al asentarse.
- Pendientes: paridad visual de las ventanas externas reales y de los
  cajones de Cápsulas, y reversión continua de la geometría externa.

Pruebas unitarias de `4807163`: `AlphaMotion` conserva la opacidad al
cambiar de destino y suelta el plazo tras 60 ciclos, también con
movimiento reducido; la reapertura cancela la presentación saliente 60
veces y el estado inactivo no deja plazo; una captura con PID distinto o
instante fuera de los 120 ms se rechaza. La puerta final ejecutó 359
pruebas sin arnés y 233 con arnés en los paquetes que lo admiten.
El caso `Ciclos` volvió a pasar (`validar-rust-20261221-181928-157`):
60 ventanas por grupo, 120 del Centro, `fallos=0` y
`cierres-0xE0464645=0`, con el arnés
`3CF4CF77E47D9DD2ED4101267E733CD65D9C53181D8D3F092805B17B329EEBA3`.

Prueba de dibujo sintético a 160 × 100, 60 repeticiones por efecto y
reloj inyectado (`AnimFueraPantalla`). No incluye DWM ni captura de una
ventana externa. Archivo `anim-fuera-frames.txt` en
`validar-rust-20261221-155613-309`:

| Efecto | Muestras | p50 (ms) | p95 (ms) | Máx. (ms) |
|---|---:|---:|---:|---:|
| Apertura | 840 | 1,818 | 1,971 | 3,034 |
| Restauración | 840 | 1,811 | 1,954 | 2,474 |
| Genie | 1200 | 0,117 | 0,150 | 0,211 |
| Cierre | 660 | 1,712 | 1,895 | 2,484 |
| Cápsulas | 660 | 0,089 | 0,094 | 0,133 |
| Lanzador | 1020 | 0,089 | 0,095 | 0,164 |

La ventana propia de `AnimVentanas` completó apertura, Genie y cierre
con p95 de 4,37, 3,44 y 4,10 ms, respectivamente. Los dos casos usaron
el arnés escaneado `D4472C1920A2F682372E3A35238CF4A6E5955EE66C7CD341E5D10F80F29E48DD`.
Son resultados del arnés; CPU, Private, handles y GDI de 60
repeticiones reales por efecto quedan **NO VERIFICADOS**. La sesión no
concedió el primer plano al arnés de medición y no se volvió a intentar
COMPLETO. El candidato aislado `candidato-20261221-190737-127` ya incluye
estos cambios; no ejecutó ni midió en primer plano.
