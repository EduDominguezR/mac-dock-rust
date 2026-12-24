# MacDock Rust y Microsoft Defender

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
