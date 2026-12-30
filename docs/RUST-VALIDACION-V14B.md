# Validación de MacDock Rust v14b

**Candidato temporal.** Fuente del binario: `1b61c75`. Compilación
GNU x64 desde `git archive` en `%TEMP%\opencode\v14\candidato-final`.
La edición pública se compiló sin `herramientas-elevadas` y sin arnés.
**No publicado:** BASE superó el máximo de 10 MiB en las tres mediciones.

## Incidente y verificación estática

- **PASS, línea base de entrada:** 11 de los 12 DetectionID históricos,
  los tres de E13 y ninguno adicional. El incidente y sus horas están
  en [RUST-FORENSE-V14.md](RUST-FORENSE-V14.md); la guía de revisión
  está en [RUST-DEFENDER.md](RUST-DEFENDER.md).
- **PASS, integridad C#:** 39/39 archivos idénticos a
  `..\mac-os-main\src`. Evidencia en `csharp-inicio.csv` y
  `csharp-salida.csv`, bajo `%TEMP%\opencode\v14`.
- **PASS, metadatos del EXE:** PE x64, `asInvoker`, `PerMonitorV2`,
  empresa/producto/descripción `MacDock`, versión `3.7.0.0`. No se
  encontraron `MACDOCK_TEST_` ni `PERF_TEST` en ASCII o UTF-16LE.
- **PASS, Defender estático:** los dos ZIP, el EXE principal y sus
  tres copias extraídas superaron el escaneo por ruta exacta.
  `escaneo-exe.csv` registra las rutas y huellas; los ejecutables
  extraídos coinciden con el binario principal.
- **PASS, compilación y unitarias:** `fmt --check`, Clippy con
  `-D warnings` con y sin funciones adicionales, y 377 pruebas por
  suite con y sin arnés. Evidencia: `unitarias-sin-arnes.txt` y
  `unitarias-con-arnes.txt` en `%TEMP%\opencode\v14`. Los 18 casos
  de halo y el hash Static de la suite pasaron.

| Artefacto | SHA-256 |
|---|---|
| `MacDock.exe` | `725D3A419346171D4336CD02662F57451CF78DD6646A79101BCBEAFB66CF44CE` |
| `MacDock-Portable.zip` | `897F6C8B3BFE2761247E067586BBCECDE6AF31558C941FEBF1B976375852851E` |
| `MacDock-Instalador.zip` | `6DFBEE1027D7EAD60AA927AAE142FBFF14106D216EF8AB185A988511C2ED585A` |

## Arnés de Ajustes e Isla

El arnés aislado abre las ventanas de producción y usa el mismo
camino que aplica los cambios desde Ajustes. Fuerza un mensaje
síncrono mientras el estado de Ajustes está prestado. Registra el
latido cada 10 rondas y mide cada ronda completa, incluida la
bomba modal. Los efectos de integración con el sistema se desactivan
en esta prueba; cambiar sus valores no acciona la barra ni el hardware.

- **PASS, Ajustes + Isla:** 300 rondas y 300 reentradas simuladas;
  máximo 130,130 ms (límite 200 ms). Evidencia:
  `%TEMP%\opencode\validar-rust-20261223-225710-241`.
- **PASS, Isla:** 300 ciclos en el arnés aislado. Evidencia:
  `%TEMP%\opencode\validar-rust-20261223-225814-141`.
- **NO VERIFICADA (sesión bloqueada), primer intento de 60×12:**
  la guarda detuvo la validación a las 23:03:25 de Tijuana.
  El registro parcial de `validar-rust-20261223-230222-141` contiene
  histogramas válidos hasta el ciclo 50 de Lanzador y Centro clásico.
  En Lanzador el único cambio entre 1 y 50 fue un `File` menos;
  Centro clásico quedó plano. Son datos parciales de v14b; no
  atribuyen el escalón histórico de v12.
- **PASS, 60×12 en el segundo intento:** sin fallos del arnés ni
  cierres `0xE0464645`. Evidencia:
  `%TEMP%\opencode\validar-rust-20261223-231006-057`.

## Primeras mediciones de lupa y despertares

- **FAIL, comparación en reposo:** la primera pasada Rápida/150 %/
  Static dio p95 de 12,276 ms y 12 917 píxeles distintos en reposo.
  En los tres fotogramas en movimiento hubo 33 856–38 306 píxeles
  distintos de 431 970, delta máximo de 128–161 y cero nuevos
  píxeles con RGB superior a alfa. El control Exacta/Exacta fue
  idéntico. Evidencia, incluidos nueve PNG:
  `%TEMP%\opencode\validar-rust-20261223-230723-281`.
- **FAIL, guarda de despertares de COMPLETO:** 1 013,65 / 998,05 /
  998,37 despertares por plazo por minuto (límite provisional: 600).
  Private mediano: 16,81 MiB, CPU mediana por muestra: 0,09 %.
  Esto no equivale a tres ejecuciones del release. Evidencia:
  `%TEMP%\opencode\validar-rust-20261223-231330-766\memoria-COMPLETO`.

La repetición en perfil de desarrollo completó las 108 pasadas,
con 54 comparaciones de reposo de cero píxeles distintos. El banco
ahora toma la muestra de reposo antes de usar el DIB de comparación
fuera de pantalla y sincroniza GDI+ antes de leer píxeles. Produjo
324 PNG. Rápida pasó las 36 pasadas (máximo 15,936 ms). Automática
superó 16,7 ms en tres pasadas al 200 %: Live 17,091 ms y Frosted
16,768 / 16,808 ms. La siguiente medición usa las mismas
optimizaciones que el release, sin cambiar el perfil del producto.
Evidencia: `%TEMP%\opencode\validar-rust-20261223-231918-182`.

La traza de COMPLETO confirmó que el cristal del Dock estaba
congelado en todos los despertares por plazo de las tres ventanas
(1 001 / 1 006 / 1 006). Hubo 896 / 928 / 923 plazos de 50 ms:
el Dock estaba comprobando si el puntero salía del área de la
lupa. Esas ventanas no caracterizan el reposo sin hover. El
muestreo ahora comprueba la posición del puntero y no modifica la
cadencia de la Isla. Evidencia:
`%TEMP%\opencode\validar-rust-20261223-233314-858\memoria-COMPLETO`.

**PASS, COMPLETO del arnés sin hover:** 485,32 / 196,09 / 194,17
despertares por plazo/minuto, CPU de la máquina 0,07059 % en
199,22 s y Private mediano de 17,04 MiB. Esto acredita la guarda
de despertares del arnés. Las tres ventanas del EXE distribuible
se miden aparte.

**PASS, lupa con perfil optimizado:** 108 pasadas (36 por modo).
Los máximos p95 fueron 18,888 ms en Exacta, 12,019 ms en Rápida
y 12,819 ms en Automática. Pasaron las 54 comparaciones de reposo;
se guardaron 324 PNG de Exacta, Rápida y diferencia al 150 % y
200 %. Matriz y deltas por imagen: `resumen-lupa.csv`, en
`%TEMP%\opencode\validar-rust-20261223-234306-405`.

Al 150 % cambiaron 33 749–38 306 de 431 970 píxeles por fotograma,
con delta máximo de 126–161; al 200 %, 47 053–50 002 de 591 360,
con delta máximo de 130–164. No aparecieron píxeles nuevos con
RGB superior a alfa. El hash Static y los 18 casos de halo se
validaron aparte en las unitarias.

## Portable extraído y decisión de publicación

Evidencia: `%TEMP%\opencode\v14\candidato-final\ejecucion-20261223-235827-140`.
Ambos ejecutables de mantenimiento salieron con código 0 en modo seco.
CPU porcentual de la máquina; memoria privada mediana de tres
ventanas de un minuto por prueba.

| Perfil | Pasada | Private (MiB) | CPU (%) | Duración (s) |
|---|---:|---:|---:|---:|
| BASE | 1 | 12,49 | 0,00000 | 207,27 |
| BASE | 2 | 12,51 | 0,00099 | 197,00 |
| BASE | 3 | 12,62 | 0,00000 | 205,09 |
| COMPLETO | 1 | 16,03 | 0,03069 | 197,30 |
| COMPLETO | 2 | 16,17 | 0,04268 | 196,80 |
| COMPLETO | 3 | 16,20 | 0,03375 | 196,77 |

- **FAIL, BASE:** las tres pasadas excedieron 10 MiB y la segunda
  tampoco quedó en 0,000 % de CPU. El `config.ini` de BASE coincide
  por SHA-256 con el de v12, que dio 9,08 MiB. La diferencia
  de 3,41–3,54 MiB se repitió; su causa exacta queda **NO VERIFICADA**.
- **PASS, COMPLETO:** las tres ventanas superaron 180 s y quedaron
  por debajo de 0,1 % de CPU. Los hilos propios reciben nombre en
  código; el trabajador más activo observado (140,625–156,25 ms)
  siguió sin descripción. Su función exacta queda **NO VERIFICADA**.
- **PASS, 30 minutos de uso aislado:** 305 aperturas y cierres de
  Ajustes, Lanzador y Spotlight por ventana, 1 806,39 s, salida 0.
  Después de la ronda 200 se observaron 584 handles, 52 GDI, 22 USER
  y un rango de Private de 16,42–17,63 MiB. Los contadores de handles,
  GDI y USER tuvieron pendiente cero en las rondas 201–260.
- **Recursos:** en Ajustes y Spotlight, 541 → 604 → 586 → 584 handles
  en rondas 1/10/50/200; Lanzador empezó en 584 y coincidió desde la
  ronda 10. Entre 1 y 10 subieron sobre todo `Mutant` (+16), `Section`
  (+8) y el tipo sin nombre `Tipo56` (+17) en Ajustes/Spotlight.
  Los histogramas de las tres ventanas fueron idénticos de la ronda
  200 a la 300. El escalón de v12 alrededor de la ronda 250 no se
  reprodujo; atribuir sus tipos de objetos sigue **NO VERIFICADO**.
  Evidencia: `humo-30-min/tipos-objetos.jsonl` y `pendientes.csv`.
- **PASS, Defender al cierre:** 14 DetectionID en la línea base
  aceptada y cero nuevos tras escaneos y ejecuciones. Volvieron a
  coincidir las huellas del candidato y los 39 archivos C#.

`dist-rust` y `Releases-rust` no se modificaron. No se ejecutó
una instalación ni una desinstalación real. Las pruebas de escritorio
y hardware pendientes se detallan en
[RUST-VERIFICACION-MANUAL.md](RUST-VERIFICACION-MANUAL.md).
