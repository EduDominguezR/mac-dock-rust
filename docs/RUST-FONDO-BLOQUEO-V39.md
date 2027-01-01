# v39: auditoría del fondo y la pantalla de bloqueo

| Ruta Rust | Cuándo se ejecuta | Efecto y respaldo |
| --- | --- | --- |
| `desktop_menu.rs`, `DesktopAction::Background` | Al escoger «Cambiar fondo de pantalla…» en el menú contextual | Abre `ms-settings:personalization-background`. No escribe ni respalda la imagen. |
| `main.rs`, `SPOT_SETTINGS` | Al abrir el resultado de fondo de pantalla en Spotlight | Abre la misma página de Windows. No escribe ni respalda la imagen. |
| `windows_tuning_backend.rs`, `PREFERENCE_LINKS` | Al escoger «Pantalla de bloqueo» en Ajustes | Abre `ms-settings:lockscreen`. No escribe ni respalda la imagen. |
| `dock_window.rs`, `WM_SETTINGCHANGE` con `w == 20` | Cuando Windows notifica que cambió el fondo | Invalida la caché de cristal. El valor 20 identifica la notificación; no es una llamada para establecer el fondo. |
| `macdock-native/src/win32.rs`, `system_parameters_info_bool` | Su único llamador consulta la preferencia de animaciones de Windows | Llama a `SystemParametersInfoW` con `0x1042`, una consulta. No hay llamada con `SPI_SETDESKWALLPAPER`. |
| `macdock-installer/src/legacy_rules.rs`, `RULES` | Al clasificar valores de un respaldo heredado en las pruebas del módulo | Reconoce `WallPaper`, `WallpaperStyle` y dos valores de Spotlight de bloqueo. El clasificador no abre, escribe ni restaura el registro; no tiene llamadores de producción en Rust. |
| `dock_window.rs` y `centro_window.rs`, tema claro/oscuro | Temporizador si `AutoTheme=1` y la integración de escritorio está activa (`AutoTheme=0` por defecto), o acción de tema del Centro | Escribe `SystemUsesLightTheme` y `AppsUseLightTheme` y avisa a Windows de `ImmersiveColorSet`. No selecciona una imagen ni guarda un respaldo de fondo o bloqueo. |

La búsqueda del código Rust y sus scripts de compilación y validación
no encontró `IDesktopWallpaper`, una llamada de escritura de fondo,
un proveedor que aplique un estilo, ni una copia previa del fondo o
bloqueo que la aplicación recupere. El C# archivado contiene rutas de
recuperación propias y no demuestra que el binario Rust las ejecute.
La auditoría anterior de Ajustes (`tools/auditoria-ajustes.md`, entradas
20 y 23) también especificaba portar los accesos de Windows sin generar
ni establecer fondos. El lector C# archivado busca `bloqueo-original.jpg`
y, al restaurar un valor de fondo heredado, llama a SPI con `0x14`.
Esas rutas de restauración no son llamadas del binario Rust.

**Hallazgo:** no se acreditó una aplicación silenciosa atribuible al
producto Rust de esta revisión. No hay estilo integrado que exponer
ni un respaldo previo que restaurar. Un selector u opción de
restauración sin esa implementación prometería una operación inexistente.
La causa del comportamiento observado en el equipo y una reproducción
con Windows real quedan **NO VERIFICADAS**. No se modificó el fondo ni
la pantalla de bloqueo durante la auditoría.

Para elegir una imagen ya están disponibles «Cambiar fondo de
pantalla...» en el menú contextual del escritorio y «Pantalla de
bloqueo» en las preferencias de Windows de la aplicación. Ambas
acciones abren la página correspondiente de Configuración de Windows.
El parche de marca v37 deja intactas las dos URI.

En el árbol combinado pasaron `desktop_menu::tests::build_rows_structure_and_shell_mapping`
y `windows_tuning_backend::tests::preference_whitelist_and_fallback`.
Estas pruebas verifican las filas del menú y el despacho simulado de
preferencias. No abren la aplicación Configuración ni cambian una imagen.
