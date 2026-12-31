# Verificación manual de MacDock Rust

## Ronda v38b

No hay candidato de fondo y bloqueo para validar en esta ronda.
Los árboles recuperados de v36 y v37 requieren una sesión aislada
que pase la guardia de ejecución. La prueba de fondo y bloqueo
queda pendiente de identificar su ruta de aplicación y de disponer
de un respaldo verificable del estado anterior si se autoriza una
prueba real.

## Ronda v35

El [informe v35](INFORME-CIERRE-V35.md) distingue el escaneo
estático de la validación visual. Para esta última se requiere
una sesión de prueba con ventanas propias y efectos de Windows
permitidos; en la consola consultada estaban desactivados.

## Ronda v34: alcance de la comprobación

Las detecciones v32 se pueden contrastar en el Historial de
protección sin abrir los paquetes ni recuperar los EXE.
Consulta los [tres identificadores](RUST-DEFENDER.md#detecciones-de-v32-y-cuarentena).
La prueba visual de v33 se reserva para un candidato y un
comparador admisibles, en una sesión de prueba con ventanas
propias y movimiento de Windows permitido.

## Ronda v33: animaciones de ventana

Estas comprobaciones son para el candidato en una carpeta de datos
aislada. Usa una ventana desechable, con contenido que puedas perder,
y fíjala al Dock. En MacDock, abre **Ajustes → Animaciones** y activa
las animaciones de ventana y los tres efectos.

1. Con **Efectos de animación** de Windows activado, minimiza desde
   la barra de título. Mira si la imagen viaja hacia su icono.
2. Pulsa el icono de la ventana minimizada. Mira si la imagen se
   expande hacia la ventana y esta vuelve a quedar utilizable.
3. Cierra la ventana. Busca la reducción y el fundido breves;
   comprueba que no queda una copia en el escritorio.
4. Con la ventana cerrada, pulsa su icono. Comprueba el rebote
   mientras arranca y el efecto al mostrarse la ventana.
5. Si pruebas con los efectos de Windows desactivados, las
   acciones deben seguir funcionando aunque MacDock omita el
   efecto. Comprueba el texto explicativo de Ajustes.
6. Repite con una configuración que ya use 100, 125 o 150 % de
   escala y en el monitor secundario. Comprueba el destino del
   movimiento, el recorte y la ausencia de capas al terminar.

La comprobación visual con movimiento permitido y monitor secundario
sigue **NO VERIFICADA** en esta ronda.

## Ronda v32: comprobaciones reservadas

1. Coteja el ZIP y el EXE con los SHA-256 de la misma entrega
   y extrae el paquete completo en una carpeta nueva.
2. Prueba Win izquierdo y derecho y Espacio en Explorer con
   teclas físicas. Comprueba que hay una sola acción por toque.
3. Repite apertura, cierre y cambio de foco en el monitor
   secundario y con DPI físico distinto por monitor. Verifica
   también Windows 10.
4. Con el fondo móvil habitual compara Vivo y Esmerilado. Mira
   la primera pintura al abrir el mezclador y el estado al
   reaparecer Baterías.
5. Instalación, inicio con Windows, actualización y
   desinstalación reales quedan reservados a la prueba manual.

## Ronda v31: comprobaciones reservadas

- Parte de una extracción limpia y verifica los SHA-256 del ZIP y del
  EXE con el manifiesto de esa compilación. Sigue el arranque con
  `--datos` de la ronda v30. Usa la entrega v28 para el uso habitual.
- En Vivo, alterna entre un fondo fijo y uno cambiante. Abre Lanzador,
  Centro y el mezclador por aplicación; comprueba que aparece el
  fondo y que se actualiza al cambiar foco o posición. Repite en
  Estático y Esmerilado para comprobar bordes y parpadeo.
- Oculta los widgets con una ventana a pantalla completa, cambia el
  nivel o estado de carga de un periférico y vuelve al escritorio.
  Comprueba la primera lectura visible, la hora y el estado de carga.
- Windows 10, monitores y DPI mixtos, Win y Espacio físicos, batería
  y radios reales, audio, carpetas externas y mantenimiento real
  requieren las comprobaciones manuales de la lista siguiente.

## Ronda v30: validación reservada

1. Usa `Releases-rust\MacDock-Portable.zip` de **v28**. En PowerShell,
   coteja `Get-FileHash -Algorithm SHA256 .\MacDock-Portable.zip` con
   `SHA256SUMS.txt`, extrae en una carpeta nueva y coteja también el
   EXE. Si MacDock está abierto, ciérralo desde su menú cuando te
   convenga. Desde la extracción, inicia con datos aislados:

   ```powershell
   $datos = Join-Path $env:TEMP ('MacDock-manual-' + [guid]::NewGuid())
   New-Item -ItemType Directory -Path $datos | Out-Null
   $macDockPrueba = Start-Process -FilePath .\MacDock.exe `
       -ArgumentList ('--datos "{0}"' -f $datos) -PassThru
   ```

2. Prueba lupa, favoritos, indicadores, autoocultación y modo juego
   del Dock. Recorre la barra superior, Isla y Centro con ventanas de
   uso real. Abre `^` y verifica que pertenece a la bandeja nativa del
   monitor del Dock. Prueba `Win+D` y Peek con widgets visibles; revisa
   posición, restauración y el estado al volver a mostrarlos.
3. Sigue la [lista de Win y Espacio físicos](#ronda-v29-teclas-físicas-en-v28).
   Con tus monitores y niveles de DPI, comprueba texto, bordes y foco
   cambiando de pantalla con tus ventanas. Prueba Finder y Quick Look
   primero con copias prescindibles; usa OneDrive y unidades externas
   solo si eliges acceder a ellas y tienes respaldo.
4. Comprueba el mismo porcentaje de batería y estado de carga en el
   Dock, Centro y widget con tus periféricos. Para medios, comprueba
   título, artista, progreso, visualizador y pausa; verifica que el
   volumen sobre un icono modifica solo su sesión y restaura el nivel.
5. Compara Vivo con fondo inmóvil y luego con el fondo móvil habitual,
   sin cambiar el modo de cristal entre ambos. Anota qué fondo y
   ventanas aparecen detrás, la CPU del proceso y memoria privada en
   ventanas separadas de 180 s, y la respuesta al mover una ventana.
   Con el portable aislado, desde la raíz del proyecto puedes usar
   `.\tools\medir.ps1 -PidAislado $macDockPrueba.Id -Muestras 6 -IntervaloSeg 30`
   en la misma sesión de PowerShell. Comprueba que ese PID corresponde
   al portable de prueba.
   Si hay un fallo, guarda el SHA-256, hora y fragmento pertinente de
   `error.log` sin rutas personales.
6. Para mantenimiento, previsualiza primero con
   `& '.\Instalar MacDock.exe' --dry-run` o
   `& '.\Desinstalar MacDock.exe' --dry-run` desde el ZIP extraído.
   Instalación, actualización, desinstalación y reversión reales
   quedan reservadas a una sesión de mantenimiento con respaldo
   de tus datos y el paquete anterior verificado.

## Ronda v29: teclas físicas en v28

1. Comprueba el SHA-256 del ZIP portable y del EXE con el manifiesto
   de la entrega. Cierra MacDock desde su menú si está abierto y
   arranca el portable con `--datos` y una carpeta nueva. No uses
   archivos personales como muestra.
2. Cierra el portable, activa `LanzadorTeclaWin=1` y
   `QuickLookExplorer=1` en el `config.ini` de prueba y arráncalo
   con la misma carpeta aislada. Toca
   Win izquierda y Win derecha con el Lanzador cerrado y luego
   abierto. Cada toque debe cambiar el estado una sola vez, sin
   mostrar Inicio a la vez.
3. En una ventana de Explorer dedicada,
   selecciona un único `.txt` creado para la prueba. Con Explorer en
   primer plano, pulsa Espacio para abrir Quick Look y Escape o
   Espacio para cerrarlo. Comprueba que Explorer sigue operativo.
4. Cierra el portable y vuelve a abrirlo con `LanzadorTeclaWin=0`
   y `QuickLookExplorer=0` en esa carpeta. Win debería
   quedar a cargo de Windows y Espacio no debe abrir Quick Look
   desde Explorer. Quick Look dentro de Finder sigue disponible.
5. Anota la tecla, la opción activa y el resultado; cierra la ventana
   de prueba y el portable. Hardware, Win y Espacio físicos no
   quedaron verificados por el conductor.

## Ronda v26: teclas físicas Win y Espacio

- Identificar el EXE por SHA-256 y arrancarlo con `--datos` en una
  carpeta de prueba. Verificar Win izquierda y derecha con la lista
  de abajo; las pulsaciones marcadas del arnés no cuentan.
- En una ventana dedicada de Explorer, seleccionar un archivo de
  texto de prueba y pulsar Espacio con `QuickLookExplorer=1`. Debe
  abrirse una sola vista previa de ese archivo; Esc debe cerrarla.
  Repetir con `QuickLookExplorer=0`: no debe abrirse Quick Look
  desde Explorer. Quick Look desde Finder se verifica por separado.
- El incidente histórico de `CoreMessaging 0xE0464645` sigue abierto;
  registrar ruta, SHA-256 y eventos si reaparece en una prueba aislada.

## Pendientes de escritorio de v25

- Espacio en Explorer: usar una ventana de prueba dedicada con un
  archivo propio seleccionado. El conductor v25 se detuvo al detectar
  ventanas de Explorer ya abiertas. Abrir y cerrar Quick Look desde
  Finder no verifica esta ruta del hook.
- Win: los cuatro toques marcados de v25 verificaron la conmutación
  del Lanzador en el arnés. La lista de comprobación física sigue
  pendiente.
- Widgets: se comprobó mover y restaurar el reloj por encima de
  ventanas. Falta verificar su colocación en el escritorio y
  recuperar el archivo de posición en un nuevo arranque.

## Ronda v24: comprobación física de v23 publicada

Identificar primero el EXE por SHA-256
`3D7A5C4CC3965D39B6B26B74F5F2D7530506E9325847D7C6C851315F89781381`
y usar datos aislados. Sigue pendiente aplicar la lista de tecla
Windows física de abajo a ese ejecutable. El arranque del ZIP
portable y la apertura y cierre de Ajustes y Lanzador ya se
comprobaron en esta ronda.

## Tecla Windows física, pendiente tras v23

- Con el EXE y SHA-256 de la ronda, datos aislados y `LanzadorTeclaWin=1`,
  pulsar Win izquierda y derecha con el Lanzador cerrado y abierto,
  con el Dock bajo el puntero y con Ajustes o un menú abierto.
- Confirmar que un toque abre o cierra una sola vez, que Inicio
  no aparece a la vez y que MacDock sigue vivo. Repetir con toques
  rápidos, Win sostenida y los atajos Win+D/E/flechas.
- Repetir con `LanzadorTeclaWin=0`: Windows recibe el toque y MacDock
  no abre el Lanzador. Registrar PID, hora, SHA-256 y `error.log`
  aislado si se observa un cierre. Los resultados del
  [hook instalado](RUST-FORENSE-V22.md#ronda-v23-hook-instalado-en-windows-11)
  se obtuvieron con entrada marcada, sin pulsaciones físicas.

## Pendientes tras v22

- Falta comprobar el release exacto con la tecla Windows en un
  escritorio de prueba y con datos aislados. Verificar que Inicio y
  Lanzador no coinciden y que el PID sigue vivo. Los 18 casos de
  decisión y las reentradas con dobles no acreditan las 200
  pulsaciones reales. La conmutación por mensaje al HWND propio
  sí pasó en cuatro alternancias del release final.
- Dock y MenuBar abrieron y cerraron el desbordamiento real con el
  arnés. Falta repetir con clic físico, clic fuera y diez ciclos.
  Véase [RUST-BARRIDO-V22](RUST-BARRIDO-V22.md) para la matriz de
  estados, Finder y hardware. Mantener Windows 10,
  monitor secundario, radios, UNC/USB y OneDrive como no verificados.
- El paquete de mantenimiento por usuario solicita confirmación sin
  `--dry-run` y puede escribir en HKCU. Las pruebas de v22 consultan
  los dos planes y usan un backend aislado; no instalan ni desinstalan.

## Pendientes tras v21

- Reposo BASE/COMPLETO ya medido: 12 ventanas válidas; informe en
  RUST-REPOSO-V21. No repetir para suplir la prueba de bandeja.
- **MenuBar: NO VERIFICADA.** Falta un pase real abrir → cerrar con
  el mismo control → reabrir, con limpieza garantizada y `NIM_DELETE`
  del fixture propio. El arnés `BandejaReal` actual solo cubre Dock.
  No se interactuó con iconos personales ni se inyectó entrada.
- Windows 10 y monitor secundario pendientes; no se alteró el entorno
  para simularlos. Registrar área de trabajo, ancla y rectángulos.
- Instalación, actualización y desinstalación reales no verificadas:
  el ZIP publicado solo acredita planes en seco. Inicio con Windows,
  hardware y CoreMessaging conservan sus pendientes anteriores.

## Antes de empezar

Ejecuta el EXE nuevo solo después de remitir los hashes para revisión
según [RUST-DEFENDER.md](RUST-DEFENDER.md), y mantén abierta Seguridad de
Windows. Si marca el archivo, detén la prueba, no pulses **Permitir** ni
**Restaurar** y registra el `DetectionID`. Si no se ha validado un
candidato o el portal exige una muestra que solo está en cuarentena,
deja la ejecución pendiente. No uses los paquetes v9 afectados.

Prueba primero con `--datos` y una carpeta absoluta nueva bajo
`%TEMP%\opencode`. No abras otra instancia si una ya está en uso.
Para cada fallo, anota hora, SHA-256, opción, escala, monitor, tema y
fondo; adjunta una captura si se puede y las líneas cercanas de
`error.log` de esa instancia. No incluyas datos personales.

### Iconos ocultos en v19

Windows 10 y monitores secundarios quedan **NO VERIFICADOS**. En un
escritorio de prueba con la escala ya configurada, registra el rectángulo
del desbordamiento antes y después de la colocación y compáralo con el
área de trabajo del monitor del Dock. El cuadro debe quedar sobre `^`
si hay sitio. Mide la primera apertura de un proceso nuevo de MacDock y
una segunda en el mismo proceso. Cierra con el mismo control en ambos
casos. Si el cuadro tarda en aparecer, comprueba que no se mostró un
error antes de tiempo y que se recolocó al llegar el evento. No
reinicies Explorer ni selecciones iconos de la bandeja.

En la prueba de v19, la primera apertura real se colocó encima de `^`.
El arnés no pudo confirmar la identidad del control para cerrar y
terminó antes de medir la segunda apertura. Las etiquetas añadidas
para el estado abierto se comprobaron con dobles; el cierre y la
segunda apertura reales siguen pendientes.

### Comprobaciones pendientes de v17

Para el diagnóstico aislado de v17, añade `--primer-plano` después de
`--datos` y de la carpeta de prueba en `%TEMP%\opencode`. Este modo
omite la integración de la barra de tareas y los observadores globales.

| Caso | Evidencia que falta |
|---|---|
| Clásico y Cápsulas | En 100/150 % y ambos temas, captura el contorno sobre fondos claros y oscuros en Static, Frosted y Live. Revisa el nombre de red y el título multimedia cortados, la indicación de silencio, la salida de audio, el foco por Tab y el pie. |
| Reapertura | Con las animaciones de Windows activas, cierra y vuelve a abrir Centro, Lanzador, Finder, Spotlight, Volumen por aplicación y Periféricos durante el fundido. Registra el HWND, si aparece algún fotograma vacío y el instante de fin de la animación. |
| Volumen por aplicación | Abre desde Clásico, Cápsulas y Ajustes. Compara el nombre de la salida y las sesiones con el mezclador de Windows. Para comprobar los picos, usa solo una sesión de tono del arnés. Prueba nivel y silencio con el proveedor falso. |
| Periféricos | Compara una lectura del panel con Windows cuando aparezca un cambio de dispositivo. Registra alias/ocultación y los estados de carga, batería baja y desconexión con el proveedor falso. Revisa rueda, flechas, AvPág, RePág, Inicio, Fin y Esc. |
| Ajustes | En datos temporales, comprueba la persistencia y aplicación tras reabrir cada sección. Usa los backends falsos para energía, radio, audio, brillo, registro y barra de tareas. |

| Caso | Pasos | Resultado esperado y qué registrar | Riesgo y cómo deshacer |
|---|---|---|---|
| **Primero:** halo | Prueba Static, Frosted y Live. En cada modo maximiza una ventana de prueba, prueba Win+D y cambia a un fondo de prueba; repite con ocultación automática. | Sin franjas claras ni restos tras cada transición. Registra el modo y qué transición los provoca. | La ocultación afecta al escritorio; anota los ajustes originales y restáuralos al terminar. |
| **Primero:** lupa | Cambia entre Exacta, Rápida y Automática; barre el Dock y deja el puntero quieto. Cierra y abre Ajustes. | Se conserva la opción; en reposo la ruta de dibujo coincide. Registra saltos, escala y perfil de cristal. | Revierte a Automática en Ajustes. |
| **Primero:** Ajustes e Isla | Activa Isla y su visualizador con reproducción propia. Abre Ajustes; alterna estilo, escala y visualizador de Isla. Cierra y abre Ajustes otra vez. | Dock e Isla siguen respondiendo. Registra el último control, hora, código de salida si está disponible y un posible `panic:`. | Usa una reproducción de prueba sin alterar volumen; desactiva las opciones al terminar. |
| **Primero:** Lanzador, Centro y Finder | Abre y cierra cada ventana; cambia entre Clásico y Cápsulas. En Finder navega por una carpeta de prueba. | Las ventanas pintan y responden; registra qué control o ventana queda bloqueado. | No borres archivos ni actives controles de hardware. |
| Bandeja y Explorer | Guarda el trabajo. Abre la bandeja desde MacDock. Solo en una sesión de prueba, reinicia Explorer desde el Administrador de tareas y abre la bandeja de nuevo. | La bandeja reaparece sin quedar oculta; registra el orden de las acciones. | El reinicio interrumpe la barra de tareas; inicia Explorer de nuevo si no vuelve solo. |
| Instalación y desinstalación reales | Usa una cuenta de prueba con respaldo. Extrae el ZIP validado, instala y comprueba los accesos. Desinstala con el EXE del mismo ZIP. | Instala por usuario y elimina sus accesos; conserva los datos. Registra rutas y mensajes. | Usa solo una cuenta de prueba. No restaures binarios en cuarentena al recuperar datos. |
| Inicio con Windows | En la cuenta de prueba habilita Inicio, comprueba el `.lnk` propio, inicia sesión y verifica una sola instancia. Deshabilita Inicio. | El acceso apunta al EXE autorizado y desaparece al deshabilitar. Registra destino y duplicados. | Guarda el trabajo antes de cerrar sesión; deshabilita Inicio desde Ajustes. |
| Windows 10 y varios monitores | Ejecuta en una máquina de prueba Windows 10. Mueve el Dock entre monitores de distinto DPI; desconecta y vuelve a conectar el secundario. | El Dock y sus paneles quedan dentro del área visible. Registra versión de Windows, resolución, DPI y monitor. | Restaura monitor principal, escala y disposición. |
| OneDrive a demanda | Crea un archivo de prueba sincronizado, elige **Liberar espacio**, y examina su carpeta con Finder y Quick Look. | La lista conserva el marcador y la vista previa no descarga contenido sin autorización. Registra el estado antes y después. | Usa un archivo de prueba; para deshacer, vuelve a descargarlo desde OneDrive. |
| Bluetooth, volumen y brillo | Anota valores iniciales. Conecta un periférico de prueba, comprueba la lectura y cambia un paso de volumen y brillo solo en el equipo de prueba. | Los indicadores reflejan estados y cambios. Registra dispositivo, valor y latencia. | Restaura los valores iniciales y desconecta el periférico de prueba. |

Estas pruebas manuales siguen **NO VERIFICADAS** en v14b.

## Casos nuevos de v15

Empieza con un juego sin antitrampas. Anota el mismo escenario,
resolución y límite de fotogramas en las dos pasadas.

| Caso | Pasos | Qué registrar |
|---|---|---|
| Ajustes con la Isla activa | Abre Ajustes; haz clic; arrastra la barra de desplazamiento; cambia de sección; pulsa Win. | El control activo, la hora y si el Dock o la Isla se congelan. Si hay cierre, conserva `error.log`. |
| Rendimiento y Alt+Tab | Anota FPS sin MacDock. Abre MacDock con Automático. Añade el `.exe` a «Juegos manuales»; alterna entre el juego y el escritorio; cierra el juego. | FPS con y sin MacDock, CPU de MacDock en el Administrador de tareas, cuándo reaparecieron el Dock y los efectos, y si se perdió el foco. |
| Pantalla completa que no es juego | Abre un vídeo en pantalla completa o usa F11 en el navegador. Comprueba el Dock. Prueba la lista «Ignorar estos programas» y retira el nombre al terminar. | Si cambió el cristal o desaparecieron los accesos; anota el nombre del programa y su modo de pantalla. |

Juegos y antitrampas reales, pantalla exclusiva, G-Sync/VRR y carga
real de GPU: **NO VERIFICADA**.
## Pendientes de v16

- En un escritorio desbloqueado, recorrer ambas variantes del Centro y el Lanzador con ratón y teclado. Comprobar el engranaje, la ayuda «Ajustes de MacDock» y que se enfoca una única instancia.
- Comprobar las tarjetas con sesiones de audio reales, Wi-Fi/Bluetooth, brillo, volumen, DPI reales 100–200 %, cambio de monitor y reducción de movimiento. Estos resultados no se infieren del banco de dibujo ni del backend simulado.
- Desbordamiento real de Explorer, cambio de distribución del teclado, juegos, antitrampas, pantalla completa exclusiva, VRR y flujos reales de instalación y Startup quedan **NO VERIFICADOS** en la ronda automatizada.

## Comprobaciones manuales de v18

| Caso | Pasos | Qué registrar |
|---|---|---|
| Botón `^` del Dock (MenuBar apagada) | Con `MenuBar=0` y `MostrarIconosOcultos=1`, haz clic en `^` y luego otro clic o `Esc`. | Si aparece la ventana nativa encima de `^`, si se cierra al repetir el clic y si el tooltip muestra «No se pudo abrir los iconos ocultos» ante un fallo. |
| Bandeja de MenuBar (MenuBar encendida) | Con `MenuBar=1`, haz clic en el botón de bandeja. | Comprueba que usa UI Automation sin teclas sintéticas y que se oculta al repetir clic o perder foco. |
| Windows 10 y monitores secundarios | En Windows 10 (`NotifyIconOverflowWindow`) o con un segundo monitor y distinto DPI, repite el clic en `^`. | Build de Windows, DPI, posición final y si el flyout queda acotado al área de trabajo. |
| Lanzador cálido | Abre y cierra el Lanzador dos veces seguidas tras iniciar MacDock. | Si en la segunda apertura aparecen nombres e iconos juntos en el primer fotograma y si al instalar/desinstalar una app se actualiza el catálogo. |
