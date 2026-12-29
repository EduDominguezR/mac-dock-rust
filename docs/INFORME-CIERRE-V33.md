# MacDock Rust v33 · animaciones de ventana

## A. Veredicto

**v33 no se publicó.** Defender detectó el ejecutable de v32
extraído para la prueba y se aplicó la parada obligatoria. No
se sustituyó v32 ni se creó un candidato de entrega v33.

## B. Causa raíz

Se observaron `SPI_GETCLIENTAREAANIMATION=0` y `SPI_GETANIMATION=0`;
DWM estaba activo y el monitor primario a 120 DPI. `AnimVentanas=0`
es el valor inicial de ambos productos. Con `AnimVentanas=1` en el
INI aislado, la preferencia de Windows seguía inhibiendo el motor.

Por inspección, v32 tampoco suscribía `MINIMIZESTART`, `MINIMIZEEND`
ni `DESTROY` en el bucle del Dock. La comprobación de tamaño al
minimizar rechazaba las capturas no maximizadas si Windows ya
había minimizado la ventana. El centro del icono no llegaba al motor.
Véase el [inventario comparado](RUST-PENDIENTES-V33.md).

## C. Código

Se amplían los rangos de los dos WinEvent existentes cuando
están habilitadas las animaciones. La captura del primer plano
se siembra al activar el motor. La minimización usa la posición
de restauración y el centro del icono si existe. La ventana de
capa se muestra tras la primera presentación correcta, por
encima sin activarse. Los plazos usan reloj monotónico. Un
fallo de presentación descarta la capa. El código y el conductor
de prueba se conservaron en `8ec634b`, **NO VERIFICADOS en
pantalla**. La prueba de escritorio se interrumpió antes de
ejecutar un candidato exacto.

## D. Fotogramas

BitBlt con `CAPTUREBLT` desde el DC de pantalla y marcadores
de dos colores. Las tiras conservan solo los píxeles de esos
marcadores. Las muestras del conductor se separan de los
fotogramas intermedios del efecto.

| Acción en v32 exacta, Windows sin animaciones | Muestras en 1,5 s | Hashes distintos de marcador en los primeros 600 ms | Overlays | Estado de la acción |
|---|---:|---:|---:|---|
| Mostrar ventana propia (control) | 81 | 2 | 0 | Visible |
| Minimizar | 62 | 1 | 0 | Minimizada |
| Restaurar con `ShowWindow` | 84 | 2 | 0 | Restaurada |
| Cerrar | 50 | 2 | 0 | Destruida |
| Lanzar desde el icono propio | 39 | 1 | 0 | Clic acreditado; aparición **NO VERIFICADA** en esta ventana |

Ninguna de estas ventanas llegó a 60 muestras/s efectivos.
Evidencia inicial: `%TEMP%\opencode\v33\frames-20261229-084838015`.

## E. Puertas

- `fmt` y Clippy con `-D warnings`: comprobados en normal y
  con arnés al cerrar el código; Cargo emitió su aviso de `main.rs`
  compartido. En ese cierre no se ejecutaron pruebas ni se
  construyó un ejecutable de entrega.
- Suite normal antes del último cambio de Ajustes: 439 pruebas
  aprobadas en 15 crates. Incluye reloj simulado con 300
  ciclos y geometría sintética a cuatro escalas. La prueba
  de interrupción falló con v32 y pasó tras la corrección.
- Suite con arnés: se inició el escaneo previo de sus
  ejecutables, pero se detuvo por el nuevo ID de Defender.
  Ajustes: el ensayo de persistencia nuevo compiló, no se ejecutó.
- **NO VERIFICADA** la matriz del EXE exacto (diez ejecuciones
  por acción, fotogramas intermedios, latencia, tiempo por tick,
  CPU de ráfagas y temporizadores/hilos a cero al terminar).
- **NO VERIFICADA** la regresión de escritorio v33: Finder 20 000,
  ciclos de ventanas y hooks, Isla, Centro, TaskbarCreated,
  ModoJuego, CristalPaneles, mezclador, halo, Lupa, Win/Espacio,
  Lanzador, portable prolongado, mantenimiento en seco y A/B
  de reposo y de fondo cambiante. No se reutilizan resultados
  de v32 como evidencia del candidato.

## F. Defender

Entrada: protección activa, firmas `1.469.17.0`, diez IDs
históricos observados. El v32 extraído pasó el escaneo estático
por ruta exacta antes de los ensayos mostrados.

**DETECTADO** a las 08:52:29 local: `Trojan:Script/Wacatac.H!ml`,
ThreatID `2147814524`, ID nuevo
`{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`. Recurso:
`%TEMP%\opencode\v33\v32-portable\MacDock.exe`. El error de
lectura apareció antes de un nuevo arranque de esa copia.
El registro se refiere al EXE extraído. Los artefactos
publicados de v32 deben tratarse como señalados hasta que se
revise la detección. No se observó una detección independiente
de los ZIP ni se ha establecido una causa. No se reejecutó,
restauró ni se cambiaron ajustes de seguridad.
[Texto para solicitar una revisión a Microsoft](RUST-DEFENDER.md#texto-para-microsoft-v32).

## G. Archivos y hashes

EXE v32 de referencia:
`C9358A7D984848779339BEBAF043B7F0D078029FB9D85469FE3B80D2D7B2CEF4`.
Respaldo de diez archivos v32 en `%TEMP%\opencode\RUST-prev-v32`.
SHA-256 de su manifiesto:
`6B4906EF619AE8752AF79617F04F9639820D1047F698E6CBBE7BD36C9C462AC1`.
Se verificaron los 12 archivos de v32 al entrar y la ronda no
escribió en `dist-rust` ni `Releases-rust`. El cotejo binario al
cierre quedó **NO VERIFICADO** tras la parada. Se cotejaron otra
vez los 39 C# y todos permanecen iguales al juez.

## H. Disco

Entrada: 43 105 267 712 B libres; al parar: 42 605 256 704 B.
Evidencia en `%TEMP%\opencode\v33`, incluido
`parada-defender.json`. No quedó un MacDock de prueba abierto.

## I. No verificado

**NO VERIFICADA** la animación exacta con Windows permitiendo
movimiento, el tiempo por tick en ese flujo, y la paridad
visual con UWP, ventanas elevadas y el segundo monitor real.

## J. Validación manual

Consultar la [guía de verificación](RUST-VERIFICACION-MANUAL.md).

## K. Siguiente prioridad

La detección nueva bloquea la campaña. Si se retoma después de
resolverla, la primera puerta pendiente es la matriz exacta con
Windows permitiendo animaciones.
