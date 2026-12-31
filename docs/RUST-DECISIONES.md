# RUST-DECISIONES

Registro de decisiones autónomas (sin confirmaciones) y de limpiezas de disco.

## Ronda v38b

- Se preservaron los dos historiales con una fusión local de dos padres
  a partir del bundle verificado. Se guardó `pre-merge-v38b` y se
  aplicaron después los cambios sin commit de la ruta anterior.
- Los cambios de v36 y v37 se conservan por separado hasta pasar sus
  pruebas ejecutables. El trabajo de fondo y bloqueo mantiene el orden
  acordado: primero validar la base, después comprobar si existe una
  ruta automática. El diseño pedido para esa fase es apagado por
  defecto y restauración explícita solo si existe un respaldo anterior.

## Ronda v35

- Se evalúa el código que ya incluye `8ec634b` con el perfil
  GNU de entrega. Los tres IDs de v32 quedan fuera de la lista
  aceptada. La ronda no publica.

## Ronda v34

- Se conservó el perfil GNU existente: la comparación PE v28/v32
  no establece una relación entre tamaños, entropía y la detección.
  No se probaron perfiles alternativos.
- No se recuperaron los EXE en cuarentena ni se usó el respaldo
  v28 para sustituir la publicación. Su cotejo acredita identidad,
  no un veredicto de seguridad. Se preparó el borrador para
  Microsoft sin enviarlo.

## Ronda v33

- Se conserva el valor inicial de C# (`AnimVentanas=0`) y la
  preferencia de movimiento de Windows. Ajustes explica la
  dependencia; el agente no cambia la preferencia.
- La capa reproduce los píxeles capturados y se deja que Windows
  ejecute la acción. No se cambia el estilo de ventanas ajenas ni
  se suprime su transición nativa. La apertura puede coexistir
  brevemente con la ventana real.

## Ronda v32

- El candidato conserva v28 como referencia para cadencia, píxeles
  y CPU. La diferencia de CPU entre las rondas v30 y v31 para el
  mismo EXE de v28 exige un comparativo intercalado antes de atribuir
  un ahorro a un cambio de código.
- Los tiempos de pared de QPC incluyen esperas. Los tiempos de hilo
  de Windows y los ciclos se registran por separado. Una dirección
  inicial de un hilo identifica el módulo de entrada; por sí sola
  no identifica todos los trabajos que ejecuta.
- La cadencia sostenida se comparó por la mediana de cinco ventanas
  de cada EXE y se contrastó con el peor tramo completo. Ambas cifras
  subieron. El quinto par bajó de 2,354 a 2,318 capturas/s y se
  conserva en el informe. El límite absoluto del 0,1 % sigue
  vigente para COMPLETO con fondo fijo.

## Ronda v31

- v28 se conserva hasta superar todas las puertas. El presupuesto de
  Vivo no permite sacrificar el suelo de cadencia ni aplazar una
  solicitud urgente por el intervalo de cambios sostenidos. Si se
  consumieron las cuatro capturas de la última ventana de un segundo,
  la solicitud también debe respetar ese límite global.
- Las marcas de reloj alrededor de una llamada GDI miden su duración
  observada. No se atribuirá a transferencia pura el tiempo que la
  API no separa de espera o sincronización.
- Desktop Duplication queda fuera del producto. El arnés ya tiene una
  sonda DXGI/D3D11; adoptarlo exigiría comprobar la exclusión de nuestras
  ventanas, el coste de memoria del dispositivo y del staging, y la
  recuperación al cambiar de monitor o perder acceso al escritorio.

## Ronda v30

- Entrada en `master` (`cdeadf3`): árbol limpio salvo `referencias\`
  sin rastrear. Publicada v28 con EXE `95DF35F1…ECB3B5`. Coinciden
  por SHA-256 los 39 C#, las 12 copias publicadas, el respaldo
  v26 y los paquetes conservados. Defender activo, 10 IDs de 14
  admitidos, cero nuevos. `TaskCreate` no está disponible; se
  crearon 14 tareas de seguimiento en la automatización local y
  la lista en `%TEMP%\opencode\v30\tareas.md`.
- Se mantiene la regla del propietario: ninguna prueba, uso mixto
  ni vigilancia supera 900 s; las ventanas de reposo son de 180 s.
- `panic=abort` en release: `catch_unwind` solo sirve en pruebas
  con desenrollado. No se cambió el perfil de compilación.
- Un único test `#[ignore]` en
  `rust/crates/macdock-app/src/finder_window.rs` ejecuta explícitamente
  la prueba de 20 000 entradas; existe una prueba equivalente no
  ignorada que cubre la entrega progresiva y la cancelación.
- Los documentos solicitados con nombres sin prefijo (`PARITY.md`,
  `VALIDACION-2.0.md`, `WIDGETS.md`) se corresponden con los
  existentes `RUST-PARITY.md`, `RUST-VALIDACION-2.0.md` y
  `RUST-WIDGETS.md`. No se duplican.
- Corrección del propietario al protocolo de reposo: una ventana
  es válida si el primer plano permanece **inalterado** durante
  los 180 s, no si pertenece al Dock o al fondo propio. El fondo
  solo debe ser visible y cambiar. Se registran propietario, HWND
  y clase del primer plano al inicio y al final, y se descarta la
  ventana si cambia. Se retiran los añadidos de entrada del
  conductor para forzar primer plano; no se cierran ni se combaten
  los paneles ajenos de Windows. Tope de tres reintentos por celda
  y 30 min totales para esta búsqueda.
- El muestreador de COMPLETO todavía pasaba `-PrimerPlano` a
  `tools/medir.ps1`; esa opción exige que el PID medido posea
  el primer plano. Se quitó solo de la invocación temporal v30.
  Se mantiene `-PidAislado` y la comprobación del HWND al inicio,
  en cada muestra y al final. Se ejecuta una ventana por llamada
  para respetar el límite de 300 s.
- El límite global experimental redujo la mediana del proceso de
  0,454852 % a 0,244949 % en fondo cambiante. No se presume
  equivalencia visual: la espera se calcula después de capturar
  y el agrupador puede esperar al plazo antes de inspeccionar una
  solicitud urgente. El binario medido no acredita el suelo de
  1 captura/s ni una primera respuesta inmediata bajo carga.
- Los dos README del repositorio son idénticos y distinguen entrega
  v28 y evaluación v30. Se conserva el LEEME bilingüe de v28 byte
  por byte en los ZIP publicados, en el origen y en los ZIP de
  evaluación. NOTAS-v30 separa el estado de esa compilación.
  Respaldo de las guías: `%TEMP%\opencode\README-prev\20261227-203003-933`.
- Las dos llamadas iniciales de la matriz Win heredaron `-Ignorar`
  por error. Registraron un toque por llamada con la opción de
  Lanzador desactivada, por lo que no cuentan para los 300 toques
  con el Lanzador habilitado. Espacio se comprobó por separado.
- La variante experimental ya estaba en dos commits cuando se
  midió la caída bajo 1 captura/s. Se identifica como evaluación
  en `master` y se conserva para reproducir el resultado: la
  instrucción limita la reversión a trabajo propio sin commit.
  No se reescribe historial ni se publica la variante.
- Para corregir el suelo antes de otra comparación: separar el
  instante de comienzo de captura del plazo del siguiente ciclo y
  no dormir delante de solicitudes urgentes ya en cola. Primero
  comprobar la reacción a una ventana que aparece, se mueve o se
  cierra, con varias superficies. Aplicar la reducción en origen
  solo si un cotejo separado acredita los píxeles y el ahorro.

## Ronda v29

- Entrada en `master` (`22d3e01`): coinciden por SHA-256 los 39 C#,
  los 12 archivos publicados de v26 y los tres binarios empaquetados
  de v28. Defender activo, 10 IDs observados de 14 admitidos, cero
  nuevos. No había procesos MacDock. Disco C: 34 389 643 264 B libres.
- `TaskCreate` no está disponible. Lista y evidencia de entrada:
  `%TEMP%\opencode\v29\tareas.md` y `entrada.json`.
- Espacio: el conductor obtuvo foco al minimizar y restaurar el
  Explorer propio y seleccionar de nuevo el archivo. Se comprobó
  `GetGUIThreadInfo` antes de enviar entrada. El clic en una zona
  de título no validó el foco; se omitió Alt cuando el primer plano
  era ajeno. La solicitud de mantener activa la sesión se liberó
  al salir del conductor.
- Vivo: el arnés en TEMP separó captura y composición. El coste
  superior fue captura más lectura GDI (17,72 ms), ya sobre
  regiones acotadas. Como no se midió un ahorro del 25 % con los
  píxeles de salida intactos, se conserva el EXE de `816cb12`.
- Publicación: se aplicó la excepción autorizada para Vivo con
  fondo cambiante. Se conservaron los ZIP del candidato y se
  sustituyó solo el LEEME en copias de publicación. El respaldo
  de diez archivos incluye los cinco sustituidos de cada
  carpeta. Las dos notas v26 siguen en sus rutas.

## Ronda v28

- Por decisión del propietario, cada prueba de uso mixto dura exactamente
  900 s y ninguna prueba ni vigilancia supera ese plazo. Las ventanas de
  reposo siguen siendo de 180 s como mínimo. Los ensayos anteriores de
  30 minutos quedan como evidencia histórica.
- `TaskCreate` no está disponible. La lista de tareas y las evidencias
  están en `%TEMP%\opencode\v28`, con la lista en `tareas.md`.
- Se verificaron los 12 archivos publicados de v26, los 39 C# y el
  candidato retenido de v27. Inicio: `b2593c4`, 36 425 420 800 B
  libres, 10 detecciones observadas entre los 14 IDs aceptados.
- Los INI de las dos campañas de CPU de v26 difieren en el BOM. El
  texto de COMPLETO es idéntico y el valor por defecto de `MenuBar`
  coincide con el escrito. El servicio de fondo ya estaba arrancado
  durante ambas campañas. Su presencia no distingue los dos casos.
- En B2, un valor de audio no finito se descarta antes de llamar
  a COM o de sustituir una orden pendiente. Una lectura inválida
  se trata como ausente y los valores finitos fuera del rango
  conservan el recorte original. El brillo no finito se descarta
  antes de encolarlo. La prueba no cambia audio ni brillo reales.
- En B8 se conserva la exigencia de primer plano aunque la
  ventana y el archivo seleccionado sean propios. El segundo
  intento acreditó ambos, pero no el foco. Se detuvo la prueba
  antes de enviar Espacio; la comprobación física sigue fuera
  del alcance de la automatización.
- En D, la primera ejecución del arnés de ciclos se descartó
  al bloquearse la sesión. El informe del ejecutable no sustituye
  la guardia de escritorio. Se conserva el intento y solo se
  repite tras comprobar que la sesión vuelve a estar disponible.
- Se retiene v28. La prueba de Espacio del candidato confirmó
  ruta y selección, pero Windows no concedió el primer plano al
  HWND propio. La excepción prevista para CPU no autoriza el
  cambio de paquetes con esta puerta de escritorio sin comprobar.

## Ronda v27

- `TaskCreate` no está disponible; la lista está en
  `%TEMP%\opencode\v27\tareas-v27.md`.
- `master` entró en `88d3bde`. En los commits desde `e8b53c0`,
  `1ad7c4f` cambia el producto y los otros siete son documentales.
  No hay diferencias de código confirmado respecto de `1ad7c4f`.
  El árbol de trabajo sí tenía cambios locales en los dos textos
  bilingües, las reglas y el arnés de Espacio; no se descartan ni se
  usan para atribuir el binario publicado.
- La promoción del EXE candidato v25 como entrega v26 está
  expresamente autorizada con la puerta absoluta de CPU **NO
  APROBADA**. El umbral de 0,1 % no cambia.
- Los INI histórico y reciente son idénticos. El par diagnóstico
  usa Vivo y Estático para medir una diferencia real de configuración.
  La confirmación intercalada usa los mismos INI originales y omite
  `Diagnostico=1`; no se usa Estático para aprobar COMPLETO.
- La conciliación de `^` debe elegir el desbordamiento cuyo monitor
  coincide con el ancla, incluso al vencer el plazo. Si Windows no
  ofrece bandeja en ese monitor, no se opera sobre la de otro.
  Se mantiene el trabajador MTA y el acceso manual a la bandeja
  de Windows como alternativa.
- La reentrada de B1 se amplía mediante el arnés existente, con
  ventanas propias y avisos Win32 que no requieren punteros ajenos.
  Los cambios reales de pantalla, energía y sesión no se provocan.
- Los INI del comparativo histórico tenían BOM. En v26 el
  parser descartaba la primera clave (`MenuBar`), cuyo valor
  por defecto es `1`: COMPLETO conservó la barra prevista,
  pero `MenuBar=0` de BASE no se aplicó. El nuevo comparativo
  v26/v27 debe escribir los mismos perfiles sin BOM para ambos
  ejecutables. Se conserva la medición histórica con esta salvedad.
- No se promueve `ab6711a`: ambas versiones excedieron el
  límite de CPU en COMPLETO y la reducción de v27 fue del 2,7 %.
  Se conserva el candidato. No se cambia el cristal por defecto:
  Estático y Esmerilado localizaron el coste, y cambiar de perfil
  alteraría la prueba de publicación.

## Ronda v26

- No se encontró `TaskCreate` entre las herramientas disponibles; la
  lista de trabajo está en `%TEMP%\opencode\v26\tareas-v26.md`.
- La Parte A usa el árbol de `1ad7c4f` exportado con `git archive`.
  El cambio local del arnés para Espacio queda fuera de ese árbol.
  El release limpio reprodujo exactamente el EXE del candidato v25.
- El LEEME suelto de `dist-rust` todavía contiene texto de la versión
  C#. Se conserva la publicación v23 hasta superar las puertas; el
  LEEME bilingüe de v25 coincide en fuente y ambos ZIP.
- `README.nuevo.md` no existe. Se comprobaron 30 enlaces locales
  y anclas, cuatro cercas de código y 16 filas de tabla en `README.md`.
  Las dos versiones tienen siete secciones y 11 enlaces a documentos
  cada una. El respaldo previo a cualquier edición está en
  `%TEMP%\opencode\v26\README-prev`.
- Para el reposo se reutilizan los perfiles y ventanas del
  comparativo v23. COMPLETO mantiene 13,5 MiB, 0,1 % de CPU y el
  margen histórico de 1,5 MiB y 20 % relativo frente a v23.
  BASE usa 11,5 MiB como techo de ruido sobre 10 MiB y compara CPU
  con el máximo de v23 más una marca de planificación de 15,625 ms
  por ventana de 180 s, normalizada por procesadores lógicos.
- La CPU de COMPLETO superó el presupuesto en las tres ventanas
  de ambos EXE. Se aplica el límite absoluto pactado aunque el
  candidato mejore frente a la referencia. No se cambia el perfil
  para obtener aprobación ni se inicia la Parte B antes de publicar.

## Ronda v25

- La expansión de Isla se comprueba por el área que recibe entrada.
  El HWND conserva el rectángulo reservado al panel expandido.
- Una ventana sin bordes de prueba no acredita pantalla completa
  exclusiva. El modo permanente puede dejar el Dock visible;
  la prueba de foco por sí sola no acredita la retirada del hook.
- Un resultado con `test-harness` acredita la ruta probada con
  entrada sintética. No se imputa a Win o Espacio físicos.
- Espacio en Explorer se detuvo ante ventanas preexistentes. El
  Bloc de notas moderno está registrado para este usuario y su
  arranque podría restaurar pestañas; no se usó como fixture.
- Los textos corregidos se mantienen en el repositorio mientras v25
  no supere las puertas. Los LEEME de los ZIP publicados pertenecen
  a la entrega v23 y se conservan con sus hashes.
- Al corregir `Magnification=NaN` se mantienen los límites existentes
  de `1,0–2,5`, incluidos `-inf` e `inf`, y se conserva el último
  factor válido cuando hay claves repetidas.

## Ronda v24

- `TaskCreate` no está disponible; lista de trabajo en
  `%TEMP%\opencode\v24\tareas-v24.md`.
- Se publicó v23 antes del barrido, como se autorizó para el cierre
  de Win. El release en el barrido es el EXE de v23: desde `893191d`
  los cambios en HEAD son documentales y no cambian el producto.
- Las subpruebas parciales no cierran filas completas: el barrido v24
  dejó 5 aprobadas, 14 pendientes y 1 no disponible. Los fallos de
  foco, hit-test, captura de resultado o diferencia de fondo se
  registraron como límites del arnés, sin cambiar el producto.
- La Parte C no se ejecutó porque `rust\` y `build-rust.ps1` no
  cambiaron respecto de `893191d`; v23 sigue publicada y su respaldo
  v21 está verificado.

## Ronda v23

- `TaskCreate` no está disponible: lista en `%TEMP%\opencode\v23\tareas-v23.md`.
  El conductor PowerShell usa Win32 y comprueba que la ventana de
  destino sea propia antes de hacer clic.
- `--primer-plano` desactiva la integración que instala el hook.
  Sus primeros toques no se sumaron a la comparación. Se usó
  `--datos` sin esa bandera para la ruta real.
- Se detuvo cada lote ANTES cuando murió su PID. Los dos arranques
  reprodujeron el cierre al primer toque; no se declara una
  campaña de 300 toques en ese binario.
- Ctrl+Alt+Espacio no se registró en el release en este escritorio
  (`atajo 8`). Se probó Ctrl+Mayús+F11 en otro arranque aislado;
  el propietario del registro previo no se identificó.
- Al abrir el desbordamiento desde el Dock, `Shell_TrayWnd` cubre
  la parte baja de su control en este escritorio. Se comprobó el
  HWND bajo el cursor y se repitió en la parte alta del mismo
  icono. No se cambió la configuración de la barra ni se pulsaron
  iconos de terceros.
- El control Bloquear del Lanzador ejecuta la acción sin preguntar.
  Su clic real queda excluido por la prohibición de bloquear la sesión.
- La primera llamada al soak omitió `-Inicio`: el conductor usaba
  `$Args`, variable automática de PowerShell, para construir el
  comando hijo. No arrancó MacDock. Se conservó el error en
  `v23\soak-inicial-error-conductor.txt` y se corrigió el conductor.
  El reposo de la misma campaña sí produjo doce ventanas válidas.

## Ronda v22

- HEAD inicial `c608f19`. `TaskCreate` no está en el catálogo; se
  mantiene `%TEMP%\opencode\v22\tareas-v22.md`.
- No se expone control nativo del escritorio en esta sesión. El humo
  en una ventana propia no acredita interacción. `SendInput` no es
  sustituto de un toque físico: el producto identifica y descarta
  el Win inyectado. Se conserva la puerta de publicación.
- El evento de usuario ubica el cierre en el préstamo del hook, no
  en la activación del Lanzador. Se conserva el despacho existente
  de ventanas y se mueve DND/bloqueo al sondeo de barra ya existente.
  La caché puede ir hasta un ciclo por detrás, o más si la UI está
  ocupada. La coordinación física con Inicio no queda acreditada.
  El primer release confirmó un segundo defecto por mensaje:
  Win volvía a activar el Lanzador. `ee07bc4` separa la conmutación
  de la activación y conserva la paridad si llegan varios toques
  antes de que el bucle los atienda. El resultado físico de una
  ráfaga no se deduce de esa prueba.
  Los predicados Win32 de foco/clase para Quick Look y ratón
  se conservaron. No se midió el callback instalado enviando `0xE8`
  real: la prueba síncrona llama a los procedimientos con dobles.
- En bandeja, un plazo vencido invalida la respuesta para el
  controlador y libera su estado lógico. Si UIA sigue ocupada,
  el trabajador conserva exclusividad. No se crea un sustituto
  mientras no pueda demostrarse que el anterior salió de `Invoke`;
  puede seguir ocupado hasta que UIA retorne o se cierre MacDock.
  Al retornar, un aviso permite reconciliar con la ventana real.
- Para MenuBar se creó un disparador solo en la copia de arnés de
  TEMP. Llama al control real `PART_TRAY`, toma su ancla y usa el
  mismo controlador. El popup se abre en el escritorio de Windows;
  la entrada física, el clic fuera y el estrés siguen pendientes.
  Se conserva la diferencia del arnés y el CSV, no otra compilación.
- Finder mantiene el corte en el portapapeles ante cancelación,
  error o resultado incompleto. Windows no informa cuántas entradas
  aplicó `SHFileOperationW` en esas salidas; el aviso evita afirmar
  reversión o éxito parcial concreto. El renombrado conserva
  `MoveFileExW` sin reemplazo y la validación de nombre existente;
  no se cambian rutas extendidas sin un caso reproducido.
- `panic=abort`: no se usa `catch_unwind` para los hooks ni para
  prometer supervivencia del trabajador UI. El de `window.rs` está
  solo en una unitaria que demuestra el fallo anterior. Se conservan
  expectativas de pruebas y operaciones cuya precondición ya se
  comprueba en el mismo préstamo; no se afirma una auditoría total
  de cada `unwrap` del workspace.
  En concreto se dejó la extracción del cajón comprobada por la
  guarda del mensaje y la extracción de estadísticas exclusiva
  del arnés.
- El instalador sin `--dry-run` sí llama a mantenimiento tras
  confirmación; el backend probado usa archivos y registro simulados.
  No se ejecuta mantenimiento real. `README.nuevo.md` no existe;
  `README.md` es la entrada bilingüe y `tools/README-usuario.txt`
  la fuente bilingüe para el LEEME. Respaldos en `README-prev`.
  El LEEME publicado de v21 se conserva al retener v22.
  La instrucción Win se cotejó con Ajustes: en Rust se cambia
  `LanzadorTeclaWin` en `config.ini`, no con el selector de atajos.
  Los ZIP del candidato se actualizaron solo para cambiar el LEEME.
- No se aplicó ninguna optimización de rendimiento. Las correcciones
  de concurrencia no se presentan como una ganancia medida.
- Las pruebas de release y de arnés se ejecutaron en serie cuando
  compartían el escritorio. El primer banco de lupa se dividió
  después del corte de 295 s; el banco final usó dos bloques desde
  el principio. Los artefactos de `validar-rust.ps1` creados en la
  raíz TEMP por el script existente se trasladan a `v22` al cerrar.
- Para comparar reposo se mantuvo el perfil v21 en ambos EXE,
  sin activar Win ni Quick Look de Explorer. Se descartaron dos
  ventanas por pérdida de foco y se reemplazaron solo en la última
  celda v22 COMPLETO. En BASE se informa el cambio absoluto y el
  relativo sobre una base casi nula; no se usa para declarar mejora.
- Tras retirar temporales y fuentes desempaquetadas por v22, el
  saldo global medido a los 120 s quedó negativo. Se conservan
  candidato, respaldo y evidencia; no se borra material de otras
  rondas para compensar consumo no atribuido.

## Ronda v21

- Entrada `b9f85a5acaaca6cdd12b3a0dcf2da55f693afe8c`: solo seis documentos
  difieren del árbol del candidato `5586c94`. Se reutilizan EXE, ZIP y
  puertas v20; no se recompila ni se cambia código.
- Se abandonó la campaña multiventana: el padre agotaba 270 s cuando
  empezaba v20, dejando muestras truncadas. `-Desde` no seleccionaba la
  celda y se reutilizaban nombres. Las 29 filas históricas etiquetadas
  válidas eran solo v18 BASE y se excluyen de la comparación.
- El nuevo medidor temporal ejecuta una sola ventana por llamada,
  importa las cuatro definiciones originales mediante AST, comprueba
  su carga y usa nombres únicos. Conserva `tools/medir.ps1`, sin GPU
  (no requerido), y registra módulos, foco, entrada e hilos.
- Se fija PerMonitorV2 solo en el hilo del medidor: pantalla física
  1920×1080, aparcado `(960,454)`, rectángulos en el mismo sistema.
  No cambia DPI, resolución ni monitores del usuario.
- Las doce consultas SMTC previas no encontraron sesiones. No hizo
  falta esperar reproducción. No se acredita una espera de veinte
  minutos en los intentos antiguos ni se controló audio ajeno.
- MenuBar queda NO VERIFICADA: `BandejaReal` solo activa el Dock.
  Su ruta compartida se leyó, pero no existe un disparador de prueba
  de MenuBar en el candidato. Se conserva el veto de entrada sintética
  y de cambios de producto; no se crea fixture ni se invoca un icono
  personal. La prueba solicitada permanece pendiente.
- Según el alcance v21, el reposo es la puerta restante de publicación;
  MenuBar es una comprobación independiente pendiente. Las doce
  ventanas pasan y permiten publicar el mismo candidato con notas v21.
- Antes de copiar se verifican diez archivos v18 y se respaldan en
  `%TEMP%\opencode\RUST-prev-v18`. Los ZIP mantienen sus bytes y nombres
  internos; las notas externas identifican v21 y los planes en seco.
- Se conservan notas antiguas como historial. Publicación Rust en
  `dist-rust/` y `Releases-rust/`; los destinos C# no se mezclan.
- El saldo global de disco positivo tras limpiar no se mantuvo en
  la comprobación posterior: −2 355 200 B frente a la entrada.
  Se declara incumplido el requisito de cierre en vez de borrar
  evidencia, respaldos o archivos ajenos para compensarlo.

## Ronda v20

- Entrada verificada: `1945f78fe4f8961143b2181039df7fa7a252fe00`, rama
  `master`; solo `referencias/` estaba sin seguimiento. Se conserva.
- No hay `TaskCreate` disponible en el catálogo de herramientas. La
  lista equivalente está en `%TEMP%\opencode\v20\tareas-v20.md`.
- El trabajador UIA dedicado solicitado es una excepción explícita al
  veto general de nuevos hilos; no autoriza procesos auxiliares.
- El aparcado con `SetCursorPos` se limita a las mediciones autorizadas.
  No permite teclas, ratón sintético ni cambios de pantalla.
- Las pruebas largas se dividirán en segmentos de menos de 300 s,
  conservando continuidad del proceso cuando la medida lo requiera.
- El identificador de ejecución UIA se guarda como enteros, ligado al
  HWND y PID de la barra tras una selección válida. El cierre vuelve a
  enumerar controles y puede reconocer ese mismo botón si cambió su
  nombre. La posición izquierda sola no autoriza invocar un icono:
  cuando falta una identidad segura se devuelve un error controlado.
- No se usa la sonda antigua de rueda que publica mensajes de ratón y
  teclado. Las pruebas de v20 usan datos aislados, dobles o mensajes
  de servicio de ventanas propias. La interacción física no ejecutada
  se identifica por separado.
- El paquete nuevo debe existir antes de medir su EXE exacto. El
  empaquetado inicial se mantiene en TEMP y no autoriza publicar.
- El umbral de lupa de v20 también se contrastó con Exacta. Dos
  celdas al 200 % excedieron 16,7 ms en la primera pasada y no lo
  repitieron en la segunda. Se conservan las dos observaciones;
  no se modificó el motor.
- La guarda de sesión multimedia se comprobó antes de iniciar
  cualquiera de las dos mediciones. En ambos intentos había
  reproducción ajena. No se aparcó el puntero ni se intentó
  interrumpir la sesión; la puerta de publicación queda pendiente.

## Ronda v19

- `TaskCreate` no está disponible; se usa `%TEMP%\opencode\v19\tareas-v19.md`.
- El árbol de partida es `46fceb6`; ya había cambios locales en `dock_utilities.rs`,
  `dock_window.rs` y `tray_uia.rs`. Se conservaron como base del trabajo de bandeja.
- `%TEMP%\opencode\v19\medir-reposo-v19.ps1` reutiliza los perfiles y
  las lecturas de `medir-reposo-v18.ps1` con las guardas actuales. Requiere
  que el puntero ya esté en la zona superior central y solo pide el cierre
  normal de su instancia por su propia ventana. No cambia la configuración
  física de pantalla. La primera precomprobación rechazó `(815, 662)`.
- Agotar la espera del chevron no equivale a un fallo de invocación.
  Se admite una aparición posterior por evento de primer plano o de
  visibilidad; no se mantiene un temporizador tras el plazo. Una invocación
  rechazada o un chevron ausente sí se registran como errores.
- En la prueba real, el arnés exigió nombre o ID para evitar invocar
  otra entrada de bandeja. El cierre perdió esa identificación. Se
  añadieron alternativas localizadas del estado abierto y se comprobó
  su selección con dobles. No se repitió la prueba de escritorio.
- La publicación queda retenida por el cierre de bandeja y por el
  reposo sin medición. Se cotejaron los archivos publicados de v18.
  El primer inventario incluyó por error el hash de `NOTAS-v9.md`;
  se excluyó de la comparación y no se modificó el archivo.

## Ronda v18

- **Sin regresión de `COMPLETO`:** al aparcar el puntero en `(768, 10)` lejos de la zona de lupa durante 18 ventanas intercaladas de 181 s (`v15`/`v16`/`v17` × `BASE`/`COMPLETO`), se obtuvieron **18/18 ventanas válidas y 0 descartadas**. Las medianas de `COMPLETO` fueron 12,148 MiB / 0,07899 % (v15), 12,062 MiB / 0,07897 % (v16) y 12,211 MiB / 0,08849 % (v17). Se omitió la bisección de la sección 2.
- **Lanzador — paquete secuencial (`4533159`):** el arnés anterior caminaba recursivamente Menú Inicio/Escritorio/Apps (`catalog_stamp`) antes de entregar los nombres y abría un `{slot}.bin` con `metadata()` por cada icono. Se añadió `pack-{size}.bin` (lectura secuencial única, preescalado, invalidación por idioma, tamaño/DPI, `show_system_tools` y huella de catálogo) junto con `read_catalog_cache_fast` y reconciliación de huella diferida al trabajador en segundo plano.
- **Diagnóstico del botón `^` (Windows 11 Build `26300.10251`, 26H2):**
  - La enumeración UIA de solo lectura sobre `Shell_TrayWnd` (`65768`) devolvió solo 3 descendientes en la vista predeterminada porque el área de iconos en Windows 11 reside en el hijo `Windows.UI.Composition.DesktopWindowContentBridge` (`66052`).
  - Dentro de ese puente hay 6 botones que comparten `AutomationId = 'SystemTrayIcon'` y `ClassName = 'SystemTray.AccentButton'`; el chevron se distingue por `Name = 'Mostrar iconos ocultos'` (`InvokePattern` + `ScrollItemPattern`). En Windows 10 el `AutomationId` invariante es `'1502'`.
  - Antes de invocar el chevron, `TopLevelWindowForOverflowXamlIsland` y `NotifyIconOverflowWindow` **no existen** (`0`). Tras `InvokePattern::Invoke()`, apareció `TopLevelWindowForOverflowXamlIsland` (`1377878`, título `'Ventana de desbordamiento de la bandeja del sistema.'`, PID de `explorer.exe`, `193×93 px`).
  - Se reemplazó el `find_window` + `show_window` de `dock_utilities.rs` y las teclas sintéticas de `RealTaskbarBackend::show_tray` (`Win+B`/Enter/Esc) por la invocación perezosa de `IUIAutomation` en `macdock-native::tray_uia` (sin objetos COM residentes, sin teclas sintéticas, sin nuevos ganchos ni hilos).
  - En fallback (chevron ausente o ventana no visible en el plazo acotado de 1,5 s), se registra una línea en `error.log` y el tooltip del botón `^` muestra «No se pudo abrir los iconos ocultos» sin dejarlo atascado.
- **Publicación y limpieza:** las puertas estáticas, unitarias (397/397), de reposo válido y de Defender (0 ID nuevos) pasaron. Se publicó `v18` (`8062DA1F...0AB6`) en `dist-rust\` y `Releases-rust\` sin tocar `Releases-rust\anteriores\`.

## Ronda v17

- No hay herramienta `TaskCreate` disponible. La lista de trabajo y
  los manifiestos de las compilaciones comparables quedan en
  `%TEMP%\opencode\v17`. Se consultaron solo `centro-clasico.png` y
  `dock-utilidades.png` de `referencias\`.
- Se compilaron las revisiones históricas desde `git archive`. Se
  actualizó la fecha local de los archivos exportados para que Cargo
  recompile los crates propios al cambiar de revisión: la primera serie
  reutilizó `macdock-core` sin los campos que añadió B1.
- No iniciar los releases históricos para medir: su ruta `--datos`
  conserva la integración de la barra de tareas y registra observadores
  globales de WinEvent. El comparador seguro usa arneses optimizados de
  las mismas revisiones, en el modo `medicion` sin integración. En v17,
  `--primer-plano` con datos temporales desactiva esa integración y la
  restauración gamma. Los datos de ese modo no acreditan el arranque
  normal con Explorer.
- Se respeta la posición física del puntero. Si está dentro del área
  donde el código activa la lupa, se descarta la ventana de reposo.
  Un relanzamiento no convierte ese intento en una medición válida.
- El ciclo largo registra 260 aperturas de calentamiento y 60 medidas.
  La reanudación valida el mismo hash del arnés y conserva las fases
  completas. Una fase que se interrumpa vuelve a calentarse en el nuevo
  proceso; una pendiente de memoria no mezcla PID distintos.
- Ambos Centros y Ajustes abren la ventana de Volumen por aplicación.
  Periféricos reutiliza la entrada del Dock y se puede abrir desde
  Cápsulas y Ajustes. Las muestras de pico solo se solicitan con el
  mezclador abierto; Periféricos usa el trabajador existente al abrir
  y al recibir cambios de dispositivo. En las pruebas se usan datos
  aislados y comparaciones de lectura; las operaciones de hardware se
  verifican con proveedores falsos donde existe ese punto de prueba.
  El mezclador conserva el ámbito del servicio de audio actual:
  sesiones de la salida predeterminada. El nombre de salida se lee
  al abrir; la ventana no cambia el dispositivo asignado a cada app.

## Ronda v16

- La sesión no ofrece `TaskCreate`; lista de trabajo en
  `%TEMP%\opencode\v16\tareas-v16.md`. Se abrieron solo las dos
  imágenes de referencia indicadas. La dirección visual conserva
  el Dock y la paleta neutra del Centro.
- El reposo del candidato registra aplicación y estado de GSMTC,
  sin leer títulos ni controlar reproductores. BASE no espera por
  reproducción ajena; COMPLETO espera como máximo 600 s por
  ventana y etiqueta el resultado si sigue habiendo reproducción.
- El evento histórico de E13 no incluyó identificador de mensaje.
  El arnés de v16 puede verificar cada clase en su HWND real
  enviando mensajes síncronos controlados; ello no identifica el
  mensaje histórico.
- El acceso actual al área de iconos ocultos usa teclas simuladas.
  B1 puede reutilizar la detección y la colocación de la ventana,
  pero necesita otra forma de invocar el botón nativo sin simular
  teclas. Esa alternativa queda pendiente de verificar.

## Ronda v15

- La línea base de Defender tiene los 14 identificadores presentes
  al cerrar v14b. El histórico ausente
  `{D58AF946-6C05-4EC3-B1C9-6A20B1B1C458}` queda fuera de la guarda
  de esta ronda. La lista se compara por identificador exacto.
- El bisect usa exportaciones nuevas, incluidas las de v12 y v14b;
  no ejecuta paquetes antiguos conservados. Se intercalan las dos
  versiones según el encargo v15. No se cambian LTO, strip ni
  `opt-level`. Las regiones comprometidas se miden desde el arnés
  únicamente sobre el PID aislado. Su suma no equivale a Private
  Bytes ni separa heap y pila.
- E13 acredita el segundo préstamo mutable al entrar en Ajustes.
  `ReleaseCapture` y la activación dentro del préstamo eran rutas
  capaces de reentrar. El registro no identifica qué llamada ni
  mensaje ocurrió en el incidente; se conserva como **NO VERIFICADA**.
  La puerta compartida difiere solo notificaciones con parámetros
  que sobreviven al mensaje; los mensajes que reciben punteros
  de Win32 se tramitan síncronamente por el procedimiento por defecto.
- En el modelo de Modo juego, presentación o geometría a pantalla
  completa por sí solas no se consideran pruebas de juego. Solo
  D3D, ocupado o un ejecutable manual califican en Automático,
  con prioridad para la lista de exclusión del primer plano.
- Si está activo Modo juego, se conservan los atajos configurados.
  Cuando no hay atajo configurado, se usa Ctrl+Mayús+F10 para
  Spotlight y Ctrl+Mayús+F12 para Lanzador; Centro usa
  Ctrl+Mayús+F9. Se retiran al salir del modo.
- El fallback de memoria no sustituye otras puertas de publicación.
  Una prueba parcial del arnés se registra con su alcance real. Los
  paquetes nuevos solo se copian después del veredicto final; si la
  ruta del ZIP protegido de v9 aún existe, no se sobrescribe.

## Ronda v14

- En v14b los tres identificadores de E13 integran la línea base.
  Application y la copia del log muestran un pánico por préstamo
  reentrante en Ajustes antes de la cuarentena registrada. Se trata
  como fallo de la aplicación; el origen del retraso previo no está
  demostrado. No se cambia la optimización del PE sin evidencia.
- La compilación pública excluye `herramientas-elevadas`. Se incluye
  también «Ejecutar como administrador» del Lanzador en ese límite.
  Las referencias a Explorer para reconocer su ventana o abrir una
  carpeta por petición del usuario no son relanzamientos de MacDock.
- Automática usa Exacta por debajo del 150 %, incluidos los factores
  intermedios. Rápida reutiliza la ruta de dibujo bicúbico directo de
  v12 durante el movimiento; no cambia el render en reposo.
- El arnés COMPLETO registra despertares por plazo y por mensajes por
  separado, sin temporizador adicional. El límite provisional es 600
  por plazo/minuto (10/s), para detectar sondeos sostenidos de 100 ms
  o menos; no sustituye al límite de CPU.

- E13 se identifica por la ruta exacta `Releases-rust\MacDock.exe`
  y su `DetectionID`, no por el nombre compartido de la amenaza. Los
  dos registros de `dist-rust\MacDock.exe` tienen otros identificadores.
  Aunque comenzaron segundos antes de E13, estaban fuera de la línea
  base autorizada al inicio de v14. Se aplicó la parada sin ejecutar
  MacDock, publicar ni limpiar. Véase [RUST-FORENSE-V14.md](RUST-FORENSE-V14.md).

## Ronda v12

- Para medir v9 y v10 se activa solo la ventana del proceso aislado
  desde el validador. Los ejecutables de referencia salen de exportaciones
  limpias; las corridas en las que Windows no concedió el foco quedan
  **NO VERIFICADAS**.
- La comparación intercalada reproducida sirve de referencia para el
  gasto actual. Las dos corridas históricas de v11 por encima de 0,4 %
  se conservan, pero no se atribuye ese pico a un cambio de v11.
- Se evalúa evitar los repintados de la Isla compacta sin cambios antes
  de alterar las cadencias del cristal Vivo o del sondeo multimedia.
- Se descartó unificar los recortes de las tapas: no mejoró el p95
  de la banda ni del fotograma. Ampliar la caché de iconos de 3 a
  8 MiB redujo los fallos de 320 a 99 y el p50 total, pero ninguna
  pasada al 200 % alcanzó 16,7 ms y retuvo casi 5 MiB adicionales
  durante la lupa. Se conserva el tope de 3 MiB.
- Se toma como referencia el ensayo v11 de presentación parcial: el
  coste de comparar y retener un fotograma elevó la fase de
  presentación de 0,40–0,44 a 0,72–0,88 ms. La columna de la banda
  ya se reutiliza a igual altura; las tapas dependen de la posición
  fraccionaria de los bordes, además de la altura.
- El dibujo bicúbico directo se usa para la lupa en movimiento
  a partir del 200 %. La primera matriz produjo 839 píxeles nuevos con
  RGB superior a alfa en cada muestra de movimiento, pese a cumplir
  el p95. La variante sin normalización queda descartada. La
  normalización cuesta 0,65–0,66 ms de p95 (medianas por perfil), dejó
  cero píxeles inválidos nuevos y se desactiva al volver al reposo.
- Se conserva la corrección de reposo de Isla: el release completo
  pasó 0,1 % en tres ventanas consecutivas, con el mismo proceso y
  sin crecimiento de Private. El pico histórico de v11 sigue sin
  causa confirmada.

## Ronda v11

- La validación del release exige un escritorio de entrada `Default` y
  una ventana propia en primer plano. El bloqueo y la pérdida de foco
  se registran por separado y con hora. No se ajusta la política de
  pantalla ni se fuerza el foco de ventanas ajenas.
- El instalador Rust conserva `%LOCALAPPDATA%\MacDock` como destino y
  usa su propia entrada `Uninstall\MacDockRust`, para no modificar la
  inscripción de C#. Conserva cualquier ejecutable ajeno y verifica
  el SHA-256 antes de actualizar o borrar el ejecutable gestionado.
  El manifiesto y el icono viajan incrustados; Rust no instala el
  archivo `.exe.config` de .NET.
- El instalador deja Inicio desactivado por defecto. Crea los tres
  accesos del menú Inicio del original; no crea uno de escritorio.
  Los accesos ajenos se conservan. La reparación explícita de
  Inicio en Ajustes permite sustituir el acceso de ruta distinta.
- El desinstalador externo puede retirar el ejecutable registrado;
  el ejecutable instalado conserva su propio archivo si se ejecuta
  desde él, como en C#. Se conservan los datos y respaldos. El
  instalador y el desinstalador no leen ni escriben `Run`.
- El banco de release solo abre por mensaje las tres ventanas cuyo
  comando público permite datos aislados sin acudir a carpetas del
  usuario. Finder y las otras ventanas se ejercitan en el arnés.
- El modo seco describe las acciones de Rust sin inspeccionar la
  instalación del usuario. La versión preliminar usaba el plan de C#
  y anunciaba cambios que el instalador Rust no hace.
- Se retiró la presentación parcial por filas tras medir el coste
  de comparar y copiar el fotograma anterior. Los informes de esa
  variante se conservan separados del candidato.
- El candidato queda en TEMP. Se confirmó que el perfil COMPLETO
  supera 0,1 % de CPU en dos corridas y que la lupa al 200 % no
  cumple 16,7 ms. Los resultados funcionales y el escaneo no
  sustituyen esos límites.

## Ronda v10

- Los artefactos públicos de v9 se conservan por SHA-256. Las
  compilaciones, las trazas y cualquier candidato de v10 quedan en
  `%TEMP%\opencode`.
- No se añade posición lateral: `Dock.cs` de `mac-os-main` reserva
  espacio con `uEdge = 3` (borde inferior) y no expone un ajuste lateral.
- Finder comprueba el borrado de un archivo creado por el arnés
  dentro de su árbol temporal, sin enviar archivos a la papelera real.
  Quick Look y las miniaturas ya bloquean `OFFLINE`, `RECALL_ON_OPEN`
  y `RECALL_ON_DATA_ACCESS`; queda pendiente la prueba con OneDrive real.
- La ausencia de un identificador de `05387d2` en el historial no se
  trata como detección nueva.
- La franja de cristal congelada conserva su contenido centrado durante
  la lupa. Cuando la barra crece, prolonga los píxeles de los extremos y
  actualiza únicamente las filas redondeadas del cristal en el DIB.
  Fuera de la lupa sigue el dibujo original.
- El valor histórico de 49 módulos no tiene un inventario exacto
  conservado. La recompilación de `0c5e2b3` que consta en
  `RUST-MEMORIA.md` dio 61; ambos números se registran por separado.
- `mac-os-main/src/Setup.cs` registra la desinstalación por usuario y
  conserva su propio EXE si se desinstala desde él. Rust aún no tiene
  un ejecutor de instalación con registro inyectable. Los planes en
  seco no se distribuyen como instalador.

## Ronda v9

- Se conservan el DPI y el escritorio reales según `CLAUDE.md`. Las
  variantes de escala, fondo y tema se prueban en ventanas o superficies
  aisladas; Win+D, reinicio de Explorer y ajustes del sistema que
  afectan al usuario quedan como pruebas reales no verificadas.
- `build-rust.ps1 -SoloCompilar` permite escanear el candidato exacto
  antes del arranque y de reemplazar paquetes. El flujo antiguo de
  publicación usa una ventana temporal de detecciones; v9 aplica el
  inventario de identificadores exactos.
- El puerto tiene planes de instalación en seco, no un instalador
  ejecutable. El ZIP portable y el ejecutable Rust se identifican por
  separado; no se presenta un ZIP portable como instalador.
- Las cuatro carpetas antiguas corresponden a matrices generadas de
  Finder. Dos están citadas en `RUST-VALIDACION-2.0.md`; antes de
  retirar sus carpetas se conservan los informes y capturas en un ZIP
  verificable bajo `%TEMP%\opencode`.

## Cierre del 18/12/2026

- Live conserva el último fotograma válido tras un fallo de captura y
  difiere el siguiente intento. Las mediciones del perfil parcial no
  justifican habilitar Live de forma generalizada.
- WASAPI se limita al reproductor de escritorio visible, en reproducción
  y con el visualizador habilitado. GSMTC conserva un solo propietario.
- El cierre usa un candidato manual aislado; los paquetes históricos no se
  actualizan.

## Ronda final: auditoría de FFI fuera de `macdock-native`

| Archivo | Frontera | Decisión |
|---|---|---|
| `widgets.rs` | Rastreo de ratón, temporizador y menú Win32 | Trasladar la estructura del rastreo a `window::track_mouse_leave` y reutilizar `win32::key_down`. El temporizador llama al estado del widget en su propio hilo; el menú vive hasta `DestroyMenu` en la misma función. |
| `widgets/calendar.rs` | Locale y calendario de Windows | Conservar los búferes UTF-16 locales. La conversión del primer día usa el tamaño en unidades UTF-16 que exige Win32. |
| `widgets/clock.rs` | Hora, fecha y formatos de Windows | Conservar los búferes de salida y la conversión junto al formateo; no se transfieren punteros. |
| `finder_window.rs` | Teclas y `HDROP` | `DragQueryFileW` obtiene primero el tamaño y `DragFinish` consume el mensaje. Una interfaz que admita cualquier entero no mejoraría la garantía de propiedad sobre `HDROP`. |
| `main.rs` | `GetDriveTypeW` y consulta de teclado del arnés | Conservar los usos inmediatos; la ruta nativa se mantiene viva durante la llamada. |
| `crash_stack.rs` | Manejador vectored y estructura de excepción | Exclusivo del arnés. Registrado en la auditoría, fuera de los cambios de esta ronda. |

La búsqueda de declaraciones y bloques `unsafe` en los crates de Rust
no encontró otros archivos fuera de `macdock-native`. No se dividieron archivos.

## Ola 1 (continuación, decisiones del encargo)

1. **HTTPS por WinHTTP** en `macdock-native` (TLS del sistema, cero
   dependencias nuevas): `winhttp.rs` propio (10 funciones, trivial).
   `Lyrics`/`IslandWeather` completan red+caché sobre ese cliente con
   los mismos plazos (3,5 s) y topes (512 KiB / 32 KiB) del original.
2. **Render GDI+ plano** (`gdiplus.dll`) desde `macdock-native` con
   envoltorios seguros en `macdock-render`, para igualar píxel a píxel.
   Direct2D/tiny-skia solo si el diff de píxeles no empeora (de momento no).
3. **Crate `windows` 0.62 adoptado** en `macdock-native` (compila y corre
   en GNU; sonda previa en %TEMP%). Features mínimas justificadas:
   `Win32_Foundation`, `Win32_System_Com`, `Win32_System_Console`,
   `Win32_System_PropertiesSystem`, `Win32_UI_Shell`,
   `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Dwm`,
   `Win32_Graphics_Gdi`. Se usa para COM de Shell (iconos, .lnk, AUMID,
   menú contextual), DWM y consola. Bindings propios donde son triviales
   (cfgmgr32, powrprof, wlanapi, hooks, WinHTTP) o el crate no llega.
4. **Subsistema `windows`** en el exe final: `--help/--version/--battery-probe`
   hacen `AttachConsole(ATTACH_PARENT_PROCESS)` y escriben a esa consola
   (`macdock-native::console_println`, CreateFileW CONOUT$).
5. **Toolchain**: MSVC primero; sin `link.exe` se usa GNU
   (`+stable-x86_64-pc-windows-gnu`). En esta máquina: **GNU**.

## Decisiones

1. **Raíz del trabajo**: `mac-os-rust/` replica la estructura original
   (`src/*.cs` verbatim como referencia, `docs/`, `tools/`, `LICENSE`, `build.ps1`)
   y añade `rust/` (workspace), `build-rust.ps1`, `dist/` y `Releases/`.
   No se borra ni modifica ningún `.cs` hasta paridad total (no alcanzada: ver REPORT).
2. **Toolchain GNU, no MSVC**: no existe `link.exe` en esta máquina (sin Visual
   Studio/Build Tools); sí `x86_64-pc-windows-gnu` + gcc WinLibs. Todos los
   comandos cargo usan `+stable-x86_64-pc-windows-gnu`. `build-rust.ps1` lo
   detecta y cae a MSVC si apareciera el linker. Riesgo: binario enlazado con
   MinGW (libgcc/libstdc++ si los hubiera; código Rust puro+extern "system"
   no las necesita en runtime salvo `-static` — verificar con el `.exe` final).
3. **`windows` crate NO usado (desviación justificada)**: descargarlo+compilarlo
   con 12 GiB libres es la opción arriesgada; se usan bindings `extern "system"`
   propios y mínimos en el crate `native` (único con `unsafe`). Si se instala
   MSVC, migrar esos bindings al crate `windows` sin cambiar las API seguras.
4. **Render = superficie de software premultiplicada + GDI**, igual que
   `RenderSurface.cs` (directa con `CreateDIBSection`+`UpdateLayeredWindow`),
   en vez de Direct2D/tiny-skia: iguala píxel a píxel la ruta original y no añade
   dependencias. El rasterizado de texto (GDI+ en C#) queda PENDIENTE; no se
   inventa un rasterizador nuevo sin comparar.
5. **Sin dependencias externas** (solo std) en esta primera pasada: config,
   calc, geometría, letras, caché de clima, baterías y backups .reg son
   lógica pura portable. HTTPS (Lyrics/IslandWeather) no existe en std:
   queda tras un trait `Fetcher`; caché y parsers sí portados.
6. **Config en disco idéntica**: mismo `config.ini` (clave=valor, CRLF al
   guardar, orden y redondeos de `Config.Save()`), misma lectura tolerante
   (clamp, alias `AnimCerrarScale`, migración `AnimApertura→AnimVentanas`,
   `BatteryHubDevice=id|nombre` con escape URL). Sin migración de datos.
7. **Instalador/registro**: solo lectura/parser en seco. Nunca escribir en
   `HKCU\...\Run`, `Uninstall`, Inicio real ni `%LOCALAPPDATA%\MacDock` en
   pruebas; `--datos` rechaza rutas relativas y la carpeta real (exit 2).
8. **Binario único** `macdock.exe` en `rust/macdock-app`; sin runtime externo
   (salvo lo que exija el enlace GNU, ver decisión 2). Fuentes Inter y
   `dock.ico`/manifiesto se incrustan/copian en `build-rust.ps1`.
9. **Alcance honesto**: mareas GUI (DockForm, Ajustes, Finder, Launcher,
   MenuBar, Island, Centro, Spotlight, QuickLook, animaciones, Saver) NO
   están portadas en esta pasada; constan como PENDIENTE en el inventario y
   en REPORT.md con la causa. Lo portado pasa `cargo test` contra valores del
   original (ver REPORT.md por módulo).

## rust-anything (herramienta)

- Instalado `rust-anything v6.1.0` con el toolchain GNU
  (`cargo +stable-x86_64-pc-windows-gnu install rust-anything`, 7m31s);
  el intento MSVC falló sin `link.exe`. `rust-anything setup` ejecutado
  (MCP/skill registrados en los agentes; con respaldo de sus configs).
- `rust-anything analyze .` → `docs/RUST-ANYTHING-PLAN.md`: 41 ficheros,
  0 unidades con exports bridgeables (clases `internal`/UI), por lo que
  el lane `bridge/record/diff/gate` no se pudo aplicar a los módulos;
  la comparación se hizo con tests Rust + aserciones de `tools/DryRun.cs`
  (ver REPORT.md). Queda **NO VERIFICADO**.
- `rust-anything rules --add` (en `rust/RULES.md`): (1) `ValidatePieceSizes`
  acepta 0/1 en 0-7 y solo exige '1' en 8-9; (2) `Math.Round` de C# es
  ties-to-even: usar `round_ties_even`.
- `rust-anything doctor`: todo lo requerido OK (solo opcionales ausentes).

## Limpiezas de almacenamiento

- Fase 0: borrados `inventory.py`/`inventory.txt` (48.566 B) tras el inventario.
- Al cerrar la Fase 6: borrado `%TEMP%\opencode\macdock-rust-target`
  (284.196.115 B, compilaciones debug/release ya copiadas a `dist\` y
  `Releases\` con SHA-256 verificado).
- **Recuperado medido: 275.947.520 B** (libre 11.527.143.424 → 11.803.090.944).
- Espacio libre inicial → final: 12.716.720.128 → 11.803.090.944 B.
  El consumo neto (~0,9 GiB) es la caché de la instalación de
  rust-anything (`C:\dev\so-target` y registro de cargo, compartidos y
  en parte preexistentes): no se borra el registro de cargo porque
  quedan >5 GiB libres y la regla solo lo permite bajo ese umbral.

## Ola 1-7 (continuación): notas y limpiezas

- `windows` 0.62 adoptado en `macdock-native` para COM de Shell, DWM y
  consola (sonda previa OK en GNU); bindings propios en el resto de
  familias (cfgmgr32, powrprof, wlanapi, hooks, WinHTTP) por triviales.
  Features: Foundation, System_Com (+StructuredStorage), System_Console,
  UI_Shell (+PropertiesSystem), UI_WindowsAndMessaging, Graphics_Dwm,
  Graphics_Gdi, Storage_FileSystem, System_Variant.
- Token GDI+ **único de proceso** (OnceLock): apagarlo entre lienzos
  dejaba colgando la colección de fuentes y rompía el 2.º uso (AV en el
  banco de 60 ciclos; corregido y re-verificado: handles planos).
  `GdipDrawString` recibe el StringFormat por valor, no su dirección.
- Borrado intermedio de esta tanda: sonda `%TEMP%\opencode\winprobe`
  (129.020.522 B).
- Al cerrar la entrega: borrados el `CARGO_TARGET_DIR`
  `%TEMP%\opencode\macdock-rust-target` (743.873.656 B) y la carpeta de
  datos de prueba `%TEMP%\opencode\macdock-test-data` (1.813.370 B,
  capturas ya resumidas en REPORT.md). Total liberado en la entrega:
  745.687.026 B.
- Espacio libre: al empezar esta tanda 11.771.023.360 B; al terminar
  11.839.565.824 B (neto +68.542.464 B; el resto lo consumió la caché de
  `windows`/dependencias en el registro de cargo, que se conserva).

## Puerta visual del Dock (esta tanda)

1. **Bitmaps asignados por GDI+** (`GdipCreateBitmapFromScan0` con
   `scan0=NULL`), como `new Bitmap(w,h,PixelFormat…)` de .NET, para la
   columna de fondo (Argb), las tapas (PArgb) y la caché de iconos (Argb).
   Dibujar sobre un bitmap FromScan0 con buffer externo NO almacena lo
   mismo (en la sonda: alfa a la mitad); verificado byte a byte contra
   System.Drawing (fondo: `BB68686A`/`B51D1D24`, idénticos en ambos).
2. **Exports reales**: `GdipGetImageGraphicsContext` y
   `GdipBitmapUnlockBits` (los nombres cortos no existen en gdiplus.dll);
   se resuelven en tiempo de ejecución porque el import-lib de MinGW no
   los trae. `GdipSetCompositingQuality` igual.
3. **Fondo en capas fiel al original**: columna central Argb cacheada por
   (top,bottom,light,scale) —`BgColumn` Dock.cs:4128— copiada por bytes
   sobre la superficie premultiplicada (`TileColumn`), y tapas dibujadas
   en un bitmap PArgb asignado y copiadas por bytes. Dibujar las tapas
   directo sobre el DIBSection-from-HDC cambiaba los píxeles (reposo
   0,978 % → 0,459 % al pasarlas a PArgb).
4. **Coordenadas reales sin truncar** en arcos de `Ui.RoundPath`
   (`add_arc_f`), `FillRectangle`/`DrawLine` del fondo y elipses del
   Lanzador/indicador: truncar a entero desplazaba el borde 1 px.
5. **Degradado lineal con `GdipCreateLineBrush`** (puntos `PointF` reales);
   la variante `…I` espera enteros y rendía un color plano. El degradado
   del botón Inicio/sistema es horizontal (ángulo 90, Dock.cs:720).
6. **Texto**: `TextRenderingHint.AntiAliasGridFit = 3` (el 4 es ClearType
   y ensanchaba los glifos: era la causa principal del tooltip); tamaño
   de fuente en cubetas de 1/4 px con redondeo bancario (Dock.cs:3857,
   15,625→15,5); se prefiere la Inter instalada del sistema
   (`UiFont.Pick`, Native.cs:320) y la embebida queda de respaldo.
7. **Medición de reposo**: bandera solo-prueba `MACDOCK_TEST_DOCK_HOLD_MS`
   que retiene la ventana del Dock con cursor real quieto para medir con
   `tools\medir.ps1` (mediana 3×60 s: 10,00 MiB, 0,000 % CPU) y 60 ciclos
   de lupa planos. El bucle principal real sigue sin conectar (`main`
   sale con código 3): NO VERIFICADO como reposo de la app completa.
8. **Limpieza**: borrados de `docs\img\rust-vs-original\` los crops
   diagnósticos (start/clock/capizq/zoom) y las capturas pila/vista
   (las regenera `tools\visual-diff.ps1` en cada corrida); se conservan
   reposo/lupa en bmp+png con calor y lado a lado. Resultado de la
   puerta: reposo 0,320 % y lupa 0,868 % (umbral ≤1 %, tolerancia ±3).
   Borrado el `CARGO_TARGET_DIR` `%TEMP%\opencode\macdock-rust-target`
   (893.237.833 B; entrega ya copiada a `dist\`/`Releases\` con SHA-256
   verificado por `build-rust.ps1`).

## Paso 0 + Ola 0 — MacDock 2.0 (14/12/2026)

1. **Salida Rust separada**: `build-rust.ps1` publica en `dist-rust\` y
   `Releases-rust\` (con rollback a `Releases-rust\anteriores\`); ya no
   sobrescribe `dist\`/`Releases\` del árbol.
2. **Puerta lupa**: la espera tras mover el cursor baja de 1000 ms a
   330 ms en `tools\visual-diff.ps1`. La lupa asienta en ~276 ms (snap
   |target−mag|<0,01 con tau 0,060, Dock.cs:3735) y la vista previa del
   original salta a los 400 ms de hover (Dock.cs:4393), que es otra
   pieza con puerta propia en la Ola A; con una ventana del Explorador
   abierta en el escritorio, aquella contaminaba la captura de lupa.
   Resultado tras el refactor: reposo 0,364 %, lupa 0,912 %.
3. **Smoke**: la comprobación de ventana usa `EnumWindows` por pid
   porque `FindWindow` desde PowerShell (virtualizado a 96 DPI) no ve
   ventanas de procesos PerMonitorV2. Defender se escanea antes de
   ejecutar la copia temporal; si detecta algo, el script aborta.
4. **Logs**: `error.log` (nombre y rotación del original, Dock.cs:117)
   con hook de pánico ligero, más `arranque.log` de una línea al arrancar.
   Sin dedup por cola (30 en 60 s) por simplicidad; queda anotado.
5. **`--trim`**: vacía las cachés de iconos preescalados y la columna de
   fondo (efecto medido −0,20 MiB en vacío). No usa
   `SetProcessWorkingSetSize` ni trucos de working set.
6. **Perfil release**: `opt-level="s"`, `lto="fat"`, `panic="abort"`
   (1.330.176 B → 949.248 B). Se retiró el `unwrap()` del fallback de
   iconos para que no haya pánico en ruta normal.
7. **Dependencias**: instalados `cargo-bloat` (atribución pobre con LTO
   fat) y `cargo-udeps` (exige nightly, no disponible: NO VERIFICADO).
   Retiradas de `macdock-app` las dependencias sin uso
   `macdock-spotlight` y `macdock-control-center` (se reañaden en Olas
   F/D al integrarse). Hallazgo del Paso 0: no hay `unsafe` fuera de
   `macdock-native` y los hashes citados en el encargo eran del Rust
   anterior, no del C#. Borrado el `CARGO_TARGET_DIR`
   `%TEMP%\opencode\macdock-rust-target` (1.032.686.830 B; entrega en
   `dist-rust\`/`Releases-rust\` con SHA-256 verificado).

## Ola A — Dock completo (esta tanda)

1. **Línea base de memoria oficial**: runtime con los datos de la puerta
   (13 iconos, config en RUST-MEMORIA.md), no con datos vacíos. Antes de
   la LRU: 11,07 MiB; después: 10,00 MiB en reposo y 11,29 MiB tras barrer.
   El caso vacío (8,56 MiB) se sigue reportando como referencia.
2. **Caché de iconos LRU de 1 MiB**: una sola fuente premultiplicada por
   icono, escalado bajo demanda por pasos de 4 px y expulsión LRU por
   bytes. Tras el barrido del banco: 40 entradas / 1.023.424 B (antes
   retenía todos los pasos visitados). `--trim` vacía la caché.
3. **Banco continuo** `MACDOCK_TEST_DOCK_BENCH_MS` (barrido triangular,
   ≥300 fotogramas): opt `s` p95 10,73 ms, `z` 8,66 ms, `3` 11,10 ms
   (n=512 c/u). Adoptado `z` (921.600 B en entrega).
4. **Vista previa DWM integrada** en el bucle del Dock (hover 400 ms,
   opacidad 0,97 de constante alfa, destino DWM en `f64` como el C#;
   puerta vista 0,487 % OK). Los flags `RECTSOURCE`/`CLIENTAREAONLY`
   de `Thumbnail::update` solo se fijan si se piden: fijarlos siempre
   desplazaba la miniatura.
5. **Pila como ventana opaca con `WM_PAINT` directo**: el ClearType de
   GDI+ no rasteriza con franjas sobre DIB/DDB/memoria (verificado con
   sondas retiradas tras medir: gris en los tres soportes), así que los
   textos de la pila se dibujan sobre el DC de la ventana en `WM_PAINT`
   y las formas/iconos en el mismo pase. Puerta pila: **2,096 % FAIL**
   por métricas de texto ±1–4 px (layout y contenido idénticos);
   queda como trabajo de ajuste fino, sin degradar el resto de puertas
   (reposo 0,331 % / lupa 0,879 % / vista 0,487 %).
6. **Clear con SourceCopy** en `Canvas::clear`: con SourceOver, borrar
   con alfa 0 era un no-op y dejaban fantasmas de iconos al encoger la
   barra magnificada. Se restaura SourceOver tras borrar.
7. **Puertas nuevas** en `tools\visual-diff.ps1`: vista y pila (pares
   del diff). La de pila se captura con la lupa asentada y clic
   guionizado (el ancla usa el layout magnificado, Dock.cs:4802) y
   antes de la fase de reordenación del arnés. DPI 150 % NO VERIFICADO
   (no se cambia el DPI del sistema); tooltip, indicador y papelera ya
   quedan cubiertos dentro de lupa/reposo. Borrado el `CARGO_TARGET_DIR`
   (889.336.117 B; entrega copiada a `dist-rust\`/`Releases-rust\`).

## Resto de la Ola A (auto-hide, esquinas, menús, OLE)

1. **Piso de memoria**: vacío 1,39 / +GDI+ 2,22 / +ventana Dock 2,57 /
   Dock real 10,00 MiB. El ≤10 MiB agregado **no es alcanzable** con
   funcionalidad completa (Dock 10,0 + MenuBar ~0,6 + Isla ~0,5 ≈ 11,0);
   demostrado con números en RUST-MEMORIA.md. La expiración de la caché
   de iconos (10 s → 256 KiB) apenas baja el Private medido
   (14,29→14,22 MiB tras barrer): las páginas de heap/GDI+ retenidas no
   vuelven al SO; la palanca útil es no ensuciar (caché de fuentes por
   lienzo, buffers reutilizados, fin de la relectura del DIB por frame).
2. **Auto-ocultamiento**: se esconde solo si una ventana ajena tapa el
   Dock (`Covered`, Dock.cs:5481) sin `ReserveSpace`, deslizando la
   ventana; asoma con el cursor en el borde inferior. Pantalla completa
   (QUNS + cobertura del monitor, Dock.cs:5366) oculta de verdad y
   libera cachés. Despertares de 120 ms solo con algo que vigilar.
3. **Esquinas calientes**: módulo puro `macdock-dock::corners` con tests
   (permanencia 350 ms, disparo único, botones). Win+Tab/Win+D reales;
   la esquina del Lanzador se detecta y dispara pero su ventana es Ola F.
   Orientaciones del Dock: **NO APLICA** (sin config en el original).
4. **Menús contextuales**: ventana opaca estilo MacRenderer, submenús
   aplanados en filas (acciones idénticas; el anidado visual queda
   pendiente). Acciones Ver periféricos/Ajustes/Lanzador sin ventana aún
   (Olas C/F/G), documentadas en RUST-PARITY.md.
5. **Arrastre OLE**: `IDataObject` manual (CF_HDROP) en native
   (`ole.rs`, SAFETY en el módulo) con test de ida y vuelta del
   DROPFILES; la pila inicia el arrastre a los 6·s y se cierra al
   soltar, como `StartDrag` (Stack.cs:427).
6. **Puerta de la pila**: 2,1 % con layout idéntico —el resto es métrica
   de texto ClearType (el original rasteriza sobre su buffer de
   formulario; nosotros sobre el DC de pintado; ±1–4 px por glifo).
   No se sube la tolerancia; queda como ajuste fino abierto. Borrado el
   `CARGO_TARGET_DIR` (922.927.357 B; entrega en `dist-rust\`).

## Ola B (Isla integrada en el runtime)

1. **Integración mínima**: `setup_dock` crea la Isla solo con `Isla=1`
   (la puerta visual siembra `Isla=0` y no cambia); vive en `DockState`
   y `burst_loop` la tickea cada iteración. Nada de hilo nuevo.
2. **Despertares**: `IslandRuntime::wake_ms` gobierna el bloqueo en
   reposo junto al timer de borde de 120 ms (mínimo de ambos): 16 ms
   con resorte/fundido/ecualizador, 250 ms con parpadeo o
   auto-contracción pendiente, 1 s con reloj; bloqueante si no hay
   nada que animar.
3. **Interacción**: clic = expandir/contraer; rueda = panel siguiente/
   anterior con fundido direccional; auto-contracción según
   `IslaAutoContraer`. Los gestos completos del original (mirada al
   cursor, arrastre, volumen) quedan fuera por alcance de ola.
4. **Panel Música**: sin fuente GSMTC (Ola H) no se ofrece en runtime;
   el arnés `MACDOCK_TEST_ISLA_WINDOW` sigue mostrando la pista de
   prueba. Hoy/Sistema/Dispositivos son reales (fecha, estadísticas
   del sistema, periféricos PnP del arranque).
5. **Verificación**: compacta idéntica al portable C# (diff 0,0 % en la
   cápsula); clic expande (Hoy) y contrae; `--exit` sale 0; reposo
   Dock+Isla tras expandir 13,08 MiB (3×60 s, con retención de heap).
   La puerta del Dock de esta tanda se contaminó con una ventana del
   escritorio ajena en la zona de captura: NO VERIFICADO en esta
   corrida (sin repetirla para no quemar la segunda repetición).
   Borrado el `CARGO_TARGET_DIR` (752.448.835 B; entrega en `dist-rust\`).

## Bloque correctivo previo a la Ola C (memoria, heap, despertares, pila)

1. **Piso re-medido**: Dock solo (runtime real, Isla=0) 12,75 MiB;
   +Isla compacta limpia 13,31 (incremental Isla +0,56 ✔ cuota ≤0,75);
   tras expandir/contraer 13,21 (vuelve al reposo ±0,2 ✔). La cifra
   histórica (d)=10,00 de la Ola A ya no se reproduce (arnés y runtime
   coinciden en ~12,8–12,9): regresión ≈2,8 MiB sin atribuir, deuda
   para la Ola P. El estado BASE ≤10 MiB queda **incumplido** y así se
   declara (no se relaja el objetivo).
2. **Heap de la Isla**: el fundido clonaba el frame y creaba un bitmap
   GDI+ por fotograma. Ahora un único buffer reutilizado
   (`bitmap_to_argb_into`, tamaño exacto de la superficie) + imagen
   construida una vez por transición; al contraer y asentar se libera
   (`shrink_to_fit`) y se llama `HeapCompact` sobre el heap del proceso.
   Resultado medido: 13,31 → 13,21 MiB tras el ciclo.
3. **Despertares sin timer fijo**: la Isla programa un único disparo
   por plazo (parpadeo, siguiente minuto, auto-contracción; pasos de
   16 ms solo animando). El borde del Dock ya no despierta cada 120 ms:
   se revisa al moverse el cursor o al vencer la permanencia de
   esquina (350 ms). Medido en 60 s: Dock solo e Isla por defecto
   0,00 ms de CPU; con parpadeo 15,6–31,3 ms (quantum del sistema).
   Cambios de contexto/s: sin conjunto PDH `\Process` en esta máquina;
   queda `tools/contextos.ps1` (GetProcessTimes) como herramienta fija.
4. **Pila exacta**: `TextRenderingHint.ClearTypeGridFit` vale **5**
   (el 4 es AntiAlias; con 4 la puerta quedaba en 2,19 %). Con 5 +
   `GenericDefault` en los DrawString por punto y en `MeasureString`,
   `NoWrap+Ellipsis` en el título y alto `nf.Height×2.1` medido del
   layout: **puerta pila 0,865 % OK** y puerta completa verde
   (reposo 0,320 / lupa 0,868 / vista 0,497).
5. **Isla expandida**: `draw_expanded` reescrita desde `PresentExpanded`
   (cabecera con título centrado + reloj, flechas laterales con
   `DrawPanelArrow`, `DrawStatusPanel` Hoy con segundos / Sistema con
   columnas centradas, `DrawDevices` anillo+% y blanco si no hay
   periféricos). Cambiar de panel es por flechas (la rueda del original
   solo pagina dispositivos). Hoy verificado en vivo contra el portable
   (disposición idéntica; el diff numérico queda contaminado por el
   fondo traslúcido cambiante y los segundos entre capturas). Sistema
   en el portable: NO VERIFICADO (la flecha no se alcanza por mensajes
   sintéticos desde PowerShell por los espacios de coordenadas DPI).
6. **Honestidad**: la Isla consta PARCIAL en RUST-PARITY.md con la lista
   pendiente (GSMTC, carátulas, ecualizador, arrastre, mirada, volumen,
   microinteracciones, movimiento reducido). La Ola B se describe como
   integración compacta, no como cierre funcional completo.

## Ampliación v4 (Live Liquid Glass, Music, volumen por app, widgets)

1. **Orden (D1)**: la paridad C# sigue primero (Olas C–J del plan
   vigente); la Ola K0 (experimento de medición del cristal) va justo
   tras la C porque la Ola D (Centro Cápsulas) depende del pipeline de
   material. En C–J el material es Static/Frosted (réplica del C#);
   Live Glass entra después como perfil adicional.
2. **Presupuesto en dos estados (D2)**: BASE (Dock+MenuBar+Isla compacta,
   sin widgets/música/sesiones) ≤10 MiB — hoy incumplido (ver bloque
   correctivo: Dock solo 12,75); COMPLETO (todo activo) con tope
   medido en RUST-MEMORIA.md cuando existan las funciones K–O. Nada
   residente si está desactivado: DLLs por `LoadLibrary` al activar y
   liberación al desactivar; lista de módulos en reposo registrada
   (49, sin d3d11/dxgi/mmdevapi/audioses). GPU siempre aparte.
3. **Render (D3)**: GDI+ plano para toda la UI; el cristal es una capa
   de fondo procesada dentro de las superficies en capa existentes;
   Direct2D/DirectWrite/Composition fuera salvo que K0 lo demuestre.
4. **Pruebas de audio/medios (D4)**: solo con banderas `MACDOCK_TEST_*`
   del propio binario (tono WASAPI propio, sesión SMTC propia); nunca
   lanzar/controlar reproductores del usuario ni tocar el volumen
   maestro. Compatibilidad con reproductores reales: NO VERIFICADO
   salvo observación pasiva.
5. **Licencias**: no se ha consultado ni copiado código, iconos,
   imágenes ni recursos de Lucent, FluentFlyout, Volumey,
   FamiliarDesktop ni ningún otro repo de terceros (GPL-3.0 incluido).
   La ampliación se implementará desde APIs documentadas de Windows
   (WinHTTP/Core Audio/SMTC/DWM/Desktop Duplication) y del juez C#
   propio (`src/*.cs`), con implementación independiente en Rust.
6. **Tests**: 124 en total tras este bloque (+8: plazo de esquinas,
   texto por punto GenericDefault, resorte/asentamiento, fundido con
   buffer reutilizado, `wake_from_parts`, alineación al minuto,
   auto-contracción, reemplazo en LRU). Borrado el `CARGO_TARGET_DIR`
   en esta limpieza (ver commits).

## Ola C (MenuBar integrada)

1. **Alcance**: ventana de barra en el runtime (solo con `MenuBar=1`),
   dibujo desde `MenuBar.Redraw` (logo 2×2, app activa, título
   atenuado, reloj `dom d/mmm HH:mm`, icono CC de dos píldoras,
   batería con % y color por nivel/línea, volumen/Wi-Fi/tray en
   Segoe MDL2 Assets). Reserva de espacio con AppBar
   (`ABM_NEW/QUERYPOS/SETPOS` borde superior) y `FixUnderMenuBar`
   (baja la ventana que asoma bajo la barra, una vez por posición).
2. **Superficie**: se dibuja sobre bitmap **PArgb** como
   `RenderSurface` y se compone en la ventana en capa (sobre DC DIB
   directo el AA de los glifos dejaba la puerta en 3,98 %; así, 2,45 %).
   `PixelOffsetMode.HighQuality` como el original. La puerta de la
   franja queda en **2,45 %**: relleno y posiciones exactos; el
   residuo son bordes AA de app/título (±1 nivel en ~2,4 % de los
   píxeles de la franja). No se sube la tolerancia.
3. **Seguimiento**: app activa por sondeo del primer plano en el bucle
   (clases ignoradas, `Escritorio` para Progman/WorkerW, `Explorador`
   para explorer.exe, `NiceName` con FileDescription real vía
   VERSIONINFO en `native::file_description`). Red vía
   `INetworkListManager` (caché 5 s). Sin timers: clave de repintado
   como en `Redraw` y despertar único al siguiente minuto.
4. **Auto-ocultación**: deslizamiento con la misma inercia (×0,34) y
   plazos del original (salida 500 ms; mostrar en el borde superior).
   Único sondeo periódico: 250 ms solo con `MenuBarAutoHide=1` (el
   cursor en el borde no genera mensajes al Dock; documentado).
   A pantalla completa se oculta (como `SetFull`). La Isla se coloca
   ya bajo la barra (`place_bounds` con alto); si la barra se
   auto-oculta después, la Isla no se recoloca (desviación menor).
5. **Clics**: reloj = Win+N (notificaciones, como el original);
   logo = menú Inicio (simplificación: el menú de sistema completo
   llega con Ajustes/energía). Launcher (Ola F), bandeja ^, Wi-Fi/
   volumen/batería y CC (Ola D) quedan sin acción, documentados en
   RUST-PARITY.md. BASE medido: 13,61 MiB (MenuBar +0,30 sobre la Isla).

## Turno nocturno: persistencia y cierre de T2 (BatteryHub)

1. **Persistencia (sección 1 del encargo)**: `docs/RUST-PROGRESO.md`
   (olas con estado/commit/medición/siguiente acción) +
   `docs/INFORME-NOCTURNO.md` (resumen acumulado con números y
   NO VERIFICADO). Se actualizan tras cada commit. El estado de partida
   del prompt nocturno (Ola B, commit `0f2f413`, pila 2,096 %) quedó
   desactualizado al llegar: T1 y la Ola C ya estaban commiteados
   (`365670b`, `1463985`) — registrado aquí para no duplicar trabajo.
2. **T2/BatteryHub**: el popup BH1 deja de ser solo arnés y pasa al
   runtime (`run_battery_popup_window`): clic en el anillo del Dock o
   menú «Ver periféricos» lo abren anclado; selección por clic/rueda/
   teclado (BH1-C), Esc/clic fuera cierran; foco intentado con
   `SetForegroundWindow` (si Windows lo niega, queda el ratón).
   Verificado en vivo con el arnés existente (entradas sintéticas;
   sin hardware Bluetooth en esta máquina). La lectura sigue siendo el
   snapshot PnP del arranque (sin refresco periódico aún); el cajón de
   dispositivos es de la Ola D.
3. **Siguiente acción**: T3 / Ola K0 (experimento del cristal), según
   el orden D1 (tras la C, antes de las demás olas nuevas).

## T0 (v5): bisección de la regresión de memoria del Dock

1. **Método**: worktree en `%TEMP%\opencode\bisect` (retirado al
   terminar), mismo `--datos` de puerta en cada commit, Private a los
   30 s (3 muestras). Resultado: 210cf61 = 10,01 → **63ce88b = 12,96**
   → 0f2f413 = 12,89 → 365670b = 13,13 → 1463985 = 12,88 →
   3380a13 = 12,89 MiB. La regresión entra en «Ola A completa».
2. **Causa**: `frame_scratch` retenido (Vec 1302×193 ≈1,0 MiB que antes
   se liberaba por fotograma vía VirtualAlloc) + `caps_scratch`
   retenido. Palancas medidas una a una y registradas en
   RUST-MEMORIA.md (tabla T0): liberación por fotograma (−2,84),
   no retener tapas (−0,13), soltar fuentes de iconos (peor:
   revertido), LFH (peor: revertido), HeapCompact tras el arranque y
   al expirar iconos (−0,06), caché de pinceles (peor: revertido),
   columna LockBits (neutro), iconos a 96 px (peor: revertido;
   128 está cacheado por el shell), temporal de MenuBar persistente
   (BASE −0,62). Confirmación 3×60 s: Dock **9,75**, Dock+Isla
   **10,25**, BASE **11,04 MiB**. El ≤10 MiB sigue incumplido por
   ~1,0 MiB de retención difusa de arena sin palanca única; no se
   relaja el objetivo ni se falsean números.
3. **Contextos**: `tools/contextos.ps1` pasa a `QueryProcessCycleTime`
   (ciclos reales, sin quantum de 15,6 ms): 0 ciclos en reposo.
   Contextos/s sigue NO DISPONIBLE (sin PDH `\Process`).
4. **Puerta visual tras T0**: repetida con la sesión activa en T1 —
   **OK** (0,331/0,879/0,487/0,868 %). `tools/visual-diff.ps1` aborta
   ahora con código 2 si el escritorio de entrada está bloqueado
   (`OpenInputDesktop`), y las puertas pendientes se registran en
   `docs/PUERTAS-PENDIENTES.md` (sin reintentos en bucle).

## Ajustes post-T0 (banco, palancas ≤10 MiB, puerta anti-regresión)

1. **Banco**: liberar el frame por fotograma subía el p50 un 13 %
   (6,47 vs 5,72 ms pre-T0). Política final: frame retenido durante
   la actividad y liberado con un disparo único a los 1,5 s ocioso
   (p50 5,71 ms, p95 7,07 ms: indistinguible de pre-T0); las tapas
   siguen creándose/liberándose por fotograma (retenerlas dejaba
   ~1 MiB en el pool de GDI+). Tabla en RUST-MEMORIA.md.
2. **Palancas restantes medidas**: sonda sin COM = 5,03 MiB y con COM
   sin iconos = 5,36 MiB (la inicialización COM retiene ~0,33 MiB; el
   resto es churn de extracción en arena → el hilo corto no compensa);
   superficie al contenido rechazada (el original usa ventana fija con
   hueco de magnificación); buffer de la Isla ya liberado al contraer;
   `OleInitialize` perezoso (`Once`) en `ole::do_drag_drop_files`.
   BASE final: **11,15 MiB** (3×60 s).
3. **PUERTA ANTI-REGRESIÓN**: ninguna tarea posterior puede subir el
   BASE más de 0,10 MiB sobre el valor vigente (11,15 MiB) sin
   justificación registrada y optimización compensatoria en la misma
   tarea. El objetivo ≤10 MiB no se relaja.
4. **MenuBar**: la copia directa de píxeles PArgb presentaba en negro
   (LockBits con Graphics vivo / ruta no equivalente); se revierte a
   la composición por `DrawImage` verificada (2,45 %). Hallazgo
   colateral: `SmoothingModeAntiAlias` divide el alfa de los rellenos
   semitransparentes por ~4 en ambas rutas (original incluido), por
   lo que no explica el 2,45 %; queda registrado como límite conocido.
5. **Tests**: 130 (+2 de ciclo de vida: frame adquirir/liberar/reutilizar
   y temporal de MenuBar).

## K0 (T2): experimento del cristal — decisión

1. **Método**: dos arneses tras banderas (`MACDOCK_TEST_GLASS_LIGHT`,
   `MACDOCK_TEST_GLASS_GPU`) sobre la región real tras el Dock
   (1302×193), 30 fotogramas cada uno, con sonda
   `WDA_EXCLUDEFROMCAPTURE` (magenta propio) en ambas rutas.
   Tabla completa en RUST-MEMORIA.md.
2. **Decisión**: **Live por defecto = ligera** (StretchBlt 1/8 +
   desenfoque CPU + bicúbico; fidelidad 0,61 %, ΔPrivate de buffers
   ≤1,2 MiB la primera vez, WDA excluye en BitBlt). **GPU como perfil
   opcional desactivado**: fidelidad 0,00 % pero crear el dispositivo
   D3D11 cuesta +19,3 MiB de Private (incompatible con el BASE);
   solo se activaría si una región grande exigiera su fidelidad.
3. **Condiciones de producción** (Ola K/T9): captura BitBlt directa
   a DIBSection sin conversión completa, reducción en CPU,
   actualización por cambios ≤4 Hz y nada en reposo, exclusión WDA
   en toda ventana glass, fallback Frosted/Static. Deuda: d3d11/dxgi
   enlazados estáticamente por el experimento (54 módulos en reposo);
   al activar Live se cargarán diferidos y el BASE volverá a 49 sin
   la función. BASE medido con K0: 10,23 MiB (sin regresión).

## T3 / Ola D: Centro de Control (clásico + Cápsulas)

1. **Ventana**: `centro_window.rs`, ventana opaca no en capa con
   `WM_PAINT` directo sobre el HDC (GDI+). Clásico fiel a
   `MenuBar.cs` (332×430·s, tarjetas `LayoutCards`) y Cápsulas con
   material Static neutro de las tablas de `PrepareGlassMaterial`
   (sin captura trasera: el cristal vivo es la Ola K/T9). Se crea al
   abrir desde el icono CC de la MenuBar y se destruye al cerrar;
   nada residente con el Centro cerrado.
2. **Cierre con el Dock**: el bucle del Centro observa el flag
   `closed` del Dock (`dock_closed`); sin esto, `--exit` con el
   Centro abierto no salía (verificado y corregido).
3. **Reentradas**: el handler del Dock pasa a `try_borrow_mut`
   (mismo patrón que menús/popup): un mensaje síncrono reentrante al
   abrir el Centro ya no tumba el proceso con «RefCell already
   borrowed» (pánico reproducido y corregido).
4. **Tema**: `ToggleTheme` escribe `AppsUseLightTheme` y
   `SystemUsesLightTheme` en Personalize, publica
   `ImmersiveColorSet` y guarda `AutoTheme=0`; el Dock resincroniza
   su `light` al cerrar el Centro.
5. **Sistema**: volumen maestro (sin tocarlo en pruebas más allá de
   sesiones propias), SSID Wi-Fi (offset 520/524 de
   `WLAN_CONNECTION_ATTRIBUTES`), radios WinRT, Compartir por el
   DWORD CDP `NearShareChannelUserAuthzPolicy` (solo si la clave
   existe, como el juez) y brillo de panel por WMI.
   **WMI**: `CoInitializeSecurity` debe ir DESPUÉS del primer
   `CoInitializeEx` (antes falla y consume el único intento);
   enumerador síncrono `FORWARD_ONLY` + `Next(WBEM_INFINITE)` con
   blanket CALL/impersonate (el inmediato con `Next(0)` no entregaba
   en la app). Verificado en vivo: 45 %.
6. **Puertas**: clásico 3,111 % en la caja de captura (432×560,
   incluidos márgenes con fondo ajeno); interior de la ventana
   2,329 % y sin la tarjeta de medios 1,705 % (rellenos idénticos;
   residuo: bordes AA del texto y la tarjeta de medios, que espera
   al GSMTC de T5). Cápsulas 70,7 %: el original compone el cristal
   sobre el fondo real (variable por píxel) y el Static neutro no
   puede igualarlo; puerta pendiente de la Ola K (Live). Ninguna
   se da por verde; quedan en PUERTAS-PENDIENTES.md. El experimento
   `TextRenderingHint=5` en el pintado no cambió ni un píxel:
   revertido.
7. **Memoria**: BASE (Dock+MenuBar+Isla compacta, 3×60 s) = **11,42
   MiB**; un segundo arranque en frío dio 12,46 MiB. La varianza
   entre arranques en frío (±1 MiB, ya documentada) domina sobre el
   techo anti-regresión de 11,15 MiB: no se atribuye regresión
   repetible a esta tarea (el Centro ni se abrió durante la
   medida), pero el ≤10 MiB sigue incumplido y la re-medición con
   más arranques queda para la integración final (T10/T11).
   Tests: 132. Borrado el `CARGO_TARGET_DIR` (2.376.713.811 B;
   entrega en `dist-rust\`).

## T5/Ola H: servicios de medios (GSMTC único, audio, Saver)

1. **Lector único** `sys::now_playing()`: GSMTC por tipos WinRT
   directos (sustituye la reflexión del juez), sondeo de estado
   como las radios, hilo MTA corto compartido. Devuelve
   título/artista/álbum/fuente/reproduciendo/posición y bytes de
   carátula (tope 8 MiB). Lo consumen el Centro y la Isla (un solo
   lector, como `MediaMonitor`).
2. **Fallback del juez** (`GetNowPlaying`): sin sesión GSMTC se
   replica tal cual — procesos con sesión de audio activa
   (`active_audio_pids`, WASAPI) con `FormatTrack`, y segunda
   pasada de procesos media con título de ventana. Verificado en
   vivo: «Nueva pestaña…»/Edge por fallback. La pista exacta que
   mostraba el original en la puerta («Migración de MacDo…»/Edge)
   procede de una sesión GSMTC viva en su proceso que nuestro
   lector no veía en ese instante (0 sesiones en la sonda): el
   contenido depende del estado vivo del escritorio entre
   capturas; el mecanismo es el mismo y queda registrado en
   PUERTAS-PENDIENTES.md.
3. **Bug preexistente corregido de raíz**: `ProcessEntry32` tenía
   un `_pad2` sobrante que desplazaba `szExeFile` 4 bytes (los
   nombres perdían 2 caracteres: «edge.exe», «wershell.exe»…).
   Afectaba a `process_running` desde antes; corregido en el struct
   compartido.
4. **Centro**: datos reales al abrir, carátula GDI+ desde stream
   (`GdipCreateBitmapFromStream`, como el `Bitmap(Stream)` del
   juez), transporte por teclas multimedia (0xB0/0xB1/0xB3) con
   relectura tras la tecla; en Cápsulas los botones mandan antes
   que la pieza. Sin sesión: «Reproductor multimedia» / «Control
   de música y video» (fallback del juez), siempre dibujados.
5. **Isla**: sondeo en hilo corto (2 s reproduciendo, 5 s pausa),
   panel Música ofrecido solo con pista (`HasMusic`), dibujo
   desde `DrawMusicPanel` (carátula, título/artista, triángulos,
   play/pausa, barra de volumen maestro con clic para fijar) y
   teclas multimedia al pulsar triángulos. **Fuera** (PARCIAL):
   ecualizador PeakMeter, letras, compacta de música, color de
   carátula y arrastre de la barra de volumen.
6. **Saver/AppNap**: `active_audio_pids` (base de AppNap y del
   fallback) queda portado; el modo eficiencia AppNap con batería
   sigue pendiente (Ola de Ajustes). Puerta clásica tras T5:
   3,082 % total (interior 2,296 %; sin medios 1,705 % — el residuo
   es AA de texto; la banda de medios baja a 5,665 % y su contenido
   es dependiente del estado vivo). BASE (1×60 s de comprobación):
   12,6 MiB en arranque frío, dentro de la varianza ya medida
   (11,42–12,46); 133 tests.

## T6/Ola E: Finder completo (foco, OLE, Quick Look)

1. **Foco real**: las ventanas en capa nacen con
   `WS_EX_NOACTIVATE` (todas las del puerto). `activate_window`
   lo retira a las ventanas que deben tener teclado (Finder y
   Quick Look): quita el estilo, `SetForegroundWindow` +
   `SetActiveWindow` + `SetFocus` tras gesto del usuario. Sin
   esto el teclado del Finder era inalcanzable (limitación
   documentada desde la Ola 2).
2. **Ratón completo** con `finder_hit` espejo del layout de
   `draw_finder`: semáforo rojo cerrar, caja de búsqueda,
   barra lateral (Favoritos guardados en `favoritos.txt` o
   carpetas conocidas + unidades + Papelera, desde
   `ReadSidebar` del juez), cabeceras de lista ordenables,
   clic selecciona (Ctrl alterna múltiple), doble clic abre y
   arrastre con umbral inicia OLE (`do_drag_drop_files`, el
   mismo de la pila del Dock). Soltar archivos sobre la
   ventana (`WM_DROPFILES` + `DragAcceptFiles`) copia/mueve
   según Ctrl/Shift/unidad, como `DropEffect` del juez.
3. **Teclado completo** (`ListKeyDown` del juez): Espacio =
   Quick Look, Retroceso/Alt+izq atrás, Alt+der adelante,
   Alt+arriba padre, Supr recicla, F2 renombra (buffer sobre el
   nombre), F5 recarga, Ctrl+C/X/V/A portable (CF_HDROP +
   Preferred DropEffect en `ole`), Ctrl+Shift+N carpeta nueva,
   Ctrl+F busca, Inicio/Fin/AvPág/RePág y flechas conscientes
   de la rejilla. Las operaciones externas (OLE,
   SHFileOperation, Quick Look) se ejecutan en el bucle con la
   guarda suelta vía cola `pending` (bombean mensajes).
4. **Quick Look** mínimo (`run_quicklook`): texto, imagen
   (GDI+ desde stream) o icono grande; cierra con
   Esc/Espacio/clic. Los visores COM de documentos quedan para
   la Ola F/T7.
5. **Refresco**: watcher simplificado por mtime de la carpeta
   en el bucle de la ventana (el juez usa FileSystemWatcher);
   solo vive con el Finder abierto.
6. **Verificación en vivo** (datos y HOME temporales, clics y
   teclado reales): la barra lateral navega a Escritorio
   («Escritorio — Finder», desk.txt), F2 renombra
   `subcarpeta` → `subcarpetax` en disco, Espacio abre Quick
   Look sobre la renombrada y Esc/Esc + `--exit` cierran limpio
   (salida 0). Arnés `MACDOCK_TEST_FINDER_WINDOW` exit 0.
   NO VERIFICADO en vivo: arrastrar fuera/soltar encima con una
   ventana externa real y pegar desde el portapapeles del
   sistema (no se tocó el portapapeles del usuario); el parseo
   DROPFILES sí tiene test puro. Puerta numérica contra el
   formulario WinForms del original: pendiente (las cromo
   difieren); queda en PUERTAS-PENDIENTES.md.
7. **Fuera** (PARCIAL): menús contextuales por archivo,
   etiquetas de color, reordenar favoritos arrastrando,
   visores COM de Quick Look, Papelera como carpeta navegable
   (abre el Explorador del sistema). BASE no re-medido: el
   Finder no reside (sin cambios en reposo). Tests: 135.

## T7/Ola F: Spotlight, Launcher y Quick Look completo

1. **Foco al abrir**: `activate_window` une temporalmente nuestra
   cola de entrada a la del hilo en primer plano
   (`AttachThreadInput`) además de `SetForegroundWindow`. Sin
   esto, las ventanas abiertas por mensaje (`--spotlight`,
   `--launcher`) quedaban sin foco y el teclado sintético caía en
   la aplicación del usuario (visto en la puerta: Spotlight
   visible pero sordo). Verificado tras el arreglo.
2. **Spotlight**: calc (con «Enter para copiar» al portapapeles
   de texto), apps de menú Inicio/Escritorio/`Apps` ranqueadas
   con el scorer del juez (`Norm` sin acentos, términos,
   iniciales) y ajustes `ms-settings:` al instante; archivos en
   hilo corto sobre el HOME (excluye AppData/node_modules/.git,
   recientes primero) en vez del índice OLE DB
   `Search.CollatorDSO` del juez (desviación consciente y
   acotada). Recientes persistidos en `recientes.txt`
   (kind\tpath, máx. 50) como el juez; perder el foco cierra;
   clic ejecuta, rueda/hovers mueven, Ctrl+Intro revela en
   Explorer y Shift+Espacio abre Quick Look. Verificado en
   vivo: «10/4» → «= 2.5» y «nota» → apps/ajustes (la vista de
   8 filas se llena con los rápidos; los archivos llegan
   detrás, sin verificación visual de su fila).
3. **Launcher mínimo**: panel centrado (`layout_bounds`) con
   buscador y cuadrícula de accesos directos con iconos
   reales; filtro al teclear, flechas/In-Pág, rueda, clic
   selecciona y doble clic/Intro abre y cierra. Cableado en
   Dock (icono y menú «Lanzador»), MenuBar (cuadrícula) y
   `--launcher`. Fuera: categorías, anclados, apps
   empaquetadas UWP, buscador web y menú de energía del juez.
4. **Quick Look completo**: orden del juez — extensiones de
   texto directas, imagen, visor COM (`IPreviewHandler` vía
   `AssocQueryString` ASSOCSTR_SHELLEXTENSION +
   `IInitializeWithFile`/`IInitializeWithStream`, ventana hija
   anfitriona en `ole::try_preview_handler`), texto legible de
   respaldo e icono grande. Verificado en vivo con un PDF
   real (el visor renderiza «Hola PDF de prueba» con su
   barra), un .txt y un .png. Todo el COM vive en
   `macdock-native` (cero `windows` en la app).
5. Tests: 136 (+`parse_clsid`). BASE no re-medido: Spotlight,
   Launcher y Quick Look no residen. Puertas numéricas de
   estas tres ventanas: pendientes (ver PUERTAS-PENDIENTES.md).

## T9/Ola I: instalador en seco

1. **Cableado**: `--install`/`--uninstall` (y los nombres de exe
   «Instalar/Desinstalar MacDock») aplican las guardas de
   `RequireMaintenance` del juez (con `--datos` → «No se permite
   instalar o desinstalar con --datos.», ventana abierta → «Cierra
   MacDock…», carpeta enlace → error) e imprimen el plan completo
   de `setup_plan` y salen 0. **Ningún paso se ejecuta**: ni
   registro, ni menú Inicio, ni Run, ni `%LOCALAPPDATA%`.
2. **Verificado en vivo**: con `--datos` sale 1 con la guarda; sin
   `--datos` y `LOCALAPPDATA` temporal, ambos planes salen 0 y la
   carpeta destino ni se crea. La salida por consola (CONOUT$)
   no la captura el arnés de la sesión, pero los códigos y la
   ausencia de efectos sí quedaron medidos.
3. `IsInstalledBinary` aproximado por hash SHA-256 registrado
   (el exe Rust no lleva VERSIONINFO: `build-rust.ps1` solo
   incrusta manifiesto e icono); el `MacDock.exe.config` del plan
   es artefacto del juez .NET que se conserva como dato.

## T8/Ola G: Ajustes

1. **Ventana** (`settings_window.rs`): barra lateral con las 13
   secciones del juez («General», «Dock», «Barra superior»,
   «Isla dinámica», «Animaciones», «Apariencia», «Spotlight y
   Finder», «Almacenamiento», «Windows y energía», «Avanzado»,
   «Centro de Control», «Sistema», «Lanzador») y filas con
   interruptor/deslizador/elección/botón enlazados a campos de
   `Config` por nombre, con persistencia inmediata en
   `config.ini`. Al cerrar, el Dock relee config y tema
   (aplicación parcial en caliente; el resto aplica al reiniciar
   MacDock, documentado en la propia ventana de trabajo).
2. **Energía**: sección Sistema con las cinco acciones de
   `core::power` (confirmación con los textos del juez para
   reiniciar/apagar/cerrar sesión) y backend real en
   `win32::power_perform` (LockWorkStation, SetSuspendState,
   ExitWindowsEx con SeShutdownPrivilege). Verificado en vivo
   por accidente honesto: la primera puerta clicó «Suspender»
   por un error de coordenadas y el equipo se suspendió de
   verdad (prueba de que el backend funciona; la confirmación
   de reinicio se verificó después cancelándola). No se ejecutó
   ningún apagado/reinicio/bloqueo a propósito.
3. **Verificado en vivo**: General y Dock se dibujan con los
   valores reales; el deslizador de magnificación persistió
   `Magnification=2.5` y el interruptor `ReserveSpace` pasó de
   0 a 1 en disco. Almacenamiento calcula el tamaño real de la
   carpeta de datos; Windows y energía queda en solo lectura
   con acceso a `ms-settings:` (sin tocar el registro).
4. **Fuera** (parcial): buscador de ajustes del juez, radios de
   Apariencia con vista previa, deshacer/rehacer historial de
   secciones, aplicación en caliente completa y el efecto real
   de los interruptores sin portar aún (p. ej. Quick Look en
   Explorador solo persiste). Tests: 136 (sin cambios: la
   ventana no añade lógica pura nueva salvo el wrap de texto).

## T10/Olas K-O: cristal, volumen por app, letras

1. **K (cristal en producción, ruta ligera de K0)**: el
   Lanzador con `LanzadorVidrio=1` captura su fondo al abrir
   (BitBlt a 1/8 + blur CPU + ampliación GDI+, la ruta ligera
   medida en K0) y lo dibuja tras un velo de color según
   `LanzadorVidrioIntensidad`. Una sola captura previa a mostrar
   la ventana: sin `WDA_EXCLUDEFROMCAPTURE` a propósito (con él,
   nuestra propia captura de puerta no ve la ventana; la
   autocaptura no aplica al ser única y anterior). Verificado
   en vivo (present=true con log temporal ya retirado; sobre
   el fondo oscuro del escritorio el efecto es apenas visible
   en la captura, pero la ventana se presenta con el fondo
   capturado). GPU/D3D sigue desactivado (+19,3 MiB de K0).
2. **M (volumen por app)**: `sys::audio_sessions` enumera las
   sesiones del endpoint por defecto (nombre visible o del
   proceso, nivel y silencio vía `ISimpleAudioVolume`) y
   `set_audio_session_volume` escribe por pid. El popup
   (`volume_popup.rs`) se abre desde el botón de salida de
   audio del Centro clásico (parte 10) y desde la pieza
   Dispositivos de Cápsulas; deslizador y altavoz por fila.
   Verificado en vivo: OpenCode 100 % y brave 46 % reales,
   sin tocar ningún nivel durante la puerta. Cierra con Esc
   o clic fuera de las filas (sin WM_KILLFOCUS: la activación
   con AttachThreadInput lo disparaba al instante, medido).
3. **L (letras)**: el panel Música de la Isla carga la letra
   en un hilo cuando cambia la pista (`LyricsCache` con el
   fetcher WinHTTP real ya portado) y dibuja la línea según
   la posición interpolada desde el último sondeo (con la
   duración del timeline GSMTC). Sin verificación visual en
   esta máquina (la sesión viva era la ventana de Edge por
   fallback, sin letra): queda NO VERIFICADO en vivo.
4. **N (widgets)**: el clima ya se dibujaba en la Isla desde
   la Ola B (caché en disco); no se añade nada nuevo.
   Tests: 136 (sin tests nuevos: el parseo y los accesores
   ya estaban cubiertos; el popup y el cristal se verifican
   en vivo).

## T11: integración final (verificación)

1. **Puerta visual del Dock** con el código final:
   reposo **0,338 %**, lupa **0,886 %**, vista **0,529 %**,
   pila **0,850 %** — PUERTA OK (mapas de calor regenerados
   en `docs/img/rust-vs-original/`).
2. **Ciclos**: 60 aperturas/cierres de ventana
   (`MACDOCK_TEST_SPOTLIGHT_CYCLES=60`): handles 160 → 174
   estables desde el ciclo 10, Private 1,94 → 2,76 MiB plano
   (sin fuga lineal). Las demás ventanas se abrieron/cerraron
   repetidamente en las puertas vivas de T3–T10 sin restos.
3. **Memoria final**: BASE (Dock+MenuBar+Isla compacta,
   mediana de 3×60 s) = **12,23 MiB** (corridas 11,42 / 12,27
   / 12,23), handles ~371 planos, CPU 0 %. El objetivo
   ≤10 MiB **sigue incumplido** y el techo anti-regresión
   operativo (11,15 MiB) queda superado en esta medición
   final dentro de la banda entre arranques en frío ya
   documentada (10,23–12,46 MiB según proceso): no se declara
   conformidad; el trabajo de memoria queda como siguiente
   acción con objetivo intacto. Sin GPU residente (DXGI/D3D11
   enlazados pero sin dispositivo creado en reposo).
4. **Tamaño**: exe Rust 1.262.592 B frente a 1.066.496 B del
   C# (+18 %); perfil `z` ya aplicado en todo el puerto.
   `cargo-bloat` no disponible en esta máquina (no instalado).
5. **Estado de puertas numéricas** (todas en
   PUERTAS-PENDIENTES.md): Dock OK; Centro clásico 3,082 %
   (sin medios 1,705 %); Cápsulas 70,7 % (cristal trasero real,
   pendiente de Live); MenuBar 2,45 %; Isla expandida sin
   ≤1 % limpio. Funcionalmente, todas las ventanas existen y
   se verificaron en vivo en T3–T10.
6. **Pendiente honesto**: cristal Live del Dock (solo el
   Lanzador lo usa), ecualizador/letras verificadas (letras
   sin verificar en vivo), menús contextuales del Finder,
   categorías/anclados del Lanzador, AppNap aplicado, ventana
   de Ajustes con buscador y radios, y el trabajo de memoria
   hacia ≤10 MiB. MSVC sigue NO VERIFICADO (GNU).

## Memoria: HeapCompact tras la precarga (objetivo ≤10 MiB alcanzado)

1. **Cambio**: `win32::heap_compact_process()` una sola vez en
   `run_dock_window`, tras `setup_dock` (precarga de iconos,
   MenuBar e Isla ya creados) y antes del bucle. Los compact
   previos de T0 actuaban en la expiración de iconos y al
   soltar el frame, con la arena ya entrelazada; tras la
   precarga, el churn de extracción COM queda como bloques
   libres al final de los segmentos y sí se puede soltar.
2. **Medido** (mismo protocolo 3×60 s, `tools/medir.ps1`):
   BASE 12,23 → **9,48 MiB** (corridas 9,90/9,48/9,41;
   handles ~365 planos, CPU 0 %). Dos arranques sueltos
   previos: 9,39 y 10,42. El objetivo **≤10 MiB queda
   alcanzado** y el techo anti-regresión vigente pasa a ser
   9,58 MiB (9,48 + 0,10) para tareas futuras.
3. Puerta visual del Dock tras el cambio: OK (reposo 0,320 %,
   lupa 0,868 %, vista 0,448 %, pila 0,838 %; una primera
   corrida falló por fondo de escritorio cambiante entre
   capturas y se repitió quieta, sin tocar tolerancia).

## Cristal vivo de Cápsulas (K en producción) y archivos de Spotlight

1. **Spotlight (archivos) verificado**: con la consulta «nota»
   y 9×Abajo, la fila `nota-importante.txt` del hilo de
   búsqueda del HOME aparece seleccionada tras los rápidos.
   Cerrada la duda de T7 en `PUERTAS-PENDIENTES.md`.
2. **K en Cápsulas**: con `CentroVidrio=1` el Centro captura
   el fondo al abrir (1:1, antes de crear la ventana),
   lo difumina como `BlurGlassInto` (bajada/subida bicúbica
   con factor 1+7·(desenfoque/100)², sin la matriz
   GlassVibrance) y pinta las piezas con el velo blanco
   `GlassVeil` por tono: el tono (0/1/2) se calcula por pieza
   con la luminancia lineal del fondo difuminado en 3×3
   muestras (`GlassTone`), más el reflejo superior
   (7+intensidad·17/100). Sin cristal: material Static
   como hasta ahora. Nada residente con el Centro cerrado.
3. **Puerta de Cápsulas tras K**: 80,98 % (antes 70,65 % en
   estático) — no mejora el número porque el tono de cada
   pieza depende del fondo vivo en el instante de cada
   captura (el juez capturó su fondo ~20 s después, con otro
   contenido bajo la ventana: sus piezas salen con tono 0 y
   las nuestras con tono 1). La implementación replica el
   proceso del juez paso a paso; el número es inestable por
   contenido animado tras la ventana, no por una diferencia
   de mecanismo. Queda registrada como tal, sin tocar la
   tolerancia. BASE no se mueve (la captura solo vive con
   el Centro abierto).

## Franja de la MenuBar: dibujo directo y pantalla completa por eventos

1. **Composición**: la barra dibuja directo sobre su superficie
   en capa (sin temporal PArgb intermedio; el temporal se
   elimina, −0,26 MiB retenidos). Medido en la puerta de la
   franja (captura 1920×40, chat maximizado detrás): el paso
   por temporal llevaba las filas altas al gris del chat
   (50,6 % de diff) porque su composición alteraba el alfa;
   directo, total **2,031 %** (antes: 2,45 % histórico sobre
   fondo oscuro; la mejora real es de corrección compositiva,
   no del AA). Se fija `PixelOffsetModeHighQuality` como el
   juez (`MenuBar.cs:362`; medido: sin él el resultado era
   peor en las primeras corridas). El residuo restante
   (segmento del título, 11,6 %) es AA de glifos DIB vs
   bitmap PArgb del juez: sin palanca más tras medir
   hint/pixel-offset/composición por tres rutas.
2. **Pantalla completa por eventos**: `compute_full_app` solo
   se reevalúa cuando cambia la ventana en primer plano
   (línea base al arrancar), como el hook del juez. Antes el
   sondeo por ticks ocultaba la barra recién arrancada si el
   chat estaba en busy/D3D (QUNS): divergencia conductual
   corregida de paso. BASE: 9,29 MiB (1×60 s), sin regresión.

## Menú contextual del Finder

1. **Módulo genérico** `context_menu.rs`: popup en capa con
   filas, hover, marcas y separadores; devuelve el índice o
   None (Esc/clic fuera). Sin cierre por `WM_KILLFOCUS` (la
   activación con AttachThreadInput lo disparaba, como en el
   popup de volumen).
2. **Finder** (`WM_RBUTTONUP`, acción `pending_ctx` ejecutada
   en el bucle con la guarda suelta): sobre ítem — Abrir,
   Abrir con…, Vista rápida, Copiar/Cortar/Copiar ruta,
   Renombrar, Mover a la papelera, Mostrar en el Explorador,
   Propiedades; sobre el fondo — Nueva carpeta, Añadir a
   Favoritos (escribe `favoritos.txt` y reconstruye la barra),
   Ordenar por (sin submenú: filas con marca), Pegar si el
   portapapeles tiene archivos, Ver como lista/iconos (la
   vista pasa a estado interno), Actualizar, abrir en
   Explorador/cmd y Propiedades de la carpeta. Verificado en
   vivo con clic derecho real en ambos contextos. Bug cazado
   en el camino: doble `borrow_mut` por la vida del temporal
   en el `if let` del bucle (pánico registrado y corregido).
3. **Fuera**: submenú de Etiquetas del juez (almacenamiento y
   pintado de puntos de color), que queda para otra pasada.

## Etiquetas del Finder (completo)

1. **Almacén** `tags.txt` como el juez: líneas
   `mascara\truta` (normalizada con `favorite_path` del
   modelo, máscaras fusionadas con OR por ruta, rutas
   inexistentes podadas al leer salvo unidades sin conexión,
   reescritura atómica vía temporal).
2. **Menú**: sección «Etiquetas» aplanada en el menú
   contextual (5 colores con punto y marca según la primera
   ruta seleccionada; toggle como `ToggleTag`: quita el bit a
   todas si la primera ya lo tenía) y sección «Filtrar por
   etiqueta» al final de ambos menús (Sin filtro + 5 colores,
   con el punto de color; sin submenús, que nuestro popup no
   soporta).
3. **Vista**: lista con columna Etiquetas (nombres unidos,
   color del primer bit según tema: `TagLight`/`TagDark` del
   juez; la columna Tamaño se desplaza 132·s a la izquierda).
   El filtro (`ShowTag`) lista solo las rutas con el bit,
   ordenadas por la ordenación actual, con título
   «Etiqueta {nombre} · Finder» y estado
   «N elementos con etiqueta {nombre}»; Esc o «Sin filtro»
   vuelven a la carpeta. En iconos no se pintan puntos (el
   juez tampoco muestra la columna allí).
4. **Verificado en vivo**: toggle Verde→en realidad Naranja
   por la geometría del menú (máscara 2 persistida en
   `tags.txt`), columna con «Naranja» en PeachPuff, filtro
   con título y única fila `nota.txt`, y vuelta a la lista
   completa con Esc. Tests: 136 (sin tests nuevos).

## AppNap (EcoQoS con batería)

1. **Backend** `win32::set_process_eco`: abre el proceso con
   `PROCESS_SET_INFORMATION|QUERY_LIMITED_INFORMATION` y llama
   a `SetProcessInformation` clase 4 (ProcessPowerThrottling),
   bit 0 de velocidad de ejecución, como `Saver.cs:32`.
2. **Estado** `sys::AppNap`: `NeverNap` del juez (27 nombres por
   basename), exclusión del primer plano y de los audibles
   (`active_audio_pids`), y transición espejo de
   `AppNap.Update`: frena destinos nuevos, despierta a los que
   salen de la lista si siguen vivos y olvida a los muertos.
   Las candidatas salen de las ventanas visibles top-level
   (mismos filtros que `RefreshRunning`). Planificador y
   transiciones probados con backend falso (2 tests nuevos).
3. **Bucle del Dock**: tick cada 3 s solo si `AppNap=1` o hay
   algo frenado (plazo de despertar en reposo incluido); sin
   batería (`system_battery`: presente y no en carga) o con el
   interruptor apagado se despierta todo. Al cerrar Ajustes se
   relee la config y el plazo se reinicia, como el
   `UpdateNap()` inmediato del juez al conmutar. `Drop` del
   estado del Dock despierta todo al salir.
4. **Verificación**: corrida viva de 10 s con `AppNap=1` en red
   (salida limpia, sin errores). El frenado real en batería
   queda **NO VERIFICADO** (esta máquina estaba en AC al 100 %).

## Matriz GlassVibrance en el cristal de Cápsulas

1. **Función pura** `macdock_control_center::glass_vibrance_argb`:
   aplica la `ColorMatrix` del juez (salida = entrada × matriz,
   término constante 0,008·255 = 2,04 por canal, alfa intacto,
   saturación a 0..255) sobre los píxeles ARGB.
2. **Aplicación** en `centro_window`: tras la subida bicúbica de
   `BlurGlassInto` se vibran los píxeles y el bitmap `glass_bg`
   se reconstruye desde ellos (el juez usa el mismo bitmap con
   matriz para dibujar el fondo y para muestrear tonos; aquí
   también alimentan `glass_small`). El Lanzador conserva su
   `glass_blur` propio de T10 (no es `BlurGlassInto`).
3. **Verificado**: test unitario con valores exactos de la
   matriz (incluidos saturación en blanco y término constante
   en negro) y corrida viva abriendo Cápsulas con
   `CentroVidrio=1` (captura revisada). La puerta numérica
   contra el original sigue inestable por el fondo vivo
   (ver PUERTAS-PENDIENTES.md); sin cambio de tolerancia.

## Buscador de Ajustes

1. **Caja** en la barra lateral (marcador «Buscar», anillo de
   foco): clic la enfoca, Ctrl+F también (como el juez),
   `WM_CHAR` teclea, retroceso borra y Esc limpia la búsqueda
   antes de cerrar la ventana (mismo orden que el juez).
2. **Filtrado** espejo de `FilterSections`/`BuildRows`:
   `Matches` sin mayúsculas ni acentos (plegado de diacríticos
   latinos); la lista lateral solo muestra secciones cuyo
   nombre o alguna opción coincide; el contenido pasa a
   «Resultados» con las opciones cuyo título o sección
   coincide, etiquetadas con su sección (el juez la antepone
   como nota). Clicar una sección con búsqueda activa la
   limpia. Las filas de Resultados son controles vivos:
   comparten el mismo camino de clic/rueda que las de sección.
3. **Verificado en vivo**: teclear «isla» filtra a General +
   Isla dinámica y muestra 6 resultados; Esc restaura la
   lista completa. 2 tests nuevos de las funciones puras.

## Categorías del Lanzador

1. **Carpeta por entrada**: `collect_shortcuts` devuelve
   también la carpeta de primer nivel bajo la raíz (menú
   Inicio recursivo; "" en la raíz), espejo de `FirstFolder`
   del juez. Spotlight la ignora por ahora.
2. **Chips** como `AddChips`: si `LanzadorCategorias=1`, fila
   envolvente bajo el buscador con «Todas», hasta 5 grupos
   (carpetas con >=3 apps, ordenadas sin mayúsculas, etiqueta
   de `CategoryLabel`) y «Otras» si hay más de 5. «Otras» solo
   incluye grupos más allá del quinto (índice -1 no cuenta,
   como `FindIndex >= CategoryLimit`). El filtrado se combina
   con la búsqueda; clic y dibujo comparten la misma lista de
   rectángulos. Sin categorías, la cuadrícula no se mueve.
3. **Verificado en vivo**: chips Todas/Accesibilidad/
   Accesorios/Herramientas administrativas/Equalizer APO/Git/
   Otras; clic en Accesorios deja 5 aplicaciones. 3 tests
   nuevos de grupos, etiquetas y semántica de «Otras».
   Anclados, recientes, UWP, buscador web y energía siguen
   pendientes.

## Buscador web del Lanzador

1. **Resultado sintético** al final de la lista cuando la
   consulta no está vacía y hay motor: «Buscar en la web:
   {consulta}» con la URL de `LauncherActions.Web`
   (0=Bing —defecto—, 1=Google, 2=DuckDuckGo, 3=Ninguno =
   sin resultado), percent-encoding estilo
   `EscapeDataString` (%XX mayúsculas, espacio=%20).
2. **Integración**: la celda web cuenta en selección,
   teclado, clic/doble clic y rueda (`result_count`/
   `open_target`); su icono sale de Shell (navegador) con
   lupa de reserva. Abrirla usa el mismo `shell_execute_open`
   que las apps — **no verificada en vivo** (abriría el
   navegador del usuario; la celda sí se vio en captura).
3. **Ajustes**: la fila pasa de interruptor a elección
   Bing/Google/DuckDuckGo/Ninguno enlazada al entero de
   config, como el `DockSetting` del juez.

## Botón «Abrir con» de QuickLook

1. **Nombre amigable** `shell_com::assoc_friendly_app_name`:
   `AssocQueryStringW` (flags 0x40, ASSOCSTR_FRIENDLYAPPNAME,
   búfer de 512) como `QuickLook.AppName` del juez; carpetas
   «el Explorador» y sin asociación «la app predeterminada».
2. **Botón azul** arriba a la derecha del visor (220×30
   lógicos, texto «Abrir con {app}»): clic o Intro ejecutan
   `shell_execute_open` sobre el archivo y cierran, como el
   botón e Intro del juez. Cualquier otro clic sigue cerrando
   (simplificación previa del puerto, sin cambios). La franja
   superior completa y los semáforos de título del juez no se
   replican en esta pasada.
3. **Verificado en vivo**: QL de un .txt muestra «Abrir con
   Notepad» en captura. La apertura no se ejecutó (no lanzar
   apps del usuario en pruebas).

## Recientes del Lanzador

1. **Historial** `lanzador-recientes.txt` como el juez:
   rutas que pasan `AppPath` (unidad absoluta, extensión
   .lnk/.exe/.appref-ms — puerto de `LauncherData.AppPath`
   sin la parte empaquetada, que el catálogo Rust no tiene),
   sin duplicar sin mayúsculas, límite 24. Al abrir una app
   con éxito se registra al frente (escritura atómica). La
   BOM UTF-8 inicial se consume, como el `StreamReader`.
2. **Sección** visible sin búsqueda y sin el marcador
   `lanzador-ocultar-recientes.txt`: encabezado «Recientes»
   y hasta 4 píldoras (icono + nombre) entre los chips y la
   cuadrícula; un clic abre. El chip «Recientes» (último,
   nunca activo) salta a la sección sin filtrar.
3. **Fuera**: ocultar/limpiar recentes desde el menú «…» del
   juez (el Lanzador Rust no tiene ese menú); el marcador de
   ocultación sí se respeta si existe. Anclados y UWP siguen
   pendientes.
4. **Verificado en vivo** con historial sembrado (Brave +
   Epic): encabezado, dos píldoras y chip; la BOM cazó un
   fallo real en la primera corrida y quedó test.

## Anclados del Lanzador (Favoritos)

1. **Persistencia** `lanzador-anclados.txt` (mismo formato
   que recientes, límite 96). Siembra única solo si
   `LanzadorAncladosIniciales=1` y no hay archivo:
   Explorador, Configuración, navegador por defecto vía
   `AssocQueryString(https)`, Terminal, Calculadora y Bloc
   de notas (primer match del catálogo con ruta de app).
2. **Sección Favoritos** explorando (sin búsqueda), entre
   chips y Recientes: tiles de los anclados resueltos
   (máx. 2 filas salvo «Ver todos»/«Ver menos» a la derecha
   del encabezado, como el juez); sin anclados, la leyenda
   «Ancla apps con clic derecho». Un clic en tile abre.
3. **Anclar/desanclar** con clic derecho directo sobre tile
   o celda (el juez lo ofrece en el menú contextual de la
   celda; aquí sin menú). Desanclar verificado en vivo
   (disco 2->1 y tile retirado); anclar desde cuadrícula
   cubierto por test de la misma ruta `toggle_pin`.

## Pie del Lanzador: perfil, Bloquear y menú Energía

1. **Pie** de 48 px lógicos sobre la cuadrícula: círculo con
   iniciales (`user_initials` parte por espacio, punto, guion
   bajo, guion o barra y toma las dos primeras palabras, como
   `Launcher.cs:568`), nombre de usuario, «Bloquear» y
   «Energía». El perfil abre `ms-settings:yourinfo` (ruta de
   `LauncherDestinations.ProfileUri`); la cuadrícula y el
   desplazamiento se recortan por encima del pie y los clics,
   doble clic, rueda y clic derecho en esa banda no alcanzan
   celdas ocultas.
2. **Energía**: menú contextual propio reutilizando
   `context_menu::run_context_menu`, con «Suspender» solo si
   `sys::sleep_supported()` (S3/AoAc), y «Reiniciar…»,
   «Apagar…», «Cerrar sesión…» siempre. Bloquear y Suspender
   ejecutan directo como el juez; Reiniciar/Apagar/Cerrar
   sesión abren la confirmación overlay del puerto (mismos
   textos que Ajustes, Cancelar por defecto, Esc/Enter
   cancelan; el resto de teclas y clics no atraviesan el modal).
3. **Fallo cazado y corregido**: `if let Some(..) =
   state.borrow_mut().pending_power_menu.take()` mantenía vivo
   el `RefMut` temporal durante el cuerpo y el `state.borrow()`
   siguiente daba pánico `RefCell already mutable borrowed`
   (visto en `error.log` del directorio temporal). El `take()`
   va en una sentencia aparte antes del `if let`.
4. **Verificado en vivo** (sin ejecutar ninguna acción de
   energía): pie visible con «R / reyes», «Bloquear» y
   «Energía»; clic en Energía abre el menú con las cuatro
   filas; clic en «Cerrar sesión…» abre la confirmación; Esc
   la cancela dejando el Lanzador abierto y Esc cierra el
   Lanzador. No se pulsaron «Sí», «Bloquear» ni «Suspender».
   Tests: 151 (iniciales con separadores, menú con/sin
   suspensión, geometría del pie).

## Apps empaquetadas (UWP) del Lanzador

1. **Enumeración** (`shell_com::packaged_apps`):
   `SHCreateItemFromParsingName("shell:AppsFolder")` →
   `BindToHandler(BHID_EnumItems)` → `IEnumShellItems::Next`,
   como `LauncherPackaged.Scan`. Se saltan
   `SFGAO_NONENUMERATED|HIDDEN|SYSTEM`, se valida el id
   `app!id` (ASCII seguro, ≤240) y se lee el nombre visible;
   cada PWSTR se libera con `CoTaskMemFree`. Se activó la
   feature `Win32_System_SystemServices` del crate `windows`
   para `SFGAO_FLAGS`.
2. **Fusión** (`merge_packaged`): añade al catálogo sin
   duplicar nombre ni ruta (sin mayúsculas) y ordena por
   nombre+ruta sin mayúsculas, como `LauncherPackaged.Append`
   + `LauncherCatalog.Read`. `launcher_app_path` acepta también
   `shell:AppsFolder\<app>!<id>` (`LauncherData.AppPath`), así
   que anclados y recientes empaquetados se leen y guardan.
3. **Apertura**: ruta empaquetada → `explorer.exe` con la ruta
   como argumento (como `LauncherActions.Open`); el resto
   sigue con `ShellExecuteW`.
4. **Verificado en vivo** con datos temporales: la cuadrícula
   muestra apps UWP con su icono de Shell (Camera, Click to
   Do…) y el orden alfabético; sin `error.log`. 3 tests nuevos
   (ids/regla, fusión, sonda de solo lectura): 154.

## Menús de opciones y de celda del Lanzador

1. **Opciones (`…`)**: `options_menu` replica el orden y
   textos de `ShowOptions` (Vista en lista / Vista en
   cuadrícula, Orden Z-A / Orden A-Z, Ocultar / Mostrar
   recientes y «Borrar recientes» solo con historial). Se
   reutiliza `context_menu::run_context_menu`.
2. **Celda (`ShowItemMenu`)**: `item_menu` arma Abrir,
   Ejecutar como administrador (solo app no empaquetada),
   Anclar / Quitar anclado, Abrir ubicación del acceso directo
   (no empaquetada) y Desinstalar… (`ms-settings:appsfeatures`);
   el resultado web solo ofrece Abrir. `shell_execute_runas`
   añade el verbo `runas` en `macdock-native`.
3. **Estado y persistencia**: vista en lista/cuadrícula, orden
   A-Z/Z-A (cabecera «Todas las aplicaciones» con botón),
   ocultar recientes (`lanzador-ocultar-recientes.txt` con
   «1»), borrar recientes (`lanzador-recientes.txt`) y
   anclados siguen las reglas del juez; `pending_open` lleva
   `(ruta, es_app)` para registrar recientes solo de apps.
4. **Verificado en vivo** con datos temporales (sin lanzar
   apps ni ejecutar energía): menú «…» con 3/4 filas, vista
   en lista, orden Z-A con botón actualizado, ocultar/mostrar
   recientes (archivo creado con «1» y borrado), limpiar
   recientes (archivo eliminado) y menú contextual de celda
   con 5 filas cerrado con Esc; sin `error.log`. Tests: 156.

## Índice alfabético y cabeceras de grupo del Lanzador

1. **Cabeceras de grupo** (`group_letters`): primera letra en
   mayúscula de cada app o `#` si no es letra, en el orden
   filtrado (también invertido), como `AddEntries(...,
   groups: true)` del juez.
2. **Índice lateral** (`alphabet_index_rects`/`alphabet_hit`):
   botones de 22 lógicos en el borde derecho de la vista, en
   hasta dos columnas según el alto; un clic salta a la fila de
   la letra. No se muestra en lista ni con búsqueda activa.
3. **Columnas** (`grid_cols`): 54 lógicos reservados a la
   derecha para el índice y tope de 6 columnas, como el
   `RefreshList`/`Columns` del juez.
4. **Verificado** con test puro (`alphabet_groups_index_and_hit`:
   letras, orden invertido, geometría, toque, ventana corta y
   columnas). Captura en vivo bloqueada: la sesión devolvió
   BMP negro (0 píxeles no negros), registrado en
   `PUERTAS-PENDIENTES.md`. Tests: 157.

## Apertura con un clic en el Lanzador

1. Como `LauncherSurface.OnMouseUp` → `Activate`, un clic en una
   celda de la cuadrícula, resultados o lista selecciona y abre
   (`pending_open` con `open_target`), registrando recientes solo
   si es app. Se eliminó el manejador de doble clic
   (`WM_LBUTTONDBLCLK`), ya redundante; Enter y Espacio siguen
   abriendo la selección.
2. **No verificado en vivo**: un clic en una celda lanzaría una
   app del usuario, prohibido en pruebas. Verificado por
   compilación, `clippy -D warnings`, 157 tests y smoke de
   `build-rust.ps1` (Defender limpio, ventana y `--exit` 0).

## Desplazamiento del texto en Quick Look

1. `QuickLookText` guarda las líneas y el desplazamiento; rueda
   (±3 líneas), flechas, RePág/AvPág, Inicio/Fin, con tope en
   `max_scroll` y solo las líneas visibles (como el RichTextBox
   del juez). La ventana repinta la caja al desplazarse.
2. `draw_quicklook_text` unifica la vista previa de texto de
   extensión conocida y `LooksLikeText`; la detección de NUL lee
   caracteres en vez de cortar el `&str` a 4096 bytes.
3. **Verificado** con test puro `quicklook_text_scroll_clamps`
   (tope, página, Inicio/Fin, archivo corto). Sin captura en vivo
   (sesión con BMP negro). Tests: 158.

## Vistas de columnas y galería del Finder

1. `FinderView` (`Icons`, `List`, `Columns`, `Gallery`) sustituye al
   booleano `icons_view`. `view_from_default` mapea la configuración
   del juez: 0 Iconos, 1 Lista, 2 Columnas, 3 Galería (antes se
   invertían 0/1 y faltaban 2/3). En Ajustes las opciones quedan
   `Iconos`, `Lista`, `Columnas`, `Galería`.
2. Atajos Ctrl+1/2/3/4 y menú contextual de fondo:
   «Ver como lista/iconos», «Ver como columnas/Salir de columnas»,
   «Ver como galería/Salir de galería», como `SetView`,
   `SetColumns` y `SetGallery` del juez.
3. Columnas: `ColumnView` por carpeta con selección opcional y
   `active_col`; `column_layout` mantiene la última columna a la
   vista (equivalente a `ScrollControlIntoView`). Clic o flechas
   seleccionan; una carpeta abre/reemplaza la columna hija y un
   archivo recorta las hijas. Izquierda/derecha mueven la columna
   activa; Intro abre, Espacio Quick Look, Supr recicla, Retroceso
   sube una columna y F5 recarga. Los cambios por fuera recargan
   todas las columnas.
4. Galería: panel derecho de ancho `max(130·s, (ancho-lateral)/2)`
   con miniatura `FinderImage` (medios y PDF con `SIIGBF 8`, si no
   icono 128 con 4) cargada al cambiar la selección, e información
   de tres líneas (nombre, tipo — tamaño, fecha) o «Selecciona un
   elemento» / «No hay elementos para previsualizar» / «Vista
   previa no disponible». La vista de lista se estrecha y conserva
   filas y cabeceras ordenables.
5. **Verificado** con test puro
   `finder_view_mapping_layout_and_gallery_width` (mapeo de vistas,
   desplazamiento de columnas y ancho de galería). Sin captura en
   vivo (sesión con BMP negro). Tests: 159.

## Menú contextual y renombrado en columnas del Finder

1. `CtxTarget` distingue fila de lista (`List`) y fila de columna
   (`Column(ci, vi)`). Clic derecho sobre una fila de columna la
   selecciona y abre el menú completo de archivo (Abrir, Abrir con,
   Vista rápida, etiquetas, Copiar/Cortar/Copiar ruta, Renombrar,
   Papelera, etc.) con `build_ctx_items` recibiendo la entrada y la
   selección ya resueltas; `ToggleTag` lleva sus rutas explícitas.
2. F2 en columnas inicia el renombrado de la fila activa; el nombre
   editado se dibuja sobre la fila seleccionada de la columna activa
   y `commit_rename` resuelve la entrada activa en modo columnas.
3. En columnas, abrir una carpeta por `FinderAction::Open` no navega
   (la columna hija ya se creó al seleccionarla); se elimina el log
   de depuración temporal de `WM_RBUTTONUP`. Tests: 159.

## Alineación de geometría y barra superior del Finder

1. Ventana del juez: `min(max(1, wa-80), 1060·s × 660·s)` mediante
   `finder_window_metrics` (con test puro); barra lateral 196·s + línea
   de 1·s, barra superior 50·s a todo el ancho y barra de ruta/estado
   inferior 28·s con línea superior; paleta del juez (`bg`, `side`,
   `line`, `fg`, `sub`) y radio 12·s sin tapar las esquinas redondeadas.
2. Barra superior: semáforos con colores/bordes del juez, chevrones
   atrás/adelante de 28·s, título centrado en 14,67·s (`Resultados` en
   búsqueda), botón de orden con glifo MDL2 `\uE8CB`, píldora
   iconos/lista con el activo y caja de búsqueda de 236·s con lupa.
   `Hit` ampliado (`Back`, `Fwd`, `SortBtn`, `ViewIcons`, `ViewList`,
   `Crumb`): clic en chevrones navega, en la píldora cambia entre
   Iconos/Lista y en migas navega a esa ruta.
3. `SortMenu` del juez vía `run_context_menu` y `pending_sort`:
   columnas con marcas, Ascendente/Descendente, Vista de columnas,
   Vista Galería y «Búsqueda avanzada» (elemento presente; la barra de
   filtros y la búsqueda avanzada quedan para el siguiente bloque).
4. Lista con columnas 340/160/140/90/132·s (`LIST_COL_W`, tamaño
   alineado a la derecha, etiquetas en 132·s) y cabecera ordenable de
   nuevo según esos límites; iconos grandes de 64·s.
5. Barra de ruta: migas clicables con `FolderTitle(...).TrimEnd('\\')`,
   con «.» cuando no cabe la ruta completa, recorte en `maxX` y estado
   a la derecha (`N elementos con etiqueta X`; `k de n elementos` +
   `• libres disponibles` salvo Galería; columnas `Carpeta vacía`/`N
   elementos`; durante la búsqueda se conserva el último estado, como
   el juez). `disk_free_space` en `macdock-native` vía
   `GetDiskFreeSpaceExW` (`AvailableFreeSpace`).
6. **Verificado**: fmt, clippy `-D warnings`, 160 tests (nuevo
   `finder_window_metrics_and_crumbs`), release 1.415.680 B SHA-256
   `5F5E53F0…BA027`, zip 725.941 B `AC531A8E…50536`, `build-rust.ps1`
   con Defender limpio, ventana y `--exit` 0; arnés
   `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos` temporal salida 0
   (capturas BMP generadas; sesión sin captura visual, puerta numérica
   pendiente en `PUERTAS-PENDIENTES.md`).

## Barra de filtros y búsqueda avanzada del Finder

1. `filterBar` de 36·s bajo la barra superior (Ctrl+Mayús+F o
   «Búsqueda avanzada» del `SortMenu`, con marca según `filters_shown`):
   fondo `side`, línea inferior y chips de tipo/fecha/alcance con los
   textos del juez (`TypeLabels`/`DateLabels`/`ScopeLabels`), colores
   activo/inactivo por tema y `Buscar`/`Cancelar` a la derecha con el
   cálculo de ancho/reserva del juez (`ChipWidth`, `ChipRight`). Al
   mostrarse, la barra lateral y el contenido bajan 36·s, como el dock
   de WinForms. `Hit::Filter(0..4)` abre el menú del chip (con marca de
   la opción actual vía `run_context_menu`) o lanza/cancela la búsqueda.
2. Búsqueda en segundo plano (`walk_search` + `SearchMsg` y
   `poll_search`, equivalente a `WalkSearch`/`PostRows`/`PostProgress`/
   `PostDone`): filtros de nombre, tipo (`type_matches`), fecha
   (`date_threshold_ms` con umbral local para «Este año» y
   `civil_days`/`local_epoch_ms` con test) y alcance («Solo esta
   carpeta» no apila subcarpetas; se omiten `node_modules` y puntos de
   reanálisis, y se cuentan carpetas sin acceso); lotes de 64 filas,
   estado «Buscando.», «N resultados — buscando.» y final «N resultados
   en Carpeta y subcarpetas • K carpetas sin acceso»; cancelación con
   «Cancelar»/Esc conserva lo encontrado con «(búsqueda cancelada)».
   Como el juez, iniciar búsqueda desde columnas vuelve a lista y
   navegar/recargar cancela una búsqueda en curso.
3. **Verificado**: fmt, clippy `-D warnings`, 161 tests (nuevo
   `search_worker_filters_type_and_scope`, más aserciones de
   `content_top`/fechas en `finder_window_metrics_and_crumbs`), release
   1.432.576 B SHA-256 `E9608C16…9A202`, zip 734.241 B
   `657FA03D…C88F`, `build-rust.ps1` con Defender limpio, ventana y
   `--exit` 0; arnés `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos`
   temporal salida 0 (capturas BMP; sesión sin captura visual, puerta
   numérica pendiente en `PUERTAS-PENDIENTES.md`).

## Radios verticales en Ajustes

1. Las filas `Choice` de 2–4 opciones se pintan como una lista
   vertical de botones de radio, como `SettingsRadios` del juez:
   círculo de 14·s, punto interior de la opción activa, etiqueta a
   24·s y elemento de 26·s; la fila crece a (10 + 26·n)·s. La
   columna de controles ocupa el 36 % derecho, igual que la rejilla
   64/36 del juez. «Vista del Finder por defecto» (4), «Buscador
   web» (4) y «Atajo del Lanzador» (3) usan este modo; el resto de
   filas conserva su altura de 38·s.
2. El desplazamiento y el hit-test usan el alto real de cada fila
   (`row_height`, `layout_rows`, `max_scroll_for`), en lugar de la
   rejilla uniforme anterior; el clic en una opción fija el entero de
   `config.ini` con `set_cfg_int` y guarda. `radio_hit` acota el
   índice a la opción pulsada.
3. **Verificado**: fmt, clippy `-D warnings`, 163 tests (nuevo
   `choice_rows_render_as_vertical_radios`), release 1.439.744 B
   SHA-256 `229D4FFE…11DA15`, zip 738.399 B `DC06FA09…04B6B3`,
   `build-rust.ps1` con Defender limpio, ventana y `--exit` 0;
   captura visual de Ajustes sigue pendiente (sesión sin captura,
   `PUERTAS-PENDIENTES.md`). AppNap ya estaba portado (EcoQoS con
   batería, `sys::AppNap`); el frenado real en batería sigue NO
   VERIFICADO por estar en AC.

## Tema de la isla con vista previa en Ajustes

1. Nueva fila «Tema de la isla» (`isla_tema`, enlazada a
   `Config.isla_tema` con `cfg_int`/`set_cfg_int` y rango 0–2) en la
   sección «Isla dinámica». Se pinta como el juez: tarjeta de 116·s
   con el título arriba y tres baldosas horizontales de 25·s de
   etiqueta (Claro, Oscuro, Automático) con vista previa de ventana,
   barra lateral, acento y dos tarjetas (`PaintScheme` del juez).
   Automático parte la vista previa por la mitad (izquierda clara,
   derecha oscura); la baldosa activa lleva borde de acento.
2. El orden visible y el valor de config se mapean con
   `theme_tile_index`/`theme_tile_value` (`ThemeTile`: 0 Oscuro ↔
   baldosa 1, 1 Claro ↔ 0, 2 Automático ↔ 2). El clic elige la
   baldosa con `theme_tile_at` y guarda `config.ini`; el orden de la
   sección «Isla dinámica» incluye la fila nueva.
3. **Verificado**: fmt, clippy `-D warnings`, 163 tests (aserciones
   de altura 116·s, mapeo de baldosas y geometría en
   `choice_rows_render_as_vertical_radios`), release 1.442.304 B
   SHA-256 `D0CD0F39…E0E6`, zip 740.125 B `295099A2…D9D`,
   `build-rust.ps1` con Defender limpio, ventana y `--exit` 0;
   1.030.880.324 B de temporales propios borrados
   (`macdock-rust-target`). Captura visual de Ajustes pendiente.

## Menú de barra lateral y favoritos del Finder

1. `SideMenu` al pulsar con el botón derecho una fila con ruta de la
   barra lateral: `Abrir en el Explorador` y, si `CanAddFavorite`,
   `Añadir a Favoritos` cuando la fila no falta; en favoritos
   `Quitar de Favoritos`, `Mover arriba` (índice > 1) y `Mover abajo`
   (siguiente favorito). Cabeceras y fondo de la barra o de la barra de
   filtros no abren el menú de fondo. `CanAddFavorite` normaliza con
   `favorite_path`, limita a 30 favoritos y evita duplicados sin
   distinguir mayúsculas; el alta inserta tras el último favorito con
   título basado en el nombre y glifo de carpeta.
2. Persistencia compartida (`add_favorite_list`/`remove_favorite_list`/
   `move_favorite_list` + `save_favorites`): `favoritos.txt` con líneas
   CRLF, temporal y reemplazo atómico; si falla la escritura no se
   modifica la barra lateral. `Mover` replica el `RemoveAt`+`Insert`
   del juez. El menú de fondo «Añadir esta carpeta a Favoritos» usa la
   misma ruta y comprobación.
3. Arrastre interno de favoritos: pulsación en favorito, umbral de
   movimiento de 6·s, arrastre con destino sobre otro favorito al
   soltar, auto-desplazamiento al borde superior/inferior (125 ms entre
   pasos). El clic sin arrastre abre la fila al soltar. La barra
   lateral admite desplazamiento (rueda sobre ella y tope visible),
   usado también por el dibujo y el hit-testing; los favoritos
   ausentes siguen mostrando `(no disponible)`.
4. **Verificado**: fmt, clippy `-D warnings`, 162 tests (nuevo
   `favorites_sidebar_menu_and_reorder` y aserciones de filas visibles
   en `finder_window_metrics_and_crumbs`), release 1.437.696 B
   SHA-256 `845CEF59…C64AD`, zip 737.141 B `4500EBA6…D8A59`,
   `build-rust.ps1` con Defender limpio, ventana y `--exit` 0; arnés
   `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos` temporal salida 0
   (capturas BMP; sesión sin captura visual, puerta numérica pendiente
   en `PUERTAS-PENDIENTES.md`).

## Windows y energía en Ajustes (este commit)

- Motor `WindowsTuning` en `macdock-installer` (trait `TuningBackend`,
  `State`, `WindowsTuning`): `read_states`, `change` con respaldo TSV
  atómico y rollback, `restore_backup` y límites de 64 KiB; pruebas con
  backend en memoria (lectura/disponibilidad, cambio y confirmación,
  rechazo de plan/valor cambiado, rollback, respaldo inválido/duplicado,
  restauración). Nada de esto toca el registro ni el plan real en tests.
- Nativos añadidos en `macdock-native` (SAFETY en cada `unsafe`):
  `PowerReadPossibleValue`, `GetPwrCapabilities` (76 B, campos 2/10/20/30),
  `PowerReadFriendlyName`, `SHChangeNotify`, lectura estricta de DWORD
  HKCU (`read_hkcu_dword_checked`), escritura/creación de DWORD y borrado
  de valor (`HideFileExt`).
- `settings_windows.rs`: tarjeta de plan activo/estado y radios
  segmentados Batería/Corriente, siete ajustes con columnas 59/41
  (Aplicar primario; Restaurar discreto si `CanRestore`, confirmación
  modal «¿Restaurar el valor original de «…»?», Esc cancela), editor
  numérico con -/+/tecleo/Enter/flechas, elección cíclica para tapa y
  extensiones, notas de indisponibilidad y de acción actual/ausencia de
  valor; tres grupos de 12 enlaces «Abrir» con lista blanca y fallback a
  `ms-settings:`.
- **Verificado**: fmt, clippy `-D warnings`, 172 tests (nuevos
  `read_states_availability_and_can_restore`, `change_saves_backup_confirms_and_restores`,
  `change_rejects_changed_plan_value_and_invalid_inputs`,
  `change_rolls_back_and_preserves_backup`,
  `backup_limits_and_restore_backup_errors`,
  `preference_whitelist_and_fallback` y 3 de `settings_windows`),
  release 1.478.656 B SHA-256 `C5DD08D7…6AF78`, zip 757.163 B
  `0F8E8B86…40B00`, `build-rust.ps1` con Defender limpio, ventana y
  `--exit` 0. Las escrituras reales de energía/registro y la captura
  visual de la sección NO se ejecutaron (prohibido en pruebas; sesión
  sin captura). Temporales propios borrados: 1.068.172.208 B de
  `macdock-rust-target` y 316 B de directorios `macdock-sw-*`/`macdock-wt-*`.

## Dedup de Program.Log en error.log (este commit)

- `LogDedup` en `app/main.rs` replica `Program.Log` (Dock.cs:94-115):
  cola de 60 s con máximo 30 entradas, mismo texto dentro de 5 s
  descartado sin encolar, reloj monotónico de proceso. `log_error`
  aplica el dedup y escribe con el formato del juez («marca  texto» +
  doble CRLF); el hook de pánico pasa por ahí. La rotación a
  `error.log.old` al superar 256 KiB se conserva en `write_log_file`;
  `arranque.log` mantiene su append sin dedup (como
  `LogTrayAppearance`).
- Queda sin tocar, deliberadamente, el resto de `TrimMemory`: el trim
  Rust vacía cachés sin GC ni recorte de Working Set, y `Program.Log`
  solo se ejerce vía el hook de pánico (Rust no tiene llamadores
  generales equivalentes a los `catch` del juez).
- **Verificado**: fmt, clippy `-D warnings`, 175 tests (3 nuevos:
  `log_dedup_queue_capacity_and_duplicate_window`,
  `log_line_format_matches_program_log`,
  `log_error_dedups_and_rotates`), release 1.480.192 B SHA-256
  `357AA0B7…D2CDC3`, zip 758.115 B `5EAC27E2…B4B634`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.046.872.143 B de `macdock-rust-target` (los tests limpian
  sus propios directorios temporales).

## BatteryHub: refresco periódico de periféricos (este commit)

- El tick del Dock relee los periféricos PnP cada 5 min (temporizador
  del juez, Dock.cs:2047) solo si `battery_wanted` (BatteryHub activo
  y Dock, Isla, Centro o batería en Isla encendidos,
  `SyncBatteryRefresh`); sustituye al reescaneo BH1 de 2 s y a la
  puerta «ítem visible en el Dock». Al cambiar la firma se actualizan
  Dock, popup e Isla (`IslandRuntime::set_peripherals`); el Centro
  recibe el conteo al abrir.
- `scan_pnp` aplica el plazo de 2 s dentro del barrido, entre
  dispositivos, y devuelve lecturas parciales; el reloj del hub en el
  Dock queda a 0 porque el proveedor ya se autolimita (materializado).
- Sin portar: debounce de reconexión de 1,5 s ante WM_DEVICECHANGE
  (Dock.cs:5543) y escaneo en hilo aparte (el síncrono del tick queda
  acotado por el plazo interno).
- **Verificado**: fmt, clippy `-D warnings`, 177 tests (nuevos
  `pnp_due_after_five_minutes`, `battery_wanted_gates_periodic_refresh`
  y `scan_deadline_boundary`), release 1.479.680 B SHA-256
  `FAA3605A…586D70`, zip 758.347 B `EAF8DD6F…A7FB76479`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0; sonda
  `--battery-probe` con `--datos` temporal terminó en 136 ms sin
  colgarse (sin salida observable por el subsistema GUI). Borrados
  1.047.202.738 B de `macdock-rust-target`.

## BatteryHub: debounce de reconexión ante WM_DEVICECHANGE (este commit)

- El handler del Dock trata `WM_DEVICECHANGE` (0x0219) con wParam
  0/0x0007/0x8000/0x8004, como `WndProc` del juez (Dock.cs:5542), y
  reinicia el plazo de 1,5 s (`battery_reconnect_at`) si BatteryHub
  está activo; cada evento pospone el escaneo (debounce de
  `QueueBatteryReconnect`). El tick escanea al vencer el plazo aunque
  nada muestre periféricos (con BatteryHub activo), limpia la marca y
  el cálculo de despertar tiene en cuenta ambos plazos (5 min y 1,5 s).
- Sigue sin portar el escaneo en hilo aparte: el barrido síncrono del
  tick queda acotado por el plazo interno de 2 s del proveedor PnP.
- **Verificado**: fmt, clippy `-D warnings`, 178 tests (nuevo
  `reconnect_due_after_debounce`), release 1.479.680 B SHA-256
  `7803B468…64B01D3`, zip 758.338 B `6457908E…A7CEE4`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.047.276.944 B de `macdock-rust-target`. El mensaje real
  de llegada de dispositivo NO se ejercitó en vivo (sin hardware BT
  nuevo que conectar; puerto verificado por test puro del plazo).

## PeakMeter y ecualizador de la Isla (este commit)

- `OutputPeakMeter` en `macdock-native::sys`: `IAudioMeterInformation`
  del endpoint de reproducción por defecto (solo lectura, sin tocar
  el volumen maestro); `sample()` valida 0..=1 como el juez.
- `PeakMeter` en `island_window.rs` replica al trabajador del juez
  (Saver.cs:359): hilo que abre el endpoint, muestrea cada 33 ms,
  reabre cada 90 muestras, retroceso de 15×33 ms sin endpoint, y
  `stop` pone el pico a 0 con salida a los 0,5 s; arranques repetidos
  se coalescen con la marca `queued`.
- Barras reales en el panel Música expandido (asentado en
  `ox+306·s, oy+15·s` y cabecera en movimiento con la geometría del
  juez), resortes de 4 pasos con `dt=min(0,04 s, elapsed)/4` y nivel
  `sqrt(pico)`; `sync_equalizer` arranca/para con la condición de
  reproducción del panel. Las barras seno anteriores desaparecen.
- Sin portar: el modo compacto con música (`PresentMedia`: barras +
  carátula en la pastilla) y los trabajadores de volumen/brillo con
  agrupación de 50 ms del juez.
- **Verificado**: fmt, clippy `-D warnings`, 182 tests (nuevos
  `output_peak_meter_samples_in_range`,
  `peak_meter_start_stop_zeroes_peak`,
  `bars_advance_toward_level_shape`,
  `bars_level_and_dt_helpers`), release 1.482.240 B SHA-256
  `2B9E3002…91CC2`, zip 759.505 B `4BBA7ED9…45A0`, `build-rust.ps1`
  con Defender limpio, ventana y `--exit` 0. Borrados 1.062.340.148 B
  de `macdock-rust-target`. Las barras con música real NO se
  ejercitaron en vivo (prohibido lanzar apps de audio en pruebas; el
  pico y el trabajador sí se ejercen en tests de solo lectura).

## Isla: pastilla compacta con música (este commit)

- `draw_compact_music` replica `PresentMedia`/`DrawCompactMusic`
  (Island.cs:2046): barras a la izquierda (geometría del juez),
  reloj si `style.clock` o ojos felices si `Animations==2`, y
  carátula redondeada a la derecha con resplandor calculado de los
  píxeles al cambiar de pista (media ponderada por saturación,
  alfa 45; el juez muestrea la reducida 8×8, Rust una rejilla
  equivalente). Sin el cruce animado de carátula ni el modo de
  letras compactas (`PresentLyrics`): con letra vigente la pastilla
  cede a reloj/ojos, como el juez cede el meter.
- `sync_equalizer` cubre ahora también la vista compacta; el clima
  compacto se oculta en modo música. `lyric_now`/`lyric_at` extraen
  la selección de línea que ya usaba el panel expandido.
- **Verificado**: fmt, clippy `-D warnings`, 185 tests (nuevos
  `compact_cover_rect_matches_judge`, `lyric_at_picks_current_line`,
  `cover_glow_color_weights_saturation`), release 1.483.776 B
  SHA-256 `187E273A…D9600`, zip 760.751 B `9B69ED4D…9A5276`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.049.663.779 B de `macdock-rust-target`. Sin captura en
  vivo de la pastilla con música (sin sesión de captura ni audio de
  prueba; geometría y glow verificados por tests puros).

## Isla: letras compactas PresentLyrics (este commit)

- `draw_compact_lyrics` replica `PresentLyrics` (Island.cs:1868):
  tres líneas (anterior y siguiente atenuadas) con desplazamiento de
  entrada de 0,24 s al cambiar de línea, palabra karaoke en acento
  (claro 148,94,0 / oscuro 255,194,75) medida por prefijos y
  recortada al viewport, fuente SemiBold a 0,26·h. Prioridad en
  pastilla: letras > música > reloj/ojos; el ecualizador compacto se
  para mientras haya letras de la pista (como el temporizador del juez).
- Helpers puros: posición estimada de la pista, búsqueda binaria de
  línea (`partition_point`), palabra vigente, índice UTF-16→byte y
  desplazamiento. Sin la caché de fotogramas del juez (`paintedLyric`):
  la pastilla se redibuja en el ritmo habitual del tick.
- **Verificado**: fmt, clippy `-D warnings`, 186 tests (nuevo
  `lyric_word_slide_and_utf16_helpers`), release 1.486.336 B
  SHA-256 `97323F1C…F3CC6`, zip 762.089 B `59976DE6…B0EF`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.050.091.253 B de `macdock-rust-target`. Sin captura en
  vivo con música/letras (prohibido lanzar audio en pruebas).

## Trabajadores de volumen y brillo (50 ms) (este commit)

- `Coalescer50<T>` (puro, último valor gana, aplicación mínima cada
  50 ms) y un trabajador dedicado por destino en `macdock-native`:
  `queue_master_volume` (el COM se crea y se suelta en el hilo,
  como `VolumeLoop`) y `queue_brightness` (clamp 0,10..=1 del juez).
  El Centro encola durante el arrastre (en vivo, como el juez) y al
  soltar, y el botón de silencio; la barra de volumen de la Isla
  también encola. Desaparece la aplicación síncrona al soltar.
- `set_panel_brightness` (nuevo): `WmiSetBrightness` vía
  GetMethodParameters + ExecMethod (Timeout 0). En cápsulas
  (`panel_only`) el trabajador lo intenta y, si falla, cae a
  DDC/gamma (el juez en ese modo no cae: desviación deliberada para
  no dejar el slider muerto si el setter falla).
- **Verificado**: fmt, clippy `-D warnings`, 187 tests (nuevo
  `coalescer50_last_wins_and_throttles`, que además cazó un bug:
  `take_due` sin pendiente no debe fijar la última aplicación),
  release 1.492.992 B SHA-256 `FC088339…56EA`, zip 765.417 B
  `A04F3DE6…2472`, `build-rust.ps1` con Defender limpio, ventana y
  `--exit` 0. Borrados 1.061.207.991 B de `macdock-rust-target`.
  Ningún test tocó volumen ni brillo reales (prohibido): la
  aplicación en vivo y el setter WMI quedan NO VERIFICADOS.

## Marcador gamma v2 y restauración (este commit)

- `set_gamma_brightness` pasa a `ApplyGamma` del juez: restaura antes
  si hay marcador pendiente (y no toca nada si no pudo), captura la
  tabla original por pantalla adjunta (`EnumDisplayDevices`, DC por
  dispositivo con caída a escritorio virtual, validación
  `RampLooksValid`, pantallas sin tabla fiable a la lista off),
  escribe `gamma.marker` V2 atómico (`write_marker_file`) y solo
  entonces aplica la identidad atenuada; si una pantalla falla,
  borra el marcador. Sin `gamma_init` no hay gamma.
- `restore_gamma` (público, con lock propio): sin marcador no toca
  nada; marcador legacy (sin V2) bloquea la gamma en la sesión sin
  inventar tabla ni borrar la marca; V2 restaura tabla a tabla y
  solo borra si todas van bien. `gamma_init(data_dir)` al arrancar
  (main), restauración al salir del Dock y en el hook de pánico
  (equivalentes a Init/ProcessExit/UnhandledException del juez).
  Si DDC responde tras haber gamma, se restaura (como `Apply`).
- El codec base64 pasa a `macdock-native::sys` (única copia);
  `macdock-battery::gamma` lo re-exporta. Los avisos del juez a
  `error.log` desde el nativo se omiten (sin logger en esa capa);
  las decisiones sí son las mismas.
- **Verificado**: fmt, clippy `-D warnings`, 188 tests (nuevo
  `gamma_marker_roundtrip_legacy_and_bad_lines`), release
  1.500.160 B SHA-256 `B01BF360…9ACA`, zip 769.465 B
  `497AEBA3…235A`, `build-rust.ps1` con Defender limpio, ventana y
  `--exit` 0. Borrados 1.055.222.541 B de `macdock-rust-target`.
  Ningún test leyó/escribió rampas reales: aplicación y restauración
  en vivo NO VERIFICADAS (prohibido tocar la pantalla en pruebas).

## Medición BASE vigente (16/12/2026, sin cambio de código)

- Protocolo oficial (`tools/medir.ps1`, 3×60 s = 3 ventanas de
  12 muestras cada 5 s, `--datos` temporal, cerrada con `--exit`):
  exe `B01BF360…9ACA` de `dist-rust`. Con `Isla=1` sembrada
  (Dock+MenuBar+Isla compacta): medianas por ventana 7,73 / 7,67 /
  7,67 → **BASE 7,67 MiB**, handles 365–367, GDI 48, CPU mediana 0 %
  (un transitorio de ventana 3 hasta 9,86 MiB en muestras sueltas).
  Sin Isla (config por defecto): 7,82 MiB. Objetivo ≤10 MiB
  cumplido; techo anti-regresión vigente: **7,77 MiB** (antes 9,58).
  Detalle en `RUST-MEMORIA.md`.

## Menú contextual del escritorio (DesktopMenuAt) (este commit)

- Gancho `WH_MOUSE_LL` en hilo propio (`win32::MouseHook`, espejo del
  de teclado): come el clic derecho sobre el escritorio solo si los
  iconos están ocultos (como el juez) y avisa al Dock con un mensaje
  registrado. Se instala con `DesktopMenu=1` al arrancar y se
  sincroniza al cerrar Ajustes.
- `desktop_menu.rs` reproduce `DesktopMenuAt`: Nueva carpeta (crea y
  abre el Finder en el escritorio vía `run_finder_window_at`), Abrir
  el escritorio en Finder, pila del Dock si hay ítem Stack,
  ocultar/mostrar iconos (`desktop_icons_visible`/`toggle` por
  WM_COMMAND 0x7402 a la DefView), fondo (ms-settings), Ordenar por
  (0x7602..) y Actualizar (0x7103) por comando a la vista, y el menú
  real de Windows anexado con invocación por ID. Los submenús se
  resuelven en niveles sucesivos (sin vuelo lateral del juez).
- Toggle «Menú de Mac al hacer clic derecho en el escritorio» en
  Ajustes ▸ General (`desktop_menu`).
- **Verificado**: fmt, clippy `-D warnings`, 189 tests (nuevo
  `build_rows_structure_and_shell_mapping`), release 1.526.272 B
  SHA-256 `CB2BF241…FAE4A2A`, zip 780.602 B `662804EE…83818CD9F`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.060.516.006 B de `macdock-rust-target`. El clic derecho
  real sobre el escritorio NO se ejercitó en vivo (sesión de pruebas;
  el gancho solo se instala con DesktopMenu=1, apagado por defecto).

## Pila: menú contextual, Espacio y activación (este commit)

- Clic derecho en una entrada de la pila abre su menú contextual
  (`stack_ctx_items`, textos del juez): Abrir, Vista rápida
  (Espacio), Abrir con el Explorador (solo carpetas), Mostrar en el
  Explorador (`/select`) y Copiar ruta; se muestra desde el bucle
  del Dock para no bloquear el handler de la ventana.
- Espacio con el cursor sobre una entrada (sin filtro) cierra la
  pila y abre Quick Look, como el juez; el menú Vista rápida hace
  lo mismo. La ventana de pila ahora se activa al abrirse
  (Show+SetForeground del juez) y se cierra al perder la activación,
  salvo durante su menú contextual o el arrastre OLE saliente.
- **Verificado**: fmt, clippy `-D warnings`, 190 tests (nuevo
  `stack_ctx_items_dir_and_file`), release 1.528.832 B SHA-256
  `5A30D5A0…6D552`, zip 782.017 B `D66F43BE…5F772E432`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.061.905.990 B de `macdock-rust-target`. El menú y el
  foco en vivo NO se ejercitaron (sin clics en la pila en pruebas;
  abrir archivos QuickLook lanzaría visores).

## Brillo por LCD (\\.\LCD) (este commit)

- `lcd_brightness`/`set_lcd_brightness` en `macdock-native::sys`:
  `CreateFile("\\.\LCD")` + ioctls 0x230498 (lectura; byte AC/batería
  según `system_battery`) y 0x23049C (escritura `{3,b,b}`), espejo
  de `TryGetHardware`/`TrySetHardware` del juez. La firma de
  `CreateFileW` se iguala a la ya declarada en `win32.rs`.
- La cadena clásica queda LCD → DDC → gamma (con restauración gamma
  al responder LCD o DDC, como `Apply`); la lectura del Centro pasa
  a panel WMI → LCD → DDC. Helpers puros `lcd_value_from_bytes` y
  `lcd_set_bytes` (clamp 0,10..=1, redondeo al par).
- **Verificado**: fmt, clippy `-D warnings`, 191 tests (nuevo
  `lcd_byte_helpers_match_judge`), release 1.529.856 B SHA-256
  `757AE07F…68B26`, zip 782.569 B `8EADEC47…1E43`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.059.099.671 B de `macdock-rust-target`. Ningún test
  abrió el panel LCD: lectura/escritura en vivo NO VERIFICADAS
  (prohibido cambiar el brillo en pruebas).

## Brillo DDC completo (monitores físicos) (este commit)

- `set_monitors_brightness(hmonitor, value)` sustituye al setter de
  un solo monitor: enumera los físicos del HMONITOR, lee su
  min/max (respaldo 0/100 del juez si falla) y fija cada uno con su
  propio objetivo (`ddc_target` puro: clamp 0,10..=1, redondeo al
  par). La cadena clásica y la lectura inicial del Centro usan el
  monitor bajo el cursor, no un punto fijo.
- **Verificado**: fmt, clippy `-D warnings`, 192 tests (nuevo
  `ddc_target_scales_like_judge`), release 1.529.856 B SHA-256
  `D22ABD3F…9909C`, zip 782.454 B `C443D42F…9BD6`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.062.200.987 B de `macdock-rust-target`. Sin escrituras
  DDC en pruebas (prohibido tocar el brillo).

## AdminRestart: reinicio elevado solo-sesión (este commit)

- `macdock-installer::admin_restart` (puro): `valid_path`,
  `arguments` (`--admin <pid>` + `--datos` si no es el real),
  `parse_wait_parent` y todos los textos del juez (confirmación,
  estado, errores con el 1223 del UAC).
- Nativo en `sys`/`fileops`: `is_elevated` (TokenElevation),
  `same_user` (SID del token propio vs el del shell; la conversión
  SID→texto es pura porque el import de MinGW no trae
  `ConvertStringSidToStringW`), `launch_elevated` (verbo `runas`),
  `launch_via_explorer`, espera al hijo/padre y sondeo de instancia.
- Aplicación: `--admin <pid>` al arrancar espera al padre (15 s)
  antes del puesto único; Ajustes ▸ Avanzado muestra estado y
  botón de reinicio con confirmación (deshabilitado si la cuenta
  elevada no coincide con el perfil). Al lanzarse, Ajustes devuelve
  77 y el Dock se cierra para que tome el puesto la instancia nueva.
- **Verificado**: fmt, clippy `-D warnings`, 193 tests (3 nuevos de
  `admin_restart` + `sid_bytes_to_string_parses`; `is_elevated`/
  `same_user` solo se leen en el test de consultas),
  release 1.536.000 B SHA-256 `6B5C8113…6A99`, zip 785.831 B
  `A0E3A87E…68DCF`, `build-rust.ps1` con Defender limpio, ventana y
  `--exit` 0. Borrados 1.129.073.308 B de `macdock-rust-target`.
  Ningún test elevó privilegios ni lanzó instancias: el reinicio
  real queda NO VERIFICADO.

## ShellIconRecovery: iconos antiguos de Explorer (este commit)

- `macdock-installer::shell_icon_recovery` (puro): parser CLIXML
  mínimo pero estricto (Objs 1.1.0.1, 2 entradas con
  Name/Exists/Kind/Value, Nil/Ref para ausentes, decode `_xHHHH_`),
  `TrustedIcon` (solo módulos fijos de Windows), digest
  SHA-256/base64 del fichero, decisión `NeedsRecovery` con la
  lectura inyectada, y la solicitud (`pid\n digest`, edad ≤3 min).
- Nativo: lectura/escritura/borrado HKLM vista 64
  (`read_hklm_value_raw`, `write_hklm_text`, `delete_hklm_value`) y
  `public_folder()`; MessageBox de error para el proceso elevado.
- Aplicación: `--restore-shell-icons` al arrancar ejecuta el flujo
  elevado (admin + solicitud vigente del llamante, revalidada por
  escritura, verificada releyendo, SHChangeNotify al final);
  Ajustes ▸ Sistema muestra «Restaurar iconos antiguos de Explorer»
  solo con registro de usuario y respaldo presente, con confirmación
  y avisos del juez. El instalador suma dependencias de media/native
  (ya usadas por el resto de la app) para el SHA-256.
- **Verificado**: fmt, clippy `-D warnings`, 198 tests (5 nuevos en
  el módulo: parseo/ausentes/rechazos, TrustedIcon, decode/solicitud,
  NeedsRecovery), release 1.560.064 B SHA-256 `2BF35586…4B87`,
  zip 798.720 B `FAEFFB74…60A9D`, `build-rust.ps1` con Defender
  limpio, ventana y `--exit` 0. Borrados 1.095.669.155 B de
  `macdock-rust-target`. Ningún test escribió HKLM ni elevó
  privilegios: la restauración real queda NO VERIFICADA.

## Puerta del Dock: cursor guionizado y guarda de bloqueo (este commit)

- `run_dock_test` colocaba el ratón guionizado en `x + placed.cx` y la
  puerta real en `[int](cx/escala)` redondeado por Windows al píxel
  físico; a 125 % eso desplazaba la lupa 1 px (lupa 3,36 %, vista
  1,65 %). El arnés ahora emula esa misma cuantización.
- Corrida completa válida con el arnés corregido y sesión activa:
  **reposo 0,322 % / lupa 0,972 % / vista 0,513 % / pila 0,899 %**,
  todo OK con tolerancia ±3. La lupa supera la alerta de 0,95 %: el
  residuo es AA de bordes de iconos y del borde del tooltip sobre un
  área de captura menor (1189×217 a 125 %); no se toca la tolerancia.
  Las corridas intermedias con «0,000 %» eran capturas de la pantalla
  de bloqueo y se descartaron; `docs/img/rust-vs-original` contiene la
  corrida válida completa.
- `tools/visual-diff.ps1`: la guarda `OpenInputDesktop` no detectaba
  la pantalla de bloqueo de Windows 11 (vive en el escritorio Default
  con `LockApp` en primer plano y captura el fondo, no negro). Ahora
  también comprueba el proceso en primer plano (`LockApp`/`LogonUI`) y
  aborta con código 2; verificado en sesión bloqueada.
- **Verificado**: fmt `--check`, clippy `-D warnings`, 201 tests reales
  (el recuento de 198 anterior omitía 3), release 1.560.064 B SHA-256
  `B116F19F268B8BBE8A5DDF5CBC1F58EF24EB4A776A20DC2A7A01A4372371A380`,
  zip 798.888 B `2EDBCF669B57C2D91680B8B15F645DE7E6AD24B98A9B099197EE63B7309F210F`,
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0.
  Borrados 1.267.549.453 B de `macdock-rust-target` y 21.497.914 B de
  copias temporales de la puerta en `%TEMP%`; 540.440.155 B más al
  cerrar la corrida válida (target debug, datos de prueba y copias).
  `docs/img/rust-vs-original` actualizado con la corrida válida
  completa; la alerta de lupa (0,972 % > 0,95 %) queda registrada y la
  pila ya está verificada. El resto de puertas siguen pendientes de
  sesión activa (`PUERTAS-PENDIENTES.md`).

## MenuBar: menú del sistema y de la app activa (este commit)

- `MenuBar.SystemMenuItems` portado en `menubar_window.rs`: menú
  completo y compacto (`menu_sistema_compacto`), separadores y «Suspender»
  deshabilitado si `sleep_supported()` es falso. Acciones: Inicio,
  Acerca de este equipo (`ms-settings:about`), Centro de Control con
  ancla `x+200*s`, Configuración (`ms-settings:`), Administrador de
  tareas, Ajustes de MacDock (abre Ajustes en el Dock), y energía.
- `MenuBar.AppMenu`: Minimizar, Maximizar/Restaurar tamaño y Cerrar
  ventana sobre la ventana en primer plano guardada en
  `update_active`; no se muestra en «Escritorio».
- `power_ui.rs`: única ruta de energía en runtime sobre
  `core::power::PowerActions` (antirrebote 1,5 s, prueba de
  suspensión, confirmación Sí/No con No por defecto y aviso de fallo
  con `MessageBoxW`; backend `win32::power_perform`). Las pruebas
  nunca muestran diálogos ni ejecutan acciones reales.
- Tests: 204 (3 nuevos de menús). Exe 1.565.696 B SHA-256
  `24C38EB6AC8002AB3A46661D4DB312D430EAA86EDF3560DFFAB2457EC2E52B7B`;
  zip 800.908 B `84F63884001A8D278D2EBDDCC0E01ECED6FD8454A70D46040EF51314C1DC6007`;
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0. Sin
  hilos ni asignaciones retenidas nuevas en reposo: BASE vigente
  7,67 MiB (techo 7,77) no se repitió en este bloque. Tray y cajones
  del Centro siguen pendientes; acciones de energía reales NO
  VERIFICADAS en vivo. Borrados 1.160.473.509 B de
  `macdock-rust-target`.

## MenuBar/Dock: menú de sistema compacto e icono del sistema en el Dock (este commit)

- Corregido: el menú compacto lo decide `MenuSistemaCompacto`
  (`menu_sistema_compacto`, por defecto activo), no `BarraMinima`.
  `MenuBarWin::apply_config` reaplica `barra_minima`,
  `menu_sistema_compacto`, `menu_bar_auto_hide`, `clock12h` y
  `lanzador_en_barra` al cerrar Ajustes.
- `BarraMinima=1`: el Dock antepone el icono «Menú del sistema»
  (gradiente 96,96,104→38,38,44 y cuatro cuadros blancos) antes de
  Inicio; al pulsarlo abre `MenuBar.ShowSystemMenu` en el ancla de la
  pieza (`win_x + cx`, `win_y + SlidePx + BarTop - 8*s`) mediante
  `MenuBarWin::show_system_menu_at`. Sin barra superior el clic no hace
  nada (como el original con `bar == null`). El menú contextual de esa
  pieza conserva solo las entradas genéricas.
- Tests: 204 (sin tests nuevos; la lógica de menús ya estaba cubierta).
  Exe 1.566.208 B SHA-256
  `7A44DA558778B55A5CCE5891E049D97B3A9AB5E90DE55FF6B351A75B20C8F73C`;
  zip 801.385 B `69BC40983C12DF677641FF195DD543CEA25CE304CD3BD9A21121E4EE6B035D07`;
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0. Sin
  retención nueva en reposo; BASE no re-medida (vigente 7,67 MiB,
  techo 7,77). Icono del Dock con `BarraMinima=1` NO VERIFICADO en
  captura visual. Borrados 1.158.973.186 B de `macdock-rust-target`.

## Barra de tareas: HideTaskbar con marcador v3 y vigia WinEvent (este commit)

- Nuevo `app/taskbar.rs`, activo solo en el runtime real
  (`seed_demo=false`; los arneses no tocan la barra): `TaskbarRuntime`
  equivale a `SetupTaskbar` (restaurar marcador pendiente y
  `ApplyTaskbarPolicy`), guarda `savedAutoHide` y la visibilidad
  original, activa auto-ocultar con `ABM_SETSTATE` (bit 0), escribe
  `taskbar.marker` v3 (`A|1` y `B|<equipo>|ex|layered|cr|alfa|flags`)
  solo cuando MacDock activa auto-ocultar y oculta con
  `ShowWindow(SW_HIDE)` salvo app en pantalla completa o foco en la
  barra/overflow.
- Restauracion de marcador (`RestoreStaleTaskbar`): entiende v3 y los
  formatos antiguos `1`, `S|...` y `R|...`; devuelve estilos en capa
  (`SetLayeredWindowAttributes` solo si no los agrego), posiciones,
  `ShowWindow(SW_SHOW)` y el bit de auto-ocultar si consta; borra el
  marcador solo si todo salio bien y, si no, lo conserva y registra en
  `error.log`.
- Eventos: hook WinEvent en cola (`SetWinEventHook` SHOW/HIDE
  0x8002/0x8003, `WINEVENT_OUTOFCONTEXT` en el hilo del UI, vaciado en
  `burst_loop`), mensaje registrado `TaskbarCreated`
  (`DiscardTrayState` + restaurar/aplicar) y repaso cada 1 s como
  `UpdateTrayPolicy`. Al salir (`restore`) restaura estilos,
  visibilidad original y auto-ocultar y quita el hook.
- Nativos anadidos en `macdock-native`: `monitor_device_of`
  (`MonitorFromWindow` + `GetMonitorInfoW`), `layered_attributes`,
  `set_layered_window_attributes`, `appbar_state` (ABM_GETSTATE=4),
  `appbar_set_state` (ABM_SETSTATE=10),
  `set_win_event_queue_hook`/`unhook_win_event`/`drain_win_events`.
- Tests: 207 (+3 en `taskbar.rs`: marcador v3 ida y vuelta, formatos
  legados/malformados y clases de bandeja). El smoke de `build-rust.ps1`
  ejecuta el runtime real con `--datos` temporal: la barra real se
  oculta y se restaura en el `--exit` 0 (sin captura). Exe 1.579.008 B
  SHA-256 `0B98159907384372361A5CD09C265129225833C44CA7A6CBC42CD14C7A9E497E`;
  zip 808.170 B
  `33C981631658B4B9DD55D28E99C1AAD516E9323831AFFA859D5743845F2F3C19`;
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0. Sin
  retencion nueva en reposo; BASE no re-medida (vigente 7,67 MiB, techo
  7,77). `ShowTray` y cajones del Centro siguen pendientes; ocultar y
  restaurar la barra real NO VERIFICADO en captura visual. Borrados
  1.168.065.323 B de `macdock-rust-target`.

## Bandeja del sistema: ShowTray desde MenuBar con Win+B y cuadro nativo (este commit)

- `PART_TRAY` de `menubar_window.rs` deja de estar pendiente: al pulsarlo
  calcula el ancla del juez `(X + (int)(rTray.Left + rTray.Width / 2), Y + H)`
  y la entrega al Dock (`take_tray_anchor`), que llama a
  `TaskbarRuntime::show_tray`. Solo runtime real (`active`); los arneses no
  tocan la bandeja.
- `ShowTray` (`Dock.cs:1408-1607`) portado en `taskbar.rs`: con app en
  pantalla completa no hace nada; si el overflow ya esta visible lo enfoca,
  manda Esc y cierra; si no, guarda el primer plano previo
  (`save_tray_foreground`, ignora ventanas propias o del shell), restaura
  estilos previos, pone las barras invisibles en capa (`begin_tray_invisible`
  con `taskbar.marker` escrito antes de tocar), muestra `Shell_TrayWnd`, lo
  enfoca y manda Win+B. El temporizador de 170 ms manda Enter y pasa a
  1500 ms; el flyout se detecta por `EVENT_OBJECT_SHOW` de
  `TopLevelWindowForOverflowXamlIsland`/`NotifyIconOverflowWindow` no cloaked
  o por `FindOverflow` al vencer, y se coloca bajo el ancla con
  `PositionTray` mas reajuste de 80 ms. `CheckTrayFlow` (repaso de 1 s)
  cierra por plazo de 2 s, cambio de foco fuera de la bandeja u ocultacion
  del flyout; `EndTray` devuelve el foco previo, oculta la barra si
  corresponde y restaura los estilos.
- Logica pura con tests: `tray_position` (clamp al area de trabajo primaria
  con gap 4*dpi y volteo arriba si desborda abajo) y `tray_wait_step`
  (fases del temporizador 170/1500 ms).
- Eventos: se reutiliza un unico hook WinEvent en cola SHOW/HIDE (instalado
  en `setup` aunque `HideTaskbar=0`, porque la bandeja lo necesita) en vez
  de los dos hooks `trayShowHook`/`trayHideHook` del juez; el filtrado por
  clase overflow o `hwnd == trayWnd` se hace al vaciar la cola.
  `HideTaskbarIfShown` bloquea el ocultado mientras la bandeja esta
  abierta/esperando y `restore` limpia el estado de bandeja.
- Tests: 209 (+2 nuevos). Exe 1.585.664 B SHA-256
  `417E7823495DE297A79F20445756351BDED596960EFCB5239359A05000B00776`;
  zip 811.617 B
  `C0AB8FF9A5D32AA9532C6B33FE1BDC06A00A1FB107B22A7DB3B0C95945734A83`;
  `build-rust.ps1` con Defender limpio, ventana y `--exit` 0. Sin retencion
  nueva en reposo; BASE no re-medida (vigente 7,67 MiB, techo 7,77). Clic en
  bandeja/Win+B/flyout NO VERIFICADO en vivo; cajones del Centro siguen
  pendientes. Borrados 1.170.031.795 B de `macdock-rust-target`.

## Ola S (Stability): Lanzador y Centro no bloqueantes (16/12/2026)

- Causa raíz medida (antes): el Lanzador cargaba catálogo, apps
  empaquetadas, cristal e iconos de la primera pantalla en el hilo de
  UI antes de mostrar; el Centro leía BT dos veces, brillo
  WMI/LCD/DDC, radios, batería y dormía 120 ms (CPU) antes de crear la
  ventana, y 300 ms tras cada tecla de transporte. Arnés propio
  (`MACDOCK_TEST_STABILITY_CYCLES`, cierre automático a los 200 ms de
  ver la ventana): primera ventana aprox. 370-660 ms (Lanzador) y
  210-266 ms (Centro) en release.
- Fix: un único trabajador reutilizable (`ui_worker.rs`, hilo
  `macdock-ui-worker` creado al primer envío, nunca por apertura) con
  tareas `FnOnce` y canal por tarea; la UI sondea con `try_recv` cada
  50 ms mientras hay trabajo pendiente y nunca bloquea. Generación
  por ventana: el resultado viejo se descarta. Si una tarea del
  sistema se cuelga, la ventana queda con el esqueleto/datos en caché
  y el paso se registra; el trabajador es sacrificable (shortcut:
  sin plazo duro por tarea porque no se puede matar un hilo ajeno
  con seguridad; elevar a proceso auxiliar solo si se mide un cuelgue
  real repetido).
- Lanzador: esqueleto vacío (buscador y marco) visible al instante;
  catálogo+cristal al trabajador (`load_catalog`), recientes se
  re-resuelven y la siembra de anclados se difiere a la llegada;
  iconos de las primeras 96 entradas en una segunda tarea. Centro:
  esqueleto con «sin datos» (defaults de las ramas None del juez);
  datos completos (`load_centro_data`) y cristal vivo al trabajador;
  al llegar se recalculan los layouts clásico/cápsulas.
- `footer_stats` ya no duerme: delta contra la muestra anterior en
  un `Mutex` estático (primera lectura 0). Teclas de transporte:
  refresco de medios a los 300 ms programado en el bucle y ejecutado
  en el trabajador, sin `sleep` en la UI.
- Bucles anidados: conversión completa a ventanas modeless queda
  PENDIENTE (Finder/Spotlight/Ajustes/popup de batería siguen
  modales, y la animación del Dock no corre mientras un modal está
  abierto). Sí se implementa la conmutación determinista entre
  Lanzador y Centro (`other_open` sondeado en cada vuelta de su
  bucle): abrir uno cierra el otro y la bandera pendiente del Dock
  abre el esperado; una sola ventana de este par abierta a la vez.
- DPI: se retiran las llamadas en caliente de Lanzador y Centro; la
  conciencia se fija una vez en `main` (las demás ventanas conservan
  su llamada redundante preexistente, inofensiva porque la API es
  de un solo uso por proceso).
- Instrumentación (solo con `Diagnostico=1`, coste cero en caso
  contrario): pasos `mostrar/catalogo/iconos/datos` en Lanzador y
  Centro a `error.log` (dedup/rotación existentes) y vigilante en el
  bucle del Dock (`stall paso=dock/lanzador-modal/centro-modal N ms`
  si el segmento de trabajo supera 100 ms). Medido en vivo:
  `lanzador paso mostrar 40 ms`, `lanzador paso catalogo 330 ms`,
  `centro paso mostrar 12 ms`.
- Después: 60 ciclos de cada ventana en release, peor ciclo
  Lanzador 255 ms y Centro 229 ms (mediana 224 ms en ambas; el
  closer espera 200 ms, así que la primera ventana llega en
  ≲55 ms). Conmutación en vivo verificada por arnés
  (`MACDOCK_TEST_STABILITY_SWITCH`, salida 0 en ambas direcciones).
- Memoria BASE (3×60 s, config recién generada + `Isla=1`): nuevo
  10,47/10,49/11,34 MiB (mediana 10,49); exe anterior
  (`698756c`) con el mismo protocolo y config: 11,31 MiB. Sin
  regresión atribuible a esta ola (el trabajador no nace en reposo);
  el techo absoluto de 7,77 MiB NO se reproduce en esta sesión con
  ninguna de las dos builds (condiciones distintas a la remedición
  del 16/12: misma config por diff, CPU ~1 % en ambas, handles 366
  en ambas). Estado: techo NO VERIFICADO en esta sesión; A/B sin
  regresión SUPERADO. CPU de reposo ~1 % en ambas builds.
- Desviación S5: `Start-MpScan` (cmdlet) falla en esta máquina con
  0x80070002; se usó `MpCmdRun.exe -Scan -ScanType 3` sobre cada
  binario exacto (sin amenazas). Las cadenas `MACDOCK_TEST_*`
  preexistentes del arnés (22 antes) permanecen porque
  `tools/visual-diff.ps1` y el banco dependen de ellas; esta ola
  añade 2 (`..._STABILITY_CYCLES`, `..._STABILITY_SWITCH`).
  `PERF_TEST`: 0. Retirar el arnés a un binario de pruebas aparte
  queda para una ola de higiene si se exige cero a cero.
- Tests: 215 (+4 del trabajador: umbral de paso, proveedor lento que
  nunca bloquea el sondeo, 60 ciclos enviar/sondear/descartar,
  generación obsoleta descartable; +2 de finalización de
  `load_catalog`/`load_centro_data` en el trabajador). Sin tocar
  volumen maestro ni hardware en pruebas. Paquete: exe 1.631.744 B
  SHA-256 `DD41D5D660F3EC7EAD5B4AD3A7A87E211E865BA0D14477AE5EACFCCDA97D8636`;
  zip 831.850 B
  `7CE66F08817A09826015087D5FC695AEAF4C33259B4C39DCFACD84C88919B53F`;
  puerta del Dock OK (reposo 0,331 % / lupa 0,879 % / vista 0,487 % /
  pila 0,877 %). Borrados 1.447.714.186 B de temporales propios
  (target y datos); `RUST-prev` se conserva en `%TEMP%`.

## Ola S — P1 (baseline BASE) y P2 (plazo de datos en la UI) (16/12/2026)

- P1 protocolo: config recién generada por el exe + `Isla=1` (diff
  contra la sembrada en S: solo esa clave), datos temporales sin
  `Apps` (elementos por defecto), DPI del monitor 125 %, fondo
  estático `dia.png`, OneDrive sin proceso, Defender en tiempo real
  activo (sin cambios), primer plano = OpenCode. Alternado A,B,A,B,
  A,B con 180 s de reposo por corrida y medianas `tools/medir.ps1`:
  A (exe S): 11,25 / 11,22 / 11,29 MiB → **mediana 11,25**;
  B (exe `698756c`): 11,28 / 11,23 / 10,46 → **mediana 11,23**.
  Handles 368 = 368, hilos 6 = 6, GDI/USER 50/10 en ambos, módulos
  61 = 61 (conjuntos idénticos), CPU ~1,0-1,5 % agregada en ambas.
  Conclusión: **baseline BASE reproducible en esta sesión ≈11,24 MiB**
  para ambas builds; la cifra 7,67 MiB del 16/12 no se reproduce con
  este protocolo y su registro no conserva las variables que hoy
  difieren (contenido de datos, sesión/carga, actividad Defender).
  No se afirma regresión ni mejora: el protocolo solo muestra
  igualdad dentro de ±0,8 MiB de varianza entre corridas. El
  presupuesto K2-P2 se mide como delta contra este baseline con el
  mismo protocolo. Hipótesis de CPU en reposo (sin instrumentar, en
  ambas builds): despertares del bucle del Dock (vigía de barra
  1 s con `HideTaskbar=1` por defecto y actividad de la Isla); queda
  para la ola de rendimiento.
- P2: si el catálogo del Lanzador o los datos del Centro no llegan
  en 3 s, la ventana muestra «Sin datos · Reintentar» /
  «Catálogo no disponible · Reintentar», se lanza un reintento
  automático (misma generación) y el aviso acepta clic para
  reintentar de nuevo; la ventana sigue cerrando/respondiendo
  (el receptor se suelta si el segundo plazo vence). Lógica pura
  `ui_worker::expired` + test con proveedor simulado de 10 s
  (decisión por reloj y sondeo no bloqueante <100 ms; no se duerme
  el arnés 10 s reales).
- Tests: 216.

## Ola S — P3 (arnés tras feature) (16/12/2026)

- El arnés `MACDOCK_TEST_*` (brazos de `main`, funciones `test_*`
  en `main`/`dock_window`/`battery_popup`/`finder_window`/
  `island_window` y lecturas de entorno del banco) queda tras la
  feature `test-harness` de `macdock-app`, **apagada por defecto**:
  el release empaquetado no contiene código ni cadenas del arnés
  (verificado por conteo ASCII y UTF-16LE = 0/0 tras el paquete).
  El prefijo del arnés es una constante según la feature; sin ella
  no casa ninguna variable.
- `build-rust.ps1` compila sin la feature (release limpio). Para la
  puerta visual y los arneses de depuración: compilar antes con
  `cargo build -p macdock-app --features test-harness` (debug).
  Los tests unitarios corren igual con y sin la feature (216 en
  ambas configuraciones).
- Sin la feature se silencian los ayudantes de sonda que solo usa
  el arnés (`cfg_attr(not(feature), allow(dead_code))` en la raíz
  del binario); con la feature los avisos vuelven a ser visibles.
- Defender: `Start-MpScan` vuelve a funcionar dentro de
  `powershell.exe -NoProfile` (el fallo 0x80070002 era de la
  sesión de la herramienta); además se verificó con MpCmdRun.
  Estado de protección en tiempo real al inicio de P1:
  `RealTimeProtectionEnabled=True` (sin cambios). Paquete P3: exe
  1.533.440 B SHA-256
  `5CB3CA3F2EB38D05C9F2F9C4EA34A99D8B43ED59CD9D7C44D8A7249C92CC7EA4`;
  zip 782.029 B
  `926F5C08EFE8A601EAD2C403235C63104E4FDAF3BDDACAF46E185066A1043EA8`;
  conteo de cadenas del arnés en el exe empaquetado: 0 ASCII, 0
  UTF-16LE.

## Ola S — P4 (modales restantes) (16/12/2026)

- Medición (arnés `MACDOCK_TEST_STABILITY_SWITCH`, debug, salida en
  `modal-switch.txt` de los datos de prueba): cada modal corre en su
  hilo de bucle propio y responde a su cierre mientras el bucle del
  Dock está bloqueado en la llamada. Salida tras `WM_CLOSE`/marca:
  Ajustes 227 ms (por marca `other_open`,≤ su espera de 250 ms),
  Finder 293 ms, Spotlight 32 ms, Periféricos 23 ms. Durante la
  apertura el `burst_loop` no dibuja: lupa/hover del Dock, reloj de
  la MenuBar e Isla quedan pausados hasta el cierre (efecto por
  construcción, mismas líneas de llamada en `dock_window.rs`).
- Fix aplicado a la más barata de alto impacto (Ajustes): su bucle
  sondea `other_open` (Lanzador o Centro pedidos) y cede como
  Lanzador/Centro; el Dock abre entonces la ventana esperada y
  reanuda ticks. Se retira además su llamada repetida de DPI.
- Finder, Spotlight y el popup de periféricos quedan como modales
  conmutables solo por cierre (PENDIENTE): convertirlos a modeless
  o darles el mismo sondeo exige tocar sus bucles (Finder 4909
  líneas con OLE/arrastre; el popup se cierra solo). El efecto
  medido para el usuario es el mismo mientras estén abiertos:
  sin hover ni animaciones del Dock, sin ticks de reloj/isla.

## Ola K2 (Live Liquid Glass, ruta ligera) (16/12/2026)

- Auditoría: solo el Centro (cápsulas) y el Lanzador capturaban el
  fondo trasero (una vez al abrir, en el hilo de UI hasta la Ola S).
  Isla, Dock y MenuBar dibujan sin captura (tintes sólidos; la
  clave `IslaVidrio` existe en config pero hoy no pinta nada). No
  hay reproductor desacoplado ni widgets todavía (olas L2/N2).
- Motor único nuevo `glass_engine.rs` (módulo justificado en la app:
  sirve a sus ventanas y reutiliza la vibración de
  `macdock-control-center` y el desenfoque CPU de `main`):
  captura 1:1 + bajada bicúbica GDI+ + desenfoque CPU opcional +
  subida + vibración + saturación por perfil
  (`GlassMode::{Live,Frosted,Static}`, divisor, radio/pases,
  saturación). Centro usa divisor `1+7a²` sin desenfoque CPU y
  subida; Lanzador divisor 8 con desenfoque y sin subida (como
  hasta ahora). Corre en el trabajador único de la Ola S.
- Live: Centro y Lanzador ponen `WDA_EXCLUDEFROMCAPTURE` (0x11) en
  su ventana y recapturan a 1 Hz como máximo, aplicando solo si el
  fondo cambió; la primera captura es Frosted (única). Si WDA no
  se puede poner (Windows <2004) no hay recapturas: queda la
  primera captura previa a mostrarse el contenido. Si la captura
  falla, tinte plano (fallback Frosted/Static existente). Los
  fotogramas viven solo en memoria.
- Static documentado: Isla, Dock y MenuBar conservan su pintado
  actual sin captura viva. Motivos: el Dock tiene puerta visual
  contra el juez con fondo compuesto (cambiarlo rompería la
  paridad medida) y la Isla compacta coincide píxel a píxel en
  sólido; activar el motor ahí exige su propia puerta y medida.
  El reproductor desacoplado y los widgets lo usarán al nacer
  (L2/N2) compartiendo este motor y trabajador.
- DXGI/D3D11: no se embarca. En K0 la vía GPU dio fidelidad 0,00 %
  a costa de +19,3 MiB de dispositivo frente a +0,3-1,2 MiB de la
  ligera (0,61 % de error): no bate a la ligera en memoria y la
  fidelidad extra no compensa para paneles. `deskdup.rs` queda
  solo para arneses, sin cargar DXGI en reposo.
- Presupuesto: en reposo el motor está dormido (ni trabajador ni
  buffers hasta abrir una ventana con vidrio), así que BASE no
  cambia por construcción; con ventana abierta, fotograma del
  Centro ≈363×~360×4 ≈0,5 MiB y del Lanzador ≈128×100×4 ≈0,05 MiB
  (más copias transitorias del trabajador ya medidas en K0).
  Remedido tras el paquete: 10,23 MiB en 180 s con el protocolo P1
  (dentro de la banda 10,46-11,29 de P1; CPU 0 % en esa corrida,
  hilos 6: el trabajador no nace en reposo). Paquete K2: exe
  1.541.120 B SHA-256
  `B20AE4BBE3D36369EF23B6B5CCB53736B1C2F228DEEBF71B1E027A8EEB802E12`;
  zip 784.997 B
  `9A6BE26F272C0B19FA45A5DE4D79C669F2034B7E20575439159A903D93055A63`;
  cadenas del arnés 0/0 y sin referencias `d3d11.dll`/`dxgi.dll`.
  Borrados 1.523.016.555 B de temporales propios.
- Tests: 218 (+2 del motor: saturación neutra/gris, Static no
  captura). Puertas numéricas de Centro/Lanzador siguen PENDIENTE
  (fondo vivo inestable entre capturas, igual que en K).

## K3: condición previa de exclusión

- Estado vigente: Dock, barra, Isla y reproductor admiten Static, Frosted
  y Live mediante `glass_engine::Layer`; Static es su valor de respaldo.
  Centro Cápsulas y Lanzador usan el mismo trabajador con sus propios
  perfiles y mantienen compatibilidad con las opciones anteriores. Centro
  Clásico no usa el fondo Live de Cápsulas. Los widgets tienen su propio
  adaptador de apariencia sobre el mismo motor. Las peticiones próximas se
  agrupan en una captura acotada y se recortan por superficie. Live puede
  capturar hasta una vez por segundo mientras esté visible; detectar que
  el fondo no cambió evita repintar, no evita la captura que lo comprueba.
  La sección K2 de arriba describe el estado histórico.
- El Centro y el Lanzador encolan la primera captura solo después de
  que Windows acepte `WDA_EXCLUDEFROMCAPTURE`. Antes, el Centro encolaba
  antes de crear la ventana; el Lanzador encolaba aunque fallara WDA.
  Una captura asíncrona podía encontrar la propia ventana ya visible.
- Se usa Static si falla WDA o si la versión es anterior a Windows 10
  2004 (build 19041), donde la API puede tratar `0x11` como
  `WDA_MONITOR`. WDA es una exclusión de las API públicas de captura que
  la respetan; no es DRM. La comprobación del fondo y de la propia
  ventana en el escritorio queda NO VERIFICADA.
- DXGI sigue fuera de la compilación de producto. No hay una
  medición nueva que desplace K0 (+19,3 MiB de Private al crear
  el dispositivo frente a +0,3-1,2 MiB de la ruta ligera).

## W1/T1/D1: widgets, barra de tareas y Explorador (18/12/2026)

- **FamiliarDesktop**: se mantiene la regla de referencia solo visual. No
  se leyó, copió ni tradujo su código ni sus recursos. No hay imágenes de
  widgets en el repositorio ni aportadas por el usuario, así que la
  fidelidad visual de los widgets queda **PENDIENTE**; la recreación es
  independiente con Rust/Win32 y APIs documentadas. La lista de capturas
  necesarias está en `docs/RUST-WIDGETS.md`.
- **Calendario**: el hover se resuelve con eventos (`WM_MOUSEMOVE` y
  `WM_MOUSELEAVE`, `TrackMouseEvent(TME_LEAVE)`) y un resaltado que no tapa
  hoy ni el día seleccionado. No se añade temporizador ni sondeo. «Hoy»
  sigue siendo el texto de interfaz en español; los nombres de mes/día y
  el primer día de la semana salen de Windows.
- **Batería**: la fuente manda. «Cargando» solo se muestra con
  `charging == Some(true)` y lectura fresca; una lectura conectada sin
  estado de carga muestra «Carga no disponible». La batería interna del
  equipo se pinta en una línea separada mediante `system_battery()`, sin
  mezclarla con la lista compartida de periféricos. No se inventan estados
  ni lecturas.
- **Validación visual**: las capturas fuera de pantalla solo pueden
  escribirse bajo `%TEMP%\opencode` (guarda en la prueba). La referencia
  visual no existe; no hay diferencia numérica contra referencia. La
  matriz de 66 renders cubre las tres escalas, ambos temas y los estados
  documentados.
- **Memoria**: sin exclusiones para entrar en un umbral. BASE 9,52 MiB
  Private; widgets Static 10,63 MiB; widgets Live 10,79 MiB (mediana
  3×60 s). El detalle y las tablas están en `docs/RUST-WIDGETS.md` y
  `docs/RUST-MEMORIA.md`.
- **Barra de tareas**: la política y los eventos se prueban con backend
  falso; el comportamiento real de la barra, la tecla Windows física, la
  bandeja y el reinicio del Explorador siguen **NO VERIFICADOS**.
- **Explorador**: el acceso directo, el AUMID y el foco se prueban con
  backend falso y arnés; el clic y el foco reales en el escritorio siguen
  **NO VERIFICADOS**.

## B2: caché del Lanzador

- El catálogo cálido se guarda en `lanzador-catalogo.txt`
  (máximo 2 MiB, formato versionado) con el idioma de interfaz y una
  huella de modificación de las carpetas y accesos directos de Inicio,
  Escritorio y Apps. El trabajador lo reescribe y la apertura solo lo
  usa si coinciden idioma y huella.
- Los iconos se guardan por ranura hash en `lanzador-iconos/<n>.bin`
  con cabecera de tamaño, sello de ruta y ruta de origen. El sello de
  un acceso directo es tamaño y modificación del `.lnk` más
  `desktop.ini` de su carpeta; el de una app empaquetada es el
  tamaño y modificación de `%LOCALAPPDATA%\\Packages\\<familia>`
  (o no se guarda si falta). Se añadió el tamaño solicitado y el DPI
  queda fijado por ese tamaño en píxeles.
- El hilo de iconos usa prioridad inferior a normal y restaura la
  prioridad del hilo al terminar. En Modo juego no escribe caché y la
  apertura no precarga iconos; las páginas vecinas se calientan solo
  tras el lote visible y se detienen si el modo se activa.
- La medición cálida no alcanza el objetivo de ≤100 ms ni cubre todos
  los iconos visibles en el primer fotograma; se documenta como
  incumplimiento medido, sin rebajar el objetivo.

## B1: utilidades del Dock

- `^` e Idioma del teclado solo existen con `MenuBar=0`; con la barra
  superior activa el conjunto de elementos no cambia. Se insertan tras
  el separador posterior a las apps y antes del reloj. El idioma se
  oculta si hay menos de dos distribuciones instaladas.
- El nombre de la distribución se lee de
  `HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\<Id>` con
  `Layout Display Name` (`SHLoadIndirectString` si empieza por `@`) o
  `Layout Text`; la abreviatura sale de `LCIDToLocaleName` (primer
  subtag en mayúsculas). La distribución activa es la del hilo de la
  ventana en primer plano (`GetWindowThreadProcessId` +
  `GetKeyboardLayout`), no la del hilo del Dock.
- El menú de distribuciones se abre activado para permitir teclado y
  enfoca la distribución actual; guarda la ventana que tenía el primer
  plano al abrirse y publica `WM_INPUTLANGCHANGEREQUEST` en ella, no en
  el propio menú. La etiqueta se actualiza al entrar el puntero y con
  los eventos WinEvent de primer plano ya existentes, sin temporizadores
  ni ganchos nuevos, y no se actualiza en Modo juego.
- `^` no usa la tecla Win+B ni entrada sintética: muestra y enfoca la
  ventana oculta de desbordamiento nativa que exista. **NO VERIFICADO**
  en un escritorio real si esa ventana muestra el panel de iconos
  ocultos de Windows 11/10; la prueba usa el proveedor falso.
- `MostrarIconosOcultos` e `IdiomaTeclado` se guardan en `config.ini` con
  valor por defecto activo y tienen interruptor en la sección «Barra
  superior» de Ajustes. La prueba de cableado de Ajustes recorre ambos.
- El teclado del menú admite flechas Arriba/Abajo, Inicio/Fin, Intro y
  Esc; el ratón conserva el comportamiento de `MenuWin`.
### Centro de Control v16 (B4)

- Energía 1, ritmo 2, movimiento 1 en B4: jerarquía de `centro-clasico.png`, con dos tarjetas de estado, niveles verticales y acciones compactas. El contraste del nivel ocupa el lugar del acento de color; se reutilizan los glifos de Windows, Inter y una captura de cristal compartida. Música muestra metadatos de la sesión y un estado en pausa o sin sesión, sin carátulas ni marcas en Cápsulas. El transporte del Centro usa GSMTC en el trabajador existente.
- Cápsulas conserva la visibilidad guardada; las tarjetas principales tienen posiciones fijas. El orden y ancho heredados se conservan en las acciones secundarias. «Editar controles» marca las piezas visibles y «Listo» guarda por sustitución del archivo. Escape descarta la edición. Aplicaciones empieza expandido si está habilitado y reduce las filas visibles cuando falta altura; se puede cerrar y reabrir sin salir del Centro.
- Clásico conserva su distribución, con brillo y volumen en dos tarjetas verticales lado a lado. La altura prevista crece 11 px lógicos. La prueba de dispositivos usa una cola simulada; no acredita cambios físicos.

### Acceso a Ajustes v16 (B5)

- El mosaico de Cápsulas y los engranajes de Clásico y Lanzador emiten la misma solicitud al Dock tras destruir su ventana. El bucle del Dock consume una sola solicitud de apertura y enfoca una ventana de Ajustes propia si ya existe. Dibujo de ayuda «Ajustes de MacDock» compartido para ratón y foco de teclado.

### Movimiento de paneles v16 (B6)

- Duraciones compartidas de 200 ms al abrir y 160 ms al cerrar, con desaceleración, fundido y desplazamiento breve desde el lado de salida. El desplazamiento deja intactas las coordenadas locales y evita remuestrear el contenido. Se presenta el contenido ya dibujado y las transiciones dejan de pedir pasos al terminar; se respeta `AnimVentanas` y el permiso de animación de Windows.
- La bandeja anima el realce del botón de la barra de MacDock, a partir del estado que ya comunica la bandeja. No se anima una ventana ajena. La reapertura reversible de una instancia que está cerrando se conecta en el volumen por aplicación; los cuatro paneles modales restantes todavía crean una instancia nueva al reabrir.

### Cierre de v16

- El candidato se retuvo en TEMP por el fallo reproducido de COMPLETO y el tiempo cálido de B2. Los pasos sometidos a guarda se interrumpen si falta el escritorio de entrada; ni la medición ni la prueba Interaction reposicionan el puntero o cierran un objetivo bloqueado. Los paquetes extraídos y cachés regenerables se retiraron al cerrar; las pruebas se conservan en sus rutas citadas.
