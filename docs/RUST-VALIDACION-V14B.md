# Validación de MacDock Rust v14b

**Candidato temporal.** Fuente del binario: `1b61c75`. Compilación
GNU x64 desde `git archive` en `%TEMP%\opencode\v14\candidato-final`.
La edición pública se compiló sin `herramientas-elevadas` y sin arnés.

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
