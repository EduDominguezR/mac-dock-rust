# MacDock Rust y Microsoft Defender

## Ronda v26: verificación del paquete de v25

La línea base tiene 14 DetectionIDs exactos. Al iniciar se observaron
10 de esos IDs y ninguno nuevo. El EXE suelto de v25 y sus tres copias
extraídas de los ZIP pasaron el escaneo por separado. También se escaneó
por su ruta el arnés de lupa compilado desde la exportación de `1ad7c4f`.
Tras las pruebas de escritorio, el portable y el reposo, el cotejo
volvió a dar 10 IDs observados, 0 nuevos y 0 procesos propios.

## Ronda v25: arnés Win y Espacio

La build de arnés acepta Win y Espacio marcados con `0x4D442301`
cuando se activa `MACDOCK_TEST_ACCEPT_INJECTED_WIN`. El release
candidato `14D7E7FE…22B10` no contiene los bytes de esa constante
ni las marcas de arnés comprobadas en ASCII y UTF-16LE.
Cada ejecución del candidato de escritorio se precedió de un
escaneo por la ruta exacta y de un cotejo por DetectionID con los
14 IDs admitidos. La evidencia de las pruebas está en
`%TEMP%\opencode\v25`. El punto de control registró 10 IDs observados,
0 nuevos y 0 procesos MacDock vivos.

## Ronda v23: arnés Win

Solo `test-harness` admite un Win inyectado si coinciden el sello
`0x4D442301` y la variable `MACDOCK_TEST_ACCEPT_INJECTED_WIN`. El
conductor vive en `%TEMP%\opencode\v23\tecla.ps1`. El callback,
la máscara existente y la entrega al Lanzador siguen la ruta real.
Un release no admite ese sello. El EXE v22 no contiene las cadenas
de ensayo en ASCII ni UTF-16LE; los cuatro EXE de distribución
verificados (suelto y tres contenidos en ZIP) pasaron el escaneo
estático por ruta exacta.

Las primeras compilaciones sin la feature difirieron únicamente
en cinco bytes de `.rdata` y un byte de cabecera; `.text` idéntica.
Al conservar la numeración posterior del archivo se obtuvo
identidad binaria en dos compilaciones controladas, con SHA-256
`D92DBCC465230671DB95789D43CAA6561E527400E4621F62FD1217088E65FEF2`.
Evidencia: `v23\diferencias-pe-release.csv` y
`v23\equivalencia-lineas.json`.

Para el árbol final, `v23\secciones-release-arnes-final.csv` compara
el release `3D7A5C4C…9781381` y el arnés `D9A24D7F…4E5896F`
del mismo árbol con los mismos recursos de entrada. `.text` ocupa
1 606 144 y 1 850 880 bytes brutos respectivamente. También
cambian secciones de datos, importaciones y desenrollado al enlazar las
rutas de `test-harness`; `objdump -t` no devuelve símbolos en ninguno.
La marca y los cuatro bytes de la constante
aparecen en el arnés y faltan en el release. Esta comparación entre
configuraciones es distinta de la identidad binaria entre builds
con la feature desactivada. En el árbol final, ambas compilaciones
sin la feature también coincidieron con el EXE empaquetado
(`v23\equivalencia-final.json`).

## Entrada y eventos de la versión pública v21

| Superficie | Finalidad | Cómo desactivarla |
|---|---|---|
| `WH_KEYBOARD_LL` | Distingue un toque Win de un atajo; permite Espacio sin modificadores sobre la lista de Explorer. | Poner `LanzadorTeclaWin=0` en `config.ini` con MacDock cerrado y apagar **Quick Look en el Explorador** (`QuickLookExplorer=0`). |
| `WH_MOUSE_LL` | Clic derecho sobre el escritorio sin iconos para el menú opcional. | Apagar el menú de escritorio (`DesktopMenu=0`). |
| `SetWinEventHook` | Suscripción fuera de contexto: primer plano y visibilidad para la integración de ventanas, barra y bandeja. | Suscripciones auxiliares dependen de su función; la integración base no ofrece un interruptor único. |
| `SendInput` | `mask_windows_tap` envía `VK 0xE8` abajo/arriba en el toque Win elegible. No envía teclas en Quick Look. | Apagar `LanzadorTeclaWin`. |
| `keybd_event` | Atajos de Windows solicitados desde menús, Centro o esquinas; transporte multimedia donde se usa el envío de teclas. | El envío depende de cada acción. Desactivar esquinas o módulos multimedia evita sus rutas; no hay un interruptor único para `keybd_event`. |

Modo juego retira los ganchos LL de teclado y ratón si está habilitado
«Desactivar ganchos globales al jugar» (`JuegoGanchos=1`). Los hotkeys
registrados y las suscripciones WinEvent son mecanismos distintos.
`Config::default()` de Rust define `QuickLookExplorer=0`;
una configuración guardada puede tener `1`. No se cambiaron valores
por defecto. `send_key`, otro envoltorio de `SendInput`, no tiene
llamadores en la aplicación revisada. No se probaron atajos que
accionen el sistema ni controles multimedia de otras aplicaciones.

En el trabajo de v22, la reentrada se cede a Windows mediante
`try_borrow_mut`; la pareja `0xE8` lleva una marca para que no se
procese como un segundo toque. DND y bloqueo se leen fuera del hook.
No se añade otro envío de entrada, hook ni temporizador permanente.
La prueba física de la supresión de Inicio queda pendiente.
La comprobación de v22 usa los 14 `DetectionID` admitidos en
`tools/rust-validation-guards.ps1`: diez observados a la entrada.
El release y cada EXE extraído se escanearon por su ruta exacta.

## Incidente E13

`Trojan:Win32/Bearfoos.A!ml`, ThreatID `2147731250`, 23/12/2026,
Tijuana (UTC−08:00). Microsoft Defender registró tres identificadores
para un solo incidente:

| DetectionID | Archivo | Primera detección | Remediación |
|---|---|---|---|
| `{EA30628D-E5B5-4314-BCDD-85803F30696F}` | `dist-rust\MacDock.exe`, PID 9888 | 22:18:09.859 | 22:18:33.415 |
| `{9C275541-D703-4AB4-A6D3-9B6FB000622D}` | `dist-rust\MacDock.exe` | 22:18:25.982 | 22:18:33.469 |
| `{0D808DD2-0A78-47C0-BDD0-6AB610B3D13A}` | `Releases-rust\MacDock.exe` | 22:18:49.489 | 22:19:08.261 |

Las tres acciones de cuarentena constan como correctas. El
[informe forense](RUST-FORENSE-V14.md) documenta también el pánico
por préstamo reentrante en Ajustes. No se conoce la contribución
de cada comportamiento al veredicto de Defender.

| Archivo | SHA-256 | Fuente |
|---|---|---|
| MacDock v9 (`Releases-rust`) | `30DC8DBF54F58FCE9F12E49A345A9A9FFEB10A8D32E5E8A182076F41034E9388` | Manifiesto de publicación |
| Copia de v9 en `dist-rust` | `30DC8DBF54F58FCE9F12E49A345A9A9FFEB10A8D32E5E8A182076F41034E9388` | Verificación previa de los dos destinos en v12; no se recalculó tras la cuarentena |

## Superficie de la compilación

- `settings_window.rs`, `main.rs` y `macdock-native`: autorrrearranque con
  `runas`, relanzamiento por Explorer, solicitud en disco y restauración
  de iconos en HKLM. `herramientas-elevadas` los excluye por defecto.
  El menú del Lanzador tampoco solicita elevación sin esa función.
- `dock_window.rs` y `win32.rs`: el gancho LL de teclado sirve para
  Quick Look de Explorer y el toque de Windows. Este último usa una
  tecla sintética para enmascarar el toque. El gancho LL de ratón
  corresponde al menú opcional del escritorio. Spotlight y el atajo
  configurable del Lanzador usan `RegisterHotKey`.
- `other_instance_running` consulta la lista de procesos en el flujo
  de mantenimiento; el instalador tiene argumentos y nombres de EXE
  propios. El código incluye marcadores de mantenimiento y restauración.
- Finder conserva «Abrir símbolo del sistema aquí»: ejecuta el `cmd.exe`
  del sistema con `/d`, sin comando ni elevación, en el directorio
  seleccionado. Abrir carpetas en Explorer sigue siendo una acción
  explícita del usuario.
- Las escrituras que conserva la edición pública tienen entradas
  distintas: instalación/desinstalación por nombre del EXE
  (`main.rs` y `macdock-installer`, archivos, registro HKCU y accesos),
  ajustes de Windows (`windows_tuning_backend.rs`, entre otros la
  vista de extensiones de Explorer), tema (`centro_window.rs` y
  `dock_window.rs`) y datos en la carpeta de la instancia (`config.ini`,
  historial, cachés y logs). El flujo de iconos de HKLM queda excluido.
  La recuperación de gamma de `sys.rs` solo aplica una tabla si
  encuentra un marcador de recuperación válido en los datos.
- En validación se usan carpetas nuevas con `--datos`, configuración
  aislada y ventanas del PID propio. No se prueba el instalador real
  ni se accionan los controles que escriben preferencias del sistema.
- `rust/Cargo.toml` mantiene `opt-level="z"`, `lto="fat"` y `strip=true`.
  Estas opciones afectan al tamaño y a los símbolos; no se midió su
  efecto en el veredicto. No se cambiaron.

## Detección en el portable v32

El 29/12/2026 a las 08:52:29 (UTC−08:00), Microsoft Defender
registró `Trojan:Script/Wacatac.H!ml` (ThreatID `2147814524`,
DetectionID `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`, inteligencia
`1.469.17.0`) en `%TEMP%\opencode\v33\v32-portable\MacDock.exe`.
El archivo se había extraído del ZIP portable publicado y su
SHA-256 se había verificado antes de la detección. El acceso al
archivo quedó bloqueado. Se detuvo la validación de v33.

Los artefactos publicados de v32 deben tratarse como señalados
hasta que se revise la detección. El registro identifica el EXE
extraído; no acredita detecciones independientes de los ZIP ni
establece una causa. Los hashes de abajo son los registrados al
publicar v32, no una lectura nueva de los archivos.

### Texto para Microsoft: v32

> Solicito revisar un posible falso positivo de Microsoft Defender
> Antivirus para MacDock Rust v32. Se detectó
> `Trojan:Script/Wacatac.H!ml` al acceder a `MacDock.exe` extraído
> del ZIP portable. DetectionID `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`;
> inteligencia `1.469.17.0`; 29/12/2026, 08:52:29 (UTC−08:00).
> SHA-256 del EXE: `C9358A7D984848779339BEBAF043B7F0D078029FB9D85469FE3B80D2D7B2CEF4`.
> SHA-256 del ZIP portable: `9BF8DE3FA2B912B3ECF15A982D19DFEC4C8802C654A7A6B7B863E828F26ECB38`.
> SHA-256 del ZIP del instalador, como referencia de la misma entrega:
> `7D2E34DBD28BE6D3EA59E5642C2579801995D56CD408D0839EAC47D2EBE38A44`.

No se ha enviado el formulario.

## Solicitar revisión a Microsoft

1. Abre [Microsoft Security Intelligence: enviar un archivo](https://www.microsoft.com/en-us/wdsi/filesubmission)
   y selecciona **Software developer**. En **Search file hash** puedes
   pegar el SHA-256 para consultar si Microsoft conoce la muestra.
2. El formulario de revisión requiere un archivo; buscar por hash
   no abre una solicitud. Usa una copia legítima ya disponible con
   el mismo SHA-256. Si solo está en cuarentena, no lo restaures ni
   lo vuelvas a copiar para obtener la muestra.
3. Selecciona la versión de Microsoft Defender Antivirus afectada y
   **Incorrectly detected as malware/malicious** si solicitas revisar
   un posible falso positivo. Indica `Trojan:Win32/Bearfoos.A!ml`,
   la versión de inteligencia `1.467.147.0`, el SHA-256, los
   DetectionID y la hora. El formulario pide los comentarios en inglés.
4. Guarda el identificador del envío y consulta el historial del portal.
   No se ha enviado ningún archivo ni hash desde esta tarea.

Una firma Authenticode con un certificado de firma de código de
confianza identifica al editor. Un certificado autofirmado no aporta
esa confianza pública. La distribución estable puede acumular
reputación, pero ni la reputación ni la firma garantizan un veredicto
favorable; cada compilación nueva tiene otro hash y puede ser marcada
en el primer arranque. Un análisis estático no prueba el comportamiento.
