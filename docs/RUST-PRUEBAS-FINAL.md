# Pruebas finales de MacDock Rust · v9

## Ronda v38b

La base reconciliada y los árboles recuperados de v36 y v37 pasaron
formato, Clippy con `-D warnings` y enlace de las unitarias de los
15 crates mediante `--no-run`, en las variantes normal y `test-harness`.
El cotejo del PE anterior de v37, limitado a VERSIONINFO, confirmó
la marca EDRIONYX y la ausencia de la marca anterior en sus campos.

No se ejecutaron unitarias ni pruebas de escritorio. La guardia de
Defender devolvió código 1 al encontrar los tres DetectionID de v32
y los arranques quedaron **NO VERIFICADOS**.

## Ronda v35

`cargo fmt --check` y Clippy con `-D warnings`, normal y con
arnés, aprobados. Los resultados de v33 no acreditan
visibilidad ni regresión del EXE v35. Véase el
[informe de evaluación](INFORME-CIERRE-V35.md).

## Ronda v34

[Evidencias de la investigación](INFORME-CIERRE-V34.md): PE
comparado por SHA-256 y secciones; respaldo v28 cotejado en
10/10 archivos; 39 C# coinciden con el juez. No hubo pruebas
ejecutables v34. Matriz visual, presupuestos y A/B: **NO VERIFICADAS**.

## Ronda v33

El [informe v33](INFORME-CIERRE-V33.md#d-fotogramas) separa
las acciones comprobadas con BitBlt en escritorio, los ensayos
del motor y la aceptación pendiente del EXE exacto.

## Ronda v32

El [informe v32](INFORME-CIERRE-V32.md) recoge dos ventanas
diagnósticas de Vivo. Los nombres internos permiten identificar
el segundo hilo como `macdock-glass`. Los bancos aislados y las
ventanas de diagnóstico no se cuentan en el A/B del release.
El A/B completo usó 22 ventanas válidas: 3 por EXE para BASE y
COMPLETO fijos, y 5 por EXE para Vivo cambiante. El candidato
alcanzó 2,399 capturas/s de mediana frente a 2,290 en v28.
Las 22 puertas de escritorio, ambas suites de 15 crates y las
pruebas dirigidas de mezclador y Baterías finalizaron con salida 0.

## Ronda v31

### Reposo del candidato exacto

EXE `6824493CB77DB0D18A87E6FC165D596801AAA4978E84EABCA270D480E58C0D0A`,
fuente `d0489f5`. Tres ventanas por EXE y perfil, intercaladas con
v28, de 185,410 a 185,597 s. Se usó `--datos` sin activar el Dock;
Explorer conservó el primer plano, con HWND estable en cada
ventana. El INI fue idéntico por perfil entre versiones, con
animación de ventanas externas y modo juego desactivados. El
fondo propio cambiante alternó color unas 8,96–8,97 veces/s.

| Perfil | Private MiB v28 → v31 | Working Set MiB v28 → v31 | CPU de MacDock v28 → v31 | CPU del sistema v28 → v31 |
|---|---:|---:|---:|---:|
| BASE fijo | 7,42 → 7,45 | 31,13 → 30,36 | 0,000000 → 0,000000 % | 3,436448 → 3,332947 % |
| COMPLETO fijo | 11,74 → 11,28 | 49,21 → 49,28 | 0,032646 → 0,032646 % | 3,232019 → 3,396254 % |
| Vivo cambiante | 11,98 → 11,98 | 51,07 → 51,04 | 0,368432 → 0,351685 % | 3,823607 → 4,015959 % |

BASE y COMPLETO fijo aprueban. En Vivo, las tres trazas del
candidato dieron 1,429, 1,401 y 1,354 capturas/s; el menor tramo
registrado de un minuto fue 1,300/s. La mediana de v28 fue 2,278/s.
La cadencia sostenida supera el mínimo observado. La CPU
cambiante queda **NO APROBADA**: bajó 4,55 %, frente al 30 %
exigido como alternativa al techo absoluto de 0,1 %.
Las trazas incluyen calentamiento y cierre; la CPU corresponde
a las ventanas de reposo. Evidencia:
`%TEMP%\opencode\v31\sin-forzar-foco`.

Los contadores acumulados por ventana muestran medianas de 1 134
→ 1 094 sondas, 451 → 280 capturas completas y 305 → 253
composiciones. No hubo fallos de captura en las seis trazas.
El hilo del Dock consumió 3 265,625 → 3 015,625 ms de CPU por
ventana; el otro hilo con mayor consumo, sin nombre recuperado,
pasó de 2 046,875 a 2 062,5 ms. Esto permite orientar el siguiente
banco, sin atribuir la CPU restante a una llamada concreta.

### Primer comparativo de cadencia

Los EXE exactos en este ensayo fueron v28 publicada y el intermedio
de `07934c0` (`323208AD3D9C12F258A081722F07BAA843D99FADDB296255974834DDA50B2172`).
El INI coincide, ambos HWND fueron estables y el fondo propio cambió
8,99 veces/s. La duración de las trazas de captura incluye el
calentamiento y el cierre; la CPU corresponde solo a la ventana de
reposo. Evidencia en `%TEMP%\opencode\v31\cadencia-medida.csv`.

| EXE | Reposo (s) | Private MiB | CPU app | CPU sistema | Capturas/s | Peor tramo de un minuto |
|---|---:|---:|---:|---:|---:|---:|
| v28 | 186,001 | 11,64 | 0,354922 % | 15,498887 % | 2,507 | 2,361 |
| v31, cadencia | 185,784 | 12,23 | 0,365849 % | 6,196458 % | 1,444 | 1,350 |

El menor número de capturas no redujo la CPU de MacDock en este par.
La CPU del sistema tuvo cargas distintas. El controlador heredado usó
`--primer-plano`: el EXE activa el Dock al iniciar y adjunta
temporalmente la cola de entrada del HWND en primer plano. Se conserva
el par como diagnóstico; no cuenta para la puerta sin forzar foco ni
representa al candidato final.

### Captura GDI en el arnés

Fondo propio opaco y con franjas, región de 480 × 224. Las cifras
son tiempo de pared medio. `Instant` en Windows usa QPC; el banco
puede medir el retorno de `BitBlt` y un `GdiFlush` posterior, pero
no separa la transferencia de la espera interna de `BitBlt`.

| Ensayo | Capturas | BitBlt (ms) | GdiFlush (ms) | Lectura y conversión (ms) | Total (ms) | GDI inicio / pico / final |
|---|---:|---:|---:|---:|---:|---:|
| Instrumentación inicial | 20 | 15,069 | 0,006 | 1,289 | 16,473 | 3 / 3 / 3 |
| DC y bitmap nuevos | 300 | 14,906 | 0,007 | 1,400 | 16,434 | 3 / 3 / 3 |
| DC y bitmap reutilizados | 300 | 15,080 | 0,007 | 1,339 | 16,448 | 3 / 6 / 3 |

El bitmap se deseleccionó antes de `GetDIBits` en las dos variantes.
La reutilización devolvió los objetos GDI al nivel inicial y no
redujo el tiempo total en este banco. No se integró en el producto.

En nueve composiciones finales de Centro, `StretchBlt` cambió
274 304 de 967 680 píxeles con `HALFTONE` y 269 915 con
`COLORONCOLOR`. Se conserva la reducción bicúbica actual.
`CAPTUREBLT` dio cero diferencias en este fondo opaco; parpadeo y
equivalencia con ventanas en capa **NO VERIFICADA**. `SRCCOPY`
sigue en el producto. Evidencia: `%TEMP%\opencode\v31\captura-085947177`.
Las medianas de pared de las nueve tomas intercaladas fueron
11,115 ms (`SRCCOPY`), 13,496 ms (`HALFTONE`), 16,427 ms
(`COLORONCOLOR`) y 18,068 ms (`CAPTUREBLT`). El orden fijo del
banco no permite atribuir toda la diferencia a la operación GDI.

### Mezclador y widgets

Con cupo para una toma urgente, el arnés obtuvo 10 fotogramas
iniciales en 10 aperturas (51–54 ms) y confirmó los 10 cierres
por la ruta normal del mezclador en `d0489f5`.
En la primera serie sin separación, las aperturas 5 y 9 agotaron
el límite de cuatro inicios por segundo. La segunda serie deja
300 ms entre aperturas. Evidencia:
`%TEMP%\opencode\v31\mezclador-090340695`.

Con fondo de franjas y un tono propio de 440 Hz, el arnés detectó
la sesión activa del PID de la prueba y le pasó esa única lectura
al mezclador. Las diez aperturas obtuvieron fotograma y cierre
normal en la misma serie; primera captura en 54–87 ms (mediana
56 ms). No se cambiaron niveles ni silencios. Evidencia:
`%TEMP%\opencode\v31\mezclador-114804303` y `tono-114701056`.

La suite intermedia cubrió 440 pruebas en 15 ejecutables, con una
ignorada. Teclado, ratón y WinEvent comprobaron 300 reentradas cada
uno (p95 400 ns en el banco); son llamadas directas de prueba al
procedimiento. Baterías comprobó una transición con datos simulados.
Evidencia: `%TEMP%\opencode\v31\unitarias-arnes-011123061`.

### Regresión del candidato exacto

Formato y Clippy con `-D warnings` aprobados; 437 pruebas normales y
440 con arnés, en 15 ejecutables por variante, más Finder con 20 000
archivos en 13,55 s. Las reentradas directas de los tres hooks
pasaron 300 iteraciones cada una en esta compilación. Los tres
perfiles de CristalPaneles aprobaron, incluido Vivo en el mezclador.

El portable extraído abrió 198 paneles durante 899,021 s, sin eventos
de aplicación. La mediana móvil por bloques de 150 s se estabilizó
tras el primer bloque: 11,50; 12,36; 12,39; 12,39; 12,47 y 12,44
MiB privados. Handles por bloque: 560, 558, 564, 556, 556 y 556.
Ni estas medianas ni la comparación de inicio y fin acreditan una
fuga lineal. Evidencia: `candidato-v31\soak-900-110212311`.

Win marcado: 300 toques, 600 callbacks (p95 0,3007 ms, máximo
0,8359 ms). Espacio: 20 de 20 en Explorer propio. No equivalen
a las teclas físicas. En ModoJuego, el reloj de prueba quedó sin
temporizadores durante la ocultación y recuperó su temporizador
al volver; no sustituye tres ventanas de reposo oculto.

Un arnés de widgets derivado de `d0489f5`, con Estático y un
periférico simulado, completó las seis ventanas alternas de
184,909–185,520 s. `Shell_TrayWnd` mantuvo el HWND durante las
seis. Medianas oculto → visible: 3,90 → 3,93 MiB privados y
0,001053 → 0,060204 % de CPU. No quedaron temporizadores de los
widgets durante ninguno de los tres tramos ocultos; el estado
mostrado al volver fue 68 %, cargando y fresco. Evidencia:
`%TEMP%\opencode\v31\bateria-112331395`. No se extrapola el
resultado al proceso completo ni al hardware real.

## Ronda v30

### Puertas sobre la fuente del candidato

Rust GNU `1.100.0`, fuente archivada `10951c9`, destino compartido
`%TEMP%\opencode\macdock-v30-target`, sin incremental. Formato
`cargo fmt --all -- --check` y Clippy de todos los destinos con
`-D warnings` pasaron en las dos variantes.

| Prueba | Variante y resultado | Evidencia en `%TEMP%\opencode\v30` |
|---|---|---|
| `cargo test --locked --offline --workspace --lib --bins --no-run --message-format=json` seguido de los ejecutables escaneados uno por uno | Normal: compilación 29,15 s, 434 aprobadas en 15 ejecutables (15,53 s de pruebas, sin contar escaneos) | `candidato-v30\unitarias-normal-232549477` |
| Mismo comando con `--features macdock-app/test-harness` | Arnés: compilación 25,79 s, 434 aprobadas en 15 ejecutables (14,04 s de pruebas, sin contar escaneos) | `candidato-v30\unitarias-arnes-232737384` |
| `--ignored --exact finder_window::tests::search_streams_twenty_thousand_entries` | Arnés: 1 aprobada, 12,54 s. Se separa de la suite por la creación de 20 000 archivos de prueba. | `finder-20000\resultado.txt` |
| `validar-rust.ps1 -CasoArnes Ciclos -CiclosPorVentana 60 -Reentrada` | Arnés: 60 ciclos por escenario y 300 reentradas de cada una de 15 clases, 0 fallos. El primer lanzamiento con compilación incluida agotó el plazo del conductor; el segundo reutilizó la compilación. | `candidato-v30\CiclosReentrada-*.txt` |
| `validar-rust.ps1 -CasoArnes IslaCiclos`, `CentroEsquinas`, `TaskbarCreated` | Arnés: pasaron 300 ciclos de Isla, 48 esquinas del Centro y la entrega de `TaskbarCreated` al HWND propio con integración desactivada. | `candidato-v30\{IslaCiclos,CentroEsquinas,TaskbarCreated}-*.txt` |
| `validar-rust.ps1 -CasoArnes AuditarLecturas` | Comparación en Windows: plan activo, brillo y porcentaje de batería coincidieron. Volumen, salidas y radios sin contraste independiente. | `..\validar-rust-20261227-234256-980\comparacion-lecturas.txt` |
| `validar-rust.ps1 -CasoArnes LanzadorTiempos -ParejasLanzador 1` | Arnés optimizado: primeros resultados en 804–2374 ms en frío y 41–45 ms en caliente, seis parejas (100/125/150 %, claro/oscuro). | `..\validar-rust-20261227-235217-890` |
| `validar-rust.ps1 -CasoArnes CristalPaneles` | Estático y Esmerilado salieron con 0; Vivo con 1 en dos ejecuciones. Lanzador y Centro aprobaron. El mezclador no cumplió su condición de captura de calentamiento. | `..\validar-rust-20261227-234326-919` y `..\validar-rust-20261228-003711-070` |
| `teclado-v30.ps1 -Caso Espacio` | Arnés de la misma fuente: 20 aperturas (36–72 ms), 20 cierres (35–49 ms), ningún evento de aplicación, área de trabajo igual antes y después. Carpeta propia, selección y foco comprobados. | `toques-arnes-final-235501-996` |
| `validar-toques-final-v30.ps1 -Lote 1…6` | Arnés de la misma fuente: 300 toques (150/150), 0 fallos, 600 callbacks; p95 0,3296 ms, máximo 0,4743 ms. La tanda interrumpida no se contó. | `candidato-v30\teclado\win-matriz.json` |
| `soak-900-v30.ps1` | EXE extraído del ZIP portable: 899,016 s, 198 aperturas de Ajustes, Lanzador y Spotlight; 0 eventos de aplicación y 0 bytes de error en 200 muestras. Cierre normal. | `candidato-v30\soak-900\resultado.json` y `muestras.csv` |
| `lupa-final-v30.ps1 -Escala 100/125/150/200` | Las 36 celdas del comparativo completo pasaron: p95 máximo 10,4865 ms Rápida y 10,3500 ms Automática (límite 16,7 ms). El primer intento a 125 % registró 307 diferencias en reposo en Estático/Rápida; no se reprodujo en la única repetición. No cambió ninguna aserción. | `candidato-v30\lupa-matriz.csv`, `lupa-resumen.json` y `lupa-125*.txt` |

El recuento de reentradas corresponde a las clases de ventana
enumeradas por el arnés. No acredita por sí solo 300 llamadas a
cada procedimiento de hook ni un proveedor UIA real bloqueado.
En entradas numéricas pasaron las pruebas de alias y límites del
INI, JSON finito, volumen no finito antes de escritura y posición
SMTC fuera de rango. Es cobertura unitaria; no abarca valores
anómalos producidos por hardware real.
Las unidades de `tray_controller` recorrieron 300 rondas por
caso: `Timeout`/`Unavailable` y retorno a estado coherente,
peticiones duplicadas y respuestas del monitor anterior. No se
operó una bandeja de otro monitor ni un icono de terceros.
En las unidades de cristal pasaron la distinción de los tres
perfiles en la vista previa de ambos temas, el recorte compartido,
la reutilización de un fondo reducido idéntico, el descarte de una
solicitud abandonada y la banda redondeada. Eso no sustituye una
comparación de DIB de cada perfil con ventanas reales superpuestas.

En el uso mixto, memoria privada 8,93 → 12,14 MiB y handles
382 → 550 entre inicio y fin; GDI 49 → 49, USER 15 → 18.
Después del primer minuto, los handles estuvieron entre 550 y
555 y la memoria privada entre 11,15 y 12,26 MiB. El salto de
arranque no demuestra crecimiento sostenido ni identifica el
tipo de handle. No hubo recurrencia observada de CoreMessaging
en ese portable durante la prueba.

En las nueve celdas de Lupa al 100 %, el p95 máximo fue 6,9631 ms
en Rápida y 6,2672 ms en Automática. Las escalas del arnés no
equivalen a cambios de DPI físicos.

### Vivo con fondo cambiante

Tres ventanas intercaladas por EXE, de al menos 180 s, con fondo
propio de aproximadamente 9 cambios/s y el mismo INI CRISTAL
(`CC59075D…87568`). Los seis registros tienen el mismo HWND al
inicio y al fin de cada ventana. La versión «v30» de esta tabla
corresponde al binario de evaluación de `10951c9`.

| EXE | CPU del proceso | CPU del sistema | Memoria privada | Working Set |
|---|---:|---:|---:|---:|
| v28 publicada | 0,454852 % | 3,210256 % | 11,51 MiB | 52,96 MiB |
| v30 en evaluación | 0,244949 % | 2,730067 % | 11,63 MiB | 52,62 MiB |

La CPU del proceso bajó un 46,15 % (umbral de mejora: 15 %).
El resultado absoluto sigue **NO APROBADO** frente al 0,1 %.
Los porcentajes del proceso están normalizados por el número de
procesadores lógicos; los del sistema proceden de `GetSystemTimes`.
Datos por ventana: `%TEMP%\opencode\v30\ab-Cambiante-CRISTAL.csv`.

Los contadores del release (`Diagnostico=1`) permiten comparar los
tramos posteriores al arranque, de 137–146 s. Las medianas fueron
2,536 → 1,015 capturas/s, 6,185 → 2,925 sondeos/s y
1,712 → 0,905 resultados procesados/s. El tiempo por captura
varió poco: 17,207 → 17,157 ms. No se registraron fallos de
captura. «Procesados» indica resultados del motor, no repintados.
En la tercera ventana v30 hubo **141 capturas en 146 s (0,966/s)**,
por debajo del suelo de 1/s incluso contando todas las superficies.
Esta puerta visual queda **NO APROBADA**, pese a la mejora de CPU.
Evidencia: `%TEMP%\opencode\v30\ab-Cambiante-etapas.csv` y los
`datos\error.log` aislados de cada ventana.

El arnés instrumentado sobre la fuente de v28, antes del cambio
de cadencia, midió 185,53 s de proceso y 168,33 s de traza útil.
En la traza hubo 415 capturas (2,465/s), 515 intentos de composición
y 287 desenfoques. La instrumentación contabilizó por separado 389
operaciones nativas de al menos 10 000 píxeles, un filtro por tamaño
que excluye las sondas pequeñas y no equivale exactamente al contador
del motor.

| Operación | Media de pared |
|---|---:|
| Captura completa según el motor | 17,906 ms |
| Llamada BitBlt, muestra nativa | 16,390 ms |
| `GetDIBits`, muestra nativa | 0,072 ms |
| Recorrido de palabras ARGB, muestra nativa | 0,632 ms |
| Recorte, reducción y composición | 2,657 ms por intento |
| Desenfoque, incluido en composición | 1,295 ms por aplicación |

La captura produjo en media 438 309 B por lectura; la reducción,
8293 B por intento de composición. Son tamaños de los datos, no
contadores de asignación o memoria comprometida. El arnés registró
0,491627 % de CPU del proceso, 3,302949 % del sistema, 12,04 MiB
privados y 63,04 MiB de Working Set. No se extrapola el coste
individual de una operación a CPU del release.
Evidencia: `%TEMP%\opencode\v30\coste.json` y
`ventana-arnes-CRISTAL-20261227-201620-250`.

La reducción en origen con `StretchBlt` cambiaría el filtro bicúbico
y las coordenadas de recorte de capturas agrupadas. No se supone una
mejora a partir del volumen de bytes: domina el tiempo de pared de
`BitBlt`, no `GetDIBits`. Como siguiente ensayo, separar el coste
de espera del de la transferencia y medir la reutilización de
DC y bitmap compatibles conservando la ruta de píxeles. La igualdad
de fotogramas y la tasa de repintados del release v30 no quedaron
acreditadas.

La evaluación conserva `SRCCOPY`, sondeos dispersos de 32×24
y unión de regiones próximas. No se midió una variante con
`CAPTUREBLT`, cambio de interpolador ni DXGI. La referencia
histórica de K0 sobre DXGI no sustituye una comparación en v30.

## Ronda v29

### Coste de Vivo con fondo cambiante

El arnés de diagnóstico derivado de `816cb12` midió 185,52 s con
el mismo INI CRISTAL de v28 y una ventana propia que cambió de
color 9,11 veces/s. Tras el calentamiento registró 417 capturas
(2,44/s), 474 intentos de composición y 248 desenfoques.

| Operación | Tiempo medio de pared | Datos por operación |
|---|---:|---:|
| Captura GDI y lectura de píxeles | 17,72 ms | 407 387 B de píxeles |
| Recorte, reducción y composición, incluida la reutilización | 2,74 ms | 324 593 B recortados y 8808 B reducidos |
| Desenfoque, incluido en composición | 1,33 ms | Solo en 248 intentos |

El ancho y el alto máximos observados por separado fueron 1920 y
780 px. El motor toma las regiones solicitadas y puede agruparlas.
La captura reserva un bitmap compatible y un vector de salida.
El recorte crea otro vector y el desenfoque usa dos buffers a
resolución reducida. La tabla cuenta los píxeles observados; GDI+
puede reservar memoria adicional. La imagen se reduce antes de
desenfocarla y se reutiliza la composición si los píxeles reducidos
coinciden.

En los tramos comparables sin arnés, el tiempo por captura fue
17,25 ms en v26 y 17,27 ms en v28. La cadencia bajó de 3,02 a
2,58 capturas/s; la CPU del proceso pasó de 0,482231 % a 0,447464 %.
El cociente de CPU total por captura/s fue 0,160 y 0,173 puntos
de CPU, respectivamente; este cociente incluye el resto del proceso.
Un fondo animado que cambia píxeles en las regiones capturadas
puede provocar este régimen. La cadencia ya está limitada y la
CPU de Vivo queda **NO APROBADA** frente al 0,1 %.

La traza no aisló un ahorro de captura atribuible a sus
asignaciones ni acreditó una mejora del 25 % que conservara
los píxeles de salida. Se conservó el candidato exacto y no se
hizo un A/B de una variante. El arnés midió 0,501116 % de CPU;
esa cifra no corresponde al release. Evidencia:
`%TEMP%\opencode\v29\coste.json` y `ventana-arnes-CRISTAL-20261227-191831-708`.

### Puertas conservadas y cierre de Espacio

El EXE de `816cb12` conserva el SHA-256 del candidato v28. Las
puertas de esa fuente se cotejaron con la evidencia del portable
extraído y el arnés; no se repitieron las campañas de regresión
ni se reconstruyó el EXE. Entorno: OpenCode, Windows 11 x64,
PowerShell 5.1, Rust GNU `stable-x86_64-pc-windows-gnu`.

- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace
  --all-targets -- -D warnings` y suites normal y con `test-harness`:
  433 pruebas aprobadas por variante, una ignorada en cada una.
- Arnés de escritorio: 60 ciclos por tipo, 300 reentradas por cada
  una de 15 clases, Isla 300, Centro 48 esquinas, halo y hash de
  Estático. Lupa: 36 celdas a 100–200 %, p95 máximo 10,9798 ms
  en Rápida y 10,5650 en Automática. Lanzador caliente: 42–45 ms.
- Win marcado: 300 toques, sin fallos; de 600 callbacks, p95
  0,3099 ms y máximo 0,7084 ms. Portable extraído: 203 aperturas
  en la ventana de 900 s, ningún evento de aplicación y cierre
  normal. COMPLETO fijo intercalado: v26 11,79 MiB / 0,048403 %;
  v28 11,84 MiB / 0,040004 %. Se conserva la medición existente
  de COMPLETO; no se añadió una campaña de BASE al EXE idéntico.
- Espacio: el conductor temporal obtuvo foco al minimizar y
  restaurar un Explorer propio. Confirmó clase `CabinetWClass`,
  HWND nuevo, carpeta, selección exacta, ventana activa y foco
  del hilo (`GetGUIThreadInfo`) antes de enviar teclas marcadas.
  Se observaron 20 aperturas (33–81 ms) y 20 cierres (39–55 ms),
  sin eventos de aplicación y con MacDock vivo. El candidato
  carece del bypass del arnés. Evidencia:
  `%TEMP%\opencode\v29\toques-arnes-final-191237-430`.

## Ronda v28

### Fondo fijo y cambiante con v26

El mismo EXE publicado (`14D7E7FE…B222B10`) había dado medianas
COMPLETO de 0,037895 % el 26/12 (22:51–23:20) y de 0,899596 %
el 27/12 (14:18–14:47). Los INI solo difieren en el BOM;
`MenuBar=1` coincide con el valor que aplica v26 al omitir esa
primera clave. El servicio de fondo (`wallpaperservice64`,
PID 4312) arrancó el 17/12. Los registros históricos controlan
foco, entrada, puntero y SMTC, pero no guardaron píxeles del
fondo, notificaciones ni el estado de animación.

En dos ventanas válidas de 185,5 s se usaron el mismo EXE y el
mismo INI de COMPLETO con diagnóstico. La ventana propia se
mantuvo en su sitio. En el segundo caso solo cambió el relleno,
unas nueve veces por segundo. El puntero, el foco y la entrada
pasaron los controles de reposo.

| Fondo propio | CPU de MacDock / del sistema | Memoria privada / WS | Capturas/s / procesados/s en 60 s estables |
|---|---:|---:|---:|
| Fijo | 0,032635 % / 7,220597 % | 11,82 / 51,24 MiB | 0 / 0 |
| Cambiante | 0,482231 % / 3,378073 % | 12,18 / 53,27 MiB | 3,02 / 1,95 |

Ambos casos tuvieron medianas de 61 GDI, 24 USER y 9 hilos;
432 y 433 handles, respectivamente. Sin muestras de GPU.
El hilo del Dock pasó de 266 a 3703 ms de CPU y el segundo
hilo de 156 a 3406 ms. Los tiempos totales de usuario/kernel
pasaron de 344/141 a 5469/1688 ms. El segundo hilo no devolvió
nombre. El contenido cambiante basta para provocar el régimen
alto sin mover la ventana; queda por identificar qué cambió en
la campaña histórica.
Evidencia: `%TEMP%\opencode\v28\historico.json` y
`ventana-v26-CRISTAL-20261227-{155454-275,155842-955}`.

### Motivo de las recapturas de Vivo

El arnés instrumentó el sondeo periódico y los avisos que
reinician su cadencia, sin añadir un temporizador. En el tramo
posterior a los primeros 30 s:

| Fondo | Sondas iguales / cambiadas / ausentes | Capturas / procesados | Pinturas del Dock | Avisos de foco, pantalla o fondo |
|---|---:|---:|---:|---:|
| Fijo (163,24 s) | 224 / 0 / 0 | 0 / 0 | 0 | 0 |
| Cambiante (162,68 s) | 858 / 684 / 0 | 489 / 335 | 51 | 0 |

El sondeo periódico encuentra píxeles distintos dentro de la
misma región, lo que solicita una captura completa. Varias
solicitudes pueden compartir una captura y el fotograma
reducido todavía puede ser igual. No hizo falta un aviso de
Windows ni mover el fondo de prueba. La reproducción no
identifica la fuente histórica de los píxeles cambiantes.
Evidencia: `%TEMP%\opencode\v28\ventana-arnes-CRISTAL-20261227-{160601-021,160945-488}`,
`datos\cristal-traza.csv` y `resumen-cristal.json`.

### Cadencia de cristal Vivo ante cambios sostenidos

Tras cuatro sondeos que detectan cambios persistentes, Vivo espera
al menos 1 s antes de volver a sondear esa superficie. Cuatro
sondeos iguales consecutivos devuelven la cadencia normal; un
aviso de fondo, foco o pantalla reinicia la racha. El límite
global de captura completa sigue en cuatro por segundo: varias
superficies pueden intercalar sus sondeos. Vivo conserva el
contenido real y su tratamiento de imagen; durante la racha
actualiza con menor frecuencia.

| Fondo del arnés | CPU antes → después | Capturas/s antes → después | Procesados/s antes → después |
|---|---:|---:|---:|
| Fijo | 0,042109 → 0,030538 % | 0 → 0 | 0 → 0 |
| Cambiante | 0,663127 → 0,508415 % | 3,006 → 2,602 | 2,059 → 1,710 |

El cambio redujo un 23 % de CPU en este contraste de arneses.
El fondo cambiante sigue por encima de 0,1 %; el resultado de
release se mide por separado. Pasaron 242 pruebas de aplicación
(una ignorada), incluidas reutilización con sonda idéntica y
cadencia bajo cambios persistentes. Evidencia:
`%TEMP%\opencode\v28\cristal-tests-app-161708153` y
`ventana-arnes-CRISTAL-20261227-{161810-077,162202-355}`.

### Reposo del release con fondo propio

Tres ventanas intercaladas por EXE, de al menos 185,5 s y con el
mismo INI COMPLETO, sin diagnóstico. Fondo fijo: v26 registró
**11,25 MiB / 0,037902 %** y v28 **11,31 MiB / 0,035792 %**.
Ambos aprueban 13,5 MiB y 0,1 %; la diferencia queda dentro
del ruido. Medianas por ventana de v28: WS 51,30–51,41 MiB,
432–434 handles, 61 GDI, 24 USER y 9 hilos. GPU sin muestra.

Con fondo cambiante y diagnóstico, v28 registró **11,37 MiB /
0,447464 %**, frente a **12,18 MiB / 0,482231 %** de v26 en la
prueba inicial. El ritmo de captura bajó de 3,02 a 2,58 por
segundo en los tramos de un minuto usados para el contraste.
El tramo cambiante queda **NO APROBADO** frente al 0,1 %;
el hilo del Dock consumió 3375 ms y el segundo 3234 ms de CPU
en 185,5 s (este último sin nombre). Las recapturas siguen siendo
necesarias para reflejar el fondo y la cadencia limita su frecuencia.

El EXE sin arnés de `e8a9e81` tiene SHA-256
`887E54E05A8AF751F01ED6FCE15C8008A48A9B353ADE1EC78DC2242AC4075E54`.
Evidencia: `%TEMP%\opencode\v28\comparativo-a4\presupuesto-fijo.json`
y `ventana-v28-CRISTAL-20261227-165213-514`.

### Puertas del candidato exacto v28

El portable extraído de `816cb12` se comparó con v26 en tres pares
intercalados de reposo, con fondo propio fijo y el mismo INI COMPLETO
(`1D3773F62E4AB78D39CC7B218CE4F906872CC075FDEF4E38DBC01782AF307704`).
Las seis ventanas válidas duraron 185,49–185,66 s.

| EXE | Private, mediana (rango) | CPU del proceso, mediana (rango) |
|---|---:|---:|
| v26 | 11,79 MiB (11,77–11,85) | 0,048403 % (0,042085–0,051596 %) |
| v28 | 11,84 MiB (11,18–11,85) | 0,040004 % (0,033663–0,042093 %) |

Ambos pasan 13,5 MiB y 0,1 %. La CPU del sistema fue 2,35–2,62 %
considerando las seis ventanas. En v28, las medianas de cada
ventana fueron 51,21–51,34 MiB de Working Set, 432–434 handles,
61 GDI, 24 USER y nueve hilos. GPU sin muestra. El diagnóstico
cambiante anterior permanece **NO APROBADO**: 0,447464 % en el
EXE de A4.

El uso mixto del portable tuvo un objetivo de 900 s; el cronómetro
registró 900,020 s al despertar al final. Hubo 203 aperturas de
Ajustes, Lanzador y Spotlight, 205 muestras y ningún evento de
aplicación. El proceso cerró normalmente y el INI aislado conservó
su hash. Private pasó de 8,88 a 11,96 MiB; la recta de toda la
ventana equivale a +1,03 MiB y +24,69 handles por 900 s. Los handles
se estabilizaron tras el calentamiento: 550–556 en el segundo
tercio y 550–552 en el último. GDI terminó en 49 (igual al arranque)
y USER en 18 (desde 16). No se observó crecimiento sostenido de
handles en ese intervalo.

Pasaron 60 ciclos por tipo, 300 reentradas en cada una de 15 clases,
300 ciclos de Isla, 48 casos de esquinas del Centro y las pruebas de
halo y hash de Estático. Lupa completó 36 celdas con DPI simulado
de 100–200 %; el peor p95 fue 10,9798 ms en Rápida, 10,5650 ms
en Automática y 15,3086 ms en Exacta. El Lanzador dio 42–45 ms en
caliente en seis pares, con 18/18 iconos en el primer fotograma.
Los 300 toques Win marcados del arnés de la misma fuente Rust
pasaron (p95 del callback 0,3099 ms, máximo 0,7084 ms). Espacio
se detuvo antes de enviar entrada por falta de foco de Explorer.

Evidencia: `%TEMP%\opencode\v28\entrega-v28\`, en
`reposo-ventanas.json`, `reposo-fijo.json`, `soak-900\resultado.json`,
`puertas-escritorio.csv`, `lupa-matriz.csv`, `lanzador-resumen.csv`
y `teclado\win-matriz.json`.

## Ronda v27

### Puerta del candidato retenido

Fuente `ab6711a`. Pasaron formato y Clippy con y sin arnés;
427 pruebas aprobadas y una ignorada por variante. El portable
extraído completó 1838,55 s y 424 aperturas de Ajustes, Lanzador y
Spotlight, sin eventos de aplicación y con cierre normal.

| Perfil | v26: memoria privada / CPU | v27: memoria privada / CPU |
|---|---:|---:|
| BASE | 7,75 MiB / 0 % | 7,69 MiB / 0 % |
| COMPLETO | 12,81 MiB / 0,899596 % | 12,45 MiB / 0,874910 % |

Tres ventanas de al menos 185 s por celda, con perfiles idénticos
sin BOM, sin descartes y 132 consultas SMTC sin sesiones. Las tres
ventanas COMPLETO de v27 quedaron en 0,870134–0,887899 %. La
reducción frente a v26 fue del 2,7 %, frente al límite absoluto de
0,1 %. El hilo del Dock acumuló 8,25–9,25 s y un segundo hilo
sin nombre 4,14–4,50 s por ventana COMPLETO.

| Diagnóstico de v27 (una ventana por caso) | Memoria privada | CPU |
|---|---:|---:|
| Estático | 10,89 MiB | 0,021031 % |
| Esmerilado | 11,42 MiB | 0,021036 % |
| Vivo instrumentado | 12,56 MiB | 0,864862 % |
| Vivo sin widgets | 10,68 MiB | 0,708072 % |

Vivo instrumentado registró 1372 sondeos y 630 capturas completas:
11,551 s acumulados de captura y 1193 procesados. Esto localiza el
coste en la captura y el procesado del cristal Vivo. Sigue sin
identificarse qué cambia en el fondo para invalidar los sondeos;
la presencia del servicio de fondo no acredita que lo anime.
Estático y Esmerilado son diagnósticos, no pruebas de COMPLETO.

En el arnés de la misma fuente pasaron 60 ciclos por tipo, 300
reentradas por cada una de 15 clases, 300 ciclos de Isla, 48 casos
de esquinas del Centro, el hash de cristal Estático y las 36 celdas
de Lupa con DPI simulado de 100–200 %. El p95 máximo de Lupa fue
15,5542 ms en Exacta y 11,6092 ms entre Automática y Rápida.
Los 300 toques Win marcados pasaron; p95 de sondeo
121 ms al abrir y 123 ms al cerrar.

Lanzador: seis pares frío/caliente a 100/125/150 % y dos temas.
En frío, el esqueleto apareció en 13–16 ms y todos los iconos
en 1152–1293 ms. En caliente, el primer fotograma mostró
97 nombres y 18/18 iconos en los seis casos; máximo 54 ms.
El primer lote agotó el plazo mientras Cargo compilaba y no se
usó para medir. Evidencia: `validar-rust-20261227-154400-979`.

El arnés final no confirmó foco y selección en el HWND nuevo de
Explorer en dos intentos y se detuvo sin enviar Espacio. El pase
B7 anterior sí pasó. En la fuente exacta del candidato, esta puerta
queda sin verificar; Win y Espacio físicos siguen pendientes.

En dos tandas de `CristalPaneles`, el selector de volumen no
registró capturas Vivo durante la muestra. El origen de esa
observación del arnés sigue abierto; no se atribuye al problema de
CPU en reposo. Evidencia en `%TEMP%\opencode\validar-rust-20261227-101225-477`
y `validar-rust-20261227-132619-352`.

Evidencia de release, unitarias y escritorio en
`%TEMP%\opencode\v27\entrega-v27`; reposo en `intercalado-final`
y diagnósticos en los directorios `ventana-v27-*` de la misma ronda.

La promoción de v26 reutilizó el candidato verificado de `1ad7c4f`.
Se volvieron a cotejar PE, recursos, cadenas, hashes de ZIP y LEEME,
y se escanearon las cuatro rutas exactas. El portable extraído abrió
Dock, Ajustes y Lanzador; cerró los paneles y salió con código 0.
La puerta absoluta de reposo COMPLETO sigue **NO APROBADA**.

### Comparación histórica ampliada del reposo

Las 24 ventanas conservadas, que comparan v21/v23 en la ronda v23 y
v23/v25 en la ronda v26, usaron el mismo INI por perfil. No cambió
ninguna clave:

| Perfil | SHA-256 del INI |
|---|---|
| BASE | `B0A4EFF07CD94FD567F201406B1A87FA2174A3B17F3C0BFC1CF4B5021BA695F8` |
| COMPLETO | `99FBB25C9295B7811EAECF1020E43431AB2EDAB4145A249D2A8BA1AFAE43F362` |

Los dos medidores importan las mismas definiciones de
`perfiles-reposo-v20.ps1` y llaman a `tools/medir.ps1` con siete muestras
e intervalos de 26 s. La ronda v26 cambia las rutas y versiones,
registra la identidad del proceso y añade guardas de Defender y de
ventanas de seguridad a los controles de sesión y reposo.
`tools/medir.ps1` y `tools/validar-rust.ps1` no tienen diferencias entre
`e8b53c0` y `9928007`.

Con el mismo EXE v23 y el mismo INI COMPLETO, la mediana pasó de
0,037408 % a 0,723539 %. El hilo de mayor consumo pasó de
266–344 ms a 7016–8906 ms de CPU por ventana. La evidencia histórica
no identifica qué hacía ese hilo. En v27 se observó
`wallpaperservice64.exe`, iniciado antes de ambas rondas; la presencia
del proceso no demuestra que el fondo estuviera animado durante las
mediciones. El plan activo observado en v27 fue «Ceito Notebook Gamer»;
no consta el plan activo en las ventanas anteriores. Los seis
ensayos históricos con el EXE v23 registraron 1920 × 1080, el
puntero en `(960, 454)` y ocho zonas excluidas. Evidencia:
`%TEMP%\opencode\v23\comparacion-v23.json`,
`%TEMP%\opencode\v26\comparacion-v26.json` y `hilos.csv` en cada ventana.

### Primera comparación diagnóstica en v27

Se mantuvieron el EXE publicado de v26 y los datos aislados. En
ESTÁTICO solo cambió el modo de cristal de seis superficies y tres
widgets. Hubo una ventana válida por perfil, sin reproducción SMTC:

| Perfil | Ventana | CPU de toda la ventana | Private (mediana) |
|---|---:|---:|---:|
| COMPLETO, Vivo | 186,02 s | 0,041999 % | 11,82 MiB |
| COMPLETO, Estático | 185,48 s | 0,023166 % | 10,85 MiB |

El pico de la ronda v26 no se reprodujo en este par. La diferencia
acota el coste del modo Vivo en estas dos ventanas; no identifica
la causa del pico anterior ni cierra la puerta intercalada.
Registros en `%TEMP%\opencode\v27`: `cpu-COMPLETO.txt`,
`cpu-ESTATICO.txt` y los directorios de las respectivas ventanas.

Una tercera ventana (185,55 s) conservó Vivo y activó
`Diagnostico=1`. MacDock registró 0,035790 % de CPU y 11,26 MiB
de memoria privada; la CPU total del sistema fue 3,655366 % en
esa ventana. MacDock acumula 281,25 ms en modo usuario y 250 ms en
modo kernel. No hubo muestra de memoria GPU y Windows no devolvió
nombres para los hilos muestreados.

Entre las dos muestras estables separadas por 120 s hubo
168 comprobaciones de cristal (1,4 por segundo), 0 capturas completas
y 0 fotogramas procesados adicionales. Las cinco capturas completas
ocurrieron antes de ese tramo. La actividad medida no reproduce
la CPU alta de la ronda v26. Evidencia: `ventana-v25-CRISTAL-20261226-223630-434`,
`resultado.json`, `hilos.csv` y `datos/error.log`. Se inició una
comparación intercalada de tres ventanas por versión y perfil,
sin `Diagnostico`, con el publicado v26 y el respaldo v23.

### Confirmación intercalada de reposo

Doce ventanas válidas de 185,52–185,62 s, sin descartes ni sesiones
en 132 consultas SMTC. Los INI de BASE y COMPLETO conservan los
SHA-256 históricos. Medianas por celda:

| Perfil | v23 Private / CPU | v26 Private / CPU |
|---|---:|---:|
| BASE | 8,00 MiB / 0,002105 % | 8,04 MiB / 0,001053 % |
| COMPLETO | 11,31 MiB / 0,045270 % | 11,24 MiB / 0,037895 % |

**APROBADA** la puerta en la repetición: las tres ventanas COMPLETO
de v26 quedaron en 0,030530–0,047365 % de CPU y 11,05–11,83 MiB
de memoria privada. No se cambió el producto ni el límite de 0,1 %.
La causa de la medición alta anterior sigue sin identificar. La
mediana de CPU total del sistema en las ventanas COMPLETO fue
2,2852 % con v23 y 1,8691 % con v26. No hubo muestras de GPU.
Evidencia: `%TEMP%\opencode\v27\intercalado\REPOSO-v27.md`,
`comparacion-v27.json` y `presupuestos-v27.json`.

Revisión posterior (B3): los INI tenían BOM UTF-8 delante de
`MenuBar`. El parser de v23 y v26 omitía esa primera clave y usaba
el valor por defecto (`1`). La configuración efectiva de COMPLETO
coincidió con la prevista; BASE mantuvo la barra habilitada en ambas
versiones. Las cifras de BASE corresponden a ese perfil efectivo.

### Seguimiento de CoreMessaging

El registro de Aplicación todavía muestra el evento 1000 `28246`
del 20/12/2026 y sus dos informes WER `28247` y `28248`.
La consulta hasta esta ronda no encontró otro `CoreMessaging.dll`
con `0xE0464645` asociado a MacDock. Los 50 arranques y cierres
aislados de B4 tampoco lo reprodujeron. `0xC0000409` en
`windows.storage.dll` pertenece al selector del arnés de B1.
El origen de `0xE0464645` sigue abierto; no se modificó la
activación de Ajustes. Evidencia:
`%TEMP%\opencode\v27\coremessaging-eventos.json`.

### Vida útil de imágenes GDI+

Los bitmaps de bytes conservan su `IStream` hasta que se destruye
la imagen. La llamada a GDI+ recibe el puntero a `IStream` y
`SHCreateMemStream` copia los bytes sin un `HGLOBAL` manual.
El cambio cubre carátulas de Isla, Centro y Reproductor, y el
decodificador de imágenes de Quick Look. Pasaron 50 pruebas
nativas y 241 de aplicación (una ignorada). La prueba nueva
leyó el píxel de un BMP después de liberar el búfer de entrada
y rechazó un BMP truncado. También pasó el ensayo WASAPI/SMTC
con sesión propia. Evidencia: `ffi-tests-native-100705394` y
`ffi-tests-app-100754104` en `%TEMP%\opencode\v27`.

### Bandeja en Windows 11

La selección por monitor y las respuestas de generaciones anteriores
pasaron pruebas de 300 rondas con dobles. El controlador pasó también
300 rondas de caducidad, proveedor ausente y recuperación. Suites
de los crates afectados: 48 unitarias nativas y 235 de aplicación.

Con el mismo arnés de depuración se completaron 10 rondas desde el
Dock y 10 desde la barra superior, con clic sobre la superficie
propia para abrir o cerrar y clic exterior en otra ventana propia.
Se observaron 40/40 transiciones en cada origen; el Dock respondió
en todas. Máximos desde el clic al sondeo: 316 ms (Dock) y 334 ms
(barra). No se registraron eventos 1000/1001/1002, restos del
desbordamiento al finalizar ni cambios en el área de trabajo.

Registros en `%TEMP%\opencode\v27`: `resumen-bandeja.json`,
`toques-arnes-final-233519-133`, `toques-arnes-final-233620-615`.
NO VERIFICADOS: monitor secundario físico, reinicio real de Explorer,
proveedor UIA colgado, tooltip y menú contextual de un icono.

### Finder

La comparación anterior de rutas de Galería confundía `Foto.png`
con `foto.png` en el doble de un directorio sensible a mayúsculas.
La regresión falló antes y pasó después de exigir coincidencia exacta.
Cambiar de selección, vista o búsqueda invalida la miniatura; un
resultado cancelado no reemplaza la vista actual. Evidencia:
`%TEMP%\opencode\v27\galeria-antes.txt` y `galeria-despues.txt`.
El doble no certifica un directorio NTFS real sensible a mayúsculas.

En el primer pase de rueda, el conductor dejó `FinderDefaultView`
por defecto (Iconos). El arnés requiere Lista y salió con código 1.
Con `FinderDefaultView=1` y el mismo EXE pasó sobre 2048 archivos:
rueda 3 filas, teclado 0→10 y arrastre vertical 2027/2027.
También pasaron copia, movimiento, renombrado y Papelera con archivos
propios. El arnés de Papelera usa `FOFX_RECYCLEONDELETE`.

El arnés final repitió los tres casos con el mismo binario: 72
renderizados, sin eventos 1000/1001/1002, y un desplazamiento
horizontal de 75→0 px en una Lista estrecha. La cabecera y la zona
clicable comparten los anchos mínimos y el desplazamiento. Las
pruebas de geometría usan escalas simuladas del 100, 125, 150 y
200 %. Las suites normales dieron 236 pruebas de aplicación y
5 de renderizado aprobadas.

En Windows 11, el conductor abrió Finder por arrastre de una
carpeta propia de 2000 archivos y envió los cuatro cambios de vista.
Abrió y cerró Quick Look; cuatro casos de renombrado conservaron
los SHA-256 y el destino de colisión. Creó una carpeta. No hubo
eventos de aplicación ni cambios en el área de trabajo. Evidencia:
`finder-arnes-083104879` y `toques-arnes-final-083144-855` en
`%TEMP%\opencode\v27`.

La prueba explícita del trabajador recorrió 20 000 archivos en
la carpeta propia y una subcarpeta, en lotes de hasta 64 filas:
primer lote a 1 ms y 81 ms hasta el resultado completo. Esto mide
el trabajador de búsqueda en archivos locales, no la latencia de
interacción con la ventana. Evidencia: `finder-busqueda-082944648`.

## Ronda v26: puertas del candidato v25

- `cargo fmt --all -- --check` y Clippy de workspace con `-D warnings`,
  con y sin arnés, aprobados sobre la exportación de `1ad7c4f`.
- Unitarias: 414 aprobadas y 0 fallidas en cada configuración; se
  escanearon los 15 EXE de cada suite. Pasaron el hash de Static, la
  prueba de alfa premultiplicada, las 300 reentradas por callback
  de teclado, ratón y WinEvent y las 300 rondas con doble de bandeja.
  Registros: `unitarias-normal-203314358` y `unitarias-arnes-203430427`
  en `%TEMP%\opencode\v26`.
- Lupa, 150 y 200 % simulados: 18 celdas. Máximos p95: Automática
  11,5061 ms y Rápida 14,2129 ms, dentro de 16,7 ms; Exacta
  16,0008 ms, informativo. La primera llamada terminó por plazo
  durante el escaneo tras compilar; el pase posterior usó el mismo
  arnés ya compilado y completó las 18 celdas.
- Evidencia de lupa: `%TEMP%\opencode\v26\lupa-150-200.csv` y
  `%TEMP%\opencode\validar-rust-20261226-201316-350`.
- Lupa, 100 y 125 % simulados: 18 celdas. Máximos p95: Automática
  8,5129 ms, Rápida 7,7542 ms y Exacta 8,4883 ms. En total pasaron
  las 36 celdas de 100 a 200 %. Evidencia: `v26\lupa-100-125.csv`.
- Ciclos: 60 por tipo de ventana y 300 rondas de reentrada por cada
  una de las 15 clases de ventana del arnés. Código 0; `fallos=0`
  en `%TEMP%\opencode\v26\arnes-Ciclos-201645-815\stability.txt`.
  Los tres callbacks y la bandeja se validan aparte en unitarias.
- Isla: la ruta de 300 ciclos terminó con código 0 en 221,27 s.
  En esa ruta el código 0 requiere completar el bucle, sin fallar
  ningún fundido. La salida redirigida solo conservó `25/300`;
  el resultado y el SHA-256 están en
  `%TEMP%\opencode\v26\arnes-Isla-202842-727\resultado.json`.
- `CentroEsquinas`: código 0 en 3,76 s, con evidencia en
  `%TEMP%\opencode\v26\arnes-Centro-203534-898`.

Máximo p95 de lupa entre Estático, Esmerilado y Vivo (ms):

| Escala simulada | Automática | Rápida | Exacta (informativo) |
|---|---:|---:|---:|
| 100 % | 6,4675 | 7,3968 | 6,3250 |
| 125 % | 8,5129 | 7,7542 | 8,4883 |
| 150 % | 9,0425 | 9,6389 | 10,4137 |
| 200 % | 11,5061 | 14,2129 | 16,0008 |

Win marcado: 300/300 toques en seis lotes de 50, 150 por cada tecla.
Hubo una transición del Lanzador por toque, sin Inicio observado ni
cierre. El primer toque del lote 4 cerró Ajustes y abrió el Lanzador.
Tiempo al sondeo de apertura/cierre: p95 de 125/123 ms y máximos de
129/141 ms; incluye el tiempo de pulsación y no mide el callback.
Evidencia: `%TEMP%\opencode\v26\toques-lote-1.csv` a `toques-lote-6.csv`.

El portable extraído completó 1838,24 s de uso: 144 aperturas
de Ajustes, 144 de Lanzador y 136 de Spotlight. Salió normalmente,
sin `error.log` ni eventos 1000/1001 del ejecutable de prueba.

**Reposo intercalado: falla la puerta de CPU de COMPLETO.** Tres
ventanas válidas de 185,62–185,97 s por celda; 0 descartes. Las 132
consultas SMTC encontraron 0 sesiones. Cada perfil conservó el mismo
SHA-256 de configuración en sus seis ventanas.

| Perfil | v23 Private / CPU | v25 Private / CPU |
|---|---:|---:|
| BASE | 8,01 MiB / 0,003155 % | 8,04 MiB / 0,002103 % |
| COMPLETO | 12,53 MiB / 0,723539 % | 12,66 MiB / 0,672074 % |

Las tres ventanas COMPLETO de v25 superaron 0,1 % (0,670036–0,710231 %).
v23 también lo superó en las tres ventanas del mismo ensayo. El
resultado no muestra un aumento frente a v23; la causa del consumo
en COMPLETO no se identificó. Evidencia: `%TEMP%\opencode\v26\soak`,
`comparacion-v26.json`, `presupuestos-v26.json` y `REPOSO-v26.md`.

## Ronda v25: comprobaciones parciales

- Formato y Clippy `--workspace --all-targets -D warnings`: aprobados
  con y sin `test-harness`.
- Pruebas unitarias de biblioteca: 180 aprobadas y 0 fallidas.
  La aplicación con arnés añadió 234 aprobadas y 0 fallidas.
  Se escanearon los 15 ejecutables por su ruta exacta.
- `git archive e8b53c0` y `build-rust.ps1 -SoloCompilar` reprodujeron
  el EXE v23 byte por byte: SHA-256
  `3D7A5C4CC3965D39B6B26B74F5F2D7530506E9325847D7C6C851315F89781381`.
  PE x64 GUI, recursos y versión `3.7.0.0`; sin las cuatro marcas de
  arnés comprobadas en ASCII y UTF-16LE.
- La comprobación previa de los LEEME bilingües usó ambos ZIP con el
  EXE v23. Se cotejaron los tres EXE internos y ambos LEEME por SHA-256.
- La corrección de `Magnification=NaN` se compiló desde el árbol
  exportado con los cambios de código, sin funciones de pruebas ni
  herramientas elevadas. El EXE es `14D7E7FE…22B10`, PE x64 GUI con
  manifiesto `asInvoker` y `PerMonitorV2`, versión `3.7.0.0` y sin las
  cuatro marcas de arnés comprobadas.
- Con el release candidato, un INI con `Magnification=1.8` y otro
  que añade `Magnification=NaN` produjeron el mismo rectángulo lógico
  `(247,710)–(1289,864)`. En v23, el INI que añade `NaN` daba
  `(0,719)–(1536,864)`. Evidencia: `humo-magnification-antes.csv`
  y `humo-magnification-despues.csv`.
- Los dos ZIP de `%TEMP%\opencode\v25\candidato-v25` incluyen los LEEME
  revisados. Sus tres EXE internos coinciden por SHA-256 con el suelto.
  Las cuatro rutas exactas pasaron el escaneo de Defender.
- El EXE extraído del portable arrancó con datos aislados, abrió y cerró
  Ajustes y Lanzador y terminó con código 0. Evidencia:
  `humo-portable.json`. Sigue pendiente la prueba de 30 minutos.
- La [matriz v25](RUST-ESCENARIOS-V25.md) y el
  [barrido](RUST-BARRIDO-V22.md#ronda-v25) distinguen las pruebas
  realizadas de las puertas pendientes. La entrega publicada sigue
  siendo v23.

## Ronda v24

Publicación de v23: coincidieron EXE y ZIP con los hashes documentados;
los tres EXE extraídos coincidieron con el suelto. Se comprobó PE x64
GUI, manifiesto, versión, icono y ausencia de marcas de arnés en
ASCII y UTF-16LE. Cuatro rutas escaneadas, cero IDs nuevos. El EXE
portable arrancó, abrió y cerró Ajustes y Lanzador y salió con código
0 sin dejar proceso. Evidencia: `%TEMP%\opencode\v24\humo-portable.json`,
`candidato-v23-verificado.json` y `publicacion.csv`. No se ejecutaron
los EXE de mantenimiento.

Los puntos de control de escritorio conservan resultados por
subprueba, incluido el watchdog. Véase
[RUST-BARRIDO-V22](RUST-BARRIDO-V22.md#ronda-v24). Esta ronda no
modificó el código de producto; no generó ni publicó un EXE v24.

## Ronda v23

| Prueba | Resultado |
|---|---|
| Hook de teclado instalado | Dos cierres ANTES; 300 toques breves DESPUÉS y otros 300 con el árbol final, sin cierre y con un cambio del Lanzador por toque en ambos lotes. [Forense](RUST-FORENSE-V22.md#ronda-v23-hook-instalado-en-windows-11). |
| Menú contextual del Dock | Falló el clic exterior corto de 65 ms; 10/10 cierres con la corrección. Confirmados con el mismo SHA-256 del release limpio. |
| fmt y Clippy | Aprobados, Clippy `-D warnings` con y sin arnés. |
| Unitarias sin arnés | 413/413 aprobadas; `v23\unitarias-normal-150622666`. |
| Unitarias con arnés | 413/413 aprobadas; `v23\unitarias-arnes-151054682`. |
| Reentrada dirigida | 300 rondas por callback (teclado, ratón y WinEvent) y 300 de bandeja en unitarias; hash Static del Dock aprobado. La medición de callbacks usa dobles. |
| Ciclos y ventanas | Aprobados 60 ciclos por tipo y 300 reentradas en cada una de 15 clases. `v23\arnes-v23-CiclosReentrada.txt` y `validar-rust-20261226-151920-753\MACDOCK_TEST_REENTRY_ALL-MACDOCK_TEST_STABILITY_CYCLES\stability.txt`. |
| Isla y Centro | Aprobadas la ruta de 300 ciclos de Isla y `CentroEsquinas`, con registros `v23\arnes-v23-IslaCiclos.txt` y `v23\arnes-v23-CentroEsquinas.txt`. |
| Lupa | 36/36 celdas, escalas simuladas de 100 a 200 %. p95 máximos Rápida 10,0115 ms, Automática 10,4489 ms y Exacta 17,2554 ms (informativo). `v23\lupa-v23.csv`. |
| Lanzador caliente | 12/12 primeros fotogramas completos; máximo 59 ms para nombres y para iconos. `v23\lanzador-v23.csv`. |
| Reposo | 12 ventanas válidas y 0 descartes; SMTC sin sesiones. BASE v21→v23: 9,88→9,78 MiB / 0,002137→0,002139 %. COMPLETO: 13,08→13,30 MiB / 0,042746→0,037408 %. [Desglose](RUST-MEMORIA.md#ronda-v23-reposo-intercalado). |
| Portable extraído | 1 828,11 s ejercitados en el PID 1656, cierre normal, sin `error.log` ni eventos 1000/1001 del EXE de la prueba. 144 aperturas de Ajustes, 144 de Lanzador y 136 de Spotlight. Private de 11 640 832 a 18 575 360 B (máx. 18 739 200 B); 561–565 handles en las últimas 75 muestras. `v23\soak\muestras.csv`, `instancia.json` y `eventos.json`. |
| Paquete | EXE y ZIP verificados, escaneados y sin cadenas de arnés. [Distribución](RUST-RELEASE.md#v23-candidato-de-escritorio-retenido). |
| Escritorio | Las aperturas de Lanzador, Spotlight y Ajustes se comprobaron; su recorrido completo sigue pendiente. [Barrido](RUST-BARRIDO-V22.md#continuación-v23). |

## Ronda v22

Base `c608f19`: 39 archivos C#, diez archivos publicados y 14 IDs
admitidos. El [forense](RUST-FORENSE-V22.md) ubica el cierre asociado
al reporte Win en el préstamo del callback de teclado. No hay
reproducción física observada en el release, antes ni después.

| Prueba | Resultado |
|---|---|
| Tres callbacks | 300 reentradas por callback, con llamadas síncronas simuladas y máscara falsa. p95 de teclado/ratón/WinEvent: 300/200/100 ns; máximos en la primera pasada: 71 700/1 100/500 ns. No mide `SendInput` real ni la cadena del SO. |
| Decisión Win | 18 casos de estado y atajo pasan; no son 18 maniobras de escritorio. |
| Conmutación Win | El primer release v22 mantuvo el Lanzador visible tras un segundo `MacDockWinTap`. En el final, cuatro mensajes al HWND propio abrieron/cerraron dos veces, con el PID vivo: 26,06 / 25,79 / 35,32 / 47,32 ms. El arnés comprueba la paridad. |
| Bandeja | 300 vueltas con vencimiento, ventana visible/ausente, generación obsoleta e invalidación; UIA colgada real queda sin verificar. |
| Bandeja Dock y TaskbarCreated | El arnés abrió y cerró el desbordamiento real en frío y caliente (162/115 ms; cierre 31/27 ms). Pasó `TaskbarCreated` aislado. |
| Bandeja MenuBar | Arnés temporal: mismo control, desbordamiento real; 180/119 ms de apertura y 31/30 ms de cierre. Clic físico, clic fuera y diez ciclos pendientes. |
| Finder | Se verifica la clasificación de éxito, cancelación e incompleto/error. No hay fixture interactivo de fallo UNC/USB. |
| Finder y WinTap en arnés | Copia, movimiento, renombrado y Papelera en fixtures aprobados. `WinTap` recibe el mensaje, respeta pantalla completa y opción apagada; no mide un toque físico. |
| Mantenimiento | Dos planes reales en seco y dos casos de Backend aislado pasan. No se ejecuta mantenimiento real. |
| fmt y Clippy | Pasan, Clippy con y sin arnés. |
| Unitarias sin arnés | Primer intento: 233 aprobadas y una falla del binario app, `shell_type_icon` devolvió `None` en `images.rs:213`. Único reintento del lote: 413 aprobadas, 0 fallidas. No se atribuye el origen de ese resultado al cambio de Finder. |
| Unitarias con arnés | 413 aprobadas, 0 fallidas. Después de corregir la conmutación: 413/413 de nuevo en cada configuración; `v22\unitarias-final-*.txt`. |
| Ventanas y reentradas | 60 ciclos por tipo, cero fallos; Centro: 120 verificaciones entre ambos estilos. 300 reentradas en cada una de 15 clases. Repetido tras la conmutación, `v22\arnes-final-CiclosReentrada.txt`. Los callbacks y el controlador de bandeja tienen además sus pruebas propias. |
| Isla, halo y Static | `IslaCiclos` del árbol final salió con 0 para la ruta de 300 ciclos de tres transiciones. `halo` y hash Static aprobados por las unitarias; no hubo inspección visual del escritorio. |
| Lupa, primer candidato | 36/36 celdas con escala simulada 100–200 %. Máximos p95 Rápida 10,2032 ms, Automática 10,0696 ms y Exacta 18,4808 ms (informativo). El primer bloque agotó el plazo tras dejar 18 celdas completas; se completaron 150/200 en otro bloque. `v22\lupa-v22-previa.csv`. |
| Lupa, árbol final | Las 36 celdas completadas en dos bloques. Máximos p95 Rápida 10,1202 ms y Automática 9,7522 ms (límite 16,7 ms); Exacta 16,5262 ms (informativo). `v22\lupa-v22-final.csv`. |
| Lanzador, árbol final | 12/12 reaperturas calientes con nombres e iconos en el primer fotograma, dos parejas por tema y escala simulada 100/125/150 %. Máximo 53 ms. `v22\lanzador-v22-final.csv`. |
| Otros arneses del árbol final | Pasan `CentroEsquinas`, `ReversionPaneles`, `Ticks` y `ModoJuego` (arnés, no juego real). |
| Reposo final | 12 válidas, dos descartadas por foco, SMTC sin sesiones. BASE v21→v22: 9,61→9,66 MiB / 0,001069→0,003209 %. COMPLETO: 12,93→13,02 MiB / 0,039560→0,037426 %. Véase [RUST-MEMORIA](RUST-MEMORIA.md). |
| Paquete candidato | EXE y ZIP cotejados por SHA-256, escaneo de rutas exactas, PE/versión/manifiesto y ausencia de marcas de arnés. Véase RUST-RELEASE. |
| Estabilidad del portable final | PID 13068 sin reinicios, 1 831,17 s ejercitados en ocho segmentos. 144 aperturas de Ajustes, 144 del Lanzador, 136 de Spotlight; cierre normal. Private 11 546 624 → 18 427 904 B, máximo 18 448 384 B; handles 406 → 594, máximo 617. Últimas 25 muestras por ventana: 594–596 handles. No es una medida de reposo. Evidencia: `v22\soak\muestras.csv` e `instancia.json`. |
| Barrido físico | [Matriz v22](RUST-BARRIDO-V22.md). Inicio del release base y cierre de su HWND confirmados; sin pulsaciones físicas ni cambios del sistema. |

Las verificaciones no realizadas permanecen pendientes. Evidencia
bajo `%TEMP%\opencode\v22`: `unitaria-*.txt`, `unitarias-*.txt`,
`planes-base`, `humo-base` y `forense`.

**Publicación bloqueada:** no se verificó con la tecla física la
separación Inicio/Lanzador en el EXE final ni se alcanzaron las 200
pulsaciones de escritorio. v21 sigue en ambos destinos.

## Ronda v21

Publicación del candidato v20 sin cambios de código. Entrada `b9f85a5`;
solo seis documentos cambiaron desde `5586c94`. Se reutilizan las
puertas v20 registradas más abajo, incluidas 409/409 pruebas en ambas
configuraciones, fmt, Clippy, ciclos y portable de 1 829,01 s.

**PASS reposo:** 12 ventanas intercaladas de 182,586–182,732 s,
tres por celda. BASE v18/v20: 9,57/9,51 MiB y
0,002139/0,002139 %. COMPLETO: 12,88/12,91 MiB y
0,035295/0,036341 %. Sin regresión dentro del ruido pactado.
CPU del candidato no exige atribución adicional (<0,09 %).
Informe completo: [RUST-REPOSO-V21.md](RUST-REPOSO-V21.md).

Nuevo protocolo temporal: una llamada por ventana, carpetas únicas,
`tools/medir.ps1`, entrada/foco invariantes, aparcado físico `(960,454)`
fuera de zonas activas y consulta SMTC previa sin sesiones. No se
modificó pantalla ni audio. Cierre normal de cada instancia.

La campaña anterior es **EXCLUIDA**: 29 filas v18 BASE, sin comparación
equilibrada; hubo errores de postprocesado, selección de celda y corte
del padre a 270 s. Varios logs fueron sobrescritos y no permiten
reconstruir todos los intentos. No se presenta un total ficticio de
descartes. Inventario: `%TEMP%\opencode\v21\campana-anterior-excluida.csv`.
Los nuevos intentos tienen 12 válidos y cero descartes.

**MenuBar NO VERIFICADA.** Se inspeccionó `handle_click(PART_TRAY)` y
el consumo de `take_tray_anchor()` por el controlador compartido.
`MACDOCK_TEST_TRAY_DESKTOP` solo construye ancla del Dock. No hay
prueba real desde MenuBar sin ampliar el arnés o inyectar entrada;
no se realizó el pase solicitado ni se añadió un fixture de bandeja.
La prueba Dock v20 no se reclasifica como prueba de MenuBar.
Windows 10 y monitor secundario siguen pendientes.

**PASS distribución:** EXE y ZIP idénticos al candidato, EXE interno
de ambos ZIP cotejado. Escaneo exacto y cero DetectionID nuevos.
Diez copias de entrega verificadas, diez archivos v18 respaldados,
39/39 archivos C# intactos y cero MacDock de prueba abiertos al salir.
No se ejecutó instalador real. Véase RUST-RELEASE.

Evidencia preservada bajo `%TEMP%\opencode\v21`: `ventana-*`
(configuración, control, medidas e hilos), `comparacion-v21.json`,
`presupuestos-v21.json`, `publicado-v21.csv`, `salida-v21.json`.
Se retiraron solo copias regenerables EXE/ZIP de esa carpeta.

Base: `5f5ea94`. Control de entrada: 12 detecciones conocidas, ninguna
nueva y ningún proceso MacDock abierto. Los 39 archivos C# coinciden
por SHA-256 con `mac-os-main`.

## Lista de trabajo

- [x] 1. Reproducir el halo aislado, corregirlo y repetir el banco de lupa.
- [x] 2. Revisar Q1, Q2, K3, L2, M2, N2, O2 y lo pendiente de v5/v7.
- [x] 3. Ejecutar la campaña aislada y registrar los límites de cobertura.
- [x] 4. Corregir los defectos reproducidos y repetir las pruebas afectadas.
- [x] 5. Validar, construir, probar y actualizar la entrega Rust.
- [x] 6. Inventariar y retirar los intermedios propios.

## Protocolo

Pruebas con datos temporales y ejecutables comprobados por ruta y
SHA-256. Los eventos de Defender se comparan por los identificadores
exactos documentados en `05387d2`. Un caso sintético acredita solo lo que
ejercita; el comportamiento en el escritorio real se registra aparte.

## Fondo blanco: reproducción aislada

El DIB del Dock recibe píxeles PArgb para `UpdateLayeredWindow`, pero
la columna central cacheada se extraía como ARGB de alfa directo y se
copiaba sin conversión. Las tapas se obtenían ya en PArgb. En tema
oscuro al 100 %, los tres modos dieron `0x1AFEFEFE` en `(37,29)`, justo
encima de la barra (`y=30`): alfa 26 y RGB 254. Hubo 246 píxeles casi
blancos sobre ese borde en cada modo. Al 150 % hubo 370 por modo.
El tema claro en Static dio `0xD2F1F1F2` en `(37,30)` al 100 %,
también con canales mayores que el alfa.

La prueba `dock_glass_background_keeps_premultiplied_edges` falló en
la primera corrida. Recorre las tres escalas y ambos temas, lee el
DIB y comprueba tanto el contrato PArgb global como el borde por
encima del cristal. Frosted y Live dibujan un fotograma sintético.
El DIB se lee antes del compositor: no es una captura de pantalla
del escritorio. La columna se pinta y se lee ahora en PArgb, sin
añadir una conversión por fotograma.

Informe inicial: `%TEMP%\opencode\v9-alpha-antes.log`. El rastreo de
las escrituras directas de píxeles al DIB en `macdock-app` encontró
esta ruta del Dock; la lectura de código no acredita ausencia de
halos en otras ventanas.

**PASS aislado**, `347b773`: las 18 combinaciones terminaron con 0
píxeles PArgb inválidos y 0 casi blancos sobre el borde superior.
`v9-unitarias-arnes.log` conserva los recuentos. También aprobaron
las suites completas de 368 pruebas cada una con y sin arnés, 15
binarios escaneados por variante (`v9-unitarias-normal.log`).

### Lupa y paneles

P95 total (ms), 120 pasos por perfil. En cada fila se muestra v8 → v9
en la primera corrida. El arnés solo cambia su escala interna.

| Escala | Static | Frosted | Live |
|---|---:|---:|---:|
| 100 % | 6,77 → 6,89 | 11,62 → 11,88 | 10,98 → 11,57 |
| 125 % | 10,36 → 8,95 | 16,43 → 19,12 | 15,68 → 16,78 |
| 150 % | 10,53 → 13,00 | 21,79 → 22,85 | 20,29 → 21,79 |
| 200 % | 19,53 → 19,56 | 44,28 → 37,68 | 38,63 → 36,07 |

**PASS** en contadores: cero solicitudes, sondas, capturas y desenfoques
durante cada barrido. La segunda pasada dio estos p95:

| Escala | Static | Frosted | Live |
|---|---:|---:|---:|
| 100 % | 7,07 | 11,94 | 11,68 |
| 125 % | 9,01 | 18,58 | 18,23 |
| 150 % | 11,35 | 22,59 | 21,15 |
| 200 % | 19,18 | 40,39 | 35,14 |

La diferencia del 23,5 % en Static al 150 % no se reprodujo:
11,35 frente a 10,53 ms en v8 (+7,8 %). La banda y tapas dieron
2,64 / 2,68 / 2,52 ms en v8 y ambas corridas v9. La meta de 6,9 ms
solo se alcanzó una vez (Static al 100 %); su cumplimiento estable
queda **NO VERIFICADO**. Informes `hover-cristal.txt`:
`validar-rust-20261222-183903-532` y `validar-rust-20261222-185410-890`
bajo `%TEMP%\opencode`.

**PASS** en Lanzador, Centro Cápsulas y selector de volumen con los
tres perfiles al 125 %: sin capturas ni desenfoques durante el hover;
Live hizo dos sondas por ventana. Lanzador y selector no repintaron;
el Centro hizo 29 pinturas por perfil con p95 9,27 / 9,02 / 8,60 ms.
Son tiempos de pintado, no CPU ni Private por modo. Datos
`hover-paneles.txt` en `validar-rust-20261222-184107-828`. La repetición
tras neutralizar Cápsulas también pasó (`validar-rust-20261222-185603-628`).

**PASS** en la matriz aislada de seis casos del Lanzador (foco,
escritura y catálogo, 100/125/150 % y dos temas,
`validar-rust-20261222-184221-874`) y en la elegibilidad de vista previa
con y sin ventanas (`validar-rust-20261222-184302-138`). La prueba de
elegibilidad no abre una aplicación ajena ni acredita miniaturas DWM
en el escritorio real.

### Fondo de Cápsulas

`d8da84d` corrige el matiz azul del fondo (`0xFFECECF2` en claro y
`0xFF1E1E24` en oscuro) y de los tintes fijos de Cápsulas. El fondo
usa ahora `0xFFECECEC` y `0xFF1E1E1E`; los cuatro materiales estáticos
usan canales RGB iguales. El cristal captura el fondo como antes:
el cambio afecta al color que añade el Centro, no a los colores
presentes en el escritorio.

**PASS aislado:** la prueba de render del mezclador mide el fondo
dentro del borde suavizado y comprueba los tintes en dos temas y
tres escalas. `ba2911b` ajusta solo el punto de muestreo de esa
prueba. Ambas variantes finales pasaron de nuevo las 368 unitarias
en 15 binarios por variante (`v9-validacion-final-arnes.log` y
`v9-validacion-final-normal.log`).

## Pendientes revisados

| Punto | Alcance de v9 |
|---|---|
| Q1 | Se repite BASE y COMPLETO antes de atribuir un cambio a memoria o módulos. La comparación anterior entre `0c5e2b3` y HEAD no reprodujo la diferencia de 7,67 MiB. |
| Q2 | Cesión de ventanas y ticks se comprueban por separado. Tick sintético y apertura de ventana no acreditan la bandeja real ni la animación con todos los modales abiertos. |
| K3 | `glass_engine::mode` usa Static por defecto en Dock, barra e Isla y conserva la selección por superficie. DXGI/D3D11 no está en el camino de captura normal. |
| L2 y M2 | Se prueban el motor y las ventanas con fuentes propias o dobles. No se controla una sesión ajena ni se escribe el volumen general. |
| N2 | Reloj, calendario y batería tienen casos de representación y ciclos. El comportamiento con Win+D/Peek requiere escritorio físico. |
| O2 | Ajustes y persistencia se prueban en carpetas de datos aisladas. Accesos de arranque, recuperación real de Explorer y acciones nativas que alteran la sesión quedan fuera del arnés. |
| v5/v7 | Se conserva la distinción del cierre v8 entre rutas probadas y puertas pendientes: hardware, archivos a demanda, capturas externas y tiempos en escritorio no se deducen de una prueba sintética. |

### Límites funcionales del candidato

- El Dock se posiciona abajo. No hay ajuste a izquierda/derecha en
  este puerto; no se añadieron orientaciones sin equivalente en el
  Dock de referencia.
- La rama Rust del instalador ofrece planes en seco y un clasificador
  del estado de inicio. No hay instalador real ni alta de Inicio
  que se pueda acreditar en esta entrega. No se escribió `Run`.
- Se conservan los dobles para auto-ocultación de la barra de tareas,
  eventos retrasados y recuperación de Explorer. Matar Explorer o
  enviar Win+D alteraría el escritorio del usuario; no se infiere su
  resultado real de los dobles.
- La suite comprueba los enlaces y los controles de Configuración de
  Windows con `windows_ui_click_editors_apply_restore_and_links`,
  y las acciones de energía con `power::tests::en1_cases`. No se
  aplicaron cambios al PC.
- `own_wasapi_tone_and_smtc_session_are_detected` comprobó una fuente
  propia; no acredita transporte de un reproductor ajeno. PnP/Bluetooth
  reales, volumen general, brillo, energía y archivos a demanda quedan
  **NO VERIFICADOS** como acciones reales.

## Ventanas y ciclos aislados

| Área | Estado y evidencia |
|---|---|
| Dock y anclas | **PASS parcial**: elegibilidad de vista previa y `WinTap` en arnés; orden de anclas, rebote, contador de miniaturas y separación de sesiones en unitarias. No se abrieron aplicaciones del usuario, ni se arrastraron anclas de su Dock. |
| Lanzador | **PASS parcial**: seis combinaciones de búsqueda y foco; 60 ciclos dibujados. Instalación, ejecución de aplicaciones y arrastre físico no verificados. |
| Centro y selector | **PASS parcial**: 120 ciclos del Centro y 60 ventanas de volumen por aplicación; se observaron tanto el mezclador clásico como el de Cápsulas. Ajustar Wi-Fi, Bluetooth, volumen general y brillo reales queda fuera. |
| Finder, Spotlight y Quick Look | **PASS parcial**: 60 ciclos de cada uno. Finder abre una carpeta temporal con 2048 archivos; el caso separado de rueda también pasa. No se abrió la carpeta de usuario como prueba del paquete. |
| Ajustes | **PASS parcial**: 60 ventanas y `Ajustes` por separado. Guardó el texto y se ejercitaron el alias y el estado oculto del periférico de prueba; no se ejecutó cada opción real. |
| Widgets, reproductor y periféricos | **PASS parcial**: se verificaron ventanas dibujadas en ciclos, además de geometría de widgets y estados sintéticos. Bloqueo, movimiento y suspensión en escritorio real, y transporte de sesiones ajenas, no verificados. |
| Estabilidad y Q2 | **PASS parcial**: `stability.txt` registra `ciclos=60`, `fallos=0` y el validador no registró cierres `0xE0464645`. El caso `Ticks` pasó. Sin prueba real de reinicio de Explorer o interacción con la bandeja durante un modal. |

Informes: `validar-rust-20261222-184400-243` (ciclos),
`validar-rust-20261222-184716-793` (ticks),
`validar-rust-20261222-184756-050` (WinTap),
`validar-rust-20261222-184901-404` (Ajustes),
`validar-rust-20261222-184927-394` (Descargas) y
`validar-rust-20261222-184956-004` (rueda del Finder), bajo
`%TEMP%\opencode`.

La primera prueba de Isla terminó con código 101 antes de acabar la
transición a Sistema (`validar-rust-20261222-185022-332`); la causa de
esa salida no se verificó. La primera repetición produjo el informe
completo, pero PowerShell perdió el código de salida con la
redirección. `a1ffadd` conserva el handle del proceso y su error
estándar. La siguiente corrida salió con 0: `frames=123`, dos
parpadeos, los cuatro estados asentados y sin plazo en reposo
(`validar-rust-20261222-185245-749`, `isla-frames.txt`). También
pasaron las animaciones de una ventana propia y las 60 repeticiones
sintéticas (`validar-rust-20261222-185314-710` y
`validar-rust-20261222-185342-305`).

## Candidato

`build-rust.ps1 -SoloCompilar` sobre una exportación Git limpia de
`d8da84de7fb0c40ffcd76c38265286304817195f`, GNU x64, con manifiesto
PerMonitorV2 e icono incrustados. El cambio Rust posterior,
`ba2911b`, solo mueve una lectura de píxel en código `#[cfg(test)]`.

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `MacDock.exe` | 1 970 176 | `30DC8DBF54F58FCE9F12E49A345A9A9FFEB10A8D32E5E8A182076F41034E9388` |
| `MacDock-Portable.zip` | 998 306 | `FE710E67829F0DD7FA2BEE8D5B1917B41C4DFC12BFCAAF08E6BB8920A7D4E911` |

El EXE no contiene `MACDOCK_TEST_` ni `PERF_TEST` en ASCII ni UTF-16LE
(incluidas ambas alineaciones). El EXE extraído del ZIP tiene el
mismo SHA-256 que el compilado y los cinco archivos coinciden por
SHA-256 con la carpeta de empaquetado. No existe un instalador Rust
ejecutable que se pueda empaquetar.

`objdump` confirma PE x86-64, subsistema Windows GUI y sección de
recursos. No hay importaciones estáticas de `dxgi.dll` ni `d3d11.dll`;
esa comprobación no enumera bibliotecas cargadas dinámicamente.

## Reposo BASE y COMPLETO

`tools\medir.ps1` midió en primer plano el arnés final, con 36 muestras
cada 5 s. La columna Private es la mediana de tres ventanas de 60 s.
La CPU es el promedio del intervalo completo, normalizado al equipo.

| Perfil | Tiempo (s) | Private (MiB) | CPU del equipo | Módulos | Hilos / handles / GDI / USER medianos |
|---|---:|---:|---:|---:|---:|
| BASE | 204,78 | 9,19 | 0,0000 % | 66 | 6 / 413 / 49 / 15 |
| COMPLETO | 194,99 | 12,97 | 0,0831 % | 72 | 8 / 440 / 61 / 24 |

**PASS** para la meta BASE ≤10 MiB. No se inició otra bisección de Q1:
la medición cae por debajo de la meta y el registro histórico de
7,67 MiB no se había reproducido. Ambos inventarios del arnés incluyen
`dxgi.dll` y `d3d11.dll`; la presencia de los módulos no identifica
quién los cargó ni acredita uso de la captura opcional. No hubo
muestras de memoria GPU. Los perfiles completos no aíslan el coste de
cada modo de cristal. Informes `memoria.json`, `medir.txt` y
`modulos.txt` en `validar-rust-20261222-190122-811` y
`validar-rust-20261222-190536-715`.

## Humo prolongado y publicación

**PASS** del EXE extraído del ZIP, con su ruta escaneada y SHA-256
verificado. Apareció el Dock a los 0,23 s desde que el lanzador de
prueba obtuvo el proceso. La muestra inicial de reposo fue
7 778 304 bytes de Private (7,42 MiB) a los 5,61 s; no sustituye las
series BASE y COMPLETO. Se abrieron y cerraron Ajustes, Lanzador y
Spotlight **99 veces cada uno** en orden permutado, con respuesta
del Dock durante cada apertura. Última muestra: **1810,27 s**;
cierre normal, salida 0. No se forzó el cierre de otro proceso.

Los recursos crecieron durante el calentamiento: cada ventana pasó
de 553 a 576 handles entre el inicio y el fin de sus últimos 60
ciclos. En las 60 interacciones finales combinadas, los recuentos
se mantuvieron en **576 handles, 50 GDI y 20 USER**. Private osciló
entre 12 869 632 y 13 520 896 bytes y terminó en 13 295 616 bytes.
No se observó crecimiento lineal al final; no se descarta retención
fuera de este protocolo. Evidencia: `%TEMP%\opencode\v9-humo\humo.csv`.

Se verificaron después de la copia `dist-rust\MacDock.exe`,
`Releases-rust\MacDock.exe` y `Releases-rust\MacDock-Portable.zip`
contra los hashes del candidato. `Releases-rust` incluye
`SHA256SUMS.txt` y `NOTAS-v9.md`. El EXE y ZIP anteriores se
respaldaron por SHA-256 en `%TEMP%\opencode\RUST-prev`. No había ZIP
de instalador Rust previo. No se tocó la instalación ni `dist\`.

**NO VERIFICADA:** captura del halo en el escritorio físico durante
auto-ocultación, Win+D, cambio de fondo, maximización o cambio de
pantalla; miniaturas DWM de apps ajenas; elevación y UWP reales;
bandeja mientras hay modales; reinicio de Explorer; montaje de la
matriz de cristal en todas las ventanas; DPI físico, multimonitor,
144 Hz, Windows 10, OneDrive a demanda, hardware Bluetooth, energía,
brillo, ajustes nativos de Windows, inicio de sesión e instalación.

## Controles finales y espacio

Formato y Clippy con `-D warnings` superados. Los 39 SHA-256 de
`src\*.cs` coinciden con `mac-os-main` al inicio y al cierre. La
comparación final de Defender dio 11 de los 12 eventos conocidos y
0 nuevos. Al inicio y después del humo estaban presentes los 12.
El escaneo estático no sustituye la prueba de ejecución.

Se retiraron 217 rutas inventariadas en `%TEMP%\opencode`, incluido
el target v9, los intermedios, el respaldo sustituido y estas cuatro
carpetas generadas por pruebas anteriores:

- `validar-rust-20261219-222753-914`
- `validar-rust-20261219-223053-007`
- `validar-rust-20261219-223537-987`
- `validar-rust-20261221-144450-394`

Sus 2356 archivos se conservaron en `v9-evidencia-finder.zip`,
comparados uno por uno por SHA-256. Se conservaron el respaldo
`RUST-prev`, los informes v9, los paquetes publicados y la caché
Cargo (1 263 650 347 bytes). El volumen C: pasó de **37 365 661 696**
a **38 673 928 192 bytes libres**, medidos justo antes y después del
borrado, con el ZIP histórico ya creado: **1247,66 MiB recuperados**.
Inventario exacto: `v9-limpieza.csv`; medición:
`v9-limpieza-resultado.json`, ambos bajo `%TEMP%\opencode`.

## Ronda v10

Base `77d9207`, con el candidato v9 `30DC8DBF…9388`. Resultados de
lupa por escala y fase: [RUST-MEMORIA.md](RUST-MEMORIA.md).

- **PASS, arrastre aislado:** el procedimiento real del Dock recibió
  los tres mensajes de ratón. `order.txt` quedó en orden Bloc de notas,
  Explorador, Calculadora. No se ejecutaron los destinos de los enlaces.
  Corrida `validar-rust-20261223-101413-768`.
- **FAIL reproducida, Isla v9:** la primera ejecución v10 de
  `IslaCiclos` salió con 101. `isla-panic.txt` y `arnes-stderr.txt`
  muestran `attempt to subtract with overflow` en `draw_status`,
  `island_window.rs:1242`, al restar el total anterior de CPU.
  El nuevo cálculo descarta deltas inválidos y usa la última muestra
  como base de la siguiente. Corrida `validar-rust-20261223-101451-202`.
- **PASS tras el cambio, Isla:** `IslaCiclos` terminó con código 0
  tras los 300 ciclos Sistema → Dispositivos → Música (900
  fundidos), sin archivo de pánico. Corrida
  `validar-rust-20261223-101618-683`.
- **PASS, archivos de Finder aislados:** el primer caso encontró
  `destino\prueba.txt` y el origen vacío después de copiar. Los
  identificadores locales `FO_COPY` y `FO_MOVE` estaban invertidos;
  pegar y soltar comparten ahora las constantes Win32 del módulo nativo.
  La repetición conservó el original al copiar, retiró el origen al
  mover, preservó el contenido al renombrar y borró solo el último
  archivo de prueba.
- **PASS, carga diferida de la sonda gráfica:** `objdump -p` mostró
  `d3d11.dll` y `dxgi.dll` como importaciones directas del arnés antes del
  cambio; no aparecían en el EXE release. El arnés corregido no
  contiene ninguna de las dos importaciones. La sonda
  `ModulosCaptura` inició sin ambas DLL y las cargó al crear el
  dispositivo; la pila pasa por el cargador `ntdll.dll`,
  `KERNELBASE.dll` y el propio arnés. `dxgi.dll` también es una
  dependencia de `d3d11.dll`. Traza:
  `validar-rust-20261223-103043-869\MACDOCK_TEST_MODULE_TRACE\carga-dll.txt`.
- **Defender:** al inicio de v10 seguían los mismos 11 identificadores
  conocidos del cierre v9; faltaba `{D58AF946-6C05-4EC3-B1C9-6A20B1B1C458}`.
  El registro operativo conserva la detección `5996` del 07/12 a
  las 16:34:30 (`Behavior:Win32/MaleficAms.B`, `powershell.exe`,
  PID 6880). El evento `9883`, registrado el 23/12 a las 09:59:49,
  informa de una limpieza de historial por `NT AUTHORITY\SYSTEM`;
  no nombra el ID eliminado. La desaparición está documentada;
  la causa exacta de esa baja individual no es verificable.
  Hora local de Windows. Consulta de solo lectura.

| Área pendiente de confirmación física | Ruta disponible | Alcance de v10 |
|---|---|---|
| Orientación lateral | `mac-os-main/src/Dock.cs`, `SetAppBarPos`, borde inferior | No aplica a paridad: el original no ofrece izquierda/derecha. |
| Cambio de DPI y pantalla | `WM_DPICHANGED` / `WM_DISPLAYCHANGE` en `dock_window.rs` | La escala del banco se simula. Cambio físico y multimonitor **NO VERIFICADOS**. |
| Explorer y bandeja con un modal | `TaskbarCreated` en `dock_window.rs` y `taskbar.rs` | Reinicio y bandeja real **NO VERIFICADOS**. |
| OneDrive a demanda | `finder_window/images.rs`: los atributos de recuperación evitan abrir el contenido | Los archivos de la prueba de operaciones son locales; proveedor real **NO VERIFICADO**. |
| Instalación / inicio | `setup_plan.rs`, planes en seco | Alta, baja y acceso Startup reales **NO VERIFICADOS**; el paquete no incluye instalador. |

La sesión quedó bloqueada después de `LupaDpi`: la comprobación
de primer plano devolvió HWND 0 y Windows mostraba `LockApp`. La
guarda detuvo las pruebas de escritorio posteriores. La ejecución
anterior de `Ciclos` había terminado con `fallos=0` y cero cierres
`0xE0464645` (`validar-rust-20261223-102414-187`).
El reposo BASE y COMPLETO del release, el inventario de módulos
en esos perfiles y la pendiente tras 200 + 60 ciclos por ventana
quedan **NO VERIFICADOS** en v10. Los datos de reposo y calentamiento de
v9 se conservan en las secciones anteriores.

### Ajustes: controles corregidos

El caso `all_controls_are_wired_and_no_numeric_slider_for_choices`
cambia los controles de las secciones de Ajustes y vuelve a cargar su
representación INI. Detectó estos cinco desajustes con el consumidor
Rust o con los valores admitidos por la referencia:

| Opción | Estado de configuración | Resultado observable en la prueba |
|---|---|---|
| Retardo de expansión | `IslaExpandirHoverMs` | Conserva 150–1500 ms, en pasos de 50, tras guardar y cargar. |
| Duración del aviso | `IslaAvisoSeg` | El intervalo de 2–10 s coincide con el que acepta el cargador. |
| Animar al abrir | `AnimAbrirScale` | Cambia el valor persistente que lee el motor; `AnimApertura` queda para migración. |
| Velocidad de Genie | `AnimGenieVel` | Selector de cuatro velocidades con valores `-1`, `0`, `1`, `2`. |
| Duración del indicador de volumen | `VolumeHudDurationMs` | Selector de 1000, 1500 y 2500 ms; evita guardar una duración que luego se descarta. |

El caso comprueba estado y persistencia de los controles editables
enumerados. No simula el efecto final de cada opción en el sistema;
los botones que aplican cambios al PC, las sesiones ajenas y el
hardware siguen **NO VERIFICADOS**.

La auditoría de persistencia y el paso de 50 ms por teclado
pasaron en la última ejecución aislada. También pasaron la
regresión del contador de CPU y las dos unitarias del DIB:
18 combinaciones de alfa sin píxeles PArgb inválidos ni blancos
fuera del borde, y una prueba de esquinas y reutilización del
búfer para la franja congelada. Los cuatro informes están en
`%TEMP%\opencode\v10\unitarias-aisladas`. Las suites completas con
y sin arnés quedaron **NO VERIFICADAS** al bloquearse la sesión.
`cargo fmt --check` y Clippy `-D warnings` superados.

### Candidato y controles de cierre

- `%TEMP%\opencode\v10\candidato-final\MacDock.exe`, **1 974 784 bytes**,
  SHA-256 `27934458AEDF94D5AAA0AE9E8E9174339048F054556592C4442CF8B5BBC3A959`.
  PE x64, `VERSIONINFO` 3.7.0.0, manifiesto `asInvoker`/`PerMonitorV2`,
  sin importaciones estáticas DXGI/D3D11 ni marcadores de prueba en
  ASCII o UTF-16LE en ninguna alineación. El archivo exacto superó
  el escaneo estático. No se ejecutó el release.
- Los 39 archivos C# coinciden por SHA-256 con `mac-os-main` al inicio
  y al cierre. Los dos EXE publicados y el ZIP portable de v9 conservan
  sus hashes. `dist-rust` y `Releases-rust` no se actualizaron.
- `defender-inicio.json` y `defender-fin.json`, bajo `%TEMP%\opencode\v10`,
  contienen las mismas 11 detecciones conocidas por ID, amenaza, fecha
  y recurso. **0 detecciones nuevas**.
- Se retiraron 199 rutas propias inventariadas en `v10\limpieza.csv`,
  incluido el `target`, la copia intermedia del EXE y los datos de
  pruebas seleccionados. Se conservaron el candidato, la caché Cargo
  y los informes. En C: había **38 908 534 784** bytes libres antes y
  **39 850 307 584** después: **941 772 800 bytes (898,14 MiB)**.
  Medición en `v10\limpieza-resultado.json`.

## Ronda v12

La serie intercalada v11/v9/v10/v9/v11 terminó con
escritorio de entrada activo y foco propio en todas las corridas.
BASE registró 0,000 % en las cinco. En COMPLETO, una corrida de v9
y una de v11 excedieron 0,1 %. Los intentos anteriores sin foco se
clasifican **NO VERIFICADOS**. Véase el desglose en
[RUST-MEMORIA.md](RUST-MEMORIA.md#reposo-comparado-por-release-v12).

- **PASS**: release extraído del ZIP. BASE dio 0,000 % y las tres
  ventanas consecutivas de COMPLETO 0,06241 / 0,07043 / 0,05736 %
  de CPU máquina. Private: 13,20 / 13,20 / 12,90 MiB en COMPLETO.

- **PASS**: `cargo fmt --all --check` y Clippy `-D warnings`.
- **PASS**: 376 pruebas unitarias sin arnés y 376 con arnés.
  Pasaron los 18 casos de halo, la prueba de 1200 llamadas a la
  Isla compacta sin repintados y el instalador en sandbox con
  registro simulado. El instalador no se ejecutó sobre el registro real.
- **PASS**: 60 y 260 ciclos en cada uno de los 12 escenarios del
  arnés, cero superficies fallidas y cero cierres `0xE0464645`.
  **PASS** también para los 300 ciclos de transiciones de Isla.
  Informes: `%TEMP%\opencode\v12\regresiones\resultado-completo.txt`
  y las corridas `204501-426`, `204837-119` y `210148-629`.
- **PASS**: lupa, 36 pasadas de 120 pasos y p95 ≤ 16,7 ms en todas.
  Nueve comparaciones a 200 % con cero diferencias en reposo y cero
  píxeles inválidos nuevos con alfa premultiplicado en movimiento.
- **FAIL**: 6,9 ms como presupuesto de p95 para toda la matriz.

Paquetes verificados por ruta en `%TEMP%\opencode\v12\candidato-final`.
EXE PE x64, versión 3.7.0.0, `asInvoker` y `PerMonitorV2`.
No contiene `MACDOCK_TEST_` ni `PERF_TEST` en ASCII o UTF-16LE.
El EXE del ZIP portable y los dos EXE del instalador coinciden por
SHA-256 con `MacDock.exe`.

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `MacDock.exe` | 1 986 560 | `324107B6D8803078DB62500C815C7AD61A97C5EA1B29E098C215F7CF2E00A81A` |
| `MacDock-Portable.zip` | 999 847 | `B3C16E9FDBF5EF65ABF9A35324192BF577FAC84F52206B914AC742705CDCC741` |
| `MacDock-Instalador.zip` | 2 000 096 | `958075BEF50C4D443198F09F02733BFFA0F25CA0FA40257123762FFAFA2AC146` |

Código: `56051ae`.

**PASS**, ambos ejecutables de mantenimiento en seco, salida 0.
**PASS**, humo del portable extraído: 317 aperturas y cierres de
Ajustes, Lanzador y Spotlight por ventana, última muestra a los
1815,61 s y cierre normal. Hubo un escalón de 561 a 573 handles y
de 49 a 50 GDI alrededor del ciclo 250. Los valores se estabilizaron
en 573/50, iguales al final de v11; se registró una subida puntual a
575 handles en Lanzador. El rango de Private tras los 200 ciclos
de calentamiento fue inferior a 1,5 MiB en cada ventana.

En los ciclos 201–260 la pendiente de handles fue +0,1667 a +0,1797
por ciclo y la de GDI +0,0139 a +0,0150 por ciclo debido al escalón.
En los últimos 60 ciclos, la pendiente de handles quedó en
0–0,0008 por ciclo, GDI en 0 y Private descendió (−6817 a −9059
bytes por ciclo). No se aprecia crecimiento lineal sostenido. Origen
del escalón **NO VERIFICADO**. Evidencia: `%TEMP%\opencode\v12\humo-final`.

**PASS**, pendientes de recursos en el arnés de perfil release:
260 ciclos por cada uno de los 12 escenarios, cero fallos. En los
ciclos 201–260 las pendientes de handles, GDI y USER fueron cero o
negativas en todos. Algunas muestras de Private de Finder y Cápsulas
oscilaron; en Cápsulas hubo un máximo aislado de 16,70 MiB en el ciclo
252, frente a 11,23 MiB al terminar. Los extremos no forman una
tendencia lineal. Desglose de los cuatro escenarios requeridos:

| Ventana | Handles inicio → fin | GDI inicio → fin | Private inicio → fin (MiB) | Pendiente Private (B/ciclo) |
|---|---:|---:|---:|---:|
| Ajustes | 209 → 209 | 13 → 13 | 4,01 → 4,01 | −0,46 |
| Lanzador | 211 → 211 | 13 → 13 | 3,16 → 3,07 | −2417,20 |
| Centro Clásico | 211 → 211 | 13 → 13 | 4,07 → 4,04 | −728,38 |
| Centro Cápsulas | 384 → 384 | 52 → 49 | 11,09 → 11,23 | +10 541,48 |

La recta de Cápsulas representa +0,60 MiB en 60 ciclos; el cambio
entre extremos fue +0,14 MiB. Informe completo:
`%TEMP%\opencode\v12\pendientes-release\pendientes.csv`.

### Cierre de v12

- **PASS**, Defender: 11 registros a la entrada y 11 a la salida;
  cero nuevos respecto de la entrada o del historial de `05387d2`
  (12 identificadores, uno ausente ya al inicio).
- **PASS**, 39 hashes SHA-256 de C# coinciden con `mac-os-main` y con
  la entrada. Los 15 hashes de `dist-rust\` y `Releases-rust\` siguen
  intactos. El candidato permanece en `%TEMP%\opencode\v12\candidato-final`.
- **NO VERIFICADA**: instalación y desinstalación reales, inicio de
  sesión, claves reales de registro del instalador, energía, reinicio
  de Explorer y bandeja real, hidratación OneDrive, cambios de DPI
  físico y monitores, 144 Hz, Windows 10 y periféricos Bluetooth.
  Las mediciones válidas tuvieron un escritorio de entrada activo.
- C: libre a la entrada **39 489 318 912 B**, antes de retirar los
  intermedios **35 950 723 072 B** y al comprobar el cierre tras la
  limpieza **39 303 073 792 B**. Se conservaron los informes y paquetes.

## Ronda v11

Base: `f3b7127`. El SHA-256 del candidato v10 coincidió antes de
extraerlo. Los 39 C# coincidieron por SHA-256 con `mac-os-main`.
La comparación de entrada de Defender devolvió los mismos 11
registros del cierre v10, todos en `05387d2`. La primera consulta
marcó falsamente los 11 por aplicar `-notmatch` a un arreglo de líneas;
la comparación del texto completo y de los registros exactos dio cero
diferencias. No se ejecutó ningún binario entre las dos consultas.

### Release v10 revalidado

El EXE extraído del ZIP temporal completó 260 interacciones por tipo
de ventana y salió con código 0. Última muestra: **4701,17 s**.
Pendiente lineal por interacción, con las 60 muestras posteriores a
las 200 de calentamiento de cada ventana:

| Ventana | Handles | GDI | USER | Private (bytes/ciclo) |
|---|---:|---:|---:|---:|
| Ajustes | 0 | 0 | 0 | +4396,91 |
| Lanzador | 0 | 0 | 0 | +7013,16 |
| Spotlight | 0 | 0 | 0 | +6160,39 |

Los contadores se mantuvieron en 563 handles, 49 GDI y 20 USER.
La variación ajustada de Private entre el primer y último índice
fue de 0,25 a 0,39 MiB, por debajo del ruido de ±1,5 MiB.
Informes: `%TEMP%\opencode\v11\humo-v10\{humo,pendientes}.csv`.
Reposo BASE/COMPLETO del release v10: **NO VERIFICADA (sin foco)**.
Windows rechazó el primer plano estable en ambas corridas. La segunda
terminó a las 15:20:29 del 23/12/2026 (`UTC−08:00`), con escritorio
interactivo; por ello no se atribuye al bloqueo de sesión.
**PASS:** `fmt --check`, Clippy `-D warnings` y 370 pruebas en cada
una de las suites (con y sin arnés), sobre una exportación de `f3b7127`.

### Instalación aislada

Las dos pruebas nuevas de la suite `macdock-installer` usan un
registro inyectado y accesos IShellLink dentro de una carpeta temporal
con espacios y caracteres no ASCII. Pasaron instalación, reinstalación,
actualización conservando `config.ini`, Inicio encendido/apagado y
reparación de ruta, retirada externa, conservación al desinstalar
desde el propio EXE, destino de solo lectura y reversión ante un
fallo de registro simulado. El backend de HKCU en el sistema real y el
inicio de sesión siguen **NO VERIFICADOS**.

### Paquetes temporales

`build-rust.ps1 -SoloCompilar` generó el candidato en
`%TEMP%\opencode\v11\candidato-final`. Versión 3.7.0.0, manifiesto
`asInvoker` y `PerMonitorV2`; sin `MACDOCK_TEST_` ni `PERF_TEST` en
ASCII y UTF-16LE. El portable y ambos EXE del instalador se extrajeron
y coincidieron por SHA-256 con `MacDock.exe`.

| Archivo | Bytes | SHA-256 |
|---|---:|---|
| `MacDock.exe` | 1 985 024 | `80B5C9823AFB2700E0D2D76BB4B2B99429A30E0939BD6C09C087E28BE82F49A8` |
| `MacDock-Portable.zip` | 998 595 | `41C8D5CEF90D233D700742A6C8986317CC2ACC7465ED945DE72E5B63772C44C0` |
| `MacDock-Instalador.zip` | 1 997 605 | `60101134CD75A54B6EF634967B627726ADA703BE08BF3AC5951E6FCE33ECCB5B` |

La primera solicitud de escaneo del candidato preliminar coincidió
con otro análisis en curso (`MI RESULT 16`). El preliminar no se
ejecutó. El candidato posterior y los tres EXE extraídos superaron
el escaneo por ruta exacta. Los dos nombres de mantenimiento
salieron con código 0 en `--dry-run`. Evidencia de escaneo:
`%TEMP%\opencode\v11\escaneo-candidato.json`. Los tres archivos
publicados en `dist-rust\` y `Releases-rust\` conservan los hashes
de `Releases-rust\SHA256SUMS.txt`.

### Casos de arnés v11

- **PASS**, `TaskbarCreated`: recibido y consumido por el HWND propio,
  con la integración de sistema desactivada (`153423-215`).
- **PASS**, Q2: 60 ticks y 60 repintados de la superficie de prueba
  durante la bomba modal, 30 ticks de reloj y 30 de hover
  (`153502-028`). Son contadores sintéticos.
- **PASS**, hash Static y los 18 casos de halo PArgb: cero píxeles
  inválidos y cero blancos exteriores. La prueba de reutilización
  de tapas también pasó. En seis tamaños y con coordenadas
  fraccionarias, la comparación final mostró cero píxeles distintos
  entre iconos en caché y reescalados en un lienzo nuevo. Un lienzo
  vacío sirve de control para confirmar que se dibujó el icono.
- **PASS**, Isla: `IslaCiclos` completó los 300 ciclos (`153849-533`).
  En el ensayo global de 60 ciclos, la única ventana fallida fue Isla:
  el filtro de búsqueda rechazaba su HWND `TOPMOST`. El arnés toma
  ahora el HWND de su propia Isla; la corrección es exclusiva del
  arnés y posterior a la compilación del candidato.
- **PASS**, 60 ciclos y 260 ciclos en cada uno de los 12 escenarios
  (`163059-603` y `163433-257`). Cero fallos de superficie y cero
  cierres `0xE0464645`. En los ciclos 201–260, no se identificó
  crecimiento lineal de handles, GDI o USER. Cápsulas registró
  un rango de 3,05 MiB en Private, con 11,40 → 11,56 MiB y una
  pendiente de +775 bytes/ciclo (0,04 MiB ajustados en 60 ciclos).
  GDI empezó y terminó en 49. Los extremos de una oscilación no
  describen una fuga. Tabla completa:
  `%TEMP%\opencode\v11\pendientes-arnes-v11.csv`.
- **PASS**, Clippy `-D warnings` y 375 pruebas por variante (con y sin
  arnés). Informes v10 y v11 en `final-*-unitarias-*.txt`, bajo
  `%TEMP%\opencode\v11`.

### Humo prolongado v11

**PASS:** el portable extraído abrió y cerró Ajustes, Lanzador y
Spotlight 317 veces cada uno, con respuesta del Dock durante la
apertura. Última muestra a los **1810,13 s** y cierre normal con
código 0. Pendientes de los ciclos 201–260 de cada tipo:

| Ventana | Handles/ciclo | GDI/ciclo | USER/ciclo | Private (bytes/ciclo) |
|---|---:|---:|---:|---:|
| Ajustes | 0 | 0 | −0,0006 | −1730,1304 |
| Lanzador | 0 | 0 | +0,0019 | −3885,7941 |
| Spotlight | 0 | 0 | −0,0029 | −1342,7232 |

573 handles y 50 GDI constantes; USER osciló entre 20 y 21. Private
varió menos de ±1,5 MiB. No se observó crecimiento lineal en esas
muestras. Evidencia: `%TEMP%\opencode\v11\humo-v11\{humo,pendientes}.csv`.

### Cierre de v11

Código: `27714fa`. **PASS** de paquetes, pruebas unitarias, arneses y
humo prolongado. **FAIL** de la meta de lupa al 200 % y del límite
repetible de CPU en COMPLETO. El candidato queda en TEMP y la
publicación no se aprueba. Las mediciones y la justificación están
en `RUST-MEMORIA.md`.

**NO VERIFICADOS:** reposo de v10 sin foco estable, instalación y
desinstalación reales, inicio de sesión, bandeja y reinicio real de
Explorer, OneDrive real y captura física a todas las escalas. Las
pruebas aisladas no escribieron en Inicio, `Run` ni `Uninstall` reales.

Al cierre, Defender conservaba los mismos 11 registros de entrada,
todos documentados en `05387d2`; 39/39 hashes C# coincidían con
`mac-os-main`. Se reconfirmaron los hashes de los tres paquetes v11
y los archivos publicados de v9. C: tenía **39 845 453 824 B** libres
al entrar, **37 942 333 440 B** antes de la limpieza y
**39 491 059 712 B** después. Se retiraron solo compilaciones y
extracciones intermedias propias (1 548 726 272 B recuperados en
C:); se conservaron candidatos e informes. Evidencia:
`%TEMP%\opencode\v11\{defender-salida.json,sha256-csharp-salida.csv,limpieza-resultado.json}`.
## Ronda v15

- **PASS:** formato, Clippy con y sin funciones adicionales y 382
  pruebas por suite con y sin arnés. Las unitarias cubren el hash
  Static, los 18 casos de halo, la persistencia de Modo juego y
  300 rondas de ocho mensajes enviados al despachador Win32.
- **PASS:** 60×12 ciclos, 300 de Isla y 300 de Ajustes + Isla,
  con 300 reentradas sintéticas y un máximo de 50,556 ms en Ajustes
  + Isla. El mensaje exacto de E13 sigue **NO VERIFICADO**. El
  ensayo de ocho mensajes cubre el despachador común; no se
  ejecutaron 300 rondas por cada tipo de ventana.
- **PASS:** 300 entradas/salidas de Modo juego en el Dock de prueba.
  Entre las rondas 10 y 300 se mantuvieron 424 handles, 45 GDI y
  10 USER. Los casos sintéticos verifican la geometría con y sin
  bordes y la señal exclusiva simulada. Se completaron 60×12
  ciclos de apertura con carga CPU/GDI sintética del arnés,
  incluidos Ajustes, Lanzador, Centro y Spotlight.
- **PASS:** COMPLETO del arnés: 12,55 MiB y 0,04431 % de CPU del
  equipo en 207,17 s; 213,01 / 147,45 / 130,62 despertares por
  plazo/min (límite 600). No acredita por sí solo el EXE de release.

Evidencia bajo `%TEMP%\opencode\v15` (`final-*.txt`) y en
`%TEMP%\opencode\validar-rust-20261224-102639-312` (Modo juego),
`validar-rust-20261224-102717-371` (carga sintética) y
`validar-rust-20261224-103043-007` (Ajustes + Isla).

### Lupa v15 con perfil optimizado

Tres pasadas por celda. p95 en ms; límite de Automática y Rápida:
16,7 ms. Las 108 pasadas terminaron sin diferencias de reposo
en las 54 comparaciones. El repintado ahora detecta el cambio de
icono bajo el cursor aunque este ya esté quieto.

| Escala | Cristal | Automática (ms) | Rápida (ms) |
|---:|---|---|---|
| 100 % | Static | 5,69 / 5,86 / 5,72 | 5,98 / 6,34 / 5,68 |
| 100 % | Frosted | 6,31 / 6,38 / 6,33 | 6,03 / 7,01 / 6,08 |
| 100 % | Live | 6,70 / 6,05 / 6,24 | 6,14 / 6,11 / 6,39 |
| 125 % | Static | 7,29 / 7,71 / 7,40 | 7,14 / 6,92 / 6,64 |
| 125 % | Frosted | 7,81 / 8,01 / 7,61 | 6,58 / 6,92 / 6,73 |
| 125 % | Live | 7,49 / 7,55 / 7,82 | 7,56 / 6,53 / 7,01 |
| 150 % | Static | 7,37 / 7,29 / 7,62 | 7,60 / 7,51 / 7,54 |
| 150 % | Frosted | 7,33 / 8,13 / 7,56 | 8,28 / 8,14 / 7,54 |
| 150 % | Live | 7,38 / 7,67 / 7,44 | 7,51 / 7,61 / 8,04 |
| 200 % | Static | 9,83 / 10,00 / 9,84 | 9,69 / 10,04 / 9,75 |
| 200 % | Frosted | 9,96 / 9,83 / 10,24 | 10,15 / 10,12 / 9,95 |
| 200 % | Live | 9,98 / 10,15 / 10,02 | 10,39 / 10,03 / 10,12 |

Exacta dio un máximo de 16,492 ms. Los 324 PNG, los deltas en
movimiento y los p95 por pasada están en
`%TEMP%\opencode\validar-rust-20261224-103854-466`.

### Ensayo del primer candidato, `3b8403b`

La huella del EXE fue
`BA678FFB9FB02E8EFC9DE20FA434BC5F02D327023929F97C9AEE5EB5BBFCBB42`.
El portable extraído superó 30 minutos de uso aislado y los dos
EXE de mantenimiento salieron con código 0 en modo seco.

| Perfil | Private (MiB) | CPU del equipo (%) |
|---|---|---|
| BASE | 8,72 / 8,70 / 8,79 | 0,00000 / 0,00000 / 0,00000 |
| COMPLETO | 12,44 / 12,56 / 13,19 | 0,03033 / 0,02730 / 0,02532 |
| Modo juego, carga sintética | 8,72 | 0,00097 |

Evidencia: `%TEMP%\opencode\v15\candidato-3b8403b\ejecucion-20261224-105945-886`.
No se publica este binario: su ocultación en pantalla completa exclusiva
dependía de que el Dock tuviera activado el auto-ocultamiento o una
esquina caliente. La corrección posterior pasó 300 entradas y salidas
con señal exclusiva simulada y esas opciones desactivadas
(`%TEMP%\opencode\validar-rust-20261224-115714-259`).

### Candidato corregido, `a681b45`

Compilado desde una exportación limpia en
`%TEMP%\opencode\v15\candidato-final`, sin herramientas elevadas.
Pasó la comprobación de `asInvoker`, `PerMonitorV2`, VERSIONINFO
3.7.0.0 y ausencia de `MACDOCK_TEST_` y `PERF_TEST` en ASCII y
UTF-16LE. El análisis estático de los ZIP y de los EXE extraídos
no registró detecciones nuevas; los tres EXE extraídos tienen la
misma huella que el original.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `5D94AA2CD39E9C71377FC11E707E70909F6D5D17F47735AE26F31447F189F7ED` |
| `MacDock-Portable.zip` | `A7EB84EBD755D362434529CC66F45F0B5DE45D9AE7835F0FF02F56201FA87E09` |
| `MacDock-Instalador.zip` | `CBB0F6CA0BDC342E9B927C933854E4A94B3A8B39A01A4B010B08EEB1301B3B50` |

**PASS:** 382 unitarias en cada suite, Ajustes + Isla (300 rondas,
300 reentradas simuladas, máximo 66,332 ms), Isla (300), 60×12
ciclos normales y 60×12 con carga CPU/GDI sintética. Evidencia en
`%TEMP%\opencode\v15\cierre-*.txt`.

**PASS, matriz optimizada de la revisión corregida:** 108 pasadas y
54 controles de reposo con cero diferencias. Capturas y deltas en
`%TEMP%\opencode\validar-rust-20261224-151504-279`. p95 en ms:

| Escala | Cristal | Automática | Rápida |
|---:|---|---|---|
| 100 % | Static | 6,27 / 6,54 / 6,76 | 6,11 / 6,76 / 6,41 |
| 100 % | Frosted | 6,85 / 6,41 / 6,82 | 8,43 / 6,23 / 7,24 |
| 100 % | Live | 7,14 / 6,87 / 7,04 | 7,30 / 6,77 / 5,87 |
| 125 % | Static | 8,43 / 8,40 / 8,45 | 7,07 / 7,23 / 7,02 |
| 125 % | Frosted | 8,55 / 8,62 / 8,53 | 7,46 / 7,42 / 7,53 |
| 125 % | Live | 9,60 / 8,25 / 8,49 | 7,54 / 7,09 / 7,06 |
| 150 % | Static | 8,49 / 7,97 / 8,31 | 8,29 / 8,95 / 7,99 |
| 150 % | Frosted | 8,33 / 8,28 / 8,46 | 8,29 / 8,96 / 8,28 |
| 150 % | Live | 11,18 / 8,44 / 8,32 | 10,30 / 8,15 / 8,34 |
| 200 % | Static | 10,48 / 10,50 / 10,67 | 10,78 / 10,63 / 10,60 |
| 200 % | Frosted | 10,82 / 11,56 / 10,73 | 11,24 / 13,01 / 10,82 |
| 200 % | Live | 10,82 / 11,21 / 13,59 | 11,44 / 10,97 / 10,68 |

**NO VERIFICADA, reposo del candidato corregido:** la comprobación
de GSMTC indicó reproducción activa antes de medir COMPLETO.
El respaldo de publicación no aplica a una puerta sin verificar.

- **PASS, lupa Static con Modo juego y carga CPU/GDI sintética:** 36
  pasadas, p95 máximo 11,3993 ms en Rápida y 11,3991 ms en Automática.
  La ventana de carga produjo 15 787 fotogramas. Evidencia:
  `%TEMP%\opencode\validar-rust-20261224-152844-435`.
- **PASS, portable corregido extraído:** 321 ciclos por ventana
  (Ajustes, Lanzador y Spotlight) en 1 812,31 s y salida 0. También
  salieron con código 0 los dos EXE de mantenimiento en seco.
  Evidencia: `%TEMP%\opencode\v15\candidato-final\pruebas-independientes-20261224-152843-815`.
- **NO VERIFICADA:** cobertura de reentrada de 300 rondas por cada
  ventana; contadores de ganchos y temporizadores con integración
  real, restauración en menos de dos segundos y coste del candidato
  corregido en reposo bajo carga. La CPU de 0,00097 % y 8,72 MiB
  en Modo juego corresponden al primer candidato.
- **PASS, guardas de salida:** 39/39 fuentes C# idénticas; 10 de
  los 14 DetectionID autorizados todavía visibles, cuatro históricos
  ausentes y cero identificadores nuevos. Los documentos y las
  evidencias de ambos candidatos permanecen en TEMP.

**Decisión: no publicado.** Las puertas de reposo y la cobertura
indicada siguen sin verificar. `dist-rust` y `Releases-rust` no
se modificaron.

## Ronda v16

### Pendientes del candidato v15 (`a681b45`)

Se mide el EXE extraído del ZIP portable, SHA-256
`5D94AA2CD39E9C71377FC11E707E70909F6D5D17F47735AE26F31447F189F7ED`.
Cada ejecución pasó el escaneo estático por ruta exacta. No hubo
reproducción activa en los registros GSMTC de inicio y fin.

| Perfil | Pasada | Private (MiB) | CPU del equipo (%) | Segundos |
|---|---:|---:|---:|---:|
| BASE | 1 | 8,895 | 0,00000 | 203,97 |
| BASE | 2 | 9,130 | 0,00403 | 193,66 |
| BASE | 3 | 8,990 | 0,00303 | 193,58 |
| COMPLETO | 1 | 13,190 | 0,04148 | 193,05 |
| COMPLETO | 2 | 12,830 | 0,03789 | 201,02 |
| COMPLETO | 3 | 12,630 | 0,04955 | 193,16 |

Evidencia: `%TEMP%\opencode\v16\v15-BASE-{1,2,3}` y
`%TEMP%\opencode\v16\v15-COMPLETO-{1,2,3}`. **BASE: FAIL**
por el requisito exacto de CPU cero; las tres ventanas cumplieron
el límite de memoria. **COMPLETO: PASS** para memoria y CPU.
La guarda de despertares usa el arnés instrumentado y no se midió
en estas seis ejecuciones del EXE de distribución.

**E13: NO VERIFICADA** la identidad del mensaje histórico. Se
confirmó que el préstamo se tomaba antes de examinar el mensaje,
y se identificaron las rutas síncronas de captura y activación.
Véase [el informe forense](RUST-FORENSE-V14.md#comprobación-de-v16).

- **PASS, reentrada sintética:** 300 rondas por HWND de prueba
  para Ajustes, Lanzador, ambos Centros, Finder, Spotlight,
  Quick Look, Isla, MenuBar, volumen general y por aplicación,
  Periféricos, reproductor, widgets y menú contextual. El proceso
  terminó sin pánico. Cada ronda verifica el despacho compartido
  ocupado; no vuelve a ejecutar las notificaciones ficticias
  de foco y captura. Evidencia:
  `%TEMP%\opencode\validar-rust-20261224-164901-911`.
- **PASS, CPU de Modo juego en el portable:** 0,000 % en 193,67 s
  con 14 300 fotogramas de carga sintética CPU/GDI. Private:
  9,110 MiB frente a una mediana BASE de 8,990 (+0,120 MiB,
  dentro del ruido de ±1,5 MiB). No se acredita que Private sea
  estrictamente menor o igual. Evidencia:
  `%TEMP%\opencode\v16\a-restante-20261224-164437-470`.
- **PASS, arnés de integración de Modo juego:** 300 transiciones,
  27,964 ms de latencia máxima medida al restaurar. Se restauró
  el modo de cristal y volvió el temporizador de reloj; había
  uno antes, cero durante y uno después. Cero ganchos de bajo
  nivel durante la prueba; **NO VERIFICADA** la reinstalación
  de ganchos preexistentes porque la prueba no instala ganchos
  globales. Juegos reales, antitrampas, pantalla exclusiva real
  y VRR siguen **NO VERIFICADOS**. Evidencia:
  `%TEMP%\opencode\validar-rust-20261224-164827-067`.

### Lanzador

**B2, medición de partida:** en seis aperturas con datos de prueba
nuevos, la ventana se creó en 0–1 ms, el esqueleto se presentó en
17–20 ms, los nombres en 322–341 ms y los primeros iconos en
621–737 ms. El arnés de partida mide el primer lote, no el
instante en que se completa la página. El catálogo llega del
trabajador antes de que el dibujo pueda encolar los iconos.
Evidencia: `%TEMP%\opencode\validar-rust-20261224-165415-373`.

**B2, caché en disco del Lanzador (medido):** con datos de prueba
nuevos en seis combinaciones 100/125/150 % × claro/oscuro, la
ejecución en frío presentó el esqueleto en 27–32 ms, el catálogo en
824–858 ms, los primeros iconos en 842–858 ms y todos los iconos
visibles en 1 116–1 187 ms; el primer fotograma tuvo 0 nombres y
0 iconos. La segunda apertura con la misma carpeta de datos presentó
97 nombres y 10–12 de 18 iconos ya almacenados en el primer
fotograma, pero tardó 120–181 ms en crear la ventana y 144–211 ms
en presentarla. **NO CUMPLE** el objetivo de ≤100 ms con nombres e
iconos cálidos en el primer fotograma; sí cumple el esqueleto frío
≤32 ms. El trabajador de iconos baja la prioridad del hilo, calienta
primero los iconos visibles y luego páginas vecinas, y en Modo juego
solo lee la caché sin escribir. La caché de catálogo incluye
idioma de interfaz y huella de modificación de accesos directos y
carpetas; la de iconos se indexa por ruta, sello de acceso directo
o carpeta de paquete, tamaño y DPI. Evidencia:
`%TEMP%\opencode\validar-rust-20261224-171718-072`; 211 pruebas
unitarias de `macdock-app` con arnés en
`%TEMP%\opencode\v16\b2-unitarias3.txt`.
**NO VERIFICADO:** invalidación en un escritorio real tras instalar
o desinstalar una aplicación mientras el proceso sigue vivo, y
tiempo de apertura cálida con todas las páginas ya en disco.

**B3, PASS en el arnés:** 210 pruebas de `macdock-app` y matriz
del Lanzador a 100/125/150 %, claro y oscuro. El proveedor falso
comprueba nombre visible, búsqueda por nombre de archivo,
reutilización por idioma e invalidación por cambios del acceso
directo. Evidencia: `%TEMP%\opencode\validar-rust-20261224-165710-622`
y `%TEMP%\opencode\validar-rust-20261224-165749-801`.
**NO VERIFICADA:** comparación en escritorios reales con Windows
configurado en dos idiomas.

### Utilidades del Dock (B1)

**PASS en pruebas unitarias y de arnés:** la barra superior activa sigue
sin añadir ningún elemento; al apagarla se añaden solo `^` («Mostrar
iconos ocultos») e Idioma del teclado tras el separador existente y
antes del reloj, con los ajustes `MostrarIconosOcultos` e
`IdiomaTeclado` (activos por defecto, persistidos y con interruptor en
Ajustes). El idioma se oculta con menos de dos distribuciones instaladas
y muestra la abreviatura y el nombre localizado de la distribución del
hilo de la ventana en primer plano; el botón abre el menú de
distribuciones con la actual marcada y publica
`WM_INPUTLANGCHANGEREQUEST` a la ventana que tenía el primer plano al
abrir el menú. El menú admite teclado (flechas, Inicio, Fin, Intro y
Esc) y ambos elementos usan las ranuras, el cristal, el resaltado y la
tipografía existentes. Todo se detiene en Modo juego. Proveedores
falsos en la sonda `UtilidadesDock`
(`%TEMP%\opencode\validar-rust-20261224-173601-890\MACDOCK_TEST_DOCK_UTILS\b1-utilidades.txt`,
resultado PASS, teclas sintéticas 0) y 217 pruebas unitarias de
`macdock-app` con arnés (`%TEMP%\opencode\v16\b1-unitarias2.txt`).
**NO VERIFICADO:** el desbordamiento nativo real (`^` muestra y enfoca
la ventana oculta `TopLevelWindowForOverflowXamlIsland` o
`NotifyIconOverflowWindow`), el cambio real de distribución y el
idioma de una ventana de otro proceso en un escritorio real; la prueba
usa proveedores falsos y no sintetiza teclas.
### Centro de Control (B4)

- **PASS**: 218 unitarias de `macdock-app` con arnés. Defender escaneó el ejecutable de pruebas por ruta exacta; la comparación antes y después no encontró ID nuevos. Registro: `%TEMP%\opencode\v16\b4-unitarias.txt`.
- **PASS fuera de pantalla**: Cápsulas claro y oscuro a 100/125/150/200 %, tarjeta de Aplicaciones y desplazamiento de filas cuando no caben todas. A 200 % y con área de trabajo de 1920 × 1040 px se comprobó que los controles inferiores caben y que Tab entra y sale del mezclador. El backend simulado recibió brillo mínimo de 10 %, volumen cero con silencio y recuperación al 50 %, sin escribir en dispositivos reales.
- **NO VERIFICADA**: revisión visual interactiva en escritorio, transporte multimedia con una aplicación externa, cambios de brillo, audio y radios reales. Las pruebas de B4 no los accionaron.

### Acceso a Ajustes (B5)

- **PASS**: 219 unitarias con arnés (`%TEMP%\opencode\v16\b5-unitarias.txt`), con escaneo Defender por ruta exacta y sin ID nuevos. La prueba comprueba el área de clic y el recorrido por Tab en ambos Centros a 100/125/150/200 %. El test del pie del Lanzador comprueba separación entre Bloquear, Ajustes y Energía.
- **NO VERIFICADA**: activación interactiva por clic, Enter y Espacio y traspaso de foco hasta la instancia de Ajustes en escritorio. Las pruebas unitarias de geometría y foco lógico no prueban esa secuencia.

### Movimiento de paneles (B6)

- **PASS en el banco fuera de pantalla**: p95 de envío de una superficie en capa ya dibujada a 100/125/150/200 %: **0,143 / 0,173 / 0,237 / 0,676 ms** (1 440 envíos por escala). Registro `anim-fuera-frames.txt` en `%TEMP%\opencode\validar-rust-20261224-203052-767`; mide el envío a Win32, no la presentación física de DWM ni la pintura de cada panel. El arnés pasó el escaneo por ruta con SHA-256 `6622E1F4971E60310672E1E72192056EF24C33661D979B2216E18D797D6C515D`.
- **NO VERIFICADA**: animación visible, foco y p95 individual en escritorio. La inversión del movimiento está conectada al retarget del volumen por aplicación y al botón propio de bandeja. El Centro, Lanzador, Finder y Spotlight pueden empezar a cerrar desde una apertura parcial; reabrir el mismo panel durante su desaparición no invierte esa instancia. La apariencia del cuadro de bandeja de Explorer queda fuera del alcance de las pruebas.

### Campaña de ventanas (C)

- **PASS parcial**: 260 ciclos completados de Lanzador, Centro clásico, Ajustes, Finder y Spotlight. La evidencia contiene 60 muestras de recursos después del ciclo 200 para cada uno. Quick Look completó 158 ciclos; periféricos, Cápsulas y el resto de la secuencia no llegaron a verificarse en esta prueba.
- **NO VERIFICADA como campaña completa**: `Ciclos -CiclosPorVentana 260` se interrumpió al perder el escritorio de entrada. La guarda registró el incidente y no ordenó cerrar el objetivo. Evidencia: `%TEMP%\opencode\validar-rust-20261224-203348-217` y `%TEMP%\opencode\v16\c-ciclos-260.txt`.
- **PASS**: `Ciclos -CiclosPorVentana 60 -Reentrada`, 0 fallos; 60 instancias verificadas por ventana principal, 120 en Centro (dos estilos), y 300 entradas al despachador por cada una de las 15 clases. Se registraron también ciclos de isla, widget, reproductor y selector. Evidencia: `%TEMP%\opencode\validar-rust-20261224-211707-435`.
- **PASS**: `IslaCiclos`, 300 ciclos. Informe del arnés en `%TEMP%\opencode\v16\c-isla-300.txt`.
- Pendientes de recursos parciales tras 200 aperturas: GDI y USER 0/ciclo en las cinco ventanas completadas; handles entre −0,00328 y +0,00322/ciclo. Valores por ventana y Private Bytes en `%TEMP%\opencode\v16\c-pendientes-partiales.csv`.

### Puertas del candidato (D)

- **PASS**: `cargo fmt --all --check` y Clippy de workspace con y sin `test-harness` (`--all-targets -D warnings`). **393 unitarias por configuración**, con escaneo por ruta; registros `d-suite-sin-arnes.txt` y `d-suite-con-arnes.txt` en `%TEMP%\opencode\v16`.
- **PASS estático**: `%TEMP%\opencode\v16\candidato-final`, fuente `dd658145860603c2c4f06c6afeb2b955fc1b42be`; EXE x64 GUI, `asInvoker`, `PerMonitorV2`, VERSIONINFO 3.7.0.0 y sin `MACDOCK_TEST_` o `PERF_TEST_` en ASCII ni en UTF-16LE. Los ZIP se cotejaron entrada a entrada; los EXE sueltos y extraídos pasaron Defender por ruta. Manifiesto de hashes `SHA256SUMS.txt`.
- **PASS**: humo sobre el portable extraído; abrió Ajustes, Lanzador y Spotlight, y cerró con código 0 (`%TEMP%\opencode\v16\humo-candidato\humo.csv`).
- **PASS BASE** / **FAIL COMPLETO**: tres ventanas de al menos 193 s por perfil, sin reproducción externa activa. BASE 9,280–9,350 MiB / 0,000 % de CPU. COMPLETO 15,890–16,420 MiB / 0,14906–0,16433 %. Detalle por proceso en `RUST-MEMORIA.md`.
- **PASS**: cristal del Lanzador, Centro y selector de volumen en los tres perfiles (`%TEMP%\opencode\validar-rust-20261224-214620-926`). Lupa en arnés optimizado: 108 casos (3 pasadas × 4 escalas × 3 modos × 3 calidades). p95 máximo por calidad: Exacta **17,470 ms**, Rápida **10,410 ms**, Automática **11,082 ms**. Rápida y Automática quedaron por debajo de 16,7 ms en todos los casos. En Static con Modo juego, 12 casos: máximos respectivos **15,936 / 9,438 / 9,557 ms**. Matriz completa: `%TEMP%\opencode\v16\lupa-v16.csv`. El banco de lupa se hizo con arnés; no mide el EXE portable sin arnés ni una GPU con un juego real.
- **PASS**: Modo juego forzado en el portable, con carga GDI/CPU separada (14 967 fotogramas), **9,285 MiB / 0,000 % de CPU / 204,09 s**. El valor de Private no superó la mediana BASE de 9,295 MiB; la separación de 0,010 MiB está dentro del ruido y no acredita una reducción. La sonda de restauración del arnés dio **31,932 ms** como máximo, temporizadores del reloj `(1,1) → (0,0) → (1,1)` y cero ganchos durante Modo juego. Evidencia: `%TEMP%\opencode\v16\d-reposo-juego.txt` y `%TEMP%\opencode\validar-rust-20261224-214736-178`.
- **PASS**: instalador y desinstalador extraídos, ambos `--dry-run` con salida 0, y pruebas unitarias del backend aislado. Inicio de sesión real, cambios de registro y la instalación/desinstalación real: **NO VERIFICADOS**.
- **PASS**: Interaction del portable extraído durante 30 minutos. 101 aperturas y cierres por ventana, en orden aleatorio (Ajustes, Lanzador y Spotlight; 303 en total). Última muestra a los **1 810,79 s**: 13 664 256 B privados, 466 handles, 49 GDI, 20 USER. Cierre normal con código 0. Evidencia: `%TEMP%\opencode\v16\interaccion-candidato\humo.csv`.
- **NO VERIFICADA**: revisión visual y accesibilidad con hardware/DPI reales, todos los efectos de cada opción de Ajustes en escritorio, conmutación de radios y salida de audio, los permisos de Explorer y juegos reales. B2 sigue en **FAIL** de tiempo cálido. No se publicaron binarios en `dist-rust\` ni `Releases-rust\`.
- **Guardas finales**: 10 ID observados tanto al entrar como al salir, de 14 admitidos, cero nuevos. Los 39 archivos C# coinciden con el SHA-256 de entrada y con `..\mac-os-main\src`. Se volvieron a comprobar los hashes del candidato tras retirar sus duplicados. Registros `defender-salida.json` y `csharp-salida.csv` en `%TEMP%\opencode\v16`.

## Ronda v17

| Función o puerta | Estado | Evidencia y alcance |
|---|---|---|
| Reposo BASE y COMPLETO; bisección de v16 | **NO VERIFICADA** | Diez releases históricos compilados desde Git (`v17\serie-release-limpia\binarios.csv`). El primer arnés optimizado, `a681b45`, pasó el escaneo estático y obtuvo primer plano. Se descartó antes de medir porque el puntero estaba en el área que activa la lupa. La lectura posterior seguía a 97 px del borde inferior. No se reprodujeron el exceso ni su causa. |
| Bordes de Clásico y Cápsulas | **PASS en DIB** | A 100/125/150/200 %, claro/oscuro y tres fondos de prueba, había en total 15 696 píxeles pintados fuera del contorno (tolerancia de 1,5 px). Con la máscara quedan 0 de 48 casos. `validar-rust-20261225-104202-944\MACDOCK_TEST_CENTER_CORNERS\centro-esquinas.csv`. El compositor, la textura real y las demás ventanas no se acreditan con esta sonda. |
| Reapertura de Centro, Lanzador, Finder, Spotlight, Aplicaciones y Periféricos | **PASS de instancia** | 18 aperturas, tres demoras de cierre (30/80/130 ms) por ventana, mismo HWND y contenido visible después de reabrir. `validar-rust-20261225-104853-202\MACDOCK_TEST_PANEL_REVERSALS\reversiones.csv`. El arnés habilita el movimiento en su proceso. No sintetiza ratón ni teclado. La sonda no mide el p95 por ventana ni certifica todos los fotogramas intermedios. |
| Ciclos y reentrada | **PASS, 60 ciclos** | Cero fallos en los ciclos de ventana. 300 entradas síncronas al despachador por cada una de 15 clases. Es una prueba del despachador ocupado, no 300 ejecuciones de cada acción de hardware. `validar-rust-20261225-110427-303`, arnés `A4B3AEA4…2EE0B3`. |
| Clásico: brillo, sonido, conexión, multimedia y pie | **PASS de modelo; NO VERIFICADA en hardware** | El ajuste de brillo, el nivel y el silencio pasan por pruebas con destino falso; geometría y foco se comprueban a varias escalas. Los cambios reales de radio, salida de audio y reproducción requieren verificación independiente. |
| Volumen por aplicación | **PASS de agrupación y reversión en arnés** | El pico agregado toma el máximo de los PID de esa fila. El hardware WASAPI, el pico de una sesión real y la escucha de un dispositivo concreto siguen **NO VERIFICADOS**. |
| Periféricos | **PASS de estado y reversión en arnés** | Alias, ocultación, porcentaje, obsolescencia, desconexión y selección se prueban con entradas preparadas. La recepción de eventos de un periférico real y su tiempo de refresco siguen **NO VERIFICADOS**. |
| Ajustes, opciones configurables | **PASS de persistencia unitaria** | `all_controls_are_wired_and_no_numeric_slider_for_choices` recorre cada interruptor, deslizador, elección y campo de texto de la configuración de prueba. Comprueba cambio y vuelta desde el INI. `Windows y energía`, inicio y restauración usan pruebas de backend aisladas. No se ha acreditado toda la aplicación en caliente ni todos los botones desde escritorio. |
| Lecturas de Windows | **PASS parcial** | El plan activo coincidió con `powercfg`, el panel marcó 33 % como WMI y la batería 100 % como `Win32_Battery`. La primera comparación de batería falló por el paréntesis de la tupla en el comparador; se corrigió la sonda. Audio, salidas y radios se leyeron sin escritura, pero su cotejo independiente queda **NO VERIFICADO**. `validar-rust-20261225-111421-410`. |
| Dock, barra, Isla, Finder, Spotlight, Quick Look, widgets, reproductor, menús e instalador | **PASS de suites unitarias; NO VERIFICADA la matriz de escritorio completa** | Las suites cubren los modelos y sus proveedores falsos. Para límites de hardware y pasos manuales, véase `RUST-VERIFICACION-MANUAL.md`. |
| Candidato y ambos ZIP | **PASS estático** | Fuente `7ee69d9`, EXE x64 GUI, versión 3.7.0.0, `asInvoker` y `PerMonitorV2`. Sin cadenas de arnés en ASCII ni UTF-16LE. SHA-256 verificado para cada entrada y escaneo por ruta del EXE suelto y de los tres EXE extraídos. Paquetes y `SHA256SUMS.txt` en `v17\candidato-final`. |
| Instalador y desinstalador | **PASS en seco** | Los dos EXE extraídos y escaneados por ruta completaron `--dry-run` con salida 0. Evidencia: `v17\instaladores-en-seco.csv`. Instalación y desinstalación reales **NO VERIFICADAS**. |
| Publicación | **BLOQUEADA** | No hay datos válidos de reposo v17 para certificar BASE, COMPLETO ni la excepción de memoria. No se promovió ningún archivo a `dist-rust\` ni a `Releases-rust\`. |

Rutas de evidencia relativas a `%TEMP%\opencode`. Las comprobaciones
unitarias arrojaron 395 pruebas por configuración y 0 fallos en
`v17\unitarias-candidato-arnes.txt` y `v17\unitarias-candidato-sin-arnes.txt`.
`cargo fmt --all --check` y Clippy con `-D warnings` pasaron en ambas
configuraciones. El SHA-256 del ejecutable candidato es
`DEA1B44351486CA6317D58AAE52015601E6A88CCC24B06AA49DAC63B08E8D87F`.
La matriz de lupa, la campaña de 320 ciclos por ventana y la prueba larga
del portable se registran aparte; el resultado estático no las sustituye.

Las ocho [capturas de Clásico](capturas-ronda) muestran Static,
claro y oscuro a 100/150 %. Son lecturas del DIB de prueba. En la
primera comparación se detectó además que «Pantalla (Monitor)» se
solapaba con el porcentaje; se acortó la etiqueta a «Brillo».

#### Lanzador: primera medición después de sacar la caché del hilo de UI

30 aperturas por estado, mismos datos entre cada pareja fría/cálida.
Milisegundos, mediana / p95. Serie `validar-rust-20261225-105902-683`,
resumen en `v17\lanzador-fases.csv`.

| Fase | Frío | Cálido |
|---|---:|---:|
| Creación | 0 / 1 | 0 / 1 |
| Esqueleto | 17 / 18 | 17 / 18 |
| Catálogo | 807,5 / 926 | 83 / 84 |
| Primeros resultados | 815,5 / 935 | 92,5 / 97 |
| Primer icono | 831,5 / 951 | 519,5 / 602 |
| Página de iconos completa | 1 108 / 1 230 | 779 / 904 |

El primer fotograma cálido mostró el esqueleto. Los nombres llegaron
antes de 100 ms en las 30 aperturas; los iconos seguían pendientes.
El catálogo de actualización quedaba por delante de los iconos visibles
en el trabajador compartido. Se cambió el orden de esa cola y se añadió
un aviso por mensaje al terminar el catálogo.

#### Lanzador: comprobación del orden de la cola

Otras 30 parejas, `validar-rust-20261225-111058-085`; referencia en
`v17\lanzador-fases-candidato.csv`.

| Fase | Frío, mediana / p95 (ms) | Cálido, mediana / p95 (ms) |
|---|---:|---:|
| Creación | 0 / 1 | 0 / 1 |
| Esqueleto | 17 / 19 | 17 / 18 |
| Catálogo | 803 / 957 | 44 / 51 |
| Primeros resultados | 812 / 965 | 52 / 58 |
| Primer icono | 828 / 981 | 64 / 71 |
| Página de iconos completa | 1 106,5 / 1 258 | 339 / 355 |

En caliente el primer icono llegó en ≤72 ms en las 30 aperturas.
La página completa sigue por encima de 100 ms. La última matriz de
esquinas volvió a dejar 0 píxeles fuera de la máscara en los 48 casos;
las cuatro imágenes «con máscara» corresponden a esta segunda sonda,
`validar-rust-20261225-111446-763`.

La primera limpieza devolvió 1 385 025 536 bytes libres y retiró
1 395 556 129 bytes de datos regenerables. El intento largo se había
interrumpido porque PowerShell trató un aviso de Cargo como un error.
Se cambió el lanzador de la campaña para separar la salida del código
de retorno.

#### Campaña larga

| Caso | Estado | Evidencia |
|---|---|---|
| Isla | **PASS** | 300 ciclos, `validar-rust-20261225-111951-128`. |
| Cristal de paneles en escritorio | **NO VERIFICADA** | El arnés heredado `CristalPaneles` terminó, pero su fase de hover publica `WM_MOUSEMOVE` simulado a las ventanas propias. Se excluye ese resultado de las puertas de v17. La matriz de esquinas en DIB se ejecutó por separado sin esos mensajes. |
| Modo juego | **PASS en arnés** | Restauración máxima de 25,272 ms, temporizadores `(1,1) → (0,0) → (1,1)` y cero ganchos durante Modo juego. `validar-rust-20261225-112638-170`. Juegos reales: **NO VERIFICADOS**. |
| Lupa en Modo juego | **PASS** | 12 casos Static. p95 máximo Exacta/Rápida/Automática: 14,777 / 10,240 / 9,923 ms. `validar-rust-20261225-112712-144`. |
| Lupa general, serie inicial | **FAIL de paridad en reposo** | 86 de 108 casos. Rápida y Automática dieron p95 máximos de 10,365 y 10,768 ms. El caso 125 % Frosted, Rápida, tercera pasada, tuvo p95 de 7,161 ms y un delta de reposo de 311 píxeles. Los contadores de captura durante el barrido fueron cero. El origen del delta no está identificado. `validar-rust-20261225-113056-420`. |
| Lupa general, serie consolidada | **PASS de tiempo; el delta inicial no se reprodujo** | 108 de 108 casos. p95 máximo Exacta/Rápida/Automática: 15,822 / 11,752 / 11,436 ms. La única repetición del caso con delta dio 0 píxeles distintos y p95 de 7,695 ms. Se conserva el fallo inicial; no se le atribuye una causa. `validar-rust-20261225-122817-622` y `v17\lupa-v17-consolidada.csv`. |
| Ciclos largos | **PASS de apertura y cierre** | 320 aperturas por perfil, 260 de calentamiento y 60 muestras, cero fallos, nueve perfiles principales completos. Handles y USER sin aumento al final de las fases principales. GDI en Cápsulas osciló entre 49 y 52; volvió a 49 entre picos y en la fase siguiente. Finder osciló entre 9,86 y 13,42 MiB, sin crecimiento sostenido. `validar-rust-20261225-114003-734` y `v17\pendientes-320.csv`. |
| Portable extraído | **PASS en diagnóstico aislado** | 1 800,76 s y 101 aperturas por ventana de Ajustes, Lanzador y Spotlight, cierre con salida 0. Última muestra: 14 323 712 B privados, 579 handles, 50 GDI, 20 USER. No es una medición de reposo. `v17\interaccion-candidato\humo.csv`. |

La segunda y tercera limpieza recuperaron 725 516 288 y 481 587 200
bytes libres respectivamente. En total, los tres intervalos de borrado
liberaron 2 592 129 024 bytes. Se retiraron 2 105 618 749 B de
`target-v17`, 353 822 913 B de `Cargo\registry\src` y 162 701 007 B de
las exportaciones y copias extraídas, contando lo regenerado entre
pruebas. Frente a la entrada de la ronda quedaron 94 003 200 B menos
libres; no hubo ganancia neta de espacio. El detalle por carpeta está en
`v17\{primera-,segunda-,}limpieza-v17.csv`. Se conservaron los paquetes,
`SHA256SUMS.txt` y las evidencias. A la salida: 39/39 SHA-256 de C#
idénticos, hashes del candidato confirmados, 10 identificadores
observados de 14 admitidos y ninguno nuevo en Defender.

El inventario de almacenamiento no encontró `target` en ninguno de los
dos proyectos de OneDrive. Conserva la caché de descargas de Cargo y
las toolchains. Quedan bajo control del usuario «Liberar espacio» de
OneDrive, el Sensor de almacenamiento de Windows y la Papelera.

## Ronda v18

| Área o puerta | Estado | Evidencia y alcance |
|---|---|---|
| Reposo válido intercalado (`v15`/`v16`/`v17`) | **PASS** | 18/18 ventanas válidas de 181 s, **0 descartadas**, 0 detecciones nuevas de Defender. v17 `BASE`: 9,211 MiB / 0,00211 %. v17 `COMPLETO`: 12,211 MiB / 0,08849 %. Sin regresión de `COMPLETO`. Evidencia: `%TEMP%\opencode\v18\reposo\resultados.csv`. |
| Lanzador — paquete secuencial (`4533159`) | **PASS unitario; tiempo cálido NO VERIFICADO** | Nuevo `pack-{size}.bin` con prueba de ida/vuelta e invalidación por huella, idioma, tamaño y `show_system_tools`. La medición de 30 parejas frías/cálidas por escala (100/125/150 %) queda pendiente de reejecución con el arnés. |
| Iconos ocultos `^` y bandeja MenuBar (`af30751`) | **PASS unitario + prueba real parcial** | `tray_uia::tests` y `dock_utilities::tests::overflow_position_*` superados. En escritorio real Windows 11 Build `26300.10251`, `InvokePattern::Invoke()` sobre `DesktopWindowContentBridge → SystemTrayIcon («Mostrar iconos ocultos»)` abrió y cerró `TopLevelWindowForOverflowXamlIsland` (`193×93 px`, PID de `explorer.exe`). En la primera apertura en frío la creación de la isla XAML puede superar 1,5 s. |
| `cargo fmt`, `clippy -D warnings` y suites unitarias | **PASS** | Formato limpio; Clippy con `-D warnings` en configuración predeterminada y con `test-harness`; **397 passed, 0 failed**. |
| Metadatos, ZIP y Defender | **PASS** | `MacDock.exe` (`2 071 552 B`, SHA-256 `8062DA1F6D83A7638C7A137FD891D1292EA1BD1E3EB67ED5E9B237D262090AB6`): `asInvoker`, `PerMonitorV2`, `VERSIONINFO 3.7.0.0`, sin `MACDOCK_TEST_` ni `PERF_TEST` (ASCII/UTF-16LE). ZIPs cotejados por SHA-256. Escaneo estático de Defender: **0 amenazas**, 10/14 DetectionID históricos y **0 nuevos**. |
| Publicación en el proyecto | **PASS** | Copiado y verificado por SHA-256 en `dist-rust\MacDock.exe` y `Releases-rust\` (`MacDock.exe`, `MacDock-Portable.zip`, `MacDock-Instalador.zip`, `SHA256SUMS.txt`, `NOTAS-v18.md`). `Releases-rust\anteriores\` intacto. |
| Fuentes C# de referencia | **PASS** | 39/39 SHA-256 idénticos al inicio y al final. |
| Almacenamiento | **PASS (+5,76 MiB netos)** | Entrada 39 578 808 320 B → pico 38 673 518 592 B → salida 39 584 849 920 B (**911 331 328 B / 869,11 MiB recuperados** en limpieza). Inventario de solo lectura en `RUST-ALMACENAMIENTO.md`. |

## Ronda v19

### Referencia del Lanzador antes del cambio

Se midieron 180 parejas frío/cálido, 30 por combinación de escala y
tema, reutilizando los datos de cada pareja. Se usó un arnés optimizado
con la ruta de Lanzador de v18 (SHA-256 `C06B8E4BAFA104550F8564290CF900F898875559A5838BD3A59C3D32B867A603`).
En caliente, las 180 aperturas mostraron un esqueleto sin nombres ni
iconos en el primer fotograma. La página se completó en 50–54 ms de
mediana y 57–69 ms de p95. La espera era entre la primera presentación
y la entrega del catálogo y los iconos desde el trabajador.

| Escala y tema | Creación | Esqueleto | Catálogo | Nombres | Primer icono | Página completa |
|---|---:|---:|---:|---:|---:|---:|
| 100 % claro | 1/1 | 17/20 | 43/48 | 51/57 | 51/57 | 51/57 |
| 100 % oscuro | 0/1 | 16/19 | 42/49 | 50/60 | 50/60 | 50/60 |
| 125 % claro | 0/1 | 17/22 | 43/58 | 52/68 | 52/68 | 52/68 |
| 125 % oscuro | 0/1 | 17/21 | 43/53 | 52/64 | 52/64 | 52/64 |
| 150 % claro | 0/1 | 18,5/22 | 44/56 | 54/69 | 54/69 | 54/69 |
| 150 % oscuro | 0/1 | 18/21 | 44/47 | 54/57 | 54/57 | 54/57 |

Cada celda indica mediana/p95 en ms. También se guardaron las seis fases
en frío: `%TEMP%\opencode\v19\lanzador-antes-resumen.csv` y
`lanzador-antes-muestras.csv`.

### Lanzador después del cambio

Las 180 aperturas cálidas mostraron nombres y todos los iconos visibles
en el primer fotograma. El máximo individual fue 69 ms; la meta era
100 ms. En frío siguió apareciendo primero el esqueleto; su p95 fue
19–23 ms. Se mantuvo la reconciliación del catálogo en segundo plano.

| Escala y tema | Creación | Primer fotograma | Catálogo | Nombres | Primer icono | Página completa |
|---|---:|---:|---:|---:|---:|---:|
| 100 % claro | 0/1 | 46/57 | 24/34 | 46/57 | 46/57 | 46/57 |
| 100 % oscuro | 0/1 | 46,5/61 | 25/36 | 46,5/61 | 46,5/61 | 46,5/61 |
| 125 % claro | 0/1 | 47/68 | 24,5/39 | 47/68 | 47/68 | 47/68 |
| 125 % oscuro | 0/1 | 48/50 | 25/28 | 48/50 | 48/50 | 48/50 |
| 150 % claro | 0/1 | 49/60 | 25/30 | 49/60 | 49/60 | 49/60 |
| 150 % oscuro | 0/1 | 49/58 | 24,5/29 | 49/58 | 49/58 | 49/58 |

Evidencia de las seis fases en frío y en caliente:
`%TEMP%\opencode\v19\lanzador-despues-resumen.csv` y
`lanzador-despues-muestras.csv`. Altas y bajas verificadas con un `.lnk`
aislado y cambio de idioma mediante dobles. En los ciclos 261–320 del
Lanzador: pendiente de Private Bytes de 0 B/ciclo, 3 592 192 B en las
60 muestras, y 231 handles / 13 GDI / 19 USER al principio y al final.

### Bandeja y regresiones

- **Apertura real parcial.** En Windows 11, la selección por nombre
  abrió el desbordamiento en 68 ms (171 ms con el reaplicado). A
  120 DPI, el rectángulo pasó de `(1617,947)-(1810,1040)` a
  `(1021,887)-(1214,980)`, dentro de `(0,0)-(1920,1080)` y encima del
  ancla `(1117,990)`. Al cerrar, la búsqueda no conservó una coincidencia
  por nombre o ID. El arnés rechazó el respaldo geométrico y no intentó
  una segunda apertura. La ventana ya no estaba presente en la
  inspección posterior de solo lectura; el cierre por el mismo botón
  quedó **NO VERIFICADO**. Se añadieron nombres del estado abierto,
  comprobados con dobles. No se repitió la prueba real. Evidencia:
  `%TEMP%\opencode\validar-rust-20261225-153505-196`.
- **Arnés y unitarias.** Formato, Clippy `-D warnings`, 403 pruebas
  unitarias por configuración, 60 ciclos por ventana, 300 reentradas
  por escenario medido, 300 ciclos de Isla (tres transiciones por
  ciclo), esquinas, halo y hash Static, reversiones, ticks y modo Juego
  superados. La lupa completó
  108 casos; mayor p95 de la matriz: Exacta 16,46 ms, Rápida 10,71 ms,
  Automática 10,69 ms. Registros en `%TEMP%\opencode\v19\puertas.csv`.
- **Reposo BASE/COMPLETO NO VERIFICADO.** Dos precomprobaciones
  rechazaron el puntero fuera de la zona superior central. No se
  iniciaron ventanas de medición. Véase [RUST-MEMORIA.md](RUST-MEMORIA.md).

### Candidato revisado

Tras ampliar los nombres del chevron, Clippy volvió a pasar y las dos
suites dieron 403/403. En el primer intento de la suite predeterminada
falló `shell_returns_type_icons_without_a_source_file` con `None`; no
se reprodujo en el único reintento. Las pruebas de escritorio se
conservan con el alcance del arnés que se ejecutó. El EXE extraído del
portable revisado completó 1 806,50 s, 305 muestras y salida 0.
Registros en `%TEMP%\opencode\v19\revision-cierre`. La publicación
quedó retenida; los hashes están en [RUST-RELEASE.md](RUST-RELEASE.md).

**Guardas de salida:** 0 DetectionID nuevos de Defender (10 observados
de 14 admitidos), 39/39 SHA-256 de C# y 10/10 archivos de v18 publicados
idénticos. Se liberaron +188,61 MiB netos respecto a la entrada.

## Ronda v20

### Desbordamiento nativo

El arnés aislado de Windows 11 abrió, cerró, volvió a abrir y cerró con
el mismo controlador que usa el Dock. Apertura fría/cálida: 168/113 ms;
cierre: 35/26 ms. El cuadro pasó de `(1592,947)-(1835,1040)` a
`(1031,887)-(1274,980)`, con ancla `(1152,990)` y área de trabajo
`(0,0)-(1920,1080)`. El arnés registró selección por nombre y cierre por
identidad UIA redescubierta. El icono de prueba propio se retiró con
`NIM_DELETE`. Sin inyección de entrada.

Clippy de app/native con arnés y 274 unitarias superados; el doble del
controlador comprobó 300 rondas y descartó generaciones caducadas.
Registros: `%TEMP%\opencode\v20\bandeja-real.txt` y
`bandeja-unitarias-final.txt`. La prueba de escritorio cubrió el origen
Dock; MenuBar, Windows 10 y monitor secundario quedan pendientes en
escritorio. No se reinició Explorer.

### Finder y asociación de iconos

- Galería comparte rueda, selección visible, barra y hit-test con Lista.
  Se conservaron las cuatro vistas y las miniaturas cancelables. En
  contenido estrecho se mantienen las cinco columnas con ancho positivo.
- Búsqueda y listado comparten enumeración; se conserva la fila con
  metadatos incompletos y la búsqueda muestra el primer fallo sin perder
  los resultados parciales. Se ordena la generación que llega al final.
  Las pruebas distinguieron carpeta vacía, ruta ausente, ausencia de
  coincidencias y cancelación. OneDrive real sigue pendiente.
- Renombrado conserva el editor ante error y prohíbe reemplazar el
  destino incluso si aparece entre la validación y la operación. El
  caso de colisión preservó ambos contenidos; el caso Unicode se movió
  correctamente. El arnés de operaciones pasó copia, movimiento,
  renombrado y envío a la papelera en datos locales aislados.
- `shell_returns_type_icons_without_a_source_file` pasó aislado y
  falló en paralelo. El diagnóstico reprodujo `SHGetFileInfoW=1` con
  `HICON(0x0)` para `.txt`, antes de convertir con GDI+. La ruta nueva
  usa el icono genérico de Windows al faltar la asociación y el doble
  fuerza ese valor nulo. Después pasaron 284 unitarias de app, Finder
  y native. Se desconoce por qué Shell omitió el handle.
- El cambio final a `IFileOperation` con `FOFX_RECYCLEONDELETE` pasó
  el caso local de papelera. No se ensayó la eliminación en UNC,
  volúmenes extraíbles ni marcadores del usuario.

### Lanzador y ventanas

Se midieron 90 parejas con los mismos datos dentro de cada pareja:
15 por combinación, 30 por escala. **90/90** ciclos cálidos
presentaron nombres y todos los iconos visibles en el primer fotograma.
P95 por combinación, en ms:

| Escala y tema | Página cálida | Página fría |
|---|---:|---:|
| 100 % claro | 63 | 1289 |
| 100 % oscuro | 63 | 1267 |
| 125 % claro | 59 | 1223 |
| 125 % oscuro | 66 | 1241 |
| 150 % claro | 64 | 1352 |
| 150 % oscuro | 62 | 1226 |

El máximo cálido fue 66 ms. Se comprobó la invalidación por alta,
cambio, baja, idioma y tamaño, así como el rechazo de un paquete
truncado. No se instaló ni desinstaló ninguna aplicación para forzar
la enumeración MSIX. Evidencia:
`%TEMP%\opencode\v20\lanzador-resumen.csv` y `lanzador-muestras.csv`.

`Ciclos -Reentrada`: 60 ciclos por ventana central, 120 entre ambas
variantes del Centro, 300 reentradas en cada una de las 15 clases
del arnés y cero fallos. La regresión del Lanzador mantuvo
226 handles / 13 GDI / 19 USER al comienzo y al final; Private Bytes
osciló entre 3 297 280 y 3 813 376 B (pendiente +867 B/ciclo;
aproximadamente +0,05 MiB en 60 ciclos, dentro del ruido). El doble
de bandeja obtuvo sus 300 rondas por separado. Registros:
`%TEMP%\opencode\v20\ciclos-y-reentrada.txt` y
`lanzador-memoria.json`.

Formato y Clippy con y sin arnés pasaron. Las dos suites completas
del workspace terminaron con **409/409**. Registros:
`unitarias-normal.txt` y `unitarias-arnes.txt`.

### Vidrio, Isla y otros arneses

- Isla completó 300 ciclos de tres transiciones. Pasaron
  `TaskbarCreated`, `CentroEsquinas`, `ReversionPaneles`, `Ticks` y
  `ModoJuego`. Las unitarias cubrieron halo y hash Static.
- Lupa: 36 celdas (100/125/150/200 %, tres modos y tres calidades).
  Los máximos p95 de Rápida y Automática fueron 11,36 y 9,88 ms.
  Exacta pasó de 16,7 ms en dos celdas al 200 %: 17,88 y 16,76 ms.
  El único reintento dirigido dio 16,14 y 16,51 ms. Se conservan
  ambas medidas; no se cambió el dibujo. Evidencia:
  `%TEMP%\opencode\v20\lupa-resumen.csv` y `lupa-exacta-reintento.txt`.

### CoreMessaging

**ABIERTO.** El último evento local encontrado fue el 20/12/2026 a las
19:47:41, evento 1000 de `MacDock.exe` en `CoreMessaging.dll`.
El antecedente de Ajustes depende de la activación del HWND; eliminar
llamadas de foco no dio una corrección reproducible. Se revisaron los
préstamos reentrantes y las rutas de destrucción, y se conserva el
diagnóstico existente. Los resultados negativos del arnés no prueban
la ausencia del fallo fuera de él. Evidencia:
`%TEMP%\opencode\v20\coremessaging-eventos.json`.

### Portable y puerta de publicación

El EXE extraído del ZIP revisado conservó el mismo PID en ocho
segmentos de prueba: **1 829,01 s**, 144 aperturas de Ajustes, 143
del Lanzador y 136 de Spotlight, con cierre normal. Evidencia:
`%TEMP%\opencode\v20\soak\muestras.csv` y `soak-cierre.txt`.
El PE, los ZIP y los SHA-256 constan en
[RUST-RELEASE.md](RUST-RELEASE.md#v20-candidato-retenido).

No se publica: la comparación en reposo de BASE y COMPLETO quedó
sin ventanas válidas por una sesión SMTC ajena en reproducción. El
caso de bandeja real en esta ronda cubrió el Dock, no MenuBar.

La verificación de salida registró **0 DetectionID nuevos** (10
observados de 14 admitidos), los **39/39** SHA-256 de C# intactos y
los **10/10** de los archivos publicados de v18 intactos. La limpieza
dejó **+3,55 MiB netos** sobre la entrada. Véase
[RUST-ALMACENAMIENTO.md](RUST-ALMACENAMIENTO.md#ronda-v20).
