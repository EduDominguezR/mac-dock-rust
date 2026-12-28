# Validación visual y de memoria de MacDock 2.0 (Rust)

Para v32, el [registro de puertas](RUST-PENDIENTES-V32.md)
distingue los binarios de diagnóstico y el candidato
destinado a evaluación. La referencia de entrega es v28.

Para v31, consulta el [registro de puertas](RUST-PENDIENTES-V31.md) y
[las pruebas](RUST-PRUEBAS-FINAL.md#ronda-v31). Las pruebas de v28 y
v30 siguen identificadas por su propio ejecutable.

El [comparativo v30](RUST-PRUEBAS-FINAL.md#vivo-con-fondo-cambiante)
midió CPU y memoria con fondo propio. Esta comparación no acredita
igualdad de fotogramas, intervalo mínimo ni primera reacción de Vivo.

`tools\validar-rust.ps1` ejecuta toda la puerta o un caso de escritorio
por separado. El script **no instala, no publica y no recrea
los ejecutables marcados por Defender**.

## Vigencia de resultados

Los SHA-256 y resultados etiquetados como v5, v16, v18 o v19 pertenecen
a esas rondas. El candidato y publicación vigentes se identifican en
[RUST-RELEASE.md](RUST-RELEASE.md); la evidencia de esta ronda está en
[Ronda v20](RUST-PRUEBAS-FINAL.md#ronda-v20).

### Matriz de escritorio v20

| Entorno o integración | Estado | Alcance |
|---|---|---|
| Windows 11 actual | APROBADO | Apertura, cierre y reapertura de `^` desde el Dock aislado |
| Windows 10 | PENDIENTE | ID clásico comprobado con doble |
| DPI 100/125/150/200 físico | PENDIENTE | Los escalados del arnés no cambian la pantalla |
| Monitor secundario | PENDIENTE | Geometría negativa comprobada con doble |
| Cambio de monitor | PENDIENTE | Sin cambiar la configuración del usuario |
| Otras resoluciones | PENDIENTE | Sin cambiar la configuración del usuario |
| 60/144 Hz físicos | PENDIENTE | Sin cambiar la configuración del usuario |
| Bluetooth real | PENDIENTE | Sin activar ni desconectar dispositivos |
| Batería real | PENDIENTE | Sin inferir carga por cambios de porcentaje |
| Apps multimedia | PENDIENTE | Solo tono y SMTC propios del arnés |
| Marcador OneDrive real | PENDIENTE | Atributos simulados; no se hidrató contenido |
| Ruta UNC real | PENDIENTE | No se creó ni conectó un recurso |
| Win+D | PENDIENTE | Sin enviar teclas al escritorio |
| Peek | PENDIENTE | Sin simular entrada global |
| Pantalla completa real | PENDIENTE | Sin iniciar juegos ni apps del usuario |
| Reinicio de Explorer | PENDIENTE | Solo invalidación con dobles |
| `^` en MenuBar | PENDIENTE | Usa el controlador común; el arnés real cubrió Dock |
| `^` sobre iconos personales | PENDIENTE | Se utilizó un icono propio de MacDock |

## Requisitos antes de ejecutarlo

- Ejecutarlo desde una sesión desbloqueada. Cada paso vuelve a consultar
  la guarda de `visual-diff.ps1` (`OpenInputDesktop`, primer plano y
  bloqueo por `LockApp`/`LogonUI`).
- No debe haber ningún proceso MacDock abierto. El script se niega a
  continuar en ese caso.
- El script compila arneses y puede ejecutar un candidato explícito y
  escaneado por ruta exacta. La comparación de escritorio con el juez
  C# sigue pendiente de una copia autorizada.
- No toca el volumen maestro ni lanza aplicaciones del usuario.

## Ejecución

Lote de escritorio, sin release ni mediciones de memoria:

```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File .\tools\validar-rust.ps1 -SoloArnes
```

En el escritorio habitual, usar una carpeta de datos aislada con
`HideTaskbar=0` explícito. La configuración predeterminada del producto
activa `HideTaskbar`; una carpeta vacía no basta para esta revisión.

- Con `Diagnostico=1`, abrir el Centro y esperar a que carguen los datos.
  Dejar quieto el puntero fuera y luego sobre un control; repetir con
  Aplicaciones abierto y con cristal Vivo sobre un fondo inmóvil.
  En `error.log`, comprobar que `pinturas` e `invalidaciones` se acercan
  a cero por segundo tras estabilizarse. Anotar si reaparece el parpadeo
  y en qué estado, sin cambiar el DPI ni la configuración global.
- En `barra-tareas.txt`, comparar el `WinEvent` observado con `barra`
  (visibilidad leída en ese momento). Al cambiar de foco y salir de
  pantalla completa, comprobar que la barra sigue visible con
  `HideTaskbar=0`.
- Para Win+D o Peek, anotar si los widgets y el reproductor permanecen
  visibles, si quedan debajo de otras ventanas al regresar y si
  recuperan su posición. Para DPI, comprobar tamaño y hitboxes al
  mover el reproductor entre monitores ya configurados.

### Matriz de la continuación v5

| Comprobación | Estado | Evidencia |
|---|---|---|
| Finder: rueda, teclado y barra | APROBADO | Caso individual `FinderRueda`, sobre carpeta sintética. La redirección se revalidó tras reconciliar el árbol. |
| Medios: selección y render vacío | APROBADO | Estado/fuente GSMTC y matriz de dibujo sintética del reproductor (`b7e7667`). |
| Centro A1 | APROBADO | Arnés individual: cero pinturas e invalidaciones tras estabilizar los cuatro estados; una transición de hover provocó una pintura. Parpadeo real pendiente. |
| Mezclador Clásico | APROBADO | Timeout, fallo, vacío y dibujo sintéticos (`52e960e`). Proveedor real pendiente. |
| Ojos e Isla | APROBADO en arnés | Doble cierre, guiño, mirada y matriz de píxeles por tema y DPI. CPU de 180 s y escritorio habitual pendientes. |
| Isla sin pista | APROBADO en arnés | Muestra sintética en pausa seguida de una respuesta sin pista. Integración GSMTC real y cadencia pendientes. |
| Cristal, primer fotograma | APROBADO en prueba aislada | Recorte de la capa compartida con Escarchado y Vivo, cuatro fondos sintéticos y tres escalas. Matriz de superficies y coste pendientes. |
| Personalización del reproductor y Ajustes | APROBADO en pruebas aisladas | Opciones aditivas, tamaño libre con aspecto fijo, persistencia, etiqueta condicionada a la onda y máscara de píxeles. Una ubicación y búsqueda por etiqueta para cada control editable; matriz de render en ambas paletas y tres escalas. |
| Finder: Documentos y OneDrive | APROBADO en arnés | 72 renders con filas anónimas y recuentos reales por atributos. Sin lectura de contenidos ni marcadores observados. |
| Formato, Clippy y unitarias | APROBADO | 359 pruebas sin arnés en 15 paquetes y 233 con arnés en los dos paquetes que lo admiten; una consulta de hardware filtrada por corrida. Clippy sin diagnósticos; queda el aviso de Cargo por el punto de entrada compartido. Logs `%TEMP%\opencode\macdock-v5-final-unidades-1.log` y `-2.log`; 39 SHA-256 de `src/*.cs` idénticos. |
| Animaciones de `4807163` | APROBADO en arnés aislado | 60 repeticiones sintéticas por efecto (p95 máximo 1,971 ms), ventana propia `AnimVentanas` (p95 3,44–4,37 ms) y pruebas unitarias de reversión, reapertura y 60 ciclos. Incluidas en el candidato aislado de v5. Captura visual externa, cajones reales y CPU/Private/handles/GDI en primer plano **NO VERIFICADOS**. |
| Caso individual de 60 ciclos | APROBADO | `validar-rust-20261221-181928-157`: 60 ventanas por grupo y 120 del Centro, `fallos=0`, `cierres-0xE0464645=0`. Los proveedores de catálogo, audio y datos del Centro se sustituyeron por respuestas aisladas. SHA-256 `3CF4CF77E47D9DD2ED4101267E733CD65D9C53181D8D3F092805B17B329EEBA3`. |
| Lote de escritorio v5 | PENDIENTE | No se ejecutó el lote completo; el caso de ciclos se ejecutó por separado. |
| CPU de BASE y COMPLETO en v5 | NO VERIFICADA | El arnés anterior no obtuvo el primer plano. Se preparó la medición interactiva del candidato de v5; no se ejecutó. |
| Candidato y paquetes | APROBADO en aislamiento | Candidato aislado escaneado, sin ejecutar; incluye las animaciones de `4807163`. Paquetes y publicación, pendientes. Véase [RUST-RELEASE.md](RUST-RELEASE.md). |

El detalle, las dependencias y las tablas de revisión están en
[RUST-CONTINUACION-V5.md](RUST-CONTINUACION-V5.md).

### Medición interactiva BASE y COMPLETO

Un solo comando de PowerShell, con MacDock cerrado, escritorio desbloqueado
y ninguna reproducción activa en las aplicaciones; crea una carpeta vacía
bajo `%TEMP%\opencode` y usa el SHA-256 fijado del candidato aislado
histórico de v5 (`2EF12567...945A`):

```powershell
$d = "$env:TEMP\opencode\medicion-v5-interactiva"; New-Item -ItemType Directory -Force -Path $d | Out-Null; & .\tools\validar-rust.ps1 -Candidato "$env:TEMP\opencode\candidato-20261221-190737-127\MacDock.exe" -Datos $d
```

Duración esperada: **7–9 min** (dos perfiles, BASE y COMPLETO, con 10 s de
primer plano estable y 36 muestras de 5 s por perfil). El comando no se
ejecutó; solo se revisó su sintaxis. El candidato incluye las animaciones
de `4807163`. Un candidato posterior requiere actualizar el hash fijado
del script.

### Histórico: matriz de la revisión v3

| Comprobación | Estado | Evidencia o condición |
|---|---|---|
| Análisis sintáctico del guion | APROBADO | El analizador de PowerShell no encontró errores. |
| Formato y Clippy de todo el workspace | APROBADO | `fmt --check` y `clippy --all-targets --all-features -- -D warnings`, GNU x64. |
| B6: Lanzador, escritura y foco | APROBADO | Matriz histórica de seis casos con ambos temas, cambio de foco por HWND y `WM_KEYDOWN`. |
| Lote de escritorio actual | PENDIENTE | Ejecuta los 60 ciclos y el nuevo caso de desplazamiento en el Finder. La corrida histórica `validar-rust-20261220-195649-666` (`0bcefd5`) cubrió Finder grande, ambas variantes del Centro con Aplicaciones, Ajustes, widgets y reproductor con `fallos=0`; no valida esta entrega. |
| Centro A1 y barra A2 | PENDIENTE | A1 cuenta pinturas e invalidaciones con `Diagnostico=1`; falta medir quietud y parpadeo. A2 lee visibilidad tras WinEvent y tiene pruebas con backend falso (`231f831`, `50d9cc7`); falta observar la barra real sin cambiar su configuración. |
| Ajustes | APROBADO | Opciones discretas y renders de las 18 secciones fuera de pantalla, ambos temas y 100/125/150 %. |
| Cajones del Centro | PENDIENTE | Estado de fallo y reintento del mezclador Cápsulas implementados; tarjeta compartida y renders sintéticos probados. Falta acreditar indisponibilidad en Clásico y todos los cajones con proveedores reales. |
| Puerta unitaria aislada (B11) | APROBADO | v3: 337 pruebas sin arnés y 218 con arnés en los paquetes que lo admiten (`%TEMP%\opencode\macdock-v3-puerta.log`). Tras `21beeba`, 179 por variante en la aplicación, con artefactos de Cargo escaneados por ruta. Se excluyó una consulta real de hardware. |
| B1: cristal Vivo | PENDIENTE | Se conserva sondeo adaptativo GDI; seis de siete superficies quedaron por debajo de 0,1 % en B1. La nueva medición aislada del reproductor dio 0,07441 %. Sin garantía de 250 ms para cambios sin aviso. |
| B9: perfil COMPLETO en reposo | APROBADO | Medición histórica pos-B1: perfiles equivalentes y CPU ≥180 s; GPU por PID sin muestras. Presupuesto provisional de 23 MiB en `RUST-MEMORIA.md`. |
| B3: iconos y trabajo pendiente de Finder | APROBADO | Pruebas de asociación sin archivo, proveedor espía y cotas de 32 imágenes, ocho solicitudes de directorio y ocho mensajes por canal. El marcador real y un cambio simultáneo de atributos quedan pendientes. |
| A6: Finder en ventana estrecha | APROBADO | 72 renders fuera de pantalla en 650 × 500 unidades lógicas: cuatro vistas, dos temas, 100/125/150 %, carpeta grande, perfil real y raíz de OneDrive. Lectura de nombres solo durante la enumeración; el informe conserva únicamente recuentos. |
| DPI, escritorio y sonido | PENDIENTE | Ventana del reproductor probada con `WM_DPICHANGED` sintético; Win+D, Peek y DPI entre monitores necesitan escritorio real. Las letras y el tono propio tienen pruebas; falta validar el ciclo de PCM en una salida aislada. |
| Memoria de GPU por PID | NO DISPONIBLE | El contador no devolvió muestras. |
| Windows 10, varios monitores, 144 Hz y Bluetooth | PENDIENTE | Sin comprobación en esos equipos. |
| Instalación, actualización y desinstalación reales | PENDIENTE | El lote no instala. |

Si el primer intento de Defender falla con `0x80070002`, se usa
`MpCmdRun.exe` sobre el mismo archivo. Cualquier detección nueva o sobre
una ruta escaneada detiene el script con `ThreatName`, `ProcessName`,
fecha y recursos. No modifica Defender.

## Qué comprueba y qué falta

| Comprobación | Tiempo aproximado | Estado |
|---|---:|---|
| Escaneo estático del arnés, una vez por binario exacto | ~20 s | Se repite el control del historial después de cada corrida. |
| `MACDOCK_TEST_STABILITY_CYCLES=60` | Hasta 300 s por intento | Lanzador, Centro, mezclador, Finder, Spotlight, Ajustes, Quick Look, Periféricos, widgets y reproductor. |
| `MACDOCK_TEST_STABILITY_SWITCH=1` | Hasta 90 s | Comprueba cesión y cierre de ventanas propias. |
| `Ticks`, `WinTap`, `Ajustes`, `Descargas` | Hasta 30 s por caso | Casos individuales; resultados del cierre en `RUST-PROGRESO.md`. |
| Puerta visual del Dock | 1–3 min | `tools\visual-diff.ps1` requiere un juez original autorizado. |
| BASE y COMPLETO interactivos: 3 × 60 s por perfil | 7–9 min | Rama `-Candidato` con SHA-256 fijado, `-Datos` absoluto bajo `%TEMP%\opencode` y 10 s continuos con el Dock en primer plano antes de cada medición. Detener la reproducción en todas las apps antes de iniciarla; se comprueba además el estado GSMTC durante el muestreo. No ejecutar en paralelo con el lote. |

**NO VERIFICADO**: hardware real y perfil con reproducción activa.

El fallo `0xE0464645` de `CoreMessaging.dll` sigue **ABIERTO**. La
ventana oculta de `0bcefd5` mitigó los cierres rápidos del arnés.
Hubo una corrida `-SoloArnes` con `cierres-0xE0464645=0`
(`validar-rust-20261220-195649-666`, arnés
`C5888F61348583BB4E9AF1E4A82E363CF7A6EDC55B1534BAC5451F26393CFC5C`);
eso no valida el comportamiento fuera del arnés. El binario release
sigue sin ejecutarse.

### B6 · Escritura y recuperación del foco

Al volver del Dock con un clic en el buscador, la primera prueba terminó
con `0xC0000409`: se activaba el Lanzador dentro del préstamo mutable del
estado, aunque la activación puede volver al manejador de mensajes.
El clic ahora activa antes de tomar ese préstamo.

`-CasoArnes Lanzador` aprobó los seis casos con el artefacto escaneado
`C561BDB5AEB994C4C118607B9D5ED709E86BCC5F3357C7B0A9931ADAEC5DA670`
(20/12/2026; la corrida previa con `47F3F3E3…` dio la misma matriz).
Tiempos acumulados desde la entrada, en ms; no se cambió el DPI del monitor.

| Escala y tema | Ventana | Esqueleto | Catálogo | Resultados | Iconos | Píxeles de búsqueda distintos |
|---|---:|---:|---:|---:|---:|---:|
| 100 % claro | 0 | 14 | 320 | 328 | 622 | 719 |
| 100 % oscuro | 0 | 17 | 313 | 323 | 623 | 719 |
| 125 % claro | 1 | 18 | 321 | 333 | 613 | 953 |
| 125 % oscuro | 0 | 19 | 321 | 334 | 623 | 953 |
| 150 % claro | 0 | 19 | 321 | 338 | 631 | 1395 |
| 150 % oscuro | 0 | 18 | 328 | 341 | 656 | 1395 |

En los seis casos: cesión al Dock 2–3 ms, recuperación del foco en la
búsqueda 8–11 ms, escritura 7–24 ms, 142 entradas y 18 iconos; la
consulta `a` dejó fila 1 y el clic se atendió con la ventana cerrada
(`MACDOCK_TEST_LAUNCHER_STEPS=1`, el arnés intercepta el lanzamiento).
Trazas en `%TEMP%\opencode\validar-rust-20261220-184310-131` y
`validar-rust-20261219-222252-570`.

### A6 · Finder estrecho

La vista Iconos dibujaba el nombre de la última fila sobre el pie porque
solo comprobaba el inicio de la celda. Se recorta la cuadrícula al área de
contenido. Lista y Galería usaban anchos fijos aunque no cupieran: ahora
priorizan el nombre y conservan la fecha cuando cabe completa. La cabecera
ordenable usa esos mismos anchos. El buscador muestra el texto corto
«Buscar» cuando la ayuda completa se cortaría.

Comparación visual de muestra antes y después en
`%TEMP%\opencode\validar-rust-20261219-222753-914` y
`%TEMP%\opencode\validar-rust-20261219-223537-987`.

`-CasoArnes FinderVisual` volvió a pasar el 20/12/2026 con el arnés
`C561BDB5…`: 72 renders en 650 × 500, 812 × 625 y 975 × 750 (100, 125 y
150 %) × dos temas × cuatro vistas (Iconos, Lista, Columnas, Galería)
sobre la carpeta de 2053 archivos, el perfil real (15 filas) y la raíz de
OneDrive (7 filas). Trazas en
`%TEMP%\opencode\validar-rust-20261220-184357-643\…\finder-matriz\matriz.txt`.
La matriz acredita geometría, texto y selección; no solicita miniaturas
ni iconos de las rutas reales y no modifica archivos del perfil ni de
OneDrive.
