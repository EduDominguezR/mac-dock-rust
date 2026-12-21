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
