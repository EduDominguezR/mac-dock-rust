# MacDock Rust y Microsoft Defender

## Ronda v39: lista histórica de 17 ID

La lista de IDs históricos investigados y aceptados de
`tools/rust-validation-guards.ps1` pasa de 14 a 17. Solo se agregaron
los tres ID de [las cuarentenas v32](#detecciones-de-v32-y-cuarentena).
Los tres corresponden a `Trojan:Script/Wacatac.H!ml`, ThreatID `2147814524`.
Horas locales del 29/12/2026, UTC−08:00, según `Get-MpThreatDetection`
y los eventos operativos 1116/1117:

| DetectionID | Copia | Detección | Cuarentena completada |
| --- | --- | --- | --- |
| `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}` | Portable extraído | 08:52:29.600 | 08:52:53.714 |
| `{98638357-567C-4FD0-A1F1-76F4A4282581}` | `dist-rust` | 09:10:00.294 | 09:10:22.223 |
| `{98FBDB5D-4198-4BB9-A5F1-8DF3C249C85A}` | `Releases-rust` | 09:10:11.444 | 09:10:38.492 |

Los tres registros tienen `ThreatStatusID=3`, `ActionSuccess=True` y
ThreatID inactivo. El historial consultado no registró un cuarto ID ni
eventos de desactivación de tiempo real en la ventana consultada. En
v39 la protección estaba activa con firmas `1.469.58.0`; las consultas
discretas no acreditan vigilancia continua. La regla de parada para
cualquier ID desconocido, el escaneo por ruta y el cotejo del hash se
mantienen. La lista de pruebas no cambia las preferencias de Defender
ni el estado de las cuarentenas.

## Ronda v38b

La guardia compartida volvió a rechazar los tres DetectionID históricos
de v32, aunque su ThreatID no estaba activo. Firmas `1.469.58.0`,
protección en tiempo real activa. La ronda no modificó la lista aceptada.
El fondo de escritorio y el de bloqueo no se probaron en Windows;
la auditoría completa queda pendiente de validar la base reconciliada.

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

## Evaluación estática v35

El 30/12/2026, Defender escaneó por ruta exacta el EXE GNU
de `112c625`, SHA-256
`B87ED479D45BB3A09FACB5EB022AC5B50D606150A1D581F61B5C9B775076CF8A`.
Con firmas `1.469.41.0`, no encontró amenazas y el cotejo
posterior no mostró IDs nuevos. La guardia de ejecución mantuvo
el bloqueo por las tres cuarentenas históricas de v32.
El resultado no confirma un falso positivo en v32. Véase el
[informe v35](INFORME-CIERRE-V35.md#f-defender).

## Detecciones de v32 y cuarentena

Las tres detecciones del 29/12/2026 corresponden a
`Trojan:Script/Wacatac.H!ml`, ThreatID `2147814524`, gravedad
Grave, inteligencia `1.469.17.0` y motor `1.1.26110.12`.
Horas locales (UTC−08:00); los eventos 1117 registran la
acción `Cuarentena` con código `0x00000000`.

| Hora | Recurso | DetectionID | Registros Defender |
|---|---|---|---|
| 08:52:29 | `%TEMP%\opencode\v33\v32-portable\MacDock.exe` | `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}` | `13969`, `13970` |
| 09:10:00 | `dist-rust\MacDock.exe` | `{98638357-567C-4FD0-A1F1-76F4A4282581}` | `13971`, `13973` |
| 09:10:11 | `Releases-rust\MacDock.exe` | `{98FBDB5D-4198-4BB9-A5F1-8DF3C249C85A}` | `13972`, `13974` (1116 adicional), `13975` |

El intento de las 08:52 quedó bloqueado al calcular el hash
previo al escaneo. Hubo cinco arranques anteriores de esa
copia en la campaña. En los dos recursos de publicación,
Defender atribuyó el acceso a `explorer.exe` (`FastPath`);
esto no indica que MacDock se ejecutara. Los tres EXE ya no
estaban presentes en sus rutas al consultar su estado.

### Detección en el portable v32

El 29/12/2026 a las 08:52:29 (UTC−08:00), Microsoft Defender
registró `Trojan:Script/Wacatac.H!ml` (ThreatID `2147814524`,
DetectionID `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`, inteligencia
`1.469.17.0`) en `%TEMP%\opencode\v33\v32-portable\MacDock.exe`.
El archivo se había extraído del ZIP portable publicado y su
SHA-256 se había verificado antes de la detección. El acceso al
archivo quedó bloqueado. Se detuvo la validación de v33.

Los artefactos publicados de v32 deben tratarse como señalados.
Los cuatro ZIP publicados estaban presentes y no aparecían por
ruta en el historial consultado. No se abrieron para dictaminar
su estado. El respaldo v28 conservó sus diez SHA-256, sin
detecciones registradas en esas rutas; esto no certifica que
sea seguro ejecutarlo.

En v34 seguía activa la protección en tiempo real, con firmas
`1.469.20.0`. `MAPSReporting=2` y `SubmitSamplesConsent=1`;
sin evidencia de que se enviara esta muestra. El
[informe v34](INFORME-CIERRE-V34.md#c-causa-investigada) recoge
la comparación de secciones PE y el alcance de la revisión del
diff. **No se identificó la causa del veredicto.**

### Texto para Microsoft: v32

> Solicito revisar un posible falso positivo de Microsoft Defender
> Antivirus para MacDock Rust v32. El 29/12/2026 (UTC−08:00)
> registró `Trojan:Script/Wacatac.H!ml`, ThreatID `2147814524`,
> con inteligencia `1.469.17.0` y motor `1.1.26110.12`.
> Los tres EXE se pusieron en cuarentena:
>
> - 08:52:29, `MacDock.exe` extraído del ZIP portable:
>   `{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}`.
> - 09:10:00, `dist-rust\MacDock.exe`:
>   `{98638357-567C-4FD0-A1F1-76F4A4282581}`.
> - 09:10:11, `Releases-rust\MacDock.exe`:
>   `{98FBDB5D-4198-4BB9-A5F1-8DF3C249C85A}`.
>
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
   un posible falso positivo. Usa los datos del incidente correspondiente;
   el borrador anterior corresponde a v32.
4. Guarda el identificador del envío y consulta el historial del portal.
   No se ha enviado ningún archivo ni hash desde esta tarea.

Una firma Authenticode con un certificado de firma de código de
confianza identifica al editor. Un certificado autofirmado no aporta
esa confianza pública. La distribución estable puede acumular
reputación, pero ni la reputación ni la firma garantizan un veredicto
favorable; cada compilación nueva tiene otro hash y puede ser marcada
en el primer arranque. Un análisis estático no prueba el comportamiento.

Para firmar una entrega se necesita un certificado de firma de código
con clave privada administrada por el editor, una herramienta de firma
y un servicio de sellado de tiempo. La clave se mantiene fuera del
repositorio; se verifica firma y sello antes de empaquetar y se generan
los manifiestos después de firmar. Firmar cambia el hash y no oculta
funciones. En los almacenes `My` de usuario y equipo no se encontró
un certificado vigente con clave privada asociada; `SignTool` no
estaba en `PATH`. No se adquirió ni se usó un certificado.
