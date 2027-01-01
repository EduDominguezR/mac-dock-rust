# V40: aplicaciones de la barra de tareas en el Dock (2026-12-31)

## A. Interpretación y punto de partida

Integrar en el Dock las aplicaciones abiertas que aparecen en la barra de tareas, conservando los favoritos y ofreciendo un modo de solo favoritos. Base: `8306ca3ef522b1dc971fbf53a71796571e9c4790`. Espacio libre al inicio en C: 36 958 822 400 bytes.

## B. Juez C#

La referencia local es `C:\Users\reyes\OneDrive\Documentos\GitHub\mac-dock-rust\src`. `git diff c18c8f9 HEAD -- src` no muestra diferencias. El otro clon, `C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\mac-os-rust`, tiene el mismo blob de `src/Dock.cs` (`2695dd81f51160505754cf62e86cba92a5d97bc9`). No se encontró una referencia independiente.

- `Dock.cs`, `RefreshRunning`: `EnumWindows` en orden Z; excluye ventanas invisibles, del PID propio, con dueño, `WS_EX_TOOLWINDOW`, sin título o con `DWMWA_CLOAKED`. El Explorador se limita a `CabinetWClass`; el Finder propio solo alimenta el ancla correspondiente.
- Agrupa por AppUserModelID (AUMID), ruta normalizada y, como último recurso para anclas, nombre de ejecutable si es inequívoco, incluido `--processStart` de Squirrel. Omite el host `ApplicationFrameHost.exe` sin identidad y reintenta leer AUMID vacío con espera progresiva.
- `Compose`: anclas, aplicaciones temporales, separador y utilidades. Conserva el orden de las temporales supervivientes y retira cada una al cerrar su última ventana. Al anclarla, la funde con el favorito. El punto bajo el icono indica que hay ventanas; `Activate` restaura o enfoca una ventana, o minimiza el grupo si ya está en primer plano.
- `IconFor` usa `Shell.GetIcon` sobre la ruta o `shell:AppsFolder` y descarta la imagen al desaparecer su entrada. `QueueRefreshRunning` agrupa eventos del vigía de ventanas.

## C. Diseño

Rust ya tiene la composición inicial, el punto de ejecución y la interacción de los iconos. La actualización posterior solo volvía a buscar Explorador y depuraba algunas ventanas de los demás iconos. V40 reutiliza el inventario y la cola WinEvent del Dock para refrescar la composición en vivo. La opción «Mostrar aplicaciones abiertas» se activa por defecto en Ajustes → Dock; al desactivarla se conservan los favoritos y su comportamiento.

- La fuente toma ventanas superiores de `EnumWindows`. Rechaza ventanas invisibles, sin tamaño, ocultas por DWM, con dueño visible, de herramienta sin `WS_EX_APPWINDOW` o sin título ni icono. Excluye el proceso propio; el Finder interno sigue contando únicamente para el favorito del Explorador, como en el juez.
- Se asigna a un favorito por AUMID, ruta normalizada o ejecutable inequívoco. El host de aplicaciones empaquetadas necesita AUMID para evitar confundir procesos compartidos. Las temporales viven entre los favoritos y el separador y mantienen su orden hasta desaparecer. Se conserva el punto existente del Dock. El icono viene del Shell, con respaldo de `WM_GETICON` acotado y de los iconos de clase.
- Se atiende el primer plano y los eventos de creación, aparición, ocultación o destrucción pertinentes. Se agrupan en el bucle de mensajes existente, sin nuevo sondeo periódico. Si hay un menú abierto o un arrastre, se difiere el cambio de composición para que los índices sigan apuntando al icono original.

## D. Implementación

`dock_window.rs` comparte la enumeración entre el inventario y la activación, recompone al recibir eventos y vuelve a dimensionar la superficie si cambia el número de iconos. `taskbar.rs` amplía el rango del vigía existente; el modo de prueba en primer plano puede recibir los eventos sin aplicar políticas a la barra de tareas. `config.rs` guarda el valor en `MostrarAplicacionesAbiertas`, también para configuraciones antiguas que no tenían la clave. `settings_window.rs` lo expone como interruptor del Dock.

Implementación: `7b75844`.

## E. Pruebas

`cargo fmt --all --check` y `cargo clippy --locked --workspace --all-targets -- -D warnings` aprobados para las variantes normal y `test-harness`. Cargo conserva el aviso preexistente de que el binario y el arnés comparten `src/main.rs`.

| Ensayo | Resultado |
| --- | --- |
| Unitarias del workspace | 445 aprobadas en normal, 448 con arnés; 15 binarios por variante, 0 fallos. Incluye fusión, último cierre, orden estable, exclusión propia, separación de apps empaquetadas y persistencia del cambio de opción. |
| Finder, 20 000 entradas | Prueba ignorada de la suite ejecutada por separado: aprobada; primer lote en 1 ms, recorrido en 97 ms. |
| Ventanas reales propias, opción predeterminada | El Dock pasó de 932 a 987 px al mostrar la primera ventana. Una segunda del mismo proceso no añadió otro icono. Se mantuvo en 987 px al cerrar una y volvió a 932 px al cerrar la última. Abrir Ajustes no añadió un icono propio. |
| Ventanas reales propias, opción apagada | 822 px antes, durante y después de las dos ventanas y de abrir Ajustes. La opción se probó cargando una configuración aislada en otro arranque. |
| Instalador y desinstalador | Ambos planes `--dry-run` dieron código 0 y la ruta esperada. |
| Soak del portable | 120 s de interacción, 133,1 s hasta la última muestra, 21 aperturas de paneles y 0 eventos de error de aplicación. La copia extraída pasó un escaneo por su propia ruta y cerró con código 0. |
| Regresión de escritorio | Centro, `TaskbarCreated`, ModoJuego, los tres perfiles de CristalPaneles, reversión de paneles e Isla (300 ciclos) aprobados. `TaskbarCreated` se comprobó por mensaje con la integración desactivada. |
| Ciclos, Win y Finder visual | Pasaron los 60 ciclos y las 300 reentradas en cada una de 15 clases, 300 toques Win marcados (150 aperturas y 150 cierres) y el arnés visual de Finder. |
| Lupa | 36/36 celdas aprobadas a 100/125/150/200 % simulados. Máximos p95: Exacta 16,45 ms, Rápida 11,38 ms y Automática 10,95 ms. |
| Lanzador | Par frío/caliente: primeros resultados a 755/55 ms, todos los iconos a 1 053/55 ms. |

Los registros de estas pruebas están en `%TEMP%\opencode\v40\`, incluida la evidencia de escritorio `ventanas-reales.txt`. No se usaron aplicaciones del usuario para construir la prueba de ventanas.

El límite global de 600 s interrumpió el primer lote durante `Ciclos`; esa ejecución no acredita el resultado de la prueba. Se reanudó desde ese caso sin volver a ejecutar los ocho ya aprobados.

**Espacio en Explorer: NO VERIFICADO.** Ambos intentos perdieron el escritorio de entrada según la guardia (19:44:36 y 19:52:31, hora local). No se hicieron más intentos.

La primera comparación de reposo se invalidó: al llamar al medidor desde otro ámbito de PowerShell, la comprobación por muestra no veía la lista histórica. Los 13 registros citados sí coinciden con la lista vigente de 17 IDs. El lote independiente de reposo se completó usando `tools/medir.ps1` en el mismo ámbito que la guardia mediante una copia temporal del conductor, sin cambiar ninguna comprobación.

## F. Defender

Protección antivirus y en tiempo real activas, firmas `1.469.58.0`; guardia vigente con 17 DetectionID admitidos (`465de92`). La consulta inicial devolvió 13 IDs, todos conocidos.

El cotejo final devolvió los mismos 13 IDs y ninguno nuevo. No quedaron procesos de prueba ejecutándose.

## G. Candidato

`%TEMP%\opencode\v40\candidato-v40\Edrionyx.exe`: release GNU x64, con icono, manifiesto PerMonitorV2 y VERSIONINFO. Tamaño: 2 151 936 bytes. SHA-256: `02E9035CEAA56E4C82A0FDEEBAD739F92B0F7C1A96916A1974F1FE6D56F4A0A0`. La copia coincide con la compilación y pasó el escaneo estático por su ruta exacta; evidencia en `escaneo.json`.

Se comprobaron el manifiesto `asInvoker`, el VERSIONINFO `3.7.0.0`, las 34 insignias PNG incrustadas y la ausencia de los marcadores de arnés examinados. El ejecutable no tiene firma Authenticode. El arnés optimizado de esta ronda pasó su propio escaneo y tiene SHA-256 `391A2DAA072F91D3BF5051E1F7FF653EB21D25D16EAAA9A09C57226D6097C1DD`.

ZIP exclusivo del soak: `%TEMP%\opencode\v40\soak-v40\portable.zip`, SHA-256 `A119ABCFBB732DD79293E340FCC6D73E0FEBEB8A968A7AAFAF197304A78EE57A`. Su ejecutable tiene el mismo SHA-256 que el candidato.

## H. Comparación de reposo

El ejecutable v39 de `%TEMP%\opencode\v39\compilacion-correccion\Edrionyx.exe` conserva el SHA-256 `1D9DF0D0678D585C2F4ECD29EC2B2FEFF82F104FA33790B11A8708C5F2533AC3`. Entre `71eea6d` y el HEAD de entrada no cambió ningún archivo de `rust\` ni de `src\`.

Perfil BASE, en primer plano con datos aislados, 36 muestras por versión y mediana de tres ventanas de 60 s:

| Medida | A: v39 | B: v40 |
| --- | ---: | ---: |
| Private, mediana (MiB) | 8,82 | 8,83 |
| Private, medianas por ventana (MiB) | 8,89 / 8,82 / 8,68 | 8,94 / 8,83 / 8,68 |
| CPU, equivalente a un núcleo | 0,000 % | 0,000 % |
| Working Set, mediana (MiB; informativo) | 31,98 | 32,11 |
| Objetos GDI / USER | 49 / 15 | 49 / 17 |

La diferencia de Private fue +0,01 MiB, dentro del ruido. Los dos objetos USER adicionales se mantuvieron constantes en las 36 muestras; no se identificó su tipo. No es una medición del perfil completo ni del proceso instalado. Registros en `%TEMP%\opencode\v40\reposo-repeticion-A-v39` y `reposo-repeticion-B-v40`.

## I. Pendientes de paridad

Se observó un único monitor (`\\.\DISPLAY1`). **NO VERIFICADA** la correspondencia con los modos de barra secundaria de Windows; el Dock conserva su superficie única en el monitor principal. Las ventanas con host compartido sin AUMID quedan fuera hasta otro evento de ventana; no se añadió el temporizador de reintentos del juez. Tampoco se verificó el ancho con suficientes aplicaciones como para llenar el monitor.

## J. Alcance

V40 no toca `site\`, el juez C# ni las carpetas de distribución.
